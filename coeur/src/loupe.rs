//! La loupe (issue #44, ADR 0037) : un détail de l'image, agrandi dans une lentille. Le
//! geste d'une notice qui montre un bouton trop petit pour se lire sur la capture entière.
//!
//! La lentille montre les pixels de sa `zone`, chacun en un carré de `grossissement` pixels
//! de côté : un agrandissement au plus proche, en entiers, qui garde le net d'une interface
//! et donne les mêmes octets sur toutes les machines. Elle est centrée en `centre`, sur un
//! coin de pixel, posée sur une ombre douce et cernée de son trait.
//!
//! **Elle lit l'image, comme la pixelisation, et jamais ce qu'un aplat ou une mosaïque
//! détruit** (spécification, § 5.3). Elle lit la toile telle que l'ont faite les annotations
//! posées avant elle ; les aplats et les mosaïques posés après elle s'appliquent d'abord à ce
//! qu'elle lit. Sans cela, une loupe posée avant un masque montrerait en grand, à côté de
//! l'aplat, ce qu'il cache.
//!
//! **Le voile des projecteurs, elle ne le lit pas** : elle met un détail en avant, comme eux,
//! et le montre net même hors de leurs zones. Le rendu tient pour elle une toile sans voile,
//! où tout ce qui suit le voile se dessine aussi, masques compris.

use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Path, PathBuilder, Pixmap, Transform};

use crate::cadre::{flouter, rectangle_arrondi};
use crate::masque;
use crate::{Couleur, GenreMasque, Lien, Point, Rect, RectPx, Silhouette, Trace, ZoneMasque};

/// L'opacité de l'ombre de la lentille, sur 255.
const OPACITE_DE_L_OMBRE: u8 = 0x48;

/// Le rayon des coins d'une lentille rectangulaire : une part de son petit côté, bornée.
fn rayon_des_coins(lentille: Rect) -> f32 {
    (lentille.largeur.min(lentille.hauteur) * 0.08).min(28.0)
}

/// La lentille d'une loupe : où elle se pose, en pixels de l'image. Son coin haut gauche est
/// sur un coin de pixel, pour que chaque pixel agrandi tombe sur des pixels entiers.
pub fn lentille(zone: RectPx, centre: Point, grossissement: u32) -> Rect {
    let (l, h) = (
        (zone.largeur as f32) * grossissement as f32,
        (zone.hauteur as f32) * grossissement as f32,
    );
    Rect {
        x: (centre.x - l / 2.0).round(),
        y: (centre.y - h / 2.0).round(),
        largeur: l,
        hauteur: h,
    }
}

/// Le flou de l'ombre d'une lentille, et sa chute, en pixels : à la mesure de la lentille.
pub(crate) fn ombre(lentille: Rect) -> (u32, u32) {
    let flou = (lentille.largeur.min(lentille.hauteur) / 10.0).clamp(2.0, 40.0) as u32;
    (flou, (flou / 3).max(1))
}

/// Ce que la loupe occupe au-delà de sa lentille : la moitié de son trait, ou son ombre.
pub(crate) fn debord(lentille: Rect, trace: Trace) -> f32 {
    let (flou, chute) = ombre(lentille);
    (trace.epaisseur / 2.0).max((flou + chute) as f32)
}

/// Le contour de la lentille.
pub(crate) fn contour(lentille: Rect, forme: Silhouette) -> Option<Path> {
    let r = tiny_skia::Rect::from_xywh(lentille.x, lentille.y, lentille.largeur, lentille.hauteur)?;
    match forme {
        Silhouette::Rectangle => rectangle_arrondi(r, rayon_des_coins(lentille)),
        Silhouette::Ellipse => PathBuilder::from_oval(r),
    }
}

/// Une zone de l'image, en pixels entiers, coupée à l'image : `(x0, y0, x1, y1)`.
fn dans_l_image(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    largeur: u32,
    hauteur: u32,
) -> Option<[u32; 4]> {
    let borne = |v: f32, max: u32| v.clamp(0.0, max as f32) as u32;
    let (x0, y0) = (borne(x0.floor(), largeur), borne(y0.floor(), hauteur));
    let (x1, y1) = (borne(x1.ceil(), largeur), borne(y1.ceil(), hauteur));
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1, y1])
}

/// `x / 255`, arrondi au plus proche.
fn div255(x: u32) -> u32 {
    let x = x + 128;
    (x + (x >> 8)) >> 8
}

/// Pose `dessus`, prémultiplié et ramené à la couverture `k`, sur le pixel prémultiplié
/// `dessous`.
pub(crate) fn poser_sur(dessous: &mut [u8], dessus: [u8; 4], k: u8) {
    let dessus = dessus.map(|c| div255(u32::from(c) * u32::from(k)));
    let reste = 255 - dessus[3];
    for (d, s) in dessous.iter_mut().zip(dessus) {
        *d = (s + div255(u32::from(*d) * reste)) as u8;
    }
}

/// Pose une ombre douce noire d'opacité `opacite` sous `chemin` : sa silhouette, décalée de
/// `chute` pixels vers le bas, estompée sur `flou` pixels. `bornes` : ce que le chemin
/// occupe. Celle d'une lentille, et celle d'une bulle (ADR 0040).
pub(crate) fn poser_l_ombre(
    toile: &mut Pixmap,
    chemin: &Path,
    bornes: Rect,
    flou: u32,
    chute: u32,
    opacite: u8,
) {
    let (largeur, hauteur) = (toile.width(), toile.height());
    let marge = (flou + chute) as f32;
    if let Some([x0, y0, x1, y1]) = dans_l_image(
        bornes.x - marge,
        bornes.y - marge,
        bornes.x + bornes.largeur + marge,
        bornes.y + bornes.hauteur + marge,
        largeur,
        hauteur,
    ) && let Some(mut silhouette) = Mask::new(x1 - x0, y1 - y0)
    {
        silhouette.fill_path(
            chemin,
            FillRule::Winding,
            true,
            Transform::from_translate(-(x0 as f32), chute as f32 - y0 as f32),
        );
        let couverture = flouter(silhouette.take(), x1 - x0, y1 - y0, flou);
        let donnees = toile.data_mut();
        let noir = [0, 0, 0, opacite];
        for (i, k) in couverture.into_iter().enumerate() {
            if k > 0 {
                let (x, y) = (x0 + i as u32 % (x1 - x0), y0 + i as u32 / (x1 - x0));
                let p = ((y * largeur + x) * 4) as usize;
                poser_sur(&mut donnees[p..p + 4], noir, k);
            }
        }
    }
}

/// Pose une loupe sur la toile. `detruites_ensuite` : les zones des aplats et des mosaïques
/// posés après elle, avec leur motif — appliqués d'abord à ce qu'elle lit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn poser(
    toile: &mut Pixmap,
    sans_voile: Option<&Pixmap>,
    zone: RectPx,
    centre: Point,
    grossissement: u32,
    forme: Silhouette,
    trace: Trace,
    lien: Option<Lien>,
    detruites_ensuite: &[(&ZoneMasque, GenreMasque)],
) {
    let (largeur, hauteur) = (toile.width(), toile.height());
    let g = grossissement.max(1);

    // Ce que la loupe lit : la toile — sans le voile des projecteurs, s'il y en a un — sous
    // sa zone, les masques destructeurs qui suivent déjà posés. Ils ne lisent pas l'image : les poser plus tôt sur une copie donne exactement
    // les pixels qu'ils laisseront.
    let touchee = |z: &ZoneMasque| {
        let e = z.englobant();
        e.x < zone.x + zone.largeur
            && zone.x < e.x + e.largeur
            && e.y < zone.y + zone.hauteur
            && zone.y < e.y + e.hauteur
    };
    let base: &Pixmap = sans_voile.unwrap_or(toile);
    let copie;
    let lue: &[u8] = if detruites_ensuite.iter().any(|(z, _)| touchee(z)) {
        let mut donnees = base.data().to_vec();
        for (z, motif) in detruites_ensuite {
            masque::poser(&mut donnees, largeur, hauteur, z, *motif, &[]);
        }
        copie = donnees;
        &copie
    } else {
        base.data()
    };
    let (zl, zh) = (zone.largeur as usize, zone.hauteur as usize);
    let mut source = Vec::with_capacity(zl * zh);
    for y in zone.y as usize..zone.y as usize + zh {
        let debut = (y * largeur as usize + zone.x as usize) * 4;
        source.extend(
            lue[debut..debut + zl * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .copied(),
        );
    }

    let lentille = lentille(zone, centre, g);
    let Some(chemin) = contour(lentille, forme) else {
        return;
    };

    // Le lien à son détail, sous la lentille et son ombre (ADR 0040). Le détail est déjà lu :
    // rien de ce qu'il dessine n'y entre.
    if let Some(lien) = lien {
        let rayon = match forme {
            Silhouette::Rectangle => rayon_des_coins(lentille),
            Silhouette::Ellipse => 0.0,
        };
        crate::lien::dessiner(toile, zone, lentille, rayon, g, forme, trace, lien);
    }

    // L'ombre : la silhouette de la lentille, décalée vers le bas, estompée.
    let (flou, chute) = ombre(lentille);
    poser_l_ombre(toile, &chemin, lentille, flou, chute, OPACITE_DE_L_OMBRE);

    // La lentille : chaque pixel de la zone, en un carré de `g` pixels, coupé à sa forme.
    if let Some([x0, y0, x1, y1]) = dans_l_image(
        lentille.x,
        lentille.y,
        lentille.x + lentille.largeur,
        lentille.y + lentille.hauteur,
        largeur,
        hauteur,
    ) && let Some(mut forme_de_la_lentille) = Mask::new(x1 - x0, y1 - y0)
    {
        forme_de_la_lentille.fill_path(
            &chemin,
            FillRule::Winding,
            true,
            Transform::from_translate(-(x0 as f32), -(y0 as f32)),
        );
        let (lx, ly) = (lentille.x as i64, lentille.y as i64);
        let donnees = toile.data_mut();
        for (i, k) in forme_de_la_lentille.data().iter().enumerate() {
            if *k == 0 {
                continue;
            }
            let (x, y) = (x0 + i as u32 % (x1 - x0), y0 + i as u32 / (x1 - x0));
            let (sx, sy) = (
                ((i64::from(x) - lx) / i64::from(g)).clamp(0, zl as i64 - 1) as usize,
                ((i64::from(y) - ly) / i64::from(g)).clamp(0, zh as i64 - 1) as usize,
            );
            let p = ((y * largeur + x) * 4) as usize;
            poser_sur(&mut donnees[p..p + 4], source[sy * zl + sx], *k);
        }
    }

    // Le trait, à cheval sur le bord de la lentille.
    let mut peinture = tiny_skia::Paint::default();
    let Couleur { r, v, b, a } = trace.couleur;
    peinture.set_color_rgba8(r, v, b, a);
    peinture.anti_alias = true;
    toile.stroke_path(
        &chemin,
        &peinture,
        &tiny_skia::Stroke {
            width: trace.epaisseur,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Round,
            ..tiny_skia::Stroke::default()
        },
        Transform::identity(),
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Annotation, Document, ImageRvba, encoder_png};

    /// Une image de 80 × 60 : un damier de deux gris, et un carré rouge de 4 × 4 en (10, 10).
    fn png() -> Vec<u8> {
        let (l, h) = (80u32, 60u32);
        let mut octets = Vec::new();
        for y in 0..h {
            for x in 0..l {
                let p = if (10..14).contains(&x) && (10..14).contains(&y) {
                    [255, 0, 0, 255]
                } else if (x + y) % 2 == 0 {
                    [230, 230, 230, 255]
                } else {
                    [210, 210, 210, 255]
                };
                octets.extend_from_slice(&p);
            }
        }
        encoder_png(&ImageRvba::new(l, h, octets).unwrap()).unwrap()
    }

    fn loupe(centre: Point) -> Annotation {
        Annotation::Loupe {
            zone: RectPx {
                x: 10,
                y: 10,
                largeur: 4,
                hauteur: 4,
            },
            centre,
            grossissement: 4,
            forme: Silhouette::Rectangle,
            trace: Trace {
                couleur: Couleur::opaque(255, 255, 255),
                epaisseur: 1.0,
            },
            lien: None,
        }
    }

    fn rendre(png: &[u8], annotations: Vec<Annotation>) -> ImageRvba {
        let (mut document, _) = Document::nouveau("o.png", png).unwrap();
        document.annotations = annotations;
        crate::aplatir(&document, png).unwrap().image
    }

    #[test]
    fn la_lentille_montre_la_zone_agrandie() {
        let png = png();
        let image = rendre(&png, vec![loupe(Point::new(50.0, 30.0))]);
        // La lentille va de (42, 22) à (58, 38) ; son cœur est le carré rouge agrandi.
        for (x, y) in [(46, 26), (50, 30), (54, 34)] {
            assert_eq!(image.pixel(x, y), [255, 0, 0, 255], "({x}, {y})");
        }
        // Hors de la lentille et de son ombre, rien n'a changé.
        assert_eq!(image.pixel(75, 6), [210, 210, 210, 255]);
    }

    #[test]
    fn la_lentille_ne_montre_pas_ce_qu_un_aplat_posé_après_elle_détruit() {
        let png = png();
        let aplat = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 8,
                y: 8,
                largeur: 8,
                hauteur: 8,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let image = rendre(&png, vec![loupe(Point::new(50.0, 30.0)), aplat]);
        assert_eq!(image.pixel(50, 30), [0, 0, 0, 255]);
    }

    /// Deux images qui ne diffèrent que sous un aplat posé après la loupe donnent la même
    /// image, à l'octet : rien de ce qu'il couvre ne passe par la lentille.
    #[test]
    fn ce_qu_un_aplat_couvre_ne_passe_pas_par_la_lentille() {
        let aplat = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 9,
                y: 9,
                largeur: 6,
                hauteur: 6,
            }),
            motif: GenreMasque::Mosaique {
                couleur: Couleur::opaque(90, 90, 90),
                grain: 2,
                graine: 7,
            },
        };
        let annotations = vec![loupe(Point::new(50.0, 30.0)), aplat];
        let a = png();
        let image_a = ImageRvba::new(
            80,
            60,
            crate::decoder_png(&a).unwrap().image.octets().to_vec(),
        )
        .unwrap();
        let mut octets = image_a.octets().to_vec();
        for y in 9..15u32 {
            for x in 9..15u32 {
                let i = ((y * 80 + x) * 4) as usize;
                octets[i..i + 4].copy_from_slice(&[0, 255, 0, 255]);
            }
        }
        let b = encoder_png(&ImageRvba::new(80, 60, octets).unwrap()).unwrap();
        assert_eq!(
            rendre(&a, annotations.clone()).octets(),
            rendre(&b, annotations).octets()
        );
    }

    fn projecteur_loin() -> Annotation {
        Annotation::Projecteur {
            zone: crate::Rect {
                x: 62.0,
                y: 44.0,
                largeur: 12.0,
                hauteur: 10.0,
            },
            forme: Silhouette::Rectangle,
            voile: Couleur {
                r: 0,
                v: 0,
                b: 0,
                a: 0xc0,
            },
        }
    }

    /// Une loupe montre son détail net, même hors des zones des projecteurs : elle ne lit
    /// pas leur voile. Le reste de l'image, lui, est voilé.
    #[test]
    fn la_lentille_montre_son_detail_sans_le_voile() {
        let png = png();
        let image = rendre(&png, vec![projecteur_loin(), loupe(Point::new(50.0, 30.0))]);
        assert_eq!(image.pixel(50, 30), [255, 0, 0, 255]);
        assert!(image.pixel(11, 11)[0] < 128, "la source reste voilée");
    }

    /// Deux images qui ne diffèrent que sous un aplat posé entre le voile et la loupe
    /// donnent la même image, à l'octet : la toile sans voile que lit la loupe a reçu
    /// l'aplat, elle aussi.
    #[test]
    fn ce_qu_un_aplat_posé_après_le_voile_couvre_ne_passe_pas_par_la_lentille() {
        let aplat = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 9,
                y: 9,
                largeur: 6,
                hauteur: 6,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let annotations = vec![projecteur_loin(), aplat, loupe(Point::new(50.0, 30.0))];
        let a = png();
        let mut octets = crate::decoder_png(&a).unwrap().image.octets().to_vec();
        for y in 9..15u32 {
            for x in 9..15u32 {
                let i = ((y * 80 + x) * 4) as usize;
                octets[i..i + 4].copy_from_slice(&[0, 255, 0, 255]);
            }
        }
        let b = encoder_png(&ImageRvba::new(80, 60, octets).unwrap()).unwrap();
        let image_a = rendre(&a, annotations.clone());
        assert_eq!(image_a.octets(), rendre(&b, annotations).octets());
        assert_eq!(image_a.pixel(50, 30), [0, 0, 0, 255]);
    }
}
