//! Windows Graphics Capture, par la bibliothèque `windows-capture` — ADR 0010.
//!
//! Écrit et contrôlé en types sous Linux : ce code ne tourne que sur le PC d'Yves.
//!
//! Une session par écran, arrêtée à la première image reçue. La bordure jaune que Windows
//! dessine autour d'un écran capturé est demandée absente ; si le système le refuse, la
//! capture se refait avec elle, et le dit.
//!
//! La panne silencieuse gardée ici : **un écran HDR**. Des pixels de 8 bits demandés à
//! Windows sortent délavés ; on demande alors des demi-flottants, ramenés au blanc SDR de
//! l'écran ([`super::hdr`]).

use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use ccraft_coeur::ImageRvba;
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SDR_WHITE_LEVEL,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes,
    QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO, MONITORINFOEXW};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetCursorPos, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, PWSTR};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

use super::hdr;
use super::nos_fenetres::se_choisit;
use super::{Autorisation, Capteur, Ecran, Fenetre, Placement, Prise};
use crate::langue::tr;

pub struct GraphicsCapture;

type Erreur = Box<dyn std::error::Error + Send + Sync>;

/// Les octets d'une image, sans le remplissage de fin de ligne.
struct Brute {
    largeur: u32,
    hauteur: u32,
    octets: Vec<u8>,
}

struct UneImage {
    vers: Sender<Result<Brute, String>>,
}

impl GraphicsCaptureApiHandler for UneImage {
    type Flags = Sender<Result<Brute, String>>;
    type Error = Erreur;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self { vers: ctx.flags })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        controle: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let resultat = (|| -> Result<Brute, String> {
            let tampon = frame
                .buffer()
                .map_err(|e| (tr().capture.lecture_de_l_image)(&e.to_string()))?;
            let (largeur, hauteur) = (tampon.width(), tampon.height());
            let mut sans_remplissage = Vec::new();
            let octets = tampon.as_nopadding_buffer(&mut sans_remplissage).to_vec();
            Ok(Brute {
                largeur,
                hauteur,
                octets,
            })
        })();
        let _ = self.vers.send(resultat);
        controle.stop();
        Ok(())
    }
}

/// Une image d'un écran, dans le format demandé. Rend aussi l'erreur de la session, pour
/// distinguer un refus de la bordure du reste.
fn une_image(
    moniteur: Monitor,
    format: ColorFormat,
    bordure: DrawBorderSettings,
) -> Result<Brute, String> {
    let (vers, depuis) = mpsc::channel();
    let reglages = Settings::new(
        moniteur,
        CursorCaptureSettings::WithoutCursor,
        bordure,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        format,
        vers,
    );
    // `start` prend le fil courant jusqu'à l'arrêt de la session : un fil par écran.
    let fil = std::thread::spawn(move || UneImage::start(reglages).map_err(|e| e.to_string()));
    super::attendre(&depuis, fil, Duration::from_secs(10))
}

impl Capteur for GraphicsCapture {
    fn nom(&self) -> &'static str {
        "Windows Graphics Capture"
    }

    /// Windows ne demande aucune autorisation à une application de bureau pour capturer un
    /// écran : elle est toujours accordée, et la chaîne refuse quand même une image unie.
    fn autorisation(&self) -> Autorisation {
        Autorisation {
            accordee: true,
            detail: tr().capture.windows_sans_autorisation.into(),
        }
    }

    fn fenetres(&self) -> Vec<Fenetre> {
        fenetres_a_l_ecran()
    }

    /// En pixels physiques, le processus étant conscient de la densité de chaque écran :
    /// le repère des cadres que donne `GetMonitorInfoW`.
    fn pointeur(&self) -> Option<[f64; 2]> {
        let mut p = POINT::default();
        unsafe { GetCursorPos(&mut p) }.ok()?;
        Some([f64::from(p.x), f64::from(p.y)])
    }

    /// Les écrans dans l'ordre de `capturer_tout`, leur cadre lu par le même appel : celui
    /// que porte l'écran d'une vignette. Un cadre illisible rend la liste inconnue, plutôt
    /// que de faire passer son écran pour débranché.
    fn cadres_des_ecrans(&self) -> Option<Vec<[f64; 4]>> {
        Monitor::enumerate()
            .ok()?
            .into_iter()
            .map(|moniteur| geometrie_du_moniteur(HMONITOR(moniteur.as_raw_hmonitor())).0)
            .collect()
    }

    fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
        let ecrans =
            Monitor::enumerate().map_err(|e| (tr().capture.enumeration)(&e.to_string()))?;
        let mut prises = Vec::new();
        for (rang, moniteur) in ecrans.into_iter().enumerate() {
            let nom = moniteur
                .name()
                .or_else(|_| moniteur.device_string())
                .unwrap_or_else(|_| (tr().capture.ecran)(&(rang + 1).to_string()));
            let hmonitor = HMONITOR(moniteur.as_raw_hmonitor());
            let (cadre, zone_utile, peripherique) = geometrie_du_moniteur(hmonitor);
            let mut avertissements = Vec::new();
            let blanc = match peripherique.as_deref().map(blanc_sdr) {
                Some(Ok(blanc)) => blanc,
                Some(Err(e)) => {
                    avertissements.push((tr().capture.etat_hdr_inconnu)(&e));
                    None
                }
                None => None,
            };
            let format = if blanc.is_some() {
                ColorFormat::Rgba16F
            } else {
                ColorFormat::Rgba8
            };
            let mut brute = une_image(moniteur, format, DrawBorderSettings::WithoutBorder);
            if let Err(e) = &brute
                && e.contains("Border")
            {
                avertissements.push((tr().capture.bordure_jaune)(e));
                brute = une_image(moniteur, format, DrawBorderSettings::Default);
            }
            let image = brute.and_then(|b| match blanc {
                Some(blanc) => {
                    avertissements.push((tr().capture.ecran_hdr)(blanc * 80.0));
                    hdr::scrgb_vers_srgb(&b.octets, b.largeur, b.hauteur, blanc)
                }
                None => ImageRvba::new(b.largeur, b.hauteur, b.octets).map_err(|e| e.to_string()),
            });
            let unite_par_point = densite(hmonitor);
            prises.push(Prise {
                ecran: Ecran {
                    rang,
                    nom,
                    cadre,
                    zone_utile,
                    unite_par_point,
                    placement: Placement::Moniteur(rang),
                },
                image,
                avertissements,
            });
        }
        if prises.is_empty() {
            return Err(tr().capture.aucun_ecran.into());
        }
        Ok(prises)
    }
}

fn rect(r: RECT) -> [f64; 4] {
    [
        f64::from(r.left),
        f64::from(r.top),
        f64::from(r.right - r.left),
        f64::from(r.bottom - r.top),
    ]
}

/// Le cadre de l'écran, sa zone hors barre des tâches — en pixels, le processus étant
/// conscient de la densité de chaque écran — et son nom de périphérique (`\\.\DISPLAY1`).
pub(crate) fn geometrie_du_moniteur(
    hmonitor: HMONITOR,
) -> (Option<[f64; 4]>, Option<[f64; 4]>, Option<String>) {
    let mut info = MONITORINFOEXW {
        monitorInfo: MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFOEXW>() as u32,
            ..Default::default()
        },
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(hmonitor, &mut info.monitorInfo) }.as_bool() {
        return (None, None, None);
    }
    let nom = String::from_utf16_lossy(&info.szDevice)
        .trim_end_matches('\0')
        .to_owned();
    (
        Some(rect(info.monitorInfo.rcMonitor)),
        Some(rect(info.monitorInfo.rcWork)),
        Some(nom),
    )
}

/// La densité de l'écran : ce que vaut un point d'une fenêtre, en pixels.
fn densite(hmonitor: HMONITOR) -> f64 {
    let (mut x, mut y) = (96u32, 96u32);
    match unsafe { GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } {
        Ok(()) => f64::from(x) / 96.0,
        Err(_) => 1.0,
    }
}

/// `Ok(Some(blanc))` si l'écran est en HDR, avec la valeur scRGB de son blanc SDR ;
/// `Ok(None)` s'il ne l'est pas.
pub(crate) fn blanc_sdr(peripherique: &str) -> Result<Option<f32>, String> {
    let (mut chemins, mut modes) = (0u32, 0u32);
    unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut chemins, &mut modes) }
        .ok()
        .map_err(|e| (tr().capture.taille_de_la_configuration)(&e.to_string()))?;
    let mut tous = vec![DISPLAYCONFIG_PATH_INFO::default(); chemins as usize];
    let mut modes_ = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
    unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut chemins,
            tous.as_mut_ptr(),
            &mut modes,
            modes_.as_mut_ptr(),
            None,
        )
    }
    .ok()
    .map_err(|e| (tr().capture.configuration_d_affichage)(&e.to_string()))?;
    for chemin in tous.iter().take(chemins as usize) {
        let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                adapterId: chemin.sourceInfo.adapterId,
                id: chemin.sourceInfo.id,
            },
            viewGdiDeviceName: [0; 32],
        };
        if unsafe { DisplayConfigGetDeviceInfo(&mut source.header) } != 0 {
            continue;
        }
        let nom = String::from_utf16_lossy(&source.viewGdiDeviceName)
            .trim_end_matches('\0')
            .to_owned();
        if nom != peripherique {
            continue;
        }
        let mut couleur = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                size: std::mem::size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32,
                adapterId: chemin.targetInfo.adapterId,
                id: chemin.targetInfo.id,
            },
            ..Default::default()
        };
        let code = unsafe { DisplayConfigGetDeviceInfo(&mut couleur.header) };
        if code != 0 {
            return Err((tr().capture.couleur_avancee_illisible)(code));
        }
        // Deuxième bit : advancedColorEnabled.
        let hdr_actif = unsafe { couleur.Anonymous.value } & 0b10 != 0;
        if !hdr_actif {
            return Ok(None);
        }
        let mut blanc = DISPLAYCONFIG_SDR_WHITE_LEVEL {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL,
                size: std::mem::size_of::<DISPLAYCONFIG_SDR_WHITE_LEVEL>() as u32,
                adapterId: chemin.targetInfo.adapterId,
                id: chemin.targetInfo.id,
            },
            SDRWhiteLevel: 0,
        };
        let code = unsafe { DisplayConfigGetDeviceInfo(&mut blanc.header) };
        if code != 0 || blanc.SDRWhiteLevel == 0 {
            return Err((tr().capture.blanc_sdr_illisible)(code));
        }
        return Ok(Some(hdr::blanc_sdr_du_niveau(blanc.SDRWhiteLevel)));
    }
    Err((tr().capture.absent_de_la_configuration)(peripherique))
}

/// Les fenêtres visibles, de la plus en avant à la plus en arrière — l'ordre
/// d'`EnumWindows` —, celles des nôtres qui servent à capturer exceptées.
fn fenetres_a_l_ecran() -> Vec<Fenetre> {
    let nous = std::process::id();
    poignees()
        .into_iter()
        .filter_map(|hwnd| fenetre(hwnd, nous))
        .collect()
}

fn poignees() -> Vec<HWND> {
    unsafe extern "system" fn une(hwnd: HWND, donnees: LPARAM) -> BOOL {
        let liste = unsafe { &mut *(donnees.0 as *mut Vec<HWND>) };
        liste.push(hwnd);
        BOOL(1)
    }
    let mut poignees: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(une), LPARAM(&mut poignees as *mut Vec<HWND> as isize)) };
    poignees
}

fn fenetre(hwnd: HWND, nous: u32) -> Option<Fenetre> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        if nous != 0 && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0 {
            return None;
        }
        // Une fenêtre « masquée » par le gestionnaire de bureaux — une application du
        // Store suspendue, un autre bureau virtuel — est visible pour Windows et absente
        // de l'écran.
        let mut masquee = 0u32;
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut masquee as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
            && masquee != 0
        {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut cadre = RECT::default();
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut cadre as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
        .ok()?;
        let longueur = GetWindowTextLengthW(hwnd);
        let titre = (longueur > 0)
            .then(|| {
                let mut tampon = vec![0u16; longueur as usize + 1];
                let lus = GetWindowTextW(hwnd, &mut tampon);
                String::from_utf16_lossy(&tampon[..lus.max(0) as usize])
            })
            .filter(|t| !t.trim().is_empty());
        if nous != 0 && !se_choisit(pid == nous, titre.as_deref()) {
            return None;
        }
        Some(Fenetre {
            application: nom_d_application(pid),
            titre,
            cadre: rect(cadre),
        })
    }
}

/// Le nom d'une application pour l'utilisateur : la description de son exécutable
/// (« Microsoft Teams »), ou à défaut le nom du fichier (« ms-teams »).
fn nom_d_application(pid: u32) -> Option<String> {
    let chemin = unsafe {
        let processus = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut tampon = vec![0u16; 1024];
        let mut taille = tampon.len() as u32;
        let lu = QueryFullProcessImageNameW(
            processus,
            PROCESS_NAME_WIN32,
            PWSTR(tampon.as_mut_ptr()),
            &mut taille,
        );
        let _ = CloseHandle(processus);
        lu.ok()?;
        String::from_utf16_lossy(&tampon[..taille as usize])
    };
    description_du_fichier(&chemin).or_else(|| {
        std::path::Path::new(&chemin)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
    })
}

fn description_du_fichier(chemin: &str) -> Option<String> {
    let nom = HSTRING::from(chemin);
    unsafe {
        let taille = GetFileVersionInfoSizeW(&nom, None);
        if taille == 0 {
            return None;
        }
        let mut bloc = vec![0u8; taille as usize];
        GetFileVersionInfoW(&nom, None, taille, bloc.as_mut_ptr().cast()).ok()?;
        // La première langue déclarée, puis sa description.
        let mut traductions: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut longueur = 0u32;
        if !VerQueryValueW(
            bloc.as_ptr().cast(),
            &HSTRING::from("\\VarFileInfo\\Translation"),
            &mut traductions,
            &mut longueur,
        )
        .as_bool()
            || longueur < 4
        {
            return None;
        }
        let paire = std::slice::from_raw_parts(traductions as *const u16, 2);
        let cle = format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
            paire[0], paire[1]
        );
        let mut texte: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut caracteres = 0u32;
        if !VerQueryValueW(
            bloc.as_ptr().cast(),
            &HSTRING::from(cle),
            &mut texte,
            &mut caracteres,
        )
        .as_bool()
            || caracteres == 0
        {
            return None;
        }
        let texte = std::slice::from_raw_parts(texte as *const u16, caracteres as usize);
        let texte = String::from_utf16_lossy(texte)
            .trim_end_matches('\0')
            .trim()
            .to_owned();
        (!texte.is_empty()).then_some(texte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::nos_fenetres::{ACCUEIL, Ephemere};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP, WS_VISIBLE,
    };
    use windows::core::w;

    /// De vraies fenêtres de ce processus, lues par la vraie énumération (issue #78).
    #[test]
    fn nos_fenetres_de_travail_sont_parmi_celles_de_l_ecran() {
        let editeur = crate::textes::titre_de_fenetre("Essai de l'énumération");
        let vignette = Ephemere::Vignette.titre(1);
        let ouvertes: Vec<HWND> = [editeur.as_str(), ACCUEIL, &vignette]
            .iter()
            .map(|titre| unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    &HSTRING::from(*titre),
                    WS_POPUP | WS_VISIBLE,
                    10,
                    10,
                    300,
                    200,
                    None,
                    None,
                    None,
                    None,
                )
                .expect("une fenêtre s'ouvre")
            })
            .collect();
        let titres: Vec<_> = fenetres_a_l_ecran()
            .into_iter()
            .filter_map(|f| f.titre)
            .collect();
        for fenetre in ouvertes {
            let _ = unsafe { DestroyWindow(fenetre) };
        }
        assert!(titres.contains(&editeur), "l'éditeur manque : {titres:?}");
        assert!(!titres.iter().any(|t| t == ACCUEIL), "{titres:?}");
        assert!(!titres.contains(&vignette), "{titres:?}");
    }
}

pub(super) fn cibles() -> Vec<super::ciblee::Cible> {
    poignees()
        .into_iter()
        .filter_map(|hwnd| {
            let f = fenetre(hwnd, 0)?;
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
            Some(super::ciblee::Cible {
                // Une palette peut cacher la cible sans être une cible elle-même.
                id: if unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0
                {
                    String::new()
                } else {
                    (hwnd.0 as usize).to_string()
                },
                pid,
                application: f.application.unwrap_or_default(),
                titre: f.titre.unwrap_or_default(),
                cadre: f.cadre,
            })
        })
        .collect()
}

pub(super) fn bouton() -> Option<([f64; 2], bool)> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    Some((
        GraphicsCapture.pointeur()?,
        unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0,
    ))
}

pub(super) fn isoler(cible: &super::ciblee::Cible) -> Result<(ImageRvba, Option<f64>), String> {
    use windows_capture::window::Window;
    let hwnd = cible
        .id
        .parse::<usize>()
        .map_err(|_| tr().procedure.hors_perimetre)?;
    let fenetre = Window::from_raw_hwnd(hwnd as *mut std::ffi::c_void);
    if !fenetre.is_valid() || fenetre.process_id().ok() != Some(cible.pid) {
        return Err(tr().procedure.hors_perimetre.into());
    }
    let (vers, depuis) = mpsc::channel();
    let reglages = Settings::new(
        fenetre,
        CursorCaptureSettings::WithoutCursor,
        DrawBorderSettings::Default,
        SecondaryWindowSettings::Exclude,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Rgba8,
        vers,
    );
    let fil = std::thread::spawn(move || UneImage::start(reglages).map_err(|e| e.to_string()));
    let image = super::attendre(&depuis, fil, Duration::from_secs(10))?;
    let echelle = dimensions_cible(cible).map(|(_, k)| k);
    let image = ImageRvba::new(image.largeur, image.hauteur, image.octets);
    Ok((image.map_err(|e| e.to_string())?, echelle))
}

pub(super) fn dimensions_cible(cible: &super::ciblee::Cible) -> Option<([u32; 2], f64)> {
    let hwnd = HWND(cible.id.parse::<usize>().ok()? as *mut std::ffi::c_void);
    let ppp = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) };
    let [_, _, l, h] = cible.cadre;
    (ppp > 0).then_some(([l as u32, h as u32], ppp as f64 / 96.))
}

pub(super) fn pilotage() -> bool {
    true
}
pub(super) fn avancer(
    c: &super::ciblee::Cible,
    point: [f64; 2],
    horizontal: bool,
    pas: i32,
) -> bool {
    use windows::Win32::{
        Foundation::{LPARAM, POINT, WPARAM},
        UI::WindowsAndMessaging::{
            GA_ROOT, GetAncestor, PostMessageW, WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WindowFromPoint,
        },
    };
    let p = POINT {
        x: point[0].round() as i32,
        y: point[1].round() as i32,
    };
    if i16::try_from(p.x).is_err() || i16::try_from(p.y).is_err() {
        return false;
    }
    // Destinataire explicite, jamais d'événement global sous le curseur.
    unsafe {
        let enfant = WindowFromPoint(p);
        if enfant.0.is_null() {
            return false;
        }
        let racine = GetAncestor(enfant, GA_ROOT);
        let mut pid = 0;
        GetWindowThreadProcessId(enfant, Some(&mut pid));
        if pid != c.pid || Some(racine.0 as usize) != c.id.parse::<usize>().ok() {
            return false;
        }
        let distance = if horizontal { 120 * pas } else { -120 * pas };
        let position = (p.x as u16 as u32) | ((p.y as u16 as u32) << 16);
        PostMessageW(
            Some(enfant),
            if horizontal {
                WM_MOUSEHWHEEL
            } else {
                WM_MOUSEWHEEL
            },
            WPARAM((distance as u16 as usize) << 16),
            LPARAM(position as isize),
        )
        .is_ok()
    }
}
