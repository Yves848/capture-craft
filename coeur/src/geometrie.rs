//! Les coordonnées d'un document : toujours des pixels de l'image d'origine, l'origine en
//! haut à gauche. Aucune densité d'écran n'entre ici — elle est l'affaire de la capture et
//! de l'affichage, pas du document.

use serde::{Deserialize, Serialize};

/// Un point, écrit `[x, y]` dans le document.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f32; 2]", into = "[f32; 2]")]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Point { x, y }
    }

    pub(crate) fn est_fini(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Le point tourné de `degres` autour de `centre`, dans le sens des aiguilles d'une
    /// montre à l'écran — l'axe des y y descend : la rotation des annotations (ADR 0040).
    pub fn tourne(self, centre: Point, degres: f32) -> Point {
        if degres == 0.0 {
            return self;
        }
        let (s, c) = degres.to_radians().sin_cos();
        let (dx, dy) = (self.x - centre.x, self.y - centre.y);
        Point::new(centre.x + dx * c - dy * s, centre.y + dx * s + dy * c)
    }
}

impl From<[f32; 2]> for Point {
    fn from([x, y]: [f32; 2]) -> Self {
        Point { x, y }
    }
}

impl From<Point> for [f32; 2] {
    fn from(p: Point) -> Self {
        [p.x, p.y]
    }
}

/// Un rectangle aux bords libres : celui des formes dessinées, dont le bord est lissé.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub largeur: f32,
    pub hauteur: f32,
}

impl Rect {
    pub fn centre(&self) -> Point {
        Point::new(self.x + self.largeur / 2.0, self.y + self.hauteur / 2.0)
    }

    /// Ses quatre coins, tournés de `degres` autour de son centre : haut gauche, haut droit,
    /// bas droit, bas gauche.
    pub fn coins_tournes(&self, degres: f32) -> [Point; 4] {
        let c = self.centre();
        [
            Point::new(self.x, self.y),
            Point::new(self.x + self.largeur, self.y),
            Point::new(self.x + self.largeur, self.y + self.hauteur),
            Point::new(self.x, self.y + self.hauteur),
        ]
        .map(|p| p.tourne(c, degres))
    }
}

/// Un rectangle de pixels entiers : celui des masques.
///
/// Un masque ne peut pas avoir de bord lissé : un pixel couvert à moitié garderait la moitié
/// de l'image d'origine. Le type l'interdit plutôt que de le laisser à la vigilance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RectPx {
    pub x: u32,
    pub y: u32,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Un point de la grille des pixels, écrit `[x, y]` : le coin commun à quatre pixels. Celui
/// des contours de masque, entier pour la même raison que [`RectPx`] — version 2 du format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "[u32; 2]", into = "[u32; 2]")]
pub struct PointPx {
    pub x: u32,
    pub y: u32,
}

impl PointPx {
    pub const fn new(x: u32, y: u32) -> Self {
        PointPx { x, y }
    }
}

impl From<[u32; 2]> for PointPx {
    fn from([x, y]: [u32; 2]) -> Self {
        PointPx { x, y }
    }
}

impl From<PointPx> for [u32; 2] {
    fn from(p: PointPx) -> Self {
        [p.x, p.y]
    }
}

impl RectPx {
    /// La partie du rectangle qui tient dans une image de cette taille, en bornes
    /// `(x0, y0, x1, y1)`, la seconde paire exclue. `None` si rien n'y tient.
    pub(crate) fn dans(self, largeur: u32, hauteur: u32) -> Option<(u32, u32, u32, u32)> {
        let x1 = self.x.saturating_add(self.largeur).min(largeur);
        let y1 = self.y.saturating_add(self.hauteur).min(hauteur);
        (self.x < x1 && self.y < y1).then_some((self.x, self.y, x1, y1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_partie_dans_l_image_est_bornee_a_l_image() {
        let zone = RectPx {
            x: 8,
            y: 6,
            largeur: 10,
            hauteur: 10,
        };
        assert_eq!(zone.dans(100, 100), Some((8, 6, 18, 16)));
        assert_eq!(zone.dans(12, 9), Some((8, 6, 12, 9)));
        assert_eq!(zone.dans(8, 100), None);
        assert_eq!(zone.dans(100, 6), None);
    }

    #[test]
    fn un_rectangle_vide_ou_demesure_ne_deborde_pas() {
        assert_eq!(
            RectPx {
                x: 1,
                y: 1,
                largeur: 0,
                hauteur: 5
            }
            .dans(10, 10),
            None
        );
        let enorme = RectPx {
            x: 4_000_000_000,
            y: 0,
            largeur: 4_000_000_000,
            hauteur: 1,
        };
        assert_eq!(
            enorme.dans(u32::MAX, 1),
            Some((4_000_000_000, 0, u32::MAX, 1))
        );
    }
}
