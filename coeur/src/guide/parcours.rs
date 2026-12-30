//! Les renvois portent l'identité de l'étape. Une observation visuelle est
//! aussi liée au rendu retenu, jamais au numéro de sa position dans le guide.
use super::{Etape, Guide};
use crate::{
    RectPx,
    comparaison::{Regle, Regles, Zone},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Observation {
    #[default]
    Inconnue,
    EnCours,
    Reponse,
    Erreur,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub etape: String,
    pub rendu: String,
}
impl Reference {
    pub fn de(e: &Etape) -> Self {
        Self {
            etape: e.id.clone(),
            rendu: e.capture.rendu.clone(),
        }
    }
    pub fn retrouver<'a>(&self, g: &'a Guide) -> Option<&'a Etape> {
        g.etapes
            .iter()
            .find(|e| e.id == self.etape && e.capture.rendu == self.rendu)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Choix {
    pub libelle: String,
    /// Une destination absente désigne la fin nommée par le choix.
    pub vers: Option<String>,
    pub image: Option<Reference>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Parcours {
    pub facultative: bool,
    pub resultat: String,
    pub observation: Observation,
    pub depannage: String,
    pub image: Option<Reference>,
    pub zone: Option<RectPx>,
    pub ignorer: Vec<RectPx>,
    pub choix: Vec<Choix>,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub traductions: std::collections::BTreeMap<String, super::langues::Traduction>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probleme {
    Destination,
    Inaccessible,
    Boucle,
    Reference,
    Libelle,
    Zone,
}
impl Parcours {
    pub fn vide(&self) -> bool {
        *self == Self::default()
    }
    pub fn regles(&self) -> Regles {
        let mut r = Regles::default();
        for cadre in &self.ignorer {
            r.zones.push(Zone {
                cadre: *cadre,
                regle: Regle::Ignoree,
            });
        }
        if let Some(cadre) = self.zone {
            r.zones.push(Zone {
                cadre,
                regle: Regle::Stricte,
            });
        }
        r
    }
    /// L'image de l'étape `id` a été redessinée sans changer de contenu : ce qui la montre
    /// garde son lien.
    pub fn suivre_le_rendu(&mut self, id: &str, avant: &str, apres: &str) {
        let choix = self.choix.iter_mut().filter_map(|c| c.image.as_mut());
        let traductions = self.traductions.values_mut();
        for r in self
            .image
            .iter_mut()
            .chain(choix)
            .chain(traductions.filter_map(|t| t.illustration.as_mut()))
        {
            if r.etape == id && r.rendu == avant {
                r.rendu = apres.into();
            }
        }
    }
    pub fn references(&self) -> impl Iterator<Item = &Reference> {
        self.image
            .iter()
            .chain(self.choix.iter().filter_map(|c| c.image.as_ref()))
    }
}

fn accessibles(depart: usize, arcs: &[Vec<usize>]) -> Vec<bool> {
    let mut vus = vec![false; arcs.len()];
    let mut pile = vec![depart];
    while let Some(i) = pile.pop() {
        if !vus[i] {
            vus[i] = true;
            pile.extend(&arcs[i]);
        }
    }
    vus
}

impl Guide {
    pub fn verifier_parcours(&self) -> Result<(), (usize, Probleme)> {
        let fin = self.etapes.len();
        if fin == 0 {
            return Err((0, Probleme::Inaccessible));
        }
        let positions: BTreeMap<_, _> = self
            .etapes
            .iter()
            .enumerate()
            .map(|(i, e)| (&e.id, i))
            .collect();
        let mut aller = vec![vec![]; fin + 1];
        let mut retour = vec![vec![]; fin + 1];
        for (i, e) in self.etapes.iter().enumerate() {
            let p = &e.parcours;
            if p.references()
                .any(|r| r.etape == e.id || r.retrouver(self).is_none())
            {
                return Err((i, Probleme::Reference));
            }
            if p.ignorer.iter().chain(p.zone.iter()).any(|z| {
                z.largeur == 0
                    || z.hauteur == 0
                    || z.x.checked_add(z.largeur).is_none()
                    || z.y.checked_add(z.hauteur).is_none()
            }) {
                return Err((i, Probleme::Zone));
            }
            if p.choix.is_empty() || p.facultative {
                aller[i].push(i + 1)
            }
            let mut noms = std::collections::BTreeSet::new();
            for c in &p.choix {
                if c.libelle.trim().is_empty() || !noms.insert(c.libelle.trim().to_lowercase()) {
                    return Err((i, Probleme::Libelle));
                }
                let j = match &c.vers {
                    Some(id) => *positions.get(id).ok_or((i, Probleme::Destination))?,
                    None => fin,
                };
                aller[i].push(j);
            }
            for &j in &aller[i] {
                retour[j].push(i);
            }
        }
        let depuis_le_debut = accessibles(0, &aller);
        let vers_la_fin = accessibles(fin, &retour);
        for i in 0..fin {
            if !depuis_le_debut[i] {
                return Err((i, Probleme::Inaccessible));
            }
            if !vers_la_fin[i] {
                return Err((i, Probleme::Boucle));
            }
        }
        Ok(())
    }

    /// Le rendu historique des étapes linéaires reste identique. Le moteur
    /// Markdown échappe les intitulés saisis comme toutes les légendes.
    pub fn consigne(&self, e: &Etape) -> String {
        let p = &e.parcours;
        if p.vide() {
            return e.legende.clone();
        }
        let mots = |fr: &'static str, en: &'static str, de: &'static str| match self.terme.as_str()
        {
            "Step" | "step" => en,
            "Schritt" => de,
            _ => fr,
        };
        let destination = |id: &str| {
            self.etapes.iter().position(|a| a.id == id).map_or_else(
                || mots("Destination absente", "Missing destination", "Ziel fehlt").into(),
                |i| format!("{} {}", self.terme, i + 1),
            )
        };
        let mut lignes = vec![e.legende.clone()];
        if p.facultative {
            lignes.push(mots("Facultatif", "Optional", "Optional").into())
        }
        let observation = match p.observation {
            Observation::Reponse => {
                mots("Résultat attendu", "Expected result", "Erwartetes Ergebnis")
            }
            Observation::Erreur => mots("Erreur observée", "Observed error", "Beobachteter Fehler"),
            Observation::EnCours => mots(
                "En cours, résultat non vérifié",
                "Pending, unverified result",
                "Ausstehend, Ergebnis ungeprüft",
            ),
            Observation::Inconnue => mots(
                "Résultat non vérifié",
                "Unverified result",
                "Ergebnis ungeprüft",
            ),
        };
        if !p.resultat.is_empty() || p.image.is_some() || p.observation != Observation::Inconnue {
            let illustration = p
                .image
                .as_ref()
                .map(|r| format!(" ({})", destination(&r.etape)))
                .unwrap_or_default();
            lignes.push(format!("{observation} — {}{illustration}", p.resultat));
        }
        if !p.depannage.is_empty() {
            lignes.push(format!(
                "{} — {}",
                mots("Dépannage", "Troubleshooting", "Fehlerbehebung"),
                p.depannage
            ));
        }
        if !p.choix.is_empty() {
            lignes.push(
                mots(
                    "Choisir une seule suite",
                    "Choose one path",
                    "Einen Weg wählen",
                )
                .into(),
            );
            for c in &p.choix {
                let vers = c
                    .vers
                    .as_deref()
                    .map(destination)
                    .unwrap_or_else(|| mots("Fin", "End", "Ende").into());
                lignes.push(format!("• {} → {vers}", c.libelle));
            }
            lignes.push(
                mots(
                    "Autre réponse → interrompre, résultat non vérifié.",
                    "Other response → stop, result unverified.",
                    "Andere Antwort → anhalten, Ergebnis ungeprüft.",
                )
                .into(),
            );
        }
        lignes.join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guide::*;
    fn notice() -> Guide {
        let etapes = ["a", "b", "c"]
            .into_iter()
            .map(|id| Etape {
                id: id.into(),
                nom: id.into(),
                legende: String::from("Action"),
                source: INTERNE.into(),
                capture: Capture::nouvelle(None, b"png", id.as_bytes()),
                etat: Etat::ARevoir,
                approbation: None,
                masque_verifie: None,
                conflit: false,
                ajout: None,
                zone: None,
                parcours: Parcours::default(),
            })
            .collect();
        Guide {
            format: FORMAT.into(),
            version: VERSION,
            id: "notice".into(),
            revision: "v1".into(),
            parent: None,
            date: String::new(),
            titre: "Test".into(),
            titres: Default::default(),
            terme: "Étape".into(),
            fusion: None,
            etapes,
            approbation: None,
        }
    }
    fn choix(texte: &str, vers: Option<&str>) -> Choix {
        Choix {
            libelle: texte.into(),
            vers: vers.map(str::to_owned),
            image: None,
        }
    }
    /// Un numéro que la 1.0.2 ne relevait pas fermait tout le guide, le jour où on l'a relevé. Il
    /// s'ouvre, la traduction est à revoir, et rien de sensible ne s'écrit de nouveau.
    #[test]
    fn un_guide_s_ouvre_meme_si_un_texte_se_releve_depuis() {
        use super::super::langues::Traduction;
        let mut g = notice();
        let t = Traduction {
            consigne: "Appelez le 02/123.45.67".into(),
            ..Default::default()
        };
        g.etapes[0].parcours.traductions.insert("fr".into(), t);
        let mut lu = Guide::lire(&serde_json::to_string(&g).unwrap()).unwrap();
        let info = lu.etapes[0].clone();
        let t = lu.etapes[0].parcours.traductions.get_mut("fr").unwrap();
        assert!(t.sensible() && !t.valide("fr", &info));
        assert!(lu.ecrire().is_err());
        t_corrigee(&mut lu);
        assert!(lu.ecrire().is_ok());
    }
    fn t_corrigee(g: &mut Guide) {
        let t = g.etapes[0].parcours.traductions.get_mut("fr").unwrap();
        t.consigne = "Appelez l’accueil".into();
    }
    #[test]
    fn un_parcours_avec_reprise_se_relie_apres_deplacement_et_refuse_les_impasses() {
        let mut g = notice();
        g.etapes[0].parcours.choix = vec![
            choix("Fichier prêt", Some("c")),
            choix("Accès refusé", Some("b")),
        ];
        g.etapes[1].parcours.choix = vec![choix("Recommencer", Some("a")), choix("Quitter", None)];
        g.etapes[2].parcours.choix = vec![choix("Fermer", None)];
        for e in &mut g.etapes {
            assert!(e.valider());
        }
        assert!(g.approuver());
        let mut g = Guide::lire(&g.ecrire().unwrap()).unwrap();
        assert!(g.valide());
        g.etapes.swap(1, 2);
        assert!(g.verifier_parcours().is_ok());
        assert!(!g.valide());
        assert!(g.plan().texte.contains("Fichier prêt → Étape 2"));
        assert!(g.plan().texte.contains("résultat non vérifié"));
        g.etapes[2].parcours.choix = vec![choix("Recommencer", Some("b"))];
        assert_eq!(g.verifier_parcours(), Err((2, Probleme::Boucle)));
        g.etapes.pop();
        assert_eq!(g.verifier_parcours(), Err((0, Probleme::Destination)));
        g.etapes[0].parcours.choix = vec![choix("Terminer", None)];
        assert_eq!(g.verifier_parcours(), Err((1, Probleme::Inaccessible)));
        g.etapes[0].parcours.facultative = true;
        assert!(g.verifier_parcours().is_ok());
    }
    #[test]
    fn un_resultat_verifie_ne_survit_pas_au_remplacement_de_son_image() {
        let mut g = notice();
        g.etapes[0].parcours.image = Some(Reference::de(&g.etapes[1]));
        g.etapes[0].parcours.observation = Observation::EnCours;
        assert!(g.plan().texte.contains("En cours, résultat non vérifié"));
        for e in &mut g.etapes {
            e.valider();
        }
        assert!(g.approuver());
        g.etapes[1].capture.rendu = "autre".into();
        g.etapes[1].valider();
        assert!(!g.approuver());
        assert_eq!(g.verifier_parcours(), Err((0, Probleme::Reference)));
    }
    #[test]
    fn la_version_lineaire_conserve_son_approbation_et_son_markdown() {
        let mut g = notice();
        g.version = 1;
        for e in &mut g.etapes {
            e.valider();
        }
        assert!(g.approuver());
        let texte = g.ecrire().unwrap();
        assert!(!texte.contains("parcours"));
        let g = Guide::lire(&texte).unwrap();
        assert!(g.valide());
        assert_eq!(
            g.plan().texte,
            crate::mode_operatoire("Test", "Étape", &["Action"; 3]).texte
        );
    }
}
