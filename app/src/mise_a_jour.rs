//! La mise à jour — issue #28, ADR 0026 : une version publiée lit la dernière release du
//! projet, et si elle est plus récente, la télécharge, la vérifie et se remplace à côté
//! d'elle ; la nouvelle version prend au relancement, que seul l'utilisateur déclenche.
//!
//! Le mode se règle dans la configuration (`mise_a_jour`, version 3) : *automatique* cherche
//! au lancement puis chaque jour et installe, *proposée* cherche et demande, *manuelle* ne
//! contacte aucun serveur d'elle-même. Le travail se fait sur un fil à part, le veilleur ;
//! l'interface lit son [`Etat`] et lui adresse ses demandes.
//!
//! Les pannes silencieuses gardées ici :
//!
//! - **la version d'essai remplacée** : seule une version publiée — marquée à sa
//!   construction, `CAPTURE_CRAFT_PUBLICATION` — se met à jour ; une version d'essai le dit
//!   dans les réglages ([`Inactive`]) ;
//! - **la mise à jour qui n'arrive jamais** : chaque échec est un état, que disent les
//!   réglages et l'accueil — jamais un retour au repos ;
//! - **le choix ignoré** : une configuration illisible ne dit pas quel mode a été choisi ; le
//!   veilleur ne cherche alors pas de lui-même, plutôt que de prendre le mode par défaut ;
//! - **l'archive substituée** : rien ne s'installe qui ne corresponde à son empreinte, ni,
//!   sous macOS, qui ne soit signé par l'équipe d'Yves (voir `systeme`).

mod systeme;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use ccraft_coeur::ModeDeMiseAJour;
use serde::Deserialize;

use crate::configuration::Partage;
use crate::langue::tr;

pub use systeme::{application_a_relancer, attendre_la_fin, commande_de_relance};

/// La release que lisent les installations : la dernière publiée du projet. L'API de GitLab
/// répond sans jeton, le projet étant public (ADR 0015).
const RELEASE: &str =
    "https://gitlab.yg-devworks.com/api/v4/projects/yves%2Fcapture-craft/releases/permalink/latest";
/// Lit la release à une autre adresse — un serveur d'essai.
const VARIABLE_RELEASE: &str = "CAPTURE_CRAFT_MISES_A_JOUR";
/// Fait passer cet exécutable pour la version publiée qu'elle nomme : une version d'essai
/// éprouve ainsi le mécanisme, en se mettant à jour vers la dernière release.
const VARIABLE_VERSION: &str = "CAPTURE_CRAFT_VERSION_INSTALLEE";
/// Le processus dont la version relancée attend la fin : celle qui l'a relancée.
pub const VARIABLE_ATTENDRE: &str = "CAPTURE_CRAFT_ATTENDRE";
/// La marque que les scripts de publication posent à la construction (`app/build.rs`).
const PUBLICATION: Option<&str> = option_env!("CAPTURE_CRAFT_PUBLICATION");

/// Le premier coup d'œil, un peu après le lancement : l'application d'abord.
const PREMIERE_RECHERCHE: Duration = Duration::from_secs(15);
/// Puis chaque jour.
const INTERVALLE: Duration = Duration::from_secs(24 * 3600);
/// Après une recherche, ou l'installation qui la suit, qui n'a pas abouti — un ordinateur hors
/// ligne au lancement, un téléchargement coupé.
const APRES_UN_ECHEC: Duration = Duration::from_secs(3600);
/// Le veilleur relit l'heure et le mode au moins aussi souvent : une mise en veille ne
/// retarde pas la recherche du jour, et un mode changé dans les réglages prend vite.
const SOMME: Duration = Duration::from_secs(60);

/// Un numéro de version publiée : `X.Y.Z`, sans rien d'autre — la forme des tags que le
/// pipeline accepte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn lire(texte: &str) -> Option<Version> {
        let mut parties = texte.split('.').map(|p| {
            (!p.is_empty() && p.bytes().all(|o| o.is_ascii_digit()))
                .then(|| p.parse::<u32>().ok())
                .flatten()
        });
        let version = Version(parties.next()??, parties.next()??, parties.next()??);
        parties.next().is_none().then_some(version)
    }

    /// Celle de `Cargo.toml`.
    pub fn de_ce_programme() -> Version {
        Version::lire(env!("CARGO_PKG_VERSION")).expect("la version de Cargo.toml est X.Y.Z")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Le nom de l'archive publiée pour ce système, et son extension — ceux de
/// `scripts/paquets.sh` et `scripts/paquet-macos.sh`.
pub const ARCHIVE: Option<(&str, &str)> = if cfg!(all(target_os = "macos", target_arch = "aarch64"))
{
    Some(("macos-arm64", "zip"))
} else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
    Some(("windows-x86_64", "zip"))
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some(("linux-x86_64", "tar.gz"))
} else {
    None
};

/// Une version publiée, prête à installer : où la prendre, et comment la reconnaître.
#[derive(Clone, Debug, PartialEq)]
pub struct Publication {
    pub version: Version,
    /// `capture-craft-X.Y.Z-<système>.<extension>`.
    pub nom: String,
    /// Le dossier que l'archive contient : son nom sans extension.
    pub dossier: String,
    pub archive: String,
    pub empreintes: String,
}

/// Ce que la release de GitLab dit, et dont on se sert.
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    upcoming_release: bool,
    assets: Ressources,
}

#[derive(Deserialize)]
struct Ressources {
    links: Vec<Lien>,
}

#[derive(Deserialize)]
struct Lien {
    url: String,
}

/// Le début d'une adresse jusqu'à son hôte compris : `https://gitlab.yg-devworks.com/`.
fn origine(adresse: &str) -> Option<&str> {
    let apres = adresse.find("://")? + 3;
    let fin = apres + adresse[apres..].find('/')?;
    (fin > apres).then(|| &adresse[..=fin])
}

/// Lit la release, et y trouve l'archive de ce système et ses empreintes. Les liens doivent
/// mener au serveur qui a donné la release : un lien d'ailleurs est refusé, même si son
/// empreinte suivait — elle viendrait d'ailleurs aussi.
pub fn lire_la_release(
    json: &str,
    adresse: &str,
    (systeme, extension): (&str, &str),
) -> Result<Publication, String> {
    let m = &tr().mise_a_jour;
    let release: Release =
        serde_json::from_str(json).map_err(|e| (m.release_illisible)(&e.to_string()))?;
    if release.upcoming_release {
        return Err(m.release_a_venir.into());
    }
    let version = release
        .tag_name
        .strip_prefix('v')
        .and_then(Version::lire)
        .ok_or_else(|| (m.numero_illisible)(&release.tag_name))?;
    let origine = origine(adresse).ok_or_else(|| (m.lien_etranger)(adresse))?;
    let dossier = format!("capture-craft-{version}-{systeme}");
    let nom = format!("{dossier}.{extension}");
    let lien = |fichier: &str| -> Result<String, String> {
        let url = release
            .assets
            .links
            .iter()
            .map(|l| l.url.as_str())
            .find(|u| u.rsplit('/').next() == Some(fichier))
            .ok_or_else(|| (m.archive_absente)(fichier))?;
        if !url.starts_with(origine) {
            return Err((m.lien_etranger)(url));
        }
        Ok(url.to_owned())
    };
    Ok(Publication {
        version,
        archive: lien(&nom)?,
        empreintes: lien("SHA256SUMS")?,
        nom,
        dossier,
    })
}

/// L'empreinte que `SHA256SUMS` donne à ce fichier : 64 chiffres hexadécimaux, en
/// minuscules, comme les écrit `sha256sum` et comme les rend le cœur.
pub fn empreinte_attendue(sommes: &str, nom: &str) -> Result<String, String> {
    sommes
        .lines()
        .filter_map(|ligne| {
            let (empreinte, fichier) = ligne.split_once(char::is_whitespace)?;
            let fichier = fichier.trim_start();
            let fichier = fichier.strip_prefix('*').unwrap_or(fichier);
            (fichier == nom).then_some(empreinte)
        })
        .find(|e| e.len() == 64 && e.bytes().all(|o| matches!(o, b'0'..=b'9' | b'a'..=b'f')))
        .map(str::to_owned)
        .ok_or_else(|| (tr().mise_a_jour.empreinte_absente)(nom))
}

/// Pourquoi cet exécutable ne se met pas à jour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inactive {
    /// Une version d'essai : ni marque de publication, ni version simulée.
    Essai,
    /// Aucune archive n'est publiée pour ce système.
    SansVersionPubliee,
}

/// Où en est la mise à jour.
#[derive(Clone, Debug, PartialEq)]
pub enum Etat {
    Inactive(Inactive),
    /// Rien cherché encore.
    Attente,
    Recherche,
    AJour {
        quand: SystemTime,
    },
    /// Trouvée, à installer sur demande.
    Disponible(Publication),
    Telechargement(Version),
    /// Installée, en attente du relancement : rien ne se cherche plus jusque-là.
    Installee(Version),
    Echec {
        raison: String,
        quand: SystemTime,
        /// La version trouvée, quand c'est son installation qui a échoué : elle se réessaie.
        publication: Option<Publication>,
    },
}

impl Etat {
    /// La version qu'un clic sur « Installer » installerait.
    pub fn a_installer(&self) -> Option<&Publication> {
        match self {
            Etat::Disponible(p) => Some(p),
            Etat::Echec { publication, .. } => publication.as_ref(),
            _ => None,
        }
    }

    /// Le veilleur y travaille.
    pub fn occupe(&self) -> bool {
        matches!(self, Etat::Recherche | Etat::Telechargement(_))
    }
}

/// Ce qu'on demande au veilleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Demande {
    Rechercher,
    Installer,
}

/// Ce que le veilleur fait à son réveil.
#[derive(Clone, Debug, PartialEq)]
enum Tache {
    /// Chercher, et installer ce qui est trouvé si le mode est automatique.
    Rechercher {
        installer: bool,
    },
    Installer(Publication),
}

struct Interne {
    etat: Etat,
    demande: Option<Demande>,
    /// La prochaine recherche que le veilleur fait de lui-même.
    prochaine: SystemTime,
}

/// Décide de la tâche du veilleur. `mode` est `None` quand la configuration est illisible :
/// on ne sait pas ce qui a été choisi, rien ne se cherche de soi-même.
fn a_faire(
    interne: &mut Interne,
    mode: Option<ModeDeMiseAJour>,
    maintenant: SystemTime,
) -> Option<Tache> {
    if matches!(interne.etat, Etat::Inactive(_) | Etat::Installee(_)) || interne.etat.occupe() {
        interne.demande = None;
        return None;
    }
    let automatique = mode == Some(ModeDeMiseAJour::Automatique);
    match interne.demande.take() {
        Some(Demande::Installer) => {
            return interne.etat.a_installer().cloned().map(Tache::Installer);
        }
        Some(Demande::Rechercher) => {
            return Some(Tache::Rechercher {
                installer: automatique,
            });
        }
        None => {}
    }
    (mode.is_some_and(ModeDeMiseAJour::cherche_seule) && maintenant >= interne.prochaine).then_some(
        Tache::Rechercher {
            installer: automatique,
        },
    )
}

/// Ce que le veilleur demande au système : lire une adresse, installer une version. Un
/// trait, pour éprouver le veilleur sans réseau.
trait Systeme: Send + 'static {
    fn lire(&self, adresse: &str) -> Result<String, String>;
    fn installer(&self, publication: &Publication) -> Result<(), String>;
}

struct Commun {
    interne: Mutex<Interne>,
    signal: Condvar,
    /// La version que cet exécutable est, ou se fait passer pour être.
    version: Version,
    /// Celle de son `Cargo.toml`, quand elle diffère : une version simulée.
    reelle: Option<Version>,
    adresse: String,
    reveil: Box<dyn Fn() + Send + Sync>,
    relance: AtomicBool,
    installation: Result<systeme::Installation, String>,
}

/// La mise à jour de cette application, partagée entre la chaîne et ses fenêtres.
#[derive(Clone)]
pub struct MiseAJour(Arc<Commun>);

/// La version publiée que cet exécutable est, et celle de son `Cargo.toml` si elle diffère.
fn version_installee() -> Result<(Version, Option<Version>), Inactive> {
    let reelle = Version::de_ce_programme();
    if let Some(simulee) = std::env::var(VARIABLE_VERSION)
        .ok()
        .and_then(|v| Version::lire(v.trim()))
    {
        return Ok((simulee, (simulee != reelle).then_some(reelle)));
    }
    match PUBLICATION {
        Some(_) => Ok((reelle, None)),
        None => Err(Inactive::Essai),
    }
}

impl MiseAJour {
    /// Lance le veilleur, si cet exécutable se met à jour. `reveil` est appelé à chaque
    /// changement d'état, depuis le fil du veilleur.
    pub fn demarrer(
        configuration: Partage,
        reveil: impl Fn() + Send + Sync + 'static,
    ) -> MiseAJour {
        let installee = version_installee().and_then(|v| match ARCHIVE {
            Some(_) => Ok(v),
            None => Err(Inactive::SansVersionPubliee),
        });
        let (version, reelle, etat) = match installee {
            Ok((version, reelle)) => (version, reelle, Etat::Attente),
            Err(raison) => (Version::de_ce_programme(), None, Etat::Inactive(raison)),
        };
        let actif = etat == Etat::Attente;
        let mise_a_jour = MiseAJour(Arc::new(Commun {
            interne: Mutex::new(Interne {
                etat,
                demande: None,
                prochaine: SystemTime::now() + PREMIERE_RECHERCHE,
            }),
            signal: Condvar::new(),
            version,
            reelle,
            adresse: std::env::var(VARIABLE_RELEASE)
                .ok()
                .filter(|a| !a.is_empty())
                .unwrap_or_else(|| RELEASE.to_owned()),
            reveil: Box::new(reveil),
            relance: AtomicBool::new(false),
            // Relevée maintenant : après le remplacement, le système désignerait l'ancienne
            // version, rangée à l'écart, comme celle qui tourne (Linux).
            installation: systeme::Installation::du_processus(),
        }));
        if actif {
            let commun = Arc::clone(&mise_a_jour.0);
            let _ = std::thread::Builder::new()
                .name("mise-a-jour".into())
                .spawn(move || {
                    if let Ok(installation) = &commun.installation {
                        installation.nettoyer();
                    }
                    let reel = systeme::Reel {
                        installation: commun.installation.clone(),
                    };
                    veiller(&commun, &configuration, &reel)
                });
        }
        mise_a_jour
    }

    fn interne(&self) -> MutexGuard<'_, Interne> {
        self.0.interne.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn etat(&self) -> Etat {
        self.interne().etat.clone()
    }

    /// La version que cet exécutable est, ou se fait passer pour être.
    pub fn version(&self) -> Version {
        self.0.version
    }

    /// La version réelle d'un exécutable qui se fait passer pour une autre.
    pub fn reelle(&self) -> Option<Version> {
        self.0.reelle
    }

    fn demander(&self, demande: Demande) {
        self.interne().demande = Some(demande);
        self.0.signal.notify_all();
    }

    /// « Rechercher maintenant ».
    pub fn rechercher(&self) {
        self.demander(Demande::Rechercher);
    }

    /// « Installer » : la version trouvée.
    pub fn installer(&self) {
        self.demander(Demande::Installer);
    }

    /// « Relancer » : la chaîne quitte — après avoir demandé d'enregistrer —, puis lance la
    /// nouvelle version.
    pub fn demander_la_relance(&self) {
        self.0.relance.store(true, Ordering::SeqCst);
        (self.0.reveil)();
    }

    /// La relance demandée depuis le dernier appel.
    pub fn relance_demandee(&self) -> bool {
        self.0.relance.swap(false, Ordering::SeqCst)
    }

    /// Lance la nouvelle version, qui attend la fin de celle-ci avant de démarrer.
    pub fn relancer(&self) -> Result<(), String> {
        match &self.0.installation {
            Ok(installation) => installation.relancer(),
            Err(e) => Err(e.clone()),
        }
    }
}

/// Le mode choisi, ou `None` si la configuration est illisible.
fn mode_de(configuration: &Partage) -> Option<ModeDeMiseAJour> {
    configuration
        .illisible()
        .is_none()
        .then(|| configuration.configuration().mise_a_jour)
}

/// Le fil du veilleur : attend une demande ou l'heure de la recherche, la fait, recommence.
fn veiller(commun: &Commun, configuration: &Partage, systeme: &dyn Systeme) {
    let verrou = || commun.interne.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        let tache = {
            let mut interne = verrou();
            loop {
                let maintenant = SystemTime::now();
                if let Some(tache) = a_faire(&mut interne, mode_de(configuration), maintenant) {
                    break tache;
                }
                let attente = interne
                    .prochaine
                    .duration_since(maintenant)
                    .unwrap_or(SOMME)
                    .clamp(Duration::from_millis(50), SOMME);
                interne = commun
                    .signal
                    .wait_timeout(interne, attente)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
        };
        travailler(commun, systeme, tache, &|etat, prochaine| {
            let mut interne = verrou();
            interne.etat = etat;
            if let Some(prochaine) = prochaine {
                interne.prochaine = prochaine;
            }
            drop(interne);
            (commun.reveil)();
        });
    }
}

/// Fait une tâche, et dit chaque état par `poser` — avec, après une recherche, l'heure de
/// la suivante.
fn travailler(
    commun: &Commun,
    systeme: &dyn Systeme,
    tache: Tache,
    poser: &dyn Fn(Etat, Option<SystemTime>),
) {
    // `retenter` : quand rechercher de nouveau si l'installation échoue.
    let installer = |publication: Publication, retenter: Option<Duration>| {
        poser(Etat::Telechargement(publication.version), None);
        match systeme.installer(&publication) {
            Ok(()) => poser(Etat::Installee(publication.version), None),
            Err(raison) => poser(
                Etat::Echec {
                    raison,
                    quand: SystemTime::now(),
                    publication: Some(publication),
                },
                retenter.map(|delai| SystemTime::now() + delai),
            ),
        }
    };
    match tache {
        Tache::Installer(publication) => installer(publication, None),
        Tache::Rechercher { installer: auto } => {
            poser(Etat::Recherche, None);
            let lue = ARCHIVE
                .ok_or_else(|| (tr().mise_a_jour.sans_version_publiee)(&commun.version.to_string()))
                .and_then(|archive| {
                    let json = systeme.lire(&commun.adresse)?;
                    lire_la_release(&json, &commun.adresse, archive)
                });
            let maintenant = SystemTime::now();
            match lue {
                Err(raison) => poser(
                    Etat::Echec {
                        raison,
                        quand: maintenant,
                        publication: None,
                    },
                    Some(maintenant + APRES_UN_ECHEC),
                ),
                Ok(publication) if publication.version <= commun.version => poser(
                    Etat::AJour { quand: maintenant },
                    Some(maintenant + INTERVALLE),
                ),
                Ok(publication) if auto => {
                    poser(Etat::Recherche, Some(maintenant + INTERVALLE));
                    installer(publication, Some(APRES_UN_ECHEC))
                }
                Ok(publication) => {
                    poser(Etat::Disponible(publication), Some(maintenant + INTERVALLE))
                }
            }
        }
    }
}

/// L'heure d'un état, dite dans la langue de l'interface : « à 14:05 », « le 19/11 à 14:05 ».
pub fn quand(instant: SystemTime) -> String {
    let local: chrono::DateTime<chrono::Local> = instant.into();
    let aujourd_hui = local.date_naive() == chrono::Local::now().date_naive();
    (tr().mise_a_jour.quand)(
        aujourd_hui,
        &local.format("%d/%m").to_string(),
        &local.format("%H:%M").to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    const ADRESSE: &str = "https://gitlab.yg-devworks.com/api/v4/projects/yves%2Fcapture-craft/releases/permalink/latest";
    const LINUX: (&str, &str) = ("linux-x86_64", "tar.gz");

    /// La release de la 0.3.0 telle que l'API l'a rendue le 2026-11-20, réduite à ce qu'on
    /// en lit et à ce qui pourrait tromper.
    fn release(tag: &str, hote: &str) -> String {
        let registre = format!("https://{hote}/api/v4/projects/121/packages/generic/capture-craft");
        let v = tag.trim_start_matches('v');
        serde_json::json!({
            "tag_name": tag,
            "name": format!("Capture-Craft {v}"),
            "upcoming_release": false,
            "assets": { "links": [
                { "name": "Empreintes SHA-256 — SHA256SUMS", "url": format!("{registre}/{v}/SHA256SUMS"),
                  "direct_asset_url": format!("https://gitlab.yg-devworks.com/yves/capture-craft/-/releases/{tag}/downloads/SHA256SUMS") },
                { "name": "Linux", "url": format!("{registre}/{v}/capture-craft-{v}-linux-x86_64.tar.gz") },
                { "name": "Windows", "url": format!("{registre}/{v}/capture-craft-{v}-windows-x86_64.zip") },
                { "name": "macOS", "url": format!("{registre}/{v}/capture-craft-{v}-macos-arm64.zip") },
            ]},
        })
        .to_string()
    }

    #[test]
    fn une_version_est_x_y_z_et_se_compare_en_nombres() {
        assert_eq!(Version::lire("0.3.0"), Some(Version(0, 3, 0)));
        assert_eq!(Version::lire("12.0.7"), Some(Version(12, 0, 7)));
        for refusee in [
            "",
            "0.3",
            "0.3.0.1",
            "v0.3.0",
            "0.3.0-essai",
            "0.3.x",
            "0..3",
            " 0.3.0",
        ] {
            assert_eq!(Version::lire(refusee), None, "{refusee:?}");
        }
        // 0.10 vient après 0.9 : comparer le texte les inverserait.
        assert!(Version::lire("0.10.0") > Version::lire("0.9.4"));
        assert!(Version::lire("1.0.0") > Version::lire("0.99.99"));
        assert_eq!(Version(0, 10, 2).to_string(), "0.10.2");
        assert_eq!(
            Version::de_ce_programme().to_string(),
            env!("CARGO_PKG_VERSION")
        );
    }

    #[test]
    fn la_release_donne_l_archive_de_ce_systeme_et_ses_empreintes() {
        let p =
            lire_la_release(&release("v0.4.0", "gitlab.yg-devworks.com"), ADRESSE, LINUX).unwrap();
        assert_eq!(p.version, Version(0, 4, 0));
        assert_eq!(p.nom, "capture-craft-0.4.0-linux-x86_64.tar.gz");
        assert_eq!(p.dossier, "capture-craft-0.4.0-linux-x86_64");
        assert!(
            p.archive
                .ends_with("/0.4.0/capture-craft-0.4.0-linux-x86_64.tar.gz")
        );
        assert!(p.empreintes.ends_with("/0.4.0/SHA256SUMS"));
        let mac = lire_la_release(
            &release("v0.4.0", "gitlab.yg-devworks.com"),
            ADRESSE,
            ("macos-arm64", "zip"),
        )
        .unwrap();
        assert!(mac.archive.ends_with("capture-craft-0.4.0-macos-arm64.zip"));
    }

    /// Un lien vers un autre serveur ne se suit pas, même d'un hôte qui commence pareil.
    #[test]
    fn un_lien_hors_du_serveur_est_refuse() {
        for hote in ["ailleurs.example", "gitlab.yg-devworks.com.example"] {
            let erreur = lire_la_release(&release("v0.4.0", hote), ADRESSE, LINUX).unwrap_err();
            assert!(erreur.contains(hote), "{erreur}");
        }
        let erreur = lire_la_release(
            &release("v0.4.0", "gitlab.yg-devworks.com"),
            "http://gitlab.yg-devworks.com/api",
            LINUX,
        )
        .unwrap_err();
        assert!(erreur.contains("https://"), "{erreur}");
    }

    #[test]
    fn une_release_incomplete_ou_mal_numerotee_est_refusee() {
        let erreur = lire_la_release(&release("v0.4", "gitlab.yg-devworks.com"), ADRESSE, LINUX)
            .unwrap_err();
        assert!(erreur.contains("v0.4"), "{erreur}");
        let erreur = lire_la_release(
            &release("v0.4.0", "gitlab.yg-devworks.com"),
            ADRESSE,
            ("linux-aarch64", "tar.gz"),
        )
        .unwrap_err();
        assert!(
            erreur.contains("capture-craft-0.4.0-linux-aarch64.tar.gz"),
            "{erreur}"
        );
        let mut a_venir: serde_json::Value =
            serde_json::from_str(&release("v0.4.0", "gitlab.yg-devworks.com")).unwrap();
        a_venir["upcoming_release"] = true.into();
        assert!(lire_la_release(&a_venir.to_string(), ADRESSE, LINUX).is_err());
        assert!(lire_la_release("<html>", ADRESSE, LINUX).is_err());
    }

    #[test]
    fn l_empreinte_attendue_est_celle_du_fichier_nomme() {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let sommes = format!(
            "{a}  capture-craft-0.4.0-macos-arm64.zip\n{b}  capture-craft-0.4.0-linux-x86_64.tar.gz\n"
        );
        assert_eq!(
            empreinte_attendue(&sommes, "capture-craft-0.4.0-linux-x86_64.tar.gz").unwrap(),
            b
        );
        // La forme binaire de sha256sum : un astérisque devant le nom.
        let binaire = format!("{a} *capture-craft-0.4.0-windows-x86_64.zip\n");
        assert_eq!(
            empreinte_attendue(&binaire, "capture-craft-0.4.0-windows-x86_64.zip").unwrap(),
            a
        );
        // Un nom qui n'en est que le début ne compte pas, ni une empreinte mal formée.
        assert!(empreinte_attendue(&sommes, "capture-craft-0.4.0-linux-x86_64.tar").is_err());
        let courte = format!("{}  x.zip\n", "a".repeat(63));
        assert!(empreinte_attendue(&courte, "x.zip").is_err());
        let majuscules = format!("{}  x.zip\n", "A".repeat(64));
        assert!(empreinte_attendue(&majuscules, "x.zip").is_err());
    }

    fn interne(etat: Etat) -> Interne {
        Interne {
            etat,
            demande: None,
            prochaine: SystemTime::UNIX_EPOCH,
        }
    }

    /// Le mode décide de ce qui se fait seul ; une demande se fait dans tous les modes.
    #[test]
    fn le_mode_decide_de_ce_qui_se_fait_seul() {
        let maintenant = SystemTime::now();
        let seule = |mode| a_faire(&mut interne(Etat::Attente), mode, maintenant);
        assert_eq!(
            seule(Some(ModeDeMiseAJour::Automatique)),
            Some(Tache::Rechercher { installer: true })
        );
        assert_eq!(
            seule(Some(ModeDeMiseAJour::Proposee)),
            Some(Tache::Rechercher { installer: false })
        );
        assert_eq!(seule(Some(ModeDeMiseAJour::Manuelle)), None);
        // Configuration illisible : on ne sait pas ce qui a été choisi.
        assert_eq!(seule(None), None);

        // Pas avant l'heure.
        let mut plus_tard = interne(Etat::Attente);
        plus_tard.prochaine = maintenant + INTERVALLE;
        assert_eq!(
            a_faire(
                &mut plus_tard,
                Some(ModeDeMiseAJour::Automatique),
                maintenant
            ),
            None
        );

        for mode in [None, Some(ModeDeMiseAJour::Manuelle)] {
            let mut demandee = interne(Etat::Attente);
            demandee.demande = Some(Demande::Rechercher);
            assert_eq!(
                a_faire(&mut demandee, mode, maintenant),
                Some(Tache::Rechercher { installer: false })
            );
            assert_eq!(demandee.demande, None, "une demande ne se fait qu'une fois");
        }
    }

    #[test]
    fn rien_ne_se_fait_une_fois_installee_ni_pour_une_version_d_essai() {
        let maintenant = SystemTime::now();
        for etat in [
            Etat::Installee(Version(0, 5, 0)),
            Etat::Inactive(Inactive::Essai),
            Etat::Recherche,
            Etat::Telechargement(Version(0, 5, 0)),
        ] {
            let mut i = interne(etat.clone());
            i.demande = Some(Demande::Rechercher);
            assert_eq!(
                a_faire(&mut i, Some(ModeDeMiseAJour::Automatique), maintenant),
                None,
                "{etat:?}"
            );
        }
    }

    fn publication(version: Version) -> Publication {
        Publication {
            version,
            nom: format!("capture-craft-{version}-linux-x86_64.tar.gz"),
            dossier: format!("capture-craft-{version}-linux-x86_64"),
            archive: format!("https://gitlab.yg-devworks.com/{version}.tar.gz"),
            empreintes: "https://gitlab.yg-devworks.com/SHA256SUMS".into(),
        }
    }

    #[test]
    fn installer_demande_une_version_trouvee() {
        let maintenant = SystemTime::now();
        let mut rien = interne(Etat::AJour { quand: maintenant });
        rien.demande = Some(Demande::Installer);
        assert_eq!(a_faire(&mut rien, None, maintenant), None);
        let p = publication(Version(0, 5, 0));
        for etat in [
            Etat::Disponible(p.clone()),
            Etat::Echec {
                raison: "disque plein".into(),
                quand: maintenant,
                publication: Some(p.clone()),
            },
        ] {
            let mut i = interne(etat);
            i.prochaine = maintenant + INTERVALLE;
            i.demande = Some(Demande::Installer);
            assert_eq!(
                a_faire(&mut i, Some(ModeDeMiseAJour::Manuelle), maintenant),
                Some(Tache::Installer(p.clone()))
            );
        }
    }

    /// Un système inventé : une release, et le compte de ce qu'on lui a fait installer.
    struct Faux {
        release: Result<String, String>,
        installe: Arc<AtomicUsize>,
        echec: Option<String>,
    }

    impl Systeme for Faux {
        fn lire(&self, _adresse: &str) -> Result<String, String> {
            self.release.clone()
        }
        fn installer(&self, _publication: &Publication) -> Result<(), String> {
            self.installe.fetch_add(1, Ordering::SeqCst);
            self.echec.clone().map_or(Ok(()), Err)
        }
    }

    fn commun(version: Version) -> Commun {
        Commun {
            interne: Mutex::new(interne(Etat::Attente)),
            signal: Condvar::new(),
            version,
            reelle: None,
            adresse: ADRESSE.into(),
            reveil: Box::new(|| {}),
            relance: AtomicBool::new(false),
            installation: Err("aucune".into()),
        }
    }

    /// Les états par lesquels passe une tâche, et le nombre d'installations.
    fn derouler(
        installee: Version,
        tag: &str,
        tache: Tache,
        echec: Option<&str>,
    ) -> (Vec<Etat>, usize) {
        let installe = Arc::new(AtomicUsize::new(0));
        let faux = Faux {
            release: Ok(release(tag, "gitlab.yg-devworks.com")),
            installe: Arc::clone(&installe),
            echec: echec.map(str::to_owned),
        };
        let etats = Mutex::new(Vec::new());
        travailler(&commun(installee), &faux, tache, &|etat, _| {
            etats.lock().unwrap().push(etat)
        });
        let etats = etats.into_inner().unwrap();
        (etats, installe.load(Ordering::SeqCst))
    }

    /// N'a de sens que sur un système dont une version est publiée.
    #[test]
    fn une_version_plus_recente_s_installe_en_automatique_et_se_propose_sinon() {
        if ARCHIVE.is_none() {
            return;
        }
        let v = Version(0, 4, 0);
        let (etats, installees) =
            derouler(v, "v0.5.0", Tache::Rechercher { installer: true }, None);
        assert_eq!(installees, 1);
        assert_eq!(etats.last(), Some(&Etat::Installee(Version(0, 5, 0))));

        let (etats, installees) =
            derouler(v, "v0.5.0", Tache::Rechercher { installer: false }, None);
        assert_eq!(installees, 0);
        assert!(
            matches!(etats.last(), Some(Etat::Disponible(p)) if p.version == Version(0, 5, 0)),
            "{etats:?}"
        );

        // La même, ou une plus ancienne : à jour, rien d'installé.
        for tag in ["v0.4.0", "v0.3.9"] {
            let (etats, installees) = derouler(v, tag, Tache::Rechercher { installer: true }, None);
            assert_eq!(installees, 0, "{tag}");
            assert!(
                matches!(etats.last(), Some(Etat::AJour { .. })),
                "{tag} : {etats:?}"
            );
        }
    }

    /// Une installation qui échoue reste un échec — qui garde la version, pour la réessayer.
    #[test]
    fn un_echec_d_installation_se_dit_et_garde_la_version() {
        if ARCHIVE.is_none() {
            return;
        }
        let (etats, _) = derouler(
            Version(0, 4, 0),
            "v0.5.0",
            Tache::Rechercher { installer: true },
            Some("le dossier ne s'écrit pas"),
        );
        match etats.last() {
            Some(Etat::Echec {
                raison,
                publication: Some(p),
                ..
            }) => {
                assert!(raison.contains("ne s'écrit pas"));
                assert_eq!(p.version, Version(0, 5, 0));
            }
            autre => panic!("{autre:?}"),
        }
    }
    /// Un téléchargement coupé se retente dans l'heure, comme une recherche : la date du
    /// lendemain, posée avant l'installation, laisserait l'ancienne version un jour de plus.
    #[test]
    fn une_installation_automatique_qui_echoue_se_retente_dans_l_heure() {
        if ARCHIVE.is_none() {
            return;
        }
        let prochaine = |echec: Option<&str>| {
            let faux = Faux {
                release: Ok(release("v0.5.0", "gitlab.yg-devworks.com")),
                installe: Arc::new(AtomicUsize::new(0)),
                echec: echec.map(str::to_owned),
            };
            let derniere = Mutex::new(None);
            travailler(
                &commun(Version(0, 4, 0)),
                &faux,
                Tache::Rechercher { installer: true },
                &|_, quand| {
                    if quand.is_some() {
                        *derniere.lock().unwrap() = quand;
                    }
                },
            );
            let quand = derniere.into_inner().unwrap().unwrap();
            quand.duration_since(SystemTime::now()).unwrap()
        };
        assert!(prochaine(Some("connexion coupée")) <= APRES_UN_ECHEC);
        // Installée, rien ne presse.
        assert!(prochaine(None) > APRES_UN_ECHEC);
    }
}
