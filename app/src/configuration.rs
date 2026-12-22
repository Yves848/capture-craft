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
//!   pose aucun filigrane, mais chaque sortie le dit ([`Tampon::inconnu`]) ;
//! - **une sortie qui échappe à la réduction à 1×** : le rendu d'une image qui sort ne passe
//!   que par [`Tampon::aplatir`] et [`Tampon::poser`], qui posent le filigrane et réduisent
//!   ensemble — le filigrane seul ne se donne à personne (ADR 0028) ;
//! - **une configuration perdue** : un fichier illisible n'est jamais écrasé ; le premier
//!   enregistrement le met de côté, sous un autre nom, et le dit.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use ccraft_coeur::{
    Actions, Configuration, Document, Erreur, FiligranePret, ImageRvba, OrigineChargee, Prereglage,
    ReglageDeLaVignette, SortieDeLImage, ramener_a_1x,
};

use crate::disque;
use crate::fichiers::ecrire;
use crate::langue::tr;
use crate::textes;

/// La variable qui désigne un autre fichier de configuration.
pub const VARIABLE: &str = "CAPTURE_CRAFT_CONFIGURATION";
/// Le nom du fichier, dans le dossier `Capture-Craft` de la configuration du système.
pub const FICHIER: &str = "configuration.json";

/// Ce qu'une sortie de l'image fait du filigrane.
#[derive(Clone, Debug)]
enum Marque {
    /// Elle n'en porte pas.
    Aucune,
    /// Elle porte celui-ci.
    Filigrane(Arc<FiligranePret>),
    /// La configuration est illisible : on ne sait pas si un filigrane est demandé. L'image
    /// sort sans, et chaque sortie le dit — la raison est ici.
    Inconnue(String),
}

/// Ce que fait une sortie de l'image — la copie, ou l'enregistrement — à l'image qui sort :
/// le filigrane qu'elle pose, et la réduction à 1×.
#[derive(Clone, Debug)]
pub struct Tampon {
    marque: Marque,
    /// La densité d'un écran à 1×, à laquelle ramener l'image qui sort ; `None` : telle
    /// qu'elle est prise (ADR 0028).
    a_1x: Option<f64>,
}

impl Tampon {
    /// Ni filigrane, ni réduction : l'image sort telle quelle.
    pub const AUCUN: Tampon = Tampon {
        marque: Marque::Aucune,
        a_1x: None,
    };

    /// Pose ce filigrane.
    pub fn avec_filigrane(pret: Arc<FiligranePret>) -> Tampon {
        Tampon {
            marque: Marque::Filigrane(pret),
            a_1x: None,
        }
    }

    /// La configuration est illisible, pour cette raison : rien ne se pose, et chaque sortie
    /// le dit.
    pub fn inconnu(raison: String) -> Tampon {
        Tampon {
            marque: Marque::Inconnue(raison),
            a_1x: None,
        }
    }

    /// Le même tampon, qui ramène aussi l'image à `ppp_de_base`, la densité d'un écran à 1×.
    pub fn a_1x(self, ppp_de_base: Option<f64>) -> Tampon {
        Tampon {
            a_1x: ppp_de_base,
            ..self
        }
    }

    pub fn porte_un_filigrane(&self) -> bool {
        matches!(self.marque, Marque::Filigrane(_))
    }

    /// Ramène-t-il l'image à 1× ?
    pub fn reduit(&self) -> bool {
        self.a_1x.is_some()
    }

    /// Le filigrane à poser. Privé : qui rend l'image passe par [`Tampon::aplatir`] ou
    /// [`Tampon::poser`], sans quoi il oublierait la réduction.
    fn filigrane(&self) -> Option<&FiligranePret> {
        match &self.marque {
            Marque::Filigrane(pret) => Some(pret),
            Marque::Aucune | Marque::Inconnue(_) => None,
        }
    }

    fn reduire(&self, image: ImageRvba) -> ImageRvba {
        match self.a_1x {
            Some(ppp_de_base) => ramener_a_1x(&image, ppp_de_base),
            None => image,
        }
    }

    /// Le document rendu sur son original pour sortir : le filigrane posé sur la capture,
    /// sous le cadre (ADR 0020), puis l'image ramenée à 1× si on le demande (ADR 0028).
    pub fn aplatir(
        &self,
        origine: &OrigineChargee,
        document: &Document,
    ) -> Result<ImageRvba, Erreur> {
        let image = origine.aplatir_avec(document, self.filigrane())?;
        Ok(self.reduire(image))
    }

    /// Pose le filigrane, s'il y en a un, sur une image **sans document** — qui n'a donc
    /// pas de cadre —, puis la ramène à 1× si on le demande. Une image qui a son document
    /// passe par [`Tampon::aplatir`].
    pub fn poser(&self, image: &ImageRvba) -> Result<ImageRvba, String> {
        let posee = match &self.marque {
            Marque::Filigrane(pret) => pret
                .poser(image)
                .map_err(|e| (tr().configuration.filigrane_ne_se_pose_pas)(&e.to_string()))?,
            Marque::Aucune | Marque::Inconnue(_) => image.clone(),
        };
        Ok(self.reduire(posee))
    }

    /// Change-t-il l'image ? Sinon, elle sort à l'octet près telle qu'elle est.
    pub fn change_l_image(&self) -> bool {
        self.porte_un_filigrane() || self.reduit()
    }

    /// Deux tampons qui donnent la même image : une image déjà rendue pour l'un sert à
    /// l'autre.
    pub fn meme_image(&self, autre: &Tampon) -> bool {
        let meme_marque = match (&self.marque, &autre.marque) {
            (Marque::Filigrane(a), Marque::Filigrane(b)) => Arc::ptr_eq(a, b),
            (Marque::Filigrane(_), _) | (_, Marque::Filigrane(_)) => false,
            _ => true,
        };
        meme_marque && self.a_1x == autre.a_1x
    }

    /// Ce que le message d'une sortie doit ajouter : « avec le filigrane », ou pourquoi il
    /// manque. `None` quand aucun n'est demandé.
    pub fn note(&self) -> Option<String> {
        match &self.marque {
            Marque::Aucune => None,
            Marque::Filigrane(_) => Some(tr().commun.avec_le_filigrane.into()),
            Marque::Inconnue(raison) => Some((tr().commun.sans_filigrane)(raison)),
        }
    }

    /// La sortie se fait sans le filigrane qu'on ne sait pas lire : son message est un
    /// avertissement.
    pub fn alerte(&self) -> bool {
        matches!(self.marque, Marque::Inconnue(_))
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
        // Ce que le cœur refuserait à la relecture ne s'installe pas : deux préréglages au
        // même raccourci, un nom vidé le temps de le retaper. Écrit, le fichier serait
        // illisible au lancement suivant — filigrane et préréglages perdus (issue #34).
        ccraft_coeur::verifier_les_prereglages(&configuration.prereglages)?;
        configuration.profils.verifier(&configuration.prereglages)?;
        // De même des thèmes (issue #64) : deux du même nom, un thème en cours retiré.
        ccraft_coeur::verifier_les_themes(&configuration.themes, configuration.theme.as_deref())?;
        // De même pour le projet en cours : un nom que la relecture refuserait rendrait tout
        // le fichier illisible (issue #68).
        if let Some(projet) = &configuration.projet
            && ccraft_coeur::nom_de_projet(projet).as_deref() != Some(projet.as_str())
        {
            return Err((tr().bibliotheque.nom_de_projet_refuse)(projet));
        }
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
                    Tampon::avec_filigrane(Arc::clone(&pret)),
                    Tampon::avec_filigrane(pret),
                )
            }
            (copie, enregistrement) => (
                copie.map_or(Tampon::AUCUN, |p| Tampon::avec_filigrane(Arc::new(p))),
                enregistrement.map_or(Tampon::AUCUN, |p| Tampon::avec_filigrane(Arc::new(p))),
            ),
        };
        // La réduction vaut pour les deux sorties : ce qu'on copie a la taille de ce qu'on
        // glisse et de ce qu'on range (ADR 0028).
        let a_1x = configuration
            .reduire_a_1x
            .then_some(crate::plateforme::PPP_DE_BASE);
        self.configuration = configuration;
        self.copie = copie.a_1x(a_1x);
        self.enregistrement = enregistrement.a_1x(a_1x);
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
            copie: Tampon::AUCUN,
            enregistrement: Tampon::AUCUN,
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
                etat.copie = Tampon::inconnu(raison.clone());
                etat.enregistrement = Tampon::inconnu(raison.clone());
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

    /// La langue du texte reconnu (ADR 0039), sans copier le reste — le logo du filigrane :
    /// la lecture en tâche de fond la demande à chaque capture (issue #63).
    pub fn langue_du_texte(&self) -> Option<String> {
        self.etat().configuration.texte_reconnu.langue.clone()
    }

    /// Les réglages de la vignette, sans copier le reste — le logo du filigrane.
    pub fn vignette(&self) -> ReglageDeLaVignette {
        self.etat().configuration.vignette
    }

    /// Le projet en cours, où se rangent les nouvelles captures (issue #68, ADR 0045).
    pub fn projet(&self) -> Option<String> {
        self.etat().configuration.projet.clone()
    }

    /// Change le projet en cours et l'écrit. Refusé tant que le fichier est illisible : le
    /// menu de l'icône et la bibliothèque le changent d'un clic, et l'écrire remplacerait
    /// le fichier — filigrane et préréglages compris — par une configuration par défaut.
    /// La fenêtre des réglages, elle, le dit avant de le faire.
    pub fn choisir_le_projet(&self, projet: Option<String>) -> Result<(), String> {
        if let Some(raison) = self.illisible() {
            return Err((tr().configuration.projet_pas_change)(&raison));
        }
        let mut configuration = self.configuration();
        if configuration.projet == projet {
            return Ok(());
        }
        configuration.projet = projet;
        let avant = self.configuration();
        self.appliquer(configuration)?;
        if let Err(e) = self.enregistrer() {
            // Non écrit, il ne vaut pas : la prochaine capture irait où le fichier ne dit pas.
            let _ = self.appliquer(avant);
            return Err(e);
        }
        Ok(())
    }

    /// Les profils ne changent pas le rendu. Garder les tampons déjà préparés,
    /// y compris quand le filigrane contient un grand logo.
    pub fn enregistrer_les_profils(&self, profils: &ccraft_coeur::Profils) -> Result<(), String> {
        let avant = {
            let mut etat = self.etat();
            if let Some(raison) = &etat.illisible {
                return Err(raison.clone());
            }
            profils.verifier(&etat.configuration.prereglages)?;
            if etat.configuration.profils == *profils {
                return Ok(());
            }
            etat.generation += 1;
            std::mem::replace(&mut etat.configuration.profils, profils.clone())
        };
        if let Err(raison) = self.enregistrer() {
            let mut etat = self.etat();
            if etat.configuration.profils == *profils {
                etat.configuration.profils = avant;
                etat.generation += 1;
            }
            return Err(raison);
        }
        Ok(())
    }

    pub fn profils(&self) -> ccraft_coeur::Profils {
        self.etat().configuration.profils.clone()
    }

    /// Ce qui suit chaque capture (issue #34).
    pub fn apres_capture(&self) -> Actions {
        self.etat().configuration.apres_capture
    }

    /// Les préréglages, sans copier le reste (issue #34).
    pub fn prereglages(&self) -> Vec<Prereglage> {
        self.etat().configuration.prereglages.clone()
    }

    /// Ce qui se pose sur une capture rangée : le détourage d'une fenêtre (issue #41), le
    /// cadre de chaque capture (issue #42).
    pub fn habillage(&self) -> crate::cadres::Habillage {
        crate::cadres::Habillage::de(&self.etat().configuration)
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
                disque::renommer(&fichier, &cote).map_err(|e| {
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
        let copie = partage.tampon(SortieDeLImage::Copie);
        assert!(!copie.change_l_image() && copie.note().is_none());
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
        assert!(relu.tampon(SortieDeLImage::Copie).porte_un_filigrane());
        assert!(!relu.tampon(SortieDeLImage::Enregistrement).change_l_image());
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
        let version = ccraft_coeur::VERSION_CONFIGURATION + 1;
        let contenu =
            format!(r#"{{ "format": "capture-craft/configuration", "version": {version} }}"#);
        fs::write(&fichier, &contenu).unwrap();
        let partage = Partage::depuis(Ok(fichier.clone()));
        let raison = partage.illisible().expect("illisible");
        assert!(raison.contains(&format!("version {version}")), "{raison}");
        let copie = partage.tampon(SortieDeLImage::Copie);
        assert!(copie.alerte());
        assert!(
            copie
                .note()
                .unwrap()
                .contains(&format!("version {version}"))
        );

        partage.appliquer(avec_filigrane(false, true)).unwrap();
        assert!(partage.illisible().is_none());
        let cote = partage.enregistrer().unwrap().expect("mis de côté");
        assert_eq!(cote, d.join("configuration illisible.json"));
        assert_eq!(fs::read_to_string(&cote).unwrap(), contenu);
        assert_eq!(
            Configuration::lire(&fs::read_to_string(&fichier).unwrap()).unwrap(),
            avec_filigrane(false, true)
        );
    }

    /// La réduction vaut pour les deux sorties à la fois : une image copiée qui n'aurait
    /// pas la taille de l'image glissée ferait deux captures de la même (ADR 0028). Une
    /// configuration illisible ne réduit rien.
    #[test]
    fn la_reduction_vaut_pour_la_copie_comme_pour_l_enregistrement() {
        let partage = Partage::depuis(Err("pas de fichier".into()));
        let sorties = |p: &Partage| {
            [SortieDeLImage::Copie, SortieDeLImage::Enregistrement].map(|s| p.tampon(s).reduit())
        };
        assert_eq!(sorties(&partage), [false, false]);
        let mut reduite = avec_filigrane(true, false);
        reduite.reduire_a_1x = true;
        partage.appliquer(reduite).unwrap();
        assert_eq!(sorties(&partage), [true, true]);
        partage.appliquer(avec_filigrane(true, false)).unwrap();
        assert_eq!(sorties(&partage), [false, false]);

        let d = dossier("illisible-reduction");
        fs::write(d.join(FICHIER), "{ \"version\": 9 }").unwrap();
        assert_eq!(
            sorties(&Partage::depuis(Ok(d.join(FICHIER)))),
            [false, false]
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

    /// La garde du fichier qu'on ne relirait pas : des préréglages que le cœur refuse à la
    /// lecture ne s'appliquent pas, et ne s'écrivent donc pas.
    #[test]
    fn des_prereglages_que_le_coeur_refuserait_ne_s_appliquent_pas() {
        use ccraft_coeur::{Accord, ModeDeCapture, Modificateur, Touche};
        let d = dossier("prereglages");
        let partage = Partage::depuis(Ok(d.join(FICHIER)));
        let prereglage = |nom: &str| Prereglage {
            profil: None,
            nom: nom.into(),
            raccourci: Some(Accord::nouveau(Modificateur::Commande, Touche::Lettre('C')).unwrap()),
            mode: ModeDeCapture::Zone,
            actions: Actions::default(),
        };
        let mut bonne = Configuration::default();
        bonne.prereglages = vec![prereglage("Copier")];
        partage.appliquer(bonne.clone()).unwrap();
        partage.enregistrer().unwrap();

        let mut en_double = bonne.clone();
        en_double.prereglages.push(prereglage("Aussi"));
        let mut sans_nom = bonne.clone();
        sans_nom.prereglages[0].nom = "  ".into();
        for refusee in [en_double, sans_nom] {
            assert!(partage.appliquer(refusee).is_err());
            assert_eq!(partage.configuration(), bonne);
        }
        partage.enregistrer().unwrap();
        let relue = Configuration::lire(&fs::read_to_string(d.join(FICHIER)).unwrap());
        assert_eq!(relue.unwrap(), bonne);
    }

    /// De même des thèmes (issue #64) : deux du même nom, un thème en cours qui n'en est plus
    /// un ne s'appliquent pas — le fichier écrit ne se relirait pas, et tous les réglages
    /// seraient perdus au lancement suivant.
    #[test]
    fn des_themes_que_le_coeur_refuserait_ne_s_appliquent_pas() {
        use ccraft_coeur::Theme;
        let d = dossier("themes");
        let partage = Partage::depuis(Ok(d.join(FICHIER)));
        let mut bonne = Configuration::default();
        bonne.themes = vec![Theme::nomme("Charte")];
        bonne.theme = Some("Charte".into());
        partage.appliquer(bonne.clone()).unwrap();
        let generation = partage.generation();

        let mut en_double = bonne.clone();
        en_double.themes.push(Theme::nomme("CHARTE"));
        let mut retire = bonne.clone();
        retire.themes.clear();
        for refusee in [en_double, retire] {
            assert!(partage.appliquer(refusee).is_err());
            assert_eq!(partage.configuration(), bonne);
            assert_eq!(partage.generation(), generation);
        }
        partage.enregistrer().unwrap();
        let relue = Configuration::lire(&fs::read_to_string(d.join(FICHIER)).unwrap());
        assert_eq!(relue.unwrap(), bonne);
    }

    /// Le projet en cours s'écrit dès qu'il change, et se relit.
    #[test]
    fn le_projet_choisi_s_ecrit_et_se_relit() {
        let d = dossier("projet");
        let partage = Partage::depuis(Ok(d.join(FICHIER)));
        assert_eq!(partage.projet(), None);
        partage.choisir_le_projet(Some("Client A".into())).unwrap();
        assert_eq!(
            Partage::depuis(Ok(d.join(FICHIER))).projet().as_deref(),
            Some("Client A")
        );
        partage.choisir_le_projet(None).unwrap();
        assert_eq!(Partage::depuis(Ok(d.join(FICHIER))).projet(), None);
        // Un nom que la relecture refuserait ne s'installe pas : le fichier resterait
        // illisible au lancement suivant, filigrane compris.
        assert!(partage.choisir_le_projet(Some("2026-11".into())).is_err());
        assert!(partage.choisir_le_projet(Some("a/b".into())).is_err());
        assert_eq!(partage.projet(), None);
        assert!(Partage::depuis(Ok(d.join(FICHIER))).illisible().is_none());
    }

    /// La garde : changer de projet d'un clic, dans le menu de l'icône, ne remplace pas une
    /// configuration illisible — son filigrane et ses préréglages — par une configuration
    /// par défaut. Le fichier reste tel quel, et le refus se dit.
    #[test]
    fn le_projet_ne_change_pas_une_configuration_illisible() {
        let d = dossier("projet-illisible");
        let fichier = d.join(FICHIER);
        fs::write(&fichier, "{ pas du json").unwrap();
        let partage = Partage::depuis(Ok(fichier.clone()));
        assert!(partage.illisible().is_some());
        let erreur = partage
            .choisir_le_projet(Some("Client A".into()))
            .unwrap_err();
        assert!(erreur.contains("illisible"), "{erreur}");
        assert_eq!(fs::read_to_string(&fichier).unwrap(), "{ pas du json");
        assert_eq!(partage.projet(), None);
        assert!(!d.join("configuration illisible.json").exists());
    }
}
