//! Ce que la lecture donne en lignes, remis en colonnes.
//!
//! Un moteur de texte lit une rangée de tableau d'un bout à l'autre : une seule barre
//! effacerait les colonnes. Et des barres à la longueur du texte disent encore l'ordre de
//! grandeur d'un montant : les cellules d'une même colonne prennent donc une longueur commune.
use crate::{LigneLue, RectPx};

/// Combien de cellules alignées font une colonne.
const REPETEES: usize = 3;

/// Les morceaux d'une ligne lue, coupée là où un blanc dépasse la hauteur de ses mots : une
/// espace en prend le tiers, une gouttière de tableau bien plus.
pub(super) fn segments(ligne: &LigneLue) -> Vec<[f32; 4]> {
    let mut mots: Vec<_> = ligne.mots.iter().map(|m| m.cadre).collect();
    if mots.iter().flatten().any(|v| !v.is_finite()) || mots.len() < 2 {
        return vec![ligne.cadre];
    }
    let mut hauteurs: Vec<_> = mots.iter().map(|m| m[3]).collect();
    hauteurs.sort_by(f32::total_cmp);
    let blanc = hauteurs[hauteurs.len() / 2] * 1.2;
    mots.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut segments: Vec<[f32; 4]> = vec![];
    for [x, y, l, h] in mots {
        match segments.last_mut() {
            Some(s) if x - (s[0] + s[2]) <= blanc => {
                let (droite, bas) = ((s[0] + s[2]).max(x + l), (s[1] + s[3]).max(y + h));
                s[1] = s[1].min(y);
                (s[2], s[3]) = (droite - s[0], bas - s[1]);
            }
            _ => segments.push([x, y, l, h]),
        }
    }
    segments
}

#[derive(Clone, Copy, PartialEq)]
enum Bord {
    Gauche,
    Droit,
}
fn abscisse(r: RectPx, b: Bord) -> u32 {
    match b {
        Bord::Gauche => r.x,
        Bord::Droit => r.x + r.largeur,
    }
}

/// Le groupe de chaque zone parmi celles qui partagent ce bord, à une demi-hauteur près.
fn aligner(zones: &[RectPx], bord: Bord) -> Vec<Vec<usize>> {
    let mut ordre: Vec<_> = (0..zones.len()).collect();
    ordre.sort_by_key(|&i| abscisse(zones[i], bord));
    let mut groupes: Vec<Vec<usize>> = vec![];
    for i in ordre {
        let x = abscisse(zones[i], bord);
        match groupes.last_mut() {
            Some(g) if x - abscisse(zones[g[0]], bord) <= zones[i].hauteur / 2 => g.push(i),
            _ => groupes.push(vec![i]),
        }
    }
    groupes.retain(|g| g.len() >= REPETEES);
    groupes
}

fn meme_rangee(a: RectPx, b: RectPx) -> bool {
    let centre = |r: RectPx| 2 * r.y + r.hauteur;
    centre(a).abs_diff(centre(b)) * 3 <= a.hauteur.min(b.hauteur) * 2
}

/// Dit quelles zones se répètent en colonne. Avec `harmoniser`, les cellules d'un tableau, où
/// deux colonnes au moins partagent leurs rangées, prennent la longueur de la plus longue ;
/// jamais au point de toucher leur voisine, un masque ou le bord.
pub(super) fn ranger(
    zones: &mut [RectPx],
    bornes: RectPx,
    masques: &[RectPx],
    harmoniser: bool,
) -> Vec<bool> {
    let mut groupes: Vec<_> = [Bord::Gauche, Bord::Droit]
        .into_iter()
        .flat_map(|b| aligner(zones, b).into_iter().map(move |g| (b, g)))
        .collect();
    let mut repetees = vec![false; zones.len()];
    for (_, g) in groupes.iter().filter(|(b, _)| *b == Bord::Gauche) {
        g.iter().for_each(|&i| repetees[i] = true);
    }
    // Des montants calés à droite se suivent parfois aussi à gauche, par hasard et à
    // quelques-uns : le groupe le plus nombreux dit l'alignement.
    groupes.sort_by_key(|(_, g)| std::cmp::Reverse(g.len()));
    let mut colonne = vec![None; zones.len()];
    for (c, (_, g)) in groupes.iter().enumerate() {
        for &i in g {
            colonne[i].get_or_insert(c);
        }
    }
    let origine = zones.to_vec();
    for (c, (bord, g)) in groupes.iter().enumerate() {
        let cellules: Vec<_> = g
            .iter()
            .copied()
            .filter(|&i| {
                colonne[i] == Some(c)
                    && (0..origine.len()).any(|j| {
                        colonne[j].is_some_and(|d| d != c) && meme_rangee(origine[i], origine[j])
                    })
            })
            .collect();
        if cellules.len() < REPETEES {
            continue;
        }
        cellules.iter().for_each(|&i| repetees[i] = true);
        if !harmoniser {
            continue;
        }
        let place = |i: usize| {
            let r = origine[i];
            let autour = origine
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, v)| v)
                .chain(masques)
                .filter(|v| v.y < r.y + r.hauteur && r.y < v.y.saturating_add(v.hauteur));
            let libre = match bord {
                Bord::Gauche => autour
                    .filter(|v| v.x > r.x)
                    .map(|v| v.x.saturating_sub(r.hauteur / 2))
                    .min()
                    .unwrap_or(u32::MAX)
                    .min(bornes.x + bornes.largeur)
                    .saturating_sub(r.x),
                Bord::Droit => (r.x + r.largeur).saturating_sub(
                    autour
                        .map(|v| v.x.saturating_add(v.largeur))
                        .filter(|x| *x < r.x + r.largeur)
                        .map(|x| x + r.hauteur / 2)
                        .max()
                        .unwrap_or(0)
                        .max(bornes.x),
                ),
            };
            libre.max(r.largeur)
        };
        let places: Vec<_> = cellules.iter().map(|&i| place(i)).collect();
        let commune = cellules
            .iter()
            .map(|&i| origine[i].largeur)
            .filter(|l| places.iter().filter(|p| *p >= l).count() * 2 > places.len())
            .max()
            .unwrap_or(0);
        for (&i, p) in cellules.iter().zip(places) {
            let r = &mut zones[i];
            let largeur = r.largeur.max(commune.min(p));
            if *bord == Bord::Droit {
                r.x -= largeur - r.largeur;
            }
            r.largeur = largeur;
        }
    }
    repetees
}
