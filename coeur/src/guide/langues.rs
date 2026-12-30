//! Chaque langue se relit indépendamment. Les images restent celles de la
//! révision. Aucune chaîne n'est extraite de la capture pour remplir un champ.
use super::{Capture, Etape, Guide, marque, parcours::Reference};
use crate::{ModeOperatoire, masquage_assiste::sensible, mode_operatoire::echapper};
use serde::{Deserialize, Serialize};
pub const LANGUES: [&str; 3] = ["fr", "en", "de"];

/// Une image qui ne sert qu'à une langue. Ses fichiers sont ceux d'une étape, rangés dans le
/// sous-dossier de l'étape qui porte le code de la langue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ecran {
    pub nom: String,
    pub capture: Capture,
    pub masque_verifie: Option<String>,
}
impl Ecran {
    pub fn masque_a_controler(&self) -> bool {
        self.capture.masques > 0 && self.masque_verifie.as_ref() != Some(&marque(&self.capture))
    }
    pub fn verifier_masques(&mut self) {
        self.masque_verifie = Some(marque(&self.capture));
    }
}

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
    /// Une image que les autres langues ne voient pas. Elle l'emporte sur `illustration`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecran: Option<Ecran>,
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
            || self.ecran.as_ref().is_some_and(Ecran::masque_a_controler)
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
/// Le titre du guide dans une langue. Comme celle d'une étape, sa validation porte sur le
/// texte d'origine et sur la traduction : changer l'un ou l'autre la périme.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TitreTraduit {
    pub texte: String,
    pub accord: Option<String>,
}
impl TitreTraduit {
    pub fn sensible(&self) -> bool {
        sensible(&self.texte)
    }
    fn identite(&self, langue: &str, origine: &str) -> Option<String> {
        if !LANGUES.contains(&langue) || self.sensible() || self.texte.trim().is_empty() {
            return None;
        }
        Some(marque(&(langue, origine, &self.texte)))
    }
    pub fn valider(&mut self, langue: &str, origine: &str) -> bool {
        self.accord = self.identite(langue, origine);
        self.accord.is_some()
    }
    pub fn valide(&self, langue: &str, origine: &str) -> bool {
        self.accord.is_some() && self.accord == self.identite(langue, origine)
    }
}

/// L'image que montre une étape au lecteur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLue {
    /// Le dossier de ses fichiers, depuis celui de la révision : `e1`, ou `e1/de`.
    pub dossier: String,
    pub capture: Capture,
}
impl ImageLue {
    pub fn de(e: &Etape) -> Self {
        Self {
            dossier: e.id.clone(),
            capture: e.capture.clone(),
        }
    }
    pub fn propre(e: &Etape, langue: &str, ecran: &Ecran) -> Self {
        Self {
            dossier: format!("{}/{langue}", e.id),
            capture: ecran.capture.clone(),
        }
    }
}
pub struct Lecture {
    /// Le guide dans la langue lue : consignes, résultats et choix y sont traduits.
    pub guide: Guide,
    pub plan: ModeOperatoire,
    pub images: Vec<ImageLue>,
    pub lignes: Vec<String>,
    pub terme: String,
}
impl Guide {
    pub fn multilingue(&self) -> bool {
        self.etapes
            .iter()
            .any(|e| !e.parcours.traductions.is_empty())
    }
    /// Le titre validé dans `langue`, pour le titre d'origine d'aujourd'hui.
    fn titre_traduit(&self, langue: &str) -> Option<&str> {
        let t = self.titres.get(langue)?;
        t.valide(langue, &self.titre).then_some(t.texte.as_str())
    }
    /// Les langues commencées dont le titre sortirait dans le texte d'origine.
    pub fn titres_a_traduire(&self) -> Vec<&'static str> {
        let commencee = |code: &&str| {
            let mut etapes = self.etapes.iter();
            etapes.any(|e| e.parcours.traductions.contains_key(*code))
        };
        LANGUES
            .into_iter()
            .filter(commencee)
            .filter(|code| self.titre_traduit(code).is_none())
            .collect()
    }
    /// Les étapes que `langue` attend encore : sans traduction, ou dont l'accord est périmé.
    pub fn a_traduire(&self, langue: &str) -> Vec<usize> {
        let pret = |e: &Etape| {
            let t = e.parcours.traductions.get(langue);
            t.is_some_and(|t| t.valide(langue, e) && self.image(e, langue, t).is_some())
        };
        (0..self.etapes.len())
            .filter(|&i| !pret(&self.etapes[i]))
            .collect()
    }
    fn image(&self, e: &Etape, langue: &str, t: &Traduction) -> Option<ImageLue> {
        Some(match (&t.ecran, &t.illustration) {
            (Some(ecran), _) => ImageLue::propre(e, langue, ecran),
            (None, Some(r)) => ImageLue::de(r.retrouver(self)?),
            (None, None) => ImageLue::de(e),
        })
    }
    /// Pas de substitution silencieuse si une langue ou sa variante manque.
    /// La validation de la révision reste une condition d'export distincte.
    pub fn lecture(&self, langue: Option<&str>) -> Option<Lecture> {
        if langue == Some("original") || (langue.is_none() && !self.multilingue()) {
            return Some(Lecture {
                guide: self.clone(),
                plan: self.plan(),
                images: self.etapes.iter().map(ImageLue::de).collect(),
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
        // Le titre ne ferme pas l'export : sans traduction, celui d'origine sert.
        if let Some(titre) = self.titre_traduit(code) {
            local.titre = titre.to_owned();
        }
        local.titres.clear();
        let mut images = vec![];
        let mut descriptions = vec![];
        for (e, v) in self.etapes.iter().zip(&mut local.etapes) {
            let t = e.parcours.traductions.get(code)?;
            if !t.valide(code, e) {
                return None;
            }
            images.push(self.image(e, code, t)?);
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
            guide: local,
            plan,
            images,
            lignes,
            terme: terme.into(),
        })
    }
}
