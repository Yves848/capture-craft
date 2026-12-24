//! Le fond d'un composant, reconnu pour le repeindre : ni la page dans ses coins arrondis, ni
//! son bord, ni ce qu'il porte.
use super::dessin::{Pixel, distance, pixel};
use super::*;

/// L'écart de couleur, de 0 à 765, entre un pixel du fond et sa référence, prise plus loin sur
/// la rangée ou sur la précédente.
const NUANCE: u32 = 12;
/// Ce qu'un dégradé change d'un pixel au suivant. Le lissage d'une lettre en change davantage.
const PENTE: u32 = 4;
/// L'écart d'un pixel lissé au mélange exact de ses deux voisins.
const MELANGE: f32 = 24.;
/// Au-delà, ce n'est plus le même fond, même de proche en proche.
const DERIVE: u32 = 160;
/// L'écart entre un pixel de la page et le suivant.
const PAGE: u32 = 15;
/// Le lissage d'un bord ou d'une lettre tient en deux pixels.
const LISSAGE: u32 = 2;

/// Une grille de `l` sur `h`, parcourue de proche en proche.
pub(super) struct Grille {
    pub(super) l: usize,
    pub(super) h: usize,
}
impl Grille {
    pub(super) fn bord(&self) -> impl Iterator<Item = usize> + use<> {
        let (l, h) = (self.l, self.h);
        (0..l * h).filter(move |i| {
            let (x, y) = (i % l, i / l);
            x == 0 || y == 0 || x + 1 == l || y + 1 == h
        })
    }
    /// Ce qu'on atteint depuis `departs` par les cases que `passe` admet ; par les coins aussi
    /// avec `biais`.
    pub(super) fn atteindre(
        &self,
        departs: impl Iterator<Item = usize>,
        biais: bool,
        passe: impl Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut vus = vec![false; self.l * self.h];
        let mut pile: Vec<usize> = departs.filter(|i| passe(*i)).collect();
        let mut atteints = vec![];
        for i in &pile {
            vus[*i] = true
        }
        while let Some(i) = pile.pop() {
            atteints.push(i);
            let (x, y) = (i % self.l, i / self.l);
            for v in y.saturating_sub(1)..(y + 2).min(self.h) {
                for u in x.saturating_sub(1)..(x + 2).min(self.l) {
                    let j = v * self.l + u;
                    if (biais || u == x || v == y) && !vus[j] && passe(j) {
                        vus[j] = true;
                        pile.push(j)
                    }
                }
            }
        }
        atteints
    }
}

impl Scene {
    fn pixels(&self, z: RectPx) -> Resultat<Vec<Pixel>> {
        (z.y..z.y + z.hauteur)
            .flat_map(|y| (z.x..z.x + z.largeur).map(move |x| (x, y)))
            .map(|(x, y)| self.lire(x, y).ok_or(Refus::Protection))
            .collect()
    }

    /// Les pixels de la page qui restent dans `z`, aux coins d'un composant arrondi. Aucun
    /// quand la page y tient trop de place : la sélection n'entoure alors pas un composant.
    pub(super) fn coins(&self, z: RectPx) -> Resultat<Vec<bool>> {
        let g = Grille {
            l: z.largeur as usize,
            h: z.hauteur as usize,
        };
        let lus = self.pixels(z)?;
        let mut coins = vec![false; lus.len()];
        let mut n = 0;
        for (i, dx, dy) in [
            (0, -1, -1),
            (g.l - 1, 1, -1),
            ((g.h - 1) * g.l, -1, 1),
            (g.l * g.h - 1, 1, 1),
        ] {
            let (x, y) = (z.x + (i % g.l) as u32, z.y + (i / g.l) as u32);
            let dehors = x
                .checked_add_signed(dx)
                .zip(y.checked_add_signed(dy))
                .and_then(|(x, y)| self.lire(x, y));
            let Some(page) = dehors else { continue };
            for j in g.atteindre([i].into_iter(), false, |j| distance(lus[j], page) <= PAGE) {
                n += usize::from(!std::mem::replace(&mut coins[j], true))
            }
        }
        if n * 7 > lus.len() {
            coins.fill(false)
        }
        Ok(coins)
    }

    /// Le composant `z`, son fond peint de `couleur`. Le lissage des lettres et des bords passe
    /// d'un fond à l'autre dans la même proportion.
    pub(super) fn repeindre(&self, z: RectPx, couleur: Couleur) -> Resultat<Vec<Pixel>> {
        let g = Grille {
            l: z.largeur as usize,
            h: z.hauteur as usize,
        };
        let lus = self.pixels(z)?;
        let dominant = self.fond_dominant(z).ok_or(Refus::Fond)?;
        // Un dégradé se suit de proche en proche, d'un bout à l'autre d'une rangée puis d'une
        // rangée à la suivante, depuis celle où le fond dominant tient le plus de place. Une
        // lettre ne l'interrompt pas.
        let rangee = |y: usize| y * g.l..(y + 1) * g.l;
        let proches = |y: usize| {
            let v = lus[rangee(y)].iter();
            v.filter(|p| distance(**p, dominant) <= NUANCE).count()
        };
        let depart = (0..g.h).max_by_key(|y| proches(*y)).unwrap_or(0);
        let mut semblable = vec![false; lus.len()];
        let mut reference = vec![dominant; lus.len()];
        let mut suivre = |rangees: &mut dyn Iterator<Item = usize>| {
            let mut debut = dominant;
            for y in rangees {
                let (mut ici, mut premier) = (debut, None);
                for i in rangee(y) {
                    let p = lus[i];
                    if distance(p, ici) <= NUANCE && distance(p, dominant) <= DERIVE {
                        semblable[i] = true;
                        if i + 1 < (y + 1) * g.l && distance(p, lus[i + 1]) <= PENTE {
                            ici = p;
                            premier.get_or_insert(p);
                        }
                    }
                    reference[i] = ici
                }
                debut = premier.unwrap_or(debut);
            }
        };
        suivre(&mut (depart..g.h));
        suivre(&mut (0..depart).rev());
        let fond = Self::nappe(&g, &semblable);
        // Ce qu'on atteint du dehors sans traverser le fond n'en est pas : la page derrière un
        // bord. Le creux d'un « o », si.
        let mut enferme = vec![true; lus.len()];
        for i in g.atteindre(g.bord(), true, |i| !fond[i]) {
            enferme[i] = false
        }
        // Ce que le bouton porte de plus contrasté. Une lettre fine n'en montre que des parts.
        let encre = (0..lus.len())
            .filter(|i| enferme[*i])
            .map(|i| lus[i])
            .max_by_key(|p| distance(*p, dominant));
        let neuf = pixel(couleur);
        Ok((0..lus.len())
            .map(|i| {
                let p = lus[i];
                if fond[i] || enferme[i] && semblable[i] {
                    return neuf;
                }
                let ici = (z.x + (i % g.l) as u32, z.y + (i / g.l) as u32);
                let autour = |rayon: u32| {
                    let colonnes = ici.0.saturating_sub(rayon)..=ici.0 + rayon;
                    (ici.1.saturating_sub(rayon)..=ici.1 + rayon)
                        .flat_map(move |v| colonnes.clone().map(move |u| (u, v)))
                };
                let est_fond = |(u, v): (u32, u32)| {
                    let dedans = u >= z.x && v >= z.y && u < z.x + z.largeur && v < z.y + z.hauteur;
                    dedans && fond[(v - z.y) as usize * g.l + (u - z.x) as usize]
                };
                if !enferme[i] && !autour(LISSAGE).any(est_fond) {
                    return p;
                }
                // Un aplat a sa propre couleur : un bord de deux pixels, une icône. Un jambage
                // à demi couvert, large d'un pixel ou deux, n'en est pas un.
                let cote = if enferme[i] { 3 } else { 2 };
                let aplat = (0..cote * cote).any(|coin| {
                    (0..cote * cote).all(|n| {
                        let u = (ici.0 + n % cote).checked_sub(coin % cote);
                        let v = (ici.1 + n / cote).checked_sub(coin / cote);
                        u.zip(v).and_then(|(u, v)| self.lire(u, v)) == Some(p)
                    })
                });
                if aplat {
                    return p;
                }
                let voisin = autour(LISSAGE)
                    .filter_map(|(u, v)| self.lire(u, v))
                    .max_by_key(|q| distance(*q, reference[i]));
                encre
                    .filter(|_| enferme[i])
                    .into_iter()
                    .chain(voisin)
                    .find_map(|autre| relisser(p, reference[i], autre, neuf))
                    .unwrap_or(p)
            })
            .collect())
    }

    /// Le fond d'un seul tenant : la plus grande plage, ou celle qu'un bord enferme.
    fn nappe(g: &Grille, semblable: &[bool]) -> Vec<bool> {
        let mut reste = semblable.to_vec();
        let mut plages: Vec<(bool, Vec<usize>)> = vec![];
        for i in 0..reste.len() {
            if !reste[i] {
                continue;
            }
            let plage = g.atteindre([i].into_iter(), false, |j| reste[j]);
            let mut bord = false;
            for &j in &plage {
                reste[j] = false;
                let (x, y) = (j % g.l, j / g.l);
                bord |= x == 0 || y == 0 || x + 1 == g.l || y + 1 == g.h;
            }
            plages.push((bord, plage));
        }
        let grande = |touche: bool| {
            let v = plages.iter().filter(|p| p.0 == touche);
            v.map(|p| p.1.len()).max().unwrap_or(0)
        };
        let (dehors, dedans) = (grande(true), grande(false));
        let (touche, taille) = if dedans * 3 >= dehors {
            (false, dedans)
        } else {
            (true, dehors)
        };
        let mut fond = vec![false; semblable.len()];
        // Un bouton coupé en deux par un filet a deux plages.
        for (_, plage) in plages
            .iter()
            .filter(|p| p.0 == touche && p.1.len() * 10 >= taille)
        {
            plage.iter().for_each(|i| fond[*i] = true)
        }
        fond
    }
}

/// Un pixel à mi-chemin entre `ancien`, le fond, et `autre`, ce qui s'y pose, ramené sur le
/// `neuf`. `None` s'il n'est pas un mélange des deux.
fn relisser(p: Pixel, ancien: Pixel, autre: Pixel, neuf: Pixel) -> Option<Pixel> {
    let [a, b, c, d] = [ancien, autre, p, neuf].map(|q| [q[0], q[1], q[2]].map(f32::from));
    let vers: [f32; 3] = std::array::from_fn(|n| b[n] - a[n]);
    let norme: f32 = vers.iter().map(|v| v * v).sum();
    if norme < 1. {
        return None;
    }
    let part = (0..3).map(|n| (c[n] - a[n]) * vers[n]).sum::<f32>() / norme;
    let part = part.clamp(0., 1.);
    let ecart: f32 = (0..3).map(|n| (a[n] + part * vers[n] - c[n]).abs()).sum();
    let canal = |n: usize| (c[n] + (1. - part) * (d[n] - a[n])).round() as u8;
    (ecart <= MELANGE).then(|| [canal(0), canal(1), canal(2), 255])
}
