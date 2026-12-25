//! Ce que désigne une annotation. Une flèche s'arrête souvent au bord de ce qu'elle montre, et
//! un encadrement en entoure plusieurs : la réduire à un point perd les deux.
use super::{cibles, dans, detection::part_commune};
use crate::{Annotation, Document, Point, RectPx};

/// Ce que visent les annotations d'un document, parmi des formes données.
pub struct Visees {
    pub formes: Vec<bool>,
    /// Combien d'annotations faites pour montrer ne désignent aucune de ces formes. L'auteur
    /// doit alors choisir lui-même ce qui reste visible.
    pub sans_forme: usize,
}

pub fn viser(doc: &Document, formes: &[RectPx]) -> Visees {
    let mut vues = Visees {
        // Un point posé dans une forme la vise, quelle que soit l'annotation.
        formes: formes
            .iter()
            .map(|f| cibles(doc).any(|p| dans(*f, p)))
            .collect(),
        sans_forme: 0,
    };
    for a in doc.pile_visible() {
        let trouvees = match a {
            Annotation::Rectangle { zone, .. }
            | Annotation::Ellipse { zone, .. }
            | Annotation::Projecteur { zone, .. } => {
                let borne = |v: f32| v.clamp(0., 1e6);
                let (x, y) = (borne(zone.x), borne(zone.y));
                dans_la_zone(
                    formes,
                    RectPx {
                        x: x as u32,
                        y: y as u32,
                        largeur: (borne(zone.x + zone.largeur) - x) as u32,
                        hauteur: (borne(zone.y + zone.hauteur) - y) as u32,
                    },
                )
            }
            Annotation::Loupe { zone, .. } => dans_la_zone(formes, *zone),
            Annotation::Fleche { vers: p, .. }
            | Annotation::Texte {
                pointe: Some(p), ..
            } => au_plus_pres(formes, *p, 0.),
            Annotation::Etape { centre, taille, .. } => au_plus_pres(formes, *centre, taille / 2.),
            _ => continue,
        };
        vues.sans_forme += usize::from(trouvees.is_empty());
        for i in trouvees {
            vues.formes[i] = true;
        }
    }
    vues
}

/// Celles que la zone recouvre au moins à moitié, ou qui la contiennent : ce qu'un bord frôle
/// n'est pas montré.
fn dans_la_zone(formes: &[RectPx], zone: RectPx) -> Vec<usize> {
    (0..formes.len())
        .filter(|&i| part_commune(formes[i], zone).max(part_commune(zone, formes[i])) >= 0.5)
        .collect()
}

/// Celles sous la pointe, ou la plus proche si elle est à moins de sa propre hauteur.
fn au_plus_pres(formes: &[RectPx], p: Point, rayon: f32) -> Vec<usize> {
    let sous: Vec<_> = (0..formes.len()).filter(|&i| dans(formes[i], p)).collect();
    if !sous.is_empty() {
        return sous;
    }
    let ecart = |r: RectPx| {
        let (x, y) = (r.x as f32, r.y as f32);
        let dx = p.x - p.x.clamp(x, x + r.largeur as f32);
        let dy = p.y - p.y.clamp(y, y + r.hauteur as f32);
        dx.hypot(dy) - rayon
    };
    (0..formes.len())
        .filter(|&i| ecart(formes[i]) <= (formes[i].hauteur as f32).clamp(12., 48.))
        .min_by(|&a, &b| ecart(formes[a]).total_cmp(&ecart(formes[b])))
        .into_iter()
        .collect()
}
