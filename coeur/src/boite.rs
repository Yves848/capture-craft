//! La boîte d'une annotation : le rectangle, en pixels de l'image, qui contient ce qu'elle
//! dessine. L'éditeur s'en sert pour désigner une annotation et l'encadrer ; elle vit ici
//! parce que celle d'un texte dépend de sa mise en page, qui est celle du rendu.

use crate::fleche;
use crate::{
    Annotation, FormeDeBulle, Point, ProfilDeFleche, Queue, Rect, bulle, etape, lien, loupe, texte,
};

impl Annotation {
    /// Le plus petit rectangle qui contient ce que l'annotation dessine, trait et liseré
    /// compris. `None` pour une annotation qui ne se dessine pas — un texte dont la police
    /// n'a pas un caractère, des points qui ne sont pas des nombres finis.
    ///
    /// L'ombre de la version 7 n'y entre pas (ADR 0046) : une annotation s'aligne, s'aimante
    /// et se désigne par ce qu'elle dessine, et l'ombre la déborde de son estompe et de sa
    /// chute. Celle d'une bulle, de la version 5, y est.
    pub fn boite(&self) -> Option<Rect> {
        let boite = match self {
            Annotation::Ligne {
                de, vers, trace, ..
            } => englobant(&[*de, *vers])?.agrandi(trace.epaisseur / 2.0),
            // La pointe déborde du segment de part et d'autre d'au plus sa demi-largeur, plus
            // large que le trait ; sa longueur reste entre les deux extrémités.
            Annotation::Fleche {
                de,
                vers,
                trace,
                milieu: None,
                profil,
                ..
            } => englobant(&[*de, *vers])?
                .agrandi(trace.epaisseur * fleche::demi_largeur_de_pointe(*profil)),
            // Courbe, sa pointe suit la tangente, et sa base peut sortir de l'englobant de la
            // courbe : les coins des pointes y entrent, et le fût déborde de sa demi-épaisseur.
            Annotation::Fleche {
                de,
                vers,
                trace,
                milieu: Some(milieu),
                double,
                profil,
                ..
            } => {
                let mut points = fleche::bornes(*de, *vers, *milieu);
                let forme =
                    fleche::forme(*de, *vers, Some(*milieu), *double, *profil, trace.epaisseur)?;
                for pointe in &forme.pointes {
                    if *profil == ProfilDeFleche::Chevron {
                        // Le bout intérieur d'une branche sort du triangle de ses coins.
                        points.extend(fleche::contour_du_chevron(pointe));
                    } else {
                        points.extend([pointe.sommet, pointe.gauche, pointe.droite]);
                    }
                }
                // Un fût effilé est plus large que le trait près de sa pointe.
                let marge = if matches!(profil, ProfilDeFleche::Effile | ProfilDeFleche::Elegant) {
                    trace.epaisseur
                } else {
                    trace.epaisseur / 2.0
                };
                englobant(&points)?.agrandi(marge)
            }
            Annotation::Rectangle {
                zone,
                trace,
                rotation,
                ..
            } => {
                let zone = zone.agrandi(trace.map_or(0.0, |t| t.epaisseur / 2.0));
                if *rotation == 0.0 {
                    zone
                } else {
                    // Les angles d'un trait en onglet tombent aux coins de la zone agrandie :
                    // tournés avec elle.
                    englobant(&zone.coins_tournes(*rotation))?
                }
            }
            Annotation::Ellipse {
                zone,
                trace,
                rotation,
                ..
            } => {
                let zone = zone.agrandi(trace.map_or(0.0, |t| t.epaisseur / 2.0));
                if *rotation == 0.0 {
                    zone
                } else {
                    let (a, b) = (zone.largeur / 2.0, zone.hauteur / 2.0);
                    let (s, c) = rotation.to_radians().sin_cos();
                    let (hx, hy) = (
                        ((a * c).powi(2) + (b * s).powi(2)).sqrt(),
                        ((a * s).powi(2) + (b * c).powi(2)).sqrt(),
                    );
                    let centre = zone.centre();
                    Rect {
                        x: centre.x - hx,
                        y: centre.y - hy,
                        largeur: 2.0 * hx,
                        hauteur: 2.0 * hy,
                    }
                }
            }
            Annotation::Crayon { points, trace, .. } | Annotation::Surligneur { points, trace } => {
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
                forme,
                queue,
                bord,
                ombre,
                rotation,
                ..
            } if forme.is_some()
                || queue.is_some()
                || bord.is_some()
                || *ombre
                || *rotation != 0.0 =>
            {
                boite_dessinee(self)?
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
            // Rien d'un tampon ne sort de sa zone : sa boîte est celle de la zone tournée.
            Annotation::Tampon { zone, rotation, .. } => {
                if *rotation == 0.0 {
                    *zone
                } else {
                    englobant(&zone.coins_tournes(*rotation))?
                }
            }
            // La lentille, son trait et son ombre ; et son lien : le cadre du détail, et ce qui
            // les relie, qui tient entre les deux.
            Annotation::Loupe {
                zone,
                centre,
                grossissement,
                trace,
                lien,
                ..
            } => {
                let lentille = loupe::lentille(*zone, *centre, *grossissement);
                let boite = lentille.agrandi(loupe::debord(lentille, *trace));
                match lien {
                    None => boite,
                    Some(_) => {
                        let detail =
                            lien::cadre_du_detail(*zone, *trace).agrandi(trace.epaisseur / 2.0);
                        let coins = |r: Rect| {
                            [
                                Point::new(r.x, r.y),
                                Point::new(r.x + r.largeur, r.y + r.hauteur),
                            ]
                        };
                        let [a, b] = coins(boite);
                        let [c, d] = coins(detail);
                        englobant(&[a, b, c, d])?
                    }
                }
            }
        };
        [boite.x, boite.y, boite.largeur, boite.hauteur]
            .iter()
            .all(|v| v.is_finite())
            .then_some(boite)
    }
}

impl Annotation {
    /// Le corps d'une annotation qui tourne (ADR 0040) : son rectangle avant rotation, et sa
    /// rotation en degrés autour du centre de ce rectangle. Rectangle et ellipse : leur zone ;
    /// texte : son fond s'il en a un, ses lignes sinon — sans la queue d'une bulle, qui suit
    /// sa pointe. `None` pour les autres, qui ne tournent pas, et pour un texte qui ne se
    /// dessine pas.
    pub fn corps(&self) -> Option<(Rect, f32)> {
        match self {
            Annotation::Rectangle { zone, rotation, .. }
            | Annotation::Ellipse { zone, rotation, .. }
            | Annotation::Tampon { zone, rotation, .. } => Some((*zone, *rotation)),
            Annotation::Texte {
                position,
                texte: contenu,
                taille,
                graisse,
                fond,
                rotation,
                ..
            } => {
                let dimensions = texte::mettre_en_page(contenu, *graisse)
                    .ok()?
                    .dimensions(*taille);
                let zone = match fond {
                    Some(_) => texte::fond(*position, dimensions, *taille).0,
                    None => Rect {
                        x: position.x,
                        y: position.y,
                        largeur: dimensions.0,
                        hauteur: dimensions.1,
                    },
                };
                Some((zone, *rotation))
            }
            _ => None,
        }
    }
}

/// La boîte d'un texte dessiné en version 5 — tourné, ou en phylactère : celle des chemins
/// mêmes du rendu, son liseré, le bord, la queue en trait et l'ombre compris.
fn boite_dessinee(annotation: &Annotation) -> Option<Rect> {
    let Annotation::Texte {
        position,
        texte: contenu,
        taille,
        graisse,
        contour,
        fond,
        pointe,
        alignement,
        forme,
        queue,
        bord,
        ombre,
        rotation,
        ..
    } = annotation
    else {
        return None;
    };
    let mise = texte::mettre_en_page(contenu, *graisse).ok()?;
    let dimensions = mise.dimensions(*taille);
    let centre = Point::new(
        position.x + dimensions.0 / 2.0,
        position.y + dimensions.1 / 2.0,
    );
    let tourne = |r: tiny_skia::Rect| -> Vec<Point> {
        Rect {
            x: r.x(),
            y: r.y(),
            largeur: r.width(),
            hauteur: r.height(),
        }
        .coins_tournes(0.0)
        .map(|p| p.tourne(centre, *rotation))
        .to_vec()
    };
    let lettres = mise
        .chemin_aligne(*position, *taille, *alignement)
        .ok()??
        .bounds();
    let mut points = tourne(tiny_skia::Rect::from_xywh(
        lettres.x() - contour.map_or(0.0, |t| t.epaisseur),
        lettres.y() - contour.map_or(0.0, |t| t.epaisseur),
        lettres.width() + 2.0 * contour.map_or(0.0, |t| t.epaisseur),
        lettres.height() + 2.0 * contour.map_or(0.0, |t| t.epaisseur),
    )?);
    let mut marge: f32 = 0.0;
    if fond.is_some() {
        let (zone, rayon) = texte::fond(*position, dimensions, *taille);
        let dessin = bulle::phylactere(
            zone,
            rayon,
            forme.unwrap_or(FormeDeBulle::Arrondie),
            queue.unwrap_or(Queue::Pointe),
            pointe.map(|p| p.tourne(centre, -*rotation)),
            *taille,
        )?;
        points.extend(tourne(dessin.plein.bounds()));
        let epaisseur_du_trait = bord.map_or((taille * 0.1).max(1.0), |t| t.epaisseur);
        if let Some((a, b)) = dessin.trait_ {
            for p in [a, b] {
                let p = p.tourne(centre, *rotation);
                let m = epaisseur_du_trait / 2.0;
                points.extend([Point::new(p.x - m, p.y - m), Point::new(p.x + m, p.y + m)]);
            }
        }
        marge = bord.map_or(0.0, |t| t.epaisseur);
        if *ombre {
            let flou = (taille * 0.3).clamp(2.0, 40.0).floor();
            let chute = (flou / 3.0).floor().max(1.0);
            marge = marge.max(flou + chute);
        }
    }
    Some(englobant(&points)?.agrandi(marge))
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
        Annotation, Couleur, Document, FormeEtape, GenreMasque, Graisse, ImageRvba, Point,
        ProfilDeFleche, Rect, RectPx, Trace, ZoneMasque, encoder_png,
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
                ombre: false,
            },
            Annotation::Fleche {
                de: Point::new(20.0, 60.0),
                vers: Point::new(150.0, 60.0),
                trace: trace(6.0),
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Fleche {
                de: Point::new(100.0, 100.0),
                vers: Point::new(40.0, 20.0),
                trace: trace(5.0),
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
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
                rotation: 0.0,
                ombre: false,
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
                rotation: 0.0,
                ombre: false,
            },
            Annotation::Crayon {
                points: vec![
                    Point::new(20.0, 20.0),
                    Point::new(60.0, 90.0),
                    Point::new(120.0, 30.0),
                ],
                trace: trace(8.0),
                ombre: false,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
            },
            // Courbe, et pliée près de sa pointe : la base de la pointe sort de l'englobant
            // de la courbe.
            Annotation::Fleche {
                de: Point::new(20.0, 90.0),
                vers: Point::new(150.0, 90.0),
                trace: trace(6.0),
                milieu: Some(Point::new(120.0, 20.0)),
                double: false,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Fleche {
                de: Point::new(30.0, 30.0),
                vers: Point::new(140.0, 80.0),
                trace: trace(5.0),
                milieu: Some(Point::new(40.0, 90.0)),
                double: true,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Fleche {
                de: Point::new(150.0, 20.0),
                vers: Point::new(40.0, 70.0),
                trace: trace(7.0),
                milieu: None,
                double: true,
                profil: Default::default(),
                ombre: false,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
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
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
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
                lien: None,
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
                lien: None,
            },
            Annotation::Etape {
                numero: 1234,
                centre: Point::new(100.3, 60.7),
                taille: 31.0,
                forme: FormeEtape::Cercle,
                couleur: ROUGE,
                ombre: false,
            },
            Annotation::Etape {
                numero: 8,
                centre: Point::new(30.5, 90.2),
                taille: 40.0,
                forme: FormeEtape::Carre,
                couleur: Couleur::opaque(255, 255, 0),
                ombre: false,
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

    /// Chaque profil de flèche, droite ou courbe, à une ou deux pointes : le chevron déborde
    /// de l'axe plus qu'une pointe pleine, le fût effilé plus que le trait (ADR 0055).
    #[test]
    fn chaque_profil_de_fleche_tient_dans_sa_boite() {
        for profil in [
            ProfilDeFleche::Classique,
            ProfilDeFleche::Effile,
            ProfilDeFleche::Ouvert,
            ProfilDeFleche::Elegant,
            ProfilDeFleche::Chevron,
        ] {
            for (milieu, double) in [
                (None, false),
                (None, true),
                (Some(Point::new(110.0, 25.0)), false),
                (Some(Point::new(60.0, 100.0)), true),
            ] {
                let fleche = Annotation::Fleche {
                    de: Point::new(30.0, 85.0),
                    vers: Point::new(165.0, 60.0),
                    trace: trace(7.0),
                    milieu,
                    double,
                    profil,
                    ombre: false,
                };
                let dehors = deborde(&fleche);
                assert!(
                    dehors.is_empty(),
                    "{profil:?}, courbe {}, double {double} : {} pixel(s) hors de {:?}, dont {:?}",
                    milieu.is_some(),
                    dehors.len(),
                    fleche.boite(),
                    &dehors[..dehors.len().min(5)]
                );
            }
        }
    }

    /// La version 5 : rectangles et ellipses tournés, phylactères de chaque forme, queue,
    /// bord, ombre et rotation, loupes liées à leur détail par chaque lien.
    #[test]
    fn chaque_boite_de_la_mise_en_page_contient_ce_qu_elle_peint() {
        let zone = Rect {
            x: 60.0,
            y: 40.0,
            largeur: 70.0,
            hauteur: 30.0,
        };
        let mut annotations = Vec::new();
        for rotation in [0.0, 17.0, 90.0, -135.0] {
            annotations.push(Annotation::Rectangle {
                zone,
                trace: Some(trace(7.0)),
                fond: None,
                rotation,
                ombre: false,
            });
            annotations.push(Annotation::Ellipse {
                zone,
                trace: Some(trace(5.0)),
                fond: Some(ROUGE),
                rotation,
                ombre: false,
            });
        }
        let texte = |forme, queue, pointe, bord, ombre, rotation| Annotation::Texte {
            position: Point::new(70.0, 40.0),
            texte: "Cliquez\nici".into(),
            taille: 13.0,
            couleur: Couleur::opaque(0, 0, 0),
            graisse: Graisse::Grasse,
            contour: None,
            fond: Some(Couleur::opaque(0, 0x90, 0xff)),
            pointe,
            alignement: crate::Alignement::Centre,
            forme,
            queue,
            bord,
            ombre,
            rotation,
        };
        for forme in crate::FormeDeBulle::TOUTES {
            for queue in crate::Queue::TOUTES {
                annotations.push(texte(
                    Some(forme),
                    Some(queue),
                    Some(Point::new(20.0, 105.0)),
                    Some(trace(3.0)),
                    true,
                    0.0,
                ));
                annotations.push(texte(
                    Some(forme),
                    Some(queue),
                    Some(Point::new(180.0, 10.0)),
                    None,
                    false,
                    -25.0,
                ));
            }
        }
        annotations.push(texte(None, None, None, None, true, 40.0));
        for forme in crate::Silhouette::TOUTES {
            for lien in crate::Lien::TOUS {
                annotations.push(Annotation::Loupe {
                    zone: crate::RectPx {
                        x: 12,
                        y: 80,
                        largeur: 14,
                        hauteur: 10,
                    },
                    centre: Point::new(140.0, 45.0),
                    grossissement: 3,
                    forme,
                    trace: trace(4.0),
                    lien: Some(lien),
                });
            }
        }
        for annotation in &annotations {
            let dehors = deborde(annotation);
            assert!(
                dehors.is_empty(),
                "{annotation:?} : {} pixel(s) peints hors de sa boîte {:?}, dont {:?}",
                dehors.len(),
                annotation.boite(),
                &dehors[..dehors.len().min(5)]
            );
        }
    }

    /// Le corps d'une forme tournée est sa zone d'avant la rotation ; celui d'un texte, son
    /// fond s'il en a un, ses lignes sinon.
    #[test]
    fn le_corps_d_une_annotation_est_ce_qui_tourne() {
        let zone = Rect {
            x: 10.0,
            y: 20.0,
            largeur: 30.0,
            hauteur: 10.0,
        };
        let rectangle = Annotation::Rectangle {
            zone,
            trace: None,
            fond: Some(ROUGE),
            rotation: 30.0,
            ombre: false,
        };
        assert_eq!(rectangle.corps(), Some((zone, 30.0)));
        let texte = |fond| Annotation::Texte {
            position: Point::new(10.0, 20.0),
            texte: "Ici".into(),
            taille: 20.0,
            couleur: ROUGE,
            graisse: Graisse::Normale,
            contour: None,
            fond,
            pointe: None,
            alignement: crate::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: -10.0,
        };
        let (lignes, angle) = texte(None).corps().unwrap();
        let (encadre, _) = texte(Some(ROUGE)).corps().unwrap();
        assert_eq!(angle, -10.0);
        assert_eq!((lignes.x, lignes.y), (10.0, 20.0));
        assert!(encadre.x < lignes.x && encadre.largeur > lignes.largeur);
        let ligne = Annotation::Ligne {
            de: Point::new(0.0, 0.0),
            vers: Point::new(5.0, 5.0),
            trace: trace(1.0),
            ombre: false,
        };
        assert_eq!(ligne.corps(), None);
    }

    #[test]
    fn la_boite_ne_deborde_pas_de_beaucoup_ce_qui_est_peint() {
        let ligne = Annotation::Ligne {
            de: Point::new(10.0, 50.0),
            vers: Point::new(110.0, 50.0),
            trace: trace(4.0),
            ombre: false,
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
            alignement: crate::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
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
            ombre: false,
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
            alignement: crate::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        };
        assert_eq!(texte.boite(), None);
    }
}
