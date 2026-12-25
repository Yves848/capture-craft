//! Assemblage local par recouvrement exact. Les bandes figées ont leur
//! propre espace de coordonnées. Aucun trou ne produit un pixel de sortie.
mod bandes;
mod carte;
mod pages;
mod raccord;
mod texte;
use crate::{Densite, ImageRvba, RectPx};
pub use bandes::Estimation;
pub use pages::{Decoupe, pdf};
pub use raccord::Conflit;
use std::collections::{BTreeMap, BTreeSet};
pub use texte::{Index, plages, plages_ancrees};

const COTE: i32 = 128;
const FIXE: i32 = -1_000_000_000;
const BAS: i32 = 1_000_000_000;
const SURFACE: usize = (COTE * COTE) as usize;
const COUT: usize = SURFACE * 6 + 256;
pub const BUDGET: usize = 192 * 1024 * 1024;
pub const LIMITE_VUE: u64 = 12_000_000;
pub const LIMITE_IMAGE: u64 = 32_000_000;
/// L'aperçu de la carte tient dans 12 Mio, quelle que soit la forme de la prise.
const PIXELS_DE_LA_CARTE: f64 = 3_000_000.;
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
    /// Le budget des tuiles est plein : une prise de plus n'y tient pas.
    Budget,
    /// Plus de [`LIMITE_IMAGE`] d'un seul tenant.
    Surface,
    /// Plus de morceaux qu'une découpe n'en compte.
    Morceaux,
    /// Les images d'un PDF passent sa limite.
    PdfTropLourd,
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
    conflit: Option<Conflit>,
    /// On s'en tient à cette part de l'enveloppe, sans trou. Le reste attend dans les tuiles.
    portion: Option<Vue>,
    version: u64,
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
}
impl Planche {
    pub fn commencer(image: &ImageRvba, bandes: Bandes, budget: usize) -> Resultat<Self> {
        let mut p = Self {
            bandes,
            densite: image.densite(),
            tuiles: BTreeMap::new(),
            historique: vec![],
            budget: budget.min(BUDGET),
            conflit: None,
            portion: None,
            version: 0,
        };
        let vue = bandes.interieur(image)?;
        p.inserer(image, vue)?;
        Ok(p)
    }
    pub fn derniere(&self) -> Vue {
        self.historique.last().unwrap().point
    }
    /// Ce que montre le rendu : l'enveloppe des vues, ou la portion à laquelle on s'en tient.
    pub fn cadre(&self) -> Vue {
        self.portion
            .unwrap_or_else(|| self.historique.last().unwrap().cadre)
    }
    /// Change avec tout ce qui change le rendu : deux fois la même, l'image n'a pas bougé.
    pub fn version(&self) -> u64 {
        self.version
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
        self.portion.is_some()
            || self
                .historique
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
    /// Où tombe, dans le rendu, le coin de la toute première vue : le seul point du contenu
    /// que rien ne déplace. Hors de l'image quand la portion gardée ne le contient pas.
    pub fn ancre(&self, fixes: bool) -> [i32; 2] {
        let v = self.cadre();
        let b = if fixes {
            self.bandes
        } else {
            Bandes::default()
        };
        [b.gauche as i32 - v.x, b.haut as i32 - v.y]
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
        self.portion = None;
        self.version += 1;
        Ok(ajout)
    }
    pub fn annuler(&mut self) -> bool {
        if self.historique.len() < 2 {
            return false;
        }
        self.conflit = None;
        self.portion = None;
        self.version += 1;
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
            return Err(Incident::Surface);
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
        self.reduite(l.max(h).div_ceil(max.clamp(1, 2048)), fixes)
    }
    /// L'aperçu que porte la carte des prises : 480 px dans sa longueur, ou assez de points
    /// dans sa largeur pour qu'une page très haute s'y reconnaisse, sans dépasser
    /// [`PIXELS_DE_LA_CARTE`].
    pub fn apercu_de_la_carte(&self, fixes: bool) -> ImageRvba {
        let [l, h] = self.dimensions(fixes);
        let surface = f64::from(l) * f64::from(h);
        let borne = (surface / PIXELS_DE_LA_CARTE).sqrt().ceil() as u32;
        let etroit = l.min(h).div_ceil(240).max(borne);
        self.reduite(l.max(h).div_ceil(480).min(etroit), fixes)
    }
    /// Un pixel sur `pas`, dans les deux sens.
    fn reduite(&self, pas: u32, fixes: bool) -> ImageRvba {
        let [l, h] = self.dimensions(fixes);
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
