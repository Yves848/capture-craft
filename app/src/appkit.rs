//! Ce que l'application laisse à AppKit (ADR 0024, ADR 0066) : l'alerte en feuille, et ce que la
//! fenêtre de l'éditeur dit de son document. Le reste de l'interface est dessiné.
//!
//! Quand la fenêtre de macOS reste introuvable, l'alerte ne rend rien (`None`), et l'appelant la
//! dessine avec egui : une fermeture qui attend une réponse à une alerte jamais posée ne se verrait
//! pas autrement. Hors de macOS, rien n'est jamais posé.

/// L'alerte et le document sont-ils ceux du système ? Sous macOS seulement, et quand l'allure est
/// la sienne : `CAPTURE_CRAFT_SYSTEME` peut y montrer celle d'un autre, dessinée.
pub fn natif() -> bool {
    use crate::apparence::{Systeme, systeme};
    cfg!(target_os = "macos") && systeme() == Systeme::MacOs
}

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(target_os = "macos"))]
mod ailleurs {
    use std::path::Path;

    use eframe::egui;

    use crate::composants::Reponse;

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
