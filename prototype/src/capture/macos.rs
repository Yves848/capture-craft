//! ScreenCaptureKit, par les liaisons brutes `objc2-screen-capture-kit`.
//!
//! Écrit sans pouvoir être exécuté : la machine de développement est sous Linux. Seuls les
//! types sont contrôlés. Chaque appel du système est donc entouré de ce qu'il faut pour
//! qu'un échec se lise dans le rapport plutôt que de se deviner.

use super::{Autorisation, Ecran, Prise};
use crate::geometrie::{ImageRvba, Ordre, en_rvba};
use block2::RcBlock;
use objc2::AllocAnyThread;
use objc2::rc::Retained;
use objc2_core_graphics::{
    CGDataProvider, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo, CGPreflightScreenCaptureAccess,
    CGRequestScreenCaptureAccess,
};
use objc2_foundation::{NSArray, NSError};
use objc2_screen_capture_kit::{
    SCContentFilter, SCDisplay, SCScreenshotManager, SCShareableContent, SCStreamConfiguration,
    SCWindow,
};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Un objet du système qu'on fait passer d'un fil à l'autre.
///
/// Les blocs de fin de ScreenCaptureKit s'exécutent sur une file du système ; le contenu
/// qu'ils reçoivent est un instantané immuable, qu'on se contente de relire depuis le fil
/// principal. C'est ce qui rend le passage sûr, et rien d'autre.
struct Passe<T>(T);
unsafe impl<T> Send for Passe<T> {}

fn texte_de(erreur: *mut NSError) -> String {
    if erreur.is_null() {
        return "erreur sans description".into();
    }
    let erreur = unsafe { &*erreur };
    format!("{} (code {})", erreur.localizedDescription(), erreur.code())
}

pub fn autorisation() -> Autorisation {
    if CGPreflightScreenCaptureAccess() {
        return Autorisation { accordee: true, detail: "enregistrement de l'écran autorisé".into() };
    }
    // Affiche l'invite du système si elle ne l'a jamais été ; rend faux tant que
    // l'utilisateur n'a pas accordé l'autorisation et relancé le programme.
    let apres_demande = CGRequestScreenCaptureAccess();
    Autorisation {
        accordee: apres_demande,
        detail: "enregistrement de l'écran non autorisé : l'accorder à l'application qui lance \
                 le prototype — le terminal — dans Réglages Système › Confidentialité et \
                 sécurité › Enregistrement de l'écran, puis relancer"
            .into(),
    }
}

fn contenu_partageable() -> Result<Retained<SCShareableContent>, String> {
    let (vers, depuis) = mpsc::channel();
    let bloc = RcBlock::new(move |contenu: *mut SCShareableContent, erreur: *mut NSError| {
        let resultat = match unsafe { Retained::retain(contenu) } {
            Some(c) => Ok(Passe(c)),
            None => Err(texte_de(erreur)),
        };
        let _ = vers.send(resultat);
    });
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&bloc) };
    match depuis.recv_timeout(Duration::from_secs(30)) {
        Ok(Ok(Passe(contenu))) => Ok(contenu),
        Ok(Err(e)) => Err(format!("liste des écrans refusée : {e}")),
        Err(_) => Err("liste des écrans : aucune réponse du système en 30 secondes".into()),
    }
}

/// Lit les pixels d'une image du système. S'exécute dans le bloc de fin, sur la file du
/// système : l'image ne quitte pas ce fil, seuls ses octets en sortent.
fn pixels(image: &CGImage) -> Result<(ImageRvba, String), String> {
    let largeur = CGImage::width(Some(image));
    let hauteur = CGImage::height(Some(image));
    let pas = CGImage::bytes_per_row(Some(image));
    let bits = CGImage::bits_per_pixel(Some(image));
    let alpha = CGImage::alpha_info(Some(image));
    let sens = CGImage::byte_order_info(Some(image));
    let format = format!(
        "{largeur}×{hauteur}, {bits} bits par pixel, {pas} octets par ligne, alpha {alpha:?}, sens {sens:?}"
    );
    if bits != 32 {
        return Err(format!("format d'image inattendu : {format}"));
    }
    let alpha_en_premier = match alpha {
        CGImageAlphaInfo::PremultipliedFirst | CGImageAlphaInfo::First | CGImageAlphaInfo::NoneSkipFirst => true,
        CGImageAlphaInfo::PremultipliedLast | CGImageAlphaInfo::Last | CGImageAlphaInfo::NoneSkipLast => false,
        _ => return Err(format!("place de l'alpha inattendue : {format}")),
    };
    let mot_inverse = match sens {
        CGImageByteOrderInfo::Order32Little => true,
        CGImageByteOrderInfo::OrderDefault | CGImageByteOrderInfo::Order32Big => false,
        _ => return Err(format!("sens des octets inattendu : {format}")),
    };
    let ordre = Ordre::depuis(alpha_en_premier, mot_inverse);
    let fournisseur = CGImage::data_provider(Some(image)).ok_or("image sans fournisseur de données")?;
    let donnees = CGDataProvider::data(Some(&fournisseur)).ok_or("image sans données")?;
    let octets = donnees.to_vec();
    let rvba = en_rvba(&octets, largeur as u32, hauteur as u32, pas, ordre).map_err(|e| format!("{e} — {format}"))?;
    Ok((
        ImageRvba { largeur: largeur as u32, hauteur: hauteur as u32, octets: rvba },
        format!("{format}, lu comme {ordre:?}"),
    ))
}

fn capturer(ecran: &SCDisplay) -> (Result<ImageRvba, String>, Vec<String>, Option<f32>) {
    let mut details = Vec::new();
    let aucune_fenetre = NSArray::<SCWindow>::new();
    let filtre = unsafe {
        SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), ecran, &aucune_fenetre)
    };

    // La taille en pixels vient du filtre lui-même : c'est la seule source qui tienne
    // compte du mode d'affichage réel de l'écran.
    let info = unsafe { SCShareableContent::infoForFilter(&filtre) };
    let densite = unsafe { info.pointPixelScale() };
    let zone = unsafe { info.contentRect() };
    let densite_utile = if densite > 0.0 { densite as f64 } else { 1.0 };
    let largeur = (zone.size.width * densite_utile).round() as usize;
    let hauteur = (zone.size.height * densite_utile).round() as usize;
    details.push(format!(
        "filtre : {}×{} points, densité {densite}, donc {largeur}×{hauteur} pixels demandés",
        zone.size.width, zone.size.height
    ));
    if largeur == 0 || hauteur == 0 {
        return (Err("le système annonce un écran de taille nulle".into()), details, Some(densite));
    }

    let reglages = unsafe { SCStreamConfiguration::new() };
    unsafe {
        reglages.setWidth(largeur);
        reglages.setHeight(hauteur);
        reglages.setShowsCursor(false);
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
            &filtre,
            &reglages,
            Some(&bloc),
        );
    }
    let image = match depuis.recv_timeout(Duration::from_secs(15)) {
        Ok(Ok((image, format))) => {
            details.push(format!("image reçue : {format}"));
            Ok(image)
        }
        Ok(Err(e)) => Err(e),
        Err(_) => Err("aucune image reçue du système en 15 secondes".into()),
    };
    (image, details, Some(densite))
}

pub fn capturer_tout() -> Result<Vec<Prise>, String> {
    let contenu = contenu_partageable()?;
    let ecrans = unsafe { contenu.displays() };
    let mut prises = Vec::new();
    for (rang, ecran) in ecrans.iter().enumerate() {
        let cadre = unsafe { ecran.frame() };
        let identifiant = unsafe { ecran.displayID() };
        let debut = Instant::now();
        let (image, details, densite) = capturer(&ecran);
        prises.push(Prise {
            ecran: Ecran {
                rang,
                nom: format!("écran {identifiant}"),
                origine_points: Some([cadre.origin.x as f32, cadre.origin.y as f32]),
                taille_points: Some([cadre.size.width as f32, cadre.size.height as f32]),
                densite,
            },
            image,
            duree_ms: debut.elapsed().as_secs_f64() * 1000.0,
            details,
        });
    }
    if prises.is_empty() {
        return Err("le système ne liste aucun écran".into());
    }
    Ok(prises)
}
