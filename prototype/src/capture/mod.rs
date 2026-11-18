//! Le contrat de capture du prototype, et le choix de sa réalisation.
//!
//! Trois réalisations : ScreenCaptureKit sous macOS, Windows Graphics Capture sous
//! Windows, et une factice, seule disponible sous Linux, qui fabrique deux écrans de
//! densités différentes pour exercer la sélection sans rien capturer.

use crate::geometrie::ImageRvba;
use serde::Serialize;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub mod factice;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// Ce que le système dit d'un écran.
#[derive(Clone, Debug, Serialize)]
pub struct Ecran {
    /// Rang dans l'énumération de la réalisation de capture.
    pub rang: usize,
    pub nom: String,
    /// Coin haut-gauche et taille, en points, dans le repère global du système.
    /// Absents quand la réalisation ne les fournit pas.
    pub origine_points: Option<[f32; 2]>,
    pub taille_points: Option<[f32; 2]>,
    /// Pixels par point annoncés par le système de capture.
    pub densite: Option<f32>,
}

/// Le résultat de la capture d'un écran : une image, ou la raison de son absence.
pub struct Prise {
    pub ecran: Ecran,
    pub image: Result<ImageRvba, String>,
    pub duree_ms: f64,
    /// Ce que la réalisation a appris de bas niveau, pour le rapport.
    pub details: Vec<String>,
}

/// L'état de l'autorisation de capturer l'écran.
#[derive(Clone, Debug, Serialize)]
pub struct Autorisation {
    pub accordee: bool,
    pub detail: String,
}

pub fn nom_de_la_realisation(factice: bool) -> &'static str {
    if factice {
        return "factice";
    }
    #[cfg(target_os = "macos")]
    return "ScreenCaptureKit";
    #[cfg(target_os = "windows")]
    return "Windows Graphics Capture";
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return "factice";
}

/// Vérifie l'autorisation avant toute capture. Sans elle, on ne capture pas : une capture
/// non autorisée rend une image plausible et fausse plutôt qu'une erreur.
pub fn autorisation(factice: bool) -> Autorisation {
    if factice {
        return Autorisation { accordee: true, detail: "réalisation factice : rien à autoriser".into() };
    }
    #[cfg(target_os = "macos")]
    return macos::autorisation();
    #[cfg(target_os = "windows")]
    return Autorisation {
        accordee: true,
        detail: "Windows ne demande pas d'autorisation pour une application de bureau".into(),
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return Autorisation { accordee: true, detail: "réalisation factice : rien à autoriser".into() };
}

/// Capture tous les écrans, l'un après l'autre.
pub fn capturer_tout(factice: bool) -> Result<Vec<Prise>, String> {
    if factice {
        return Ok(factice::capturer_tout());
    }
    #[cfg(target_os = "macos")]
    return macos::capturer_tout();
    #[cfg(target_os = "windows")]
    return windows::capturer_tout();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return Ok(factice::capturer_tout());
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
        Err(RecvTimeoutError::Timeout) => Err(format!("aucune image reçue en {} secondes", delai.as_secs())),
        Err(RecvTimeoutError::Disconnected) => {
            // L'émetteur est lâché un instant avant que le fil ne rende sa raison : on lui
            // laisse le temps de finir, sans s'y suspendre pour toujours.
            let limite = Instant::now() + Duration::from_secs(2);
            while !fil.is_finished() && Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(5));
            }
            if !fil.is_finished() {
                return Err("la session de capture s'est interrompue sans rendre d'image ni de raison".into());
            }
            match fil.join() {
                Ok(Err(e)) => Err(format!("la session de capture a échoué : {e}")),
                Ok(Ok(())) => Err("la session de capture s'est terminée sans rendre d'image".into()),
                Err(_) => Err("le fil de capture s'est arrêté sur une panique".into()),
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
        assert!(erreur.contains("bordure refusée"), "raison perdue : {erreur}");
        assert!(debut.elapsed() < Duration::from_secs(2), "le délai entier a été attendu");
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
