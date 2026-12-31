//! Les gestes que la boîte à outils ne sait pas faire seule : l'icône dans la barre des menus
//! ou la zone de notification, le glisser-déposer d'un fichier, les fenêtres de sélection
//! au-dessus de tout, l'ouverture d'un dossier, l'attribut « caché » de Windows.
//!
//! Sous Linux, l'icône et le glisser n'existent pas : les deux bibliothèques qui les
//! portent demandent GTK. L'accueil y reste à l'écran, et on quitte en le fermant.

use std::path::Path;

/// La densité d'un écran à 1×, en pixels par pouce, telle que les applications du système la
/// supposent à une image qui n'en dit pas : 72 sous macOS, 96 sous Windows — et sous Linux,
/// où la capture factice suit Windows. Une capture d'un écran à 2× en vaut le double
/// (ADR 0028).
pub const PPP_DE_BASE: f64 = if cfg!(target_os = "macos") {
    72.0
} else {
    96.0
};

/// Sous Windows, déclare le processus conscient de la densité de chaque écran. À faire en
/// tout premier : le système n'accepte ce réglage qu'en début de vie du processus, et une
/// fenêtre créée avant serait étirée — l'image figée floue sur un écran à 150 %. L'erreur
/// rendue est celle du système : la phrase qui l'encadre se dit une fois la langue connue.
#[cfg(target_os = "windows")]
pub fn densite_par_ecran() -> Result<(), String> {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "windows"))]
pub fn densite_par_ecran() -> Result<(), String> {
    Ok(())
}

/// Sous macOS : sans icône dans le Dock tant que seul l'accueil, la vignette ou la
/// sélection sont là ; avec, quand l'éditeur est ouvert — une fenêtre qu'on veut retrouver
/// par ⌘⇥.
#[cfg(target_os = "macos")]
pub fn dans_le_dock(oui: bool) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    let Some(fil) = MainThreadMarker::new() else {
        return;
    };
    let politique = if oui {
        NSApplicationActivationPolicy::Regular
    } else {
        NSApplicationActivationPolicy::Accessory
    };
    NSApplication::sharedApplication(fil).setActivationPolicy(politique);
}

#[cfg(not(target_os = "macos"))]
pub fn dans_le_dock(_oui: bool) {}

/// Sous macOS, met l'application au premier plan : une application sans icône dans le Dock
/// ne reçoit pas le clavier — `Échap` irait à l'application d'avant.
#[cfg(target_os = "macos")]
pub fn au_premier_plan() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    if let Some(fil) = MainThreadMarker::new() {
        #[allow(deprecated)]
        NSApplication::sharedApplication(fil).activateIgnoringOtherApps(true);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn au_premier_plan() {}

/// L'application qui avait la main au moment d'un raccourci, pour la lui rendre quand la
/// capture ne montre aucune fenêtre (issue #34, ADR 0035) : « zone puis copier », puis ⌘V,
/// colle là où l'on était. Sous macOS seulement : une application sans icône dans le Dock y
/// garde la main après avoir fermé ses fenêtres ; Windows et Linux la rendent d'eux-mêmes.
#[cfg(target_os = "macos")]
pub struct AppliDAvant(objc2::rc::Retained<objc2_app_kit::NSRunningApplication>);

#[cfg(not(target_os = "macos"))]
pub struct AppliDAvant;

/// L'application au premier plan, si ce n'est pas celle-ci.
#[cfg(target_os = "macos")]
pub fn appli_au_premier_plan() -> Option<AppliDAvant> {
    use objc2_app_kit::{NSRunningApplication, NSWorkspace};
    let appli = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let moi = NSRunningApplication::currentApplication();
    (appli.processIdentifier() != moi.processIdentifier()).then_some(AppliDAvant(appli))
}

#[cfg(not(target_os = "macos"))]
pub fn appli_au_premier_plan() -> Option<AppliDAvant> {
    None
}

/// Rend la main à l'application qui l'avait. Celle-ci étant au premier plan, macOS l'accepte.
#[cfg(target_os = "macos")]
pub fn rendre_la_main(appli: Option<AppliDAvant>) {
    use objc2_app_kit::NSApplicationActivationOptions;
    if let Some(AppliDAvant(appli)) = appli {
        #[allow(deprecated)]
        appli.activateWithOptions(NSApplicationActivationOptions::empty());
    }
}

#[cfg(not(target_os = "macos"))]
pub fn rendre_la_main(_appli: Option<AppliDAvant>) {}

// --- La barre de titre (issue #16, ADR 0021) ------------------------------------------------

/// Là où finissent les boutons de la fenêtre de macOS — fermer, réduire, agrandir —, en
/// points depuis le bord gauche, tels que macOS les a posés ; 0 tant qu'aucune fenêtre n'a
/// été fondue. Ranger les bits d'un `f32` dans un atomique évite un verrou.
static FIN_DES_FEUX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Le retrait que la barre d'outils laisse aux boutons de la fenêtre, sous macOS : là où
/// ils finissent, plus l'écart que macOS met entre eux et le premier élément de sa barre
/// (17,5 pt, relevé sur macOS 27). Avant qu'une fenêtre ait été fondue, la valeur relevée.
pub fn retrait_des_feux() -> f32 {
    let fin = f32::from_bits(FIN_DES_FEUX.load(std::sync::atomic::Ordering::Relaxed));
    (if fin > 0.0 { fin } else { 79.0 }) + 13.0
}

/// Sous macOS, fond la barre de titre dans la tête des fenêtres qui le demandent — celles dont le
/// contenu passe sous la barre de titre : la bibliothèque, les réglages, l'accueil, l'éditeur.
/// Une barre d'outils vide, au style « unifié », donne à la barre de titre 52 points de haut, et y centre les
/// boutons de la fenêtre ; egui dessine la tête dessous.
/// Une fenêtre déjà fondue n'est pas reprise : l'appeler à chaque passe ne coûte presque
/// rien.
#[cfg(target_os = "macos")]
pub fn fondre_les_barres_de_titre() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSToolbar, NSWindowButton, NSWindowStyleMask, NSWindowTitleVisibility,
        NSWindowToolbarStyle,
    };
    let Some(fil) = MainThreadMarker::new() else {
        return;
    };
    for fenetre in NSApplication::sharedApplication(fil).windows().iter() {
        if !fenetre
            .styleMask()
            .contains(NSWindowStyleMask::FullSizeContentView)
            || fenetre.toolbar().is_some()
        {
            continue;
        }
        let barre = NSToolbar::new(fil);
        fenetre.setToolbar(Some(&barre));
        fenetre.setToolbarStyle(NSWindowToolbarStyle::Unified);
        fenetre.setTitlebarAppearsTransparent(true);
        fenetre.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        if let Some(agrandir) = fenetre.standardWindowButton(NSWindowButton::ZoomButton) {
            let cadre = agrandir.convertRect_toView(agrandir.bounds(), None);
            let fin = (cadre.origin.x + cadre.size.width) as f32;
            FIN_DES_FEUX.store(fin.to_bits(), std::sync::atomic::Ordering::Relaxed);
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn fondre_les_barres_de_titre() {}

/// Un double-clic sur la barre de titre : sous macOS, ce que le réglage « Double-cliquer
/// sur la barre de titre d'une fenêtre pour… » demande — agrandir, réduire, ou rien.
pub fn double_clic_sur_la_barre_de_titre(ctx: &eframe::egui::Context) {
    use eframe::egui::ViewportCommand;
    #[cfg(target_os = "macos")]
    let action = {
        use objc2_foundation::{NSString, NSUserDefaults};
        NSUserDefaults::standardUserDefaults()
            .stringForKey(&NSString::from_str("AppleActionOnDoubleClick"))
            .map(|s| s.to_string())
    };
    #[cfg(not(target_os = "macos"))]
    let action: Option<String> = None;
    match action.as_deref() {
        Some("Minimize") => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
        Some("None") => {}
        _ => {
            let agrandie = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!agrandie));
        }
    }
}

/// Sous Windows 11, peint la barre de titre de chaque fenêtre de l'application de la couleur
/// de sa barre d'outils, et son titre de son encre : la barre de titre et la barre d'outils
/// ne font qu'une, comme dans l'Outil Capture ou Paint. Windows 10 ignore la demande ; la
/// barre garde alors sa couleur. Les fenêtres déjà peintes de ces couleurs ne sont pas
/// reprises.
#[cfg(target_os = "windows")]
pub fn accorder_les_barres_de_titre(fond: eframe::egui::Color32, encre: eframe::egui::Color32) {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{
        DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DwmSetWindowAttribute,
    };
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId};
    use windows::core::BOOL;

    static PEINTES: Mutex<Option<HashMap<isize, (u32, u32)>>> = Mutex::new(None);

    unsafe extern "system" fn une(hwnd: HWND, donnees: LPARAM) -> BOOL {
        let mut processus = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut processus)) };
        if processus == std::process::id() {
            let fenetres = unsafe { &mut *(donnees.0 as *mut Vec<HWND>) };
            fenetres.push(hwnd);
        }
        BOOL(1)
    }
    let mut fenetres: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(une), LPARAM(&mut fenetres as *mut Vec<HWND> as isize)) };
    // COLORREF : 0x00BBGGRR.
    let colorref = |c: eframe::egui::Color32| {
        u32::from(c.r()) | u32::from(c.g()) << 8 | u32::from(c.b()) << 16
    };
    let voulu = (colorref(fond), colorref(encre));
    let mut peintes = PEINTES.lock().unwrap_or_else(|e| e.into_inner());
    let peintes = peintes.get_or_insert_with(HashMap::new);
    for hwnd in fenetres {
        if peintes.get(&(hwnd.0 as isize)) == Some(&voulu) {
            continue;
        }
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR,
                (&voulu.0 as *const u32).cast(),
                4,
            );
            let _ =
                DwmSetWindowAttribute(hwnd, DWMWA_TEXT_COLOR, (&voulu.1 as *const u32).cast(), 4);
        }
        peintes.insert(hwnd.0 as isize, voulu);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn accorder_les_barres_de_titre(_fond: eframe::egui::Color32, _encre: eframe::egui::Color32) {}

// --- La vignette en carte (issue #39, ADR 0030) ---------------------------------------------

/// La forme de la fenêtre principale : la carte de la vignette, `Some(refaire_l_ombre)`, ou
/// une fenêtre ordinaire, l'accueil, `None`. La fenêtre a la taille de la carte ; ses coins
/// et son ombre sont ceux du système :
/// - sous Windows 11, DWM arrondit les coins et pose l'ombre ;
/// - sous macOS, le calque de la vue arrondit les coins, et la fenêtre, rendue non opaque,
///   prend l'ombre de leur forme — que macOS ne recalcule que si on le lui demande ;
/// - ailleurs, la carte garde ses angles droits.
/// Appelée à chaque passe : elle ne refait que ce qui change.
#[cfg(target_os = "macos")]
pub fn en_carte(fenetre: &impl raw_window_handle::HasWindowHandle, carte: Option<bool>) {
    let Ok(poignee) = fenetre.window_handle() else {
        return;
    };
    let raw_window_handle::RawWindowHandle::AppKit(brute) = poignee.as_raw() else {
        return;
    };
    // La vue de la fenêtre d'egui, vivante tant que la fenêtre l'est : toute la passe.
    let vue: &objc2_app_kit::NSView = unsafe { brute.ns_view.cast().as_ref() };
    forme_de_la_vue(vue, carte);
}

/// La forme que [`en_carte`] donne à la fenêtre de `vue`.
#[cfg(target_os = "macos")]
pub fn forme_de_la_vue(vue: &objc2_app_kit::NSView, carte: Option<bool>) {
    use objc2_app_kit::NSColor;
    let Some(fenetre) = vue.window() else {
        return;
    };
    vue.setWantsLayer(true);
    let Some(calque) = vue.layer() else {
        return;
    };
    let rayon = if carte.is_some() {
        crate::carte::RAYON_MACOS
    } else {
        0.0
    };
    if calque.cornerRadius() != rayon {
        calque.setCornerRadius(rayon);
        calque.setCornerCurve(unsafe { objc2_quartz_core::kCACornerCurveContinuous });
        calque.setMasksToBounds(carte.is_some());
        // Un liseré gris à demi transparent : il se voit sur une capture claire comme sur
        // une sombre, comme le bord d'une fenêtre de macOS.
        let liseret = carte.map(|_| objc2_core_graphics::CGColor::new_generic_gray(0.5, 0.35));
        calque.setBorderColor(liseret.as_deref());
        calque.setBorderWidth(if carte.is_some() {
            1.0 / fenetre.backingScaleFactor()
        } else {
            0.0
        });
        fenetre.setOpaque(carte.is_none());
        let fond = if carte.is_some() {
            NSColor::clearColor()
        } else {
            NSColor::windowBackgroundColor()
        };
        fenetre.setBackgroundColor(Some(&fond));
        fenetre.setHasShadow(true);
        fenetre.invalidateShadow();
    } else if carte == Some(true) {
        fenetre.invalidateShadow();
    }
}

/// Sous Windows 11, arrondit les coins de la fenêtre principale même sans bordure — la
/// vignette —, comme Windows arrondit les siennes, avec son ombre.
#[cfg(target_os = "windows")]
fn arrondir_les_coins(fenetre: &impl raw_window_handle::HasWindowHandle) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DwmSetWindowAttribute,
    };
    let Ok(poignee) = fenetre.window_handle() else {
        return;
    };
    let raw_window_handle::RawWindowHandle::Win32(w) = poignee.as_raw() else {
        return;
    };
    let hwnd = HWND(w.hwnd.get() as *mut std::ffi::c_void);
    let preference = DWMWCP_ROUND;
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&preference as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };
}

#[cfg(target_os = "windows")]
pub fn en_carte(fenetre: &impl raw_window_handle::HasWindowHandle, carte: Option<bool>) {
    if carte.is_some() {
        arrondir_les_coins(fenetre);
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn en_carte<T>(_fenetre: &T, _carte: Option<bool>) {}

// --- Les fenêtres que Wayland ne laisse pas mener (issue #82, ADR 0057) ------------------

/// L'identifiant de nos fenêtres : celui du fichier `.desktop`, d'où le bureau tire leur nom
/// et leur icône, et ce que reconnaissent les règles posées à Hyprland.
pub const APPLICATION: &str = "capture-craft";

/// Le rayon des coins que le système donne à une carte, là où egui doit les suivre.
pub const RAYON_DES_CARTES: u8 = 12;

/// Le système sait-il faire d'une petite fenêtre ce qu'on lui demande : sa forme, son opacité,
/// son menu ? Sous Linux, Hyprland le sait.
pub fn fenetres_du_systeme() -> bool {
    #[cfg(target_os = "linux")]
    return crate::linux::hyprland::present();
    #[cfg(not(target_os = "linux"))]
    cfg!(any(target_os = "macos", target_os = "windows"))
}

/// Le système range-t-il les grandes fenêtres côte à côte, sous celles qui flottent ? L'accueil,
/// qui flotte, couvrirait alors toujours l'éditeur.
pub fn fenetres_en_mosaique() -> bool {
    cfg!(target_os = "linux") && fenetres_du_systeme()
}

/// Prépare le système à recevoir nos fenêtres, avant d'ouvrir la première.
pub fn preparer_les_fenetres() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        return crate::linux::hyprland::installer_les_regles();
    }
    Ok(())
}

/// Prépare le système à ouvrir chaque fenêtre de sélection sur son écran, et à donner le
/// clavier à celle de l'écran du pointeur, `du_pointeur`-ième de la liste.
pub fn preparer_la_selection<'a>(
    ecrans: impl Iterator<Item = &'a crate::capture::Ecran>,
    du_pointeur: usize,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        use crate::linux::hyprland;
        // La capture factice invente les siens.
        let connus = hyprland::moniteurs()?;
        return hyprland::preparer_la_selection(
            ecrans
                .enumerate()
                .filter(|(_, e)| connus.iter().any(|m| m.nom == e.nom))
                .map(|(i, e)| (e.rang, e.nom.as_str(), i == du_pointeur)),
        );
    }
    let _ = (ecrans, du_pointeur);
    Ok(())
}

/// Les fenêtres de sélection sont ouvertes : elles se voient, et le clavier est à celle de
/// `ecran`, celui du pointeur, ou à celle d'un autre écran. Rend vrai si le système peut encore y
/// toucher, et qu'il faut le redire à la passe suivante.
pub fn tenir_la_selection(ecran: &crate::capture::Ecran) -> bool {
    #[cfg(target_os = "linux")]
    return crate::linux::hyprland::tenir_la_selection(ecran.rang);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = ecran;
        false
    }
}

/// La sélection est finie : rend le bureau comme il était, avant qu'une autre fenêtre s'ouvre.
pub fn fermer_la_selection() {
    #[cfg(target_os = "linux")]
    crate::linux::hyprland::fermer_la_selection();
}

/// On annote sur l'écran `rang` la capture qu'on y a prise (ADR 0060) : la sélection se ferme
/// sur les autres, et y rend le bureau.
pub fn ne_garder_que(_rang: usize) {
    #[cfg(target_os = "linux")]
    crate::linux::hyprland::ne_garder_que(_rang);
}

/// Donne le clavier à `fenetre`, celle de l'écran figé. Sous Hyprland, [`ne_garder_que`] l'a
/// fait : viser une fenêtre d'un espace spécial l'amènerait sur l'écran actif.
pub fn donner_le_clavier(ctx: &eframe::egui::Context, fenetre: eframe::egui::ViewportId) {
    if !cfg!(target_os = "linux") {
        ctx.send_viewport_cmd_to(fenetre, eframe::egui::ViewportCommand::Focus);
    }
}

/// Montre l'accueil ou le cache, là où egui n'y peut rien. Rend faux si c'est à egui de le
/// faire.
pub fn montrer_l_accueil(oui: bool) -> bool {
    #[cfg(target_os = "linux")]
    {
        use crate::capture::nos_fenetres::ACCUEIL;
        use crate::linux::hyprland;
        if oui {
            hyprland::ne_plus_ouvrir_l_accueil_cache();
            hyprland::montrer(ACCUEIL, false)
        } else {
            hyprland::cacher(ACCUEIL) || hyprland::ouvrir_l_accueil_cache()
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = oui;
        false
    }
}

/// Montre l'accueil devant tout, à côté de `zone`, dans le repère des écrans, là où egui ne le
/// peut pas ; rend la place où le tenir. Rien ailleurs : c'est à egui de le faire.
pub fn montrer_l_accueil_a_cote(zone: [f64; 4], taille: [f64; 2]) -> Option<[f64; 2]> {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        use crate::capture::nos_fenetres::ACCUEIL;
        return crate::linux::hyprland::montrer_a_cote(ACCUEIL, zone, taille);
    }
    let _ = (zone, taille);
    None
}

/// Où ouvrir une fenêtre de cette `taille` à côté de `zone`, là où l'application la place.
pub fn place_a_cote(zone: [f64; 4], taille: [f64; 2]) -> Option<[f64; 2]> {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        return crate::linux::hyprland::a_cote(zone, taille);
    }
    let _ = (zone, taille);
    None
}

/// L'accueil n'a plus à rester devant.
pub fn ne_plus_tenir_l_accueil_devant() {
    #[cfg(target_os = "linux")]
    crate::linux::hyprland::tenir_devant(crate::capture::nos_fenetres::ACCUEIL, false);
}

/// Amène notre fenêtre `id` là où l'on est, et lui donne le clavier : sous Hyprland, une fenêtre
/// restée sur un autre espace n'en vient pas d'elle-même.
pub fn amener(ctx: &eframe::egui::Context, id: eframe::egui::ViewportId) {
    #[cfg(target_os = "linux")]
    if let Some(titre) = ctx.input(|i| i.raw.viewports.get(&id).and_then(|v| v.title.clone())) {
        crate::linux::hyprland::amener(&titre);
    }
    ctx.send_viewport_cmd_to(id, eframe::egui::ViewportCommand::Focus);
}

/// Écarte notre fenêtre `id` avant une prise demandée depuis elle, et dit combien de temps
/// attendre de plus que ce qu'on laisse à toute fenêtre pour disparaître. À défaire par
/// [`ramener`], quoi qu'il arrive de la prise.
pub fn ecarter(ctx: &eframe::egui::Context, id: eframe::egui::ViewportId) -> std::time::Duration {
    // Wayland ne cache pas une fenêtre : la prise montrait la nôtre.
    #[cfg(target_os = "linux")]
    if let Some(attente) = ctx
        .input(|i| i.raw.viewports.get(&id).and_then(|v| v.title.clone()))
        .and_then(|titre: String| crate::linux::hyprland::ecarter(&titre))
    {
        return attente;
    }
    ctx.send_viewport_cmd_to(id, eframe::egui::ViewportCommand::Visible(false));
    std::time::Duration::ZERO
}

/// Remontre la fenêtre écartée, là où elle était.
pub fn ramener(ctx: &eframe::egui::Context, id: eframe::egui::ViewportId) {
    #[cfg(target_os = "linux")]
    crate::linux::hyprland::ramener();
    ctx.send_viewport_cmd_to(id, eframe::egui::ViewportCommand::Visible(true));
}

/// Un panneau flottant titré `titre`, à demander à chaque passe où il se montre. Sous Wayland, une
/// fenêtre ne peut demander ni à flotter ni à rester `devant` : c'est annoncé à Hyprland, qui ne
/// reconnaît les nôtres qu'au nom de l'application.
pub fn panneau(titre: &str, devant: bool) -> eframe::egui::ViewportBuilder {
    use eframe::egui::{ViewportBuilder, WindowLevel};
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        crate::linux::hyprland::tenir_un_panneau(titre, devant);
    }
    ViewportBuilder::default()
        .with_title(titre)
        .with_app_id(APPLICATION)
        .with_window_level(if devant {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        })
}

/// Montre ou cache la fenêtre d'une épingle, là où egui n'y peut rien. Rend faux s'il faut y
/// revenir : sa fenêtre n'est pas encore là.
pub fn montrer_une_epingle(titre: &str, oui: bool) -> bool {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        use crate::linux::hyprland;
        return if oui {
            hyprland::montrer(titre, true)
        } else {
            hyprland::cacher(titre)
        };
    }
    let _ = (titre, oui);
    true
}

/// Déplace de `de` points la fenêtre titrée `titre`, là où le système ne dit pas à egui où elle
/// est. Rend faux si c'est à egui de le faire.
pub fn decaler(titre: &str, de: [f32; 2]) -> bool {
    #[cfg(target_os = "linux")]
    return crate::linux::hyprland::decaler(titre, de.map(f64::from));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (titre, de);
        false
    }
}

#[cfg(target_os = "linux")]
pub use crate::linux::hyprland::Suivi;

/// Ailleurs, egui place la fenêtre lui-même : il n'y a rien à suivre.
#[cfg(not(target_os = "linux"))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Suivi;

/// Tient la fenêtre titrée `titre` à `place`, dans le repère des écrans, là où egui ne le peut
/// pas. `clavier` : elle le prend en s'ouvrant. À appeler à chaque passe, avant de la montrer ;
/// rend vrai s'il faut y revenir.
pub fn tenir_a(titre: &str, place: [f64; 2], clavier: bool, suivi: &mut Suivi) -> bool {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        return crate::linux::hyprland::tenir_a(titre, place, clavier, suivi);
    }
    let _ = (titre, place, clavier, suivi);
    false
}

/// Tient la fenêtre titrée `titre` à `taille`, en points, là où le système ne suit pas egui. À
/// appeler à chaque passe, avant [`tenir_a`] ; rend vrai s'il faut y revenir.
pub fn tenir_la_taille(titre: &str, taille: [f64; 2], suivi: &mut Suivi) -> bool {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        return crate::linux::hyprland::tenir_la_taille(titre, taille, suivi);
    }
    let _ = (titre, taille, suivi);
    false
}

/// À appeler avant de donner une autre taille à la fenêtre titrée `titre`, pour que
/// [`tenir_la_taille`] garde son coin.
pub fn retenir_le_coin(titre: &str, suivi: &mut Suivi) {
    #[cfg(target_os = "linux")]
    if crate::linux::hyprland::present() {
        crate::linux::hyprland::retenir_le_coin(titre, suivi);
    }
    let _ = (titre, suivi);
}

/// Montre le menu ouvert par [`menu_contextuel`], là où c'est une fenêtre à nous.
pub fn montrer_le_menu(ctx: &eframe::egui::Context) {
    #[cfg(target_os = "linux")]
    crate::linux::menu::montrer(ctx);
    #[cfg(not(target_os = "linux"))]
    let _ = ctx;
}

/// Ajoute à l'entrée d'une fenêtre ce que winit ne dit pas : sous Wayland, les fichiers qui
/// glissent au-dessus d'elle, et ceux qu'on y lâche.
pub fn completer_l_entree(ctx: &eframe::egui::Context, entree: &mut eframe::egui::RawInput) {
    #[cfg(target_os = "linux")]
    crate::linux::glisser::completer_l_entree(ctx, entree);
    rendre_le_relache(ctx, entree);
}

/// La clef d'un glisser parti d'une fenêtre, dans la mémoire d'egui.
fn glisser_parti(fenetre: eframe::egui::ViewportId) -> eframe::egui::Id {
    eframe::egui::Id::unique(("glisser-parti", fenetre))
}

/// Un glisser vient de partir de la fenêtre de `ctx`. Le système garde le bouton jusqu'au
/// dépôt et n'en dit pas le relâché à la fenêtre : egui croirait la carte toujours tenue, et le
/// geste suivant sur elle n'en commencerait pas un — un glisser sur deux restait sans effet,
/// sans un mot. [`rendre_le_relache`] le lui dit à la passe suivante.
fn attendre_le_relache(ctx: &eframe::egui::Context) {
    let clef = glisser_parti(ctx.viewport_id());
    ctx.data_mut(|d| d.insert_temp(clef, true));
    ctx.request_repaint();
}

/// Le relâché d'un glisser parti de cette fenêtre, avant ce qui vient d'arriver. S'il finit par
/// venir du système aussi, il ne change plus rien.
fn rendre_le_relache(ctx: &eframe::egui::Context, entree: &mut eframe::egui::RawInput) {
    use eframe::egui::{Event, Modifiers, PointerButton};
    let clef = glisser_parti(entree.viewport_id);
    if ctx.data_mut(|d| d.remove_temp::<bool>(clef)).is_none() {
        return;
    }
    let (la, place) = ctx.input_for(entree.viewport_id, |i| {
        (i.pointer.has_pointer(), i.pointer.interact_pos())
    });
    let relache = Event::PointerButton {
        pos: place.unwrap_or_default(),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    };
    // Relâcher pose le pointeur à cet endroit : parti, il doit le rester.
    let parti = (!la).then_some(Event::PointerGone);
    entree
        .events
        .splice(0..0, std::iter::once(relache).chain(parti));
}

/// Le rayon des coins des fenêtres qu'on capture, en points.
pub fn rayon_des_fenetres() -> f32 {
    #[cfg(target_os = "linux")]
    if let Some(rayon) = crate::linux::hyprland::rayon_des_fenetres() {
        return rayon;
    }
    crate::cadres::RAYON_DES_FENETRES
}

/// La forme de carte, comme [`en_carte`], pour la fenêtre fille titrée `titre` : une carte de
/// la pile (issue #40). Rien tant que la fenêtre n'existe pas — eframe ne la crée qu'après la
/// passe qui la montre. Sous macOS, la carte voit aussi le pointeur sans avoir le clavier :
/// celle d'une capture faite pour le presse-papiers ne le prend pas (issue #73).
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn carte_par_titre(titre: &str, refaire_l_ombre: bool) {
    if let Ok(poignee) = Poignee::de_la_fenetre(titre) {
        en_carte(&poignee, Some(refaire_l_ombre));
        #[cfg(target_os = "macos")]
        suivre_le_pointeur_sans_le_clavier(&poignee._vue);
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn carte_par_titre(_titre: &str, _refaire_l_ombre: bool) {}

// --- L'image épinglée (issue #36, ADR 0038) ----------------------------------------------

/// La forme d'une épingle, pour la fenêtre fille titrée `titre` : ses coins, sa bordure, son
/// ombre, son opacité. Rien tant que la fenêtre n'existe pas.
///
/// - sous macOS, le calque de la vue arrondit les coins et porte la bordure ; la fenêtre,
///   non opaque, prend ou non l'ombre de leur forme, et l'opacité demandée ;
/// - sous Windows 11, DWM arrondit les coins et pose la bordure ; l'ombre est celle que DWM
///   donne à une fenêtre sans bordure dont le cadre s'étend d'un pixel dans la fenêtre ;
///   l'opacité est celle d'une fenêtre « layered ». Verrouillée, winit la rend « layered »
///   sans opacité, et la reprend à nu en la déverrouillant : l'opacité se repose après.
#[cfg(target_os = "macos")]
pub fn epingle_par_titre(titre: &str, allure: &crate::epingle::Allure) {
    use objc2_app_kit::NSColor;
    let Ok(poignee) = Poignee::de_la_fenetre(titre) else {
        return;
    };
    let vue = &poignee._vue;
    let Some(fenetre) = vue.window() else {
        return;
    };
    vue.setWantsLayer(true);
    let Some(calque) = vue.layer() else {
        return;
    };
    calque.setCornerRadius(if allure.coins {
        crate::carte::RAYON_MACOS
    } else {
        0.0
    });
    calque.setCornerCurve(unsafe { objc2_quartz_core::kCACornerCurveContinuous });
    calque.setMasksToBounds(true);
    let bordure = allure
        .bordure
        .then(|| objc2_core_graphics::CGColor::new_generic_gray(0.55, 1.0));
    calque.setBorderColor(bordure.as_deref());
    calque.setBorderWidth(if allure.bordure { 1.0 } else { 0.0 });
    fenetre.setOpaque(false);
    fenetre.setBackgroundColor(Some(&NSColor::clearColor()));
    fenetre.setHasShadow(allure.ombre);
    fenetre.setAlphaValue(f64::from(allure.opacite.clamp(0.0, 1.0)));
    fenetre.invalidateShadow();
}

#[cfg(target_os = "windows")]
pub fn epingle_par_titre(titre: &str, allure: &crate::epingle::Allure) {
    use windows::Win32::Foundation::COLORREF;
    use windows::Win32::Graphics::Dwm::{
        DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
    };
    use windows::Win32::UI::Controls::MARGINS;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongW, LWA_ALPHA, LWA_COLORKEY, SetLayeredWindowAttributes,
        SetWindowLongW, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };
    let Ok(poignee) = Poignee::de_la_fenetre(titre) else {
        return;
    };
    let hwnd = poignee.hwnd();
    // Épinglée où elle était, l'image y est au pixel (issue #84). Son ombre vient des marges
    // posées plus bas, pas de la ligne que winit prend.
    montrer_ligne_pour_ligne(hwnd);
    let coins: DWM_WINDOW_CORNER_PREFERENCE = if allure.coins {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    // 0x00BBGGRR : un gris moyen, qui se voit sur une capture claire comme sur une sombre.
    let bordure: u32 = if allure.bordure {
        0x008C_8C8C
    } else {
        DWMWA_COLOR_NONE
    };
    let cadre = if allure.ombre { 1 } else { 0 };
    let marges = MARGINS {
        cxLeftWidth: cadre,
        cxRightWidth: cadre,
        cyTopHeight: cadre,
        cyBottomHeight: cadre,
    };
    let alpha = (allure.opacite.clamp(0.0, 1.0) * 255.0).round() as u8;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&coins as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&bordure as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmExtendFrameIntoClientArea(hwnd, &marges);
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if alpha < 255 || allure.verrouillee || allure.contours {
            if style & WS_EX_LAYERED.0 == 0 {
                SetWindowLongW(hwnd, GWL_EXSTYLE, (style | WS_EX_LAYERED.0) as i32);
            }
            let _ = SetLayeredWindowAttributes(
                hwnd,
                COLORREF(0xff00ff),
                alpha,
                if allure.contours {
                    LWA_ALPHA | LWA_COLORKEY
                } else {
                    LWA_ALPHA
                },
            );
        } else if style & WS_EX_LAYERED.0 != 0 && style & WS_EX_TRANSPARENT.0 == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, (style & !WS_EX_LAYERED.0) as i32);
        }
    }
}

/// Sous Linux, Hyprland arrondit les coins, pose l'ombre et l'opacité ; egui dessine la
/// bordure. Hors de Hyprland, l'épingle reste opaque et à angles droits, sans ombre.
#[cfg(target_os = "linux")]
pub fn epingle_par_titre(titre: &str, allure: &crate::epingle::Allure) {
    use crate::linux::hyprland::{Parure, parer};
    parer(
        titre,
        &Parure {
            rayon: if allure.coins {
                RAYON_DES_CARTES.into()
            } else {
                0
            },
            ombre: allure.ombre,
            opacite: allure.opacite.clamp(0.0, 1.0),
            traversable: allure.verrouillee,
        },
    );
}

/// Un élément de menu : un choix, coché ou non s'il se coche, un sous-menu, un séparateur.
#[derive(Clone, Debug, PartialEq)]
pub enum ElementDeMenu {
    Choix {
        id: String,
        texte: String,
        coche: Option<bool>,
        /// Grisé quand faux.
        actif: bool,
        /// Le raccourci qui fait la même chose, montré à droite (issue #61).
        raccourci: Option<crate::raccourci::Declencheur>,
    },
    Sous {
        texte: String,
        elements: Vec<ElementDeMenu>,
    },
    Separateur,
}

/// Ouvre le menu du système fait de `elements` sous le pointeur, sur la fenêtre fille titrée
/// `titre`, et ne rend la main qu'une fois fermé. Le choix fait n'est pas rendu ici : il
/// arrive par [`choix_des_menus`], comme ceux du menu de l'icône.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn menu_contextuel(titre: &str, elements: &[ElementDeMenu]) -> Result<(), String> {
    use tray_icon::menu::ContextMenu;
    let menu = construire_le_menu(elements)?;
    let poignee = Poignee::de_la_fenetre(titre)?;
    // La vue et la fenêtre sont tenues par la poignée tout le temps du menu.
    #[cfg(target_os = "macos")]
    unsafe {
        menu.show_context_menu_for_nsview(poignee.vue.as_ptr().cast_const(), None);
    }
    #[cfg(target_os = "windows")]
    unsafe {
        menu.show_context_menu_for_hwnd(poignee.0.get(), None);
    }
    Ok(())
}

/// Sous Linux, une fenêtre à nous : la main est rendue aussitôt, et la fenêtre principale
/// montre le menu ([`montrer_le_menu`]).
#[cfg(target_os = "linux")]
pub fn menu_contextuel(_titre: &str, elements: &[ElementDeMenu]) -> Result<(), String> {
    crate::linux::menu::ouvrir(elements)
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn remplir_le_menu(
    ajouter: &dyn Fn(&dyn tray_icon::menu::IsMenuItem) -> Result<(), String>,
    elements: &[ElementDeMenu],
) -> Result<(), String> {
    use tray_icon::menu::{CheckMenuItem, MenuItem, PredefinedMenuItem, Submenu};
    for element in elements {
        match element {
            ElementDeMenu::Choix {
                id,
                texte,
                coche: None,
                actif,
                raccourci,
            } => {
                let (texte, equivalent) = texte_et_equivalent(texte, *raccourci);
                ajouter(&MenuItem::with_id(id.as_str(), texte, *actif, equivalent))?
            }
            ElementDeMenu::Choix {
                id,
                texte,
                coche: Some(coche),
                actif,
                raccourci,
            } => {
                let (texte, equivalent) = texte_et_equivalent(texte, *raccourci);
                ajouter(&CheckMenuItem::with_id(
                    id.as_str(),
                    texte,
                    *actif,
                    *coche,
                    equivalent,
                ))?
            }
            ElementDeMenu::Sous { texte, elements } => {
                let sous = Submenu::new(texte_pour_muda(texte), true);
                remplir_le_menu(&|e| sous.append(e).map_err(|e| e.to_string()), elements)?;
                ajouter(&sous)?;
            }
            ElementDeMenu::Separateur => ajouter(&PredefinedMenuItem::separator())?,
        }
    }
    Ok(())
}

/// Le texte d'un menu tel que muda l'affiche : un `&` seul y marque la lettre mnémonique —
/// muda le retire sous macOS, Windows souligne la lettre qui suit. Le nom d'un préréglage ou
/// d'une application en porte peut-être un : « Zone & copier » perdrait le sien. Doublé, il
/// s'affiche tel quel.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "windows", test)),
    allow(dead_code)
)]
fn texte_pour_muda(texte: &str) -> String {
    texte.replace('&', "&&")
}

/// Le texte d'un choix et l'équivalent clavier qui l'accompagne. Sous macOS, le raccourci
/// est un équivalent du menu, aligné à droite comme dans tout menu d'Apple : la touche même
/// que le système enregistre ; sous Windows, il suit une tabulation, qui l'aligne à droite.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn texte_et_equivalent(
    texte: &str,
    raccourci: Option<crate::raccourci::Declencheur>,
) -> (String, Option<tray_icon::menu::accelerator::Accelerator>) {
    #[cfg(target_os = "macos")]
    {
        let equivalent = raccourci.map(|declencheur| {
            let touche = crate::raccourci::touche_du(declencheur);
            tray_icon::menu::accelerator::Accelerator::new(touche.mods, touche.key)
        });
        (texte_pour_muda(texte), equivalent)
    }
    #[cfg(target_os = "windows")]
    {
        (
            crate::menu_de_l_icone::libelle(
                &texte_pour_muda(texte),
                raccourci,
                crate::raccourci::Systeme::Windows,
            ),
            None,
        )
    }
}

/// Les choix faits dans un menu qui n'est pas celui de l'icône — le menu d'une épingle —,
/// d'où qu'ils arrivent : par le gestionnaire du menu de l'icône, qui les fait suivre, ou,
/// sans icône, par le canal de muda.
#[cfg(any(target_os = "macos", target_os = "windows"))]
type CanalDesMenus = (
    std::sync::mpsc::Sender<String>,
    std::sync::Mutex<std::sync::mpsc::Receiver<String>>,
);

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn autres_menus() -> &'static CanalDesMenus {
    static AUTRES: std::sync::OnceLock<CanalDesMenus> = std::sync::OnceLock::new();
    AUTRES.get_or_init(|| {
        let (vers, depuis) = std::sync::mpsc::channel();
        (vers, std::sync::Mutex::new(depuis))
    })
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn choix_des_menus() -> Vec<String> {
    let mut choix = Vec::new();
    if let Ok(depuis) = autres_menus().1.lock() {
        choix.extend(depuis.try_iter());
    }
    choix.extend(
        tray_icon::menu::MenuEvent::receiver()
            .try_iter()
            .map(|evenement| evenement.id.0),
    );
    choix
}

#[cfg(target_os = "linux")]
pub fn choix_des_menus() -> Vec<String> {
    crate::linux::menu::choix()
}

/// Ce que le presse-papiers porte à épingler : un fichier, ou une image.
pub enum DuPressePapiers {
    Fichier(std::path::PathBuf),
    Image(ccraft_coeur::ImageRvba),
}

/// Le fichier du presse-papiers d'abord : un fichier copié dans le Finder y pose aussi son
/// icône en image, qu'on épinglerait à sa place. Sinon, l'image.
pub fn lire_le_presse_papiers() -> Result<DuPressePapiers, String> {
    let mut presse = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    if let Ok(fichiers) = presse.get().file_list()
        && let Some(fichier) = fichiers.into_iter().next()
    {
        return Ok(DuPressePapiers::Fichier(fichier));
    }
    match presse.get_image() {
        Ok(image) => ccraft_coeur::ImageRvba::new(
            image.width as u32,
            image.height as u32,
            image.bytes.into_owned(),
        )
        .map(DuPressePapiers::Image)
        .map_err(|e| e.to_string()),
        Err(_) => Err(crate::langue::tr().epingle.presse_papiers_vide.into()),
    }
}

/// Ce que le système a fait d'une fenêtre de sélection qu'on voulait poser sur son écran,
/// au-dessus de tout.
#[derive(Clone, Debug, PartialEq)]
pub enum Pose {
    /// La fenêtre n'existe pas encore : eframe ne la crée qu'après la passe qui la montre.
    Attendue,
    Posee,
    /// Le système l'a laissée ailleurs, ou plus bas, que demandé : le détail dit où.
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    Refusee(String),
}

/// Sur plusieurs écrans, la fenêtre de sélection où entre le pointeur passe au premier plan
/// — sous macOS seulement (issue #23). AppKit n'y règle le curseur — réticule, main — que
/// dans la fenêtre au premier plan, et n'envoie le clavier qu'à elle.
///
/// Ailleurs, rien à faire, et mieux vaut s'en abstenir : Windows et X11 envoient pointeur et
/// curseur à la fenêtre qui est dessous, et `Échap`, `Espace` ou une lettre font la même chose
/// depuis n'importe quelle fenêtre de sélection. Sous Windows, passer une fenêtre au premier
/// plan, pour winit, c'est simuler un appui sur `Alt`.
pub const LE_PREMIER_PLAN_SUIT_LE_POINTEUR: bool = cfg!(target_os = "macos");

/// Sous macOS, pose la fenêtre de sélection titrée `titre` exactement sur `cadre` — le
/// cadre de son écran, dans le repère des écrans —, au-dessus de la barre des menus, du
/// Dock et de tout le reste, sur tous les bureaux ; puis relit ce que le système en a fait.
/// Elle reçoit aussi les mouvements du pointeur sans être au premier plan.
///
/// La panne de l'issue #9 : « ma barre des menus apparaît en double ». Une fenêtre de
/// sélection restée sous la barre des menus — au niveau « flottant » qu'egui lui donne, ou
/// à un niveau que la barre de macOS 26 dépasse — laisse la vraie barre par-dessus l'image
/// figée de la barre, et cette vraie barre est celle de Capture-Craft, passé au premier
/// plan. Le niveau de l'économiseur d'écran est au-dessus des deux. Avant cette issue, la
/// fenêtre n'était élevée qu'aux six premières passes, et rien ne vérifiait qu'elle l'avait
/// été.
///
/// La panne de l'issue #23 : « en mode multi écran, la capture ne s'effectue pas sur
/// l'écran courant ». AppKit n'envoie les mouvements du pointeur qu'à la fenêtre au premier
/// plan — celle d'un seul écran. Sur les autres, la fenêtre de sélection ne voyait pas le
/// pointeur : ni réticule, ni loupe, ni fenêtre éclairée, ni barre des modes. Une zone de
/// suivi toujours active les adresse à la vue d'egui elle-même, qui les traite comme les
/// siens ; les entrées et les sorties aussi, pour qu'une fenêtre quittée oublie le pointeur.
///
/// egui ne donne la fenêtre du système que pour la fenêtre principale : les fenêtres de
/// sélection se retrouvent par leur titre.
#[cfg(target_os = "macos")]
pub fn poser_au_dessus_de_tout(titre: &str, cadre: Option<[f64; 4]>) -> Pose {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSScreen, NSScreenSaverWindowLevel, NSWindowCollectionBehavior,
    };
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};

    let Some(fil) = MainThreadMarker::new() else {
        return Pose::Refusee(crate::langue::tr().systeme.hors_du_fil_principal.into());
    };
    let Some(fenetre) = NSApplication::sharedApplication(fil)
        .windows()
        .iter()
        .find(|f| f.title().to_string() == titre)
    else {
        return Pose::Attendue;
    };
    if let Some(vue) = fenetre.contentView() {
        suivre_le_pointeur_sans_le_clavier(&vue);
    }
    fenetre.setLevel(NSScreenSaverWindowLevel);
    fenetre.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    let voulu = match cadre {
        Some(cadre) => {
            // L'écran d'indice 0 est l'écran principal : celui de la barre des menus, dont
            // l'origine est (0, 0) dans les deux repères.
            let Some(principal) = NSScreen::screens(fil).firstObject() else {
                return Pose::Refusee(crate::langue::tr().systeme.macos_sans_ecran.into());
            };
            let [x, y, l, h] =
                crate::capture::geometrie::cadre_appkit(cadre, principal.frame().size.height);
            Some(CGRect::new(CGPoint::new(x, y), CGSize::new(l, h)))
        }
        None => None,
    };
    let proche = |a: CGRect, b: CGRect| {
        (a.origin.x - b.origin.x).abs() < 0.5
            && (a.origin.y - b.origin.y).abs() < 0.5
            && (a.size.width - b.size.width).abs() < 0.5
            && (a.size.height - b.size.height).abs() < 0.5
    };
    if let Some(voulu) = voulu
        && !proche(fenetre.frame(), voulu)
    {
        fenetre.setFrame_display(voulu, true);
    }
    let (niveau, obtenu) = (fenetre.level(), fenetre.frame());
    let mut ecarts = Vec::new();
    if niveau != NSScreenSaverWindowLevel {
        ecarts.push((crate::langue::tr().systeme.niveau_au_lieu_de)(
            niveau,
            NSScreenSaverWindowLevel,
        ));
    }
    if let Some(voulu) = voulu
        && !proche(obtenu, voulu)
    {
        let dire = |r: CGRect| {
            format!(
                "({:.0}, {:.0}) {:.0} × {:.0}",
                r.origin.x, r.origin.y, r.size.width, r.size.height
            )
        };
        ecarts.push((crate::langue::tr().systeme.posee_au_lieu_de)(
            &dire(obtenu),
            &dire(voulu),
        ));
    }
    if ecarts.is_empty() {
        Pose::Posee
    } else {
        Pose::Refusee(ecarts.join(", "))
    }
}

/// Sous macOS, adresse à la vue d'egui `vue` les mouvements du pointeur, ses entrées et ses
/// sorties, même quand sa fenêtre n'a pas le clavier : AppKit ne les envoie sinon qu'à la
/// fenêtre au premier plan. Une zone de suivi toujours active, posée une seule fois — on peut
/// l'appeler à chaque passe.
///
/// Les fenêtres de sélection en ont besoin sur plusieurs écrans (issue #23) ; la carte d'une
/// capture faite pour le presse-papiers (issue #73), qui laisse le clavier à l'application où
/// l'on colle, pour montrer ses boutons au survol et suspendre son délai.
#[cfg(target_os = "macos")]
fn suivre_le_pointeur_sans_le_clavier(vue: &objc2_app_kit::NSView) {
    use objc2::AllocAnyThread;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{NSTrackingArea, NSTrackingAreaOptions};
    use objc2_core_foundation::CGRect;

    let suivi = NSTrackingAreaOptions::MouseMoved
        | NSTrackingAreaOptions::MouseEnteredAndExited
        | NSTrackingAreaOptions::ActiveAlways
        | NSTrackingAreaOptions::InVisibleRect;
    if vue.trackingAreas().iter().any(|z| z.options() == suivi) {
        return;
    }
    let proprietaire: &AnyObject = vue;
    // `InVisibleRect` : la zone suit la partie visible de la vue, le rectangle donné ne
    // compte pas.
    let zone = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            CGRect::ZERO,
            suivi,
            Some(proprietaire),
            None,
        )
    };
    vue.addTrackingArea(&zone);
}

/// Sous Hyprland, une règle pose la fenêtre de sélection en plein écran sur le sien, au-dessus
/// de la barre ; on relit ce qu'il en a fait. Une règle perdue — sa configuration relue entre
/// deux — la laisserait au milieu des autres, sans rien dire.
#[cfg(target_os = "linux")]
pub fn poser_au_dessus_de_tout(titre: &str, cadre: Option<[f64; 4]>) -> Pose {
    use crate::capture::nos_fenetres::Ephemere;
    use crate::linux::hyprland;
    let preparee = titre
        .strip_prefix(Ephemere::Selection.prefixe())
        .and_then(|reste| reste.strip_prefix('-'))
        .and_then(|rang| rang.parse().ok())
        .is_some_and(hyprland::selection_preparee);
    let Some(voulu) = cadre.filter(|_| preparee) else {
        return Pose::Posee;
    };
    let Some(obtenu) = hyprland::cadre_de(titre) else {
        return Pose::Attendue;
    };
    if obtenu.iter().zip(voulu).all(|(a, b)| (a - b).abs() < 2.0) {
        return Pose::Posee;
    }
    let dire = |[x, y, l, h]: [f64; 4]| format!("({x:.0}, {y:.0}) {l:.0} × {h:.0}");
    Pose::Refusee((crate::langue::tr().systeme.posee_au_lieu_de)(
        &dire(obtenu),
        &dire(voulu),
    ))
}

/// Sous Windows, la boîte à outils pose la fenêtre sur son moniteur, au premier plan. Reste à
/// montrer l'écran figé ligne pour ligne ([`montrer_ligne_pour_ligne`]).
#[cfg(target_os = "windows")]
pub fn poser_au_dessus_de_tout(titre: &str, _cadre: Option<[f64; 4]>) -> Pose {
    let Ok(poignee) = Poignee::de_la_fenetre(titre) else {
        return Pose::Attendue;
    };
    if montrer_ligne_pour_ligne(poignee.hwnd()) {
        Pose::Posee
    } else {
        Pose::Attendue
    }
}

/// Fait de la fenêtre entière sa zone dessinée : son premier pixel est celui de l'écran.
///
/// La panne de l'issue #84 : egui demande à winit l'ombre des fenêtres sans bord, et winit la
/// paie d'une ligne. Il descend la zone dessinée d'un pixel ; l'image sautait vers le bas à
/// l'ouverture de la sélection, un liseré paraissait en haut, et la dernière ligne sortait de
/// l'écran. `with_has_shadow(false)` ne vaut que pour macOS.
///
/// La réponse à `WM_NCCALCSIZE` passe donc avant celle de winit. À appeler du fil de la
/// fenêtre, autant de fois qu'on veut : Windows garde une seule de ces réponses par fenêtre,
/// et elle n'est posée de nouveau dans son cadre que si elle est encore décalée.
#[cfg(target_os = "windows")]
fn montrer_ligne_pour_ligne(hwnd: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
        WM_NCCALCSIZE, WM_NCDESTROY,
    };
    const REPONSE: usize = 84;

    unsafe extern "system" fn repondre(
        hwnd: HWND,
        message: u32,
        w: WPARAM,
        l: LPARAM,
        reponse: usize,
        _donnees: usize,
    ) -> LRESULT {
        // Avec `w` vrai, zéro veut dire : la zone dessinée est le rectangle proposé, entier.
        if message == WM_NCCALCSIZE && w.0 != 0 {
            return LRESULT(0);
        }
        // SAFETY: les messages d'une fenêtre vivante, rendus à qui les traitait.
        unsafe {
            if message == WM_NCDESTROY {
                let _ = RemoveWindowSubclass(hwnd, Some(repondre), reponse);
            }
            DefSubclassProc(hwnd, message, w, l)
        }
    }

    // SAFETY: une fenêtre de ce processus, sur le fil qui l'a créée ; Windows refuse sinon.
    unsafe {
        if !SetWindowSubclass(hwnd, Some(repondre), REPONSE, 0).as_bool() {
            return false;
        }
        let (mut fenetre, mut dessinee) = (RECT::default(), POINT::default());
        if GetWindowRect(hwnd, &mut fenetre).is_ok()
            && ClientToScreen(hwnd, &mut dessinee).as_bool()
            && (fenetre.left, fenetre.top) == (dessinee.x, dessinee.y)
        {
            return true;
        }
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

/// Où est le pointeur dans la fenêtre de `ctx`, en points d'egui, lu du système.
///
/// Pendant qu'un fichier glisse au-dessus d'elle — depuis le Finder, l'Explorateur ou la
/// vignette —, la fenêtre ne reçoit pas les mouvements du pointeur, et winit ne dit pas où
/// le fichier se dépose. L'éditeur, qui accole une image au bord où on la lâche (ADR 0036),
/// le demande donc au système, et le rapporte à la place de la fenêtre que connaît egui.
/// Sous Wayland, la place des fenêtres ne se dit pas, mais le glisser dit la sienne dans la
/// fenêtre. `None` quand rien ne la dit : le dépôt ouvre alors le fichier, comme avant. Jamais
/// une position devinée.
pub fn pointeur_dans_la_fenetre(ctx: &eframe::egui::Context) -> Option<eframe::egui::Pos2> {
    #[cfg(target_os = "linux")]
    if let Some(place) = crate::linux::glisser::place(ctx) {
        return Some(place);
    }
    let fenetre = ctx.input(|i| i.viewport().inner_rect)?;
    let ecran = pointeur_a_l_ecran(ctx)?;
    Some(ecran - fenetre.min.to_vec2())
}

/// Le pointeur dans le repère des écrans, en points d'egui : celui où egui place ses
/// fenêtres, soit les pixels de winit divisés par la densité d'egui — zoom compris.
/// AppKit compte en points de l'écran, de bas en haut depuis l'écran principal ; winit, et
/// egui après lui, de haut en bas. Un point d'AppKit vaut un point d'egui, sauf zoom.
#[cfg(target_os = "macos")]
fn pointeur_a_l_ecran(ctx: &eframe::egui::Context) -> Option<eframe::egui::Pos2> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSEvent, NSScreen};

    let principal = NSScreen::screens(MainThreadMarker::new()?).firstObject()?;
    let p = NSEvent::mouseLocation();
    let zoom = ctx.zoom_factor();
    Some(eframe::egui::pos2(
        p.x as f32 / zoom,
        (principal.frame().size.height - p.y) as f32 / zoom,
    ))
}

/// Sous Windows, le système compte en pixels, comme winit : egui divise la place de la
/// fenêtre par sa densité, on divise le pointeur de même.
#[cfg(target_os = "windows")]
fn pointeur_a_l_ecran(ctx: &eframe::egui::Context) -> Option<eframe::egui::Pos2> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let ppp = ctx.pixels_per_point();
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok()?;
    Some(eframe::egui::pos2(p.x as f32 / ppp, p.y as f32 / ppp))
}

/// Sous Linux, X11 : la fenêtre racine dit où est le pointeur, en pixels, même pendant qu'un
/// glisser le tient. Une seule connexion, ouverte au premier dépôt.
#[cfg(target_os = "linux")]
fn pointeur_a_l_ecran(ctx: &eframe::egui::Context) -> Option<eframe::egui::Pos2> {
    use std::sync::OnceLock;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt;
    use x11rb::rust_connection::RustConnection;

    static X11: OnceLock<Option<(RustConnection, u32)>> = OnceLock::new();
    let (connexion, racine) = X11
        .get_or_init(|| {
            std::env::var_os("DISPLAY")?;
            let (connexion, ecran) = x11rb::connect(None).ok()?;
            let racine = connexion.setup().roots.get(ecran)?.root;
            Some((connexion, racine))
        })
        .as_ref()?;
    let reponse = connexion.query_pointer(*racine).ok()?.reply().ok()?;
    let ppp = ctx.pixels_per_point();
    Some(eframe::egui::pos2(
        f32::from(reponse.root_x) / ppp,
        f32::from(reponse.root_y) / ppp,
    ))
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn pointeur_a_l_ecran(_ctx: &eframe::egui::Context) -> Option<eframe::egui::Pos2> {
    None
}

/// Une position du repère du système — celui des écrans — en points d'egui pour la
/// fenêtre principale. egui la convertit en pixels par la densité de la fenêtre là où elle
/// est : sous Windows, où le repère est en pixels, on divise d'avance par cette densité ;
/// sous macOS, le repère est déjà en points.
pub fn vers_points(position: [f64; 2], densite_de_la_fenetre: f32) -> [f32; 2] {
    if cfg!(target_os = "windows") {
        let d = f64::from(densite_de_la_fenetre.max(0.1));
        [(position[0] / d) as f32, (position[1] / d) as f32]
    } else {
        [position[0] as f32, position[1] as f32]
    }
}

/// Ouvre un dossier dans le Finder, l'Explorateur, ou le gestionnaire de fichiers.
pub fn ouvrir_dossier(dossier: &Path) -> Result<(), String> {
    let programme = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(programme)
        .arg(dossier)
        .spawn()
        .map(|_| ())
        .map_err(|e| crate::textes::deux_points(programme, e))
}

/// Montre un fichier dans le Finder ou l'Explorateur, choisi dans son dossier. Sous Linux, le
/// gestionnaire de fichiers le fait, par D-Bus ; celui qui ne connaît pas cette demande ouvre
/// seulement le dossier.
pub fn montrer_dans_le_dossier(fichier: &Path) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if crate::linux::montrer_le_fichier(fichier) {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    let commande = {
        let mut c = std::process::Command::new("open");
        c.arg("-R").arg(fichier);
        c
    };
    #[cfg(target_os = "windows")]
    let commande = {
        // `explorer` lit `/select,` et le chemin d'un seul tenant, entre guillemets : la mise
        // entre guillemets de la bibliothèque standard l'entourerait tout entier.
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("explorer");
        c.raw_arg(format!("/select,\"{}\"", fichier.display()));
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let commande = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(fichier.parent().unwrap_or(Path::new(".")));
        c
    };
    let mut commande = commande;
    commande
        .spawn()
        .map(|_| ())
        .map_err(|e| crate::textes::deux_points(format!("{:?}", commande.get_program()), e))
}

/// Tient la fenêtre titrée `titre` hors de toute capture de l'écran, là où cela se demande
/// fenêtre par fenêtre : Windows. Sous macOS, l'enregistrement exclut les nôtres en les nommant ;
/// Linux ne l'exclut pas, et elle doit se tenir ailleurs.
#[cfg(target_os = "windows")]
pub fn exclure_des_captures(titre: &str) -> Pose {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
    };
    let Ok(poignee) = Poignee::de_la_fenetre(titre) else {
        return Pose::Attendue;
    };
    // SAFETY: une fenêtre à nous, sur le fil qui l'a créée.
    match unsafe { SetWindowDisplayAffinity(poignee.hwnd(), WDA_EXCLUDEFROMCAPTURE) } {
        Ok(()) => Pose::Posee,
        Err(e) => Pose::Refusee(e.to_string()),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn exclure_des_captures(_titre: &str) -> Pose {
    Pose::Posee
}

/// Sous Windows, cache un dossier : le point en tête de nom n'y cache rien.
#[cfg(target_os = "windows")]
pub fn cacher(dossier: &Path) -> Result<(), String> {
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW};
    use windows::core::HSTRING;
    unsafe { SetFileAttributesW(&HSTRING::from(dossier.as_os_str()), FILE_ATTRIBUTE_HIDDEN) }
        .map_err(|e| crate::textes::deux_points(dossier.display(), e))
}

#[cfg(not(target_os = "windows"))]
pub fn cacher(_dossier: &Path) -> Result<(), String> {
    Ok(())
}

/// Le glisser a-t-il déposé le fichier quelque part ? Lâché hors de toute cible, sur une
/// cible qui le refuse, ou annulé par Échap, non : macOS le dit par une opération nulle,
/// Windows par `DRAGDROP_S_CANCEL`.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn est_un_depot(resultat: &drag::DragResult) -> bool {
    matches!(resultat, drag::DragResult::Dropped)
}

/// Lance le glisser-déposer d'un fichier depuis la fenêtre titrée `titre`, celle de
/// `interface` : voir [`lancer_le_glisser`].
pub fn glisser_depuis(
    titre: &str,
    fichier: std::path::PathBuf,
    apercu: Vec<u8>,
    interface: eframe::egui::Context,
    deposee: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
) -> Result<(), String> {
    lancer_le_glisser(titre, fichier, apercu, interface.clone(), deposee)?;
    attendre_le_relache(&interface);
    Ok(())
}

/// Lance le glisser-déposer d'un fichier depuis une fenêtre fille, retrouvée par son
/// `titre` : eframe ne donne la fenêtre du système que pour la fenêtre principale, et la
/// bibliothèque comme chaque carte de la pile sont des fenêtres à elles (issues #10, #40).
/// Sous macOS, la session de glisser part de la vue de cette fenêtre ; sous Windows,
/// `DoDragDrop` ne lit pas la fenêtre, mais la bibliothèque de glisser en demande une.
///
/// `apercu` : l'image, en PNG, qui suit le pointeur. `deposee`, s'il est donné, passe à vrai
/// quand le fichier est déposé quelque part — pas quand le geste est abandonné. Sous Windows,
/// ne rend la main qu'une fois le fichier déposé ou le geste abandonné ; sous macOS, aussitôt.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn lancer_le_glisser(
    titre: &str,
    fichier: std::path::PathBuf,
    apercu: Vec<u8>,
    interface: eframe::egui::Context,
    deposee: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
) -> Result<(), String> {
    let poignee = Poignee::de_la_fenetre(titre)?;
    let au_depot = move |resultat: drag::DragResult, _position: drag::CursorPosition| {
        if let Some(deposee) = &deposee
            && est_un_depot(&resultat)
        {
            deposee.store(true, std::sync::atomic::Ordering::Release);
        }
        // Le dépôt a lieu chez une autre application : sans ce réveil, l'interface ne
        // repasse pas avant le prochain mouvement de la souris. La fenêtre principale lit
        // le dépôt.
        interface.request_repaint();
        interface.request_repaint_of(eframe::egui::ViewportId::ROOT);
    };
    drag::start_drag(
        &poignee,
        drag::DragItem::Files(vec![fichier]),
        drag::Image::Raw(apercu),
        au_depot,
        drag::Options::default(),
    )
    .map_err(|e| e.to_string())
}

/// Sous Wayland, le glisser part de la fenêtre où le bouton est tenu : celle-ci.
#[cfg(target_os = "linux")]
fn lancer_le_glisser(
    _titre: &str,
    fichier: std::path::PathBuf,
    apercu: Vec<u8>,
    _interface: eframe::egui::Context,
    deposee: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
) -> Result<(), String> {
    crate::linux::glisser::lancer(fichier, &apercu, deposee)
}

/// Copie une image aplatie : son PNG — le format de l'export ; il n'en existe pas d'autre —,
/// et un fichier qui porte ces mêmes octets, sous `nom`, pour les
/// destinations qui ne prennent qu'un fichier (issue #32, ADR 0029). `png` : la même image
/// déjà encodée, quand on l'a — le fichier visible d'une capture rangée —, pour ne pas
/// l'encoder deux fois.
///
/// Toute copie d'image passe par ici (issue #19). Sous macOS, egui confie l'image à arboard,
/// qui l'écrit en `NSImage` : le presse-papiers ne reçoit que du TIFF non compressé — 6,4 Mo
/// pour 1600 × 1000 pixels, contre 350 Ko en PNG, mesuré sur macOS 27 —, et l'application
/// qui colle en fait un fichier `.tiff`. Ici, le presse-papiers reçoit un seul élément,
/// `public.png` puis `public.file-url` : une application qui ne lit que le TIFF le reçoit
/// encore, converti par le système à sa demande — arboard aussi, quand on colle dans
/// l'éditeur.
///
/// Sous Windows, arboard écrit son propre PNG, qui perd la densité (ADR 0028) : le
/// presse-papiers reçoit ici celui de Capture-Craft, sous le format « PNG », puis `CF_DIBV5`
/// pour les applications qui ne lisent pas le PNG, puis le fichier, en `CF_HDROP`. Sous
/// Wayland, `image/png` puis `text/uri-list` (ADR 0057).
#[cfg(any(target_os = "macos", target_os = "windows", not(test)))]
pub fn copier_image(
    _interface: &eframe::egui::Context,
    image: &ccraft_coeur::ImageRvba,
    png: Option<&[u8]>,
    nom: &str,
) -> Result<(), String> {
    let encodee;
    let png = match png {
        Some(png) => png,
        None => {
            encodee = ccraft_coeur::encoder_png(image).map_err(|e| e.to_string())?;
            &encodee
        }
    };
    let dossier = crate::copie::dossier_du_systeme()?;
    let maintenant = std::time::SystemTime::now();
    let fichier = crate::copie::ecrire(&dossier, nom, png, maintenant)?;
    poser_la_copie(image, png, Some(&fichier))?;
    // Après la pose seulement : une copie refusée laisse au presse-papiers la précédente,
    // qui doit pouvoir se coller encore.
    crate::copie::elaguer(&dossier, &fichier, maintenant);
    Ok(())
}

#[cfg(all(test, not(any(target_os = "macos", target_os = "windows"))))]
pub fn copier_image(
    interface: &eframe::egui::Context,
    image: &ccraft_coeur::ImageRvba,
    _png: Option<&[u8]>,
    _nom: &str,
) -> Result<(), String> {
    copier_image_d_essai(interface, image);
    Ok(())
}

/// Une copie confidentielle ne demande même pas l'adresse du cache.
pub fn copier_image_en_memoire(
    _ctx: &eframe::egui::Context,
    image: &ccraft_coeur::ImageRvba,
) -> Result<(), String> {
    #[cfg(test)]
    {
        copier_image_d_essai(_ctx, image);
        Ok(())
    }
    #[cfg(not(test))]
    {
        let png = ccraft_coeur::encoder_png(image).map_err(|e| e.to_string())?;
        poser_la_copie(image, &png, None)
    }
}

/// Sous test, une copie d'image passe par egui, sur les trois systèmes : les essais lisent
/// ce qu'il reçoit, et n'écrasent pas le presse-papiers de la machine — celui du Mac, où ils
/// tournent aussi (issue #73).
#[cfg(test)]
pub fn copier_image_d_essai(interface: &eframe::egui::Context, image: &ccraft_coeur::ImageRvba) {
    interface.copy_image(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [image.largeur() as usize, image.hauteur() as usize],
        image.octets(),
    ));
}

/// Copie un fichier, comme le ferait le gestionnaire de fichiers : un enregistrement
/// (issue #317).
#[cfg(not(test))]
pub fn copier_le_fichier(_interface: &eframe::egui::Context, fichier: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        ecrire_png_et_fichier(
            &objc2_app_kit::NSPasteboard::generalPasteboard(),
            None,
            Some(fichier),
        )
    }
    #[cfg(target_os = "windows")]
    {
        use clipboard_win::{Clipboard, options::NoClear, raw};
        let refus = |e: clipboard_win::ErrorCode| {
            format!(
                "{} — {e}",
                crate::langue::tr().systeme.presse_papiers_refuse
            )
        };
        let _ouvert = Clipboard::new_attempts(10).map_err(refus)?;
        raw::empty().map_err(refus)?;
        raw::set_file_list_with(&[chemin_ordinaire(fichier)], NoClear).map_err(refus)
    }
    #[cfg(target_os = "linux")]
    {
        if sous_wayland() {
            return crate::linux::presse_papiers::copier_le_fichier(fichier);
        }
        // X11 : l'adresse seule, que lisent les gestionnaires de fichiers.
        _interface.copy_text(crate::linux::presse_papiers::adresse(fichier));
        Ok(())
    }
}

/// Sous test, par egui : les essais lisent ce qu'il reçoit.
#[cfg(test)]
pub fn copier_le_fichier(interface: &eframe::egui::Context, fichier: &Path) -> Result<(), String> {
    interface.copy_text(fichier.display().to_string());
    Ok(())
}

/// Sans le préfixe `\\?\` d'un chemin canonique, que l'Explorateur et les messageries ne lisent
/// pas.
#[cfg(target_os = "windows")]
fn chemin_ordinaire(fichier: &Path) -> String {
    let chemin = fichier.to_string_lossy();
    match chemin.strip_prefix(r"\\?\") {
        Some(reste) if !reste.starts_with("UNC") => reste.to_owned(),
        _ => chemin.into_owned(),
    }
}

/// Ouvre un fichier dans l'application que le système lui destine.
pub fn ouvrir_fichier(fichier: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        ouvrir_dossier(Path::new(&chemin_ordinaire(fichier)))
    }
    #[cfg(not(target_os = "windows"))]
    {
        ouvrir_dossier(fichier)
    }
}

/// Copie du texte : le texte lu dans une zone (issue #35). Sous macOS et Windows, par le
/// presse-papiers du système, qui dit s'il le refuse ; sous Linux, par celui de Wayland, ou
/// celui d'egui hors de Wayland.
#[cfg(target_os = "macos")]
// Sous test, la pile copie le texte par egui : `pile::copier_texte`.
#[cfg_attr(test, allow(dead_code))]
pub fn copier_texte(_interface: &eframe::egui::Context, texte: &str) -> Result<(), String> {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
    use objc2_foundation::NSString;
    let presse_papiers = NSPasteboard::generalPasteboard();
    presse_papiers.clearContents();
    // SAFETY : une constante d'AppKit, lue seulement.
    let type_texte = unsafe { NSPasteboardTypeString };
    if presse_papiers.setString_forType(&NSString::from_str(texte), type_texte) {
        Ok(())
    } else {
        Err(crate::langue::tr().systeme.presse_papiers_refuse.to_owned())
    }
}

#[cfg(target_os = "windows")]
// Sous test, la pile copie le texte par egui : `pile::copier_texte`.
#[cfg_attr(test, allow(dead_code))]
pub fn copier_texte(_interface: &eframe::egui::Context, texte: &str) -> Result<(), String> {
    use clipboard_win::{Clipboard, raw};
    let refus = |e: clipboard_win::ErrorCode| {
        format!(
            "{} — {e}",
            crate::langue::tr().systeme.presse_papiers_refuse
        )
    };
    let _ouvert = Clipboard::new_attempts(10).map_err(refus)?;
    raw::set_string(texte).map_err(refus)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
// Sous test, la pile copie le texte par egui : `pile::copier_texte`.
#[cfg_attr(test, allow(dead_code))]
pub fn copier_texte(interface: &eframe::egui::Context, texte: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if sous_wayland() {
        return crate::linux::presse_papiers::copier_le_texte(texte);
    }
    interface.copy_text(texte.to_owned());
    Ok(())
}

#[cfg(target_os = "linux")]
#[cfg_attr(test, allow(dead_code))]
fn sous_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

/// Sous Wayland, l'image et son fichier ; sous X11, l'image seule : le presse-papiers y demande
/// son contenu à son propriétaire au moment du collage, même la fenêtre qui l'a copié fermée.
/// Il reste donc en vie.
#[cfg(all(target_os = "linux", not(test)))]
fn poser_la_copie(
    image: &ccraft_coeur::ImageRvba,
    png: &[u8],
    fichier: Option<&Path>,
) -> Result<(), String> {
    if sous_wayland() {
        return crate::linux::presse_papiers::copier_l_image(png, fichier);
    }
    thread_local! {
        static PROPRIETAIRE: std::cell::RefCell<Option<arboard::Clipboard>> =
            const { std::cell::RefCell::new(None) };
    }
    let mut presse = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    presse
        .set_image(arboard::ImageData {
            width: image.largeur() as usize,
            height: image.hauteur() as usize,
            bytes: image.octets().into(),
        })
        .map_err(|e| e.to_string())?;
    PROPRIETAIRE.with(|p| p.replace(Some(presse)));
    Ok(())
}

#[cfg(target_os = "macos")]
fn poser_la_copie(
    _image: &ccraft_coeur::ImageRvba,
    png: &[u8],
    fichier: Option<&Path>,
) -> Result<(), String> {
    ecrire_png_et_fichier(
        &objc2_app_kit::NSPasteboard::generalPasteboard(),
        Some(png),
        fichier,
    )
}

/// Remplace le contenu de `presse_papiers` par un seul élément : `png` sous `public.png`, puis
/// l'adresse de `fichier` sous `public.file-url`.
#[cfg(target_os = "macos")]
fn ecrire_png_et_fichier(
    presse_papiers: &objc2_app_kit::NSPasteboard,
    png: Option<&[u8]>,
    fichier: Option<&Path>,
) -> Result<(), String> {
    use objc2::runtime::ProtocolObject;
    use objc2_app_kit::{
        NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardTypePNG, NSPasteboardWriting,
    };
    use objc2_foundation::{NSArray, NSData, NSString, NSURL};
    let refus = || crate::langue::tr().systeme.presse_papiers_refuse.to_owned();
    let element = NSPasteboardItem::new();
    // SAFETY : des constantes d'AppKit, lues seulement.
    let (type_png, type_fichier) = unsafe { (NSPasteboardTypePNG, NSPasteboardTypeFileURL) };
    if let Some(png) = png
        && !element.setData_forType(&NSData::with_bytes(png), type_png)
    {
        return Err(refus());
    }
    if let Some(fichier) = fichier {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&fichier.to_string_lossy()));
        let adresse = url.absoluteString().ok_or_else(refus)?;
        if !element.setString_forType(&adresse, type_fichier) {
            return Err(refus());
        }
    }
    let elements: objc2::rc::Retained<NSArray<ProtocolObject<dyn NSPasteboardWriting>>> =
        NSArray::from_retained_slice(&[ProtocolObject::from_retained(element)]);
    presse_papiers.clearContents();
    if presse_papiers.writeObjects(&elements) {
        Ok(())
    } else {
        Err(refus())
    }
}

/// Remplace le contenu du presse-papiers de Windows par `png` sous « PNG », l'image en
/// `CF_DIBV5`, puis `fichier` en `CF_HDROP` — dans cet ordre, celui de la préférence : une
/// application prend le premier format qu'elle sait lire.
#[cfg(target_os = "windows")]
fn poser_la_copie(
    image: &ccraft_coeur::ImageRvba,
    png: &[u8],
    fichier: Option<&Path>,
) -> Result<(), String> {
    use clipboard_win::{Clipboard, formats, options::NoClear, raw};
    let refus = |e: clipboard_win::ErrorCode| {
        format!(
            "{} — {e}",
            crate::langue::tr().systeme.presse_papiers_refuse
        )
    };
    let _ouvert = Clipboard::new_attempts(10).map_err(refus)?;
    raw::empty().map_err(refus)?;
    let format_png = clipboard_win::register_format("PNG")
        .ok_or_else(|| crate::langue::tr().systeme.presse_papiers_refuse.to_owned())?;
    raw::set_without_clear(format_png.get(), png).map_err(refus)?;
    raw::set_without_clear(formats::CF_DIBV5, &crate::copie::dibv5(image)).map_err(refus)?;
    if let Some(fichier) = fichier {
        raw::set_file_list_with(&[fichier.to_string_lossy()], NoClear).map_err(refus)?;
    }
    Ok(())
}

/// La fenêtre du système d'une fenêtre fille d'egui.
#[cfg(target_os = "macos")]
struct Poignee {
    /// Gardée tant que la poignée vit : le pointeur ci-dessous en dépend.
    _vue: objc2::rc::Retained<objc2_app_kit::NSView>,
    vue: std::ptr::NonNull<std::ffi::c_void>,
}

#[cfg(target_os = "macos")]
impl Poignee {
    fn de_la_fenetre(titre: &str) -> Result<Poignee, String> {
        use objc2::MainThreadMarker;
        use objc2_app_kit::NSApplication;
        let systeme = &crate::langue::tr().systeme;
        let fil = MainThreadMarker::new().ok_or(systeme.hors_du_fil_principal)?;
        let fenetre = NSApplication::sharedApplication(fil)
            .windows()
            .iter()
            .find(|f| f.title().to_string() == titre)
            .ok_or_else(|| (systeme.fenetre_introuvable)(titre))?;
        let vue = fenetre
            .contentView()
            .ok_or_else(|| (systeme.fenetre_sans_contenu)(titre))?;
        let pointeur = std::ptr::NonNull::from(&*vue).cast();
        Ok(Poignee {
            _vue: vue,
            vue: pointeur,
        })
    }
}

#[cfg(target_os = "macos")]
impl raw_window_handle::HasWindowHandle for Poignee {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let brute = raw_window_handle::RawWindowHandle::AppKit(
            raw_window_handle::AppKitWindowHandle::new(self.vue),
        );
        // La vue est retenue par `_vue` aussi longtemps que la poignée.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(brute) })
    }
}

#[cfg(target_os = "windows")]
pub struct Poignee(std::num::NonZeroIsize);

#[cfg(target_os = "windows")]
impl Poignee {
    pub fn de_la_fenetre(titre: &str) -> Result<Poignee, String> {
        use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
        use windows::core::{HSTRING, PCWSTR};
        let fenetre =
            unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(titre)) }.map_err(|e| {
                (crate::langue::tr().systeme.fenetre_introuvable_car)(titre, &e.to_string())
            })?;
        std::num::NonZeroIsize::new(fenetre.0 as isize)
            .map(Poignee)
            .ok_or_else(|| (crate::langue::tr().systeme.fenetre_introuvable)(titre))
    }

    fn hwnd(&self) -> windows::Win32::Foundation::HWND {
        windows::Win32::Foundation::HWND(self.0.get() as *mut std::ffi::c_void)
    }
}

#[cfg(target_os = "windows")]
impl raw_window_handle::HasWindowHandle for Poignee {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let brute = raw_window_handle::RawWindowHandle::Win32(
            raw_window_handle::Win32WindowHandle::new(self.0),
        );
        // La fenêtre appartient à ce processus, et vit tant que la bibliothèque est ouverte.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(brute) })
    }
}

/// Un dialogue de fichiers demande les deux à la fenêtre qui le porte (A-23).
#[cfg(target_os = "windows")]
impl raw_window_handle::HasDisplayHandle for Poignee {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(raw_window_handle::DisplayHandle::windows())
    }
}

/// L'icône de la barre des menus (macOS) ou de la zone de notification (Windows), et son
/// menu, fait de ce que décrit [`crate::menu_de_l_icone::elements`] et refait quand la
/// description change (issue #61). Sous Linux, par D-Bus, et absente si la barre du bureau
/// n'a pas de zone de notification (ADR 0057).
///
/// Le menu remplacé reste en vie jusqu'au remplacement suivant : relâché aussitôt, il se
/// fermerait sous le pointeur s'il était ouvert — macOS en arrête le suivi —, ou serait
/// détruit pendant que Windows l'affiche. Ses choix arrivent encore : leur identifiant dit
/// tout ce qu'ils demandent.
pub struct BarreDesMenus {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    icone: tray_icon::TrayIcon,
    /// Ce que le menu montre, et le menu lui-même, puis celui qu'il a remplacé.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    montre: std::cell::RefCell<(
        Vec<ElementDeMenu>,
        tray_icon::menu::Menu,
        Option<tray_icon::menu::Menu>,
    )>,
    #[cfg(target_os = "linux")]
    icone: crate::linux::icone::Posee,
    #[cfg(target_os = "linux")]
    montre: std::cell::RefCell<Vec<ElementDeMenu>>,
    /// L'identifiant de chaque choix fait, dans l'ordre.
    actions: std::sync::mpsc::Receiver<String>,
}

impl BarreDesMenus {
    /// À appeler une fois la boucle d'événements lancée — à la création de l'application.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn installer(
        ctx: &eframe::egui::Context,
        raccourci: &str,
        elements: Vec<ElementDeMenu>,
    ) -> Result<Self, String> {
        use tray_icon::menu::MenuEvent;
        use tray_icon::{Icon, TrayIconBuilder};

        let menu = construire_le_menu(&elements)?;
        let modele = cfg!(target_os = "macos");
        let cote = 36;
        let icone =
            Icon::from_rgba(pictogramme(cote, modele), cote, cote).map_err(|e| e.to_string())?;
        let barre = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip(format!("Capture-Craft — {raccourci}"));
        #[cfg(target_os = "macos")]
        let barre = barre.with_icon_templated(icone);
        #[cfg(target_os = "windows")]
        let barre = barre.with_icon(icone);
        let barre = barre.build().map_err(|e| e.to_string())?;

        let (vers, actions) = std::sync::mpsc::channel();
        let reveil = ctx.clone();
        // Un choix d'un autre menu — celui d'une épingle — suit, par son propre canal.
        MenuEvent::set_event_handler(Some(move |evenement: MenuEvent| {
            if crate::menu_de_l_icone::est_du_menu(&evenement.id.0) {
                let _ = vers.send(evenement.id.0);
            } else {
                let _ = autres_menus().0.send(evenement.id.0);
            }
            reveil.request_repaint();
        }));
        Ok(BarreDesMenus {
            icone: barre,
            montre: std::cell::RefCell::new((elements, menu, None)),
            actions,
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn installer(
        ctx: &eframe::egui::Context,
        raccourci: &str,
        elements: Vec<ElementDeMenu>,
    ) -> Result<Self, String> {
        let (vers, actions) = std::sync::mpsc::channel();
        let bulle = format!("Capture-Craft — {raccourci}");
        let icone = crate::linux::icone::poser(ctx, bulle, elements.clone(), vers)?;
        Ok(BarreDesMenus {
            icone,
            montre: std::cell::RefCell::new(elements),
            actions,
        })
    }

    /// Refait le menu, s'il ne montre pas déjà `elements`. Un menu qui ne se construit pas
    /// laisse le précédent, et l'erreur est rendue une fois.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn accorder(&self, elements: Vec<ElementDeMenu>) -> Result<(), String> {
        let mut montre = self.montre.borrow_mut();
        if montre.0 == elements {
            return Ok(());
        }
        let nouveau = construire_le_menu(&elements);
        montre.0 = elements;
        let nouveau = nouveau?;
        self.icone.set_menu(Some(Box::new(nouveau.clone())));
        let remplace = std::mem::replace(&mut montre.1, nouveau);
        montre.2 = Some(remplace);
        Ok(())
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn accorder(&self, elements: Vec<ElementDeMenu>) -> Result<(), String> {
        let mut montre = self.montre.borrow_mut();
        if *montre != elements {
            self.icone.accorder(elements.clone());
            *montre = elements;
        }
        Ok(())
    }

    /// Le prochain [`BarreDesMenus::accorder`] refait le menu, même si sa description n'a
    /// pas changé : un choix coché, cliqué, change de coche de lui-même — muda la bascule —,
    /// et le menu montrerait ce que l'application n'a pas fait (issue #68).
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn refaire(&self) {
        self.montre.borrow_mut().0.clear();
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn refaire(&self) {
        self.montre.borrow_mut().clear();
    }

    /// L'icône se voit. macOS et Windows la montrent toujours ; sous Linux, il lui faut une barre
    /// qui l'accueille, et celle-ci va et vient (issue #240).
    pub fn presente(&self) -> bool {
        #[cfg(target_os = "linux")]
        return self.icone.presente();
        #[cfg(not(target_os = "linux"))]
        true
    }

    /// Le prochain choix fait dans le menu, s'il y en a un.
    pub fn action(&self) -> Option<crate::menu_de_l_icone::ActionDuMenu> {
        self.actions
            .try_iter()
            .find_map(|id| crate::menu_de_l_icone::ActionDuMenu::depuis_l_identifiant(&id))
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn construire_le_menu(elements: &[ElementDeMenu]) -> Result<tray_icon::menu::Menu, String> {
    let menu = tray_icon::menu::Menu::new();
    remplir_le_menu(&|e| menu.append(e).map_err(|e| e.to_string()), elements)?;
    Ok(menu)
}

/// L'icône de la barre des menus : les quatre coins d'un viseur autour d'une zone.
///
/// Sous macOS, une icône « modèle » : noire, son opacité seule compte, et le système la
/// teinte selon le thème de la barre. Sous Windows et Linux, rien ne teinte l'icône :
/// un carré de l'accent, les coins en blanc, se voit sur une barre claire comme sombre.
pub fn pictogramme(cote: u32, modele: bool) -> Vec<u8> {
    let c = cote as f32;
    let s = c / 20.0; // la grille de 20 des icônes de l'interface (ADR 0009)
    let trait_ = 1.75 * s;
    let (a, b) = (3.5 * s, 16.5 * s);
    let bras = 4.5 * s;
    // Les huit segments des quatre coins.
    let segments = [
        ([a, a], [a + bras, a]),
        ([a, a], [a, a + bras]),
        ([b, a], [b - bras, a]),
        ([b, a], [b, a + bras]),
        ([a, b], [a + bras, b]),
        ([a, b], [a, b - bras]),
        ([b, b], [b - bras, b]),
        ([b, b], [b, b - bras]),
    ];
    let distance_segment = |p: [f32; 2], (d, f): ([f32; 2], [f32; 2])| {
        let (vx, vy) = (f[0] - d[0], f[1] - d[1]);
        let (wx, wy) = (p[0] - d[0], p[1] - d[1]);
        let t = ((wx * vx + wy * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
        ((wx - t * vx).powi(2) + (wy - t * vy).powi(2)).sqrt()
    };
    // Un carré aux coins arrondis, pour le fond de Windows.
    let fond = |p: [f32; 2]| {
        let r = 4.0 * s;
        let demi = c / 2.0 - 0.5 * s;
        let q = [
            (p[0] - c / 2.0).abs() - (demi - r),
            (p[1] - c / 2.0).abs() - (demi - r),
        ];
        let dehors = (q[0].max(0.0).powi(2) + q[1].max(0.0).powi(2)).sqrt();
        dehors + q[0].max(q[1]).min(0.0) - r
    };
    let mut octets = Vec::with_capacity((cote * cote * 4) as usize);
    for y in 0..cote {
        for x in 0..cote {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let d = segments
                .iter()
                .map(|&seg| distance_segment(p, seg))
                .fold(f32::INFINITY, f32::min);
            let couverture = (trait_ / 2.0 - d + 0.5).clamp(0.0, 1.0);
            if modele {
                octets.extend_from_slice(&[0, 0, 0, (couverture * 255.0).round() as u8]);
            } else {
                let plein = (0.5 - fond(p)).clamp(0.0, 1.0);
                // L'accent du thème clair, et le blanc des coins par-dessus.
                let melange =
                    |accent: f32| (accent * (1.0 - couverture) + 255.0 * couverture).round() as u8;
                octets.extend_from_slice(&[
                    melange(0.0),
                    melange(104.0),
                    melange(214.0),
                    (plein * 255.0).round() as u8,
                ]);
            }
        }
    }
    octets
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Critère 113.6 : sans le nom de l'application, aucune règle de Hyprland ne le reconnaît, et
    /// il s'ouvre en grande fenêtre rangée.
    #[test]
    fn un_panneau_porte_le_nom_de_l_application() {
        use eframe::egui::WindowLevel;
        for (devant, niveau) in [
            (true, WindowLevel::AlwaysOnTop),
            (false, WindowLevel::Normal),
        ] {
            let fenetre = panneau("Suivre le guide", devant);
            assert_eq!(fenetre.app_id.as_deref(), Some(APPLICATION));
            assert_eq!(fenetre.title.as_deref(), Some("Suivre le guide"));
            assert_eq!(fenetre.window_level, Some(niveau));
        }
    }

    /// Issue #152 : le système garde le bouton pendant un glisser vers une autre application,
    /// et ne dit pas à la fenêtre qu'il est relâché. Pour egui, la carte restait donc tenue, et
    /// le geste suivant sur elle ne commençait rien : un glisser sur deux ne partait pas.
    #[test]
    fn un_glisser_parti_laisse_le_suivant_partir_de_la_meme_carte() {
        use eframe::egui::{self, Event, Pos2, pos2};
        let ctx = egui::Context::default();
        let partis = std::cell::Cell::new(0);
        let passe = |evenements: Vec<Event>| {
            let mut entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events: evenements,
                ..Default::default()
            };
            completer_l_entree(&ctx, &mut entree);
            let mut sortie = ctx.run_ui(entree, |ui| {
                let carte = egui::Rect::from_min_size(pos2(50.0, 50.0), egui::vec2(200.0, 150.0));
                let reponse = ui.interact(
                    carte,
                    egui::Id::unique("carte"),
                    egui::Sense::click_and_drag(),
                );
                if reponse.drag_started() {
                    partis.set(partis.get() + 1);
                    attendre_le_relache(ui.ctx());
                }
            });
            sortie.textures_delta.clear();
        };
        let bouton = |pressed| Event::PointerButton {
            pos: pos2(100.0, 100.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        passe(vec![]);
        for geste in 1..=4 {
            passe(vec![Event::PointerMoved(pos2(100.0, 100.0))]);
            passe(vec![bouton(true)]);
            passe(vec![Event::PointerMoved(pos2(130.0, 120.0))]);
            // Le système a pris le geste : le pointeur quitte la fenêtre, le relâché se perd.
            passe(vec![Event::PointerGone]);
            passe(vec![]);
            assert_eq!(partis.get(), geste, "geste {geste}");
        }
        assert!(!ctx.input(|i| i.pointer.any_down()));
    }

    /// Issue #61 : le nom d'un préréglage ou d'une application s'affiche tel quel dans le
    /// menu, `&` compris — muda ne doit pas y voir une lettre mnémonique.
    #[test]
    fn une_esperluette_reste_dans_le_menu() {
        assert_eq!(texte_pour_muda("Zone & copier"), "Zone && copier");
        assert_eq!(texte_pour_muda("R&D"), "R&&D");
        assert_eq!(texte_pour_muda("Capturer une zone"), "Capturer une zone");
    }

    /// Issue #84, sur une fenêtre de winit faite comme egui fait celle de la sélection : sans
    /// bord, l'ombre demandée. Sa zone dessinée commence une ligne trop bas — c'est ce que
    /// ce test constate d'abord —, puis couvre la fenêtre au pixel, et le reste quand la
    /// fenêtre change de place et de taille.
    #[cfg(target_os = "windows")]
    #[test]
    fn sous_windows_une_fenetre_sans_bord_se_montre_ligne_pour_ligne() {
        use windows::Win32::Foundation::{HWND, POINT, RECT};
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};
        use winit::platform::windows::{EventLoopBuilderExtWindows, WindowAttributesExtWindows};
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

        /// Le rectangle de la fenêtre, et celui de sa zone dessinée, à l'écran.
        fn cadres(hwnd: HWND) -> [[i32; 4]; 2] {
            let (mut fenetre, mut zone, mut coin) =
                (RECT::default(), RECT::default(), POINT::default());
            // SAFETY: une fenêtre de ce fil, vivante.
            unsafe {
                GetWindowRect(hwnd, &mut fenetre).unwrap();
                GetClientRect(hwnd, &mut zone).unwrap();
                assert!(ClientToScreen(hwnd, &mut coin).as_bool());
            }
            [
                [fenetre.left, fenetre.top, fenetre.right, fenetre.bottom],
                [coin.x, coin.y, coin.x + zone.right, coin.y + zone.bottom],
            ]
        }

        let boucle = winit::event_loop::EventLoop::builder()
            .with_any_thread(true)
            .build()
            .unwrap();
        let attributs = winit::window::Window::default_attributes()
            .with_decorations(false)
            .with_undecorated_shadow(true)
            .with_visible(false)
            .with_position(winit::dpi::PhysicalPosition::new(40, 30))
            .with_inner_size(winit::dpi::PhysicalSize::new(300, 200));
        #[allow(deprecated)]
        let fenetre = boucle.create_window(attributs).unwrap();
        let RawWindowHandle::Win32(w) = fenetre.window_handle().unwrap().as_raw() else {
            unreachable!()
        };
        let hwnd = HWND(w.hwnd.get() as *mut std::ffi::c_void);

        let [entiere, dessinee] = cadres(hwnd);
        assert_eq!(dessinee[1], entiere[1] + 1, "winit ne décale plus : retirer la réponse");
        for _ in 0..2 {
            assert!(montrer_ligne_pour_ligne(hwnd));
            let [entiere, dessinee] = cadres(hwnd);
            assert_eq!(dessinee, entiere);
        }
        fenetre.set_outer_position(winit::dpi::PhysicalPosition::new(10, 20));
        let _ = fenetre.request_inner_size(winit::dpi::PhysicalSize::new(120, 90));
        let [entiere, dessinee] = cadres(hwnd);
        assert_eq!(dessinee, entiere);
        assert_eq!(entiere, [10, 20, 130, 110]);
    }

    fn alpha(octets: &[u8], cote: u32, x: u32, y: u32) -> u8 {
        octets[((y * cote + x) * 4 + 3) as usize]
    }

    #[test]
    fn le_pictogramme_dessine_quatre_coins_et_rien_au_milieu() {
        let cote = 36;
        let octets = pictogramme(cote, true);
        assert_eq!(octets.len(), (cote * cote * 4) as usize);
        // Les quatre coins du viseur sont pleins, le centre et les bords vides.
        for (x, y) in [(7, 6), (28, 6), (7, 29), (28, 29)] {
            assert!(alpha(&octets, cote, x, y) > 200, "coin ({x}, {y}) vide");
        }
        assert_eq!(alpha(&octets, cote, 18, 18), 0);
        assert_eq!(alpha(&octets, cote, 0, 0), 0);
        // Symétrique : un coin mal placé se verrait ici.
        for y in 0..cote {
            for x in 0..cote {
                assert_eq!(
                    alpha(&octets, cote, x, y),
                    alpha(&octets, cote, cote - 1 - x, y),
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn le_pictogramme_de_windows_a_un_fond() {
        let cote = 32;
        let octets = pictogramme(cote, false);
        assert_eq!(alpha(&octets, cote, 16, 16), 255);
        assert_eq!(
            &octets[((16 * cote + 16) * 4) as usize..][..3],
            [0, 104, 214]
        );
    }

    /// Issue #19 : une copie qui passerait par `copy_image` d'egui redonnerait du TIFF sous
    /// macOS, sans rien signaler. Toute copie d'image passe donc par [`copier_image`].
    #[test]
    fn toute_copie_d_image_passe_par_copier_image() {
        fn sources(dossier: &Path, trouvees: &mut Vec<std::path::PathBuf>) {
            for entree in std::fs::read_dir(dossier).unwrap() {
                let chemin = entree.unwrap().path();
                if chemin.is_dir() {
                    sources(&chemin, trouvees);
                } else if chemin.extension().is_some_and(|e| e == "rs") {
                    trouvees.push(chemin);
                }
            }
        }
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut fichiers = Vec::new();
        sources(&racine, &mut fichiers);
        assert!(
            fichiers.len() > 10,
            "les sources ne sont pas là : {racine:?}"
        );
        let fautifs: Vec<_> = fichiers
            .iter()
            .filter(|f| !f.ends_with("plateforme.rs"))
            .filter(|f| std::fs::read_to_string(f).unwrap().contains("copy_image("))
            .collect();
        assert!(
            fautifs.is_empty(),
            "copie d'image hors de plateforme::copier_image : {fautifs:?}"
        );
    }

    /// Issue #33 : seul un dépôt compte comme tel ; un glisser abandonné ne ferme pas la
    /// vignette.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[test]
    fn seul_un_depot_ferme_la_vignette() {
        assert!(est_un_depot(&drag::DragResult::Dropped));
        assert!(!est_un_depot(&drag::DragResult::Cancel));
    }

    /// Issue #19 : le presse-papiers de macOS reçoit le PNG, pas le TIFF qu'écrit arboard —
    /// et celui qui demande du TIFF, comme arboard quand on colle dans l'éditeur, en reçoit
    /// encore. Issue #32 : il reçoit aussi le fichier, et ce fichier est le PNG posé. Sur un
    /// presse-papiers à part : celui de l'utilisateur n'est pas touché.
    #[cfg(target_os = "macos")]
    #[test]
    fn le_presse_papiers_de_macos_recoit_le_png_et_son_fichier() {
        use objc2_app_kit::{
            NSPasteboard, NSPasteboardTypeFileURL, NSPasteboardTypePNG, NSPasteboardTypeTIFF,
        };
        use objc2_foundation::NSURL;
        let mut octets = Vec::new();
        for y in 0..40u32 {
            for x in 0..60u32 {
                octets.extend_from_slice(&[(x * 4) as u8, (y * 6) as u8, 90, 255]);
            }
        }
        let image = ccraft_coeur::ImageRvba::new(60, 40, octets).unwrap();
        let png = ccraft_coeur::encoder_png(&image).unwrap();
        let dossier = std::env::temp_dir().join(format!(
            "capture-craft-presse-papiers-{}",
            std::process::id()
        ));
        let fichier = crate::copie::ecrire(
            &dossier,
            "2026-11-20 09.15.00 Safari.png",
            &png,
            std::time::SystemTime::now(),
        )
        .unwrap();

        let presse_papiers = NSPasteboard::pasteboardWithUniqueName();
        let resultat = ecrire_png_et_fichier(&presse_papiers, Some(&png), Some(&fichier));
        let (type_png, type_tiff, type_fichier) = unsafe {
            (
                NSPasteboardTypePNG,
                NSPasteboardTypeTIFF,
                NSPasteboardTypeFileURL,
            )
        };
        let types: Vec<String> = presse_papiers
            .types()
            .map(|t| t.iter().map(|t| t.to_string()).collect())
            .unwrap_or_default();
        let lu = presse_papiers.dataForType(type_png).map(|d| d.to_vec());
        let tiff = presse_papiers.dataForType(type_tiff).map(|d| d.len());
        let chemin = presse_papiers
            .stringForType(type_fichier)
            .and_then(|adresse| NSURL::URLWithString(&adresse))
            .and_then(|url| url.path())
            .map(|chemin| std::path::PathBuf::from(chemin.to_string()));
        let elements = presse_papiers.pasteboardItems().map_or(0, |e| e.count());
        let () = unsafe { objc2::msg_send![&presse_papiers, releaseGlobally] };

        assert_eq!(resultat, Ok(()));
        assert_eq!(
            types.first().map(String::as_str),
            Some("public.png"),
            "le premier type offert n'est pas le PNG : {types:?}"
        );
        assert_eq!(
            lu.as_deref(),
            Some(png.as_slice()),
            "le PNG lu n'est pas celui écrit"
        );
        assert!(
            tiff.is_some_and(|n| n > 0),
            "le TIFF n'est plus offert : coller dans l'éditeur ne marcherait plus"
        );
        assert_eq!(
            elements, 1,
            "l'image et le fichier ne sont plus un seul élément"
        );
        let chemin = chemin.expect("le presse-papiers ne porte pas le fichier");
        assert_eq!(
            std::fs::read(&chemin).unwrap(),
            png,
            "le fichier posé n'est pas le PNG posé : {}",
            chemin.display()
        );
        let _ = std::fs::remove_dir_all(&dossier);
    }

    #[test]
    fn une_position_du_systeme_devient_des_points_d_egui() {
        let p = vers_points([3000.0, 300.0], 1.5);
        if cfg!(target_os = "windows") {
            assert_eq!(p, [2000.0, 200.0]);
        } else {
            assert_eq!(p, [3000.0, 300.0]);
        }
    }
}
