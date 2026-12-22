//! Extraction locale depuis les mots du rendu protégé. Les textes bruts des
//! lignes (qui peuvent chevaucher un masque) ne sont jamais réutilisés.
mod modele;
mod tableau;
mod technique;
use crate::{LigneLue, RectPx, illustration::touche, studio::Source};
pub use modele::*;
use serde::{Deserialize, Serialize};
pub use tableau::*;
pub use technique::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mot {
    pub confiance: Option<u8>,
    pub texte: String,
    pub zone: RectPx,
}

#[derive(Clone, Debug)]
pub struct Page {
    pub zone: RectPx,
    pub masques: Vec<RectPx>,
    pub mots: Vec<Vec<Mot>>,
}

pub(crate) fn droite(r: RectPx) -> u32 {
    r.x + r.largeur
}
pub(crate) fn bas(r: RectPx) -> u32 {
    r.y + r.hauteur
}
pub fn union(a: RectPx, b: RectPx) -> RectPx {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    RectPx {
        x,
        y,
        largeur: droite(a).max(droite(b)) - x,
        hauteur: bas(a).max(bas(b)) - y,
    }
}
pub fn cadre(mots: &[Mot]) -> Option<RectPx> {
    mots.iter().map(|m| m.zone).reduce(union)
}
pub fn joindre(mots: &[Mot]) -> String {
    mots.iter()
        .map(|m| m.texte.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}
fn rectangle([x, y, l, h]: [f32; 4], z: RectPx) -> Option<RectPx> {
    if ![x, y, l, h].iter().all(|n| n.is_finite()) || l <= 0. || h <= 0. {
        return None;
    }
    let (d, b) = (
        ((x + l).ceil() as u32).min(z.largeur),
        ((y + h).ceil() as u32).min(z.hauteur),
    );
    let (x, y) = (x as u32, y as u32);
    if x >= d || y >= b {
        return None;
    }
    Some(RectPx {
        x,
        y,
        largeur: d - x,
        hauteur: b - y,
    })
}
impl Page {
    pub fn lire(source: &Source, lignes: Vec<LigneLue>) -> Self {
        let mut liste = Vec::new();
        let mut ajouter = |texte: String, c, confiance| {
            if let Some(zone) = rectangle(c, source.zone())
                && !source.masques.iter().any(|m| touche(zone, *m))
                && !texte.trim().is_empty()
            {
                liste.push(Mot {
                    confiance,
                    texte: texte.trim().to_owned(),
                    zone,
                });
            }
        };
        for l in lignes {
            if l.mots.is_empty() {
                ajouter(l.texte, l.cadre, None)
            } else {
                for m in l.mots {
                    ajouter(m.texte, m.cadre, m.confiance)
                }
            }
        }
        liste.sort_by_key(|m| m.zone.y + m.zone.hauteur / 2);
        let mut mots: Vec<Vec<Mot>> = vec![];
        for mot in liste {
            if let Some(r) = mots.last_mut()
                && meme_rang(r[0].zone, mot.zone)
            {
                r.push(mot)
            } else {
                mots.push(vec![mot])
            }
        }
        for r in &mut mots {
            r.sort_by_key(|m| m.zone.x);
        }
        Self {
            zone: source.zone(),
            masques: source.masques.clone(),
            mots,
        }
    }
    pub fn choisir(&self, z: RectPx) -> Self {
        let mots = self
            .mots
            .iter()
            .filter_map(|r| {
                let ligne: Vec<_> = r.iter().filter(|m| touche(z, m.zone)).cloned().collect();
                (!ligne.is_empty()).then_some(ligne)
            })
            .collect();
        Self {
            zone: self.zone,
            masques: self.masques.clone(),
            mots,
        }
    }
    pub fn texte(&self) -> String {
        self.mots
            .iter()
            .map(|r| joindre(r))
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn passage(&self, a: usize, b: usize) -> String {
        let mut i = 0;
        self.mots
            .iter()
            .filter_map(|r| {
                let s = i;
                i += r.len();
                let l = a.min(b).saturating_sub(s).min(r.len());
                let h = a.max(b).saturating_add(1).saturating_sub(s).min(r.len());
                (l < h).then(|| joindre(&r[l..h]))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn extraire(&self, mode: Mode, modele: &Modele) -> Grille {
        match mode {
            Mode::Texte | Mode::Code => self.lignes(mode == Mode::Code),
            Mode::Tableau => self.tableau(),
            Mode::Journaux => self.journaux(),
            Mode::Donnees => self.donnees(),
            Mode::Modele => modele.appliquer(self),
        }
    }
}
fn meme_rang(a: RectPx, b: RectPx) -> bool {
    let commun = bas(a).min(bas(b)).saturating_sub(a.y.max(b.y));
    commun * 2 >= a.hauteur.min(b.hauteur)
        && (a.y + a.hauteur / 2).abs_diff(b.y + b.hauteur / 2) <= a.hauteur.max(b.hauteur) * 2 / 3
}
#[derive(Clone, Copy, PartialEq, Debug, Eq, Default)]
pub enum Mode {
    #[default]
    Texte,
    Tableau,
    Code,
    Journaux,
    Donnees,
    Modele,
}
impl Mode {
    pub const TOUS: [Self; 6] = [
        Self::Texte,
        Self::Tableau,
        Self::Code,
        Self::Journaux,
        Self::Donnees,
        Self::Modele,
    ];
}

#[derive(Clone, Copy, PartialEq, Debug, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    #[default]
    Texte,
    Nombre,
    Devise,
    Date,
    Url,
    Courriel,
}
impl Type {
    pub const TOUS: [Self; 6] = [
        Self::Texte,
        Self::Nombre,
        Self::Devise,
        Self::Date,
        Self::Url,
        Self::Courriel,
    ];
}
#[cfg(test)]
mod tests;
