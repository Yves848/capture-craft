//! Les repères restent en pixels du fichier. Le zoom de la vue n'entre
//! jamais dans le calcul et le masque n'est pas une arête de l'objet.
mod composants;
mod controles;
mod couleurs;
use crate::{
    Annotation, Couleur, Document, ImageRvba, OrigineChargee, Point, RectPx, Trace,
    illustration::{self, contient, touche},
};
pub use composants::*;
pub use controles::*;
pub use couleurs::*;
use serde::{Deserialize, Serialize};
#[cfg(test)]
mod tests;
pub type Position = [u32; 2];
pub fn rectangle([x, y]: Position, [u, v]: Position) -> RectPx {
    RectPx {
        x: x.min(u),
        y: y.min(v),
        largeur: x.abs_diff(u).max(1),
        hauteur: y.abs_diff(v).max(1),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axe {
    Horizontal,
    Vertical,
    Libre,
    Zone,
    Angle,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cote {
    pub axe: Axe,
    pub a: Position,
    pub b: Position,
    /// Troisième point de l'angle, dont le sommet est A.
    pub c: Position,
    pub libelle: String,
    pub echelle: Option<f64>,
}
impl Cote {
    pub fn valide(&self, l: u32, h: u32) -> bool {
        self.libelle.chars().count() <= 96
            && !self.libelle.chars().any(char::is_control)
            && self.echelle.is_none_or(|k| (0.01..=100.).contains(&k))
            && [self.a, self.b, self.c]
                .iter()
                .all(|&[x, y]| x <= l && y <= h)
            && self.valeur().is_some()
    }
    pub fn valeur(&self) -> Option<f64> {
        let [x, y] = self.a;
        let [u, v] = self.b;
        let (dx, dy) = (u as f64 - x as f64, v as f64 - y as f64);
        let k = self.echelle.unwrap_or(1.);
        Some(match self.axe {
            Axe::Horizontal | Axe::Zone => dx.abs() / k,
            Axe::Vertical => dy.abs() / k,
            Axe::Libre => dx.hypot(dy) / k,
            Axe::Angle => {
                let (i, j) = (self.c[0] as f64 - x as f64, self.c[1] as f64 - y as f64);
                if self.a == self.b || self.a == self.c {
                    return None;
                }
                (dx * j - dy * i).abs().atan2(dx * i + dy * j).to_degrees()
            }
        })
    }
    /// La mesure et son unité, sans le libellé. Un tiret quand rien ne se mesure.
    pub fn mesure(&self) -> String {
        let Some(v) = self.valeur() else {
            return "—".into();
        };
        let u = if self.echelle.is_some() { "u" } else { "px" };
        match self.axe {
            Axe::Zone => format!(
                "{v:.2} × {:.2} {u}",
                self.a[1].abs_diff(self.b[1]) as f64 / self.echelle.unwrap_or(1.)
            ),
            Axe::Angle => format!("{v:.2}°"),
            _ => format!("{v:.2} {u}"),
        }
    }
    pub fn texte(&self) -> String {
        let mesure = self.mesure();
        if self.libelle.is_empty() || self.valeur().is_none() {
            mesure
        } else {
            format!("{} · {mesure}", self.libelle)
        }
    }
    pub fn lignes(&self) -> Vec<(Position, Position)> {
        let [x, y] = self.a;
        let [u, v] = self.b;
        match self.axe {
            Axe::Libre => vec![(self.a, self.b)],
            Axe::Angle => vec![(self.a, self.b), (self.a, self.c)],
            Axe::Zone => vec![
                (self.a, [u, y]),
                ([u, y], self.b),
                (self.b, [x, v]),
                ([x, v], self.a),
            ],
            Axe::Horizontal => vec![(self.a, [u, y])],
            Axe::Vertical => vec![(self.a, [x, v])],
        }
    }
    pub(crate) fn annotations(&self, z: RectPx) -> Vec<Annotation> {
        let couleur = Couleur::opaque(16, 103, 198);
        let mut objets = vec![];
        let p = |[x, y]: Position| Point::new(x as f32, y as f32);
        for (a, b) in self.lignes() {
            if a == b {
                continue;
            }
            let (de, vers) = (p(a), p(b));
            for (teinte, epaisseur) in [(Couleur::opaque(255, 255, 255), 4.), (couleur, 2.)] {
                let ligne = |de, vers| Annotation::Ligne {
                    de,
                    vers,
                    trace: Trace {
                        couleur: teinte,
                        epaisseur,
                    },
                    ombre: false,
                };
                objets.push(ligne(de, vers));
                let (x, y) = (vers.x - de.x, vers.y - de.y);
                let r = 5. / x.hypot(y);
                for q in [de, vers] {
                    objets.push(ligne(
                        Point::new(q.x - y * r, q.y + x * r),
                        Point::new(q.x + y * r, q.y - x * r),
                    ));
                }
            }
        }
        let texte = self.texte();
        let x = (self.a[0] as f32 + self.b[0] as f32) * 0.5;
        let y = (self.a[1].min(self.b[1])) as f32;
        let largeur = texte.chars().count() as f32 * 8.6;
        let gauche = z.x as f32 + 3.;
        let droite = ((z.x + z.largeur) as f32 - largeur - 4.).max(gauche);
        let haut = if y >= z.y as f32 + 27. {
            y - 24.
        } else {
            y + 6.
        };
        if !objets.is_empty() && contient(z, rectangle(self.a, self.b)) {
            objets.push(crate::comparaison::texte(
                (x - largeur / 2.).clamp(gauche, droite),
                haut,
                texte,
                14.,
                Couleur::opaque(255, 255, 255),
                Some(couleur),
            ));
        }
        objets
    }
}
pub struct Observation {
    image: ImageRvba,
    zone: RectPx,
    masques: Vec<RectPx>,
}
impl Observation {
    pub fn nouvelle(d: &Document, o: &OrigineChargee) -> Result<Self, crate::Erreur> {
        if d.illustration.as_ref().is_some_and(|i| !i.validee(d)) {
            return Err(crate::Erreur::DocumentInvalide(
                "illustration à vérifier".into(),
            ));
        }
        Ok(Self {
            image: illustration::image_protegee(d, o, true)?,
            zone: d.zone_gardee(),
            masques: illustration::masques(d).collect(),
        })
    }
    pub fn image(&self) -> &ImageRvba {
        &self.image
    }
    pub fn zone(&self) -> RectPx {
        self.zone
    }
    pub fn visible(&self, r: RectPx) -> bool {
        r.largeur > 0
            && r.hauteur > 0
            && contient(self.zone, r)
            && !self.masques.iter().any(|m| touche(*m, r))
    }
    pub fn pixel(&self, [x, y]: Position) -> Option<Couleur> {
        if !self.visible(RectPx {
            x,
            y,
            largeur: 1,
            hauteur: 1,
        }) {
            return None;
        }
        let [r, v, b, a] = self.image.pixel(x - self.zone.x, y - self.zone.y);
        (a != 0).then_some(Couleur { r, v, b, a })
    }
    /// Frontières de pixels sur une ligne ou une colonne. La traversée
    /// s'arrête sur tout trou, même si les deux côtés semblent identiques.
    fn bords(&self, p: Position, axe: usize, rayon: u32) -> Vec<u32> {
        let mut bords = vec![];
        let mut precedent = None;
        for i in p[axe].saturating_sub(rayon)..=p[axe].saturating_add(rayon) {
            let mut q = p;
            q[axe] = i;
            let v = self.pixel(q);
            if let (Some(a), Some(b)) = (precedent, v)
                && ecart(a, b) > 28
            {
                bords.push(i)
            }
            precedent = v;
        }
        bords
    }
    pub fn guides(&self, p: Position, axe: usize, rayon: u32) -> Vec<u32> {
        let v = self.bords(p, axe, 128);
        let mut candidats = v.clone();
        for paire in v.windows(2) {
            let [a, b] = [paire[0], paire[1]];
            let mut q = p;
            q[axe] = a;
            let mut t = p;
            t[axe] = b;
            if self.visible(rectangle(q, t)) {
                candidats.push(a + (b - a) / 2);
                candidats.push(b.saturating_add(b - a));
                candidats.push(a.saturating_sub(b - a));
            }
        }
        candidats.retain(|&x| {
            let mut q = p;
            q[axe] = x;
            x.abs_diff(p[axe]) <= rayon && self.pixel(q).is_some() && self.visible(rectangle(p, q))
        });
        candidats.sort_unstable();
        candidats.dedup();
        candidats.sort_by_key(|x| x.abs_diff(p[axe]));
        candidats
    }
}
