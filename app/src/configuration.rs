//! La configuration sur disque — ADR 0019 : un seul fichier JSON, `configuration.json`, dans
//! le dossier de configuration du système. La variable `CAPTURE_CRAFT_CONFIGURATION` en
//! désigne un autre — pour les essais.
//!
//! - macOS : `~/Library/Application Support/Capture-Craft/configuration.json` ;
//! - Windows : `%APPDATA%\Capture-Craft\configuration.json` ;
//! - Linux : `~/.config/Capture-Craft/configuration.json`.
//!
//! Elle est partagée par toutes les fenêtres ([`Partage`]) : les réglages changent l'image
//! que copient la vignette, la bibliothèque et l'éditeur dès qu'on les touche.
//!
//! Les pannes silencieuses gardées ici :
//!
//! - **un filigrane qui manque sans que rien ne le dise** : une configuration illisible ne
//!   pose aucun filigrane, mais chaque sortie le dit ([`Tampon::Inconnu`]) ;
//! - **une configuration perdue** : un fichier illisible n'est jamais écrasé ; le premier
//!   enregistrement le met de côté, sous un autre nom, et le dit.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use ccraft_coeur::{Configuration, FiligranePret, ImageRvba, SortieDeLImage};

use crate::fichiers::ecrire;
use crate::langue::tr;
use crate::textes;

/// La variable qui désigne un autre fichier de configuration.
pub const VARIABLE: &str = "CAPTURE_CRAFT_CONFIGURATION";
/// Le nom du fichier, dans le dossier `Capture-Craft` de la configuration du système.
pub const FICHIER: &str = "configuration.json";

/// Ce qu'une sortie de l'image fait du filigrane.
#[derive(Clone, Debug)]
pub enum Tampon {
    /// Elle n'en porte pas.
    Aucun,
    /// Elle porte celui-ci.
    Filigrane(Arc<FiligranePret>),
    /// La configuration est illisible : on ne sait pas si un filigrane est demandé. L'image
    /// sort sans, et chaque sortie le dit — la raison est ici.
    Inconnu(String),
}

impl Tampon {
    /// Le filigrane à poser, s'il y en a un : ce que le rendu d'un document reçoit, pour le
    /// poser sur la capture, sous son cadre (`aplatir_avec`, ADR 0020).
    pub fn filigrane(&self) -> Option<&FiligranePret> {
        match self {
            Tampon::Filigrane(pret) => Some(pret),
            Tampon::Aucun | Tampon::Inconnu(_) => None,
        }
    }

    /// Pose le filigrane, s'il y en a un, sur une image **sans document** — qui n'a donc
    /// pas de cadre. Une image qui a son document passe par le rendu ([`Tampon::filigrane`]).
    pub fn poser(&self, image: &ImageRvba) -> Result<ImageRvba, String> {
        match self {
            Tampon::Filigrane(pret) => pret
                .poser(image)
                .map_err(|e| (tr().configuration.filigrane_ne_se_pose_pas)(&e.to_string())),
            Tampon::Aucun | Tampon::Inconnu(_) => Ok(image.clone()),
        }
    }

    /// Deux tampons qui donnent la même image : une image déjà rendue pour l'un sert à
    /// l'autre.
    pub fn meme_image(&self, autre: &Tampon) -> bool {
        match (self, autre) {
            (Tampon::Filigrane(a), Tampon::Filigrane(b)) => Arc::ptr_eq(a, b),
            (Tampon::Filigrane(_), _) | (_, Tampon::Filigrane(_)) => false,
            _ => true,
        }
    }

    /// Ce que le message d'une sortie doit ajouter : « avec le filigrane », ou pourquoi il
    /// manque. `None` quand aucun n'est demandé.
    pub fn note(&self) -> Option<String> {
        match self {
            Tampon::Aucun => None,
            Tampon::Filigrane(_) => Some(tr().commun.avec_le_filigrane.into()),
            Tampon::Inconnu(raison) => Some((tr().commun.sans_filigrane)(raison)),
        }
    }

    /// La sortie se fait sans le filigrane qu'on ne sait pas lire : son message est un
    /// avertissement.
    pub fn alerte(&self) -> bool {
        matches!(self, Tampon::Inconnu(_))
    }
}

/// Ajoute la note d'un tampon à un message : « Copiée, avec le filigrane : colle-la… ».
pub fn avec_note(debut: &str, tampon: &Tampon, fin: &str) -> String {
    match tampon.note() {
        Some(note) => format!("{debut}, {note}{fin}"),
        None => format!("{debut}{fin}"),
    }
}

struct Etat {
    fichier: Result<PathBuf, String>,
    /// La configuration en vigueur : celle du fichier, ou celle des réglages depuis.
    configuration: Configuration,
    /// Pourquoi le fichier ne se lit pas, tant qu'aucun réglage ne l'a remplacé.
    illisible: Option<String>,
    copie: Tampon,
    enregistrement: Tampon,
    /// Change à chaque nouvelle configuration : ce qui a été rendu avec une autre est à
    /// refaire.
    generation: u64,
}

impl Etat {
    fn installer(&mut self, configuration: Configuration) -> Result<(), String> {
        let tampon = |sortie| -> Result<Option<FiligranePret>, String> {
            configuration
                .filigrane_pour(sortie)
                .map_err(|e| e.to_string())
        };
        let copie = tampon(SortieDeLImage::Copie)?;
        let enregistrement = tampon(SortieDeLImage::Enregistrement)?;
        // Un seul filigrane préparé quand les deux sorties le portent : la copie reprend
        // alors l'image visible déjà rendue (voir `Tampon::meme_image`).
        let (copie, enregistrement) = match (copie, enregistrement) {
            (Some(pret), Some(_)) => {
                let pret = Arc::new(pret);
                (
                    Tampon::Filigrane(Arc::clone(&pret)),
                    Tampon::Filigrane(pret),
                )
            }
            (copie, enregistrement) => (
                copie.map_or(Tampon::Aucun, |p| Tampon::Filigrane(Arc::new(p))),
                enregistrement.map_or(Tampon::Aucun, |p| Tampon::Filigrane(Arc::new(p))),
            ),
        };
        self.configuration = configuration;
        self.copie = copie;
        self.enregistrement = enregistrement;
        self.generation += 1;
        Ok(())
    }
}

/// La configuration, partagée entre la chaîne et ses fenêtres.
#[derive(Clone)]
pub struct Partage(Arc<Mutex<Etat>>);

/// Le fichier de configuration de l'utilisateur, ou celui que désigne la variable.
pub fn fichier_du_systeme() -> Result<PathBuf, String> {
    if let Some(chemin) = std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(chemin));
    }
    let dossier = dirs::config_dir().ok_or(tr().configuration.dossier_inconnu)?;
    Ok(dossier.join("Capture-Craft").join(FICHIER))
}

/// La langue que choisit le fichier de configuration de l'utilisateur, s'il se lit. À
/// demander avant de lire le [`Partage`] : lui compose ses messages en le lisant, et ils
/// doivent l'être dans la langue de l'application, qui n'est fixée qu'ensuite (ADR 0025).
pub fn langue_choisie() -> Option<String> {
    let fichier = fichier_du_systeme().ok()?;
    lire(&fichier).ok()?.langue
}

/// Lit la configuration. Un fichier absent est la configuration par défaut : rien n'a
/// encore été réglé.
fn lire(fichier: &Path) -> Result<Configuration, String> {
    match fs::read_to_string(fichier) {
        Ok(json) => Configuration::lire(&json).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Configuration::default()),
        Err(e) => Err(textes::deux_points(fichier.display(), e)),
    }
}

impl Partage {
    pub fn du_systeme() -> Partage {
        Partage::depuis(fichier_du_systeme())
    }

    pub fn depuis(fichier: Result<PathBuf, String>) -> Partage {
        let mut etat = Etat {
            fichier,
            configuration: Configuration::default(),
            illisible: None,
            copie: Tampon::Aucun,
            enregistrement: Tampon::Aucun,
            generation: 0,
        };
        let lue = match &etat.fichier {
            Ok(fichier) => lire(fichier).map_err(|e| format!("{e} ({})", fichier.display())),
            Err(e) => Err(e.clone()),
        };
        match lue.and_then(|c| etat.installer(c)) {
            Ok(()) => {}
            Err(raison) => {
                let raison = (tr().configuration.illisible)(&raison);
                etat.copie = Tampon::Inconnu(raison.clone());
                etat.enregistrement = Tampon::Inconnu(raison.clone());
                etat.illisible = Some(raison);
            }
        }
        Partage(Arc::new(Mutex::new(etat)))
    }

    fn etat(&self) -> MutexGuard<'_, Etat> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Ce que fait du filigrane cette sortie de l'image.
    pub fn tampon(&self, sortie: SortieDeLImage) -> Tampon {
        let etat = self.etat();
        match sortie {
            SortieDeLImage::Copie => etat.copie.clone(),
            SortieDeLImage::Enregistrement => etat.enregistrement.clone(),
        }
    }

    pub fn generation(&self) -> u64 {
        self.etat().generation
    }

    pub fn configuration(&self) -> Configuration {
        self.etat().configuration.clone()
    }

    /// Pourquoi le fichier ne se lit pas, tant qu'aucun réglage ne l'a remplacé.
    pub fn illisible(&self) -> Option<String> {
        self.etat().illisible.clone()
    }

    pub fn fichier(&self) -> Result<PathBuf, String> {
        self.etat().fichier.clone()
    }

    /// Met cette configuration en vigueur, sans l'écrire. Refusée si son filigrane ne se
    /// dessine pas : celle d'avant reste.
    pub fn appliquer(&self, configuration: Configuration) -> Result<(), String> {
        let mut etat = self.etat();
        etat.installer(configuration)?;
        etat.illisible = None;
        Ok(())
    }

    /// Écrit la configuration en vigueur. Un fichier illisible qui serait remplacé est
    /// d'abord mis de côté : rend son nouveau nom, pour qu'on le dise.
    pub fn enregistrer(&self) -> Result<Option<PathBuf>, String> {
        let (fichier, json) = {
            let etat = self.etat();
            (etat.fichier.clone()?, etat.configuration.ecrire())
        };
        if let Some(dossier) = fichier.parent() {
            fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        }
        let mise_de_cote = match fs::read_to_string(&fichier) {
            Ok(ancien) if Configuration::lire(&ancien).is_err() => {
                let cote = (1..)
                    .map(|n| {
                        fichier.with_file_name(match n {
                            1 => "configuration illisible.json".to_owned(),
                            n => format!("configuration illisible {n}.json"),
                        })
                    })
                    .find(|c| !c.exists())
                    .expect("un nom libre finit par se trouver");
                fs::rename(&fichier, &cote).map_err(|e| {
                    (tr().configuration.pas_mise_de_cote)(
                        &fichier.display().to_string(),
                        &e.to_string(),
                    )
                })?;

                Some(cote)
            }
            _ => None,
        };
        ecrire(&fichier, json.as_bytes())?;
        Ok(mise_de_cote)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::Configuration;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-configuration-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn avec_filigrane(copie: bool, enregistrement: bool) -> Configuration {
        let mut c = Configuration::default();
        c.filigrane.a_la_copie = copie;
        c.filigrane.a_l_enregistrement = enregistrement;
        c.filigrane.dessin.texte = "Confidentiel".into();
        c
    }

    #[test]
    fn sans_fichier_aucun_filigrane_et_rien_d_illisible() {
        let d = dossier("absent");
        let partage = Partage::depuis(Ok(d.join(FICHIER)));
        assert!(partage.illisible().is_none());
        assert!(matches!(
            partage.tampon(SortieDeLImage::Copie),
            Tampon::Aucun
        ));
        assert!(!d.join(FICHIER).exists(), "lire n'écrit rien");
    }

    #[test]
    fn une_configuration_enregistree_se_relit() {
        let d = dossier("aller-retour");
        let partage = Partage::depuis(Ok(d.join("sous-dossier").join(FICHIER)));
        partage.appliquer(avec_filigrane(true, false)).unwrap();
        assert_eq!(partage.enregistrer().unwrap(), None);
        let relu = Partage::depuis(Ok(d.join("sous-dossier").join(FICHIER)));
        assert_eq!(relu.configuration(), avec_filigrane(true, false));
        assert!(matches!(
            relu.tampon(SortieDeLImage::Copie),
            Tampon::Filigrane(_)
        ));
        assert!(matches!(
            relu.tampon(SortieDeLImage::Enregistrement),
            Tampon::Aucun
        ));
    }

    /// Les deux sorties qui portent le filigrane partagent le même : la copie reprend
    /// l'image déjà rendue pour l'enregistrement.
    #[test]
    fn deux_sorties_au_meme_filigrane_rendent_la_meme_image() {
        let partage = Partage::depuis(Err("pas de fichier".into()));
        partage.appliquer(avec_filigrane(true, true)).unwrap();
        let (copie, enregistrement) = (
            partage.tampon(SortieDeLImage::Copie),
            partage.tampon(SortieDeLImage::Enregistrement),
        );
        assert!(copie.meme_image(&enregistrement));
        partage.appliquer(avec_filigrane(true, false)).unwrap();
        assert!(
            !partage
                .tampon(SortieDeLImage::Copie)
                .meme_image(&partage.tampon(SortieDeLImage::Enregistrement))
        );
        // Une nouvelle configuration prépare un nouveau filigrane : l'ancien ne vaut plus.
        assert!(!copie.meme_image(&partage.tampon(SortieDeLImage::Copie)));
    }

    /// Un fichier illisible : aucune sortie ne porte de filigrane, chacune le dit ; et le
    /// premier enregistrement le met de côté plutôt que de l'écraser.
    #[test]
    fn un_fichier_illisible_se_dit_et_se_garde() {
        let d = dossier("illisible");
        let fichier = d.join(FICHIER);
        fs::write(
            &fichier,
            "{ \"format\": \"capture-craft/configuration\", \"version\": 9 }",
        )
        .unwrap();
        let partage = Partage::depuis(Ok(fichier.clone()));
        let raison = partage.illisible().expect("illisible");
        assert!(raison.contains("version 9"), "{raison}");
        let copie = partage.tampon(SortieDeLImage::Copie);
        assert!(copie.alerte());
        assert!(copie.note().unwrap().contains("version 9"));

        partage.appliquer(avec_filigrane(false, true)).unwrap();
        assert!(partage.illisible().is_none());
        let cote = partage.enregistrer().unwrap().expect("mis de côté");
        assert_eq!(cote, d.join("configuration illisible.json"));
        assert!(
            fs::read_to_string(&cote)
                .unwrap()
                .contains("\"version\": 9")
        );
        assert_eq!(
            Configuration::lire(&fs::read_to_string(&fichier).unwrap()).unwrap(),
            avec_filigrane(false, true)
        );
    }

    #[test]
    fn un_filigrane_qui_ne_se_dessine_pas_n_est_pas_applique() {
        let partage = Partage::depuis(Err("pas de fichier".into()));
        partage.appliquer(avec_filigrane(true, true)).unwrap();
        let generation = partage.generation();
        let mut refusee = avec_filigrane(true, true);
        refusee.filigrane.dessin.texte = "中".into();
        assert!(partage.appliquer(refusee).is_err());
        assert_eq!(partage.configuration(), avec_filigrane(true, true));
        assert_eq!(partage.generation(), generation);
    }
}
