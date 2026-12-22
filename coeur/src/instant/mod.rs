//! Captures ponctuelles horodatées. Aucune horloge système, fenêtre ou destination ici.
//! La mémoire des images et le nombre d'échantillons ont des plafonds indépendants.
pub mod demo;
mod detection;
pub use crate::rendu::annoter_direct;
use crate::{ImageRvba, RectPx};
pub use detection::*;
use std::{collections::VecDeque, sync::Arc};

pub const BUDGET: usize = 256 * 1024 * 1024;
const MAX_PRISES: usize = 601;

#[derive(Clone, Debug)]
pub struct Etat {
    pub image: Arc<ImageRvba>,
    temps: VecDeque<u64>,
}
impl Etat {
    pub fn instants(&self) -> impl Iterator<Item = u64> + '_ {
        self.temps.iter().copied()
    }
    pub fn debut(&self) -> u64 {
        self.temps[0]
    }
    pub fn fin(&self) -> u64 {
        *self.temps.back().unwrap()
    }
    pub fn nombre(&self) -> usize {
        self.temps.len()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refus {
    Taille,
    Ordre,
    Zone,
    Critere,
    Temoin,
    Limite,
}

#[derive(Clone, Default)]
pub struct Film {
    vues: VecDeque<Etat>,
    octets: usize,
    nombre: usize,
    retirees: usize,
}
impl Film {
    pub fn vues(&self) -> &VecDeque<Etat> {
        &self.vues
    }
    pub fn octets(&self) -> usize {
        self.octets
    }
    pub fn nombre(&self) -> usize {
        self.nombre
    }
    pub fn ecart_maximal(&self) -> u64 {
        let mut precedent = 0;
        let mut ecart = 0;
        for (n, &ms) in self.vues.iter().flat_map(|v| v.temps.iter()).enumerate() {
            if n > 0 {
                ecart = ecart.max(ms - precedent)
            }
            precedent = ms;
        }
        ecart
    }
    pub fn retirees(&self) -> usize {
        self.retirees
    }
    pub fn duree(&self) -> u64 {
        self.vues
            .front()
            .zip(self.vues.back())
            .map_or(0, |(a, b)| b.fin() - a.debut())
    }
    /// Un nouvel échantillon ne double pas la mémoire d'une vue fixe. L'expiration
    /// tronque aussi le début d'un état qui chevauche le bord de la fenêtre.
    pub fn ajouter(&mut self, ms: u64, image: ImageRvba, horizon: u64) -> Result<(), Refus> {
        self.ajouter_arc(ms, Arc::new(image), horizon)
    }
    pub fn ajouter_arc(
        &mut self,
        ms: u64,
        image: Arc<ImageRvba>,
        horizon: u64,
    ) -> Result<(), Refus> {
        self.inserer(ms, image, horizon, BUDGET)
    }
    fn inserer(
        &mut self,
        ms: u64,
        image: Arc<ImageRvba>,
        horizon: u64,
        budget: usize,
    ) -> Result<(), Refus> {
        let poids = image.octets().len();
        if poids > budget {
            return Err(Refus::Limite);
        }
        if let Some(v) = self.vues.back() {
            if ms <= v.fin() {
                return Err(Refus::Ordre);
            }
            if taille(&v.image) != taille(&image) || v.image.densite() != image.densite() {
                return Err(Refus::Taille);
            }
        }
        let plus_ancien = ms.saturating_sub(horizon);
        while let Some(v) = self.vues.front_mut() {
            if v.debut() >= plus_ancien && self.nombre < MAX_PRISES {
                break;
            }
            v.temps.pop_front();
            self.nombre -= 1;
            self.retirees += 1;
            if v.temps.is_empty() {
                self.octets -= v.image.octets().len();
                self.vues.pop_front();
            }
        }
        if let Some(v) = self.vues.back_mut()
            && v.image == image
        {
            v.temps.push_back(ms);
        } else {
            while self.octets > budget - poids {
                let v = self.vues.pop_front().unwrap();
                self.octets -= v.image.octets().len();
                self.nombre -= v.nombre();
                self.retirees += v.nombre();
            }
            self.octets += poids;
            self.vues.push_back(Etat {
                image,
                temps: VecDeque::from([ms]),
            });
        }
        self.nombre += 1;
        Ok(())
    }
    /// Évite de promettre une fréquence incompatible avec la taille de la fenêtre.
    pub fn pas_ms(&self, horizon: u64, demande: u64) -> u64 {
        let Some(v) = self.vues.back() else {
            return demande;
        };
        let places = (BUDGET / v.image.octets().len()).min(MAX_PRISES);
        demande.max(horizon.div_ceil(places.saturating_sub(1).max(1) as u64))
    }
    pub fn index(&self, ms: u64) -> Option<usize> {
        self.vues
            .iter()
            .position(|v| v.debut() <= ms && ms <= v.fin())
    }
    pub fn sequence(&self, i: usize) -> [Option<usize>; 3] {
        if i >= self.vues.len() {
            return [None; 3];
        }
        [
            i.checked_sub(1),
            Some(i),
            (i + 1 < self.vues.len()).then_some(i + 1),
        ]
    }
}

pub fn taille(i: &ImageRvba) -> [u32; 2] {
    [i.largeur(), i.hauteur()]
}
pub fn cadre(i: &ImageRvba) -> RectPx {
    RectPx {
        x: 0,
        y: 0,
        largeur: i.largeur(),
        hauteur: i.hauteur(),
    }
}
fn valide(r: RectPx, [w, h]: [u32; 2]) -> bool {
    r.largeur > 0
        && r.hauteur > 0
        && r.largeur <= w
        && r.hauteur <= h
        && r.x <= w - r.largeur
        && r.y <= h - r.hauteur
}

/// Copie opaque des zones protégées, avant toute lecture, réduction ou sortie.
/// Les zones ignorées ne sont occultées que pour l'analyse.
pub fn proteger(
    i: &ImageRvba,
    zones: &[RectPx],
    extrait: Option<RectPx>,
) -> Result<ImageRvba, Refus> {
    let r = extrait.unwrap_or_else(|| cadre(i));
    if !valide(r, taille(i)) || zones.iter().any(|z| !valide(*z, taille(i))) {
        return Err(Refus::Zone);
    }
    let mut pixels = Vec::with_capacity(r.largeur as usize * r.hauteur as usize * 4);
    for y in r.y..r.y + r.hauteur {
        let a = (y as usize * i.largeur() as usize + r.x as usize) * 4;
        let ligne = pixels.len();
        pixels.extend_from_slice(&i.octets()[a..a + r.largeur as usize * 4]);
        for z in zones {
            if y < z.y || y >= z.y + z.hauteur {
                continue;
            }
            let x0 = z.x.max(r.x);
            let x1 = (z.x + z.largeur).min(r.x + r.largeur);
            if x1 <= x0 {
                continue;
            }
            for p in pixels[ligne + (x0 - r.x) as usize * 4..ligne + (x1 - r.x) as usize * 4]
                .as_chunks_mut::<4>()
                .0
            {
                p.copy_from_slice(&[21, 26, 42, 255]);
            }
        }
    }
    ImageRvba::new(r.largeur, r.hauteur, pixels)
        .map(|p| p.avec_densite(i.densite()))
        .map_err(|_| Refus::Taille)
}

#[cfg(test)]
mod tests;
