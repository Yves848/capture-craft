//! Une relecture porte sur des instantanés aplatis. Seuls les messages
//! franchissent la frontière en sens inverse, jamais des décisions.
use crate::{ImageRvba, base64, decoder_png, empreinte_sha256, encoder_png};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
mod sorties;
mod suivi;
pub use suivi::propositions;
#[cfg(test)]
mod tests;

pub type Zone = [u32; 4];
pub const MAX_RETOUR: usize = 4 * 1024 * 1024;
pub const MAX_PROJET: usize = 128 * 1024 * 1024;
const MAX_PIXELS: u64 = 48 * 1024 * 1024;
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refus {
    Format,
    Limite,
    Revision,
    Collision,
    Cible,
    Decision,
    Destination,
    Accord,
}
pub type Bilan<T> = Result<T, Refus>;
fn exiger(b: bool, r: Refus) -> Bilan<()> {
    b.then_some(()).ok_or(r)
}
fn texte(s: &str, n: usize) -> bool {
    s.len() <= n
        && !s.chars().any(|c| {
            (c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
}
fn identifiant(s: &str) -> bool {
    (8..=96).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Image {
    pub largeur: u32,
    pub hauteur: u32,
    png: String,
}
impl Image {
    pub fn nouvelle(image: &ImageRvba) -> Bilan<Self> {
        let (largeur, hauteur) = (image.largeur(), image.hauteur());
        exiger(
            u64::from(largeur) * u64::from(hauteur) <= MAX_PIXELS,
            Refus::Limite,
        )?;
        // Composer sur blanc élimine également les composantes sous un alpha nul.
        let mut pixels = image.octets().to_vec();
        for p in pixels.as_chunks_mut::<4>().0 {
            let a = u32::from(p[3]);
            for v in &mut p[..3] {
                *v = ((u32::from(*v) * a + 255 * (255 - a) + 127) / 255) as u8
            }
            p[3] = 255;
        }
        let opaque = ImageRvba::new(largeur, hauteur, pixels).map_err(|_| Refus::Format)?;
        let png = base64::encoder(&encoder_png(&opaque).map_err(|_| Refus::Format)?);
        Ok(Self {
            largeur,
            hauteur,
            png,
        })
    }
    pub fn pixels(&self) -> Bilan<ImageRvba> {
        let b = base64::decoder(&self.png).map_err(|_| Refus::Format)?;
        exiger(
            self.largeur > 0
                && self.hauteur > 0
                && u64::from(self.largeur) * u64::from(self.hauteur) <= MAX_PIXELS
                && b.get(12..16) == Some(b"IHDR")
                && b.get(16..20) == Some(&self.largeur.to_be_bytes())
                && b.get(20..24) == Some(&self.hauteur.to_be_bytes()),
            Refus::Format,
        )?;
        Ok(decoder_png(&b).map_err(|_| Refus::Format)?.image)
    }
    pub fn contient(&self, z: Option<Zone>) -> bool {
        z.is_none_or(|[x, y, w, h]| {
            w > 0
                && h > 0
                && x < self.largeur
                && y < self.hauteur
                && w <= self.largeur - x
                && h <= self.hauteur - y
        })
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Vue {
    pub nom: String,
    pub legende: String,
    pub images: Vec<Image>,
}
impl Vue {
    pub fn actuelle(&self) -> &Image {
        self.images.last().expect("vue sans rendu")
    }
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Nature {
    Suggestion,
    Question,
    Probleme,
    Blocage,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub id: String,
    pub parent: Option<String>,
    pub vue: usize,
    pub zone: Option<Zone>,
    pub nature: Nature,
    pub auteur: String,
    pub texte: String,
}
impl Message {
    fn verifier(&self) -> Bilan<()> {
        exiger(
            identifiant(&self.id)
                && texte(&self.auteur, 160)
                && !self.auteur.trim().is_empty()
                && texte(&self.texte, 8000)
                && !self.texte.trim().is_empty(),
            Refus::Format,
        )
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Retour {
    pub format: String,
    pub version: u8,
    pub revision: String,
    pub messages: Vec<Message>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Choix {
    Accepter,
    Refuser,
    Reporter,
    Preciser,
    Rouvrir,
    Rattacher,
    Valider,
    Revoir,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub version: usize,
    pub choix: Choix,
    pub zone: Option<Zone>,
    pub motif: String,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Fil {
    pub initial: Message,
    pub version: usize,
    pub reponses: Vec<Message>,
    pub historique: Vec<Decision>,
}
impl Fil {
    pub fn dernier(&self) -> Option<Choix> {
        self.historique.last().map(|d| d.choix)
    }
    pub fn ouvert(&self) -> bool {
        !matches!(self.dernier(), Some(Choix::Valider | Choix::Refuser))
    }
    pub fn cible(&self) -> (usize, Option<Zone>) {
        self.historique
            .iter()
            .rev()
            .find(|d| d.choix == Choix::Rattacher)
            .map_or((self.version, self.initial.zone), |d| (d.version, d.zone))
    }
    pub fn pret(&self, v: &Vue) -> bool {
        self.initial.zone.is_none() || self.cible().0 == v.images.len()
    }
    pub fn messages(&self) -> impl Iterator<Item = &Message> {
        std::iter::once(&self.initial).chain(&self.reponses)
    }
    fn ajouter(&mut self, v: &Vue, d: Decision) -> Bilan<()> {
        exiger(
            (self.version..=v.images.len()).contains(&d.version)
                && self
                    .historique
                    .last()
                    .is_none_or(|e| e.version <= d.version)
                && texte(&d.motif, 8000)
                && self.historique.len() < 2048,
            Refus::Decision,
        )?;
        if d.choix == Choix::Rattacher {
            exiger(
                self.initial.zone.is_some()
                    && d.zone.is_some()
                    && v.images[d.version - 1].contient(d.zone),
                Refus::Cible,
            )?;
        } else {
            exiger(d.zone.is_none(), Refus::Cible)?
        }
        if matches!(d.choix, Choix::Refuser | Choix::Preciser) {
            exiger(!d.motif.trim().is_empty(), Refus::Decision)?
        }
        if d.choix == Choix::Valider {
            exiger(
                d.version > self.version
                    && (self.initial.zone.is_none() || self.cible().0 == d.version),
                Refus::Cible,
            )?;
        }
        self.historique.push(d);
        Ok(())
    }
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dossier {
    format: String,
    version: u8,
    id: String,
    pub marque: Option<String>,
    pub titre: String,
    pub vues: Vec<Vue>,
    pub fils: Vec<Fil>,
}
impl Dossier {
    pub fn nouveau(id: String, titre: String) -> Self {
        Self {
            format: "capture-craft/relecture".into(),
            version: 1,
            id,
            marque: None,
            titre,
            vues: vec![],
            fils: vec![],
        }
    }
    pub fn ajouter(&mut self, image: &ImageRvba, nom: String, legende: String) -> Bilan<()> {
        exiger(self.vues.len() < 128, Refus::Limite)?;
        let i = Image::nouvelle(image)?;
        self.budget(Some(&i))?;
        self.vues.push(Vue {
            nom,
            legende,
            images: vec![i],
        });
        Ok(())
    }
    fn budget(&self, suite: Option<&Image>) -> Bilan<()> {
        let mut pixels = 0;
        let mut taille = 0;
        for i in self.vues.iter().flat_map(|v| &v.images).chain(suite) {
            pixels += u64::from(i.largeur) * u64::from(i.hauteur);
            taille += i.png.len();
            exiger(pixels <= MAX_PIXELS && taille <= MAX_PROJET, Refus::Limite)?;
        }
        Ok(())
    }
    fn verifier(&self) -> Bilan<()> {
        exiger(
            self.format == "capture-craft/relecture"
                && self.version == 1
                && identifiant(&self.id)
                && texte(&self.titre, 400)
                && !self.titre.trim().is_empty()
                && (1..=128).contains(&self.vues.len()),
            Refus::Format,
        )?;
        self.budget(None)?;
        for v in &self.vues {
            exiger(
                (1..=32).contains(&v.images.len())
                    && texte(&v.nom, 400)
                    && !v.nom.trim().is_empty()
                    && texte(&v.legende, 8000),
                Refus::Format,
            )?;
        }
        let mut ids = HashSet::new();
        for f in &self.fils {
            let m = &f.initial;
            let v = self.vues.get(m.vue).ok_or(Refus::Cible)?;
            exiger(
                (1..=v.images.len()).contains(&f.version)
                    && v.images[f.version - 1].contient(m.zone)
                    && m.parent.is_none(),
                Refus::Cible,
            )?;
            for a in f.messages() {
                a.verifier()?;
                exiger(
                    ids.insert(&a.id) && ids.len() <= 4096 && a.vue == m.vue,
                    Refus::Collision,
                )?;
            }
            exiger(
                f.reponses
                    .iter()
                    .all(|a| a.parent.as_ref() == Some(&m.id) && a.zone.is_none()),
                Refus::Format,
            )?;
            let mut essai = Fil {
                initial: m.clone(),
                version: f.version,
                reponses: vec![],
                historique: vec![],
            };
            for d in &f.historique {
                essai.ajouter(v, d.clone())?
            }
            if f.version < v.images.len() {
                exiger(
                    f.historique
                        .last()
                        .is_some_and(|d| d.version == v.images.len()),
                    Refus::Revision,
                )?;
            }
        }
        Ok(())
    }
    pub fn lire(b: &[u8]) -> Bilan<Self> {
        exiger(b.len() <= MAX_PROJET, Refus::Limite)?;
        let mut d: Self = serde_json::from_slice(b).map_err(|_| Refus::Format)?;
        d.verifier()?;
        // Ne jamais recopier un bloc auxiliaire issu d'un projet importé.
        for v in &mut d.vues {
            for i in &mut v.images {
                *i = Image::nouvelle(&i.pixels()?)?
            }
        }
        d.octets()?;
        Ok(d)
    }
    pub fn octets(&self) -> Bilan<Vec<u8>> {
        self.verifier()?;
        let b = serde_json::to_vec(self).map_err(|_| Refus::Format)?;
        exiger(b.len() <= MAX_PROJET, Refus::Limite)?;
        Ok(b)
    }
    pub fn revision(&self) -> String {
        let etats: Vec<_> = self
            .vues
            .iter()
            .map(|v| (&v.nom, &v.legende, v.images.len(), v.actuelle()))
            .collect();
        empreinte_sha256(&serde_json::to_vec(&(&self.id, &self.titre, etats)).expect("vue"))
    }
    pub fn visa(&self) -> Bilan<String> {
        Ok(empreinte_sha256(&self.octets()?))
    }
    pub fn repondre(
        &mut self,
        index: usize,
        id: String,
        auteur: String,
        texte: String,
    ) -> Bilan<()> {
        let f = self.fils.get(index).ok_or(Refus::Cible)?;
        let m = Message {
            id,
            parent: Some(f.initial.id.clone()),
            vue: f.initial.vue,
            zone: None,
            nature: Nature::Question,
            auteur,
            texte,
        };
        let r = Retour {
            format: "capture-craft/retour".into(),
            version: 1,
            revision: self.revision(),
            messages: vec![m],
        };
        self.importer(&serde_json::to_vec(&r).map_err(|_| Refus::Format)?)?;
        Ok(())
    }
    pub fn decider(
        &mut self,
        index: usize,
        choix: Choix,
        zone: Option<Zone>,
        motif: String,
    ) -> Bilan<()> {
        let f = self.fils.get_mut(index).ok_or(Refus::Cible)?;
        let v = &self.vues[f.initial.vue];
        f.ajouter(
            v,
            Decision {
                version: v.images.len(),
                choix,
                zone,
                motif,
            },
        )
    }
    pub fn remplacer(&mut self, index: usize, image: &ImageRvba) -> Bilan<()> {
        let i = Image::nouvelle(image)?;
        self.budget(Some(&i))?;
        let v = self.vues.get_mut(index).ok_or(Refus::Cible)?;
        exiger(
            v.images.len() < 32
                && self
                    .fils
                    .iter()
                    .filter(|f| f.initial.vue == index)
                    .all(|f| f.historique.len() < 2048),
            Refus::Limite,
        )?;
        v.images.push(i);
        for f in self.fils.iter_mut().filter(|f| f.initial.vue == index) {
            f.historique.push(Decision {
                version: v.images.len(),
                choix: Choix::Revoir,
                zone: None,
                motif: String::new(),
            });
        }
        Ok(())
    }
    pub fn importer(&mut self, b: &[u8]) -> Bilan<usize> {
        exiger(b.len() <= MAX_RETOUR, Refus::Limite)?;
        let r: Retour = serde_json::from_slice(b).map_err(|_| Refus::Format)?;
        exiger(
            r.format == "capture-craft/retour"
                && r.version == 1
                && !r.messages.is_empty()
                && r.messages.len() <= 4096,
            Refus::Format,
        )?;
        self.verifier()?;
        exiger(r.revision == self.revision(), Refus::Revision)?;
        let mut fils = self.fils.clone();
        let mut nouveaux = 0;
        for m in r.messages {
            m.verifier()?;
            let v = self.vues.get(m.vue).ok_or(Refus::Cible)?;
            exiger(v.actuelle().contient(m.zone), Refus::Cible)?;
            if let Some(ancien) = fils.iter().flat_map(Fil::messages).find(|a| a.id == m.id) {
                exiger(ancien == &m, Refus::Collision)?;
                continue;
            }
            if let Some(id) = &m.parent {
                let f = fils
                    .iter_mut()
                    .find(|f| &f.initial.id == id)
                    .ok_or(Refus::Cible)?;
                exiger(
                    m.vue == f.initial.vue && m.zone.is_none() && f.pret(v),
                    Refus::Cible,
                )?;
                if !f.ouvert() {
                    f.ajouter(
                        v,
                        Decision {
                            version: v.images.len(),
                            choix: Choix::Rouvrir,
                            zone: None,
                            motif: String::new(),
                        },
                    )?
                }
                f.reponses.push(m);
            } else {
                fils.push(Fil {
                    initial: m,
                    version: v.images.len(),
                    reponses: vec![],
                    historique: vec![],
                })
            }
            nouveaux += 1;
        }
        let originaux = std::mem::replace(&mut self.fils, fils);
        if let Err(e) = self.octets() {
            self.fils = originaux;
            return Err(e);
        }
        Ok(nouveaux)
    }
}
