use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Critere {
    #[default]
    Changement,
    Temoin,
    Couleur,
    Texte,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Regle {
    pub critere: Critere,
    pub disparition: bool,
    pub texte: String,
    pub couleur: [u8; 3],
    pub tolerance: u8,
    pub pour_mille: u16,
    pub maintien_ms: u64,
    pub zone: Option<RectPx>,
    pub ignorees: Vec<RectPx>,
    pub masques: Vec<RectPx>,
}
impl Default for Regle {
    fn default() -> Self {
        Self {
            critere: Critere::Changement,
            disparition: false,
            texte: String::new(),
            couleur: [229, 72, 77],
            tolerance: 16,
            pour_mille: 5,
            maintien_ms: 0,
            zone: None,
            ignorees: vec![],
            masques: vec![],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ecart {
    pub boite: Option<RectPx>,
    pub pixels: u64,
    pub total: u64,
}
impl Ecart {
    fn atteint(self, seuil: u16) -> bool {
        self.pixels * 1000 >= self.total * u64::from(seuil)
    }
}
impl Regle {
    pub fn verifier(&self, dimensions: [u32; 2]) -> Result<(), Refus> {
        if self.masques.len() > 32
            || self.ignorees.len() > 32
            || self.texte.len() > 512
            || self.maintien_ms > 30_000
            || !(1..=1000).contains(&self.pour_mille)
        {
            return Err(Refus::Critere);
        }
        if self
            .zone
            .iter()
            .chain(&self.masques)
            .chain(&self.ignorees)
            .any(|r| !valide(*r, dimensions))
        {
            return Err(Refus::Zone);
        }
        Ok(())
    }
    pub fn pour_lecture(&self, i: &ImageRvba) -> Result<ImageRvba, Refus> {
        self.verifier(taille(i))?;
        let mut zones = self.masques.clone();
        zones.extend(&self.ignorees);
        proteger(i, &zones, self.zone)
    }
    /// Tous les critères utilisent la même géométrie. Les plages occultées ne
    /// participent ni à la comparaison, ni au dénominateur de la proportion.
    pub fn ecart(&self, a: &ImageRvba, b: &ImageRvba) -> Result<Ecart, Refus> {
        self.mesurer(a, Some(b))
    }
    fn mesurer(&self, a: &ImageRvba, b: Option<&ImageRvba>) -> Result<Ecart, Refus> {
        self.verifier(taille(a))?;
        if b.is_some_and(|im| taille(im) != taille(a)) {
            return Err(Refus::Taille);
        }
        let r = self.zone.unwrap_or_else(|| cadre(a));
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        let (mut pixels, mut total) = (0u64, 0u64);
        let mut exclus = Vec::new();
        for y in r.y..r.y + r.hauteur {
            exclus.clear();
            for z in self.masques.iter().chain(&self.ignorees) {
                if y >= z.y && y < z.y + z.hauteur {
                    exclus.push((z.x, z.x + z.largeur))
                }
            }
            exclus.sort_unstable();
            let fin = r.x + r.largeur;
            let mut debut = r.x;
            let ligne = y as usize * a.largeur() as usize;
            for (g, d) in exclus.iter().copied().chain([(fin, fin)]) {
                let limite = g.min(fin);
                for x in debut..limite {
                    let j = (ligne + x as usize) * 4;
                    let p = &a.octets()[j..j + 3];
                    let q = b.map_or(self.couleur.as_slice(), |im| &im.octets()[j..j + 3]);
                    let meme = p[0].abs_diff(q[0]) <= self.tolerance
                        && p[1].abs_diff(q[1]) <= self.tolerance
                        && p[2].abs_diff(q[2]) <= self.tolerance;
                    if meme == b.is_none() {
                        pixels += 1;
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x + 1);
                        y1 = y1.max(y + 1);
                    }
                }
                total += u64::from(limite.saturating_sub(debut));
                debut = debut.max(d);
                if debut >= fin {
                    break;
                }
            }
        }
        if total == 0 {
            return Err(Refus::Zone);
        }
        Ok(Ecart {
            pixels,
            total,
            boite: (pixels > 0).then(|| RectPx {
                x: x0,
                y: y0,
                largeur: x1 - x0,
                hauteur: y1 - y0,
            }),
        })
    }
}

/// État limité à deux images en plus du témoin. Une transition est datée à
/// son début, même quand sa confirmation impose plusieurs échantillons.
#[derive(Default)]
pub struct Detecteur {
    stable: Option<Arc<ImageRvba>>,
    present: Option<bool>,
    candidat: Option<(u64, Arc<ImageRvba>)>,
    dernier: Option<(Arc<ImageRvba>, bool)>,
}
impl Detecteur {
    /// Après un front confirmé, la condition a cessé de s'appliquer.
    /// Une variation de l'image hors du motif ne termine pas l'incident.
    pub fn cible_quittee(&self) -> bool {
        self.present == Some(false)
    }

    pub fn observer(
        &mut self,
        r: &Regle,
        temoin: Option<&ImageRvba>,
        image: &Arc<ImageRvba>,
        ms: u64,
        mut lire: impl FnMut(&ImageRvba) -> Result<String, String>,
    ) -> Result<Option<u64>, Probleme> {
        r.verifier(taille(image))?;
        let changement = r.critere == Critere::Changement;
        let declencher = if changement {
            let stable = self.stable.get_or_insert_with(|| image.clone());
            let different =
                |a: &ImageRvba, b: &ImageRvba| r.ecart(a, b).map(|e| e.atteint(r.pour_mille));
            if let Some((_, ancienne)) = &self.candidat
                && different(ancienne, image)?
            {
                self.candidat = None
            }
            different(stable, image)?
        } else {
            let oui = if let Some((i, p)) = &self.dernier
                && Arc::ptr_eq(i, image)
            {
                *p
            } else {
                let trouve = match r.critere {
                    Critere::Changement => unreachable!(),
                    Critere::Temoin => !r
                        .ecart(image, temoin.ok_or(Refus::Temoin)?)?
                        .atteint(r.pour_mille),
                    Critere::Couleur => r.mesurer(image, None)?.atteint(r.pour_mille),
                    Critere::Texte => {
                        let motif = r.texte.trim().to_lowercase();
                        if motif.is_empty() {
                            return Err(Refus::Critere.into());
                        }
                        lire(&r.pour_lecture(image)?)
                            .map_err(Probleme::Lecture)?
                            .to_lowercase()
                            .contains(&motif)
                    }
                };
                self.dernier = Some((image.clone(), trouve));
                trouve
            };
            let cible = oui != r.disparition;
            let precedent = *self.present.get_or_insert(cible);
            if !cible {
                self.present = Some(false)
            }
            cible && !precedent
        };
        if !declencher {
            self.candidat = None;
            return Ok(None);
        }
        let (debut, prise) = self.candidat.get_or_insert_with(|| (ms, image.clone()));
        if ms.saturating_sub(*debut) < r.maintien_ms {
            return Ok(None);
        }
        let quand = *debut;
        if changement {
            self.stable = Some(prise.clone())
        } else {
            self.present = Some(true)
        }
        self.candidat = None;
        Ok(Some(quand))
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Probleme {
    Refus(Refus),
    Lecture(String),
}
impl From<Refus> for Probleme {
    fn from(e: Refus) -> Self {
        Self::Refus(e)
    }
}

impl Film {
    /// Utilise le même détecteur qu'en direct, y compris les horodatages des doublons.
    pub fn rejouer(
        &self,
        r: &Regle,
        temoin: Option<&ImageRvba>,
        lire: impl FnMut(&ImageRvba) -> Result<String, String>,
    ) -> Result<Vec<usize>, Probleme> {
        self.rejouer_jusqua(r, temoin, lire, || false)
    }
    pub fn rejouer_jusqua(
        &self,
        r: &Regle,
        temoin: Option<&ImageRvba>,
        mut lire: impl FnMut(&ImageRvba) -> Result<String, String>,
        interrompu: impl Fn() -> bool,
    ) -> Result<Vec<usize>, Probleme> {
        let mut d = Detecteur::default();
        let mut resultat = vec![];
        for v in self.vues() {
            if interrompu() {
                return Ok(vec![]);
            }
            // Une vue identique n'apporte qu'une information de durée.
            for ms in [Some(v.debut()), (v.fin() != v.debut()).then_some(v.fin())]
                .into_iter()
                .flatten()
            {
                if let Some(t) = d.observer(r, temoin, &v.image, ms, &mut lire)?
                    && let Some(i) = self.index(t)
                {
                    resultat.push(i)
                }
            }
        }
        Ok(resultat)
    }
}
