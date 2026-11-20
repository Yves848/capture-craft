//! Capture-Craft, l'application : elle vit en tâche de fond, capture une zone de l'écran au
//! raccourci, la range dans la bibliothèque, la montre dans une vignette, et l'annote dans
//! l'éditeur (issue #8).
//!
//! `capture-craft [--factice] [FICHIER]`
//!
//! - `FICHIER`, une image PNG ou un document `.json`, s'ouvre dans l'éditeur au lancement.
//! - `--factice` remplace la capture du système par deux écrans inventés, de densités
//!   différentes — ce que fait toujours la version Linux, où la capture n'existe pas encore.
//!
//! La variable `CAPTURE_CRAFT_BIBLIOTHEQUE` déplace la bibliothèque, `Images/Capture-Craft`
//! par défaut ; `CAPTURE_CRAFT_CONFIGURATION` désigne un autre fichier de configuration
//! (ADR 0019).

// Sous Windows, pas de console noire derrière la fenêtre.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod apercus;
mod apparence;
mod appkit;
mod appli;
mod bibliotheque;
mod cadres;
mod capture;
mod chaine;
mod chrome;
mod composants;
mod configuration;
mod fichiers;
mod gestionnaire;
mod icone_application;
mod icones;
mod langue;
mod modele;
mod natif;
mod plateforme;
mod raccourci;
mod reglages;
mod rendu;
mod selection;
mod textes;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    // Avant toute fenêtre : le système n'accepte ce réglage qu'en début de vie du processus.
    let densite = plateforme::densite_par_ecran();
    // La langue, avant le premier texte : elle se décide une fois pour toute la vie de
    // l'application (ADR 0025). Une configuration illisible ne la choisit pas : on suit le
    // système, et l'accueil dit qu'elle est illisible — dans la langue prise, d'où la
    // configuration lue après.
    langue::installer(
        configuration::langue_choisie().as_deref(),
        langue::du_systeme(),
    );
    let configuration = configuration::Partage::du_systeme();

    let mut factice = false;
    let mut a_ouvrir = None;
    for argument in std::env::args_os().skip(1) {
        if argument == "--factice" {
            factice = true;
        } else if !argument.to_string_lossy().starts_with("-psn_") {
            a_ouvrir = Some(PathBuf::from(argument));
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Capture-Craft")
            .with_app_id("capture-craft")
            .with_inner_size(chaine::taille_de_l_accueil())
            .with_resizable(false)
            .with_icon(std::sync::Arc::new(icone_application::de_la_fenetre())),
        ..Default::default()
    };
    eframe::run_native(
        "Capture-Craft",
        options,
        Box::new(move |cc| {
            Ok(Box::new(chaine::Chaine::new(
                cc,
                factice,
                a_ouvrir,
                densite,
                configuration,
            )))
        }),
    )
}
