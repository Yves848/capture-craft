//! Chaque langue se relit indépendamment. Les images restent celles de la
//! révision. Aucune chaîne n'est extraite de la capture pour remplir un champ.
use super::{Etape, Guide, marque, parcours::Reference};
use crate::{ModeOperatoire, masquage_assiste::sensible, mode_operatoire::echapper};
use serde::{Deserialize, Serialize};
pub const LANGUES: [&str; 3] = ["fr", "en", "de"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Traduction {
    pub application: String,
    pub consigne: String,
    pub legende: String,
    pub description: String,
    pub resultat: String,
    pub depannage: String,
    pub choix: Vec<String>,
    pub illustration: Option<Reference>,
    pub accord: Option<String>,
}
impl Traduction {
    pub fn sensible(&self) -> bool {
        [
            &self.application,
            &self.consigne,
            &self.legende,
            &self.description,
            &self.resultat,
            &self.depannage,
        ]
        .into_iter()
        .chain(&self.choix)
        .any(|s| sensible(s))
    }
    fn identite(&self, langue: &str, e: &Etape) -> Option<String> {
        let mut p = e.parcours.clone();
        p.traductions.clear();
        if !LANGUES.contains(&langue)
            || self.sensible()
            || self.application.trim().is_empty()
            || self.consigne.trim().is_empty()
            || self.description.trim().is_empty()
            || (!p.resultat.is_empty() && self.resultat.trim().is_empty())
            || (!p.depannage.is_empty() && self.depannage.trim().is_empty())
            || self.choix.len() != p.choix.len()
            || self.choix.iter().any(|c| c.trim().is_empty())
        {
            return None;
        }
        let mut texte = self.clone();
        texte.accord = None;
        Some(marque(&(
            langue, &e.id, &e.legende, &e.capture, &e.ajout, p, texte,
        )))
    }
    pub fn valider(&mut self, langue: &str, e: &Etape) -> bool {
        self.accord = self.identite(langue, e);
        self.accord.is_some()
    }
    pub fn valide(&self, langue: &str, e: &Etape) -> bool {
        self.accord.is_some() && self.accord == self.identite(langue, e)
    }
}
pub struct Lecture {
    pub plan: ModeOperatoire,
    pub images: Vec<usize>,
    pub lignes: Vec<String>,
    pub terme: String,
}
impl Guide {
    pub fn multilingue(&self) -> bool {
        self.etapes
            .iter()
            .any(|e| !e.parcours.traductions.is_empty())
    }
    /// Pas de substitution silencieuse si une langue ou sa variante manque.
    /// La validation de la révision reste une condition d'export distincte.
    pub fn lecture(&self, langue: Option<&str>) -> Option<Lecture> {
        if langue == Some("original") || (langue.is_none() && !self.multilingue()) {
            return Some(Lecture {
                plan: self.plan(),
                images: (0..self.etapes.len()).collect(),
                lignes: self.etapes.iter().map(|e| self.consigne(e)).collect(),
                terme: self.terme.clone(),
            });
        }
        let code = langue?;
        let terme = match code {
            "en" => "Step",
            "de" => "Schritt",
            "fr" => "Étape",
            _ => return None,
        };
        let mut local = self.clone();
        local.terme = terme.into();
        let mut images = vec![];
        let mut descriptions = vec![];
        for (i, (e, v)) in self.etapes.iter().zip(&mut local.etapes).enumerate() {
            let t = e.parcours.traductions.get(code)?;
            if !t.valide(code, e) {
                return None;
            }
            images.push(if let Some(r) = &t.illustration {
                let cible = r.retrouver(self)?;
                self.etapes.iter().position(|a| a.id == cible.id)?
            } else {
                i
            });
            descriptions.push(echapper(
                &t.description
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                false,
            ));
            v.legende = t.consigne.clone();
            if !t.legende.trim().is_empty() {
                v.legende.push_str("\n\n");
                v.legende.push_str(&t.legende)
            }
            v.ajout = None;
            let p = &mut v.parcours;
            p.traductions.clear();
            p.resultat = t.resultat.clone();
            p.depannage = t.depannage.clone();
            for (choix, nom) in p.choix.iter_mut().zip(&t.choix) {
                choix.libelle = nom.clone()
            }
        }
        let lignes = local.etapes.iter().map(|e| local.consigne(e)).collect();
        let mut plan = local.plan_brut();
        for (i, (nom, description)) in plan.images.iter().zip(descriptions).enumerate() {
            let ancien = format!("![{terme} {}]({nom})", i + 1);
            plan.texte = plan
                .texte
                .replacen(&ancien, &format!("![{description}]({nom})"), 1);
        }
        Some(Lecture {
            plan,
            images,
            lignes,
            terme: terme.into(),
        })
    }
}
