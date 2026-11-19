//! Capture-Craft, l'application. Pour l'instant, l'éditeur : ouvrir une capture, l'annoter
//! à la souris, l'enregistrer, l'exporter, la copier (issue #6).
//!
//! `capture-craft [FICHIER]` — FICHIER, une image PNG ou un document `.json`, s'ouvre au
//! lancement.

// Sous Windows, pas de console noire derrière la fenêtre.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod apparence;
mod appli;
mod composants;
mod fichiers;
mod icones;
mod modele;
mod rendu;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    let a_ouvrir = std::env::args_os()
        .nth(1)
        .filter(|a| !a.to_string_lossy().starts_with("-psn_"))
        .map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Capture-Craft")
            .with_app_id("capture-craft")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([720.0, 420.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Capture-Craft",
        options,
        Box::new(move |cc| Ok(Box::new(appli::Appli::new(cc, a_ouvrir)))),
    )
}
