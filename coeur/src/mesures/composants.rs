use super::*;
use std::collections::BTreeMap;
/// Ce que l'encre d'une zone laisse estimer, sans lire un caractère.
#[derive(Clone, Debug)]
pub struct Typographie {
    /// Le cadre des lettres de chaque ligne. Un accent détaché n'en fait pas partie.
    pub lignes: Vec<RectPx>,
    /// Le corps, en pixels. Deux solutions quand toutes les lettres ont la même hauteur :
    /// capitales, ou minuscules sans hampe ni jambage. Aucune quand les lignes n'ont pas le
    /// même corps.
    pub tailles: Vec<f64>,
    /// D'une ligne de base à la suivante. `None` quand l'écart n'est pas régulier.
    pub interligne: Option<f64>,
    /// La première rangée sous les lettres de la première ligne, jambages exclus.
    pub base: u32,
    /// `None` quand les deux solutions de `tailles` ne donnent pas la même réponse.
    pub grasse: Option<bool>,
    pub monospace: Option<bool>,
}
/// Hauteurs des capitales et des minuscules sans hampe, rapportées au corps : la moyenne des
/// polices sans empattement courantes. De l'une à l'autre, l'estimation varie de 10 %.
const CAPITALE: f64 = 0.725;
const MINUSCULE: f64 = 0.54;
/// Épaisseur du trait rapportée au corps : 0,09 en normal, 0,15 en gras.
const GRAS: f64 = 0.118;
/// Une lettre, ou plusieurs qui se touchent.
#[derive(Clone, Copy)]
struct Signe {
    gauche: u32,
    haut: u32,
    droite: u32,
    bas: u32,
}
struct Ligne {
    signes: Vec<Signe>,
    base: u32,
}
/// La valeur la plus entourée, à `marge` près, et la plus grande à égalité.
fn courante(valeurs: &[u32], marge: u32) -> Option<u32> {
    let mut compte = vec![0u32; *valeurs.iter().max()? as usize + 1];
    for v in valeurs {
        compte[*v as usize] += 1;
    }
    (0..compte.len())
        .filter(|v| compte[*v] > 0)
        .max_by_key(|v| {
            let fin = (v + marge as usize + 1).min(compte.len());
            (
                compte[v.saturating_sub(marge as usize)..fin]
                    .iter()
                    .sum::<u32>(),
                *v,
            )
        })
        .map(|v| v as u32)
}
/// La moyenne des valeurs à `marge` de `v`.
fn autour(valeurs: &[u32], v: u32, marge: u32) -> f64 {
    let (n, somme) = valeurs
        .iter()
        .filter(|x| x.abs_diff(v) <= marge)
        .fold((0u32, 0u32), |(n, s), x| (n + 1, s + x));
    f64::from(somme) / f64::from(n.max(1))
}
/// Assez nombreuses parmi `total` pour ne pas être un signe isolé.
fn presentes(valeurs: &[u32], total: usize) -> bool {
    !valeurs.is_empty() && valeurs.len() * 8 >= total
}
/// Les signes que dessine `encre`, sans ceux trop petits pour être des lettres : points,
/// virgules et accents détachés.
fn signes(encre: &mut [bool], largeur: usize) -> Vec<Signe> {
    let hauteur = encre.len() / largeur;
    let mut trouves: Vec<Signe> = vec![];
    let mut pile = vec![];
    for i in 0..encre.len() {
        if !std::mem::take(&mut encre[i]) {
            continue;
        }
        let mut s = Signe {
            gauche: u32::MAX,
            haut: (i / largeur) as u32,
            droite: 0,
            bas: 0,
        };
        pile.push(i);
        while let Some(j) = pile.pop() {
            let (x, y) = (j % largeur, j / largeur);
            s.gauche = s.gauche.min(x as u32);
            s.droite = s.droite.max(x as u32 + 1);
            s.bas = s.bas.max(y as u32 + 1);
            for v in y.saturating_sub(1)..(y + 2).min(hauteur) {
                for u in x.saturating_sub(1)..(x + 2).min(largeur) {
                    if std::mem::take(&mut encre[v * largeur + u]) {
                        pile.push(v * largeur + u);
                    }
                }
            }
        }
        trouves.push(s);
    }
    let haute = trouves.iter().map(|s| s.bas - s.haut).max().unwrap_or(0);
    trouves.retain(|s| (s.bas - s.haut) * 5 >= haute * 2);
    trouves
}
/// Range les signes en lignes et pose la ligne de base de chacune.
fn lignes(mut signes: Vec<Signe>, mediane: u32, marge: u32) -> Vec<Ligne> {
    signes.sort_by_key(|s| s.haut);
    let mut rangs: Vec<(Vec<Signe>, u32)> = vec![];
    for s in signes {
        match rangs.last_mut() {
            Some((l, fond)) if s.haut < *fond => {
                *fond = (*fond).max(s.bas);
                l.push(s);
            }
            _ => rangs.push((vec![s], s.bas)),
        }
    }
    rangs
        .into_iter()
        .filter_map(|(signes, _)| {
            let bas: Vec<_> = signes.iter().map(|s| s.bas).collect();
            let mut base = courante(&bas, marge)?;
            // Les jambages peuvent être les plus nombreux : la base est alors le groupe
            // du dessus.
            let dessus: Vec<_> = bas
                .iter()
                .copied()
                .filter(|b| {
                    let d = base.saturating_sub(*b);
                    d * 2 > marge * 3 && d * 10 >= mediane && d * 2 <= mediane
                })
                .collect();
            if presentes(&dessus, bas.len()) {
                base = courante(&dessus, marge)?;
            }
            Some(Ligne { signes, base })
        })
        .collect()
}
impl Ligne {
    /// Ce que chaque signe monte au-dessus de la ligne de base.
    fn montees(&self) -> Vec<u32> {
        self.signes
            .iter()
            .filter_map(|s| self.base.checked_sub(s.haut).filter(|h| *h > 0))
            .collect()
    }
    fn a_un_jambage(&self, mediane: u32) -> bool {
        self.signes.iter().any(|s| {
            s.bas.saturating_sub(self.base) * 5 >= mediane
                && self.base.saturating_sub(s.haut) * 2 >= mediane
        })
    }
}
/// Le corps que donnent les hauteurs de lettres : voir [`Typographie::tailles`].
fn tailles(lignes: &[Ligne], mediane: u32, marge: u32) -> Vec<f64> {
    let par_ligne: Vec<_> = lignes
        .iter()
        .map(Ligne::montees)
        .filter(|m| m.len() >= 3)
        .filter_map(|m| courante(&m, marge))
        .collect();
    if let (Some(petite), Some(grande)) = (par_ligne.iter().min(), par_ligne.iter().max())
        && grande * 2 > petite * 3
    {
        return vec![];
    }
    let montees: Vec<_> = lignes.iter().flat_map(Ligne::montees).collect();
    let Some(m) = courante(&montees, marge) else {
        return vec![];
    };
    let entre = |x: f64| (1.18..=1.6).contains(&x);
    let choisir = |f: &dyn Fn(f64) -> f64| -> Vec<u32> {
        montees
            .iter()
            .copied()
            .filter(|x| entre(f(f64::from(*x) / f64::from(m))))
            .collect()
    };
    let (dessus, dessous) = (choisir(&|r| r), choisir(&|r| 1. / r));
    let hauteur = |v: u32| autour(&montees, v, marge);
    let deux = |capitale: u32, minuscule: u32| {
        vec![(hauteur(capitale) + hauteur(minuscule)) / (CAPITALE + MINUSCULE)]
    };
    if presentes(&dessous, montees.len())
        && let Some(x) = courante(&dessous, marge)
    {
        deux(m, x)
    } else if let Some(c) = courante(&dessus, marge) {
        deux(c, m)
    } else if lignes.iter().any(|l| l.a_un_jambage(mediane)) {
        vec![hauteur(m) / MINUSCULE]
    } else {
        vec![hauteur(m) / CAPITALE, hauteur(m) / MINUSCULE]
    }
}
/// L'épaisseur du trait en pixels : la médiane des passages d'encre d'une rangée, chaque pixel
/// lissé comptant pour sa part.
fn epaisseur(ecarts: &[u8], large: usize, franc: u8) -> f64 {
    let franc = f64::from(franc);
    let mut passages = vec![];
    for rangee in ecarts.chunks(large) {
        let mut somme = 0.;
        for e in rangee.iter().map(|e| f64::from(*e) / franc).chain([0.]) {
            if e > 0.08 {
                somme += e;
            } else if somme > 0.5 {
                passages.push(somme);
                somme = 0.;
            } else {
                somme = 0.;
            }
        }
    }
    passages.sort_by(f64::total_cmp);
    passages.get(passages.len() / 2).copied().unwrap_or(0.)
}
impl Typographie {
    /// Le corps, quand une seule solution tient.
    pub fn taille(&self) -> Option<f64> {
        match self.tailles[..] {
            [t] => Some(t),
            _ => None,
        }
    }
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
    /// La couleur la plus fréquente du contour de `r`. Le coin seul ne suffit pas : celui d'un
    /// bouton arrondi est lissé.
    fn fond(&self, r: RectPx) -> Option<Couleur> {
        let (droite, bas) = (r.x + r.largeur - 1, r.y + r.hauteur - 1);
        let rangees = (r.x..=droite).flat_map(|x| [[x, r.y], [x, bas]]);
        let colonnes = (r.y..=bas).flat_map(|y| [[r.x, y], [droite, y]]);
        let mut compte = BTreeMap::new();
        for p in rangees.chain(colonnes) {
            let c = self.pixel(p)?;
            compte.entry([c.r, c.v, c.b, c.a]).or_insert((0usize, c)).0 += 1;
        }
        compte.into_values().max_by_key(|(n, _)| *n).map(|(_, c)| c)
    }
    /// Le fond est la couleur la plus fréquente du contour. L'encre se lit par signes et non par bandes : un
    /// accent ou un jambage change la hauteur d'une bande, pas celle des autres lettres.
    pub fn typographie(&self, r: RectPx) -> Option<Typographie> {
        if !self.visible(r)
            || r.largeur < 6
            || r.hauteur < 4
            || u64::from(r.largeur) * u64::from(r.hauteur) > 4_000_000
        {
            return None;
        }
        let fond = self.fond(r)?;
        let large = r.largeur as usize;
        let mut ecarts = Vec::with_capacity(large * r.hauteur as usize);
        for y in r.y..r.y + r.hauteur {
            for x in r.x..r.x + r.largeur {
                ecarts.push(ecart(fond, self.pixel([x, y])?));
            }
        }
        let encre = ecarts.iter().filter(|e| **e > 42).count();
        let touche_le_bord = ecarts.iter().enumerate().any(|(i, e)| {
            let (x, y) = (i % large, i / large);
            *e > 42 && (x == 0 || y == 0 || x + 1 == large || (y + 1) * large == ecarts.len())
        });
        let franc = *ecarts.iter().max()?;
        if encre == 0 || touche_le_bord {
            return None;
        }
        let mut plein: Vec<_> = ecarts
            .iter()
            .map(|e| *e > 42 && u32::from(*e) * 5 >= u32::from(franc) * 2)
            .collect();
        let signes = signes(&mut plein, large);
        if signes.len() < 2 {
            return None;
        }
        let mut hauteurs: Vec<_> = signes.iter().map(|s| s.bas - s.haut).collect();
        hauteurs.sort_unstable();
        let mediane = hauteurs[hauteurs.len() / 2];
        let marge = ((mediane + 10) / 20).max(1);
        let lues = lignes(signes, mediane, marge);
        let cadres: Vec<_> = lues
            .iter()
            .map(|l| {
                let min = |f: fn(&Signe) -> u32| l.signes.iter().map(f).min().unwrap_or(0);
                let max = |f: fn(&Signe) -> u32| l.signes.iter().map(f).max().unwrap_or(0);
                let (x, y) = (min(|s| s.gauche), min(|s| s.haut));
                RectPx {
                    x: r.x + x,
                    y: r.y + y,
                    largeur: max(|s| s.droite) - x,
                    hauteur: max(|s| s.bas) - y,
                }
            })
            .collect();
        let premiere = *cadres.first()?;
        if premiere.hauteur < 3 || premiere.largeur < premiere.hauteur * 2 {
            return None;
        }
        let surface = cadres.iter().map(|l| l.largeur * l.hauteur).sum::<u32>();
        if !(0.04..=0.77).contains(&(encre as f64 / f64::from(surface))) {
            return None;
        }
        let tailles = tailles(&lues, mediane, marge);
        let trait_ = epaisseur(&ecarts, large, franc);
        let mut graisses = tailles.iter().map(|t| trait_ >= GRAS * t);
        let grasse = graisses.next().filter(|g| graisses.all(|a| a == *g));
        let haut = (premiere.y - r.y) as usize;
        let colonnes: Vec<_> = (0..large)
            .map(|x| (haut..haut + premiere.hauteur as usize).any(|y| ecarts[y * large + x] > 42))
            .collect();
        let debuts: Vec<_> = colonnes
            .windows(2)
            .enumerate()
            .filter_map(|(i, w)| (!w[0] && w[1]).then_some(i as u32))
            .collect();
        let monospace = (debuts.len() >= 5).then(|| {
            let pas = debuts[1] - debuts[0];
            debuts.windows(2).all(|p| (p[1] - p[0]).abs_diff(pas) <= 1)
        });
        let pas: Vec<_> = lues.windows(2).map(|l| l[1].base - l[0].base).collect();
        let regulier = pas
            .iter()
            .max()
            .zip(pas.iter().min())
            .is_some_and(|(grand, petit)| grand - petit <= (petit / 10).max(2));
        Some(Typographie {
            tailles,
            base: r.y + lues[0].base,
            interligne: regulier.then(|| f64::from(pas.iter().sum::<u32>()) / pas.len() as f64),
            grasse,
            monospace,
            lignes: cadres,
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
