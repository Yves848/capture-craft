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
        let fond = ImageRvba::new(
            largeur,
            hauteur,
            [255; 4].repeat((largeur * hauteur) as usize),
        )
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

    /// Les colonnes et les rangées encrées de `image` — ce qui n'est pas blanc — dans les
    /// colonnes `x0..x1`.
    fn encre(image: &ImageRvba, x0: u32, x1: u32) -> Option<(u32, u32, u32, u32)> {
        let mut etendue: Option<(u32, u32, u32, u32)> = None;
        for y in 0..image.hauteur() {
            for x in x0..x1.min(image.largeur()) {
                let i = ((y * image.largeur() + x) * 4) as usize;
                if image.octets()[i..i + 3].iter().any(|&v| v < 200) {
                    etendue = Some(match etendue {
                        None => (x, y, x + 1, y + 1),
                        Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x + 1), d.max(y + 1)),
                    });
                }
            }
        }
        etendue
    }

    /// Le masquage assisté masque des mots entiers (issue #62) : le cadre que Vision donne à
    /// chaque mot, rapporté à l'image entière après le rognage, couvre toute l'encre du
    /// secret — et pas la ligne entière, dont le premier mot reste lisible.
    #[test]
    fn la_zone_proposee_couvre_l_encre_du_secret_et_pas_son_voisin() {
        let (largeur, hauteur) = (1400, 360);
        for (avant, secret) in [
            ("contact", "jean.dupont@exemple.test"),
            ("serveur", "10.20.30.40:5432"),
        ] {
            let ligne = format!("{avant} {secret}");
            // Du blanc autour : la lecture rogne le fond, les cadres doivent y revenir.
            let entiere = texte_dessine(largeur, hauteur, &[(&ligne, 220.0, 150.0)], 40.0);
            let seul = texte_dessine(largeur, hauteur, &[(avant, 220.0, 150.0)], 40.0);
            let (gauche, _, fin_d_avant, _) = encre(&seul, 0, largeur).unwrap();
            let (x0, y0, x1, y1) = encre(&entiere, fin_d_avant + 1, largeur).unwrap();
            let lignes = super::super::lire_les_mots(&entiere, None).unwrap();
            assert!(
                lignes.iter().any(|l| l.mots.len() >= 2),
                "Vision n'a pas rendu les mots : {lignes:?}"
            );
            let propositions = ccraft_coeur::proposer(&lignes, &entiere);
            let [p] = propositions.as_slice() else {
                panic!("{ligne} : {propositions:?}");
            };
            let z = p.zone;
            assert!(
                z.x <= x0 && z.y <= y0 && z.x + z.largeur >= x1 && z.y + z.hauteur >= y1,
                "{ligne} : la zone {z:?} ne couvre pas l'encre du secret {:?}",
                (x0, y0, x1, y1)
            );
            assert!(
                z.x > gauche + (fin_d_avant - gauche) / 2,
                "{ligne} : la zone {z:?} couvre le mot « {avant} », de {gauche} à {fin_d_avant}"
            );
        }
    }

    /// L'image de l'essai (`essai/A-ESSAYER.md`) : ses trois secrets sont proposés, et rien
    /// d'autre — ni les dates, ni l'heure, ni la version 3.4.1, ni « 2 400 ms », ni
    /// « n° 48213 ». Son document les masque déjà à la main : chacun y est sous un masque.
    #[test]
    fn l_image_de_l_essai_propose_ses_trois_secrets() {
        use ccraft_coeur::GenreDeSecret as G;
        let racine = concat!(env!("CARGO_MANIFEST_DIR"), "/../essai/");
        let png = std::fs::read(format!("{racine}capture.png")).unwrap();
        let image = ccraft_coeur::decoder_png(&png).unwrap().image;
        let (largeur, hauteur) = (image.largeur(), image.hauteur());
        let lignes = super::super::lire_les_mots(&image, None).unwrap();
        let propositions = ccraft_coeur::proposer(&lignes, &image);
        let lues: Vec<(G, &str)> = propositions
            .iter()
            .map(|p| (p.genre, p.texte.as_str()))
            .collect();
        assert_eq!(
            lues,
            [
                (G::AdresseIp, "10.20.30.40:5432"),
                (G::Courriel, "exploitation@exemple.test"),
                (G::Jeton, "sk_test_4f9a2c7e1b5d"),
            ],
            "{lignes:#?}"
        );
        let json = std::fs::read_to_string(format!("{racine}capture.json")).unwrap();
        let document = Document::lire(&json).unwrap();
        for p in &propositions {
            assert!(
                ccraft_coeur::deja_masquee(p.encre, &document.annotations, largeur, hauteur),
                "{p:?} n'est pas sous un masque du document de l'essai"
            );
        }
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
        assert!(
            erreur.contains("kl") && erreur.contains("en-US"),
            "{erreur}"
        );
    }
}
