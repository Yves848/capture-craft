use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub struct Typographie {
    pub lignes: Vec<RectPx>,
    pub taille: f64,
    pub interligne: Option<f64>,
    pub base: u32,
    pub grasse: bool,
    pub monospace: Option<bool>,
}
pub fn frequent(valeurs: impl IntoIterator<Item = u32>) -> Option<u32> {
    let mut compte = BTreeMap::new();
    for x in valeurs {
        *compte.entry(x).or_insert(0usize) += 1;
    }
    let max = compte.values().copied().max()?;
    let mut gagnants = compte.into_iter().filter(|(_, n)| *n == max);
    let premier = gagnants.next()?.0;
    (max >= 2 && gagnants.next().is_none()).then_some(premier)
}
impl Observation {
    /// On ne conserve que les bandes d'encre. Les pixels de fond sont
    /// déterminés sur le bord, sans lecture des caractères.
    pub fn typographie(&self, r: RectPx) -> Option<Typographie> {
        if !self.visible(r)
            || r.largeur < 6
            || r.hauteur < 4
            || u64::from(r.largeur) * u64::from(r.hauteur) > 4_000_000
        {
            return None;
        }
        let fond = self.pixel([r.x, r.y])?;
        let mut lignes: Vec<RectPx> = vec![];
        let mut colonnes = vec![0; r.largeur as usize];
        let mut encre = 0;
        for y in r.y..r.y + r.hauteur {
            let mut gauche = u32::MAX;
            let mut droite = 0;
            for x in r.x..r.x + r.largeur {
                if ecart(fond, self.pixel([x, y])?) > 42 {
                    encre += 1;
                    gauche = gauche.min(x);
                    droite = x + 1;
                    if lignes.len() < 2 {
                        colonnes[(x - r.x) as usize] += 1;
                    }
                }
            }
            if gauche >= droite {
                continue;
            }
            if let Some(l) = lignes.last_mut()
                && l.y + l.hauteur + 1 >= y
            {
                let fin = (l.x + l.largeur).max(droite);
                l.x = l.x.min(gauche);
                l.largeur = fin - l.x;
                l.hauteur = y + 1 - l.y;
            } else {
                lignes.push(RectPx {
                    x: gauche,
                    y,
                    largeur: droite - gauche,
                    hauteur: 1,
                });
            }
        }
        let premiere = *lignes.first()?;
        if premiere.hauteur < 3
            || premiere.largeur < premiere.hauteur * 2
            || lignes.iter().any(|l| {
                l.x <= r.x
                    || l.x + l.largeur >= r.x + r.largeur
                    || l.y <= r.y
                    || l.y + l.hauteur >= r.y + r.hauteur
            })
        {
            return None;
        }
        let surface = lignes.iter().map(|l| l.largeur * l.hauteur).sum::<u32>();
        let densite = f64::from(encre) / f64::from(surface);
        if !(0.04..=0.77).contains(&densite) {
            return None;
        }
        let debuts: Vec<_> = colonnes
            .windows(2)
            .enumerate()
            .filter_map(|(i, w)| (w[0] == 0 && w[1] != 0).then_some(i as u32))
            .collect();
        let monospace = (debuts.len() >= 5).then(|| {
            let pas = debuts[1] - debuts[0];
            debuts.windows(2).all(|p| (p[1] - p[0]).abs_diff(pas) <= 1)
        });
        let interligne = (lignes.len() > 1)
            .then(|| (lignes.last().unwrap().y - premiere.y) as f64 / (lignes.len() - 1) as f64);
        Some(Typographie {
            taille: premiere.hauteur as f64 / 0.75,
            base: premiere.y + premiere.hauteur,
            interligne,
            grasse: densite >= 0.41,
            monospace,
            lignes,
        })
    }
    pub fn rayon(&self, r: RectPx) -> Option<f64> {
        if !self.visible(r) || r.largeur < 5 || r.hauteur < 5 {
            return None;
        }
        let (x, y) = (r.x, r.y);
        let (w, h) = (r.largeur, r.hauteur);
        let reference = self.pixel([x + w / 2, y])?;
        let mut distances = vec![];
        for (u, pas) in [(x, 1i64), (x + w - 1, -1)] {
            for j in [y, y + h - 1] {
                let n = (0..=w.min(h) / 2).find(|i| {
                    self.pixel([(i64::from(u) + pas * i64::from(*i)) as u32, j])
                        .is_some_and(|c| ecart(reference, c) < 22)
                })?;
                distances.push(n);
            }
        }
        distances.sort_unstable();
        if distances[3] - distances[0] > 2 {
            return None;
        }
        let d = (distances[1] + distances[2]) as f64 / 2.;
        Some(if d == 0. {
            0.
        } else {
            (d + 0.5 + (d + 0.25).sqrt()).min(w.min(h) as f64 / 2.)
        })
    }
}
