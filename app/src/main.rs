//! Capture-Craft, l'application : elle vit en tâche de fond, capture une zone de l'écran au
//! raccourci, la range dans la bibliothèque, la montre dans une vignette, et l'annote dans
//! l'éditeur (issue #8).
//!
//! `capture-craft [--factice] [FICHIER]`
//!
//! - `FICHIER`, une image PNG ou un document `.json`, s'ouvre dans l'éditeur au lancement.
//! - `--factice` remplace la capture du système par deux écrans inventés, de densités
//!   différentes — ce que fait toujours la version Linux, où la capture n'existe pas encore.
//! - `--version` écrit la version, et `essai` derrière elle pour une version qui ne porte
//!   pas la marque de publication et ne se met donc pas à jour (ADR 0026) : les scripts de
//!   publication le vérifient.
//!
//! La variable `CAPTURE_CRAFT_ATTENDRE`, un numéro de processus, fait attendre la fin de
//! celui-ci avant de démarrer : la version qu'une mise à jour relance attend que l'ancienne ait
//! rendu le raccourci global. Une variable plutôt qu'un argument : une version plus ancienne,
//! qui ne la connaît pas, l'ignore, quand elle prendrait un argument pour un fichier à ouvrir.
//!
//! La variable `CAPTURE_CRAFT_BIBLIOTHEQUE` déplace la bibliothèque, `Images/Capture-Craft`
//! par défaut ; `CAPTURE_CRAFT_CONFIGURATION` désigne un autre fichier de configuration
//! (ADR 0019). `CAPTURE_CRAFT_MISES_A_JOUR` lit la release à une autre adresse, et
//! `CAPTURE_CRAFT_VERSION_INSTALLEE` fait passer une version d'essai pour une version publiée
//! plus ancienne, pour éprouver la mise à jour (ADR 0026).

// Sous Windows, pas de console noire derrière la fenêtre.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod apercus;
mod apparence;
mod appkit;
mod appli;
mod bibliotheque;
mod cadres;
mod capture;
mod carte;
mod chaine;
mod chrome;
mod composants;
mod configuration;
mod copie;
mod dialogues;
mod disque;
mod epingle;
mod fichiers;
mod flottant;
mod gestionnaire;
mod icone_application;
mod icones;
mod langue;
mod lecture;
mod masquage_assiste;
mod menu_de_l_icone;
mod mise_a_jour;
mod mise_en_page;
mod mode_operatoire;
mod modele;
mod natif;
mod pile;
mod plateforme;
mod raccourci;
mod reglages;
mod rendu;
mod selection;
mod styles;
mod tampons;
mod textes;
mod volante;
mod vue;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    let mut factice = false;
    let mut a_ouvrir = None;
    for argument in std::env::args_os().skip(1) {
        if argument == "--version" {
            let marque = if option_env!("CAPTURE_CRAFT_PUBLICATION").is_some() {
                ""
            } else {
                " essai"
            };
            println!("capture-craft {}{marque}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        } else if argument == "--factice" {
            factice = true;
        } else if !argument.to_string_lossy().starts_with("-psn_") {
            a_ouvrir = Some(PathBuf::from(argument));
        }
    }
    if let Some(pid) = std::env::var(mise_a_jour::VARIABLE_ATTENDRE)
        .ok()
        .and_then(|p| p.parse().ok())
    {
        mise_a_jour::attendre_la_fin(pid);
    }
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

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(capture::nos_fenetres::ACCUEIL)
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
