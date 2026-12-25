//! Ce que la lecture donne en lignes, remis en colonnes.
//!
//! Un moteur de texte lit une rangée de tableau d'un bout à l'autre : une seule barre
//! effacerait les colonnes. Et des barres à la longueur du texte disent encore l'ordre de
//! grandeur d'un montant : les cellules d'une même colonne prennent donc une longueur commune.
use super::{Couleur, detection::distance};
use crate::{ImageRvba, LigneLue, RectPx};
use std::collections::BTreeMap;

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

/// Une zone de texte, telle qu'elle se voit : ce qui distingue un titre de sa colonne.
#[derive(Clone, Copy)]
pub(super) struct Aspect {
    pub chiffres: bool,
    fond: Couleur,
    encre: Couleur,
}
impl Aspect {
    /// `r` est en pixels de `image`.
    pub fn lire(image: &ImageRvba, r: RectPx, chiffres: bool) -> Self {
        let mut teintes = BTreeMap::<[u8; 3], (u32, Couleur)>::new();
        for y in r.y..(r.y + r.hauteur).min(image.hauteur()) {
            for x in r.x..(r.x + r.largeur).min(image.largeur()) {
                let [r, v, b, _] = image.pixel(x, y);
                let teinte = (0, Couleur::opaque(r, v, b));
                teintes.entry([r / 8, v / 8, b / 8]).or_insert(teinte).0 += 1;
            }
        }
        let vide = Couleur::opaque(0, 0, 0);
        let fond = (teintes.values().max_by_key(|t| t.0)).map_or(vide, |t| t.1);
        // Le cœur des lettres est ce qui s'éloigne le plus du fond ; leur bord s'y mêle.
        let encre = (teintes.values().map(|t| t.1))
            .max_by_key(|c| distance(*c, fond))
            .unwrap_or(fond);
        Self {
            chiffres,
            fond,
            encre,
        }
    }
    fn differe(&self, autre: &Self) -> bool {
        distance(self.fond, autre.fond) > 24 || distance(self.encre, autre.encre) > 90
    }
}

/// Les titres de colonnes : la première rangée d'un tableau, quand elle se distingue de celles
/// qu'elle coiffe. Ses mots n'ont pas les chiffres de leur colonne, ou ils ont une autre encre
/// ou un autre fond. Sans l'un de ces signes, la première rangée est une donnée comme les
/// autres : la garder visible la montrerait.
pub(super) fn titres(zones: &[RectPx], aspects: &[Aspect]) -> Vec<bool> {
    let mut titres = vec![false; zones.len()];
    let mut ordre: Vec<_> = (0..zones.len()).collect();
    ordre.sort_by_key(|&i| 2 * zones[i].y + zones[i].hauteur);
    let mut rangees: Vec<Vec<usize>> = vec![];
    for i in ordre {
        match rangees.last_mut() {
            Some(r) if meme_rangee(zones[r[0]], zones[i]) => r.push(i),
            _ => rangees.push(vec![i]),
        }
    }
    // La cellule d'une autre rangée au même bord, gauche ou droit.
    let sous = |i: usize, rangee: &[usize]| {
        let a = zones[i];
        rangee.iter().copied().find(|&j| {
            let b = zones[j];
            [Bord::Gauche, Bord::Droit]
                .iter()
                .any(|&c| abscisse(a, c).abs_diff(abscisse(b, c)) <= a.hauteur.min(b.hauteur) / 2)
        })
    };
    let alignees = |a: &[usize], b: &[usize]| a.iter().filter(|&&i| sous(i, b).is_some()).count();
    // Une rangée de menu peut s'intercaler : on saute celles qui n'ont pas ces colonnes, sans
    // aller chercher un autre tableau plus loin.
    let proche = |a: &[usize], b: &[usize]| {
        let (a, b) = (zones[a[0]], zones[b[0]]);
        a.y.abs_diff(b.y) <= 8 * a.hauteur.min(b.hauteur)
    };
    for (k, tete) in rangees.iter().enumerate() {
        if tete.len() < 2
            || (rangees[..k].iter().rev().take_while(|r| proche(r, tete)))
                .any(|r| alignees(r, tete) >= 2)
        {
            continue;
        }
        let mut corps: Vec<&Vec<usize>> = vec![];
        for r in &rangees[k + 1..] {
            let precedente = corps.last().copied().unwrap_or(tete);
            if !proche(precedente, r) {
                break;
            }
            if alignees(tete, r) >= 2 {
                corps.push(r);
            }
        }
        if corps.len() < 2 {
            continue;
        }
        let colonnes: Vec<_> = tete
            .iter()
            .map(|&i| {
                let cellules: Vec<_> = corps.iter().filter_map(|r| sous(i, r)).collect();
                (i, cellules)
            })
            .filter(|(_, cellules)| cellules.len() >= 2)
            .collect();
        let majorite = |n: usize, total: usize| n * 3 >= total * 2;
        let chiffrees = colonnes
            .iter()
            .any(|(_, c)| majorite(c.iter().filter(|&&j| aspects[j].chiffres).count(), c.len()));
        // Deux colonnes font aussi un formulaire, dont la première valeur est une donnée.
        let par_les_chiffres =
            colonnes.len() >= 3 && chiffrees && colonnes.iter().all(|(i, _)| !aspects[*i].chiffres);
        let par_l_aspect = !colonnes.is_empty()
            && colonnes.iter().all(|(i, c)| {
                let differents = c.iter().filter(|&&j| aspects[*i].differe(&aspects[j]));
                differents.count() == c.len()
            });
        if par_les_chiffres || par_l_aspect {
            colonnes.iter().for_each(|(i, _)| titres[*i] = true);
            // Au détail le plus fin, « Date limite » fait deux zones, dont une seule est au
            // bord de sa colonne.
            let mut suite = tete.clone();
            suite.sort_by_key(|&i| zones[i].x);
            for w in suite.windows(2) {
                let (a, b) = (zones[w[0]], zones[w[1]]);
                titres[w[1]] |= titres[w[0]] && b.x <= a.x + a.largeur + a.hauteur / 2;
            }
        }
    }
    titres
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
