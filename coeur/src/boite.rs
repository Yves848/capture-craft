//! La boîte d'une annotation : le rectangle, en pixels de l'image, qui contient ce qu'elle
//! dessine. L'éditeur s'en sert pour désigner une annotation et l'encadrer ; elle vit ici
//! parce que celle d'un texte dépend de sa mise en page, qui est celle du rendu.

use crate::fleche::{self, POINTE_DEMI_LARGEUR};
use crate::{Annotation, Point, Rect, etape, loupe, texte};

impl Annotation {
    /// Le plus petit rectangle qui contient ce que l'annotation dessine, trait et liseré
    /// compris. `None` pour une annotation qui ne se dessine pas — un texte dont la police
    /// n'a pas un caractère, des points qui ne sont pas des nombres finis.
    pub fn boite(&self) -> Option<Rect> {
        let boite = match self {
            Annotation::Ligne { de, vers, trace } => {
                englobant(&[*de, *vers])?.agrandi(trace.epaisseur / 2.0)
            }
            // La pointe déborde du segment de part et d'autre d'au plus sa demi-largeur, plus
            // large que le trait ; sa longueur reste entre les deux extrémités.
            Annotation::Fleche {
                de,
                vers,
                trace,
                milieu: None,
                ..
            } => englobant(&[*de, *vers])?.agrandi(trace.epaisseur * POINTE_DEMI_LARGEUR),
            // Courbe, sa pointe suit la tangente, et sa base peut sortir de l'englobant de la
            // courbe : les coins des pointes y entrent, et le fût déborde de sa demi-épaisseur.
            Annotation::Fleche {
                de,
                vers,
                trace,
                milieu: Some(milieu),
                double,
            } => {
                let mut points = fleche::bornes(*de, *vers, *milieu);
                let forme = fleche::forme(*de, *vers, Some(*milieu), *double, trace.epaisseur)?;
                points.extend(
                    forme
                        .pointes
                        .iter()
                        .flat_map(|p| [p.sommet, p.gauche, p.droite]),
                );
                englobant(&points)?.agrandi(trace.epaisseur / 2.0)
            }
            Annotation::Rectangle { zone, trace, .. } | Annotation::Ellipse { zone, trace, .. } => {
                zone.agrandi(trace.map_or(0.0, |t| t.epaisseur / 2.0))
            }
            Annotation::Crayon { points, trace } | Annotation::Surligneur { points, trace } => {
                englobant(points)?.agrandi(trace.epaisseur / 2.0)
            }
            Annotation::Masque { zone, .. } => {
                let zone = zone.englobant();
                Rect {
                    x: zone.x as f32,
                    y: zone.y as f32,
                    largeur: zone.largeur as f32,
                    hauteur: zone.hauteur as f32,
                }
            }
            Annotation::Texte {
                position,
                texte: contenu,
                taille,
                graisse,
                contour,
                fond,
                pointe,
                ..
            } => {
                let dimensions = texte::mettre_en_page(contenu, *graisse)
                    .ok()?
                    .dimensions(*taille);
                let lettres = Rect {
                    x: position.x,
                    y: position.y,
                    largeur: dimensions.0,
                    hauteur: dimensions.1,
                }
                .agrandi(contour.map_or(0.0, |t| t.epaisseur));
                match fond {
                    None => lettres,
                    Some(_) => {
                        let (fond, _) = texte::fond(*position, dimensions, *taille);
                        let coins = |r: Rect| {
                            [
                                Point::new(r.x, r.y),
                                Point::new(r.x + r.largeur, r.y + r.hauteur),
                            ]
                        };
                        let [a, b] = coins(lettres);
                        let [c, d] = coins(fond);
                        // La queue d'une bulle va jusqu'à sa pointe.
                        let mut points = vec![a, b, c, d];
                        points.extend(*pointe);
                        englobant(&points)?
                    }
                }
            }
            Annotation::Etape {
                numero,
                centre,
                taille,
                forme,
                ..
            } => {
                etape::pastille(*centre, *numero, *taille, *forme)
                    .ok()?
                    .boite
            }
            // Le voile peint toute l'image hors de la zone : la boîte d'un projecteur est sa
            // zone, ce qui le désigne — la seule annotation qui peigne hors de sa boîte.
            Annotation::Projecteur { zone, .. } => *zone,
            // La lentille, son trait et son ombre.
            Annotation::Loupe {
                zone,
                centre,
                grossissement,
                trace,
                ..
            } => {
                let lentille = loupe::lentille(*zone, *centre, *grossissement);
                lentille.agrandi(loupe::debord(lentille, *trace))
            }
        };
        [boite.x, boite.y, boite.largeur, boite.hauteur]
            .iter()
            .all(|v| v.is_finite())
            .then_some(boite)
    }
}

fn englobant(points: &[Point]) -> Option<Rect> {
    let (premier, suite) = points.split_first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (premier.x, premier.y, premier.x, premier.y);
    for p in suite {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    Some(Rect {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    })
}

impl Rect {
    fn agrandi(self, marge: f32) -> Rect {
        Rect {
            x: self.x - marge,
            y: self.y - marge,
            largeur: self.largeur + 2.0 * marge,
            hauteur: self.hauteur + 2.0 * marge,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Annotation, Couleur, Document, FormeEtape, GenreMasque, Graisse, ImageRvba, Point, Rect,
        RectPx, Trace, ZoneMasque, encoder_png,
    };

    const ROUGE: Couleur = Couleur::opaque(255, 0, 0);

    fn trace(epaisseur: f32) -> Trace {
        Trace {
            couleur: ROUGE,
            epaisseur,
        }
    }

    /// La boîte contient-elle chaque pixel que l'annotation peint ? On la rend seule sur
    /// une image blanche, et on cherche un pixel changé hors de la boîte.
    fn deborde(annotation: &Annotation) -> Vec<(u32, u32)> {
        let (largeur, hauteur) = (200, 120);
        let png = encoder_png(
            &ImageRvba::new(
                largeur,
                hauteur,
                [255; 4].repeat((largeur * hauteur) as usize),
            )
            .unwrap(),
        )
        .unwrap();
        let (mut document, _) = Document::nouveau("origine.png", &png).unwrap();
        document.annotations.push(annotation.clone());
        let image = crate::aplatir(&document, &png).unwrap().image;
        let boite = annotation.boite().expect("une boîte");
        let mut dehors = Vec::new();
        for y in 0..hauteur {
            for x in 0..largeur {
                let dedans = (x as f32 + 1.0) > boite.x
                    && (x as f32) < boite.x + boite.largeur
                    && (y as f32 + 1.0) > boite.y
                    && (y as f32) < boite.y + boite.hauteur;
                if !dedans && image.pixel(x, y) != [255; 4] {
                    dehors.push((x, y));
                }
            }
        }
        dehors
    }

    #[test]
    fn chaque_boite_contient_tout_ce_que_son_annotation_peint() {
        let annotations = [
            Annotation::Ligne {
                de: Point::new(20.0, 20.0),
                vers: Point::new(150.0, 90.0),
                trace: trace(9.0),
            },
            Annotation::Fleche {
                de: Point::new(20.0, 60.0),
                vers: Point::new(150.0, 60.0),
                trace: trace(6.0),
                milieu: None,
                double: false,
            },
            Annotation::Fleche {
                de: Point::new(100.0, 100.0),
                vers: Point::new(40.0, 20.0),
                trace: trace(5.0),
                milieu: None,
                double: false,
            },
            Annotation::Rectangle {
                zone: Rect {
                    x: 30.0,
                    y: 30.0,
                    largeur: 100.0,
                    hauteur: 50.0,
                },
                trace: Some(trace(10.0)),
                fond: None,
            },
            Annotation::Ellipse {
                zone: Rect {
                    x: 30.0,
                    y: 30.0,
                    largeur: 100.0,
                    hauteur: 50.0,
                },
                trace: Some(trace(10.0)),
                fond: Some(ROUGE),
            },
            Annotation::Crayon {
                points: vec![
                    Point::new(20.0, 20.0),
                    Point::new(60.0, 90.0),
                    Point::new(120.0, 30.0),
                ],
                trace: trace(8.0),
            },
            Annotation::Surligneur {
                points: vec![Point::new(20.0, 50.0), Point::new(160.0, 50.0)],
                trace: trace(20.0),
            },
            Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x: 40,
                    y: 30,
                    largeur: 60,
                    hauteur: 20,
                }),
                motif: GenreMasque::Mosaique {
                    couleur: Couleur::opaque(90, 96, 112),
                    grain: 6,
                    graine: 3,
                },
            },
            Annotation::Texte {
                position: Point::new(10.0, 10.0),
                texte: "Étape 3 : Âjà\nqgjp ÉÇ « » €".into(),
                taille: 22.0,
                couleur: ROUGE,
                graisse: Graisse::Grasse,
                contour: Some(Trace {
                    couleur: Couleur::opaque(0, 0, 255),
                    epaisseur: 3.0,
                }),
                fond: None,
                pointe: None,
            },
            // Courbe, et pliée près de sa pointe : la base de la pointe sort de l'englobant
            // de la courbe.
            Annotation::Fleche {
                de: Point::new(20.0, 90.0),
                vers: Point::new(150.0, 90.0),
                trace: trace(6.0),
                milieu: Some(Point::new(120.0, 20.0)),
                double: false,
            },
            Annotation::Fleche {
                de: Point::new(30.0, 30.0),
                vers: Point::new(140.0, 80.0),
                trace: trace(5.0),
                milieu: Some(Point::new(40.0, 90.0)),
                double: true,
            },
            Annotation::Fleche {
                de: Point::new(150.0, 20.0),
                vers: Point::new(40.0, 70.0),
                trace: trace(7.0),
                milieu: None,
                double: true,
            },
            Annotation::Texte {
                position: Point::new(20.0, 30.0),
                texte: "Encadré\nqgjp".into(),
                taille: 24.0,
                couleur: Couleur::opaque(255, 255, 255),
                graisse: Graisse::Grasse,
                contour: None,
                fond: Some(ROUGE),
                pointe: None,
            },
            Annotation::Texte {
                position: Point::new(20.0, 30.0),
                texte: "Liseré épais".into(),
                taille: 10.0,
                couleur: ROUGE,
                graisse: Graisse::Grasse,
                contour: Some(Trace {
                    couleur: Couleur::opaque(0, 0, 255),
                    epaisseur: 4.0,
                }),
                fond: Some(Couleur::opaque(0, 255, 0)),
                pointe: None,
            },
            // Une bulle : sa queue sort du fond, vers le bas, vers la droite, vers le haut.
            Annotation::Texte {
                position: Point::new(30.0, 30.0),
                texte: "Bulle".into(),
                taille: 14.0,
                couleur: Couleur::opaque(255, 255, 255),
                graisse: Graisse::Grasse,
                contour: None,
                fond: Some(ROUGE),
                pointe: Some(Point::new(70.0, 100.0)),
            },
            Annotation::Texte {
                position: Point::new(30.0, 30.0),
                texte: "Bulle".into(),
                taille: 14.0,
                couleur: Couleur::opaque(255, 255, 255),
                graisse: Graisse::Grasse,
                contour: None,
                fond: Some(ROUGE),
                pointe: Some(Point::new(180.0, 36.0)),
            },
            Annotation::Texte {
                position: Point::new(60.0, 60.0),
                texte: "Bulle".into(),
                taille: 14.0,
                couleur: Couleur::opaque(255, 255, 255),
                graisse: Graisse::Grasse,
                contour: None,
                fond: Some(ROUGE),
                pointe: Some(Point::new(20.0, 4.0)),
            },
            // Une loupe : sa lentille, son trait et son ombre.
            Annotation::Loupe {
                zone: crate::RectPx {
                    x: 10,
                    y: 10,
                    largeur: 20,
                    hauteur: 12,
                },
                centre: Point::new(110.0, 60.0),
                grossissement: 3,
                forme: crate::Silhouette::Ellipse,
                trace: trace(5.0),
            },
            Annotation::Loupe {
                zone: crate::RectPx {
                    x: 40,
                    y: 40,
                    largeur: 10,
                    hauteur: 10,
                },
                centre: Point::new(60.0, 60.0),
                grossissement: 4,
                forme: crate::Silhouette::Rectangle,
                trace: trace(1.0),
            },
            Annotation::Etape {
                numero: 1234,
                centre: Point::new(100.3, 60.7),
                taille: 31.0,
                forme: FormeEtape::Cercle,
                couleur: ROUGE,
            },
            Annotation::Etape {
                numero: 8,
                centre: Point::new(30.5, 90.2),
                taille: 40.0,
                forme: FormeEtape::Carre,
                couleur: Couleur::opaque(255, 255, 0),
            },
        ];
        for annotation in &annotations {
            let dehors = deborde(annotation);
            assert!(
                dehors.is_empty(),
                "{} : {} pixel(s) peints hors de sa boîte {:?}, dont {:?}",
                annotation.nom(),
                dehors.len(),
                annotation.boite(),
                &dehors[..dehors.len().min(5)]
            );
        }
    }

    #[test]
    fn la_boite_ne_deborde_pas_de_beaucoup_ce_qui_est_peint() {
        let ligne = Annotation::Ligne {
            de: Point::new(10.0, 50.0),
            vers: Point::new(110.0, 50.0),
            trace: trace(4.0),
        };
        assert_eq!(
            ligne.boite(),
            Some(Rect {
                x: 8.0,
                y: 48.0,
                largeur: 104.0,
                hauteur: 4.0
            })
        );
        let texte = |contenu: &str| Annotation::Texte {
            position: Point::new(10.0, 20.0),
            texte: contenu.into(),
            taille: 20.0,
            couleur: ROUGE,
            graisse: Graisse::Normale,
            contour: None,
            fond: None,
            pointe: None,
        };
        let une = texte("Bonjour").boite().unwrap();
        let deux = texte("Bonjour\nBonjour").boite().unwrap();
        assert_eq!((une.x, une.y), (10.0, 20.0));
        assert!(une.largeur > 50.0 && une.largeur < 100.0, "{une:?}");
        assert!(
            (deux.hauteur - 2.0 * une.hauteur).abs() < 0.01,
            "{une:?} {deux:?}"
        );
    }

    /// La boîte d'une étape est sa pastille : haute de sa taille, centrée sur son centre.
    #[test]
    fn la_boite_d_une_etape_est_sa_pastille() {
        let etape = |numero| Annotation::Etape {
            numero,
            centre: Point::new(50.0, 40.0),
            taille: 30.0,
            forme: FormeEtape::Cercle,
            couleur: ROUGE,
        };
        assert_eq!(
            etape(5).boite(),
            Some(Rect {
                x: 35.0,
                y: 25.0,
                largeur: 30.0,
                hauteur: 30.0
            })
        );
        let longue = etape(1234).boite().unwrap();
        assert!(
            longue.largeur > 30.0 && longue.hauteur == 30.0,
            "{longue:?}"
        );
        assert!((longue.x + longue.largeur / 2.0 - 50.0).abs() < 0.001);
    }

    #[test]
    fn un_texte_qui_ne_s_ecrit_pas_n_a_pas_de_boite() {
        let texte = Annotation::Texte {
            position: Point::new(0.0, 0.0),
            texte: "😀".into(),
            taille: 20.0,
            couleur: ROUGE,
            graisse: Graisse::Normale,
            contour: None,
            fond: None,
            pointe: None,
        };
        assert_eq!(texte.boite(), None);
    }
}
