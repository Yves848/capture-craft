//! La capture d'écran — ADR 0010 : un contrat, et une réalisation par système.
//!
//! ScreenCaptureKit sous macOS, Windows Graphics Capture sous Windows, `grim` sous Linux, dans
//! une session menée par Hyprland (ADR 0057), et une réalisation factice, qui fabrique deux
//! écrans de densités différentes : elle sert aux tests et à l'essai sur un affichage virtuel.
//!
//! Les réalisations de macOS et de Windows ne se contrôlent ici qu'en types : elles ne
//! tournent que sur les machines d'Yves. Chacune rend donc la raison de ce qui échoue,
//! plutôt qu'un résultat plausible.

pub mod ciblee;
pub mod factice;
pub mod geometrie;
pub mod hdr;
#[cfg(target_os = "linux")]
pub(crate) mod linux;
#[cfg(target_os = "macos")]
pub(crate) mod macos;
pub mod nos_fenetres;
#[cfg(target_os = "windows")]
pub(crate) mod windows;

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ccraft_coeur::ImageRvba;

use crate::langue::tr;

/// Où poser la fenêtre de sélection d'un écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    /// Coin haut-gauche et taille, en points d'egui : sous macOS, les points du système.
    Geometrie { origine: [f32; 2], taille: [f32; 2] },
    /// En plein écran sans bordure sur l'écran de ce rang, dans l'ordre où le système les
    /// énumère. Sous Windows : la boîte à outils et la capture les énumèrent par le même
    /// appel, `EnumDisplayMonitors`, donc dans le même ordre.
    #[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
    Moniteur(usize),
}

/// Ce que le système dit d'un écran.
#[derive(Clone, Debug)]
pub struct Ecran {
    pub rang: usize,
    pub nom: String,
    /// Le rectangle de l'écran — x, y, largeur, hauteur — dans le repère où le système
    /// place ses fenêtres : en points sous macOS, en pixels physiques sous Windows. C'est
    /// le repère de [`Fenetre::cadre`], et ce qui relie une zone choisie à la fenêtre
    /// qu'elle montre. `None` si le système ne le donne pas.
    pub cadre: Option<[f64; 4]>,
    /// La part du cadre que n'occupent ni la barre des tâches ni le Dock, dans le même
    /// repère : où poser la vignette.
    pub zone_utile: Option<[f64; 4]>,
    /// Ce que vaut un point d'une fenêtre sur cet écran, dans le repère du cadre : 1 sous
    /// macOS, la densité de l'écran sous Windows.
    pub unite_par_point: f64,
    pub placement: Placement,
}

/// La capture d'un écran : une image, ou la raison de son absence.
pub struct Prise {
    pub ecran: Ecran,
    pub image: Result<ImageRvba, String>,
    /// Ce qui s'est fait sans échouer mais mérite d'être dit : un écran HDR, par exemple.
    pub avertissements: Vec<String>,
}

/// L'état de l'autorisation de capturer l'écran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Autorisation {
    pub accordee: bool,
    pub detail: String,
}

/// Une fenêtre à l'écran au moment du raccourci, d'où se tire la provenance.
#[derive(Clone, Debug, PartialEq)]
pub struct Fenetre {
    /// Le nom de l'application, pour l'utilisateur.
    pub application: Option<String>,
    pub titre: Option<String>,
    /// Dans le repère de [`Ecran::cadre`].
    pub cadre: [f64; 4],
}

/// Une façon de capturer l'écran.
pub trait Capteur {
    /// Le nom de la réalisation, pour les messages.
    fn nom(&self) -> &'static str;

    /// À demander avant toute capture : sans autorisation, macOS rend une image grise ou le
    /// seul fond d'écran, sans erreur (spécification, § 5.4).
    fn autorisation(&self) -> Autorisation;

    /// Les fenêtres à l'écran, de la plus en avant à la plus en arrière, celles de
    /// Capture-Craft qui servent à capturer exceptées ([`nos_fenetres`]).
    fn fenetres(&self) -> Vec<Fenetre>;

    /// Où est le pointeur, dans le repère de [`Ecran::cadre`] : l'écran où la capture
    /// commence (issue #23). `None` si le système ne le dit pas — la sélection commence
    /// alors sur le premier écran.
    fn pointeur(&self) -> Option<[f64; 2]>;

    /// Capture tous les écrans.
    fn capturer_tout(&self) -> Result<Vec<Prise>, String>;

    /// L'écran est inventé : `--factice`, et les essais.
    fn invente(&self) -> bool {
        false
    }

    /// Ce système peut-il refuser la capture sans le dire, par des images d'une seule couleur ?
    fn refuse_parfois_sans_le_dire(&self) -> bool {
        true
    }

    /// Les cadres des écrans branchés, dans le repère de [`Ecran::cadre`], sans rien capturer
    /// ni demander d'autorisation (issue #60) : une vignette rouverte longtemps après sa
    /// fermeture vérifie que son écran est encore là. `None` : le système ne le dit pas, et
    /// la vignette revient où elle était.
    fn cadres_des_ecrans(&self) -> Option<Vec<[f64; 4]>> {
        None
    }
}

/// La capture du système, ou la factice quand on la demande.
pub fn du_systeme(factice: bool) -> Box<dyn Capteur> {
    if factice {
        return Box::new(factice::Factice::accordee());
    }
    #[cfg(target_os = "macos")]
    return Box::new(macos::ScreenCaptureKit);
    #[cfg(target_os = "windows")]
    return Box::new(windows::GraphicsCapture);
    #[cfg(target_os = "linux")]
    return Box::new(linux::Hyprland);
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Box::new(factice::Factice::accordee());
}

/// Attend l'image qu'un fil de capture doit envoyer, et rend la raison de son absence.
///
/// Deux absences ne se ressemblent pas. Si le délai s'écoule, le système n'a rien rendu. Si
/// l'émetteur disparaît sans rien avoir envoyé, la session s'est arrêtée avant la première
/// image, et c'est le fil qui porte la raison : il est en train de finir, on la lui demande.
/// Confondre les deux ferait annoncer « aucune image en dix secondes » pour un refus
/// immédiat du système — et ferait perdre le seul message qui dise lequel.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))] // seul Windows capture dans un fil
pub(crate) fn attendre<T>(
    depuis: &Receiver<Result<T, String>>,
    fil: JoinHandle<Result<(), String>>,
    delai: Duration,
) -> Result<T, String> {
    match depuis.recv_timeout(delai) {
        Ok(resultat) => resultat,
        Err(RecvTimeoutError::Timeout) => Err((tr().capture.aucune_image_en)(delai.as_secs())),
        Err(RecvTimeoutError::Disconnected) => {
            // L'émetteur est lâché un instant avant que le fil ne rende sa raison : on lui
            // laisse le temps de finir, sans s'y suspendre pour toujours.
            let limite = Instant::now() + Duration::from_secs(2);
            while !fil.is_finished() && Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(5));
            }
            if !fil.is_finished() {
                return Err(tr().capture.session_interrompue.into());
            }
            match fil.join() {
                Ok(Err(e)) => Err((tr().capture.session_echouee)(&e)),
                Ok(Ok(())) => Err(tr().capture.session_terminee.into()),
                Err(_) => Err(tr().capture.fil_en_panique.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn l_image_envoyee_est_rendue() {
        let (vers, depuis) = mpsc::channel();
        let fil = std::thread::spawn(move || {
            let _ = vers.send(Ok(7));
            Ok(())
        });
        assert_eq!(attendre(&depuis, fil, Duration::from_secs(5)), Ok(7));
    }

    /// Le cas que la session Windows produit quand le système la refuse : l'émetteur est
    /// lâché d'abord, la raison ne vient qu'ensuite.
    #[test]
    fn une_session_refusee_rend_sa_raison_et_pas_un_delai() {
        let (vers, depuis) = mpsc::channel::<Result<u8, String>>();
        let fil = std::thread::spawn(move || {
            drop(vers);
            std::thread::sleep(Duration::from_millis(100));
            Err("bordure refusée".to_string())
        });
        let debut = Instant::now();
        let erreur = attendre(&depuis, fil, Duration::from_secs(5)).unwrap_err();
        assert!(
            erreur.contains("bordure refusée"),
            "raison perdue : {erreur}"
        );
        assert!(
            debut.elapsed() < Duration::from_secs(2),
            "le délai entier a été attendu"
        );
    }

    #[test]
    fn un_fil_muet_donne_un_delai() {
        let (vers, depuis) = mpsc::channel::<Result<u8, String>>();
        let fil = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(vers);
            Ok(())
        });
        let erreur = attendre(&depuis, fil, Duration::from_millis(50)).unwrap_err();
        assert!(erreur.contains("aucune image reçue"), "{erreur}");
    }
}
