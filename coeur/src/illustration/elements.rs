//! Boutons, icônes et images, d'après leur seule silhouette sur leur fond.
//!
//! Le papier se lit dans l'image analysée, jamais dans la palette du style : celle-ci dit de
//! quelle couleur dessiner, et un écran sombre comparé à un papier clair n'a plus que de
//! l'encre. Une carte, une barre latérale ou un encadré sont des fonds eux aussi : on regarde
//! ce qu'ils portent, avec leur propre couleur pour papier.
use super::{Couleur, Role, Style, detection::distance};
use crate::{ImageRvba, RectPx};
use std::collections::{BTreeMap, VecDeque};

/// Au-delà, une carte dans une carte dans une carte n'apprend plus rien.
const PROFONDEUR: u8 = 4;
const AU_PLUS: usize = 2048;

/// Combien de pixels font un point. macOS compte 72 ppp par écran simple, Windows et Linux
/// 96 : 144 ppp se lit donc 2×, l'écran Rétina, et non 1,5×. Sans densité écrite, l'image
/// passe pour 1×.
fn echelle(image: &ImageRvba) -> f64 {
    let ppp = image.densite().map_or(96., |d| d.ppp());
    if (ppp - 144.).abs() < 1. {
        2.
    } else {
        (ppp / 96.).clamp(1., 4.)
    }
}

/// Le côté d'une case, en pixels. Il suit la densité : le même écran donne les mêmes cases à
/// 1× et à 2×, donc les mêmes éléments.
pub(super) fn pas(image: &ImageRvba) -> u32 {
    let plus_grand = image.largeur().max(image.hauteur());
    ((4. * echelle(image)).round() as u32).max(plus_grand / 640)
}

struct Grille<'a> {
    image: &'a ImageRvba,
    pas: u32,
    seuil: u16,
    minimum: usize,
}
/// Des cases de la grille : un rectangle, et celles qui en font partie.
#[derive(Clone)]
struct Surface {
    x: u32,
    y: u32,
    l: u32,
    h: u32,
    dedans: Vec<bool>,
}

/// Un élément trouvé, en pixels depuis le coin de l'image.
pub(super) struct Element {
    pub cadre: RectPx,
    pub role: Role,
    /// Un aplat d'une autre couleur que son fond, ou un cadre vide : le dessin d'un bouton,
    /// que des lettres ne donnent pas.
    pub plaque: bool,
}

/// Les éléments de `image` hors des `masques`, donnés comme elle en pixels depuis son coin.
pub(super) fn reperer(image: &ImageRvba, masques: &[RectPx], style: &Style) -> Vec<Element> {
    let pas = pas(image);
    let g = Grille {
        image,
        pas,
        seuil: u16::from(4 - style.detail) * 30,
        minimum: usize::from(4 - style.detail),
    };
    let (l, h) = (image.largeur().div_ceil(pas), image.hauteur().div_ceil(pas));
    let case = |x, y| RectPx {
        x: x * pas,
        y: y * pas,
        largeur: pas,
        hauteur: pas,
    };
    let page = Surface {
        x: 0,
        y: 0,
        l,
        h,
        dedans: (0..l * h)
            .map(|i| {
                !masques
                    .iter()
                    .any(|m| super::touche(*m, case(i % l, i / l)))
            })
            .collect(),
    };
    let mut trouves = vec![];
    g.relever(&page, None, &mut trouves);
    trouves
}

impl Grille<'_> {
    /// Neuf pixels de la case, sans les transparents.
    fn pixels(&self, x: u32, y: u32) -> impl Iterator<Item = Couleur> + '_ {
        let bords = [0, self.pas / 2, self.pas - 1];
        bords
            .into_iter()
            .flat_map(move |dy| bords.map(|dx| (dx, dy)))
            .filter_map(move |(dx, dy)| {
                let [r, v, b, a] = self.image.pixel(
                    (x * self.pas + dx).min(self.image.largeur() - 1),
                    (y * self.pas + dy).min(self.image.hauteur() - 1),
                );
                (a != 0).then_some(Couleur::opaque(r, v, b))
            })
    }

    /// La couleur la plus fréquente, et si elle fait au moins les deux tiers de la surface :
    /// une carte y tient, une photo ou une vignette d'écran non.
    fn papier(&self, s: &Surface) -> Option<(Couleur, bool)> {
        let mut comptes = BTreeMap::<[u8; 3], [u32; 4]>::new();
        let centre = |(x, y)| self.pixels(x, y).nth(4);
        for c in s.cases().filter_map(centre) {
            let e = comptes.entry([c.r / 16, c.v / 16, c.b / 16]).or_default();
            for (total, n) in e.iter_mut().zip([1, c.r, c.v, c.b]) {
                *total += u32::from(n);
            }
        }
        let [n, r, v, b] = *comptes.values().max_by_key(|e| e[0])?;
        let papier = Couleur::opaque((r / n) as u8, (v / n) as u8, (b / n) as u8);
        let (mut unies, mut toutes) = (0, 0);
        for c in s.cases().filter_map(centre) {
            toutes += 1;
            unies += u32::from(distance(c, papier) <= self.seuil);
        }
        Some((papier, unies * 3 >= toutes * 2))
    }

    /// `profondeur` : combien de fonds portent déjà celui-ci, `None` pour la page.
    fn relever(&self, s: &Surface, profondeur: Option<u8>, trouves: &mut Vec<Element>) {
        let Some((papier, _)) = self.papier(s) else {
            return;
        };
        // Dans le noir, un bouton se détache de son fond par moitié moins d'écart qu'en clair.
        let sombre = [papier.r, papier.v, papier.b].iter().all(|c| *c < 80);
        let seuil = if sombre { self.seuil / 2 } else { self.seuil };
        let mut encre = vec![false; s.dedans.len()];
        let mut net = encre.clone();
        for (x, y) in s.cases() {
            let plus_loin = |seuil| {
                self.pixels(x, y)
                    .filter(|c| distance(*c, papier) > seuil)
                    .count()
                    >= self.minimum
            };
            encre[s.rang(x, y)] = plus_loin(seuil);
            net[s.rang(x, y)] = plus_loin(self.seuil);
        }
        let mut pris = vec![false; encre.len()];
        for c in composantes(&encre, s) {
            if trouves.len() >= AU_PLUS {
                return;
            }
            // Ce que porte un bouton, ou un fond déjà regardé, n'est pas un élément de plus.
            if pris[s.rang(c.x, c.y + c.premiere_ligne())] {
                continue;
            }
            // Le trait qui borde un fond en fait partie.
            if profondeur.is_some()
                && c.x <= s.x + 1
                && c.y <= s.y + 1
                && c.x + c.l + 1 >= s.x + s.l
                && c.y + c.h + 1 >= s.y + s.h
            {
                continue;
            }
            // L'arrondi d'une carte laisse voir la page dans ses coins.
            let bout = |x, l, sx, sl| x == sx || x + l == sx + sl;
            if profondeur.is_some()
                && c.l.max(c.h) <= 4
                && bout(c.x, c.l, s.x, s.l)
                && bout(c.y, c.h, s.y, s.h)
            {
                continue;
            }
            // Une poussière, ou un filet de séparation.
            let (fin, long) = (c.l.min(c.h), c.l.max(c.h));
            if fin < 2 || (fin == 2 && long > 16) || c.cases().count() < 3 {
                continue;
            }
            // Au bord de son fond, ce qui n'en diffère qu'à peine est la suite de son dégradé.
            let au_bord =
                c.x == s.x || c.y == s.y || c.x + c.l == s.x + s.l || c.y + c.h == s.y + s.h;
            if au_bord && !c.cases().any(|(x, y)| net[s.rang(x, y)]) {
                continue;
            }
            let mut bloc = c.sans_trou();
            let role = if c.h <= 11 && c.l > c.h * 2 {
                Role::Bouton
            } else if c.h <= 10 && c.l <= 10 {
                Role::Icone
            } else {
                Role::Image
            };
            // Plus grand que tout bouton : 80 points de haut, ou 400 de large.
            let mut porte = false;
            if role != Role::Icone && (c.h > 20 || c.l > 100) {
                let nappe = c.l * self.pas > self.image.largeur() * 3 / 4
                    && c.h * self.pas > self.image.hauteur() / 3;
                let creux = c.cases().count() * 3 < bloc.cases().count();
                let uni = |s: &Surface| self.papier(s).is_some_and(|p| p.1);
                let mut fond = creux || uni(&bloc);
                if nappe && !fond {
                    // La page autour d'une fenêtre : elle ne prend pas ce qu'elle entoure.
                    fond = uni(&c);
                    bloc = c.clone();
                }
                let (suivante, avant) = (profondeur.map_or(0, |p| p + 1), trouves.len());
                if fond && suivante < PROFONDEUR {
                    self.relever(&bloc, Some(suivante), trouves);
                }
                porte = trouves.len() > avant || nappe;
            }
            for (x, y) in bloc.cases() {
                pris[s.rang(x, y)] = true;
            }
            if porte {
                continue;
            }
            let plaque = c.cases().count() * 2 < bloc.cases().count()
                || (self.papier(&c)).is_some_and(|(f, uni)| uni && distance(f, papier) > seuil);
            let (x, y) = (c.x * self.pas, c.y * self.pas);
            trouves.push(Element {
                cadre: RectPx {
                    x,
                    y,
                    largeur: (c.l * self.pas).min(self.image.largeur() - x),
                    hauteur: (c.h * self.pas).min(self.image.hauteur() - y),
                },
                role,
                plaque,
            });
        }
    }
}

impl Surface {
    fn rang(&self, x: u32, y: u32) -> usize {
        ((y - self.y) * self.l + x - self.x) as usize
    }
    fn cases(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (0..self.l * self.h)
            .filter(|i| self.dedans[*i as usize])
            .map(|i| (self.x + i % self.l, self.y + i / self.l))
    }
    /// La première ligne dont la case de gauche est pleine.
    fn premiere_ligne(&self) -> u32 {
        (0..self.h)
            .find(|y| self.dedans[(y * self.l) as usize])
            .unwrap_or(0)
    }
    /// La même surface avec ce qu'elle entoure : tout ce que le dehors n'atteint pas.
    fn sans_trou(&self) -> Self {
        let mut dehors = vec![false; self.dedans.len()];
        let bord = (0..self.l * self.h).filter(|i| {
            let (x, y) = (i % self.l, i / self.l);
            x == 0 || y == 0 || x + 1 == self.l || y + 1 == self.h
        });
        let mut file: VecDeque<u32> = bord.filter(|i| !self.dedans[*i as usize]).collect();
        while let Some(i) = file.pop_front() {
            if std::mem::replace(&mut dehors[i as usize], true) {
                continue;
            }
            file.extend(voisines(i, self.l, self.h).filter(|j| !self.dedans[*j as usize]));
        }
        Self {
            dedans: dehors.into_iter().map(|d| !d).collect(),
            ..*self
        }
    }
}

fn voisines(i: u32, l: u32, h: u32) -> impl Iterator<Item = u32> {
    let (x, y) = (i % l, i / l);
    [
        (x > 0).then(|| i - 1),
        (x + 1 < l).then(|| i + 1),
        (y > 0).then(|| i - l),
        (y + 1 < h).then(|| i + l),
    ]
    .into_iter()
    .flatten()
}

/// Les cases qui touchent celle-ci, par un côté ou par un coin.
fn alentour(i: u32, l: u32, h: u32) -> impl Iterator<Item = u32> {
    let (x, y) = (i % l, i / l);
    (y.saturating_sub(1)..(y + 2).min(h))
        .flat_map(move |v| (x.saturating_sub(1)..(x + 2).min(l)).map(move |u| v * l + u))
        .filter(move |j| *j != i)
}

/// Les composantes connexes de l'encre, la plus grande d'abord : un fond se regarde avant ce
/// qu'il porte. Deux cases se tiennent aussi par le coin : l'arrondi d'un trait passe de l'une
/// à l'autre en diagonale.
fn composantes(encre: &[bool], s: &Surface) -> Vec<Surface> {
    let mut reste = encre.to_vec();
    let mut trouvees = vec![];
    for debut in 0..reste.len() {
        if !reste[debut] {
            continue;
        }
        let mut cases = vec![];
        let mut file = VecDeque::from([debut as u32]);
        let (mut x0, mut y0, mut x1, mut y1) = (s.l, s.h, 0, 0);
        while let Some(i) = file.pop_front() {
            if !std::mem::take(&mut reste[i as usize]) {
                continue;
            }
            let (x, y) = (i % s.l, i / s.l);
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
            cases.push((x, y));
            file.extend(alentour(i, s.l, s.h).filter(|j| reste[*j as usize]));
        }
        let mut c = Surface {
            x: s.x + x0,
            y: s.y + y0,
            l: x1 - x0,
            h: y1 - y0,
            dedans: vec![false; ((x1 - x0) * (y1 - y0)) as usize],
        };
        for (x, y) in cases {
            let i = c.rang(s.x + x, s.y + y);
            c.dedans[i] = true;
        }
        trouvees.push(c);
    }
    trouvees.sort_by_key(|c| std::cmp::Reverse(c.l * c.h));
    trouvees
}
