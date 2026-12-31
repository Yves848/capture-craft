//! Capture-Craft, l'application : elle vit en tâche de fond, capture une zone de l'écran au
//! raccourci, la range dans la bibliothèque, la montre dans une vignette, et l'annote dans
//! l'éditeur (issue #8).
//!
//! `capture-craft [--factice] [FICHIER]`
//!
//! - `FICHIER`, une image PNG ou un document `.json`, s'ouvre dans l'éditeur au lancement.
//! - `--factice` remplace la capture du système par deux écrans inventés, de densités
//!   différentes. Sous Linux, la vraie demande une session menée par Hyprland (ADR 0057).
//! - `--version` écrit la version, et `essai` derrière elle pour une version qui ne porte
//!   pas la marque de publication et ne se met donc pas à jour (ADR 0026) : les scripts de
//!   publication le vérifient.
//!
//! La variable `CAPTURE_CRAFT_ATTENDRE`, un numéro de processus, fait attendre la fin de
//! celui-ci avant de démarrer : la version qu'une mise à jour relance attend que l'ancienne ait
//! rendu le raccourci global. Une variable plutôt qu'un argument : une version plus ancienne,
//! qui ne la connaît pas, l'ignore, quand elle prendrait un argument pour un fichier à ouvrir.
//!
//! La variable `CAPTURE_CRAFT_APRES_INCIDENT` est la sienne aussi : elle fait dire à l'accueil
//! que l'application s'est arrêtée d'un coup et s'est relancée ([`incident`], ADR 0080).
//!
//! La variable `CAPTURE_CRAFT_BIBLIOTHEQUE` déplace la bibliothèque, `Images/Capture-Craft`
//! par défaut ; `CAPTURE_CRAFT_CONFIGURATION` désigne un autre fichier de configuration
//! (ADR 0019). `CAPTURE_CRAFT_MISES_A_JOUR` lit la release à une autre adresse, et
//! `CAPTURE_CRAFT_VERSION_INSTALLEE` fait passer une version d'essai pour une version publiée
//! plus ancienne, pour éprouver la mise à jour (ADR 0026).

// Sous Windows, pas de console noire derrière la fenêtre.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod actualisation;
mod apercus;
mod apparence;
mod appkit;
mod appli;
mod bibliotheque;
mod cadres;
mod capture;
mod carte;
#[path = "../../commun/catalogue.rs"]
mod catalogue;
mod chaine;
mod chrome;
mod comparaison;
mod composants;
mod configuration;
mod copie;
mod dalles;
mod defilement;
mod dialogues;
mod diffusion;
#[path = "../../commun/disque.rs"]
mod disque;
mod enregistrement;
mod epingle;
mod extraction;
mod fichiers;
mod flottant;
mod formulaire;
mod gestionnaire;
mod icone_application;
mod icones;
mod illustration;
mod incident;
mod instant;
mod langue;
mod lecture;
#[cfg(target_os = "linux")]
mod linux;
mod maquette;
mod masquage_assiste;
mod menu_de_l_icone;
mod mesures;
mod mise_a_jour;
mod mise_en_page;
mod mode_operatoire;
mod modele;
mod montage;
mod natif;
mod pile;
mod plateforme;
mod raccourci;
mod recette;
mod reglages;
mod relecture;
mod rendu;
mod selection;
mod studio;
mod styles;
mod synthese;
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
    if !incident::installer(factice) {
        return Ok(());
    }
    let configuration = configuration::Partage::du_systeme();

    let options = eframe::NativeOptions {
        viewport: apparence::barre_de_titre(
            egui::ViewportBuilder::default()
                .with_title(capture::nos_fenetres::ACCUEIL)
                .with_app_id(plateforme::APPLICATION)
                .with_inner_size(chaine::taille_de_l_accueil())
                .with_resizable(false)
                .with_icon(std::sync::Arc::new(icone_application::de_la_fenetre())),
        ),
        ..Default::default()
    };
    let resultat = lancer(
        options,
        Box::new(move |cc| {
            if let Some(rendu) = &cc.wgpu_render_state {
                incident::surveiller(&rendu.device);
            }
            Ok(Box::new(chaine::Chaine::new(
                cc,
                factice,
                a_ouvrir,
                densite,
                configuration,
            )))
        }),
    );
    // Rendue au système, l'erreur ne se verrait que dans un terminal que personne n'a ouvert.
    if let Err(e) = resultat {
        incident::finir(&e.to_string());
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn lancer(options: eframe::NativeOptions, creer: eframe::AppCreator<'_>) -> eframe::Result {
    eframe::run_native("Capture-Craft", options, creer)
}

/// Sous Linux, la boucle d'événements est la nôtre : le glisser-déposer s'installe sur sa
/// connexion à Wayland avant qu'egui n'y ouvre son presse-papiers (ADR 0057).
#[cfg(target_os = "linux")]
fn lancer(mut options: eframe::NativeOptions, creer: eframe::AppCreator<'_>) -> eframe::Result {
    // Le fond du menu d'une vignette est transparent, et toutes les fenêtres se peignent de la
    // même façon : c'est la première qui le décide.
    options.viewport.transparent = Some(true);
    let boucle = winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event().build()?;
    linux::glisser::installer(&boucle);
    let mut application = eframe::create_native("Capture-Craft", options, creer, &boucle);
    boucle.run_app(&mut application)?;
    if let Some(erreur) = incident::erreur_de_la_boucle() {
        incident::finir(erreur);
    }
    Ok(())
}
