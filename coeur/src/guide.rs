//! Dossier de travail privé d'un guide. Le manifeste ne contient aucun chemin
//! vers les fichiers à exporter. Chaque nom de sortie vient du rang courant.
//! Le lien à la source vivante est indépendant de l'instantané de la révision.
pub mod fusion;
pub mod langues;
pub mod parcours;
mod renvois;
use crate::{Document, ModeOperatoire, empreinte_sha256, mode_operatoire};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub const FORMAT: &str = "capture-craft/guide";
pub const VERSION: u32 = 2;
/// Un guide où une langue a sa propre image. Les autres gardent la version 2, qu'une
/// application plus ancienne sait lire.
pub const VERSION_DES_ECRANS: u32 = 3;
/// Un guide dont le titre est traduit.
pub const VERSION_DES_TITRES: u32 = 4;
/// Une nouvelle prise approuvée ne dépend plus de la capture remplacée.
pub const INTERNE: &str = "@revision";
pub const MANIFESTE: &str = "guide.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guide {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub revision: String,
    pub parent: Option<String>,
    pub date: String,
    pub titre: String,
    /// Le titre dans les autres langues, par code. `titre` reste celui d'origine.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub titres: BTreeMap<String, langues::TitreTraduit>,
    pub terme: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fusion: Option<fusion::Fusion>,
    pub etapes: Vec<Etape>,
    /// L'accord porte sur le titre, l'ordre et toutes les décisions individuelles.
    pub approbation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Etape {
    pub id: String,
    pub nom: String,
    pub legende: String,
    pub source: PathBuf,
    pub capture: Capture,
    pub etat: Etat,
    pub approbation: Option<String>,
    pub masque_verifie: Option<String>,
    pub conflit: bool,
    pub ajout: Option<String>,
    pub zone: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "parcours::Parcours::vide")]
    pub parcours: parcours::Parcours,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    pub origine: String,
    pub document: Option<String>,
    pub rendu: String,
    pub masques: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    Inchangee,
    ARevoir,
    NonVerifiee,
    Confidentialite,
    Validee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Motif {
    SourceAbsente,
    SourceModifiee,
    InstantaneInvalide,
    MasqueAControler,
    ConflitDeTexte,
    VerificationRequise,
    AccordPerime,
    AucuneValidation,
}

/// Déplacer un document et son PNG dans un autre projet ne change pas
/// l'identité de son contenu. Les annotations et la provenance, elles, comptent.
pub fn identite(document: &Document) -> String {
    let mut d = document.clone();
    d.origine.fichier = "origine.png".into();
    empreinte_sha256(d.ecrire().as_bytes())
}

fn marque<T: Serialize>(v: &T) -> String {
    empreinte_sha256(&serde_json::to_vec(v).expect("contenu JSON du guide"))
}

pub fn identifiant_valide(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

impl Capture {
    pub fn nouvelle(d: Option<&Document>, original: &[u8], rendu: &[u8]) -> Self {
        Self {
            origine: empreinte_sha256(original),
            document: d.map(identite),
            rendu: empreinte_sha256(rendu),
            masques: d.map_or(0, |d| {
                d.annotations.iter().filter(|a| a.est_un_masque()).count()
            }),
        }
    }
    pub fn verifier(&self, d: Option<&Document>, original: &[u8], rendu: &[u8]) -> bool {
        if d.is_some_and(|d| d.origine.verifier(original).is_err()) {
            return false;
        }
        *self == Self::nouvelle(d, original, rendu)
    }
}

impl Etape {
    fn identite(&self) -> String {
        let initiale = marque(&(
            &self.id,
            &self.legende,
            &self.capture,
            &self.ajout,
            &self.zone,
        ));
        if self.parcours.vide() {
            initiale
        } else {
            marque(&(&initiale, &self.parcours))
        }
    }
    pub fn masque_a_controler(&self) -> bool {
        self.capture.masques > 0
            && self.masque_verifie.as_ref() != Some(&marque(&(&self.id, &self.capture)))
    }
    pub fn verifier_masques(&mut self) {
        self.masque_verifie = Some(marque(&(&self.id, &self.capture)));
        self.etat = Etat::ARevoir;
        self.approbation = None;
    }
    pub fn valider(&mut self) -> bool {
        if self.masque_a_controler() || self.conflit || self.etat == Etat::NonVerifiee {
            return false;
        }
        self.etat = Etat::Validee;
        self.approbation = Some(self.identite());
        true
    }
    /// L'étape reprise d'une version validée. Tant que son image, sa consigne et ses masques
    /// sont ceux de cette version, elle est inchangée : la revoir n'apprendrait rien.
    pub fn reprendre(&mut self) {
        if self.etat == Etat::Validee && self.analyser(None).1.is_none() {
            self.etat = Etat::Inchangee;
        }
    }
    pub fn rouvrir(&mut self) {
        self.approbation = None;
        self.etat = Etat::ARevoir;
    }
    pub fn analyser(&self, incident: Option<Motif>) -> (Etat, Option<Motif>) {
        if let Some(m) = incident {
            let etat = match m {
                Motif::SourceModifiee if self.capture.masques > 0 => Etat::Confidentialite,
                Motif::SourceModifiee => Etat::ARevoir,
                _ => Etat::NonVerifiee,
            };
            return (etat, Some(m));
        }
        if self.masque_a_controler() || self.etat == Etat::Confidentialite {
            return (Etat::Confidentialite, Some(Motif::MasqueAControler));
        }
        if self.conflit {
            return (Etat::ARevoir, Some(Motif::ConflitDeTexte));
        }
        if self.etat == Etat::NonVerifiee {
            return (Etat::NonVerifiee, Some(Motif::VerificationRequise));
        }
        if self.approbation.as_ref() == Some(&self.identite())
            && matches!(self.etat, Etat::Validee | Etat::Inchangee)
        {
            return (self.etat, None);
        }
        (
            Etat::ARevoir,
            Some(if self.approbation.is_some() {
                Motif::AccordPerime
            } else {
                Motif::AucuneValidation
            }),
        )
    }
}

impl Guide {
    /// Un texte sensible n'y ferme rien : le détecteur apprend d'une version à l'autre, et un
    /// guide écrit avant resterait fermé. Sa traduction est à revoir ([`langues::Traduction::valide`]),
    /// et [`Guide::ecrire`] la refuse.
    pub fn lire(texte: &str) -> Result<Self, String> {
        let g: Self = serde_json::from_str(texte).map_err(|_| "guide illisible")?;
        let mut vus = BTreeSet::new();
        if g.format != FORMAT
            || !match g.version {
                1 => g.titres.is_empty() && g.etapes.iter().all(|e| e.parcours.vide()),
                VERSION => g.titres.is_empty() && g.ecrans().next().is_none(),
                VERSION_DES_ECRANS => g.titres.is_empty(),
                v => v == VERSION_DES_TITRES,
            }
            || !identifiant_valide(&g.id)
            || !identifiant_valide(&g.revision)
            || g.parent.as_deref().is_some_and(|p| !identifiant_valide(p))
            || g.etapes.is_empty()
            || g.titres
                .keys()
                .any(|code| !langues::LANGUES.contains(&code.as_str()))
            || g.etapes.iter().any(|e| {
                !identifiant_valide(&e.id)
                    || !vus.insert(e.id.to_ascii_lowercase())
                    || e.source.as_os_str().is_empty()
                    || e.parcours
                        .traductions
                        .keys()
                        .any(|code| !langues::LANGUES.contains(&code.as_str()))
            })
        {
            return Err("guide invalide ou version inconnue".into());
        }
        Ok(g)
    }

    /// Les images propres à une langue, avec leur étape et leur code.
    pub fn ecrans(&self) -> impl Iterator<Item = (&Etape, &str, &langues::Ecran)> {
        self.etapes.iter().flat_map(|e| {
            let traductions = e.parcours.traductions.iter();
            traductions.filter_map(move |(code, t)| Some((e, code.as_str(), t.ecran.as_ref()?)))
        })
    }

    pub fn ecrire(&self) -> Result<String, String> {
        let mut g = self.clone();
        if g.version >= VERSION {
            g.version = if !g.titres.is_empty() {
                VERSION_DES_TITRES
            } else if g.ecrans().next().is_some() {
                VERSION_DES_ECRANS
            } else {
                VERSION
            };
        }
        let mut traductions = g
            .etapes
            .iter()
            .flat_map(|e| e.parcours.traductions.values());
        if traductions.any(langues::Traduction::sensible)
            || g.titres.values().any(langues::TitreTraduit::sensible)
        {
            return Err("une traduction porte une donnée sensible".into());
        }
        let texte = serde_json::to_string_pretty(&g).map_err(|e| e.to_string())?;
        Self::lire(&texte)?;
        Ok(texte)
    }

    fn identite(&self) -> String {
        let initiale = marque(&(
            &self.id,
            &self.revision,
            &self.parent,
            &self.titre,
            &self.terme,
            &self.etapes,
        ));
        let initiale = match &self.fusion {
            Some(f) => marque(&(&initiale, f)),
            None => initiale,
        };
        // Sans titre traduit, l'empreinte reste celle d'avant : l'accord donné tient.
        if self.titres.is_empty() {
            initiale
        } else {
            marque(&(&initiale, &self.titres))
        }
    }

    pub fn texte_verifie(&self) -> bool {
        self.fusion
            .as_ref()
            .is_none_or(|f| f.prete(&self.plan_brut()))
    }

    pub fn approuver(&mut self) -> bool {
        if self.verifier_parcours().is_err()
            || !self.texte_verifie()
            || self.etapes.is_empty()
            || self.etapes.iter().any(|e| e.analyser(None).1.is_some())
        {
            return false;
        }
        self.approbation = Some(self.identite());
        true
    }

    pub fn valide(&self) -> bool {
        self.verifier_parcours().is_ok()
            && self.texte_verifie()
            && self.approbation.as_ref() == Some(&self.identite())
            && !self.etapes.is_empty()
            && self.etapes.iter().all(|e| e.analyser(None).1.is_none())
    }

    pub fn plan(&self) -> ModeOperatoire {
        let mut plan = self.plan_brut();
        if let Some(f) = &self.fusion
            && f.prete(&plan)
        {
            plan.texte = f.texte();
        }
        plan
    }
    pub fn plan_brut(&self) -> ModeOperatoire {
        let legendes: Vec<_> = self.etapes.iter().map(|e| self.consigne(e)).collect();
        let mut p = mode_operatoire(&self.titre, &self.terme, &legendes);
        // Les blocs Markdown que l'auteur a acceptés suivent leur étape,
        // y compris si plusieurs légendes ou images sont identiques.
        for (e, image) in self.etapes.iter().zip(&p.images).rev() {
            if let Some(ajout) = &e.ajout
                && !ajout.is_empty()
                && let Some(fin) = p.texte.rfind(&format!("]({image})\n"))
            {
                p.texte
                    .insert_str(fin + image.len() + 4, &format!("\n{ajout}\n"));
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn exemple() -> Guide {
        let e = Etape {
            id: "e1".into(),
            nom: "Capture".into(),
            legende: "Essayer".into(),
            source: "abc.json".into(),
            capture: Capture {
                origine: "a".into(),
                document: Some("d".into()),
                rendu: "p".into(),
                masques: 1,
            },
            etat: Etat::ARevoir,
            approbation: None,
            masque_verifie: None,
            conflit: false,
            parcours: Default::default(),
            ajout: None,
            zone: None,
        };
        Guide {
            format: FORMAT.into(),
            version: VERSION,
            id: "g1".into(),
            revision: "r1".into(),
            parent: None,
            date: String::new(),
            titre: "Test".into(),
            titres: Default::default(),
            terme: "Étape".into(),
            fusion: None,
            etapes: vec![e],
            approbation: None,
        }
    }

    fn traduit(langue: &str, texte: &str, origine: &str) -> langues::TitreTraduit {
        let mut t = langues::TitreTraduit {
            texte: texte.into(),
            accord: None,
        };
        assert!(t.valider(langue, origine));
        t
    }

    fn traduite_en_allemand() -> Guide {
        let mut g = exemple();
        g.etapes[0].capture.masques = 0;
        let mut t = langues::Traduction {
            application: "de".into(),
            consigne: "Klicke".into(),
            description: "Knopf".into(),
            ..Default::default()
        };
        assert!(t.valider("de", &g.etapes[0]));
        g.etapes[0].parcours.traductions.insert("de".into(), t);
        g
    }

    #[test]
    fn le_titre_traduit_sort_a_la_place_de_celui_d_origine() {
        let mut g = traduite_en_allemand();
        g.titres
            .insert("de".into(), traduit("de", "Prüfung", "Test"));
        let l = g.lecture(Some("de")).unwrap();
        assert_eq!(l.guide.titre, "Prüfung");
        assert!(l.plan.texte.starts_with("# Prüfung\n"), "{}", l.plan.texte);
        assert_eq!(g.lecture(Some("original")).unwrap().guide.titre, "Test");
        assert!(g.titres_a_traduire().is_empty());
    }

    /// Sans traduction validée de ce titre-là, celui d'origine sert, et la langue est nommée.
    #[test]
    fn un_titre_non_traduit_se_signale_et_l_original_sert() {
        let mut g = traduite_en_allemand();
        let verifier = |g: &Guide| {
            assert_eq!(g.titres_a_traduire(), ["de"]);
            let l = g
                .lecture(Some("de"))
                .expect("le titre ne ferme pas l'export");
            assert!(l.plan.texte.starts_with("# Test") || l.plan.texte.starts_with("# Autre"));
            assert_eq!(l.guide.titre, g.titre);
        };
        verifier(&g);
        let brouillon = langues::TitreTraduit {
            texte: "Prüfung".into(),
            accord: None,
        };
        g.titres.insert("de".into(), brouillon);
        verifier(&g);
        g.titres
            .insert("de".into(), traduit("de", "Prüfung", "Test"));
        g.titre = "Autre".into();
        verifier(&g);
    }

    #[test]
    fn le_titre_traduit_entre_dans_la_validation_et_dans_la_version() {
        let mut g = traduite_en_allemand();
        assert!(g.etapes[0].valider() && g.approuver());
        g.titres
            .insert("de".into(), traduit("de", "Prüfung", "Test"));
        assert!(!g.valide(), "l'accord ne portait pas ce titre");
        assert!(g.approuver());
        let ecrit = g.ecrire().unwrap();
        assert!(ecrit.contains("\"version\": 4"), "{ecrit}");
        assert_eq!(Guide::lire(&ecrit).unwrap().titres, g.titres);
        for ancienne in ["\"version\": 2", "\"version\": 3"] {
            assert!(Guide::lire(&ecrit.replace("\"version\": 4", ancienne)).is_err());
        }
        assert!(
            Guide::lire(&ecrit.replace("\"de\": {\n      \"texte", "\"xx\": {\n      \"texte"))
                .is_err()
        );
        g.titres.get_mut("de").unwrap().texte = "jean.dupont@example.com".into();
        assert!(g.ecrire().is_err());
    }

    /// Écrit et validé par la 1.1.0 : il se rouvre tel quel, et reste validé.
    #[test]
    fn un_guide_de_la_1_1_0_se_rouvre_sans_changement() {
        let ecrit = include_str!("../tests/donnees/guide-1.1.0.json");
        let g = Guide::lire(ecrit).unwrap();
        assert!(g.valide() && g.titres.is_empty());
        assert_eq!(g.ecrire().unwrap(), ecrit);
    }

    #[test]
    fn une_validation_est_liee_a_son_image_sa_legende_et_sa_version() {
        let mut g = exemple();
        assert!(!g.etapes[0].valider());
        g.etapes[0].verifier_masques();
        assert!(g.etapes[0].valider());
        assert!(g.approuver());
        let mut g = Guide::lire(&g.ecrire().unwrap()).unwrap();
        assert!(g.valide());
        g.etapes[0].legende.push('!');
        assert!(!g.valide());
        assert!(!g.approuver());
        assert!(g.etapes[0].valider());
        assert!(g.approuver());
        g.etapes[0].capture.document = Some("nouveau masque".into());
        assert!(g.etapes[0].masque_a_controler());
        assert!(!g.approuver());
        assert_eq!(
            g.etapes[0].analyser(Some(Motif::SourceAbsente)).0,
            Etat::NonVerifiee
        );
    }

    #[test]
    fn deux_etapes_de_meme_source_restent_distinctes() {
        let mut g = exemple();
        g.etapes.push(g.etapes[0].clone());
        assert!(g.ecrire().is_err());
        g.etapes[1].id = "e2".into();
        g.etapes[1].ajout = Some("Voir [les options](#options).".into());
        assert!(g.ecrire().is_ok());
        g.etapes.reverse();
        assert!(
            g.plan()
                .texte
                .contains("(01.png)\n\nVoir [les options](#options).\n")
        );
        g.etapes[0].id = "../sortie".into();
        assert!(g.ecrire().is_err());
    }

    /// L'écran allemand ne sert qu'à l'allemand : ni étape de plus, ni image changée ailleurs.
    #[test]
    fn une_langue_a_son_image_sans_etape_de_plus() {
        let mut g = exemple();
        g.etapes[0].capture.masques = 0;
        let mut texte = serde_json::to_value(&g).unwrap();
        let traduction = |ecran: serde_json::Value| {
            serde_json::json!({ "application": "de", "consigne": "Klicke",
                "description": "Knopf", "ecran": ecran })
        };
        texte["version"] = 3.into();
        texte["etapes"][0]["parcours"] = serde_json::json!({ "traductions": {
            "en": traduction(serde_json::Value::Null),
            "de": traduction(serde_json::json!({ "nom": "Rechnungen", "masque_verifie": null,
                "capture": { "origine": "o", "document": null, "rendu": "r-de", "masques": 1 } })),
        } });
        let mut g = Guide::lire(&texte.to_string()).unwrap();
        let info = g.etapes[0].clone();
        let langues = &mut g.etapes[0].parcours.traductions;
        assert!(langues.get_mut("en").unwrap().valider("en", &info));
        let de = langues.get_mut("de").unwrap();
        assert!(!de.valider("de", &info), "ses masques attendent");
        de.ecran.as_mut().unwrap().verifier_masques();
        assert!(de.valider("de", &info));
        let images = |code| {
            let l = g.lecture(Some(code)).unwrap();
            assert_eq!(l.plan.images, ["01.png"]);
            (l.images.into_iter())
                .map(|i| (i.dossier, i.capture.rendu))
                .collect::<Vec<_>>()
        };
        assert_eq!(images("en"), [("e1".into(), "p".into())]);
        assert_eq!(images("de"), [("e1/de".into(), "r-de".into())]);

        // Une application plus ancienne ne sait pas lire cette image : la version le dit.
        let ecrit = g.ecrire().unwrap();
        assert!(ecrit.contains("\"version\": 3"));
        assert_eq!(Guide::lire(&ecrit).unwrap().etapes, g.etapes);
        assert!(Guide::lire(&ecrit.replace("\"version\": 3", "\"version\": 2")).is_err());
        // Un guide qui ne s'en sert pas garde sa version, et se lit donc partout.
        let langues = &mut g.etapes[0].parcours.traductions;
        langues.get_mut("de").unwrap().ecran = None;
        let ecrit = g.ecrire().unwrap();
        assert!(ecrit.contains("\"version\": 2") && !ecrit.contains("ecran"));
    }

    /// Une langue grisée dit quelles étapes l'attendent.
    #[test]
    fn les_etapes_qui_manquent_a_une_langue_se_nomment() {
        let mut g = exemple();
        for id in ["e2", "e3"] {
            let mut e = g.etapes[0].clone();
            e.id = id.into();
            g.etapes.push(e);
        }
        assert_eq!(g.a_traduire("de"), [0, 1, 2]);
        for i in [0, 2] {
            let mut t = langues::Traduction {
                application: "de".into(),
                consigne: "Klicke".into(),
                description: "Knopf".into(),
                ..Default::default()
            };
            assert!(t.valider("de", &g.etapes[i]));
            let langues = &mut g.etapes[i].parcours.traductions;
            langues.insert("de".into(), t);
        }
        assert_eq!(g.a_traduire("de"), [1]);
        // Une étape remaniée après coup n'est plus traduite.
        g.etapes[2].legende.push('!');
        assert_eq!(g.a_traduire("de"), [1, 2]);
    }
    #[test]
    fn le_texte_manuel_et_les_liens_suivent_les_identifiants() {
        let mut g = exemple();
        g.etapes[0].legende = "Exporter la liste.".into();
        let mut e = g.etapes[0].clone();
        e.id = "e2".into();
        e.legende = "Terminer".into();
        g.etapes.push(e);
        let manuel = g.plan().texte.replace(
            "Exporter la liste.",
            "Exporter la liste.\n\nVoir le [CSV](#csv).",
        );
        let mut suite = g.clone();
        suite.etapes[0].legende = "Télécharger la liste.".into();
        suite.etapes.reverse();
        let mut f = fusion::Fusion::nouvelle("README.md".into(), &manuel, &g, &suite);
        assert!(f.blocs.iter().all(|b| !b.conflit));
        assert!(!f.prete(&suite.plan_brut()));
        for b in &mut f.blocs {
            b.resolu = true;
        }
        suite.fusion = Some(f);
        let texte = suite.plan().texte;
        assert!(texte.contains(
            "## Étape 2\n\nTélécharger la liste.\n\nVoir le [CSV](#csv).\n\n![Étape 2](02.png)"
        ));
        suite.etapes[0].legende.push('!');
        assert!(!suite.texte_verifie());
        let modifie = manuel.replace("01.png", "autre.png");
        let manuel = fusion::Fusion::nouvelle("README.md".into(), &modifie, &g, &suite);
        assert!(manuel.blocs[0].conflit && !manuel.blocs[0].resolu);
    }
}
