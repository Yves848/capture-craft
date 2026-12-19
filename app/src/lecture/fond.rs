//! La lecture du texte des captures, en tâche de fond — issue #63, ADR 0048.
//!
//! Le texte d'une capture se lit une fois, sur la machine qui l'a prise, et se garde à côté
//! de son document (spécification, § 5.1) : la recherche de la bibliothèque le trouve là. Un
//! seul fil s'en charge, pour la capture qu'on vient de prendre comme pour les anciennes. Il
//! fait des passes sur la bibliothèque, de la capture la plus récente à la plus ancienne ;
//! une capture rangée, un enregistrement de l'éditeur le réveillent, et la passe reprend en
//! tête : la nouvelle capture n'attend pas que les anciennes soient lues.
//!
//! Les pannes gardées ici :
//!
//! - **une capture qui en bloque d'autres** : une capture dont la lecture échoue n'est plus
//!   essayée de la session, et la passe continue. Elle se réessaie au lancement suivant ;
//! - **un moteur qui ne lit rien, essayé sur toute la bibliothèque** : après
//!   [`ECHECS_A_LA_SUITE`] échecs à la suite, la passe s'arrête. Le dernier échec reste dit,
//!   tant qu'aucune lecture n'a réussi depuis (spécification, § 5.5) ;
//! - **une machine occupée des heures par l'arriéré** : entre deux lectures, le fil se repose
//!   autant qu'il a lu. L'arriéré prend deux fois plus de temps, la moitié de la machine.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use ccraft_coeur::{ImageRvba, TexteReconnu};

use crate::bibliotheque::{self, Bibliotheque};
use crate::langue::tr;
use crate::textes;

/// Les échecs à la suite au-delà desquels une passe s'arrête : ce n'est plus une capture qui
/// ne se lit pas, c'est le moteur — une langue que le système ne lit pas, Tesseract absent.
/// Une capture abîmée, seule, ne l'arrête pas.
pub const ECHECS_A_LA_SUITE: usize = 3;

/// Ce qui lit le texte d'une image : le moteur du système, en vrai ; un autre, dans les tests.
pub type Moteur = Box<dyn FnMut(&ImageRvba) -> Result<TexteReconnu, String> + Send>;

/// Ce que la lecture a fait, pour qui la montre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Etat {
    /// Les textes écrits depuis le lancement : quand le nombre change, la bibliothèque se
    /// relit, et la recherche les trouve.
    pub ecrits: u64,
    /// Le dernier échec, la capture où il s'est produit en tête, tant qu'aucune lecture n'a
    /// réussi depuis.
    pub echec: Option<String>,
}

/// La lecture en tâche de fond : son fil, ce qui le réveille, et ce qu'il a fait.
pub struct LectureDeFond {
    reveil: Sender<()>,
    etat: Arc<Mutex<Etat>>,
}

impl LectureDeFond {
    /// Lance le fil sur la bibliothèque de racine `racine`. Il fait aussitôt une passe : ce
    /// qu'ont rangé les versions d'avant, ou une session interrompue, se lit. `signal` est
    /// appelé chaque fois que l'[`Etat`] change. Le fil s'arrête quand la `LectureDeFond`
    /// disparaît.
    pub fn demarrer(
        racine: PathBuf,
        moteur: Moteur,
        signal: impl Fn() + Send + 'static,
    ) -> LectureDeFond {
        let (reveil, reveils) = mpsc::channel();
        let etat = Arc::new(Mutex::new(Etat::default()));
        let partage = Arc::clone(&etat);
        let lancee = std::thread::Builder::new()
            .name("lecture-du-texte".into())
            .spawn(move || {
                let bibliotheque = Bibliotheque::a(racine);
                let mut lecteur = Lecteur::new(moteur);
                loop {
                    let fin = lecteur.passe(&bibliotheque, &partage, &signal, &mut |duree| {
                        attendre(&reveils, Some(duree))
                    });
                    let suite = match fin {
                        Fin::Finie => attendre(&reveils, None),
                        Fin::Reveillee => Attente::Reveillee,
                        Fin::Arretee => Attente::Arretee,
                    };
                    if suite == Attente::Arretee {
                        return;
                    }
                }
            });
        if let Err(e) = lancee {
            verrou(&etat).echec =
                Some((tr().bibliotheque.lecture_du_texte_refusee)(&e.to_string()));
        }
        LectureDeFond { reveil, etat }
    }

    /// Une capture vient d'être rangée, ou réécrite : la passe reprend par la plus récente.
    pub fn reveiller(&self) {
        let _ = self.reveil.send(());
    }

    pub fn etat(&self) -> Etat {
        verrou(&self.etat).clone()
    }
}

fn verrou(etat: &Mutex<Etat>) -> MutexGuard<'_, Etat> {
    etat.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ce qu'a donné une attente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attente {
    /// Le temps a passé sans rien d'autre.
    Ecoulee,
    /// Une capture a été rangée ou réécrite : on repart de la plus récente.
    Reveillee,
    /// La `LectureDeFond` a disparu : l'application se ferme.
    Arretee,
}

/// Attend `duree`, ou un réveil sans limite. Les réveils arrivés entre-temps comptent pour
/// un : une seule passe les lit tous.
fn attendre(reveils: &Receiver<()>, duree: Option<Duration>) -> Attente {
    let recu = match duree {
        Some(duree) => reveils.recv_timeout(duree),
        None => reveils.recv().map_err(|_| RecvTimeoutError::Disconnected),
    };
    match recu {
        Ok(()) => {
            while reveils.try_recv().is_ok() {}
            Attente::Reveillee
        }
        Err(RecvTimeoutError::Timeout) => Attente::Ecoulee,
        Err(RecvTimeoutError::Disconnected) => Attente::Arretee,
    }
}

/// Ce qui a mis fin à une passe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fin {
    /// Plus rien à lire, ou un moteur qui ne lit plus rien : on attend un réveil.
    Finie,
    /// Un réveil pendant un repos : on repart de la plus récente.
    Reveillee,
    /// L'application se ferme.
    Arretee,
}

/// Le lecteur d'un fil : son moteur, et les captures qu'il a échoué à lire cette session.
struct Lecteur {
    moteur: Moteur,
    /// Chaque capture par son fichier de texte et l'empreinte de son original : une capture
    /// assemblée depuis est une autre image, qui se réessaie.
    echouees: HashSet<(PathBuf, String)>,
}

impl Lecteur {
    fn new(moteur: Moteur) -> Lecteur {
        Lecteur {
            moteur,
            echouees: HashSet::new(),
        }
    }

    /// Lit, de la plus récente à la plus ancienne, les captures dont le texte manque ou ne
    /// vaut plus. Après chaque lecture, `repos` reçoit sa durée, et dit s'il faut continuer.
    fn passe(
        &mut self,
        bibliotheque: &Bibliotheque,
        etat: &Mutex<Etat>,
        signal: &dyn Fn(),
        repos: &mut dyn FnMut(Duration) -> Attente,
    ) -> Fin {
        let mut a_la_suite = 0;
        for fiche in bibliotheque.a_lire() {
            let cle = (
                fiche.texte.clone(),
                fiche.empreinte.clone().unwrap_or_default(),
            );
            if self.echouees.contains(&cle) {
                continue;
            }
            let debut = Instant::now();
            match bibliotheque::lire_le_texte(&fiche, &mut *self.moteur) {
                Ok(ecrit) => {
                    a_la_suite = 0;
                    let mut etat = verrou(etat);
                    etat.ecrits += u64::from(ecrit);
                    etat.echec = None;
                }
                Err(e) => {
                    self.echouees.insert(cle);
                    a_la_suite += 1;
                    verrou(etat).echec = Some(textes::deux_points(&fiche.nom, e));
                }
            }
            signal();
            if a_la_suite >= ECHECS_A_LA_SUITE {
                return Fin::Finie;
            }
            match repos(debut.elapsed()) {
                Attente::Ecoulee => {}
                Attente::Reveillee => return Fin::Reveillee,
                Attente::Arretee => return Fin::Arretee,
            }
        }
        Fin::Finie
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ccraft_coeur::{Horodatage, LigneLue, Provenance};

    use crate::bibliotheque::TexteLu;
    use crate::configuration::Tampon;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-lecture-de-fond-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn capture(teinte: u8) -> ImageRvba {
        let mut octets = Vec::new();
        for y in 0..12u8 {
            for x in 0..16u8 {
                octets.extend_from_slice(&[teinte, x * 16, y * 20, 255]);
            }
        }
        ImageRvba::new(16, 12, octets).unwrap()
    }

    /// Range une capture prise à `heure` heures, dans l'application `application`.
    fn ranger(bibliotheque: &Bibliotheque, heure: u8, application: &str) {
        bibliotheque
            .ranger(
                &capture(heure),
                Horodatage::new(2026, 11, 19, heure, 0, 0).unwrap(),
                Provenance {
                    date: format!("2026-11-19T{heure:02}:00:00+01:00"),
                    application: Some(application.into()),
                    fenetre: None,
                },
                &Tampon::AUCUN,
            )
            .unwrap();
    }

    /// Un moteur qui rend la teinte de l'image lue, dite en lettres — chaque capture a la
    /// sienne —, et note l'ordre de ses lectures.
    fn moteur_qui_note(lues: Arc<Mutex<Vec<u8>>>) -> Moteur {
        Box::new(move |image: &ImageRvba| {
            let teinte = image.pixel(0, 0)[0];
            lues.lock().unwrap().push(teinte);
            Ok(TexteReconnu::ranger([LigneLue {
                texte: format!("teinte {teinte}"),
                cadre: [0.0, 0.0, 10.0, 10.0],
                mots: Vec::new(),
            }]))
        })
    }

    fn sans_repos(_: Duration) -> Attente {
        Attente::Ecoulee
    }

    fn textes(bibliotheque: &Bibliotheque) -> Vec<TexteLu> {
        bibliotheque
            .inventaire()
            .captures
            .into_iter()
            .map(|f| f.texte_lu)
            .collect()
    }

    /// La plus récente d'abord : celle qu'on vient de prendre se trouve par son texte avant
    /// que l'arriéré soit lu.
    #[test]
    fn la_passe_lit_de_la_plus_recente_a_la_plus_ancienne() {
        let racine = dossier("ordre");
        let bibliotheque = Bibliotheque::a(racine.clone());
        for (heure, application) in [(9, "Mail"), (14, "Safari"), (11, "Code")] {
            ranger(&bibliotheque, heure, application);
        }
        let lues = Arc::new(Mutex::new(Vec::new()));
        let mut lecteur = Lecteur::new(moteur_qui_note(Arc::clone(&lues)));
        let etat = Mutex::new(Etat::default());
        let fin = lecteur.passe(&bibliotheque, &etat, &|| {}, &mut sans_repos);
        assert_eq!(fin, Fin::Finie);
        assert_eq!(*lues.lock().unwrap(), [14, 11, 9]);
        assert_eq!(
            *verrou(&etat),
            Etat {
                ecrits: 3,
                echec: None
            }
        );
        assert_eq!(
            textes(&bibliotheque),
            [
                TexteLu::Lu("teinte 14".into()),
                TexteLu::Lu("teinte 11".into()),
                TexteLu::Lu("teinte 9".into())
            ]
        );
        // Tout est lu : la passe suivante ne relit rien.
        lecteur.passe(&bibliotheque, &etat, &|| {}, &mut sans_repos);
        assert_eq!(lues.lock().unwrap().len(), 3);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une capture qui ne se lit pas ne bloque pas celles d'avant elle, et ne s'essaie plus
    /// de la session : la plus récente passant en tête, elle arrêterait sinon chaque passe.
    #[test]
    fn une_capture_qui_echoue_n_arrete_pas_les_autres_ni_ne_se_reessaie() {
        let racine = dossier("une-echoue");
        let bibliotheque = Bibliotheque::a(racine.clone());
        for (heure, application) in [(9, "Mail"), (14, "Safari"), (11, "Code")] {
            ranger(&bibliotheque, heure, application);
        }
        let essais = Arc::new(AtomicUsize::new(0));
        let compte = Arc::clone(&essais);
        let mut lecteur = Lecteur::new(Box::new(move |image: &ImageRvba| {
            compte.fetch_add(1, Ordering::SeqCst);
            match image.pixel(0, 0)[0] {
                11 => Err("image abîmée".into()),
                _ => Ok(TexteReconnu::default()),
            }
        }));
        let etat = Mutex::new(Etat::default());
        let signaux = AtomicUsize::new(0);
        let signal = || {
            signaux.fetch_add(1, Ordering::SeqCst);
        };
        assert_eq!(
            lecteur.passe(&bibliotheque, &etat, &signal, &mut sans_repos),
            Fin::Finie
        );
        assert_eq!(essais.load(Ordering::SeqCst), 3);
        assert_eq!(signaux.load(Ordering::SeqCst), 3);
        // La lecture d'après a réussi : l'échec ne se dit plus.
        assert_eq!(
            *verrou(&etat),
            Etat {
                ecrits: 2,
                echec: None
            }
        );
        let a_lire: Vec<_> = bibliotheque.a_lire().into_iter().map(|f| f.nom).collect();
        assert_eq!(a_lire, ["2026-11-19 11.00.00 Code"]);

        lecteur.passe(&bibliotheque, &etat, &signal, &mut sans_repos);
        assert_eq!(essais.load(Ordering::SeqCst), 3, "elle s'est réessayée");
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un moteur qui ne lit rien — une langue absente, Tesseract pas installé — ne s'essaie pas sur toute la
    /// bibliothèque : la passe s'arrête, et l'échec reste dit.
    #[test]
    fn un_moteur_qui_ne_lit_rien_arrete_la_passe_et_se_dit() {
        let racine = dossier("moteur-absent");
        let bibliotheque = Bibliotheque::a(racine.clone());
        for heure in 8..14 {
            ranger(&bibliotheque, heure, "Safari");
        }
        let essais = Arc::new(AtomicUsize::new(0));
        let compte = Arc::clone(&essais);
        let mut lecteur = Lecteur::new(Box::new(move |_: &ImageRvba| {
            compte.fetch_add(1, Ordering::SeqCst);
            Err("la langue « de » ne se lit pas".into())
        }));
        let etat = Mutex::new(Etat::default());
        assert_eq!(
            lecteur.passe(&bibliotheque, &etat, &|| {}, &mut sans_repos),
            Fin::Finie
        );
        assert_eq!(essais.load(Ordering::SeqCst), ECHECS_A_LA_SUITE);
        let echec = verrou(&etat).echec.clone().unwrap();
        assert!(echec.starts_with("2026-11-19 11.00.00 Safari"), "{echec}");
        assert!(echec.ends_with("la langue « de » ne se lit pas"), "{echec}");
        assert_eq!(bibliotheque.a_lire().len(), 6);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Entre deux lectures, le fil se repose autant qu'il a lu ; un réveil pendant le repos
    /// fait repartir de la plus récente.
    #[test]
    fn le_repos_dure_autant_que_la_lecture_et_un_reveil_l_interrompt() {
        let racine = dossier("repos");
        let bibliotheque = Bibliotheque::a(racine.clone());
        for heure in [9, 10] {
            ranger(&bibliotheque, heure, "Safari");
        }
        let mut lecteur = Lecteur::new(Box::new(|_: &ImageRvba| {
            std::thread::sleep(Duration::from_millis(30));
            Ok(TexteReconnu::default())
        }));
        let etat = Mutex::new(Etat::default());
        let mut repos = Vec::new();
        let fin = lecteur.passe(&bibliotheque, &etat, &|| {}, &mut |duree| {
            repos.push(duree);
            Attente::Reveillee
        });
        assert_eq!(fin, Fin::Reveillee);
        assert_eq!(repos.len(), 1, "la passe a continué malgré le réveil");
        assert!(repos[0] >= Duration::from_millis(30), "{:?}", repos[0]);
        assert_eq!(verrou(&etat).ecrits, 1);
        let fin = lecteur.passe(&bibliotheque, &etat, &|| {}, &mut |_| Attente::Arretee);
        assert_eq!(fin, Fin::Arretee);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Le fil lui-même : il lit ce qui est rangé dès son lancement, puis la capture rangée
    /// après qu'on l'a réveillé.
    #[test]
    fn le_fil_lit_au_lancement_puis_a_chaque_reveil() {
        let racine = dossier("fil");
        let bibliotheque = Bibliotheque::a(racine.clone());
        ranger(&bibliotheque, 9, "Mail");
        let lues = Arc::new(Mutex::new(Vec::new()));
        let (signal, signaux) = mpsc::channel();
        let lecture = LectureDeFond::demarrer(
            racine.clone(),
            moteur_qui_note(Arc::clone(&lues)),
            move || {
                let _ = signal.send(());
            },
        );
        let attendre_les_ecrits = |n: u64| {
            while lecture.etat().ecrits < n {
                signaux
                    .recv_timeout(Duration::from_secs(20))
                    .expect("la lecture ne dit plus rien");
            }
        };
        attendre_les_ecrits(1);
        ranger(&bibliotheque, 14, "Safari");
        lecture.reveiller();
        attendre_les_ecrits(2);
        assert_eq!(*lues.lock().unwrap(), [9, 14]);
        assert!(bibliotheque.a_lire().is_empty());
        drop(lecture);
        let _ = fs::remove_dir_all(&racine);
    }
}
