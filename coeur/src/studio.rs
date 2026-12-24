//! Un atelier privé référence des sources vérifiées. La composition et
//! ses variantes ne modifient jamais un document de capture.
mod dessin;
mod lot;
mod modeles;
mod placement;

use crate::{
    Couleur, Document, ImageRvba, OrigineChargee, RectPx, empreinte_sha256,
    illustration::{contient, touche},
    mesures::identifiant,
};
pub use dessin::Projection;
pub use lot::*;
pub use modeles::{nom_rangeable, projet_du_studio};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
};
#[cfg(test)]
mod tests;
pub type Id = u32;
pub type Images = BTreeMap<Id, Arc<Source>>;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Usage {
    Capture,
    Logo,
    Papier,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ressource {
    pub id: Id,
    pub usage: Usage,
    pub chemin: PathBuf,
    pub empreinte: String,
    pub langue: Option<String>,
}
pub struct Source {
    pub image: ImageRvba,
    pub empreinte: String,
    pub masques: Vec<RectPx>,
}
impl Source {
    pub fn document(d: &Document, o: &OrigineChargee) -> Result<Self, Incident> {
        if d.illustration.as_ref().is_some_and(|i| !i.validee(d)) {
            return Err(Incident::Protection);
        }

        let z = d.zone_gardee();
        let masques = crate::illustration::masques(d)
            .filter(|m| touche(z, *m))
            .map(|m| {
                let x = m.x.max(z.x);
                let y = m.y.max(z.y);
                RectPx {
                    x: x - z.x,
                    y: y - z.y,
                    largeur: (m.x + m.largeur).min(z.x + z.largeur) - x,
                    hauteur: (m.y + m.hauteur).min(z.y + z.hauteur) - y,
                }
            })
            .collect();
        Ok(Self {
            image: Self::rendu_protege(d, o)?,
            empreinte: crate::guide::identite(d),
            masques,
        })
    }
    pub(crate) fn rendu_protege(d: &Document, o: &OrigineChargee) -> Result<ImageRvba, Incident> {
        let mut copie = d.clone();
        copie.cadre = None;
        // Une mosaïque agrandie ne constitue pas un masquage fiable.
        for a in &mut copie.annotations {
            if let crate::Annotation::Masque { motif, .. } = a
                && !matches!(motif, crate::GenreMasque::Aplat { .. })
            {
                *motif = crate::GenreMasque::Aplat {
                    couleur: Couleur::opaque(0, 0, 0),
                };
            }
        }
        o.aplatir(&copie).map_err(|_| Incident::Source)
    }
    pub fn png(octets: &[u8]) -> Result<Self, Incident> {
        let image = crate::decoder_png(octets)
            .map_err(|_| Incident::Source)?
            .image;
        Ok(Self {
            image,
            empreinte: empreinte_sha256(octets),
            masques: vec![],
        })
    }
    pub fn zone(&self) -> RectPx {
        RectPx {
            x: 0,
            y: 0,
            largeur: self.image.largeur(),
            hauteur: self.image.hauteur(),
        }
    }
    pub fn harmoniser(&self) -> [Couleur; 2] {
        let mut histogramme = BTreeMap::new();
        let z = self.zone();
        let pas = (z.largeur.max(z.hauteur) / 160).max(1) as usize;
        for y in (0..z.hauteur).step_by(pas) {
            for x in (0..z.largeur).step_by(pas) {
                let [r, v, b, a] = self.image.pixel(x, y);
                if a < 180
                    || self.masques.iter().any(|m| {
                        touche(
                            *m,
                            RectPx {
                                x,
                                y,
                                largeur: 1,
                                hauteur: 1,
                            },
                        )
                    })
                {
                    continue;
                }
                *histogramme.entry([r / 16, v / 16, b / 16]).or_insert(0u32) += 1;
            }
        }
        let mut couleurs: Vec<_> = histogramme.into_iter().collect();
        couleurs.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let c = |[r, v, b]: [u8; 3]| Couleur::opaque(r * 16 + 8, v * 16 + 8, b * 16 + 8);
        let premier = couleurs
            .first()
            .map_or(Couleur::opaque(35, 50, 82), |v| c(v.0));
        let second = couleurs
            .iter()
            .map(|v| c(v.0))
            .find(|x| crate::mesures::ecart(*x, premier) > 54)
            .unwrap_or(premier.encre_lisible());
        [premier, second]
    }
    pub fn retrouver(&self, nouvelle: &Self, zone: RectPx) -> Vec<RectPx> {
        if !contient(self.zone(), zone) || self.masques.iter().any(|m| touche(*m, zone)) {
            return vec![];
        }
        let k = nouvelle.image.largeur() as f32 / self.image.largeur() as f32;
        let p = crate::Point::new(
            (zone.x + zone.largeur / 2) as f32,
            (zone.y + zone.hauteur / 2) as f32,
        );
        crate::actualisation::par_voisinage(p, &self.image, &nouvelle.image, k)
            .into_iter()
            .filter_map(|s| {
                let largeur = (zone.largeur as f32 * k).round() as u32;
                let hauteur = (zone.hauteur as f32 * k).round() as u32;
                let z = RectPx {
                    x: (s.point.x.round() as u32).checked_sub(largeur / 2)?,
                    y: (s.point.y.round() as u32).checked_sub(hauteur / 2)?,
                    largeur,
                    hauteur,
                };
                (contient(nouvelle.zone(), z) && !nouvelle.masques.iter().any(|m| touche(*m, z)))
                    .then_some(z)
            })
            .collect()
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fond {
    Uni,
    Transparent,
    Degrade,
    Texture,
    Image(Id),
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Decor {
    Aucun,
    Macos,
    Windows,
    Linux,
    Navigateur,
    Ordinateur,
    Tablette,
    Telephone,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Nature {
    Capture,
    Logo,
    Titre,
    Legende,
    Description,
    Forme,
    Detail(Id),
}
impl Nature {
    pub fn texte(self) -> bool {
        matches!(self, Self::Titre | Self::Legende | Self::Description)
    }
    pub fn image(self) -> bool {
        matches!(self, Self::Capture | Self::Logo | Self::Detail(_))
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Grille,
    Libre,
    AvantApres,
    Superposition,
    Editoriale,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Charte {
    pub nom: String,
    pub revision: u32,
    pub police: String,
    pub couleurs: [Couleur; 5],
    pub fond: Fond,
    pub titre: u32,
    pub legende: u32,
    pub marge: u32,
    pub ecart: u32,
    pub minimum: u32,
    pub coins: u32,
    pub bord: u32,
    pub ombre: u32,
    pub logos: Vec<Id>,
}
impl Default for Charte {
    fn default() -> Self {
        Self {
            nom: "studio".into(),
            revision: 1,
            police: "Inter".into(),
            couleurs: [
                Couleur::opaque(219, 232, 248),
                Couleur::opaque(165, 195, 232),
                Couleur::opaque(19, 35, 63),
                Couleur::opaque(248, 250, 255),
                Couleur::opaque(52, 100, 206),
            ],
            fond: Fond::Degrade,
            titre: 58,
            legende: 28,
            marge: 72,
            ecart: 34,
            minimum: 14,
            coins: 20,
            bord: 2,
            ombre: 22,
            logos: vec![],
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Format {
    pub nom: String,
    pub largeur: u32,
    pub hauteur: u32,
    pub marge: Option<u32>,
    pub disposition: Option<Disposition>,
}
impl Format {
    pub fn nouveau(nom: &str, largeur: u32, hauteur: u32) -> Self {
        Self {
            nom: nom.into(),
            largeur,
            hauteur,
            marge: None,
            disposition: None,
        }
    }
    pub fn classiques() -> Vec<Self> {
        vec![
            Self::nouveau("paysage", 1920, 1080),
            Self::nouveau("carre", 1080, 1080),
            Self::nouveau("portrait", 1080, 1350),
        ]
    }
    fn valide(&self) -> bool {
        identifiant(&self.nom)
            && (64..=8192).contains(&self.largeur)
            && (64..=8192).contains(&self.hauteur)
            && u64::from(self.largeur) * u64::from(self.hauteur) <= 24_000_000
            && self.marge.is_none_or(|v| v <= 4096)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Contenu {
    pub langue: String,
    pub ressource: Option<Id>,
    pub texte: String,
    pub alternatif: String,
    pub cible: Option<RectPx>,
    pub confirme: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bloc {
    pub id: Id,
    pub nature: Nature,
    pub cadre: RectPx,
    pub visible: bool,
    pub verrou: bool,
    pub groupe: Option<Id>,
    pub decor: Decor,
    pub barre: bool,
    pub adresse: String,
    pub remplir: bool,
    pub teinte: Option<Couleur>,
    pub corps: Option<u32>,
    pub contenus: Vec<Contenu>,
}
impl Bloc {
    pub fn nouveau(id: Id, nature: Nature) -> Self {
        Self {
            id,
            nature,
            cadre: RectPx {
                x: 1000,
                y: 1200,
                largeur: 8000,
                hauteur: 7600,
            },
            visible: true,
            verrou: false,
            groupe: None,
            decor: Decor::Aucun,
            barre: true,
            adresse: String::new(),
            remplir: false,
            teinte: None,
            corps: None,
            contenus: vec![],
        }
    }
    pub fn contenu(&self, langue: &str) -> Option<&Contenu> {
        self.contenus
            .iter()
            .find(|c| c.langue == langue)
            .or_else(|| self.contenus.iter().find(|c| c.langue.is_empty()))
    }
    pub fn associer(&mut self, c: Contenu) {
        self.contenus.retain(|v| v.langue != c.langue);
        self.contenus.push(c)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub id: Id,
    pub disposition: Disposition,
    pub blocs: Vec<Bloc>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Cle {
    pub page: Id,
    pub format: String,
    pub langue: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    pub id: Id,
    pub cadre: Option<RectPx>,
    pub corps: Option<u32>,
    pub cible: Option<RectPx>,
    pub verrou: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Variante {
    pub cle: Cle,
    pub corrections: Vec<Correction>,
    pub accord: Option<String>,
    #[serde(default)]
    pub recu: Option<Recu>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Recu {
    pub plan: String,
    pub png: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Composition {
    pub projet: String,
    pub nom: String,
    pub modele: String,
    pub revision_modele: u32,
    pub charte: Charte,
    pub ressources: Vec<Ressource>,
    pub communs: Vec<Bloc>,
    pub pages: Vec<Page>,
    pub formats: Vec<Format>,
    pub langues: Vec<String>,
    pub variantes: Vec<Variante>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Projet {
    pub format: String,
    pub version: u32,
    pub actuel: Composition,
    pub passe: Vec<Composition>,
    pub futur: Vec<Composition>,
}
impl Default for Projet {
    fn default() -> Self {
        Self {
            format: "capture-craft/studio".into(),
            version: 1,
            actuel: Composition {
                projet: "local".into(),
                nom: "visuel".into(),
                modele: "libre".into(),
                revision_modele: 1,
                charte: Charte::default(),
                ressources: vec![],
                communs: vec![],
                pages: vec![Page {
                    id: 1,
                    disposition: Disposition::Grille,
                    blocs: vec![],
                }],
                formats: Format::classiques(),
                langues: vec!["fr".into()],
                variantes: vec![],
            },
            passe: vec![],
            futur: vec![],
        }
    }
}
impl Projet {
    pub fn lire(s: &str) -> Option<Self> {
        if s.len() > 32 * 1024 * 1024 {
            return None;
        }
        let p: Self = serde_json::from_str(s).ok()?;
        (p.format == "capture-craft/studio"
            && p.version == 1
            && p.passe.len() + p.futur.len() <= 64
            && p.passe
                .iter()
                .chain(&p.futur)
                .chain([&p.actuel])
                .all(Composition::valide))
        .then_some(p)
    }
    pub fn modifier(&mut self, s: Composition) {
        if s == self.actuel {
            return;
        }
        self.passe.push(std::mem::replace(&mut self.actuel, s));
        self.futur.clear();
        if self.passe.len() > 64 {
            self.passe.remove(0);
        }
    }
    pub fn annuler(&mut self) {
        if let Some(v) = self.passe.pop() {
            self.futur.push(std::mem::replace(&mut self.actuel, v));
        }
    }
    pub fn retablir(&mut self) {
        if let Some(v) = self.futur.pop() {
            self.passe.push(std::mem::replace(&mut self.actuel, v));
        }
    }
}
