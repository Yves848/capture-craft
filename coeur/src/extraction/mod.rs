//! Extraction locale depuis les mots du rendu protégé. Les textes bruts des
//! lignes (qui peuvent chevaucher un masque) ne sont jamais réutilisés.
mod modele;
mod tableau;
mod technique;
use crate::{ImageRvba, LigneLue, RectPx, illustration::touche, studio::Source};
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
    /// Les masques, et la place des mots et des lettres qu'ils entament : ce
    /// qui est écarté doit se savoir, sinon le reste passe pour la valeur entière.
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
/// Bien plus près qu'une espace, un masque coupe le mot. À trois quarts, mesurés sur des lectures
/// réelles, celui qui laisse voir l'espace reste un voisin.
fn portee(z: RectPx, espace: f32) -> u32 {
    (z.hauteur as f32 * espace * 0.75) as u32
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
        let mut masques = source.masques.clone();
        let mut ajouter = |texte: String, c, confiance| {
            let Some(zone) = rectangle(c, source.zone()) else {
                return;
            };
            if texte.trim().is_empty() {
                return;
            }
            if let Some(m) = source.masques.iter().find(|m| touche(zone, **m)) {
                // En largeur seulement : un cadre trop haut du moteur ne doit
                // pas cacher les rangées voisines.
                let y = zone.y.max(m.y);
                masques.push(RectPx {
                    y,
                    hauteur: bas(zone).min(bas(*m)) - y,
                    ..zone
                });
                return;
            }
            liste.push(Mot {
                confiance,
                texte: texte.trim().to_owned(),
                zone,
            });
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
        let mut page = Self {
            zone: source.zone(),
            masques,
            mots,
        };
        page.prolonger(&source.image);
        page
    }
    /// Le moteur ne lit pas la lettre qu'un masque entame, ni parfois sa voisine. Leur encre se
    /// voit encore : elle prolonge le masque jusqu'au premier blanc large comme une espace.
    fn prolonger(&mut self, image: &ImageRvba) {
        let espace = self.espace();
        let mut restes = vec![];
        for rang in &self.mots {
            for (k, mot) in rang.iter().enumerate() {
                let z = mot.zone;
                // Un peu plus haut que le mot : un filet le traverse d'un bord à l'autre et reste
                // d'une seule couleur, une lettre non.
                let hauteurs = z.y.saturating_sub(2)..(bas(z) + 2).min(image.hauteur());
                let encre = |x: u32| {
                    let (mut bas, mut haut) = ([255u8; 3], [0u8; 3]);
                    for y in hauteurs.clone() {
                        let p = image.pixel(x, y);
                        for c in 0..3 {
                            bas[c] = bas[c].min(p[c]);
                            haut[c] = haut[c].max(p[c]);
                        }
                    }
                    (0..3).any(|c| haut[c] - bas[c] > 48)
                };
                let suivre = |colonnes: &mut dyn Iterator<Item = u32>| {
                    let (mut reste, mut blanc) = (None, 0);
                    for x in colonnes {
                        if encre(x) {
                            (reste, blanc) = (Some(x), 0)
                        } else if blanc == portee(z, espace) {
                            break;
                        } else {
                            blanc += 1
                        }
                    }
                    reste
                };
                let [gauche, droit] = self.masques_proches(z, z.hauteur * 3);
                if let Some(bord) = droit.filter(|b| rang.get(k + 1).is_none_or(|n| n.zone.x >= *b))
                    && let Some(x) = suivre(&mut (droite(z)..bord).rev())
                {
                    restes.push(RectPx {
                        x,
                        largeur: bord - x,
                        ..z
                    })
                }
                if let Some(bord) = gauche.filter(|b| k == 0 || droite(rang[k - 1].zone) <= *b)
                    && let Some(x) = suivre(&mut (bord..z.x))
                {
                    restes.push(RectPx {
                        x: bord,
                        largeur: x + 1 - bord,
                        ..z
                    })
                }
            }
        }
        self.masques.extend(restes)
    }
    /// Ce qui sépare d'ordinaire deux mots de la page, en part de leur hauteur. Une hauteur seule
    /// ne le dit pas : l'espace d'une chasse fixe est deux fois plus large.
    fn espace(&self) -> f32 {
        let mut blancs: Vec<_> = self
            .mots
            .iter()
            .flat_map(|r| r.windows(2))
            .filter_map(|m| {
                let blanc = m[1].zone.x.checked_sub(droite(m[0].zone))?;
                let part = blanc as f32 / m[0].zone.hauteur.max(m[1].zone.hauteur) as f32;
                // Au-delà, c'est l'écart de deux colonnes.
                (part > 0. && part < 1.5).then_some(part)
            })
            .collect();
        blancs.sort_by(f32::total_cmp);
        blancs.get(blancs.len() / 2).copied().unwrap_or(0.4)
    }
    /// Le bord des masques les plus proches sur la rangée, à gauche puis à
    /// droite, s'ils sont à `portee` pixels au plus.
    fn masques_proches(&self, z: RectPx, portee: u32) -> [Option<u32>; 2] {
        let rangee = || {
            self.masques
                .iter()
                .filter(|m| m.y < bas(z) && z.y < bas(**m))
        };
        [
            rangee()
                .map(|m| droite(*m))
                .filter(|x| *x <= z.x && z.x - x <= portee)
                .max(),
            rangee()
                .map(|m| m.x)
                .filter(|x| *x >= droite(z) && x - droite(z) <= portee)
                .min(),
        ]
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
