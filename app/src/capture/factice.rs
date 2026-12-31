//! Deux écrans inventés, de densités différentes, couverts d'une mire — la capture sous
//! Linux, dans les tests, et sur un affichage virtuel.
//!
//! La mire est faite pour trahir une erreur de géométrie : un quadrillage d'un pixel de
//! large tous les 100 pixels devient flou dès que l'image est rééchantillonnée, et les
//! bandes de couleur disent de quel écran et de quelle zone vient un morceau découpé.

use ccraft_coeur::ImageRvba;

use super::{Autorisation, Capteur, Ecran, Fenetre, Placement, Prise};

/// La capture factice. Refusée, elle se comporte comme macOS sans autorisation.
pub struct Factice {
    accordee: bool,
    /// Où les tests posent le pointeur ; sous Linux, l'application ne le sait pas.
    pointeur: Option<[f64; 2]>,
}

impl Factice {
    pub fn accordee() -> Self {
        Factice {
            accordee: true,
            pointeur: None,
        }
    }

    #[cfg(test)]
    pub fn refusee() -> Self {
        Factice {
            accordee: false,
            pointeur: None,
        }
    }

    /// Le pointeur en `point`, dans le repère des cadres des écrans inventés.
    #[cfg(test)]
    pub fn avec_le_pointeur(self, point: [f64; 2]) -> Self {
        Factice {
            pointeur: Some(point),
            ..self
        }
    }
}

/// Nom, origine et taille en points, densité, teinte.
type Description = (&'static str, [f32; 2], [f32; 2], f32, [u8; 3]);

/// Les deux écrans inventés, nommés dans la langue de l'interface.
fn ecrans() -> [Description; 2] {
    let c = &crate::langue::tr().capture;
    [
        (
            c.ecran_factice_a,
            [0.0, 0.0],
            [1280.0, 720.0],
            1.0,
            [70, 110, 180],
        ),
        (
            c.ecran_factice_b,
            [1280.0, 0.0],
            [800.0, 600.0],
            2.0,
            [180, 110, 70],
        ),
    ]
}

impl Capteur for Factice {
    fn nom(&self) -> &'static str {
        crate::langue::tr().capture.factice
    }

    fn invente(&self) -> bool {
        true
    }

    fn autorisation(&self) -> Autorisation {
        if self.accordee {
            Autorisation {
                accordee: true,
                detail: crate::langue::tr().capture.factice_accordee.into(),
            }
        } else {
            Autorisation {
                accordee: false,
                detail: crate::langue::tr().capture.factice_refusee.into(),
            }
        }
    }

    fn fenetres(&self) -> Vec<Fenetre> {
        let c = &crate::langue::tr().capture;
        vec![
            Fenetre {
                application: Some(c.mire.into()),
                titre: Some(c.mire_de_l_ecran.into()),
                cadre: [100.0, 100.0, 600.0, 400.0],
            },
            Fenetre {
                application: Some(c.bureau_factice.into()),
                titre: None,
                cadre: [0.0, 0.0, 2080.0, 720.0],
            },
        ]
    }

    fn pointeur(&self) -> Option<[f64; 2]> {
        self.pointeur
    }

    fn cadres_des_ecrans(&self) -> Option<Vec<[f64; 4]>> {
        Some(
            ecrans()
                .iter()
                .map(|(_, origine, taille, _, _)| {
                    [
                        f64::from(origine[0]),
                        f64::from(origine[1]),
                        f64::from(taille[0]),
                        f64::from(taille[1]),
                    ]
                })
                .collect(),
        )
    }

    fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
        Ok(ecrans()
            .into_iter()
            .enumerate()
            .map(|(rang, (nom, origine, taille, densite, teinte))| {
                let largeur = (taille[0] * densite) as u32;
                let hauteur = (taille[1] * densite) as u32;
                // Refusée, la capture rend ce que rend macOS sans autorisation : une image
                // unie, sans erreur.
                let image = if self.accordee {
                    mire(largeur, hauteur, teinte)
                } else {
                    ImageRvba::new(
                        largeur,
                        hauteur,
                        [128, 128, 128, 255].repeat((largeur * hauteur) as usize),
                    )
                    .expect("taille cohérente")
                };
                let cadre = [
                    f64::from(origine[0]),
                    f64::from(origine[1]),
                    f64::from(taille[0]),
                    f64::from(taille[1]),
                ];
                Prise {
                    ecran: Ecran {
                        rang,
                        nom: nom.to_string(),
                        cadre: Some(cadre),
                        zone_utile: Some(cadre),
                        unite_par_point: 1.0,
                        placement: Placement::Geometrie { origine, taille },
                    },
                    image: Ok(image),
                    avertissements: Vec::new(),
                }
            })
            .collect())
    }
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
                if (x + y) % 2 == 0 {
                    [255, 255, 255]
                } else {
                    [0, 0, 0]
                }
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
    ImageRvba::new(largeur, hauteur, octets).expect("taille cohérente")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les écrans qu'on liste sans capturer (issue #60) sont ceux que porte une capture, au
    /// même cadre : sinon, chaque vignette rouverte passerait pour être sur un écran débranché.
    #[test]
    fn les_cadres_listes_sont_ceux_des_captures() {
        let factice = Factice::accordee();
        let captures: Vec<_> = factice
            .capturer_tout()
            .unwrap()
            .into_iter()
            .map(|prise| prise.ecran.cadre.unwrap())
            .collect();
        assert_eq!(factice.cadres_des_ecrans(), Some(captures));
    }
}
