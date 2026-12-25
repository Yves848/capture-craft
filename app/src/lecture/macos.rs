//! Le texte d'une image, par Vision — ADR 0039.
//!
//! `VNRecognizeTextRequest`, au niveau *précis*, avec la correction de la langue : c'est le
//! moteur de CleanShot X et de l'app Photos. L'image lui arrive en PNG, par `NSData` : il la
//! décode lui-même, et aucun format de pixels ne se devine ici.
//!
//! Vision rend un cadre par ligne, en coordonnées normalisées dont l'origine est en bas à
//! gauche ; le cœur les attend en pixels, l'origine en haut à gauche. Le cadre de chaque mot —
//! ce que le masquage assisté masque (issue #62) — se demande au candidat retenu, par la plage
//! de ses caractères.

use ccraft_coeur::{ImageRvba, LigneLue, MotLu, encoder_png};
use objc2::AllocAnyThread;
use objc2::rc::autoreleasepool;
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSRange, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizedText, VNRequest,
    VNRequestTextRecognitionLevel,
};

use super::langue_de;
use crate::langue::tr;

pub fn reconnaitre(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    let (largeur, hauteur) = (f64::from(image.largeur()), f64::from(image.hauteur()));
    // Un fil à part n'a pas de réserve d'objets libérés plus tard : sans elle, ce que Vision
    // y laisse ne se libère jamais.
    autoreleasepool(|_| {
        let requete = VNRecognizeTextRequest::new();
        requete.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        requete.setUsesLanguageCorrection(true);
        // La documentation donne un trente-deuxième de la hauteur de l'image par défaut, qui
        // ignorerait le texte d'une fenêtre sur la capture d'un écran entier ; macOS 27 vaut
        // déjà zéro. Posé ici, le seuil ne dépend pas de la version — sans essai qui le
        // garde : sur le Mac de l'essai, l'ôter ne change rien.
        requete.setMinimumTextHeight(0.0);
        match langue {
            None => requete.setAutomaticallyDetectsLanguage(true),
            Some(code) => {
                // SAFETY : une méthode de Vision sans argument, qui rend une liste ou une erreur.
                let offertes = unsafe { requete.supportedRecognitionLanguagesAndReturnError() }
                    .map_err(|e| {
                        (tr().lecture.moteur_en_echec)(&e.localizedDescription().to_string())
                    })?;
                let etiquettes: Vec<String> = offertes.iter().map(|l| l.to_string()).collect();
                let Some(choisie) = etiquettes.iter().find(|e| langue_de(e) == code) else {
                    return Err((tr().lecture.langue_absente_macos)(
                        code,
                        &etiquettes.join(", "),
                    ));
                };
                requete.setAutomaticallyDetectsLanguage(false);
                requete.setRecognitionLanguages(&NSArray::from_retained_slice(&[
                    NSString::from_str(choisie),
                ]));
            }
        }
        let donnees = NSData::with_bytes(&png);
        let gestionnaire = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &donnees,
            &NSDictionary::new(),
        );
        let requetes: [&VNRequest; 1] = [&requete];
        gestionnaire
            .performRequests_error(&NSArray::from_slice(&requetes))
            .map_err(|e| (tr().lecture.moteur_en_echec)(&e.localizedDescription().to_string()))?;
        let en_pixels = |cadre: CGRect| {
            [
                (cadre.origin.x * largeur) as f32,
                ((1.0 - cadre.origin.y - cadre.size.height) * hauteur) as f32,
                (cadre.size.width * largeur) as f32,
                (cadre.size.height * hauteur) as f32,
            ]
        };
        let mut lignes = Vec::new();
        for observation in requete.results().unwrap_or_default().iter() {
            let Some(meilleur) = observation.topCandidates(1).firstObject() else {
                continue;
            };
            // SAFETY : une propriété de l'observation, lue seulement.
            let cadre = unsafe { observation.boundingBox() };
            let texte = meilleur.string().to_string();
            lignes.push(LigneLue {
                mots: mots(&meilleur, &texte, en_pixels),
                texte,
                cadre: en_pixels(cadre),
            });
        }
        Ok(lignes)
    })
}

/// Les mots de `texte`, le candidat retenu, chacun avec le cadre que Vision donne à la plage
/// de ses caractères — en unités UTF-16, celles de `NSString`. Un cadre que Vision refuse
/// laisse la liste vide : la ligne entière compte alors pour un mot, et le masque couvre plus
/// que le secret plutôt que moins.
fn mots(
    candidat: &VNRecognizedText,
    texte: &str,
    en_pixels: impl Fn(CGRect) -> [f32; 4],
) -> Vec<MotLu> {
    let mut mots = Vec::new();
    let mut position = 0;
    for morceau in texte.split(char::is_whitespace) {
        let longueur = morceau.encode_utf16().count();
        if longueur > 0 {
            let plage = NSRange::new(position, longueur);
            // SAFETY : une plage du texte du candidat lui-même ; Vision rend un cadre ou une
            // erreur.
            let Ok(rectangle) = (unsafe { candidat.boundingBoxForRange_error(plage) }) else {
                return Vec::new();
            };
            // SAFETY : une propriété de l'observation, lue seulement.
            let cadre = unsafe { rectangle.boundingBox() };
            mots.push(MotLu {
                confiance: Some((candidat.confidence().clamp(0., 1.) * 100.) as u8),
                texte: morceau.to_owned(),
                cadre: en_pixels(cadre),
            });
        }
        // L'espace qui suit compte aussi : une unité UTF-16 pour chacune de celles qu'on
        // coupe.
        position += longueur + 1;
    }
    mots
}
