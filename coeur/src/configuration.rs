//! La configuration de l'outil : ce que l'utilisateur règle une fois, et qui vaut pour toutes
//! ses captures — aujourd'hui le filigrane (issue #21).
//!
//! Elle s'écrit dans un seul fichier JSON, qui contient tout ce qu'il règle, logo compris, et
//! se copie tel quel d'une machine à l'autre (ADR 0019). Comme le document (ADR 0005), elle
//! refuse ce qu'elle ne connaît pas : un réglage ignoré en silence pourrait être celui qui
//! pose le filigrane.

use serde::{Deserialize, Serialize};

use crate::{Erreur, Filigrane, FiligranePret};

/// Ce que porte le champ `format` de toute configuration.
pub const FORMAT_CONFIGURATION: &str = "capture-craft/configuration";
/// La version du format de la configuration que ce code écrit, et la seule qu'il lit.
pub const VERSION_CONFIGURATION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub format: String,
    pub version: u32,
    pub filigrane: ReglageDuFiligrane,
}

/// Le filigrane, et les sorties de l'image qui le portent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReglageDuFiligrane {
    /// Sur l'image copiée dans le presse-papiers : depuis la vignette, la bibliothèque,
    /// l'éditeur.
    pub a_la_copie: bool,
    /// Sur l'image enregistrée : l'image visible de la bibliothèque — celle que le
    /// glisser-déposer emporte — et l'image exportée.
    pub a_l_enregistrement: bool,
    pub dessin: Filigrane,
}

/// Une sortie de l'image hors de l'outil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortieDeLImage {
    Copie,
    Enregistrement,
}

impl Default for Configuration {
    /// Aucun filigrane posé nulle part.
    fn default() -> Self {
        Configuration {
            format: FORMAT_CONFIGURATION.into(),
            version: VERSION_CONFIGURATION,
            filigrane: ReglageDuFiligrane::default(),
        }
    }
}

/// Ce qu'il faut pour lire `format` et `version` avant le reste : une configuration d'une
/// version plus récente se dit telle, plutôt que « champ inconnu ».
#[derive(Deserialize)]
struct Entete {
    format: String,
    version: u32,
}

impl Configuration {
    /// Lit une configuration, et vérifie que tout ce qu'elle règle se fait.
    pub fn lire(json: &str) -> Result<Configuration, Erreur> {
        let illisible = |m: String| Erreur::Configuration(m);
        let entete: Entete = serde_json::from_str(json).map_err(|e| illisible(e.to_string()))?;
        if entete.format != FORMAT_CONFIGURATION {
            return Err(illisible(format!(
                "le champ « format » vaut « {} », attendu « {FORMAT_CONFIGURATION} »",
                entete.format
            )));
        }
        if entete.version != VERSION_CONFIGURATION {
            return Err(illisible(format!(
                "version {} du format, inconnue de cet outil (il lit la version \
                 {VERSION_CONFIGURATION}) : elle n'est pas appliquée, plutôt qu'appliquée \
                 sans ce que cette version y a ajouté",
                entete.version
            )));
        }
        let configuration: Configuration =
            serde_json::from_str(json).map_err(|e| illisible(e.to_string()))?;
        configuration.filigrane.dessin.preparer()?;
        Ok(configuration)
    }

    /// Écrite indentée : elle doit se lire et se comparer sans l'outil.
    pub fn ecrire(&self) -> String {
        let mut json =
            serde_json::to_string_pretty(self).expect("une configuration s'écrit toujours");
        json.push('\n');
        json
    }

    /// Le filigrane que porte cette sortie, prêt à poser ; `None` si elle n'en porte pas —
    /// pas demandé, ou sans rien à poser.
    pub fn filigrane_pour(&self, sortie: SortieDeLImage) -> Result<Option<FiligranePret>, Erreur> {
        let reglage = &self.filigrane;
        let demande = match sortie {
            SortieDeLImage::Copie => reglage.a_la_copie,
            SortieDeLImage::Enregistrement => reglage.a_l_enregistrement,
        };
        if !demande || reglage.dessin.est_vide() {
            return Ok(None);
        }
        reglage.dessin.preparer().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avec_texte(texte: &str) -> Configuration {
        let mut configuration = Configuration::default();
        configuration.filigrane.dessin.texte = texte.into();
        configuration
    }

    #[test]
    fn s_ecrit_et_se_relit() {
        let mut configuration = avec_texte("© YG DevWorks");
        configuration.filigrane.a_la_copie = true;
        let relue = Configuration::lire(&configuration.ecrire()).unwrap();
        assert_eq!(relue, configuration);
    }

    #[test]
    fn par_defaut_aucune_sortie_ne_porte_de_filigrane() {
        let configuration = avec_texte("texte réglé mais pas demandé");
        for sortie in [SortieDeLImage::Copie, SortieDeLImage::Enregistrement] {
            assert!(configuration.filigrane_pour(sortie).unwrap().is_none());
        }
    }

    #[test]
    fn chaque_sortie_suit_son_reglage() {
        let mut configuration = avec_texte("Confidentiel");
        configuration.filigrane.a_l_enregistrement = true;
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Copie)
                .unwrap()
                .is_none()
        );
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Enregistrement)
                .unwrap()
                .is_some()
        );
        // Demandé, mais rien à poser : aucune sortie ne le porte, sans refus.
        configuration.filigrane.dessin.texte.clear();
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Enregistrement)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn refuse_l_inconnu_en_le_disant() {
        let json = Configuration::default().ecrire();
        let plus_recente = json.replace("\"version\": 1", "\"version\": 2");
        let erreur = Configuration::lire(&plus_recente).unwrap_err().to_string();
        assert!(erreur.contains("version 2"), "{erreur}");

        let mut valeur: serde_json::Value = serde_json::from_str(&json).unwrap();
        valeur["raccourci"] = "⇧⌘4".into();
        let erreur = Configuration::lire(&valeur.to_string())
            .unwrap_err()
            .to_string();
        assert!(erreur.contains("raccourci"), "{erreur}");

        let erreur = Configuration::lire(&json.replace("configuration\"", "document\""))
            .unwrap_err()
            .to_string();
        assert!(erreur.contains("format"), "{erreur}");
    }

    /// Un filigrane qui ne se dessine pas rend la configuration illisible dès sa lecture :
    /// il ne manquera pas, plus tard, à une image copiée sans que rien ne le dise.
    #[test]
    fn refuse_un_filigrane_qui_ne_se_dessine_pas() {
        let erreur = Configuration::lire(&avec_texte("中文").ecrire()).unwrap_err();
        assert!(matches!(erreur, Erreur::Filigrane(_)), "{erreur:?}");
    }
}
