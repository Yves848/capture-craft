//! Deux écrans inventés, de densités différentes, couverts d'une mire.
//!
//! La mire est faite pour trahir une erreur de géométrie : un quadrillage d'un pixel de
//! large tous les 100 pixels devient flou dès que l'image est rééchantillonnée, et les
//! bandes de couleur disent de quel écran et de quelle zone vient un morceau découpé.

use super::{Ecran, Prise};
use crate::geometrie::ImageRvba;
use std::time::Instant;

pub fn capturer_tout() -> Vec<Prise> {
    let ecrans = [
        ("Factice A — densité 1", [0.0, 0.0], [1280.0, 720.0], 1.0, [70u8, 110, 180]),
        ("Factice B — densité 2", [1280.0, 0.0], [800.0, 600.0], 2.0, [180u8, 110, 70]),
    ];
    ecrans
        .into_iter()
        .enumerate()
        .map(|(rang, (nom, origine, taille, densite, teinte))| {
            let debut = Instant::now();
            let largeur = (taille[0] * densite) as u32;
            let hauteur = (taille[1] * densite) as u32;
            let image = mire(largeur, hauteur, teinte);
            Prise {
                ecran: Ecran {
                    rang,
                    nom: nom.to_string(),
                    origine_points: Some(origine),
                    taille_points: Some(taille),
                    densite: Some(densite),
                },
                image: Ok(image),
                duree_ms: debut.elapsed().as_secs_f64() * 1000.0,
                details: vec!["mire fabriquée, aucune capture".into()],
            }
        })
        .collect()
}

/// Un fond dégradé, un quadrillage d'un pixel tous les 100, un cadre de 4 pixels, et un
/// damier au pixel près dans le coin haut-gauche.
pub fn mire(largeur: u32, hauteur: u32, teinte: [u8; 3]) -> ImageRvba {
    let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
    for y in 0..hauteur {
        for x in 0..largeur {
            let bord = x < 4 || y < 4 || x >= largeur - 4 || y >= hauteur - 4;
            let damier = x < 64 && y < 64;
            let ligne = x % 100 == 0 || y % 100 == 0;
            let p = if bord {
                [255, 255, 255]
            } else if damier {
                if (x + y) % 2 == 0 { [255, 255, 255] } else { [0, 0, 0] }
            } else if ligne {
                [240, 240, 60]
            } else {
                let dx = (x * 80 / largeur.max(1)) as u8;
                let dy = (y * 80 / hauteur.max(1)) as u8;
                [
                    teinte[0].saturating_add(dx).saturating_sub(dy / 2),
                    teinte[1].saturating_add(dy / 2),
                    teinte[2].saturating_sub(dx / 2).saturating_add(dy),
                ]
            };
            octets.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
    }
    ImageRvba { largeur, hauteur, octets }
}
