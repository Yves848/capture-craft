//! La lecture du système, sur de vraies images : Vision sur le Mac, `Windows.Media.Ocr` sur le PC.
//!
//! Wine n'a pas de lecture : sous Windows, ces essais se demandent, sur un PC, avec
//! `--ignored`. Il leur faut une langue dont la reconnaissance optique est installée.
#![cfg(test)]

use super::*;
use ccraft_coeur::{
    Alignement, Annotation, Couleur, Document, Graisse, Point, aplatir, encoder_png,
};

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

/// Un texte dessiné par le cœur se relit, ligne par ligne, dans l'ordre : l'essai de
/// l'auto-diagnostic de la proposition.
#[test]
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
fn un_texte_dessine_par_le_coeur_se_relit() {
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
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
fn un_texte_court_dans_une_grande_zone_se_lit() {
    for (largeur, hauteur) in [(800, 500), (1600, 1000)] {
        let image = texte_dessine(largeur, hauteur, &[("un petit texte", 40.0, 40.0)], 14.0);
        let lu = lire(&image, None).unwrap();
        assert_eq!(lu.ecrire(false), "un petit texte", "{largeur} × {hauteur}");
    }
}

/// Un écran Retina entier, plein de texte : rien ne se perd au rangement.
#[test]
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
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
    let lu = lire(&image, None).unwrap();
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

/// Le masquage assisté masque des mots entiers (issue #62) : le cadre que le système donne à
/// chaque mot, rapporté à l'image entière après le rognage, couvre toute l'encre du
/// secret — et pas la ligne entière, dont le premier mot reste lisible.
#[test]
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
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
        let lignes = lire_les_mots(&entiere, None).unwrap();
        assert!(
            lignes.iter().any(|l| l.mots.len() >= 2),
            "les mots ne sont pas rendus : {lignes:?}"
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
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
fn l_image_de_l_essai_propose_ses_trois_secrets() {
    use ccraft_coeur::GenreDeSecret as G;
    let racine = concat!(env!("CARGO_MANIFEST_DIR"), "/../essai/");
    let png = std::fs::read(format!("{racine}capture.png")).unwrap();
    let image = ccraft_coeur::decoder_png(&png).unwrap().image;
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let lignes = lire_les_mots(&image, None).unwrap();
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
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
fn une_langue_choisie_se_lit() {
    let image = texte_dessine(700, 120, &[("Bonjour à tous", 20.0, 30.0)], 40.0);
    let lignes = reconnaitre(&image, Some("fr")).unwrap();
    assert_eq!(
        ccraft_coeur::TexteReconnu::ranger(lignes).ecrire(true),
        "Bonjour à tous"
    );
}

/// Une langue que le système ne lit pas se dit, avec celles qu'il lit.
#[test]
#[cfg_attr(windows, ignore = "la lecture de Windows : sur un PC, avec --ignored")]
fn une_langue_absente_se_dit() {
    let image = texte_dessine(200, 60, &[("x", 10.0, 10.0)], 20.0);
    let erreur = reconnaitre(&image, Some("kl")).unwrap_err();
    assert!(
        erreur.contains("kl") && ["en-US", "fr-"].iter().any(|l| erreur.contains(l)),
        "{erreur}"
    );
}
