//! La géométrie d'une flèche (issue #43, ADR 0034). Droite, elle va de `de` à `vers`.
//! Courbe, c'est une courbe de Bézier quadratique qui passe par `milieu` à mi-chemin : le
//! point que l'éditeur fait tirer, et que le document nomme. Sa pointe suit la tangente de
//! la courbe à son extrémité — sans quoi la flèche montrerait à côté de ce qu'elle désigne.
//!
//! Le rendu, la boîte et l'éditeur — qui touche la flèche et l'entoure — partagent ces
//! calculs : ils ne peuvent pas dire deux courbes différentes. Tout se calcule par les quatre
//! opérations et la racine carrée, que toutes les machines arrondissent au même bit : une
//! flèche courbe donne les mêmes octets sous macOS, Windows et Linux.

use serde::{Deserialize, Serialize};

use crate::Point;

/// Le dessin du fût et de ses pointes, indépendant de la courbure et du nombre de pointes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfilDeFleche {
    #[default]
    Classique,
    Effile,
    Ouvert,
}

impl ProfilDeFleche {
    pub(crate) fn est_classique(&self) -> bool {
        *self == Self::Classique
    }
}

/// La longueur de la pointe d'une flèche, et sa demi-largeur, en épaisseurs de trait.
pub(crate) const POINTE_LONGUEUR: f32 = 4.0;
pub(crate) const POINTE_DEMI_LARGEUR: f32 = 2.0;

/// Le nombre de segments qui suivent une courbe, pour la toucher et l'entourer d'une zone.
const SEGMENTS: u32 = 32;

/// Le point de contrôle de la courbe qui passe par `milieu` à mi-chemin : le point de
/// paramètre ½ vaut ¼ `de` + ½ c + ¼ `vers`, donc c = 2 `milieu` − (`de` + `vers`) / 2.
pub(crate) fn controle(de: Point, vers: Point, milieu: Point) -> Point {
    Point::new(
        2.0 * milieu.x - (de.x + vers.x) / 2.0,
        2.0 * milieu.y - (de.y + vers.y) / 2.0,
    )
}

/// La « floraison » de la courbe de `a` à `b`, de contrôle `c` : `floraison(t, t)` est son
/// point de paramètre `t`, et `floraison(s, t)` le point de contrôle du morceau de courbe
/// qui va de `s` à `t`.
pub(crate) fn floraison(a: Point, c: Point, b: Point, s: f32, t: f32) -> Point {
    let (u, v) = (1.0 - s, 1.0 - t);
    let (ka, kc, kb) = (u * v, u * t + s * v, s * t);
    Point::new(
        ka * a.x + kc * c.x + kb * b.x,
        ka * a.y + kc * c.y + kb * b.y,
    )
}

fn point(a: Point, c: Point, b: Point, t: f32) -> Point {
    floraison(a, c, b, t, t)
}

fn distance(p: Point, q: Point) -> f32 {
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    (dx * dx + dy * dy).sqrt()
}

/// Le tracé de la flèche, en segments : ses deux bouts si elle est droite, des points pris
/// le long de sa courbe sinon. De quoi la toucher, et dire si une zone l'entoure.
pub fn trace_de_fleche(de: Point, vers: Point, milieu: Option<Point>) -> Vec<Point> {
    match milieu {
        None => vec![de, vers],
        Some(m) => {
            let c = controle(de, vers, m);
            (0..=SEGMENTS)
                .map(|i| point(de, c, vers, i as f32 / SEGMENTS as f32))
                .collect()
        }
    }
}

/// Les points qui bornent la courbe : ses deux bouts, et ceux où elle tourne — le plus à
/// gauche, à droite, en haut, en bas — quand ils sont entre les deux. Leur englobant est
/// exactement celui de la courbe.
pub(crate) fn bornes(de: Point, vers: Point, milieu: Point) -> Vec<Point> {
    let c = controle(de, vers, milieu);
    let mut bornes = vec![de, vers];
    // Sur chaque axe, la dérivée s'annule en t = (a − k) / (a − 2k + b).
    for (a, k, b) in [(de.x, c.x, vers.x), (de.y, c.y, vers.y)] {
        let denominateur = a - 2.0 * k + b;
        if denominateur != 0.0 {
            let t = (a - k) / denominateur;
            if t > 0.0 && t < 1.0 {
                bornes.push(point(de, c, vers, t));
            }
        }
    }
    bornes
}

/// Une pointe : son sommet, au bout de la flèche, et les deux coins de sa base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pointe {
    pub sommet: Point,
    pub gauche: Point,
    pub droite: Point,
}

/// La direction, unitaire, dans laquelle la flèche arrive en `bout`, venue de `avant` — le
/// point de contrôle d'une courbe, l'autre bout d'une flèche droite. `secours` sert quand
/// `avant` est confondu avec le bout : une courbe dont le contrôle est sur son extrémité y
/// arrive dans la direction de la corde.
fn direction(bout: Point, avant: Point, secours: Point) -> Option<(f32, f32)> {
    for depuis in [avant, secours] {
        let longueur = distance(depuis, bout);
        if longueur > 0.0 && longueur.is_finite() {
            return Some((
                (bout.x - depuis.x) / longueur,
                (bout.y - depuis.y) / longueur,
            ));
        }
    }
    None
}

/// La forme d'une flèche courbe ou à double pointe : ses pointes, et le morceau de courbe
/// que suit son fût — `None` quand elle est trop courte pour en avoir un.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Forme {
    pub pointes: Vec<Pointe>,
    /// Les bouts du fût et son point de contrôle — sur la corde quand la flèche est droite.
    pub fut: Option<(Point, Point, Point)>,
}

/// La forme d'une flèche d'`epaisseur` donnée. La pointe d'un bout suit la tangente de la
/// courbe en ce bout. Les pointes se réduisent, comme celle d'une flèche simple, quand la
/// corde est plus courte qu'elles : une flèche ne dessine jamais au-delà de ses bouts.
///
/// Le fût d'une flèche droite s'arrête à la base de chaque pointe, comme celui d'une flèche
/// simple ; celui d'une courbe s'arrête à mi-pointe, sous elle, pour que sa fin, qui suit la
/// courbe, n'en déborde pas. Le rendu la dessine d'un seul tenant, sans recouvrement visible.
pub(crate) fn forme(
    de: Point,
    vers: Point,
    milieu: Option<Point>,
    double: bool,
    profil: ProfilDeFleche,
    epaisseur: f32,
) -> Option<Forme> {
    let corde = distance(de, vers);
    if corde.is_nan() || corde <= 0.0 {
        return None;
    }
    let bouts = if double { 2.0 } else { 1.0 };
    let reduction = (corde / (bouts * POINTE_LONGUEUR * epaisseur)).min(1.0);
    let longueur = POINTE_LONGUEUR * epaisseur * reduction;
    let demi = POINTE_DEMI_LARGEUR * epaisseur * reduction;
    let c = milieu.map(|m| controle(de, vers, m));
    let pointe = |sommet: Point, avant: Point, secours: Point| {
        let (ux, uy) = direction(sommet, avant, secours)?;
        let base = Point::new(sommet.x - ux * longueur, sommet.y - uy * longueur);
        Some(Pointe {
            sommet,
            gauche: Point::new(base.x - uy * demi, base.y + ux * demi),
            droite: Point::new(base.x + uy * demi, base.y - ux * demi),
        })
    };
    let mut pointes = vec![pointe(vers, c.unwrap_or(de), de)?];
    if double {
        pointes.push(pointe(de, c.unwrap_or(vers), vers)?);
    }
    // La pointe ouverte laisse voir le fût entre ses branches. Il se termine sous le
    // chevron, à un cinquième de la longueur de la pointe.
    let retrait = if profil == ProfilDeFleche::Ouvert {
        longueur * 0.2
    } else {
        longueur
    };
    let fut = if corde <= bouts * retrait || (reduction < 1.0 && profil != ProfilDeFleche::Ouvert) {
        None
    } else {
        match c {
            None => {
                let (ux, uy) = ((vers.x - de.x) / corde, (vers.y - de.y) / corde);
                let fin = Point::new(vers.x - ux * retrait, vers.y - uy * retrait);
                let debut = if double {
                    Point::new(de.x + ux * retrait, de.y + uy * retrait)
                } else {
                    de
                };
                let milieu_du_fut = Point::new((debut.x + fin.x) / 2.0, (debut.y + fin.y) / 2.0);
                Some((debut, milieu_du_fut, fin))
            }
            Some(c) => {
                let retrait = retrait / 2.0;
                let t1 = parametre_a_distance(de, c, vers, true, retrait);
                let t0 = if double {
                    parametre_a_distance(de, c, vers, false, retrait)
                } else {
                    Some(0.0)
                };
                match (t0, t1) {
                    (Some(t0), Some(t1)) if t0 < t1 => Some((
                        point(de, c, vers, t0),
                        floraison(de, c, vers, t0, t1),
                        point(de, c, vers, t1),
                    )),
                    _ => None,
                }
            }
        }
    };
    Some(Forme { pointes, fut })
}

/// Le contour du fût effilé. Ses bords suivent la normale à la tangente de la courbe.
pub(crate) fn fut_effile(a: Point, c: Point, b: Point, double: bool, epaisseur: f32) -> Vec<Point> {
    let mut gauche = Vec::new();
    let mut droite = Vec::new();
    for i in 0..=SEGMENTS {
        let t = i as f32 / SEGMENTS as f32;
        let centre = point(a, c, b, t);
        let dx = (1.0 - t) * (c.x - a.x) + t * (b.x - c.x);
        let dy = (1.0 - t) * (c.y - a.y) + t * (b.y - c.y);
        let longueur = (dx * dx + dy * dy).sqrt();
        let progression = if double { (2.0 * t - 1.0).abs() } else { t };
        let demi = epaisseur * (0.1 + 0.8 * progression);
        let (nx, ny) = if longueur > 0.0 {
            (-dy / longueur * demi, dx / longueur * demi)
        } else {
            (0.0, 0.0)
        };
        gauche.push(Point::new(centre.x + nx, centre.y + ny));
        droite.push(Point::new(centre.x - nx, centre.y - ny));
    }
    gauche.extend(droite.into_iter().rev());
    gauche
}

/// Le paramètre le plus proche d'un bout — `vers` si `depuis_vers`, `de` sinon — où la
/// courbe s'en éloigne d'au moins `distance_voulue`. `None` si elle n'en va jamais si loin.
/// La courbe se parcourt depuis ce bout par pas fixes, puis le passage se resserre par
/// dichotomie : la même suite d'opérations partout, donc le même résultat.
fn parametre_a_distance(
    de: Point,
    c: Point,
    vers: Point,
    depuis_vers: bool,
    distance_voulue: f32,
) -> Option<f32> {
    const PAS: u32 = 64;
    let origine = if depuis_vers { vers } else { de };
    let parametre = |k: f32| if depuis_vers { 1.0 - k } else { k };
    let loin = |k: f32| distance(origine, point(de, c, vers, parametre(k))) >= distance_voulue;
    let mut dedans = 0.0;
    let mut dehors = None;
    for i in 1..=PAS {
        let k = i as f32 / PAS as f32;
        if loin(k) {
            dehors = Some(k);
            break;
        }
        dedans = k;
    }
    let mut dehors = dehors?;
    for _ in 0..24 {
        let k = (dedans + dehors) / 2.0;
        if loin(k) {
            dehors = k;
        } else {
            dedans = k;
        }
    }
    Some(parametre(dehors))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ProfilDeFleche::Classique;

    fn p(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }

    fn proche(a: Point, b: Point) -> bool {
        distance(a, b) < 1e-3
    }

    #[test]
    fn la_courbe_passe_par_son_milieu_et_par_ses_bouts() {
        let (de, vers, milieu) = (p(0.0, 0.0), p(100.0, 0.0), p(50.0, -30.0));
        let c = controle(de, vers, milieu);
        assert!(proche(point(de, c, vers, 0.5), milieu));
        assert!(proche(point(de, c, vers, 0.0), de));
        assert!(proche(point(de, c, vers, 1.0), vers));
        let trace = trace_de_fleche(de, vers, Some(milieu));
        assert_eq!(trace.len(), SEGMENTS as usize + 1);
        assert!(trace.iter().any(|q| proche(*q, milieu)));
        assert_eq!(trace_de_fleche(de, vers, None), vec![de, vers]);
    }

    #[test]
    fn les_bornes_tiennent_le_sommet_de_la_courbe() {
        // Une courbe qui monte jusqu'à y = −30 en son milieu : ses bouts seuls ne le disent
        // pas.
        let bornes = bornes(p(0.0, 0.0), p(100.0, 0.0), p(50.0, -30.0));
        let haut = bornes.iter().map(|q| q.y).fold(f32::INFINITY, f32::min);
        assert!((haut + 30.0).abs() < 1e-3, "{haut}");
        // Et chaque point du tracé est dans leur englobant.
        let (x0, x1) = (
            bornes.iter().map(|q| q.x).fold(f32::INFINITY, f32::min),
            bornes.iter().map(|q| q.x).fold(f32::NEG_INFINITY, f32::max),
        );
        for q in trace_de_fleche(p(0.0, 0.0), p(100.0, 0.0), Some(p(50.0, -30.0))) {
            assert!(q.y >= haut - 1e-3 && q.x >= x0 - 1e-3 && q.x <= x1 + 1e-3);
        }
    }

    #[test]
    fn la_pointe_d_une_courbe_suit_sa_tangente() {
        // La courbe arrive en (100, 0) depuis son contrôle (50, −60) : par le haut, en
        // biais — pas dans l'axe de la corde, horizontale.
        let (de, vers, milieu) = (p(0.0, 0.0), p(100.0, 0.0), p(50.0, -30.0));
        let forme = forme(de, vers, Some(milieu), false, Classique, 2.0).unwrap();
        let [pointe] = forme.pointes.as_slice() else {
            panic!("une seule pointe");
        };
        assert_eq!(pointe.sommet, vers);
        let base = p(
            (pointe.gauche.x + pointe.droite.x) / 2.0,
            (pointe.gauche.y + pointe.droite.y) / 2.0,
        );
        // La base est en arrière du sommet, dans la direction du contrôle : (−50, −60).
        let (bx, by) = (base.x - vers.x, base.y - vers.y);
        let (cx, cy) = (-50.0, -60.0);
        let croise = bx * cy - by * cx;
        assert!(
            croise.abs() < 1e-2,
            "la base n'est pas sur la tangente : {base:?}"
        );
        assert!(
            bx * cx + by * cy > 0.0,
            "la pointe est retournée : {base:?}"
        );
        assert!((distance(base, vers) - POINTE_LONGUEUR * 2.0).abs() < 1e-3);
    }

    #[test]
    fn une_double_pointe_en_porte_une_a_chaque_bout() {
        let forme = forme(p(0.0, 0.0), p(100.0, 0.0), None, true, Classique, 2.0).unwrap();
        let sommets: Vec<Point> = forme.pointes.iter().map(|q| q.sommet).collect();
        assert_eq!(sommets, vec![p(100.0, 0.0), p(0.0, 0.0)]);
        // La pointe de `de` regarde vers la gauche : sa base est à droite de son sommet.
        assert!(forme.pointes[1].gauche.x > 0.0);
        // Le fût va d'une base à l'autre.
        let (debut, _, fin) = forme.fut.unwrap();
        assert!(
            proche(debut, p(8.0, 0.0)) && proche(fin, p(92.0, 0.0)),
            "{debut:?} {fin:?}"
        );
    }

    #[test]
    fn le_fut_d_une_courbe_s_arrete_sous_ses_pointes() {
        let (de, vers, milieu) = (p(0.0, 0.0), p(100.0, 0.0), p(50.0, -30.0));
        let forme = forme(de, vers, Some(milieu), true, Classique, 2.0).unwrap();
        let (debut, _, fin) = forme.fut.unwrap();
        let retrait = POINTE_LONGUEUR * 2.0 / 2.0;
        assert!((distance(fin, vers) - retrait).abs() < 1e-2, "{fin:?}");
        assert!((distance(debut, de) - retrait).abs() < 1e-2, "{debut:?}");
    }

    #[test]
    fn une_fleche_plus_courte_que_ses_pointes_n_a_pas_de_fut() {
        // Deux pointes de 8 pixels sur une corde de 10 : elles se réduisent, et se touchent.
        let forme = forme(p(0.0, 0.0), p(10.0, 0.0), None, true, Classique, 2.0).unwrap();
        assert!(forme.fut.is_none());
        let base = forme.pointes[0].gauche.x;
        assert!((base - 5.0).abs() < 1e-3, "{base}");
        let courbe = super::forme(
            p(0.0, 0.0),
            p(10.0, 0.0),
            Some(p(5.0, -3.0)),
            false,
            Classique,
            4.0,
        )
        .unwrap();
        assert!(courbe.fut.is_none());
    }

    #[test]
    fn un_controle_sur_le_bout_prend_la_direction_de_la_corde() {
        // Le milieu qui met le contrôle exactement en `vers` : (de + 3 vers) / 4.
        let (de, vers) = (p(0.0, 0.0), p(100.0, 0.0));
        let milieu = p(75.0, 0.0);
        assert_eq!(controle(de, vers, milieu), vers);
        let forme = forme(de, vers, Some(milieu), false, Classique, 2.0).unwrap();
        assert!(forme.pointes[0].gauche.x < 100.0);
    }
}
