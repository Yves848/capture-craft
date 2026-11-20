//! Le chrome de macOS en contrôles AppKit (ADR 0024) : la barre d'outils d'une fenêtre, la
//! barre des réglages en accessoire de sa barre de titre, le panneau de l'accueil, l'alerte
//! en feuille, et ce que la fenêtre dit de son document.
//!
//! Chaque fenêtre décrit son chrome à chaque passe (`chrome.rs`) ; ce module le réalise
//! dans la fenêtre de macOS qu'egui a montée, ne touche aux contrôles que lorsque la
//! description change, et rend les clics reçus depuis la passe précédente. Quand la fenêtre
//! de macOS reste introuvable, elles ne rendent rien (`None`), et l'appelant dessine le
//! chrome avec egui : une fenêtre sans barre, ou une fermeture qui attend une alerte jamais
//! posée, ne se verraient pas autrement. Hors de macOS, elles ne rendent jamais rien.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(target_os = "macos"))]
mod ailleurs {
    use std::path::Path;

    use eframe::egui;

    use crate::chrome::{Barre, Evenement, Panneau, Rangee};
    use crate::composants::Reponse;

    pub fn barre(_ctx: &egui::Context, _barre: &Barre) -> Option<Vec<Evenement>> {
        None
    }

    pub fn rangee(_ctx: &egui::Context, _rangee: &Rangee) -> Option<Vec<Evenement>> {
        None
    }

    pub fn panneau(_ctx: &egui::Context, _panneau: Option<&Panneau>) -> Option<Vec<Evenement>> {
        None
    }

    pub fn alerte(
        _ctx: &egui::Context,
        _id: egui::Id,
        _titre: &str,
        _texte: &str,
        _etiquettes: [&str; 3],
        _ordre: [Reponse; 3],
    ) -> Option<Option<Reponse>> {
        None
    }

    pub fn document(_ctx: &egui::Context, _modifie: bool, _chemin: Option<&Path>) {}
}
#[cfg(not(target_os = "macos"))]
pub use ailleurs::*;
