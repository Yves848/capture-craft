//! Les dialogues de fichiers du système, sans arrêter l'application — A-23.
//!
//! On en demande un, il s'ouvre à la fin de la passe, et sa réponse se lit à une passe
//! suivante ([`suivre`]). Entre les deux, l'application vit : ses fenêtres se redessinent, et
//! le raccourci de capture répond. Les pannes gardées ici :
//!
//! - **le dialogue perdu derrière une fenêtre** : il est attaché à celle qui le demande, en
//!   feuille sous macOS ;
//! - **la feuille d'une fenêtre cachée** : `rfd`, sans fenêtre donnée, prend sous macOS la
//!   première de l'application, qui est souvent cachée. AppKit est donc appelé d'ici, et un
//!   dialogue sans fenêtre y reste seul, sans bloquer les autres ;
//! - **la réponse qui arrive trop tard** : ce qu'elle concerne a pu changer. Chaque demande
//!   porte sa suite, et qui la demande garde ce qui en dépend jusqu'à la réponse.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

#[cfg(target_os = "macos")]
mod mac;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    Ouvrir,
    Enregistrer,
    Dossier,
}

/// Le dialogue voulu.
#[derive(Clone, Debug)]
pub struct Demande {
    pub genre: Genre,
    pub titre: String,
    /// Le nom proposé, pour enregistrer.
    pub nom: Option<String>,
    /// Ce que le dialogue laisse choisir : son nom, et ses extensions.
    pub filtre: Option<(String, &'static [&'static str])>,
    /// Le dossier où il s'ouvre ; sans lui, le système choisit.
    pub dossier: Option<PathBuf>,
}

impl Demande {
    fn nouvelle(genre: Genre, titre: &str) -> Demande {
        Demande {
            genre,
            titre: titre.to_owned(),
            nom: None,
            filtre: None,
            dossier: None,
        }
    }

    pub fn ouvrir(titre: &str, filtre: &str, extensions: &'static [&'static str]) -> Demande {
        Demande {
            filtre: Some((filtre.to_owned(), extensions)),
            ..Demande::nouvelle(Genre::Ouvrir, titre)
        }
    }

    /// Enregistrer une image PNG, sous le nom proposé `nom`.
    pub fn enregistrer(titre: &str, nom: &str, filtre: &str) -> Demande {
        Demande {
            nom: Some(nom.to_owned()),
            filtre: Some((filtre.to_owned(), &["png"])),
            ..Demande::nouvelle(Genre::Enregistrer, titre)
        }
    }

    pub fn dossier(titre: &str) -> Demande {
        Demande::nouvelle(Genre::Dossier, titre)
    }

    /// S'ouvre dans `dossier`, s'il y en a un et s'il existe encore. Sous Linux, `zenity` se
    /// lance dans ce dossier : disparu, le dialogue ne s'ouvre pas et compte pour annulé.
    pub fn depuis(mut self, dossier: Option<&Path>) -> Demande {
        self.dossier = dossier.filter(|d| d.is_dir()).map(Path::to_path_buf);
        self
    }
}

/// Où le dialogue se pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Attaché à la fenêtre de la passe en cours.
    Fenetre,
    /// Seul : ce qui le demande n'a pas de fenêtre où l'attacher — le menu de l'icône, une
    /// carte de la pile, plus petite que lui.
    Seul,
}

/// Un dialogue demandé, et ce que sa réponse fera.
pub struct Dialogue<S> {
    demande: Demande,
    /// `None` tant qu'il n'est pas ouvert.
    recu: Option<Receiver<Option<PathBuf>>>,
    pub suite: S,
}

impl<S> Dialogue<S> {
    pub fn nouveau(demande: Demande, suite: S) -> Dialogue<S> {
        Dialogue {
            demande,
            recu: None,
            suite,
        }
    }

    /// Le même, dont la suite devient `f` d'elle.
    pub fn avec<T>(self, f: impl FnOnce(S) -> T) -> Dialogue<T> {
        Dialogue {
            demande: self.demande,
            recu: self.recu,
            suite: f(self.suite),
        }
    }
}

/// Ouvre le dialogue demandé s'il ne l'est pas encore, et rend sa suite une fois qu'on y a
/// répondu, avec ce qu'on y a choisi — `None` : annulé. À appeler à chaque passe de la
/// fenêtre qui le demande ; la réponse la réveille.
pub fn suivre<S>(
    dialogue: &mut Option<Dialogue<S>>,
    ctx: &egui::Context,
    place: Place,
) -> Option<(S, Option<PathBuf>)> {
    let ouvert = dialogue.as_mut()?;
    let recu = ouvert
        .recu
        .get_or_insert_with(|| ouvrir(ctx, &ouvert.demande, place));
    let reponse = match recu.try_recv() {
        Ok(reponse) => reponse,
        Err(TryRecvError::Empty) => return None,
        // Le système n'a pas su l'ouvrir, ou l'a emporté avec sa fenêtre : rien de choisi.
        Err(TryRecvError::Disconnected) => None,
    };
    dialogue.take().map(|d| (d.suite, reponse))
}

#[cfg(not(test))]
fn ouvrir(ctx: &egui::Context, demande: &Demande, place: Place) -> Receiver<Option<PathBuf>> {
    let (envoi, recu) = channel();
    let (contexte, hote) = (ctx.clone(), ctx.viewport_id());
    let fenetre = match place {
        Place::Fenetre => ctx.input(|i| i.viewport().title.clone()),
        Place::Seul => None,
    };
    // Sous macOS, une application sans icône dans le Dock montrerait son dialogue derrière
    // celle qui a la main.
    crate::plateforme::au_premier_plan();
    montrer(fenetre.as_deref(), demande, move |choisi| {
        let _ = envoi.send(choisi);
        contexte.request_repaint_of(hote);
    });
    recu
}

#[cfg(target_os = "macos")]
#[cfg_attr(test, allow(unused_imports))]
use mac::montrer;

/// Montre le dialogue sur un fil à lui, attaché à la fenêtre titrée `fenetre` sous Windows.
#[cfg(not(target_os = "macos"))]
#[cfg_attr(test, allow(dead_code))]
fn montrer(
    fenetre: Option<&str>,
    demande: &Demande,
    rendre: impl Fn(Option<PathBuf>) + Send + 'static,
) {
    let mut dialogue = rfd::FileDialog::new().set_title(&demande.titre);
    if let Some((nom, extensions)) = &demande.filtre {
        dialogue = dialogue.add_filter(nom, extensions);
    }
    if let Some(nom) = &demande.nom {
        dialogue = dialogue.set_file_name(nom);
    }
    if let Some(dossier) = &demande.dossier {
        dialogue = dialogue.set_directory(dossier);
    }
    #[cfg(target_os = "windows")]
    if let Some(poignee) = fenetre.and_then(|t| crate::plateforme::Poignee::de_la_fenetre(t).ok()) {
        dialogue = dialogue.set_parent(&poignee);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = fenetre;
    let genre = demande.genre;
    // Un fil qui ne part pas laisse tomber `rendre` : le dialogue compte pour annulé.
    let _ = std::thread::Builder::new()
        .name("dialogue".into())
        .spawn(move || {
            rendre(match genre {
                Genre::Ouvrir => dialogue.pick_file(),
                Genre::Enregistrer => dialogue.save_file(),
                Genre::Dossier => dialogue.pick_folder(),
            });
        });
}

/// Sous test, aucun dialogue ne paraît : l'essai lit ce qui serait ouvert, et y répond.
#[cfg(test)]
fn ouvrir(_ctx: &egui::Context, demande: &Demande, place: Place) -> Receiver<Option<PathBuf>> {
    let (envoi, recu) = channel();
    essai::OUVERTS.with_borrow_mut(|o| o.push((demande.clone(), place, envoi)));
    recu
}

#[cfg(test)]
pub mod essai {
    use super::*;
    use std::cell::RefCell;
    use std::sync::mpsc::Sender;

    type Ouvert = (Demande, Place, Sender<Option<PathBuf>>);

    thread_local! {
        pub(super) static OUVERTS: RefCell<Vec<Ouvert>> = const { RefCell::new(Vec::new()) };
    }

    /// Les dialogues ouverts et sans réponse : leur genre, et où ils se posent.
    pub fn ouverts() -> Vec<(Genre, Place)> {
        OUVERTS.with_borrow(|o| o.iter().map(|(d, place, _)| (d.genre, *place)).collect())
    }

    /// Répond au plus ancien — `None` : annule.
    pub fn repondre(choisi: Option<&Path>) {
        let (_, _, envoi) = OUVERTS.with_borrow_mut(|o| o.remove(0));
        let _ = envoi.send(choisi.map(Path::to_path_buf));
    }

    /// Le système emporte le plus ancien, sans réponse.
    pub fn perdre() {
        drop(OUVERTS.with_borrow_mut(|o| o.remove(0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Demandé, il s'ouvre une seule fois ; sa réponse ne se lit qu'une fois, avec sa suite.
    /// Perdu par le système, il compte pour annulé, et ne reste pas en attente pour toujours.
    #[test]
    fn un_dialogue_s_ouvre_une_fois_et_rend_sa_reponse_avec_sa_suite() {
        let ctx = egui::Context::default();
        let mut dialogue = Some(Dialogue::nouveau(Demande::dossier("Où ?"), 7));
        let mut passe = || suivre(&mut dialogue, &ctx, Place::Seul);
        assert!(passe().is_none() && passe().is_none());
        assert_eq!(essai::ouverts(), [(Genre::Dossier, Place::Seul)]);
        essai::repondre(Some(Path::new("/ici")));
        assert_eq!(passe(), Some((7, Some(PathBuf::from("/ici")))));
        assert!(passe().is_none());
        assert!(essai::ouverts().is_empty());

        let mut dialogue = Some(Dialogue::nouveau(Demande::dossier("Où ?"), 8));
        assert!(suivre(&mut dialogue, &ctx, Place::Seul).is_none());
        essai::perdre();
        assert_eq!(suivre(&mut dialogue, &ctx, Place::Seul), Some((8, None)));
        assert!(dialogue.is_none());
    }

    /// Le dossier du dernier export a pu être effacé, ou son disque retiré. Sous Linux, le
    /// dialogue s'y lance : il ne s'ouvre pas, et rien ne le dit.
    #[test]
    fn un_dossier_disparu_ne_retient_pas_le_dialogue() {
        let dir = std::env::temp_dir().join(format!("dialogue-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let demande = || Demande::dossier("Où ?");
        assert_eq!(demande().depuis(Some(&dir)).dossier, Some(dir.clone()));
        let fichier = dir.join("README.md");
        std::fs::write(&fichier, "").unwrap();
        assert_eq!(demande().depuis(Some(&fichier)).dossier, None);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(demande().depuis(Some(&dir)).dossier, None);
        assert_eq!(demande().depuis(None).dossier, None);
    }

    /// Le vrai dialogue de Windows : il s'ouvre attaché à la fenêtre qui le demande, qui
    /// continue de répondre ; validé, il rend le chemin du nom proposé ; annulé, rien.
    #[cfg(windows)]
    #[test]
    fn sous_windows_le_dialogue_tient_a_sa_fenetre_et_la_laisse_vivre() {
        use std::time::{Duration, Instant};
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, DispatchMessageW, FindWindowW, GW_OWNER, GetWindow,
            IDCANCEL, IDOK, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, PostMessageW,
            WM_COMMAND, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
        };
        use windows::core::{HSTRING, w};

        let dossier = std::env::temp_dir();
        let titre = format!("Essai du dialogue {}", std::process::id());
        // SAFETY: une fenêtre de ce fil, détruite à la fin de l'essai.
        let hote = unsafe {
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                &HSTRING::from(&titre),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                0,
                0,
                300,
                200,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        for (bouton, attendu) in [
            (IDCANCEL, None),
            (IDOK, Some(dossier.join("essai-a23.png"))),
        ] {
            let question = format!("Où ? {}", bouton.0);
            let demande = Demande::enregistrer(&question, "essai-a23.png", "Image PNG")
                .depuis(Some(&dossier));
            let (envoi, recu) = channel();
            montrer(Some(&titre), &demande, move |choisi| {
                let _ = envoi.send(choisi);
            });
            let (debut, mut vu) = (Instant::now(), false);
            let rendu = loop {
                assert!(debut.elapsed() < Duration::from_secs(30), "ouvert : {vu}");
                // SAFETY: la file de messages de ce fil, et des fenêtres relues à chaque tour.
                unsafe {
                    let mut message = MSG::default();
                    while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&message);
                    }
                    if !vu
                        && let Ok(dialogue) = FindWindowW(None, &HSTRING::from(&question))
                        && IsWindowVisible(dialogue).as_bool()
                    {
                        assert_eq!(GetWindow(dialogue, GW_OWNER).unwrap(), hote);
                        let bouton = WPARAM(bouton.0 as usize);
                        PostMessageW(Some(dialogue), WM_COMMAND, bouton, LPARAM(0)).unwrap();
                        vu = true;
                    }
                }
                if let Ok(rendu) = recu.recv_timeout(Duration::from_millis(20)) {
                    break rendu;
                }
            };
            assert!(vu, "rendu sans avoir paru");
            assert_eq!(rendu, attendu);
        }
        // SAFETY: créée par ce fil, plus haut.
        unsafe { DestroyWindow(hote) }.unwrap();
    }
}
