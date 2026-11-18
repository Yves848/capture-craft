//! Le contrat de capture du prototype, et le choix de sa réalisation.
//!
//! Trois réalisations : ScreenCaptureKit sous macOS, Windows Graphics Capture sous
//! Windows, et une factice, seule disponible sous Linux, qui fabrique deux écrans de
//! densités différentes pour exercer la sélection sans rien capturer.

use crate::geometrie::ImageRvba;
use serde::Serialize;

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
