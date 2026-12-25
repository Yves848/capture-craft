//! La place d'un composant par rapport aux autres : l'aligner, et mesurer ce qui l'en sépare.
use super::*;

/// Amène `z` sur le bord ou le centre de `sur`. `part` vaut 0 pour la gauche ou le haut, 1
/// pour le milieu, 2 pour la droite ou le bas.
pub fn aligner(z: RectPx, sur: RectPx, vertical: bool, part: u32) -> RectPx {
    let place = |debut: u32, total: u32, taille: u32| {
        (i64::from(debut) + (i64::from(total) - i64::from(taille)) * i64::from(part) / 2).max(0)
            as u32
    };
    if vertical {
        RectPx {
            y: place(sur.y, sur.hauteur, z.hauteur),
            ..z
        }
    } else {
        RectPx {
            x: place(sur.x, sur.largeur, z.largeur),
            ..z
        }
    }
}

/// L'espace jusqu'au voisin le plus proche : de côté parmi ceux de la même rangée, en hauteur
/// parmi ceux de la même colonne.
pub fn ecarts(z: RectPx, voisins: impl IntoIterator<Item = RectPx>) -> [Option<u32>; 2] {
    let axes = |r: RectPx| [[r.x, r.x + r.largeur], [r.y, r.y + r.hauteur]];
    let ici = axes(z);
    let mut plus_pres = [None; 2];
    for r in voisins {
        let la = axes(r);
        // L'espace entre les deux, sur un axe ; `None` s'ils s'y recouvrent.
        let vide = |i: usize| {
            let [a, b] = [ici[i], la[i]];
            b[0].checked_sub(a[1]).or(a[0].checked_sub(b[1]))
        };
        for (i, place) in plus_pres.iter_mut().enumerate() {
            if vide(1 - i).is_none()
                && let Some(n) = vide(i)
            {
                *place = Some(place.map_or(n, |m: u32| m.min(n)))
            }
        }
    }
    plus_pres
}
