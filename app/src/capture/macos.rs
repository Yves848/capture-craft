//! ScreenCaptureKit, par les liaisons brutes `objc2-screen-capture-kit` — ADR 0010.
//!
//! Écrit et contrôlé en types sous Linux : ce code ne tourne que sur le Mac d'Yves. Chaque
//! appel du système est donc entouré de ce qu'il faut pour qu'un échec se lise plutôt que
//! de se deviner.
//!
//! Deux pannes silencieuses sont gardées ici :
//!
//! - **sans autorisation**, ScreenCaptureKit rend le fond d'écran seul, ou une image grise,
//!   sans erreur : l'autorisation se demande avant ([`Capteur::autorisation`]), et la chaîne
//!   refuse en plus une image unie ;
//! - **un écran à gamut large** (P3, tous les Mac récents) rendrait des pixels dans son
//!   propre espace de couleur, qu'un PNG sans profil ferait lire comme du sRGB — des
//!   couleurs décalées. On demande à ScreenCaptureKit de convertir en sRGB.

use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use ccraft_coeur::ImageRvba;
use objc2::AllocAnyThread;
use objc2::rc::Retained;
use objc2_core_foundation::{CFDictionary, CFNumber, CFString, CFType, CGRect};
use objc2_core_graphics::{
    CGDataProvider, CGDisplayBounds, CGError, CGEvent, CGGetActiveDisplayList, CGImage,
    CGImageAlphaInfo, CGImageByteOrderInfo, CGPreflightScreenCaptureAccess,
    CGRectMakeWithDictionaryRepresentation, CGRequestScreenCaptureAccess,
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGColorSpaceSRGB, kCGNullWindowID,
    kCGWindowBounds, kCGWindowLayer, kCGWindowName, kCGWindowOwnerName, kCGWindowOwnerPID,
};
use objc2_foundation::{NSArray, NSError};
use objc2_screen_capture_kit::{
    SCContentFilter, SCDisplay, SCRunningApplication, SCScreenshotManager, SCShareableContent,
    SCStreamConfiguration, SCWindow,
};

use super::geometrie::{Ordre, en_rvba};
use super::nos_fenetres::{est_ephemere, se_choisit};
use super::{Autorisation, Capteur, Ecran, Fenetre, Placement, Prise};
use crate::langue::tr;

pub struct ScreenCaptureKit;

/// Un objet du système qu'on fait passer d'un fil à l'autre.
///
/// Les blocs de fin de ScreenCaptureKit s'exécutent sur une file du système ; le contenu
/// qu'ils reçoivent est un instantané immuable, qu'on se contente de relire depuis le fil
/// principal. C'est ce qui rend le passage sûr, et rien d'autre.
struct Passe<T>(T);
unsafe impl<T> Send for Passe<T> {}

pub(crate) fn texte_de(erreur: *mut NSError) -> String {
    if erreur.is_null() {
        return tr().capture.erreur_sans_description.into();
    }
    let erreur = unsafe { &*erreur };
    (tr().capture.erreur_et_code)(&erreur.localizedDescription().to_string(), erreur.code())
}

impl Capteur for ScreenCaptureKit {
    fn nom(&self) -> &'static str {
        "ScreenCaptureKit"
    }

    fn autorisation(&self) -> Autorisation {
        if CGPreflightScreenCaptureAccess() {
            return Autorisation {
                accordee: true,
                detail: tr().capture.ecran_autorise.into(),
            };
        }
        // Affiche l'invite du système si elle ne l'a jamais été ; rend faux tant que
        // l'utilisateur n'a pas accordé l'autorisation et relancé l'application.
        let apres_demande = CGRequestScreenCaptureAccess();
        Autorisation {
            accordee: apres_demande,
            detail: tr().capture.ecran_non_autorise.into(),
        }
    }

    fn fenetres(&self) -> Vec<Fenetre> {
        fenetres_a_l_ecran()
    }

    /// Un événement vide porte la position du pointeur dans le repère des écrans de Core
    /// Graphics — origine au coin haut-gauche de l'écran principal, y vers le bas —, celui
    /// des cadres de ScreenCaptureKit. `NSEvent::mouseLocation` la donnerait dans le repère
    /// d'AppKit, à retourner. Lire la position ne demande aucune autorisation.
    fn pointeur(&self) -> Option<[f64; 2]> {
        let evenement = CGEvent::new(None)?;
        let p = CGEvent::location(Some(&evenement));
        Some([p.x, p.y])
    }

    /// Les écrans actifs, par Core Graphics : leurs bornes sont dans le repère des cadres de
    /// ScreenCaptureKit — en points, origine au coin haut-gauche de l'écran principal —, et
    /// les lire ne demande aucune autorisation.
    fn cadres_des_ecrans(&self) -> Option<Vec<[f64; 4]>> {
        let mut ecrans = [0u32; 32];
        let mut nombre = 0u32;
        let erreur = unsafe {
            CGGetActiveDisplayList(ecrans.len() as u32, ecrans.as_mut_ptr(), &mut nombre)
        };
        if erreur != CGError::Success {
            return None;
        }
        Some(
            ecrans
                .iter()
                .take(nombre as usize)
                .map(|&ecran| {
                    let r = CGDisplayBounds(ecran);
                    [r.origin.x, r.origin.y, r.size.width, r.size.height]
                })
                .collect(),
        )
    }

    fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
        let contenu = contenu_partageable()?;
        let ecrans = unsafe { contenu.displays() };
        // Ce qui nous sert à capturer — la vignette d'une capture précédente, l'icône de la
        // barre des menus — ne doit pas entrer dans l'image : l'application est exclue, et ses
        // fenêtres de travail exceptées (issue #78, ADR 0056).
        let pid = std::process::id() as i32;
        let nous: Vec<Retained<SCRunningApplication>> = unsafe { contenu.applications() }
            .iter()
            .filter(|a| unsafe { a.processID() } == pid)
            .collect();
        let nous = NSArray::from_retained_slice(&nous);
        let de_travail = NSArray::from_retained_slice(&nos_fenetres_de_travail(&contenu, pid));
        let mut prises = Vec::new();
        for (rang, ecran) in ecrans.iter().enumerate() {
            let cadre = unsafe { ecran.frame() };
            let identifiant = unsafe { ecran.displayID() };
            let (image, avertissements) = capturer(&ecran, &nous, &de_travail);
            let rect = [
                cadre.origin.x,
                cadre.origin.y,
                cadre.size.width,
                cadre.size.height,
            ];
            // Le Dock et la barre des menus mangent les bords : la vignette s'en tient à
            // l'écart d'une marge fixe plutôt que de lire la zone visible d'AppKit, dont le
            // repère a son origine en bas.
            let zone_utile = [rect[0], rect[1] + 30.0, rect[2], rect[3] - 30.0 - 80.0];
            prises.push(Prise {
                ecran: Ecran {
                    rang,
                    nom: (tr().capture.ecran)(&identifiant.to_string()),
                    cadre: Some(rect),
                    zone_utile: Some(zone_utile),
                    unite_par_point: 1.0,
                    placement: Placement::Geometrie {
                        origine: [rect[0] as f32, rect[1] as f32],
                        taille: [rect[2] as f32, rect[3] as f32],
                    },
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

/// Nos fenêtres qui entrent dans l'image : l'éditeur, la bibliothèque, les réglages, et la
/// feuille d'une alerte, qui n'a pas de titre. Au niveau ordinaire seulement : les vignettes,
/// les épingles et l'icône de la barre des menus sont au-dessus.
pub(crate) fn nos_fenetres_de_travail(
    contenu: &SCShareableContent,
    pid: i32,
) -> Vec<Retained<SCWindow>> {
    unsafe { contenu.windows() }
        .iter()
        .filter(|f| unsafe {
            f.windowLayer() == 0
                && f.owningApplication().is_some_and(|a| a.processID() == pid)
                && !f.title().is_some_and(|t| est_ephemere(&t.to_string()))
        })
        .collect()
}

pub(crate) fn contenu_partageable() -> Result<Retained<SCShareableContent>, String> {
    let (vers, depuis) = mpsc::channel();
    let bloc = RcBlock::new(
        move |contenu: *mut SCShareableContent, erreur: *mut NSError| {
            let resultat = match unsafe { Retained::retain(contenu) } {
                Some(c) => Ok(Passe(c)),
                None => Err(texte_de(erreur)),
            };
            let _ = vers.send(resultat);
        },
    );
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&bloc) };
    match depuis.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(Passe(contenu))) => Ok(contenu),
        Ok(Err(e)) => Err((tr().capture.liste_refusee)(&e)),
        Err(_) => Err(tr().capture.liste_sans_reponse.into()),
    }
}

/// Lit les pixels d'une image du système. S'exécute dans le bloc de fin, sur la file du
/// système : l'image ne quitte pas ce fil, seuls ses octets en sortent.
fn pixels(image: &CGImage) -> Result<ImageRvba, String> {
    let largeur = CGImage::width(Some(image));
    let hauteur = CGImage::height(Some(image));
    let pas = CGImage::bytes_per_row(Some(image));
    let bits = CGImage::bits_per_pixel(Some(image));
    let alpha = CGImage::alpha_info(Some(image));
    let sens = CGImage::byte_order_info(Some(image));
    let format = (tr().capture.format_detail)(
        largeur,
        hauteur,
        bits,
        pas,
        &format!("{alpha:?}"),
        &format!("{sens:?}"),
    );
    if bits != 32 {
        return Err((tr().capture.format_d_image)(&format));
    }
    let alpha_en_premier = match alpha {
        CGImageAlphaInfo::PremultipliedFirst
        | CGImageAlphaInfo::First
        | CGImageAlphaInfo::NoneSkipFirst => true,
        CGImageAlphaInfo::PremultipliedLast
        | CGImageAlphaInfo::Last
        | CGImageAlphaInfo::NoneSkipLast => false,
        _ => return Err((tr().capture.alpha_inattendu)(&format)),
    };
    let mot_inverse = match sens {
        CGImageByteOrderInfo::Order32Little => true,
        CGImageByteOrderInfo::OrderDefault | CGImageByteOrderInfo::Order32Big => false,
        _ => return Err((tr().capture.sens_inattendu)(&format)),
    };
    let ordre = Ordre::depuis(alpha_en_premier, mot_inverse);
    let fournisseur = CGImage::data_provider(Some(image)).ok_or(tr().capture.sans_fournisseur)?;
    let donnees = CGDataProvider::data(Some(&fournisseur)).ok_or(tr().capture.sans_donnees)?;
    en_rvba(
        &donnees.to_vec(),
        largeur as u32,
        hauteur as u32,
        pas,
        ordre,
    )
    .map_err(|e| format!("{e} — {format}"))
}

fn capturer(
    ecran: &SCDisplay,
    exclues: &NSArray<SCRunningApplication>,
    sauf: &NSArray<SCWindow>,
) -> (Result<ImageRvba, String>, Vec<String>) {
    let filtre = unsafe {
        SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(
            SCContentFilter::alloc(),
            ecran,
            exclues,
            sauf,
        )
    };

    image_du_filtre(&filtre, false)
}

fn image_du_filtre(
    filtre: &SCContentFilter,
    fenetre: bool,
) -> (Result<ImageRvba, String>, Vec<String>) {
    // La taille en pixels vient du filtre lui-même : c'est la seule source qui tienne
    // compte du mode d'affichage réel de l'écran. Une taille lue ailleurs — celle de
    // l'écran en points, multipliée par la densité d'un autre écran — ferait une image
    // floue, rééchantillonnée par le système.
    let info = unsafe { SCShareableContent::infoForFilter(filtre) };
    let densite = unsafe { info.pointPixelScale() };
    let zone = unsafe { info.contentRect() };
    let densite_utile = if densite > 0.0 {
        f64::from(densite)
    } else {
        1.0
    };
    let largeur = (zone.size.width * densite_utile).round() as usize;
    let hauteur = (zone.size.height * densite_utile).round() as usize;
    if largeur == 0 || hauteur == 0 {
        return (Err(tr().capture.ecran_de_taille_nulle.into()), Vec::new());
    }

    let reglages = unsafe { SCStreamConfiguration::new() };
    unsafe {
        reglages.setWidth(largeur);
        reglages.setHeight(hauteur);
        reglages.setShowsCursor(false);
        if fenetre {
            reglages.setIgnoreShadowsSingleWindow(true);
        }
        // La garde du gamut large : des pixels en sRGB, quel que soit l'écran.
        reglages.setColorSpaceName(kCGColorSpaceSRGB);
    }

    let (vers, depuis) = mpsc::channel();
    let bloc = RcBlock::new(move |image: *mut CGImage, erreur: *mut NSError| {
        let resultat = match unsafe { image.as_ref() } {
            Some(image) => pixels(image),
            None => Err(texte_de(erreur)),
        };
        let _ = vers.send(resultat);
    });
    unsafe {
        SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
            filtre,
            &reglages,
            Some(&bloc),
        );
    }
    let image = match depuis.recv_timeout(Duration::from_secs(10)) {
        Ok(resultat) => resultat,
        Err(_) => Err(tr().capture.aucune_image_du_systeme.into()),
    };
    (image, Vec::new())
}

/// Les fenêtres ordinaires à l'écran, de la plus en avant à la plus en arrière — l'ordre
/// que `CGWindowListCopyWindowInfo` garantit —, celles des nôtres qui servent à capturer
/// exceptées.
///
/// Le titre d'une fenêtre n'est donné qu'avec l'autorisation d'enregistrer l'écran : sans
/// elle, il manque, et la provenance n'a que le nom de l'application.
fn fenetres_a_l_ecran() -> Vec<Fenetre> {
    inventaire_des_fenetres(false)
        .into_iter()
        .map(|(f, _, _)| f)
        .collect()
}

fn inventaire_des_fenetres(toutes: bool) -> Vec<(Fenetre, u32, u32)> {
    let options =
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(liste) = CGWindowListCopyWindowInfo(options, kCGNullWindowID) else {
        return Vec::new();
    };
    let pid = i64::from(std::process::id());
    let mut fenetres = Vec::new();
    for i in 0..liste.count() {
        let valeur = unsafe { liste.value_at_index(i) };
        let Some(dico) = (unsafe { (valeur as *const CFType).as_ref() })
            .and_then(|t| t.downcast_ref::<CFDictionary>())
        else {
            continue;
        };
        let champ = |cle: &CFString| -> Option<&CFType> {
            let v = unsafe { dico.value((cle as *const CFString).cast()) };
            unsafe { (v as *const CFType).as_ref() }
        };
        let nombre = |cle: &CFString| {
            champ(cle)
                .and_then(|t| t.downcast_ref::<CFNumber>())
                .and_then(CFNumber::as_i64)
        };
        let texte = |cle: &CFString| {
            champ(cle)
                .and_then(|t| t.downcast_ref::<CFString>())
                .map(|s| s.to_string())
                .filter(|s| !s.trim().is_empty())
        };
        // Les fenêtres des applications sont au niveau 0 ; la barre des menus, le Dock et
        // les menus déroulants au-dessus.
        if !toutes && nombre(unsafe { kCGWindowLayer }) != Some(0) {
            continue;
        }
        let titre = texte(unsafe { kCGWindowName });
        let a_nous = nombre(unsafe { kCGWindowOwnerPID }) == Some(pid);
        if !toutes && !se_choisit(a_nous, titre.as_deref()) {
            continue;
        }
        let mut cadre = CGRect::default();
        let lu = champ(unsafe { kCGWindowBounds })
            .and_then(|t| t.downcast_ref::<CFDictionary>())
            .is_some_and(|d| unsafe {
                CGRectMakeWithDictionaryRepresentation(Some(d), &mut cadre)
            });
        if !lu {
            continue;
        }
        let numero =
            nombre(unsafe { objc2_core_graphics::kCGWindowNumber }).unwrap_or_default() as u32;
        let mut proprietaire = nombre(unsafe { kCGWindowOwnerPID }).unwrap_or_default() as u32;
        if toutes {
            let niveau = nombre(unsafe { kCGWindowLayer }).unwrap_or(-1);
            proprietaire = super::ciblee::proprietaire(proprietaire, numero, niveau, a_nous);
        }
        fenetres.push((
            Fenetre {
                application: texte(unsafe { kCGWindowOwnerName }),
                titre,
                cadre: [
                    cadre.origin.x,
                    cadre.origin.y,
                    cadre.size.width,
                    cadre.size.height,
                ],
            },
            numero,
            proprietaire,
        ));
    }
    fenetres
}

pub(super) fn cibles() -> Vec<super::ciblee::Cible> {
    inventaire_des_fenetres(true)
        .into_iter()
        .map(|(f, id, pid)| super::ciblee::Cible {
            id: id.to_string(),
            pid,
            application: f.application.unwrap_or_default(),
            titre: f.titre.unwrap_or_default(),
            cadre: f.cadre,
        })
        .collect()
}

pub(super) fn bouton() -> Option<([f64; 2], bool)> {
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGMouseButton};
    Some((
        ScreenCaptureKit.pointeur()?,
        CGEventSource::button_state(
            CGEventSourceStateID::CombinedSessionState,
            CGMouseButton::Left,
        ),
    ))
}

fn filtre_cible(cible: &super::ciblee::Cible) -> Result<Retained<SCContentFilter>, String> {
    if !CGPreflightScreenCaptureAccess() {
        return Err(tr().capture.ecran_non_autorise.into());
    }
    let contenu = contenu_partageable()?;
    let fenetre = unsafe { contenu.windows() }
        .iter()
        .find(|f| unsafe {
            f.isOnScreen()
                && f.windowLayer() == 0
                && f.windowID().to_string() == cible.id
                && f.owningApplication()
                    .is_some_and(|a| a.processID() as u32 == cible.pid)
        })
        .ok_or(tr().procedure.hors_perimetre)?;
    let filtre = unsafe {
        SCContentFilter::initWithDesktopIndependentWindow(SCContentFilter::alloc(), &fenetre)
    };
    Ok(filtre)
}
pub(super) fn isoler(cible: &super::ciblee::Cible) -> Result<(ImageRvba, Option<f64>), String> {
    let filtre = filtre_cible(cible)?;
    let echelle = unsafe { SCShareableContent::infoForFilter(&filtre).pointPixelScale() };
    let image = image_du_filtre(&filtre, true).0?;
    Ok((image, Some(f64::from(echelle))))
}
pub(super) fn dimensions_cible(cible: &super::ciblee::Cible) -> Option<([u32; 2], f64)> {
    let filtre = filtre_cible(cible).ok()?;
    let info = unsafe { SCShareableContent::infoForFilter(&filtre) };
    let k = unsafe { info.pointPixelScale() } as f64;
    let dimensions = unsafe { info.contentRect() }.size;
    Some((
        [
            (dimensions.width * k).round() as u32,
            (dimensions.height * k).round() as u32,
        ],
        k,
    ))
}

pub(super) fn pilotage() -> bool {
    objc2_core_graphics::CGPreflightPostEventAccess()
}
pub(super) fn avancer(
    c: &super::ciblee::Cible,
    [x, y]: [f64; 2],
    horizontal: bool,
    pas: i32,
) -> bool {
    use objc2_core_graphics::CGScrollEventUnit;
    let (a, b) = if horizontal { (0, -pas) } else { (-pas, 0) };
    let Some(event) = CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 2, a, b, 0)
    else {
        return false;
    };
    let mut point = CGEvent::location(Some(&event));
    point.x = x;
    point.y = y;
    CGEvent::set_location(Some(&event), point);
    CGEvent::post_to_pid(c.pid as i32, Some(&event));
    true
}
