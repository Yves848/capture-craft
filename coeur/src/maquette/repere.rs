//! Ce qui prouve qu'une zone est toujours au même endroit d'une nouvelle capture.
//!
//! Des pixels conformes ne suffisent pas : sur un fond uni, un bouton sorti du champ et un
//! bouton supprimé donnent la même image. Le contrôle cherche donc, autour de chaque retouche,
//! des détails de l'observation que la nouvelle capture doit montrer à la même place. Ils se
//! prennent au plus près, et de plus en plus loin tant qu'ils ne suffisent pas à reconnaître
//! l'endroit : une ligne de tableau ressemble à la suivante.
//!
//! Seuls comptent les détails de l'observation. Ce que la livraison ajoute autour, comme un
//! bouton posé dix pixels à côté, est un écart à montrer, pas une page différente.
use super::dessin::{Pixel, distance};
use crate::{ImageRvba, RectPx};

/// L'écart, en somme des trois canaux, qui fait un détail, et celui qu'une autre densité
/// peut donner au même pixel.
const CONTRASTE: u32 = 60;
/// Il en faut assez pour qu'un hasard ne passe pas pour un repère.
const DETAILS_MIN: usize = 24;
const DETAILS_MAX: usize = 200;
/// Un contexte qui se ressemble autant ailleurs dans la page ne situe pas la zone.
const SOSIE: f32 = 0.8;

#[derive(Clone, Copy)]
struct Detail {
    x: i32,
    y: i32,
    couleur: Pixel,
}

pub(super) struct Reperes<'a> {
    observee: &'a ImageRvba,
    details: Vec<Detail>,
}

fn lu(image: &ImageRvba, x: i32, y: i32) -> Option<Pixel> {
    (x >= 0 && y >= 0 && (x as u32) < image.largeur() && (y as u32) < image.hauteur())
        .then(|| image.pixel(x as u32, y as u32))
}

impl<'a> Reperes<'a> {
    /// Les coins de l'observation, là où la couleur change dans les deux sens : un trait
    /// horizontal ne dit rien d'un déplacement horizontal. `compte` écarte ce qui ne peut pas
    /// servir de preuve : les retouches elles-mêmes, les masques, les zones ignorées.
    pub(super) fn nouveau(observee: &'a ImageRvba, compte: impl Fn(u32, u32) -> bool) -> Self {
        let mut details = vec![];
        for y in 1..observee.hauteur().saturating_sub(1) {
            for x in 1..observee.largeur().saturating_sub(1) {
                let p = observee.pixel(x, y);
                let change = |u, v| distance(p, observee.pixel(u, v)) > CONTRASTE;
                if (change(x - 1, y) || change(x + 1, y))
                    && (change(x, y - 1) || change(x, y + 1))
                    && compte(x, y)
                {
                    details.push(Detail {
                        x: x as i32,
                        y: y as i32,
                        couleur: p,
                    });
                }
            }
        }
        Self { observee, details }
    }

    /// Ce qui empêche de situer `zone` dans `nouvelle`, décalée de `[dx, dy]` : `None` quand
    /// ses repères y sont. `jeu` est l'écart admis d'un pixel à l'autre, une fois l'image
    /// ramenée d'une autre densité.
    pub(super) fn doute(
        &self,
        zone: RectPx,
        nouvelle: &ImageRvba,
        [dx, dy]: [i32; 2],
        jeu: i32,
        visible: impl Fn(i32, i32) -> bool,
    ) -> Option<&'static str> {
        let (x0, y0) = (zone.x as i32, zone.y as i32);
        let (x1, y1) = (x0 + zone.largeur as i32, y0 + zone.hauteur as i32);
        let loin = self.observee.largeur().max(self.observee.hauteur()) as i32;
        let mut rayon = 24;
        loop {
            let proches: Vec<Detail> = self
                .details
                .iter()
                .filter(|d| {
                    (x0 - d.x).max(d.x - x1 + 1) <= rayon
                        && (y0 - d.y).max(d.y - y1 + 1) <= rayon
                        && visible(d.x + dx, d.y + dy)
                })
                .copied()
                .collect();
            let proches: Vec<Detail> = proches
                .iter()
                .step_by(proches.len().div_ceil(DETAILS_MAX).max(1))
                .copied()
                .collect();
            let dernier = rayon >= loin;
            if proches.len() >= DETAILS_MIN {
                let sosie = self.sosie(&proches);
                if sosie <= SOSIE || dernier {
                    if sosie >= 1. {
                        return Some("sans_repere");
                    }
                    let vus = part(&proches, nouvelle, [dx, dy], jeu, 0.).unwrap_or(0.);
                    // Le repère doit se ressembler plus qu'il ne ressemble à son sosie.
                    let seuil = f32::midpoint(1., sosie).max(0.6);
                    return (vus < seuil).then_some("contexte_different");
                }
            } else if dernier {
                return Some("sans_repere");
            }
            rayon *= 2;
        }
    }

    /// La plus grande ressemblance de ces détails avec un autre endroit de la même page,
    /// plus haut, plus bas ou de côté : là où un défilement les aurait menés.
    fn sosie(&self, details: &[Detail]) -> f32 {
        let (l, h) = (
            self.observee.largeur() as i32,
            self.observee.hauteur() as i32,
        );
        let mut mieux = 0f32;
        for (portee, axe) in [(h, [0, 1]), (l, [1, 0])] {
            for d in (4..portee).flat_map(|d| [d, -d]) {
                let decalage = [axe[0] * d, axe[1] * d];
                if let Some(n) = part(details, self.observee, decalage, 0, mieux) {
                    mieux = mieux.max(n);
                }
            }
        }
        mieux
    }
}

/// La part des détails que `image` montre, décalés. Un détail sorti de l'image ne compte pas,
/// tant qu'il en reste la moitié. `None` : moins que `utile`, sans finir le compte.
fn part(
    details: &[Detail],
    image: &ImageRvba,
    [dx, dy]: [i32; 2],
    jeu: i32,
    utile: f32,
) -> Option<f32> {
    let n = details.len();
    let (mut vus, mut dedans) = (0usize, 0usize);
    for (i, d) in details.iter().enumerate() {
        let (x, y) = (d.x + dx, d.y + dy);
        if lu(image, x, y).is_some() {
            dedans += 1;
            let trouve = (-jeu..=jeu).any(|v| {
                (-jeu..=jeu).any(|u| {
                    lu(image, x + u, y + v).is_some_and(|p| distance(p, d.couleur) <= CONTRASTE)
                })
            });
            vus += usize::from(trouve);
        }
        // Même si tout le reste se retrouvait, ce ne serait pas mieux.
        let reste = n - i - 1;
        if ((vus + reste) as f32) < utile * (dedans + reste) as f32 {
            return None;
        }
    }
    (dedans * 2 >= n && dedans > 0).then(|| vus as f32 / dedans as f32)
}
