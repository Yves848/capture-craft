//! L'arrêt imprévu : l'écrire, rendre l'écran, se relancer — issue #85, ADR 0080.
//!
//! Capture-Craft vit en tâche de fond. Mort en silence, il ne laisse qu'un raccourci qui ne
//! répond plus, et rien ne dit pourquoi. Trois arrêts passent par ici :
//!
//! - **la carte graphique perdue** : mise en veille, pilote remplacé, bureau à distance, mémoire
//!   épuisée. `wgpu` rend alors tout invalide, et ne le dit qu'à qui a posé un rappel ; sans lui,
//!   le premier dessin suivant panique sur un tampon refusé, sans la cause ;
//! - **une panique du fil principal** ;
//! - **une fenêtre qui n'a pas pu s'ouvrir** au lancement.
//!
//! Chacun s'écrit dans `incidents.log`, à côté de la configuration : la cause, et les derniers
//! avertissements des bibliothèques, que l'application taisait. Le fichier reste sur la machine.
//! Puis une nouvelle instance attend la fin de celle-ci et le dit à l'accueil.
//!
//! Un pilote qu'on remplace met quelques secondes à revenir : une relance qui s'arrête à son tour
//! dans la minute en lance une autre, qui attend davantage ([`ATTENTES`]). La dernière le dit par
//! un message du système, et s'en tient là.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError, mpsc};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use eframe::wgpu;

use crate::langue::tr;
use crate::mise_a_jour;

/// Dit à l'instance relancée ce qu'on attend d'elle : le rang de la relance, de 1 à la taille
/// d'[`ATTENTES`], ou [`DIRE`].
const VARIABLE: &str = "CAPTURE_CRAFT_APRES_INCIDENT";
/// Ce qu'attend chaque relance avant d'ouvrir une fenêtre.
const ATTENTES: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_secs(5),
    Duration::from_secs(20),
];
/// Sous Windows, montrer le message seul, sans ouvrir l'application.
const DIRE: &str = "dire";

const FICHIER: &str = "incidents.log";
/// Ce que garde le journal : les derniers incidents, pas toute la vie de l'application.
const TAILLE_DU_JOURNAL: usize = 64 * 1024;
/// Les avertissements qu'on garde en mémoire pour l'incident suivant.
const LIGNES: usize = 40;
const LONGUEUR_D_UNE_LIGNE: usize = 600;
/// Une instance relancée qui vit plus longtemps est repartie : l'incident suivant est un autre.
const RECIDIVE: Duration = Duration::from_secs(60);
/// Le temps laissé au bureau pour se rendre : la panique a pu survenir en plein dialogue avec lui.
const BUREAU: Duration = Duration::from_secs(1);

struct Vie {
    debut: Instant,
    fil_principal: ThreadId,
    /// Le rang de la relance ; 0 pour un lancement ordinaire.
    relance: usize,
    factice: bool,
}

static VIE: OnceLock<Vie> = OnceLock::new();
static AVERTISSEMENTS: Mutex<Avertissements> = Mutex::new(Avertissements(VecDeque::new()));
static EN_COURS: AtomicBool = AtomicBool::new(false);
static ERREUR_DE_LA_BOUCLE: OnceLock<String> = OnceLock::new();

/// Les derniers avertissements des bibliothèques. Une ligne répétée ne chasse pas les autres :
/// `wgpu` redit la même à chaque dessin.
struct Avertissements(VecDeque<String>);

impl Avertissements {
    fn garder(&mut self, ligne: String) {
        let ligne: String = ligne.chars().take(LONGUEUR_D_UNE_LIGNE).collect();
        if self.0.contains(&ligne) {
            return;
        }
        if self.0.len() == LIGNES {
            self.0.pop_front();
        }
        self.0.push_back(ligne);
    }
}

/// Le journal des bibliothèques, en mémoire seulement : rien ne s'écrit tant que rien ne casse.
struct Ecoute;

impl log::Log for Ecoute {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Warn
    }

    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        // La boucle d'eframe s'arrête sur une erreur sans la rendre à qui l'a lancée, quand il
        // l'a lancée lui-même, comme sous Linux : elle ne la confie qu'à ce journal.
        if r.level() == log::Level::Error && r.target() == "eframe::native::run" {
            let _ = ERREUR_DE_LA_BOUCLE.set(r.args().to_string());
        }
        garder(format!("{} {} : {}", r.level(), r.target(), r.args()));
    }

    fn flush(&self) {}
}

fn garder(ligne: String) {
    AVERTISSEMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .garder(ligne);
}

/// À appeler une fois, du fil principal, la langue choisie et avant la première fenêtre. Rend
/// faux quand ce processus n'existait que pour dire l'arrêt du précédent : il a fini.
pub fn installer(factice: bool) -> bool {
    let voulu = std::env::var(VARIABLE).unwrap_or_default();
    if voulu == DIRE {
        dire();
        return false;
    }
    // Ce que nous lancerons nous-mêmes — un navigateur, un outil — n'a pas à en hériter.
    // SAFETY : l'application n'a encore qu'un fil.
    unsafe { std::env::remove_var(VARIABLE) };
    let relance: usize = voulu.parse().unwrap_or(0);
    if let Some(attente) = relance.checked_sub(1).and_then(|rang| ATTENTES.get(rang)) {
        std::thread::sleep(*attente);
    }
    let _ = VIE.set(Vie {
        debut: Instant::now(),
        fil_principal: std::thread::current().id(),
        relance,
        factice,
    });
    if log::set_logger(&Ecoute).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
    let avant = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |infos| {
        avant(infos);
        // Un fil de travail qui panique ne ferme pas l'application : son résultat manque, et
        // l'application le dit à sa place. On n'en garde que la trace.
        let principal = VIE
            .get()
            .is_some_and(|v| v.fil_principal == std::thread::current().id());
        if principal {
            finir(&infos.to_string());
        }
        garder(format!("PANIC {infos}"));
    }));
    true
}

/// Le message de l'accueil, quand cette instance remplace une autre qui s'est arrêtée.
pub fn message_de_l_accueil() -> Option<String> {
    (VIE.get()?.relance > 0).then(|| (tr().incident.relancee)(&emplacement()))
}

/// L'erreur qui a arrêté la boucle d'événements, si elle ne s'est pas fermée d'elle-même.
/// Ailleurs que sous Linux, eframe la rend à qui l'a lancé.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn erreur_de_la_boucle() -> Option<&'static str> {
    ERREUR_DE_LA_BOUCLE.get().map(String::as_str)
}

/// Écoute la perte de la carte graphique. Sans ce rappel, `wgpu` la tait.
pub fn surveiller(carte: &wgpu::Device) {
    carte.set_device_lost_callback(|raison, message| {
        if let Some(cause) = carte_perdue(raison, &message) {
            finir(&cause);
        }
    });
}

/// `Destroyed` est la fin normale : l'application rend la carte en se fermant.
fn carte_perdue(raison: wgpu::DeviceLostReason, message: &str) -> Option<String> {
    (!matches!(raison, wgpu::DeviceLostReason::Destroyed))
        .then(|| format!("carte graphique perdue ({raison:?}) : {message}"))
}

/// Ce qui suit un arrêt imprévu.
#[derive(Debug, PartialEq)]
enum Apres {
    /// Avec le rang de la relance.
    Relancer(usize),
    Dire,
}

fn apres(relance: usize, vecu: Duration) -> Apres {
    let deja = if vecu < RECIDIVE { relance } else { 0 };
    if deja < ATTENTES.len() {
        Apres::Relancer(deja + 1)
    } else {
        Apres::Dire
    }
}

/// Écrit l'incident, rend l'écran, passe la main, et arrête ce processus.
pub fn finir(cause: &str) -> ! {
    // Une seconde panique, pendant qu'on traite la première : il n'y a plus rien à tenter.
    if !EN_COURS.swap(true, Ordering::SeqCst) {
        #[cfg(target_os = "linux")]
        if crate::linux::bureau_parti() {
            s_arreter();
        }
        if let Ok(fichier) = fichier() {
            let _ = noter(&fichier, &entree(cause));
        }
        rendre_l_ecran();
        let vie = VIE.get();
        let suite = apres(
            vie.map_or(0, |v| v.relance),
            vie.map_or(Duration::ZERO, |v| v.debut.elapsed()),
        );
        let factice = vie.is_some_and(|v| v.factice);
        let relancee = match suite {
            Apres::Relancer(rang) => relancer(&rang.to_string(), factice).is_ok(),
            Apres::Dire => false,
        };
        if !relancee {
            annoncer();
        }
    }
    s_arreter()
}

/// Sur un autre fil, et pas plus d'une seconde : la panique peut tenir un verrou que le bureau
/// attend. Les fenêtres, elles, se ferment avec le processus.
fn rendre_l_ecran() {
    let (fini, attendre) = mpsc::channel();
    std::thread::spawn(move || {
        crate::plateforme::fermer_la_selection();
        let _ = fini.send(());
    });
    let _ = attendre.recv_timeout(BUREAU);
}

/// S'arrête sans dérouler la pile ni les fermetures du pilote graphique : ce sont elles qui
/// peuvent ne jamais rendre la main quand la carte est perdue.
fn s_arreter() -> ! {
    const CODE: i32 = 101;
    #[cfg(unix)]
    // SAFETY : `_exit` n'a pas de condition ; rien ne s'exécute après lui.
    unsafe {
        libc::_exit(CODE)
    }
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
        // SAFETY : la poignée est celle de ce processus, toujours valable.
        let _ = unsafe { TerminateProcess(GetCurrentProcess(), CODE as u32) };
        std::process::exit(CODE)
    }
}

fn relancer(role: &str, factice: bool) -> std::io::Result<()> {
    let application = mise_a_jour::application_a_relancer()?;
    let mut commande = mise_a_jour::commande_de_relance(
        &application,
        &[
            (
                mise_a_jour::VARIABLE_ATTENDRE,
                &std::process::id().to_string(),
            ),
            (VARIABLE, role),
        ],
        // Le fichier ouvert au lancement n'est pas repris : c'est peut-être lui, la cause.
        if factice { &["--factice"] } else { &[] },
    );
    commande.spawn().map(drop)
}

/// L'application ne se relance plus : le système le dit à sa place.
fn annoncer() {
    #[cfg(windows)]
    // Pas depuis ce processus : l'écran figé, encore au premier plan, couvrirait le message.
    let _ = relancer(DIRE, false);
    #[cfg(not(windows))]
    dire();
}

fn dire() {
    let titre = tr().incident.titre;
    let texte = (tr().incident.arretee)(&emplacement());
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv"])
        .args([
            "-e",
            "display alert (item 1 of argv) message (item 2 of argv)",
        ])
        .args(["-e", "end run", titre, &texte])
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("notify-send")
        .args(["--app-name", "Capture-Craft", "--urgency", "critical"])
        .args([titre, &texte])
        .spawn();
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
        };
        use windows::core::HSTRING;
        // SAFETY : les deux textes vivent jusqu'à la fin de l'appel, qui attend la réponse.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(texte),
                &HSTRING::from(titre),
                MB_OK | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND,
            );
        }
    }
}

fn fichier() -> Result<PathBuf, String> {
    Ok(crate::configuration::fichier_du_systeme()?.with_file_name(FICHIER))
}

fn emplacement() -> String {
    fichier().map_or_else(|_| FICHIER.to_owned(), |f| f.display().to_string())
}

fn entree(cause: &str) -> String {
    let avertissements = AVERTISSEMENTS
        .try_lock()
        .map(|a| a.0.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut texte = format!(
        "== {} · {} · {} {}\n{cause}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    for ligne in avertissements {
        texte += &format!("  {ligne}\n");
    }
    texte
}

/// Ajoute au journal, et n'en garde que la fin : des incidents entiers, le dernier toujours.
fn noter(fichier: &Path, entree: &str) -> std::io::Result<()> {
    if let Some(dossier) = fichier.parent() {
        std::fs::create_dir_all(dossier)?;
    }
    let avant = std::fs::read(fichier).unwrap_or_default();
    let avant = String::from_utf8_lossy(&avant);
    let place = TAILLE_DU_JOURNAL.saturating_sub(entree.len());
    let garde = if avant.len() <= place {
        avant.as_ref()
    } else {
        avant
            .match_indices("== ")
            .map(|(debut, _)| debut)
            .filter(|&debut| debut == 0 || avant.as_bytes()[debut - 1] == b'\n')
            .find(|&debut| avant.len() - debut <= place)
            .map_or("", |debut| &avant[debut..])
    };
    crate::disque::poser(
        &fichier.with_extension("tmp"),
        fichier,
        format!("{garde}{entree}").as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'application rend la carte en se fermant : ce n'est pas un incident. Tout le reste en
    /// est un, et le message de `wgpu` arrive jusqu'au journal.
    #[test]
    fn la_perte_de_la_carte_se_dit_mais_pas_la_fermeture() {
        assert_eq!(
            carte_perdue(wgpu::DeviceLostReason::Destroyed, "Device destroyed"),
            None
        );
        let cause =
            carte_perdue(wgpu::DeviceLostReason::Unknown, "Not enough memory left").unwrap();
        assert!(cause.contains("Not enough memory left"), "{cause}");
    }

    /// Une carte absente pour de bon ferait se relancer l'application sans fin ; une carte qui
    /// revient après quelques secondes mérite plus d'un essai.
    #[test]
    fn les_relances_qui_meurent_aussitot_ont_une_fin() {
        let court = RECIDIVE - Duration::from_secs(1);
        let mut relances = 0;
        let mut rang = 0;
        while let Apres::Relancer(suivant) = apres(rang, court) {
            relances += 1;
            rang = suivant;
            assert!(relances < 10, "sans fin");
        }
        assert_eq!(relances, ATTENTES.len());
        assert_eq!(apres(rang, RECIDIVE), Apres::Relancer(1), "repartie");
    }

    /// Sous Linux, la boucle est la nôtre, et eframe n'y rend pas l'erreur qui l'arrête : un
    /// lancement sans carte graphique finissait en succès, sans un mot.
    #[test]
    fn l_erreur_qu_eframe_garde_pour_son_journal_se_retrouve() {
        use log::Log;
        let dire = |niveau, cible: &str, message: &str| {
            Ecoute.log(
                &log::Record::builder()
                    .level(niveau)
                    .target(cible)
                    .args(format_args!("{message}"))
                    .build(),
            );
        };
        dire(log::Level::Error, "wgpu_core", "tampon refusé");
        dire(log::Level::Warn, "eframe::native::run", "un avertissement");
        assert_eq!(erreur_de_la_boucle(), None);
        dire(log::Level::Error, "eframe::native::run", "pas de carte");
        assert_eq!(erreur_de_la_boucle(), Some("pas de carte"));
    }

    #[test]
    fn un_avertissement_repete_ne_chasse_pas_la_cause() {
        let mut a = Avertissements(VecDeque::new());
        a.garder("la cause".into());
        for _ in 0..LIGNES * 3 {
            a.garder("tampon refusé".into());
        }
        assert_eq!(a.0, ["la cause", "tampon refusé"]);
        for n in 0..LIGNES * 2 {
            a.garder(format!("{n}"));
        }
        assert_eq!(a.0.len(), LIGNES);
        assert_eq!(a.0.back().unwrap(), &format!("{}", LIGNES * 2 - 1));
    }

    #[test]
    fn le_journal_garde_les_derniers_incidents_entiers() {
        let dossier =
            std::env::temp_dir().join(format!("capture-craft-incident-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        let fichier = dossier.join("Capture-Craft").join(FICHIER);
        for n in 0..200 {
            noter(&fichier, &format!("== {n}\n{}\n", "x".repeat(1000))).unwrap();
        }
        let texte = std::fs::read_to_string(&fichier).unwrap();
        assert!(texte.len() <= TAILLE_DU_JOURNAL);
        assert!(texte.starts_with("== "), "{}", &texte[..20]);
        assert!(texte.contains("== 199\n") && texte.contains("== 198\n"));
        assert!(!texte.contains("== 0\n"));
        let _ = std::fs::remove_dir_all(&dossier);
    }
}
