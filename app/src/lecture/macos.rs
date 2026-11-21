//! Le texte d'une image, par Vision — ADR 0039.
//!
//! `VNRecognizeTextRequest`, au niveau *précis*, avec la correction de la langue : c'est le
//! moteur de CleanShot X et de l'app Photos. L'image lui arrive en PNG, par `NSData` : il la
//! décode lui-même, et aucun format de pixels ne se devine ici.
//!
//! Vision rend un cadre par ligne, en coordonnées normalisées dont l'origine est en bas à
//! gauche ; le cœur les attend en pixels, l'origine en haut à gauche.

use ccraft_coeur::{ImageRvba, LigneLue, encoder_png};
use objc2::AllocAnyThread;
use objc2::rc::autoreleasepool;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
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
                    .map_err(|e| (tr().lecture.moteur_en_echec)(&e.localizedDescription().to_string()))?;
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
        let mut lignes = Vec::new();
        for observation in requete.results().unwrap_or_default().iter() {
            let Some(meilleur) = observation.topCandidates(1).firstObject() else {
                continue;
            };
            // SAFETY : une propriété de l'observation, lue seulement.
            let cadre = unsafe { observation.boundingBox() };
            lignes.push(LigneLue {
                texte: meilleur.string().to_string(),
                cadre: [
                    (cadre.origin.x * largeur) as f32,
                    ((1.0 - cadre.origin.y - cadre.size.height) * hauteur) as f32,
                    (cadre.size.width * largeur) as f32,
                    (cadre.size.height * hauteur) as f32,
                ],
            });
        }
        Ok(lignes)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{Alignement, Annotation, Couleur, Document, Graisse, Point, aplatir};

    /// Une image blanche de `largeur` × `hauteur` pixels, et ces textes noirs, dessinés par le
    /// cœur — la police que l'éditeur pose — à `taille` pixels.
    fn texte_dessine(
        largeur: u32,
        hauteur: u32,
        textes: &[(&str, f32, f32)],
        taille: f32,
    ) -> ImageRvba {
        let fond = ImageRvba::new(largeur, hauteur, [255; 4].repeat((largeur * hauteur) as usize))
            .unwrap();
        let png = encoder_png(&fond).unwrap();
        let (mut document, _) = Document::nouveau("fond.png", &png).unwrap();
        for (texte, x, y) in textes {
            document.annotations.push(Annotation::Texte {
                position: Point { x: *x, y: *y },
                texte: (*texte).into(),
                taille,
                couleur: Couleur::opaque(0, 0, 0),
                graisse: Graisse::Normale,
                contour: None,
                fond: None,
                pointe: None,
                alignement: Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
            });
        }
        aplatir(&document, &png).unwrap().image
    }

    /// Vision relit un texte dessiné par le cœur, ligne par ligne, dans l'ordre : l'essai de
    /// l'auto-diagnostic de la proposition, fait sur le Mac.
    #[test]
    fn vision_relit_un_texte_dessine_par_le_coeur() {
        let image = texte_dessine(
            900,
            220,
            &[
                ("Capture-Craft lit ce texte", 30.0, 30.0),
                ("adresse 192.168.50.10", 30.0, 120.0),
            ],
            40.0,
        );
        let lignes = reconnaitre(&image, None).unwrap();
        let texte = ccraft_coeur::TexteReconnu::ranger(lignes);
        assert_eq!(
            texte.ecrire(true),
            "Capture-Craft lit ce texte\nadresse 192.168.50.10"
        );
    }

    /// Un texte court dans une grande zone vide : Vision seul le perd — rien dans 1600 × 1000,
    /// du charabia dans 800 × 500 —, la lecture le rend, le fond rogné.
    #[test]
    fn un_texte_court_dans_une_grande_zone_se_lit() {
        for (largeur, hauteur) in [(800, 500), (1600, 1000)] {
            let image = texte_dessine(largeur, hauteur, &[("un petit texte", 40.0, 40.0)], 14.0);
            let lu = super::super::lire(&image, None).unwrap();
            assert_eq!(lu.ecrire(false), "un petit texte", "{largeur} × {hauteur}");
        }
    }

    /// Un écran Retina entier, plein de texte : rien ne se perd au rangement.
    #[test]
    fn un_ecran_plein_de_texte_se_lit_dans_l_ordre() {
        let lignes: Vec<String> = (0..12)
            .map(|i| format!("Ligne {i} du renard brun qui saute"))
            .collect();
        let places: Vec<(&str, f32, f32)> = lignes
            .iter()
            .enumerate()
            .map(|(i, t)| (t.as_str(), 60.0, 60.0 + i as f32 * 150.0))
            .collect();
        let image = texte_dessine(3024, 1964, &places, 26.0);
        let lu = super::super::lire(&image, None).unwrap();
        assert_eq!(lu.ecrire(false), lignes.join("\n"));
    }

    #[test]
    fn une_langue_choisie_se_lit() {
        let image = texte_dessine(700, 120, &[("Bonjour à tous", 20.0, 30.0)], 40.0);
        let lignes = reconnaitre(&image, Some("fr")).unwrap();
        assert_eq!(
            ccraft_coeur::TexteReconnu::ranger(lignes).ecrire(true),
            "Bonjour à tous"
        );
    }

    /// Une langue que Vision ne lit pas se dit, avec celles qu'il lit.
    #[test]
    fn une_langue_absente_se_dit() {
        let image = texte_dessine(200, 60, &[("x", 10.0, 10.0)], 20.0);
        let erreur = reconnaitre(&image, Some("kl")).unwrap_err();
        assert!(erreur.contains("kl") && erreur.contains("en-US"), "{erreur}");
    }
}
