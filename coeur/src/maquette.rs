//! Maquettes privées de l'interface observée. Le fichier ne contient ni
//! capture, ni tampon de pixels, ni chemin vers une image. Chaque rendu est
//! reconstruit avec le document fourni et sa protection actuelle.
mod aspect;
mod composants;
mod dessin;
mod estimation;
mod libelles;
mod placement;
mod repere;
mod ticket;
use crate::{
    Alignement, Couleur, Document, Graisse, ImageRvba, OrigineChargee, RectPx, empreinte_sha256,
    illustration::{contient, masques, touche},
    masquage_assiste::sensible,
};
pub use dessin::{Scene, dimensions_texte};
pub use placement::{aligner, ecarts};
use serde::{Deserialize, Serialize};
pub use ticket::{Constat, Controle, Dossier, Fichier, Sortie, Verdict};
pub const FORMAT: &str = "capture-craft/maquette";
pub const VERSION: u32 = 1;
/// Celle d'un projet qui porte un descriptif : la 1.0.2 ne le connaît pas.
const VERSION_DU_DESCRIPTIF: u32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Effacer,
    Deplacer,
    Dupliquer,
    Libelle,
    Aspect,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    #[default]
    Normal,
    Actif,
    Selectionne,
    Desactive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Icone {
    #[default]
    Aucune,
    Plus,
    Moins,
    Coche,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub action: Action,
    pub source: RectPx,
    pub destination: RectPx,
    pub active: bool,
    pub fond: Option<Couleur>,
    pub texte: String,
    pub taille: u32,
    pub graisse: Graisse,
    pub alignement: Alignement,
    pub encre: Couleur,
    pub etat: Etat,
    pub icone: Icone,
    /// Une collision exige une décision explicite pour cette position.
    #[serde(default)]
    pub superposer: bool,
}
impl Operation {
    pub fn texte_sensible(texte: &str) -> bool {
        sensible(texte)
    }
    pub fn nouvelle(action: Action, source: RectPx) -> Self {
        Self {
            action,
            source,
            destination: source,
            active: true,
            fond: None,
            texte: String::new(),
            taille: (source.hauteur * 2 / 3).clamp(6, 256),
            graisse: Graisse::Normale,
            alignement: Alignement::Centre,
            encre: Couleur::opaque(35, 47, 63),
            etat: Etat::Normal,
            icone: Icone::Aucune,
            superposer: false,
        }
    }
    pub fn zones(&self) -> impl Iterator<Item = RectPx> {
        let ancien = if self.action == Action::Dupliquer {
            None
        } else {
            Some(self.source)
        };
        let nouveau = if self.action == Action::Effacer || ancien == Some(self.destination) {
            None
        } else {
            Some(self.destination)
        };
        ancien.into_iter().chain(nouveau)
    }
    fn valide(&self) -> bool {
        self.bien_formee() && !sensible(&self.texte)
    }
    fn bien_formee(&self) -> bool {
        self.texte.len() <= 4096
            && self.encre.est_opaque()
            && self.fond.is_none_or(|f| f.est_opaque())
            && (4..=512).contains(&self.taille)
            && [self.source, self.destination].iter().all(|z| {
                z.largeur > 0
                    && z.hauteur > 0
                    && z.x.checked_add(z.largeur).is_some()
                    && z.y.checked_add(z.hauteur).is_some()
            })
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EtatPrive {
    pub operations: Vec<Operation>,
    pub titre: String,
    pub description: String,
    pub reperes: bool,
    pub accord: Option<String>,
    /// La liste des retouches réécrite par l'auteur, une par ligne. Sans elle, le ticket
    /// porte [`EtatPrive::resume`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptif: Option<String>,
}
impl EtatPrive {
    fn sensible(&self) -> bool {
        self.textes_sensibles() || self.operations.iter().any(|o| sensible(&o.texte))
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variante {
    pub id: u64,
    pub nom: String,
    pub historique: Vec<EtatPrive>,
    pub position: usize,
}
impl Variante {
    pub fn etat(&self) -> &EtatPrive {
        &self.historique[self.position]
    }
    pub fn modifier(&mut self, mut nouvel: EtatPrive) {
        if *self.etat() == nouvel {
            return;
        }
        nouvel.accord = None;
        self.historique.truncate(self.position + 1);
        if self.historique.len() >= 128 {
            self.historique.remove(0);
        }
        self.historique.push(nouvel);
        self.position = self.historique.len() - 1;
    }
    pub fn annuler(&mut self) {
        self.position = self.position.saturating_sub(1)
    }
    pub fn retablir(&mut self) {
        self.position = (self.position + 1).min(self.historique.len() - 1)
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projet {
    pub format: String,
    pub version: u32,
    pub origine: String,
    pub document: String,
    pub zone: RectPx,
    pub variantes: Vec<Variante>,
    pub suivante: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refus {
    Fichier,
    Source,
    Protection,
    Selection,
    Fond,
    Libelle,
    Collision,
    /// Une retouche recouvre un élément de l'observation resté en place.
    Recouvrement,
    Revision,
    AucunChangement,
    Rendu,
    Confidentiel,
}
pub type Resultat<T> = Result<T, Refus>;
impl Projet {
    pub fn nouveau(d: &Document) -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            origine: d.origine.sha256.clone(),
            document: crate::guide::identite(d),
            zone: d.zone_gardee(),
            variantes: vec![Variante {
                id: 1,
                nom: "A".into(),
                historique: vec![EtatPrive::default()],
                position: 0,
            }],
            suivante: 2,
        }
    }
    /// Un texte sensible n'y ferme rien : le détecteur apprend d'une version à l'autre, et un
    /// projet écrit avant resterait fermé. Le rendu, le ticket et [`Projet::ecrire`] le refusent.
    pub fn lire(s: &str) -> Resultat<Self> {
        if s.len() > 16 * 1024 * 1024 {
            return Err(Refus::Fichier);
        }
        let p: Self = serde_json::from_str(s).map_err(|_| Refus::Fichier)?;
        let mut ids = std::collections::BTreeSet::new();
        if p.format != FORMAT
            || !matches!(p.version, VERSION | VERSION_DU_DESCRIPTIF)
            || p.variantes.is_empty()
            || p.variantes.len() > 64
            || p.suivante == u64::MAX
            || p.zone.largeur == 0
            || p.zone.hauteur == 0
            || p.variantes.iter().any(|v| {
                v.id == 0
                    || v.id >= p.suivante
                    || !ids.insert(v.id)
                    || v.position >= v.historique.len()
                    || v.historique.len() > 128
                    || v.nom.len() > 256
                    || v.historique.iter().any(|e| {
                        e.operations.len() > 512
                            || !e.operations.iter().all(Operation::bien_formee)
                            || e.titre.len() > 512
                            || e.description.len() > 16384
                            || e.descriptif.as_ref().is_some_and(|s| s.len() > 65536)
                    })
            })
        {
            return Err(Refus::Fichier);
        }
        Ok(p)
    }
    /// Un état sensible ne s'écrit pas : celui d'une variante refuse le projet, un pas
    /// d'annulation se retire du fichier.
    pub fn ecrire(&self) -> Resultat<String> {
        let mut p = self.clone();
        for v in &mut p.variantes {
            if sensible(&v.nom) || v.etat().sensible() {
                return Err(Refus::Confidentiel);
            }
            let avant = &v.historique[..v.position];
            v.position = avant.iter().filter(|e| !e.sensible()).count();
            v.historique.retain(|e| !e.sensible());
        }
        let mut etats = p.variantes.iter().flat_map(|v| &v.historique);
        p.version = if etats.any(|e| e.descriptif.is_some()) {
            VERSION_DU_DESCRIPTIF
        } else {
            VERSION
        };
        let texte = serde_json::to_string_pretty(&p).map_err(|_| Refus::Fichier)?;
        Self::lire(&texte)?;
        Ok(texte)
    }
    pub fn dupliquer(&mut self, i: usize) -> Resultat<usize> {
        if self.variantes.len() >= 64 || self.suivante >= u64::MAX - 1 {
            return Err(Refus::Fichier);
        }
        let mut e = self.variantes.get(i).ok_or(Refus::Fichier)?.etat().clone();
        e.accord = None;
        self.variantes.push(Variante {
            id: self.suivante,
            nom: format!("{}", self.suivante),
            historique: vec![e],
            position: 0,
        });
        self.suivante += 1;
        Ok(self.variantes.len() - 1)
    }
    pub fn verifier(&self, d: &Document) -> Resultat<()> {
        if self.origine != d.origine.sha256 {
            return Err(Refus::Source);
        }
        if self.document != crate::guide::identite(d)
            || self.zone != d.zone_gardee()
            || d.illustration.as_ref().is_some_and(|i| !i.validee(d))
        {
            return Err(Refus::Protection);
        }
        Ok(())
    }
    /// Reprend le projet sur la même image, dont le document ou les masques ont changé : tout
    /// accord tombe, l'historique reste. Rend les variantes qui étaient validées, `None` si
    /// rien n'a changé. Une opération qui touche une zone protégée reste refusée au rendu
    /// ([`Scene::permet`]).
    pub fn rattacher(&mut self, scene: &Scene) -> Resultat<Option<Vec<u64>>> {
        let d = scene.document();
        if self.origine != d.origine.sha256 {
            return Err(Refus::Source);
        }
        if self.verifier(d).is_ok() {
            return Ok(None);
        }
        self.document = crate::guide::identite(d);
        self.zone = d.zone_gardee();
        self.verifier(d)?;
        let revoir = self
            .variantes
            .iter()
            .filter(|v| v.etat().accord.is_some())
            .map(|v| v.id)
            .collect();
        for e in self.variantes.iter_mut().flat_map(|v| &mut v.historique) {
            e.accord = None;
        }
        Ok(Some(revoir))
    }
    fn signature(&self, v: &Variante, image: &ImageRvba) -> Resultat<String> {
        let mut e = v.etat().clone();
        e.accord = None;
        let s = serde_json::to_vec(&(
            VERSION,
            &self.document,
            v.id,
            e,
            empreinte_sha256(image.octets()),
        ))
        .map_err(|_| Refus::Fichier)?;
        Ok(empreinte_sha256(&s))
    }
    pub fn valider(&mut self, i: usize, scene: &Scene) -> Resultat<()> {
        self.verifier(scene.document())?;
        let v = self.variantes.get(i).ok_or(Refus::Fichier)?;
        let e = v.etat();
        if e.textes_sensibles() {
            return Err(Refus::Confidentiel);
        }
        let image = scene.rendre(e, false)?;
        // Deux retouches qui se chevauchent sont déjà refusées au rendu. Un élément recouvert
        // l'est ici seulement : une variante validée auparavant garde son accord.
        if (0..e.operations.len())
            .any(|i| !e.operations[i].superposer && scene.recouvre(e, i).is_some())
        {
            return Err(Refus::Recouvrement);
        }
        if image == scene.observee()? {
            return Err(Refus::AucunChangement);
        }
        let accord = self.signature(v, &image)?;
        let v = &mut self.variantes[i];
        v.historique[v.position].accord = Some(accord);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
