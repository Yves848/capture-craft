//! Assemblage local par recouvrement exact. Les bandes figées ont leur
//! propre espace de coordonnées. Aucun trou ne produit un pixel de sortie.
mod pages;
mod texte;
use crate::{Densite, ImageRvba, RectPx};
pub use pages::{Decoupe, pdf};
use std::collections::{BTreeMap, BTreeSet};
pub use texte::{Index, plages};

const COTE: i32 = 128;
const FIXE: i32 = -1_000_000_000;
const BAS: i32 = 1_000_000_000;
const SURFACE: usize = (COTE * COTE) as usize;
const COUT: usize = SURFACE * 6 + 256;
pub const BUDGET: usize = 192 * 1024 * 1024;
pub const LIMITE_VUE: u64 = 12_000_000;
pub const LIMITE_IMAGE: u64 = 32_000_000;
type Pixel = [u8; 4];
type Point = (i32, i32);
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bandes {
    pub gauche: u32,
    pub haut: u32,
    pub bas: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Incident {
    AucunRepere,
    Ambigu,
    Modifie,
    Trou,
    Budget,
    Dimensions,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raccord {
    Immobile,
    Retour,
    Ajout { dx: i32, dy: i32, pixels: u64 },
}
pub type Resultat<T> = Result<T, Incident>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vue {
    pub x: i32,
    pub y: i32,
    pub largeur: u32,
    pub hauteur: u32,
}
impl Vue {
    fn union(self, b: Self) -> Self {
        let x = self.x.min(b.x);
        let y = self.y.min(b.y);
        Self {
            x,
            y,
            largeur: ((self.x + self.largeur as i32).max(b.x + b.largeur as i32) - x) as u32,
            hauteur: ((self.y + self.hauteur as i32).max(b.y + b.hauteur as i32) - y) as u32,
        }
    }
    fn surface(self) -> u64 {
        u64::from(self.largeur) * u64::from(self.hauteur)
    }
}
struct Tuile {
    pixels: Box<[Pixel]>,
    prises: Box<[u16]>,
    n: usize,
}
impl Tuile {
    fn vide() -> Self {
        Self {
            pixels: vec![[0; 4]; SURFACE].into_boxed_slice(),
            prises: vec![0; SURFACE].into_boxed_slice(),
            n: 0,
        }
    }
}
#[derive(Clone, Copy)]
struct Etat {
    cadre: Vue,
    mobile: u64,
    point: Vue,
}
pub struct Planche {
    bandes: Bandes,
    densite: Option<Densite>,
    tuiles: BTreeMap<Point, Tuile>,
    historique: Vec<Etat>,
    budget: usize,
}
fn adresse((x, y): Point) -> (Point, usize) {
    (
        (x.div_euclid(COTE), y.div_euclid(COTE)),
        (y.rem_euclid(COTE) * COTE + x.rem_euclid(COTE)) as usize,
    )
}
impl Bandes {
    fn interieur(self, image: &ImageRvba) -> Resultat<Vue> {
        let l = image.largeur().saturating_sub(self.gauche);
        let h = image
            .hauteur()
            .saturating_sub(self.haut.saturating_add(self.bas));
        if l < 3 || h < 3 || u64::from(image.largeur()) * u64::from(image.hauteur()) > LIMITE_VUE {
            return Err(Incident::Dimensions);
        }
        Ok(Vue {
            x: 0,
            y: 0,
            largeur: l,
            hauteur: h,
        })
    }
    fn point(self, v: Vue, x: u32, y: u32) -> Point {
        let x = if x < self.gauche {
            FIXE + x as i32
        } else {
            v.x + (x - self.gauche) as i32
        };
        let y = if y < self.haut {
            FIXE + y as i32
        } else if y - self.haut >= v.hauteur {
            BAS + (y - self.haut - v.hauteur) as i32
        } else {
            v.y + (y - self.haut) as i32
        };
        (x, y)
    }
    /// Les bords identiques sont des propositions. Une vue immobile ne
    /// donne aucune information sur les limites du contenu mobile.
    pub fn estimer(a: &ImageRvba, b: &ImageRvba) -> Self {
        if a.largeur() != b.largeur() || a.hauteur() != b.hauteur() || a == b {
            return Self::default();
        }
        let (l, h) = (a.largeur(), a.hauteur());
        let ligne = |y| (0..l).all(|x| a.pixel(x, y) == b.pixel(x, y));
        let colonne = |x| (0..h).all(|y| a.pixel(x, y) == b.pixel(x, y));
        Self {
            haut: (0..h / 3).take_while(|&y| ligne(y)).count() as u32,
            bas: (0..h / 3).take_while(|&y| ligne(h - y - 1)).count() as u32,
            gauche: (0..l / 3).take_while(|&x| colonne(x)).count() as u32,
        }
    }
}
impl Planche {
    pub fn commencer(image: &ImageRvba, bandes: Bandes, budget: usize) -> Resultat<Self> {
        let mut p = Self {
            bandes,
            densite: image.densite(),
            tuiles: BTreeMap::new(),
            historique: vec![],
            budget: budget.min(BUDGET),
        };
        let vue = bandes.interieur(image)?;
        p.inserer(image, vue)?;
        Ok(p)
    }
    pub fn derniere(&self) -> Vue {
        self.historique.last().unwrap().point
    }
    pub fn cadre(&self) -> Vue {
        self.historique.last().unwrap().cadre
    }
    pub fn vues(&self) -> impl Iterator<Item = Vue> + '_ {
        self.historique.iter().map(|e| e.point)
    }
    pub fn octets(&self) -> usize {
        self.tuiles.len() * COUT
    }
    pub fn bandes(&self) -> Bandes {
        self.bandes
    }
    pub fn complete(&self) -> bool {
        self.historique
            .last()
            .is_some_and(|e| e.cadre.surface() == e.mobile)
    }
    pub fn dimensions(&self, fixes: bool) -> [u32; 2] {
        let v = self.cadre();
        let b = if fixes {
            self.bandes
        } else {
            Bandes::default()
        };
        [v.largeur + b.gauche, v.hauteur + b.haut + b.bas]
    }
    fn pixel(&self, p: Point) -> Option<Pixel> {
        let (cle, i) = adresse(p);
        let t = self.tuiles.get(&cle)?;
        (t.prises[i] != 0).then_some(t.pixels[i])
    }
    fn inserer(&mut self, img: &ImageRvba, v: Vue) -> Resultat<u64> {
        if self.historique.len() >= 4096
            || v.x.unsigned_abs() > 100_000_000
            || v.y.unsigned_abs() > 100_000_000
        {
            return Err(Incident::Budget);
        }
        let id = self.historique.len() as u16 + 1;
        let mut nouvelles = BTreeSet::new();
        // Aucun changement en cas de raccord contradictoire ou de dépassement.
        for y in 0..img.hauteur() {
            for x in 0..img.largeur() {
                let p = self.bandes.point(v, x, y);
                let (cle, i) = adresse(p);
                if let Some(t) = self.tuiles.get(&cle) {
                    if t.prises[i] != 0 && t.pixels[i] != img.pixel(x, y) {
                        return Err(Incident::Modifie);
                    }
                } else if nouvelles.insert(cle)
                    && (nouvelles.len() + self.tuiles.len()) * COUT > self.budget
                {
                    return Err(Incident::Budget);
                }
            }
        }
        for cle in nouvelles {
            self.tuiles.insert(cle, Tuile::vide());
        }
        let mut ajout = 0;
        for y in 0..img.hauteur() {
            for x in 0..img.largeur() {
                let (cle, i) = adresse(self.bandes.point(v, x, y));
                let t = self.tuiles.get_mut(&cle).unwrap();
                if t.prises[i] == 0 {
                    t.prises[i] = id;
                    t.pixels[i] = img.pixel(x, y);
                    t.n += 1;
                    if x >= self.bandes.gauche
                        && y >= self.bandes.haut
                        && y < self.bandes.haut + v.hauteur
                    {
                        ajout += 1
                    }
                }
            }
        }
        let mut e = Etat {
            point: v,
            cadre: v,
            mobile: ajout,
        };
        if let Some(ancien) = self.historique.last() {
            e.cadre = ancien.cadre.union(v);
            e.mobile += ancien.mobile;
        }
        self.historique.push(e);
        Ok(ajout)
    }
    pub fn annuler(&mut self) -> bool {
        if self.historique.len() < 2 {
            return false;
        }
        let id = self.historique.len() as u16;
        let v = self.historique.pop().unwrap().point;
        for y in 0..v.hauteur + self.bandes.haut + self.bandes.bas {
            for x in 0..v.largeur + self.bandes.gauche {
                let (cle, i) = adresse(self.bandes.point(v, x, y));
                let t = self.tuiles.get_mut(&cle).unwrap();
                if t.prises[i] == id {
                    t.prises[i] = 0;
                    t.pixels[i] = [0; 4];
                    t.n -= 1;
                }
            }
        }
        self.tuiles.retain(|_, t| t.n > 0);
        true
    }
    fn score(&self, v: Vue, image: &ImageRvba) -> Option<(u32, u32)> {
        let a = self.derniere();
        let x0 = v.x.max(a.x);
        let y0 = v.y.max(a.y);
        let x1 = (v.x + v.largeur as i32).min(a.x + a.largeur as i32);
        let y1 = (v.y + v.hauteur as i32).min(a.y + a.hauteur as i32);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let mut erreurs = 0;
        let mut total = 0;
        for y in (y0..y1).step_by(((y1 - y0) / 13).max(1) as usize) {
            for x in (x0..x1).step_by(((x1 - x0) / 19).max(1) as usize) {
                let b = image.pixel(
                    self.bandes.gauche + (x - v.x) as u32,
                    self.bandes.haut + (y - v.y) as u32,
                );
                if self.pixel((x, y))? != b {
                    erreurs += 1
                }
                total += 1;
                if erreurs > 40 {
                    return None;
                }
            }
        }
        Some((erreurs, total))
    }
    fn identique(&self, v: Vue, image: &ImageRvba) -> bool {
        let a = self.derniere();
        for y in v.y.max(a.y)..(v.y + v.hauteur as i32).min(a.y + a.hauteur as i32) {
            for x in v.x.max(a.x)..(v.x + v.largeur as i32).min(a.x + a.largeur as i32) {
                let b = image.pixel(
                    self.bandes.gauche + (x - v.x) as u32,
                    self.bandes.haut + (y - v.y) as u32,
                );
                if self.pixel((x, y)) != Some(b) {
                    return false;
                }
            }
        }
        true
    }
    /// On ne déduit jamais une position d'un numéro de ligne. Deux placements
    /// exacts concurrents interdisent de retenir le plus grand par défaut.
    pub fn ajouter(&mut self, image: &ImageRvba) -> Resultat<Raccord> {
        if image.densite() != self.densite {
            return Err(Incident::Dimensions);
        }
        let a = self.derniere();
        let b = self.bandes.interieur(image)?;
        let mut position = None;
        let mut change = false;
        for horizontal in [false, true] {
            let (avant, apres) = if horizontal {
                (a.largeur, b.largeur)
            } else {
                (a.hauteur, b.hauteur)
            };
            let min = (avant.min(apres) / 5).max(2) as i32;
            for delta in min - apres as i32..=avant as i32 - min {
                if delta == 0 && horizontal {
                    continue;
                }
                let v = Vue {
                    x: a.x + if horizontal { delta } else { 0 },
                    y: a.y + if horizontal { 0 } else { delta },
                    ..b
                };
                let Some((ecarts, n)) = self.score(v, image) else {
                    continue;
                };
                if ecarts > 0 {
                    change |= ecarts * 8 <= n;
                    continue;
                }
                if !self.identique(v, image) {
                    change = true;
                    continue;
                }
                if delta == 0 && a == v {
                    for y in 0..image.hauteur() {
                        for x in 0..image.largeur() {
                            if self.pixel(self.bandes.point(v, x, y)) != Some(image.pixel(x, y)) {
                                return Err(Incident::Modifie);
                            }
                        }
                    }
                    return Ok(Raccord::Immobile);
                }
                if position.is_some() {
                    return Err(Incident::Ambigu);
                }
                position = Some(v)
            }
        }
        let v = position.ok_or(if change {
            Incident::Modifie
        } else {
            Incident::AucunRepere
        })?;
        let pixels = self.inserer(image, v)?;
        Ok(if pixels == 0 {
            Raccord::Retour
        } else {
            Raccord::Ajout {
                dx: v.x - a.x,
                dy: v.y - a.y,
                pixels,
            }
        })
    }
    pub fn rendu(&self, fixes: bool) -> Resultat<ImageRvba> {
        if !self.complete() {
            return Err(Incident::Trou);
        }
        let [largeur, hauteur] = self.dimensions(fixes);
        self.region(
            RectPx {
                x: 0,
                y: 0,
                largeur,
                hauteur,
            },
            fixes,
        )
    }
    pub fn region(&self, r: RectPx, fixes: bool) -> Resultat<ImageRvba> {
        let [l, h] = self.dimensions(fixes);
        if r.largeur == 0
            || r.hauteur == 0
            || r.x.saturating_add(r.largeur) > l
            || r.y.saturating_add(r.hauteur) > h
        {
            return Err(Incident::Dimensions);
        }
        if u64::from(r.largeur) * u64::from(r.hauteur) > LIMITE_IMAGE {
            return Err(Incident::Budget);
        }
        let mut pixels = Vec::with_capacity(r.largeur as usize * r.hauteur as usize * 4);
        let b = if fixes {
            self.bandes
        } else {
            Bandes::default()
        };
        for y in r.y..r.y + r.hauteur {
            for x in r.x..r.x + r.largeur {
                pixels.extend_from_slice(
                    &self
                        .pixel(b.point(self.cadre(), x, y))
                        .ok_or(Incident::Trou)?,
                )
            }
        }
        ImageRvba::new(r.largeur, r.hauteur, pixels)
            .map(|i| i.avec_densite(self.densite))
            .map_err(|_| Incident::Dimensions)
    }
    pub fn apercu(&self, max: u32, fixes: bool) -> ImageRvba {
        let [l, h] = self.dimensions(fixes);
        let pas = l.max(h).div_ceil(max.clamp(1, 2048));
        let b = if fixes {
            self.bandes
        } else {
            Bandes::default()
        };
        let mut pixels = vec![];
        for y in (0..h).step_by(pas as usize) {
            for x in (0..l).step_by(pas as usize) {
                pixels.extend_from_slice(&self.pixel(b.point(self.cadre(), x, y)).unwrap_or([0; 4]))
            }
        }
        ImageRvba::new(l.div_ceil(pas), h.div_ceil(pas), pixels).unwrap()
    }
}

#[cfg(test)]
mod tests;
