//! Ce que deviennent les formes d'une illustration quand la capture est reprise. Un état par
//! forme, et jamais de silence : une forme qu'on n'a pas cherchée ne passe pas pour perdue.
use super::{Lue, chercher, indice};
use crate::illustration::{self, contient, dans, masques, touche};
use crate::{Document, Point, RectPx};

/// Une recherche par le dessin parcourt toute l'image : au-delà, les formes suivantes sont
/// rendues [`Etat::NonCherchee`].
const RECHERCHES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Etat {
    EnPlace,
    Deplacee,
    /// Plusieurs places se valent, ou le libellé a changé : l'auteur choisit.
    Ambigue,
    Manquante,
    /// Un aplat, sans texte ni détail : rien ne permet de le reconnaître.
    SansIndice,
    /// Hors du cadre, sous un masque, ou après trop de recherches.
    NonCherchee,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FormeSuivie {
    pub id: u64,
    pub etat: Etat,
    /// Les places possibles de son centre, en pixels de la nouvelle capture entière.
    pub points: Vec<Point>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Suivi {
    pub formes: Vec<FormeSuivie>,
    /// Ce que la nouvelle capture montre et que l'ancienne n'avait pas.
    pub apparues: Vec<RectPx>,
}
impl Suivi {
    pub fn combien(&self, etat: Etat) -> usize {
        self.formes.iter().filter(|f| f.etat == etat).count()
    }
}

/// `a` et `b` portent leur illustration et leurs masques ; `avant` et `apres` sont leurs
/// rendus protégés, limités à la zone gardée.
pub fn suivre(a: &Document, avant: Lue<'_>, b: &Document, apres: Lue<'_>, k: f32) -> Suivi {
    let (Some(anciennes), Some(nouvelles)) = (&a.illustration, &b.illustration) else {
        return Suivi::default();
    };
    let (za, zb) = (a.zone_gardee(), b.zone_gardee());
    let mut recherches = 0;
    let mut suivi = Suivi::default();
    for objet in &anciennes.objets {
        let r = objet.cadre;
        let mut forme = FormeSuivie {
            id: objet.id,
            etat: Etat::NonCherchee,
            points: vec![],
        };
        if contient(za, r) && !masques(a).any(|m| touche(m, r)) && recherches < RECHERCHES {
            let p = dans_la_zone(centre(r), za);
            let (libelle, choix) = chercher(p, avant, apres, k);
            // Le dessin ne se cherche qu'à défaut d'un libellé retrouvé.
            recherches += usize::from(choix.iter().all(|c| c.renomme));
            let attendu = Point::new(p.x * k, p.y * k);
            let ici = |q: Point| (q.x - attendu.x).hypot(q.y - attendu.y) <= 4. * k.max(1.);
            forme.etat = match &choix[..] {
                [] if libelle.is_none() && indice(p, avant.0, k).is_none() => Etat::SansIndice,
                [] => Etat::Manquante,
                [c] if c.renomme => Etat::Ambigue,
                [c] if ici(c.point) => Etat::EnPlace,
                [_] => Etat::Deplacee,
                // Un double qui existait déjà ne rend pas douteuse une forme restée en place.
                c if c.iter().any(|c| !c.renomme && ici(c.point))
                    && c.len() <= chercher(p, avant, avant, 1.).1.len() =>
                {
                    Etat::EnPlace
                }
                _ => Etat::Ambigue,
            };
            forme.points = choix
                .iter()
                .map(|c| Point::new(c.point.x + zb.x as f32, c.point.y + zb.y as f32))
                .filter(|p| !masques(b).any(|m| dans(m, *p)))
                .take(4)
                .collect();
            if forme.points.is_empty() && !choix.is_empty() {
                forme.etat = Etat::NonCherchee;
            }
        }
        suivi.formes.push(forme);
    }

    // Les places que les anciennes formes tiennent, ou pourraient tenir.
    let mut connues: Vec<_> = nouvelles.objets.iter().map(|o| o.cadre).collect();
    for (f, o) in suivi.formes.iter().zip(&nouvelles.objets) {
        connues.extend(f.points.iter().map(|p| RectPx {
            x: (p.x - o.cadre.largeur as f32 / 2.).max(0.) as u32,
            y: (p.y - o.cadre.hauteur as f32 / 2.).max(0.) as u32,
            ..o.cadre
        }));
    }
    let mut recherches = 0;
    for o in illustration::propositions(b, apres.0, apres.1, &nouvelles.style) {
        if recherches >= RECHERCHES || connues.iter().any(|c| touche(*c, o.cadre)) {
            continue;
        }
        recherches += 1;
        // Ce qui se retrouve dans l'ancienne capture n'est pas apparu : l'auteur ne l'avait
        // pas simplifié, ou l'écran a défilé.
        let p = dans_la_zone(centre(o.cadre), zb);
        let (libelle, choix) = chercher(p, apres, avant, 1. / k);
        let reconnaissable = libelle.is_some() || indice(p, apres.0, 1. / k).is_some();
        if reconnaissable && choix.iter().all(|c| c.renomme) {
            suivi.apparues.push(o.cadre);
        }
    }
    suivi
}

fn centre(r: RectPx) -> Point {
    Point::new(
        r.x as f32 + r.largeur as f32 / 2.,
        r.y as f32 + r.hauteur as f32 / 2.,
    )
}
fn dans_la_zone(p: Point, z: RectPx) -> Point {
    Point::new(p.x - z.x as f32, p.y - z.y as f32)
}
