//! Le phylactère (issue #46, ADR 0040) : la forme du fond d'une bulle, et la façon dont elle
//! rejoint sa pointe.
//!
//! Tout se calcule dans le repère du texte, avant sa rotation : `zone` est le fond que le texte
//! aurait en version 3 — ses lignes et leur marge —, `pointe` la pointe ramenée dans ce repère.
//! Chaque morceau est un chemin fermé parcouru dans le sens du contour de
//! `rectangle_arrondi`, celui des aiguilles d'une montre à l'écran : remplis ensemble au
//! pourtour non nul, ils s'unissent sans laisser de jour, et une bulle translucide ne fonce
//! pas là où ils se recouvrent.
//!
//! Le rectangle aux coins arrondis et sa queue en pointe sont ceux de la version 4, au point
//! près : un document de la version 4 donne la même image.

use std::f32::consts::SQRT_2;

use tiny_skia::{Path, PathBuilder};

use crate::cadre::rectangle_arrondi;
use crate::{FormeDeBulle, Point, Queue, Rect, texte};

/// Le dessin d'une bulle, dans le repère de son texte.
pub(crate) struct Phylactere {
    /// Le fond, et sa queue pleine ou ses ronds : un seul chemin, qui se remplit d'un tenant.
    pub(crate) plein: Path,
    /// Une queue en trait : de son départ, sur le bord du fond, jusqu'à la pointe.
    pub(crate) trait_: Option<(Point, Point)>,
}

/// La poignée qui approche le mieux un quart de cercle par une courbe de Bézier cubique.
const K: f32 = 0.552_284_8;

/// La demi-largeur de la base d'une queue, en cadratins : celle de la version 4.
const DEMI_BASE: f32 = 0.42;

/// L'ellipse de centre `c` et de demi-axes `rx`, `ry`, dans le sens du contour des fonds,
/// partant de la droite.
fn ellipse(p: &mut PathBuilder, c: Point, rx: f32, ry: f32) {
    let (kx, ky) = (rx * K, ry * K);
    p.move_to(c.x + rx, c.y);
    p.cubic_to(c.x + rx, c.y + ky, c.x + kx, c.y + ry, c.x, c.y + ry);
    p.cubic_to(c.x - kx, c.y + ry, c.x - rx, c.y + ky, c.x - rx, c.y);
    p.cubic_to(c.x - rx, c.y - ky, c.x - kx, c.y - ry, c.x, c.y - ry);
    p.cubic_to(c.x + kx, c.y - ry, c.x + rx, c.y - ky, c.x + rx, c.y);
    p.close();
}

/// Les demi-axes de l'ovale d'un fond : l'ellipse qui passe par ses quatre coins, de même
/// allure que lui. Les lignes, en retrait du bord du fond, y tiennent.
fn demi_axes(zone: Rect) -> (f32, f32) {
    (zone.largeur / 2.0 * SQRT_2, zone.hauteur / 2.0 * SQRT_2)
}

/// `n` points de l'ellipse, également espacés le long de son bord, et la normale sortante en
/// chacun ; le premier à droite, dans le sens du contour.
fn le_long_de_l_ellipse(c: Point, a: f32, b: f32, n: usize) -> Vec<(Point, Point)> {
    const FIN: usize = 720;
    let point = |t: f32| Point::new(c.x + a * t.cos(), c.y + b * t.sin());
    let mut longueurs = Vec::with_capacity(FIN + 1);
    let mut total = 0.0;
    longueurs.push(0.0);
    for i in 1..=FIN {
        let (p, q) = (
            point((i - 1) as f32 / FIN as f32 * std::f32::consts::TAU),
            point(i as f32 / FIN as f32 * std::f32::consts::TAU),
        );
        total += (q.x - p.x).hypot(q.y - p.y);
        longueurs.push(total);
    }
    let mut points = Vec::with_capacity(n);
    let mut i = 0;
    for k in 0..n {
        let voulue = total * k as f32 / n as f32;
        while i + 1 < longueurs.len() && longueurs[i + 1] < voulue {
            i += 1;
        }
        let t = i as f32 / FIN as f32 * std::f32::consts::TAU;
        let (s, co) = t.sin_cos();
        let normale = Point::new(co / a, s / b);
        let l = normale.x.hypot(normale.y);
        points.push((point(t), Point::new(normale.x / l, normale.y / l)));
    }
    points
}

/// Le tour d'une ellipse, d'après Ramanujan.
fn perimetre(a: f32, b: f32) -> f32 {
    std::f32::consts::PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt())
}

/// Le rayon des festons d'un nuage, en cadratins, et leur espacement en rayons.
const FESTON: f32 = 0.5;
const PAS_DES_FESTONS: f32 = 1.5;

/// La longueur des pointes d'un cri, en cadratins, d'une pointe à la suivante : des pointes
/// inégales, comme tracées à la main, et les mêmes sur toutes les machines.
const POINTES_DU_CRI: [f32; 8] = [0.95, 0.6, 0.8, 0.5, 1.0, 0.7, 0.85, 0.55];
/// L'espacement des pointes d'un cri le long de l'ovale, en cadratins.
const PAS_DU_CRI: f32 = 0.9;

/// Le fond d'une bulle de cette forme, autour de `zone`.
fn fond(p: &mut PathBuilder, zone: Rect, rayon: f32, forme: FormeDeBulle, taille: f32) -> bool {
    let c = zone.centre();
    let (a, b) = demi_axes(zone);
    match forme {
        FormeDeBulle::Arrondie => {
            let Some(fond) = tiny_skia::Rect::from_xywh(zone.x, zone.y, zone.largeur, zone.hauteur)
                .and_then(|r| rectangle_arrondi(r, rayon))
            else {
                return false;
            };
            p.push_path(&fond);
        }
        FormeDeBulle::Rectangle => {
            let Some(r) = tiny_skia::Rect::from_xywh(zone.x, zone.y, zone.largeur, zone.hauteur)
            else {
                return false;
            };
            p.push_rect(r);
        }
        FormeDeBulle::Ovale => ellipse(p, c, a, b),
        FormeDeBulle::Nuage => {
            ellipse(p, c, a, b);
            let r = (FESTON * taille).min(0.45 * a.min(b));
            let n = ((perimetre(a, b) / (PAS_DES_FESTONS * r)).round() as usize).max(7);
            for (centre, _) in le_long_de_l_ellipse(c, a, b, n) {
                ellipse(p, centre, r, r);
            }
        }
        FormeDeBulle::Cri => {
            let n = ((perimetre(a, b) / (PAS_DU_CRI * taille)).round() as usize).max(10);
            let points = le_long_de_l_ellipse(c, a, b, 2 * n);
            for (k, (point, normale)) in points.iter().enumerate() {
                let q = if k % 2 == 0 {
                    *point
                } else {
                    let h = POINTES_DU_CRI[(k / 2) % POINTES_DU_CRI.len()] * taille;
                    Point::new(point.x + normale.x * h, point.y + normale.y * h)
                };
                if k == 0 {
                    p.move_to(q.x, q.y);
                } else {
                    p.line_to(q.x, q.y);
                }
            }
            p.close();
        }
    }
    true
}

/// Où la droite qui part du centre du fond dans la direction `u` (unitaire) en sort, comptée
/// depuis le centre.
fn sortie(zone: Rect, forme: FormeDeBulle, u: Point) -> f32 {
    match forme {
        FormeDeBulle::Arrondie | FormeDeBulle::Rectangle => {
            let tx = if u.x != 0.0 {
                zone.largeur / 2.0 / u.x.abs()
            } else {
                f32::INFINITY
            };
            let ty = if u.y != 0.0 {
                zone.hauteur / 2.0 / u.y.abs()
            } else {
                f32::INFINITY
            };
            tx.min(ty)
        }
        FormeDeBulle::Ovale | FormeDeBulle::Nuage | FormeDeBulle::Cri => {
            let (a, b) = demi_axes(zone);
            1.0 / ((u.x / a).powi(2) + (u.y / b).powi(2)).sqrt()
        }
    }
}

/// La pointe est dans le fond : la bulle n'a pas de queue.
fn dedans(zone: Rect, forme: FormeDeBulle, pointe: Point) -> bool {
    match forme {
        FormeDeBulle::Arrondie | FormeDeBulle::Rectangle => {
            pointe.x > zone.x
                && pointe.x < zone.x + zone.largeur
                && pointe.y > zone.y
                && pointe.y < zone.y + zone.hauteur
        }
        FormeDeBulle::Ovale | FormeDeBulle::Nuage | FormeDeBulle::Cri => {
            let c = zone.centre();
            let (a, b) = demi_axes(zone);
            ((pointe.x - c.x) / a).powi(2) + ((pointe.y - c.y) / b).powi(2) <= 1.0
        }
    }
}

/// Deux fois l'aire signée du triangle, dans le repère de l'écran : positive dans le sens du
/// contour des fonds.
fn aire(a: Point, b: Point, c: Point) -> f32 {
    (a.x * b.y - b.x * a.y) + (b.x * c.y - c.x * b.y) + (c.x * a.y - a.x * c.y)
}

/// La base d'une queue qui va vers `pointe` : deux points dans le fond, dans le sens du
/// contour avec la pointe. Sur un rectangle, celle de la version 4.
fn base(
    zone: Rect,
    rayon: f32,
    forme: FormeDeBulle,
    pointe: Point,
    taille: f32,
) -> Option<(Point, Point)> {
    match forme {
        FormeDeBulle::Arrondie => texte::queue(zone, rayon, pointe, taille).map(|[a, b, _]| (a, b)),
        FormeDeBulle::Rectangle => texte::queue(zone, 0.0, pointe, taille).map(|[a, b, _]| (a, b)),
        FormeDeBulle::Ovale | FormeDeBulle::Nuage | FormeDeBulle::Cri => {
            let c = zone.centre();
            let (dx, dy) = (pointe.x - c.x, pointe.y - c.y);
            let l = dx.hypot(dy);
            if l.is_nan() || l <= 0.0 {
                return None;
            }
            let u = Point::new(dx / l, dy / l);
            let t = sortie(zone, forme, u) * 0.8;
            let (a, b) = demi_axes(zone);
            let d = (DEMI_BASE * taille).min(0.35 * a.min(b));
            let m = Point::new(c.x + u.x * t, c.y + u.y * t);
            let (g, h) = (
                Point::new(m.x - u.y * d, m.y + u.x * d),
                Point::new(m.x + u.y * d, m.y - u.x * d),
            );
            let s = aire(g, h, pointe);
            if !s.is_finite() || s == 0.0 {
                return None;
            }
            Some(if s > 0.0 { (g, h) } else { (h, g) })
        }
    }
}

/// Ce dont s'écarte de sa corde le milieu de chaque côté d'une queue courbe, en longueurs de
/// la queue.
const COURBURE: f32 = 0.2;

/// Les rayons des trois ronds d'une queue de pensée, du fond vers la pointe, en cadratins, et
/// l'écart qui les sépare.
const RONDS_DE_PENSEE: [f32; 3] = [0.3, 0.2, 0.12];
const ECART_DES_RONDS: f32 = 0.12;

/// Le dessin d'une bulle de cette `forme` autour de `zone`, avec ses coins de `rayon` s'ils
/// sont arrondis, sa `queue` vers `pointe` s'il y en a une. `None` si le moteur ne sait pas en
/// construire le chemin — une bulle dégénérée.
pub(crate) fn phylactere(
    zone: Rect,
    rayon: f32,
    forme: FormeDeBulle,
    queue: Queue,
    pointe: Option<Point>,
    taille: f32,
) -> Option<Phylactere> {
    let mut p = PathBuilder::new();
    if !fond(&mut p, zone, rayon, forme, taille) {
        return None;
    }
    let mut trait_ = None;
    if let Some(pointe) = pointe.filter(|p| !dedans(zone, forme, *p)) {
        match queue {
            Queue::Pointe => {
                if let Some((a, b)) = base(zone, rayon, forme, pointe, taille) {
                    p.move_to(a.x, a.y);
                    p.line_to(b.x, b.y);
                    p.line_to(pointe.x, pointe.y);
                    p.close();
                }
            }
            Queue::Courbe => {
                if let Some((a, b)) = base(zone, rayon, forme, pointe, taille) {
                    // Les deux côtés s'incurvent d'autant, du même bord : une queue de bande
                    // dessinée, qui s'effile régulièrement jusqu'à la pointe.
                    let m = Point::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                    let (vx, vy) = (pointe.x - m.x, pointe.y - m.y);
                    let l = vx.hypot(vy);
                    if l > 0.0 {
                        let n = Point::new(-vy / l, vx / l);
                        let controle = |de: Point, k: f32| {
                            Point::new(
                                (de.x + pointe.x) / 2.0 + n.x * k * l,
                                (de.y + pointe.y) / 2.0 + n.y * k * l,
                            )
                        };
                        let (cb, ca) = (controle(b, COURBURE), controle(a, COURBURE));
                        p.move_to(a.x, a.y);
                        p.line_to(b.x, b.y);
                        p.quad_to(cb.x, cb.y, pointe.x, pointe.y);
                        p.quad_to(ca.x, ca.y, a.x, a.y);
                        p.close();
                    }
                }
            }
            Queue::Pensee | Queue::Trait => {
                let c = zone.centre();
                let (dx, dy) = (pointe.x - c.x, pointe.y - c.y);
                let l = dx.hypot(dy);
                if l > 0.0 {
                    let u = Point::new(dx / l, dy / l);
                    let t = sortie(zone, forme, u);
                    let bord = Point::new(c.x + u.x * t, c.y + u.y * t);
                    if queue == Queue::Trait {
                        trait_ = Some((bord, pointe));
                    } else {
                        // Hors des festons d'un nuage, qui débordent de l'ovale.
                        let depart = if forme == FormeDeBulle::Nuage {
                            t + (FESTON * taille)
                                .min(0.45 * demi_axes(zone).0.min(demi_axes(zone).1))
                        } else {
                            t
                        };
                        let place = l - depart;
                        let diametres: f32 = RONDS_DE_PENSEE.iter().map(|r| 2.0 * r * taille).sum();
                        let voulue = diametres + 3.0 * ECART_DES_RONDS * taille;
                        // Trop près du fond, les ronds rapetissent ; plus près encore, rien.
                        // Loin, ils s'espacent également jusqu'à la pointe, que le dernier
                        // touche : la pointe désigne qui pense.
                        let k = (place / voulue).min(1.0);
                        if k >= 0.25 {
                            let ecart = if k < 1.0 {
                                ECART_DES_RONDS * taille * k
                            } else {
                                (place - diametres) / 3.0
                            };
                            let mut d = depart + ecart;
                            for r in RONDS_DE_PENSEE {
                                let r = r * taille * k;
                                let centre = Point::new(c.x + u.x * (d + r), c.y + u.y * (d + r));
                                ellipse(&mut p, centre, r, r);
                                d += 2.0 * r + ecart;
                            }
                        }
                    }
                }
            }
        }
    }
    Some(Phylactere {
        plein: p.finish()?,
        trait_,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Alignement, Annotation, Couleur, Document, Graisse, ImageRvba, Trace, encoder_png,
    };

    const BLANC: [u8; 4] = [255, 255, 255, 255];

    /// Rend `annotations` sur une image unie de 160 × 120.
    fn rendu(fond: [u8; 4], annotations: Vec<Annotation>) -> ImageRvba {
        let (l, h) = (160u32, 120u32);
        let png =
            encoder_png(&ImageRvba::new(l, h, fond.repeat((l * h) as usize)).unwrap()).unwrap();
        let (mut document, _) = Document::nouveau("o.png", &png).unwrap();
        document.annotations = annotations;
        crate::aplatir(&document, &png).unwrap().image
    }

    #[allow(clippy::too_many_arguments)]
    fn bulle(
        fond: Couleur,
        forme: Option<FormeDeBulle>,
        queue: Option<Queue>,
        pointe: Option<Point>,
        bord: Option<Trace>,
        ombre: bool,
        rotation: f32,
        alignement: Alignement,
        texte: &str,
    ) -> Annotation {
        Annotation::Texte {
            position: Point::new(40.0, 30.0),
            texte: texte.into(),
            taille: 14.0,
            couleur: Couleur::opaque(0x11, 0x11, 0x11),
            graisse: Graisse::Grasse,
            contour: None,
            fond: Some(fond),
            pointe,
            alignement,
            forme,
            queue,
            bord,
            ombre,
            rotation,
        }
    }

    /// Les ronds d'une pensée vont jusqu'à sa pointe, que le dernier touche : loin, ils
    /// s'espacent également. Collée au fond, la pointe n'en a plus aucun.
    #[test]
    fn les_ronds_d_une_pensee_vont_jusqu_a_la_pointe() {
        let zone = Rect {
            x: 0.0,
            y: 0.0,
            largeur: 100.0,
            hauteur: 40.0,
        };
        let bas = |pointe: Point| {
            phylactere(
                zone,
                6.0,
                FormeDeBulle::Ovale,
                Queue::Pensee,
                Some(pointe),
                20.0,
            )
            .expect("une bulle")
            .plein
            .bounds()
            .bottom()
        };
        for y in [90.0, 240.0] {
            let fin = bas(Point::new(50.0, y));
            assert!(
                (fin - y).abs() < 0.5,
                "le dernier rond finit en {fin} au lieu de {y}"
            );
        }
        // L'ovale passe par les coins du fond : son bas est en 20 + 20 √2.
        let fin = bas(Point::new(50.0, 52.0));
        assert!((fin - (20.0 + 20.0 * 2f32.sqrt())).abs() < 0.5, "{fin}");
    }

    /// Le rectangle arrondi et sa queue en pointe sont ceux de la version 4, au point près :
    /// un document de la version 4 donne la même image.
    #[test]
    fn la_bulle_de_la_version_4_garde_son_chemin() {
        let zone = Rect {
            x: 10.0,
            y: 12.0,
            largeur: 80.0,
            hauteur: 24.0,
        };
        let (rayon, taille, pointe) = (6.0, 20.0, Point::new(30.0, 80.0));
        let fond = tiny_skia::Rect::from_xywh(zone.x, zone.y, zone.largeur, zone.hauteur)
            .and_then(|r| rectangle_arrondi(r, rayon))
            .unwrap();
        let [a, b, c] = texte::queue(zone, rayon, pointe, taille).unwrap();
        let mut attendu = PathBuilder::new();
        attendu.push_path(&fond);
        attendu.move_to(a.x, a.y);
        attendu.line_to(b.x, b.y);
        attendu.line_to(c.x, c.y);
        attendu.close();
        let dessin = phylactere(
            zone,
            rayon,
            FormeDeBulle::Arrondie,
            Queue::Pointe,
            Some(pointe),
            taille,
        )
        .unwrap();
        assert_eq!(dessin.plein, attendu.finish().unwrap());
        assert!(dessin.trait_.is_none());
    }

    /// Fond, festons, pointes, ronds et queue se remplissent d'un seul tenant : une bulle
    /// translucide ne fonce nulle part, quelle que soit sa forme ou sa queue.
    #[test]
    fn une_bulle_translucide_ne_fonce_nulle_part() {
        let fond = Couleur {
            r: 0,
            v: 0x90,
            b: 0xff,
            a: 0x80,
        };
        // La couleur d'un pixel couvert une fois, au plus sombre : ce qu'aucun ne dépasse.
        let une_fois = |c: u8| 255 - ((255 - u32::from(c)) * 0x80 / 255) as u8;
        for forme in FormeDeBulle::TOUTES {
            for queue in Queue::TOUTES {
                let mut a = bulle(
                    fond,
                    Some(forme),
                    Some(queue),
                    Some(Point::new(130.0, 105.0)),
                    None,
                    false,
                    0.0,
                    Alignement::Gauche,
                    "Ici",
                );
                // Des lettres transparentes : on ne regarde que le fond.
                if let Annotation::Texte { couleur, .. } = &mut a {
                    couleur.a = 0;
                }
                let image = rendu(BLANC, vec![a]);
                let mut peints = 0;
                for y in 0..image.hauteur() {
                    for x in 0..image.largeur() {
                        let p = image.pixel(x, y);
                        if p != BLANC {
                            peints += 1;
                        }
                        assert!(
                            u16::from(p[0]) + 1 >= u16::from(une_fois(fond.r)),
                            "{forme:?}, {queue:?} : ({x}, {y}) foncé, {p:?}"
                        );
                    }
                }
                assert!(peints > 500, "{forme:?}, {queue:?} : rien de peint");
            }
        }
    }

    /// Le bord passe tout entier hors du fond : ce que le fond couvre seul, il le couvre
    /// encore avec un bord, de la même couleur ; et le bord se voit autour.
    #[test]
    fn le_bord_passe_hors_du_fond() {
        let rouge = Couleur::opaque(0xe5, 0x48, 0x4d);
        let bleu = Trace {
            couleur: Couleur::opaque(0, 0, 0xff),
            epaisseur: 3.0,
        };
        for forme in FormeDeBulle::TOUTES {
            let sans = rendu(
                BLANC,
                vec![bulle(
                    rouge,
                    Some(forme),
                    Some(Queue::Courbe),
                    Some(Point::new(130.0, 105.0)),
                    None,
                    false,
                    0.0,
                    Alignement::Gauche,
                    "Ici",
                )],
            );
            let avec = rendu(
                BLANC,
                vec![bulle(
                    rouge,
                    Some(forme),
                    Some(Queue::Courbe),
                    Some(Point::new(130.0, 105.0)),
                    Some(bleu),
                    false,
                    0.0,
                    Alignement::Gauche,
                    "Ici",
                )],
            );
            let mut bleus = 0;
            for y in 0..sans.hauteur() {
                for x in 0..sans.largeur() {
                    if sans.pixel(x, y) == [0xe5, 0x48, 0x4d, 255] {
                        assert_eq!(avec.pixel(x, y), sans.pixel(x, y), "{forme:?} ({x}, {y})");
                    }
                    if avec.pixel(x, y) == [0, 0, 0xff, 255] {
                        bleus += 1;
                    }
                }
            }
            assert!(bleus > 100, "{forme:?} : pas de bord ({bleus})");
        }
    }

    /// Le texte tourne autour du centre de ses lignes ; sa pointe, qui désigne un point de
    /// l'image, ne bouge pas.
    #[test]
    fn la_pointe_d_une_bulle_tournee_reste_ou_elle_designe() {
        let rouge = Couleur::opaque(0xe5, 0x48, 0x4d);
        let pointe = Point::new(70.0, 100.0);
        for rotation in [0.0, 37.0, -120.0] {
            for queue in [Queue::Pointe, Queue::Courbe, Queue::Trait] {
                let image = rendu(
                    BLANC,
                    vec![bulle(
                        rouge,
                        None,
                        Some(queue),
                        Some(pointe),
                        None,
                        false,
                        rotation,
                        Alignement::Gauche,
                        "Ici",
                    )],
                );
                // Le pixel de la pointe, ou l'un de ses voisins, est peint.
                let peint = (-1i32..=1).any(|dy| {
                    (-1i32..=1).any(|dx| {
                        image.pixel((pointe.x as i32 + dx) as u32, (pointe.y as i32 + dy) as u32)
                            != BLANC
                    })
                });
                assert!(peint, "rotation {rotation}, {queue:?}");
            }
        }
    }

    /// Une bulle tournée d'un demi-tour se dessine où elle se dessinait : autour du centre de
    /// ses lignes.
    #[test]
    fn un_demi_tour_garde_la_place_du_fond() {
        let rouge = Couleur::opaque(0xe5, 0x48, 0x4d);
        let peints = |image: &ImageRvba| {
            let mut n = 0u32;
            let (mut sx, mut sy) = (0u64, 0u64);
            for y in 0..image.hauteur() {
                for x in 0..image.largeur() {
                    if image.pixel(x, y) == [0xe5, 0x48, 0x4d, 255] {
                        n += 1;
                        sx += u64::from(x);
                        sy += u64::from(y);
                    }
                }
            }
            (sx as f32 / n as f32, sy as f32 / n as f32)
        };
        let droit = rendu(
            BLANC,
            vec![bulle(
                rouge,
                Some(FormeDeBulle::Rectangle),
                None,
                None,
                None,
                false,
                0.0,
                Alignement::Gauche,
                "Ici",
            )],
        );
        let tourne = rendu(
            BLANC,
            vec![bulle(
                rouge,
                Some(FormeDeBulle::Rectangle),
                None,
                None,
                None,
                false,
                180.0,
                Alignement::Gauche,
                "Ici",
            )],
        );
        let (a, b) = (peints(&droit), peints(&tourne));
        assert!(
            (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0,
            "{a:?} {b:?}"
        );
        assert_ne!(droit, tourne, "le texte, lui, est à l'envers");
    }

    /// Les lignes courtes se décalent de ce qui leur manque : rien à gauche, la moitié au
    /// centre, tout à droite. La plus longue ne bouge pas.
    #[test]
    fn l_alignement_decale_les_lignes_courtes() {
        let blanc = Couleur::opaque(255, 255, 255);
        let gauche_de_la_ligne = |alignement, ligne: u32| {
            let image = rendu(
                BLANC,
                vec![bulle(
                    blanc,
                    Some(FormeDeBulle::Rectangle),
                    None,
                    None,
                    None,
                    false,
                    0.0,
                    alignement,
                    "Une longue ligne\nCourte",
                )],
            );
            // La n-ième ligne : 14 × 1,21 pixels de haut, sous la position.
            let (y0, y1) = (30 + ligne * 17 + 3, 30 + ligne * 17 + 13);
            (0..image.largeur())
                .find(|&x| (y0..y1).any(|y| image.pixel(x, y)[0] < 0x80))
                .unwrap()
        };
        let longue: Vec<_> = Alignement::TOUS
            .iter()
            .map(|a| gauche_de_la_ligne(*a, 0))
            .collect();
        assert!(longue.iter().all(|x| *x == longue[0]), "{longue:?}");
        let [g, c, d] = Alignement::TOUS.map(|a| gauche_de_la_ligne(a, 1));
        assert!(g < c && c < d, "{g} {c} {d}");
        assert!(
            ((c - g) as i32 * 2 - (d - g) as i32).abs() <= 2,
            "{g} {c} {d}"
        );
    }

    #[test]
    fn l_ombre_porte_sous_la_bulle() {
        let blanc = Couleur::opaque(255, 255, 255);
        let sous = |ombre| {
            let image = rendu(
                BLANC,
                vec![bulle(
                    blanc,
                    Some(FormeDeBulle::Arrondie),
                    None,
                    None,
                    None,
                    ombre,
                    0.0,
                    Alignement::Gauche,
                    "Ici",
                )],
            );
            // Juste sous le fond, au milieu.
            image.pixel(52, 30 + 17 + 4)
        };
        assert_eq!(sous(false), BLANC);
        assert!(sous(true)[0] < 250, "{:?}", sous(true));
    }
}
