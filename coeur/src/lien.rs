//! Le lien d'une loupe à son détail (issue #45, ADR 0040) : le détail cerné d'un cadre de la
//! forme et du trait de la lentille, et ce qui les relie — deux traits, leur pointillé, le
//! faisceau qu'ils bordent, une queue de bulle, un éclair.
//!
//! Il se dessine avant la lentille et son ombre, qui le recouvrent là où ils se touchent, et
//! jamais dans le détail : le cadre passe à l'extérieur de la zone, et le faisceau la laisse
//! claire. Ce que la lentille montre n'en dépend donc pas.
//!
//! Lentille et cadre qui se touchent ne se relient pas : le cadre seul se dessine, sous la
//! lentille qui le couvre en partie.

use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

use crate::cadre::rectangle_arrondi;
use crate::{Couleur, Lien, Point, Rect, RectPx, Silhouette, Trace};

/// L'épaisseur des traits qui relient, en épaisseurs du trait de la lentille : plus fins que
/// les cadres, ils ne se lisent pas comme une forme de plus.
const FINESSE: f32 = 0.6;

/// L'opacité du faisceau, en part de celle du trait.
const TEINTE_DU_FAISCEAU: f32 = 0.2;

/// Le nombre de points d'une ellipse approchée, pour son enveloppe.
const POINTS_D_ELLIPSE: usize = 64;

/// Le cadre du détail : la zone, agrandie de la moitié du trait pour que le trait passe tout
/// entier à l'extérieur. Ses coins suivent ceux de la lentille, à l'échelle du détail.
pub(crate) fn cadre_du_detail(zone: RectPx, trace: Trace) -> Rect {
    let e = trace.epaisseur / 2.0;
    Rect {
        x: zone.x as f32 - e,
        y: zone.y as f32 - e,
        largeur: zone.largeur as f32 + 2.0 * e,
        hauteur: zone.hauteur as f32 + 2.0 * e,
    }
}

fn contour(r: Rect, forme: Silhouette, rayon: f32) -> Option<Path> {
    let t = tiny_skia::Rect::from_xywh(r.x, r.y, r.largeur, r.hauteur)?;
    match forme {
        Silhouette::Rectangle => rectangle_arrondi(t, rayon),
        Silhouette::Ellipse => PathBuilder::from_oval(t),
    }
}

/// Des points du bord de la forme, assez pour son enveloppe convexe.
fn points(r: Rect, forme: Silhouette) -> Vec<Point> {
    match forme {
        Silhouette::Rectangle => vec![
            Point::new(r.x, r.y),
            Point::new(r.x + r.largeur, r.y),
            Point::new(r.x + r.largeur, r.y + r.hauteur),
            Point::new(r.x, r.y + r.hauteur),
        ],
        Silhouette::Ellipse => {
            let c = r.centre();
            (0..POINTS_D_ELLIPSE)
                .map(|i| {
                    let t = i as f32 / POINTS_D_ELLIPSE as f32 * std::f32::consts::TAU;
                    Point::new(
                        c.x + r.largeur / 2.0 * t.cos(),
                        c.y + r.hauteur / 2.0 * t.sin(),
                    )
                })
                .collect()
        }
    }
}

/// Où la droite qui part du centre de la forme dans la direction `u` (unitaire) en sort,
/// comptée depuis le centre.
fn sortie(r: Rect, forme: Silhouette, u: Point) -> f32 {
    let (a, b) = (r.largeur / 2.0, r.hauteur / 2.0);
    match forme {
        Silhouette::Rectangle => {
            let tx = if u.x != 0.0 {
                a / u.x.abs()
            } else {
                f32::INFINITY
            };
            let ty = if u.y != 0.0 {
                b / u.y.abs()
            } else {
                f32::INFINITY
            };
            tx.min(ty)
        }
        Silhouette::Ellipse => 1.0 / ((u.x / a).powi(2) + (u.y / b).powi(2)).sqrt(),
    }
}

/// L'enveloppe convexe des points, dans le sens du contour des fonds ; chaque sommet garde
/// d'où il vient — vrai pour le détail.
fn enveloppe(mut points: Vec<(Point, bool)>) -> Vec<(Point, bool)> {
    points.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
    points.dedup_by(|a, b| a.0 == b.0);
    if points.len() < 3 {
        return points;
    }
    let tourne =
        |o: Point, a: Point, b: Point| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut bas: Vec<(Point, bool)> = Vec::new();
    for p in &points {
        while bas.len() >= 2 && tourne(bas[bas.len() - 2].0, bas[bas.len() - 1].0, p.0) <= 0.0 {
            bas.pop();
        }
        bas.push(*p);
    }
    let mut haut: Vec<(Point, bool)> = Vec::new();
    for p in points.iter().rev() {
        while haut.len() >= 2 && tourne(haut[haut.len() - 2].0, haut[haut.len() - 1].0, p.0) <= 0.0
        {
            haut.pop();
        }
        haut.push(*p);
    }
    bas.pop();
    haut.pop();
    bas.extend(haut);
    bas
}

fn peinture(couleur: Couleur) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(couleur.r, couleur.v, couleur.b, couleur.a);
    p.anti_alias = true;
    p
}

fn se_touchent(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.largeur && b.x < a.x + a.largeur && a.y < b.y + b.hauteur && b.y < a.y + a.hauteur
}

/// Dessine le lien d'une loupe : le cadre de son détail, et ce qui le relie à la lentille.
/// `rayon` : celui des coins de la lentille, s'ils sont arrondis.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dessiner(
    toile: &mut Pixmap,
    zone: RectPx,
    lentille: Rect,
    rayon: f32,
    grossissement: u32,
    forme: Silhouette,
    trace: Trace,
    lien: Lien,
) {
    let e = trace.epaisseur;
    let detail = cadre_du_detail(zone, trace);
    let rayon_du_detail = rayon / grossissement.max(1) as f32 + e / 2.0;
    // La lentille, jusqu'au bord extérieur de son trait.
    let loin = Rect {
        x: lentille.x - e / 2.0,
        y: lentille.y - e / 2.0,
        largeur: lentille.largeur + e,
        hauteur: lentille.hauteur + e,
    };
    let fin = Stroke {
        width: (e * FINESSE).max(1.0),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let plein = Stroke {
        width: e,
        line_cap: LineCap::Butt,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let pointille = |s: &Stroke| Stroke {
        dash: StrokeDash::new(vec![(2.5 * e).max(3.0), (2.0 * e).max(2.0)], 0.0),
        line_cap: LineCap::Butt,
        ..s.clone()
    };
    let couleur = peinture(trace.couleur);
    let relies = !se_touchent(detail, loin);

    // Les deux traits qui joignent le détail à la lentille : les côtés de leur enveloppe qui
    // vont de l'un à l'autre.
    let ponts: Vec<(Point, Point)> = if relies {
        let mut tous: Vec<(Point, bool)> = points(detail, forme)
            .into_iter()
            .map(|p| (p, true))
            .collect();
        tous.extend(points(loin, forme).into_iter().map(|p| (p, false)));
        let env = enveloppe(tous);
        (0..env.len())
            .filter_map(|i| {
                let (a, b) = (env[i], env[(i + 1) % env.len()]);
                (a.1 != b.1).then_some((a.0, b.0))
            })
            .collect()
    } else {
        Vec::new()
    };

    match lien {
        Lien::Faisceau if relies => {
            // L'enveloppe, le détail en creux : le faisceau ne teinte pas ce qu'il projette.
            let mut tous: Vec<(Point, bool)> = points(detail, forme)
                .into_iter()
                .map(|p| (p, true))
                .collect();
            tous.extend(points(loin, forme).into_iter().map(|p| (p, false)));
            let env = enveloppe(tous);
            let mut p = PathBuilder::new();
            for (i, (q, _)) in env.iter().enumerate() {
                if i == 0 {
                    p.move_to(q.x, q.y);
                } else {
                    p.line_to(q.x, q.y);
                }
            }
            p.close();
            if let Some(trou) = contour(detail, forme, rayon_du_detail) {
                p.push_path(&trou);
            }
            if let Some(chemin) = p.finish() {
                let teinte = Couleur {
                    a: (f32::from(trace.couleur.a) * TEINTE_DU_FAISCEAU).round() as u8,
                    ..trace.couleur
                };
                toile.fill_path(
                    &chemin,
                    &peinture(teinte),
                    FillRule::EvenOdd,
                    Transform::identity(),
                    None,
                );
            }
        }
        Lien::Bulle if relies => {
            // Une queue pleine, de la lentille au bord du détail : sa base dans la lentille,
            // qui la recouvre.
            let (cl, cd) = (lentille.centre(), detail.centre());
            let (dx, dy) = (cd.x - cl.x, cd.y - cl.y);
            let l = dx.hypot(dy);
            if l > 0.0 {
                let u = Point::new(dx / l, dy / l);
                let m = sortie(lentille, forme, u) * 0.6;
                let m = Point::new(cl.x + u.x * m, cl.y + u.y * m);
                let d = (0.18 * lentille.largeur.min(lentille.hauteur)).max(1.5 * e);
                let s = sortie(detail, forme, Point::new(-u.x, -u.y));
                let sommet = Point::new(cd.x - u.x * s, cd.y - u.y * s);
                let mut p = PathBuilder::new();
                p.move_to(m.x - u.y * d, m.y + u.x * d);
                p.line_to(m.x + u.y * d, m.y - u.x * d);
                p.line_to(sommet.x, sommet.y);
                p.close();
                if let Some(chemin) = p.finish() {
                    toile.fill_path(
                        &chemin,
                        &couleur,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
        Lien::Eclair if relies => {
            // Du bord du détail au bord de la lentille, deux brisures opposées ; effilé au
            // départ, comme la foudre qui frappe.
            let (cd, cl) = (detail.centre(), lentille.centre());
            let (dx, dy) = (cl.x - cd.x, cl.y - cd.y);
            let l = dx.hypot(dy);
            if l > 0.0 {
                let u = Point::new(dx / l, dy / l);
                let n = Point::new(-u.y, u.x);
                let sd = sortie(detail, forme, u);
                let sl = sortie(loin, forme, Point::new(-u.x, -u.y));
                let a = Point::new(cd.x + u.x * sd, cd.y + u.y * sd);
                let b = Point::new(cl.x - u.x * sl, cl.y - u.y * sl);
                let longueur = (b.x - a.x).hypot(b.y - a.y);
                if longueur > 4.0 * e {
                    let w = (0.14 * longueur).min(6.0 * e);
                    let t = (1.2 * e).max(2.0);
                    let sur = |k: f32, cote: f32| {
                        Point::new(
                            a.x + (b.x - a.x) * k + n.x * cote,
                            a.y + (b.y - a.y) * k + n.y * cote,
                        )
                    };
                    let (q1, q2) = (sur(0.42, w), sur(0.58, -w));
                    let gauche = [
                        Point::new(q1.x + n.x * t, q1.y + n.y * t),
                        Point::new(q2.x + n.x * t, q2.y + n.y * t),
                        Point::new(b.x + n.x * t * 1.3, b.y + n.y * t * 1.3),
                    ];
                    let droite = [
                        Point::new(b.x - n.x * t * 1.3, b.y - n.y * t * 1.3),
                        Point::new(q2.x - n.x * t, q2.y - n.y * t),
                        Point::new(q1.x - n.x * t, q1.y - n.y * t),
                    ];
                    let mut p = PathBuilder::new();
                    p.move_to(a.x, a.y);
                    for q in gauche.iter().chain(&droite) {
                        p.line_to(q.x, q.y);
                    }
                    p.close();
                    if let Some(chemin) = p.finish() {
                        toile.fill_path(
                            &chemin,
                            &couleur,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                }
            }
        }
        _ => {}
    }

    // Les traits qui joignent : nets, en pointillé, ou fins au bord du faisceau.
    if matches!(lien, Lien::Net | Lien::Pointille | Lien::Faisceau) {
        let trait_ = if lien == Lien::Pointille {
            pointille(&fin)
        } else {
            fin.clone()
        };
        for (a, b) in &ponts {
            let mut p = PathBuilder::new();
            p.move_to(a.x, a.y);
            p.line_to(b.x, b.y);
            if let Some(chemin) = p.finish() {
                toile.stroke_path(&chemin, &couleur, &trait_, Transform::identity(), None);
            }
        }
    }

    // Le cadre du détail, en dernier : net par-dessus ce qui le rejoint.
    if let Some(chemin) = contour(detail, forme, rayon_du_detail) {
        let trait_ = if lien == Lien::Pointille {
            pointille(&plein)
        } else {
            plein
        };
        toile.stroke_path(&chemin, &couleur, &trait_, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Annotation, Document, ImageRvba, encoder_png};

    /// Une image de 200 × 140 où chaque pixel est différent de ses voisins.
    fn image() -> ImageRvba {
        let (l, h) = (200u32, 140u32);
        let mut octets = Vec::new();
        for y in 0..h {
            for x in 0..l {
                octets.extend_from_slice(&[
                    (x * 7 + y * 13) as u8,
                    (x * 3 + y * 5 + 40) as u8,
                    ((x * 11) ^ (y * 2)) as u8,
                    255,
                ]);
            }
        }
        ImageRvba::new(l, h, octets).unwrap()
    }

    const ZONE: RectPx = RectPx {
        x: 20,
        y: 30,
        largeur: 16,
        hauteur: 10,
    };

    fn loupe(forme: Silhouette, centre: Point, lien: Option<Lien>) -> Annotation {
        Annotation::Loupe {
            zone: ZONE,
            centre,
            grossissement: 3,
            forme,
            trace: Trace {
                couleur: Couleur::opaque(0xe5, 0x48, 0x4d),
                epaisseur: 3.0,
            },
            lien,
        }
    }

    fn rendu(annotation: Annotation) -> ImageRvba {
        let png = encoder_png(&image()).unwrap();
        let (mut document, _) = Document::nouveau("o.png", &png).unwrap();
        document.annotations.push(annotation);
        crate::aplatir(&document, &png).unwrap().image
    }

    /// Ce que la lentille montre du détail : la zone aux coins arrondis comme les siens, à
    /// l'échelle, ou l'ellipse inscrite — moins un pixel au bord, que le lissage partage.
    fn montre(forme: Silhouette, x: u32, y: u32) -> bool {
        let (cx, cy) = (
            ZONE.x as f32 + ZONE.largeur as f32 / 2.0,
            ZONE.y as f32 + ZONE.hauteur as f32 / 2.0,
        );
        let (a, b) = (
            ZONE.largeur as f32 / 2.0 - 1.0,
            ZONE.hauteur as f32 / 2.0 - 1.0,
        );
        let (dx, dy) = ((x as f32 + 0.5 - cx).abs(), (y as f32 + 0.5 - cy).abs());
        match forme {
            Silhouette::Ellipse => (dx / a).powi(2) + (dy / b).powi(2) <= 1.0,
            Silhouette::Rectangle => {
                // Le rayon des coins de la lentille, ramené au détail : au plus 0,08 de son
                // petit côté.
                let r = ZONE.largeur.min(ZONE.hauteur) as f32 * 0.08 + 1.0;
                let (ex, ey) = ((dx - (a - r)).max(0.0), (dy - (b - r)).max(0.0));
                dx <= a + 0.5 && dy <= b + 0.5 && ex * ex + ey * ey <= r * r
            }
        }
    }

    /// Le lien ne dessine jamais dans ce que la lentille montre du détail, qui reste l'image ;
    /// ni dans la lentille, qui montre ce qu'elle montrait sans lui. Le cadre suit le bord de
    /// ce qu'elle montre : ses coins arrondis ou son ellipse.
    #[test]
    fn le_lien_n_entre_ni_dans_le_detail_ni_dans_la_lentille() {
        let origine = image();
        let centre = Point::new(140.0, 90.0);
        for forme in Silhouette::TOUTES {
            let sans = rendu(loupe(forme, centre, None));
            let lentille = crate::loupe::lentille(ZONE, centre, 3);
            for lien in Lien::TOUS {
                let avec = rendu(loupe(forme, centre, Some(lien)));
                for y in ZONE.y..ZONE.y + ZONE.hauteur {
                    for x in ZONE.x..ZONE.x + ZONE.largeur {
                        if !montre(forme, x, y) {
                            continue;
                        }
                        assert_eq!(
                            avec.pixel(x, y),
                            origine.pixel(x, y),
                            "{forme:?}, {lien:?} : détail touché en ({x}, {y})"
                        );
                    }
                }
                // L'intérieur de la lentille, hors de son trait et de son bord lissé.
                let m = 6.0;
                for y in (lentille.y + m) as u32..(lentille.y + lentille.hauteur - m) as u32 {
                    for x in (lentille.x + m) as u32..(lentille.x + lentille.largeur - m) as u32 {
                        let (dx, dy) = (
                            (x as f32 + 0.5 - lentille.centre().x) / (lentille.largeur / 2.0 - m),
                            (y as f32 + 0.5 - lentille.centre().y) / (lentille.hauteur / 2.0 - m),
                        );
                        if forme == Silhouette::Ellipse && dx * dx + dy * dy > 1.0 {
                            continue;
                        }
                        assert_eq!(
                            avec.pixel(x, y),
                            sans.pixel(x, y),
                            "{forme:?}, {lien:?} : lentille touchée en ({x}, {y})"
                        );
                    }
                }
            }
        }
    }

    /// Chaque lien dessine : le cadre du détail, autour de lui, et ce qui le relie — entre le
    /// détail et la lentille pour ceux qui s'y étendent.
    #[test]
    fn chaque_lien_cerne_le_detail_et_le_relie() {
        let centre = Point::new(140.0, 90.0);
        let sans = rendu(loupe(Silhouette::Rectangle, centre, None));
        for lien in Lien::TOUS {
            let avec = rendu(loupe(Silhouette::Rectangle, centre, Some(lien)));
            // Le cadre : au milieu du côté gauche du détail, juste dehors.
            let gauche = (ZONE.x - 2, ZONE.y + ZONE.hauteur / 2);
            let haut = (ZONE.x + 2, ZONE.y - 2);
            assert!(
                [gauche, haut]
                    .iter()
                    .any(|&(x, y)| avec.pixel(x, y) != sans.pixel(x, y)),
                "{lien:?} : pas de cadre"
            );
            let changes = (0..avec.hauteur())
                .flat_map(|y| (0..avec.largeur()).map(move |x| (x, y)))
                .filter(|&(x, y)| avec.pixel(x, y) != sans.pixel(x, y))
                .count();
            assert!(changes > 150, "{lien:?} : {changes} pixels");
            // Entre les deux, sur la droite qui joint leurs centres.
            if matches!(lien, Lien::Faisceau | Lien::Bulle | Lien::Eclair) {
                let (a, b) = (
                    Point::new(28.0, 35.0),
                    crate::loupe::lentille(ZONE, centre, 3).centre(),
                );
                let touche = (30..70).any(|k| {
                    let t = k as f32 / 100.0;
                    let (x, y) = (
                        (a.x + (b.x - a.x) * t) as u32,
                        (a.y + (b.y - a.y) * t) as u32,
                    );
                    avec.pixel(x, y) != sans.pixel(x, y)
                });
                assert!(touche, "{lien:?} : rien entre le détail et la lentille");
            }
        }
    }

    /// Une lentille posée sur son détail ne s'y relie pas : seul le cadre se dessine, le même
    /// pour tous les liens pleins.
    #[test]
    fn une_lentille_sur_son_detail_ne_s_y_relie_pas() {
        let centre = Point::new(30.0, 38.0);
        let net = rendu(loupe(Silhouette::Rectangle, centre, Some(Lien::Net)));
        for lien in [Lien::Faisceau, Lien::Bulle, Lien::Eclair] {
            assert_eq!(
                rendu(loupe(Silhouette::Rectangle, centre, Some(lien))),
                net,
                "{lien:?}"
            );
        }
    }
}
