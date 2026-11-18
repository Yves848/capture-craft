//! Le rapport d'auto-diagnostic : ce que le prototype a constaté, écrit plutôt que raconté.
//! Il se colle tel quel dans l'issue.

use crate::capture::{Autorisation, Ecran};
use crate::geometrie::RectPx;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize, Default)]
pub struct Rapport {
    pub prototype: String,
    pub systeme: String,
    pub architecture: String,
    pub realisation_de_capture: String,
    pub mode_des_fenetres: String,
    pub autorisation: Option<Autorisation>,
    /// Sous Windows : le processus a-t-il pu se déclarer conscient de la densité de chaque
    /// écran avant de capturer ? Sans cela, le système étire les fenêtres, et l'image figée
    /// est floue pour une raison qui ne doit rien à l'architecture.
    pub densite_du_processus: Option<String>,
    pub capture_totale_ms: f64,
    pub ecrans: Vec<RapportEcran>,
    /// Une entrée par fenêtre de sélection réellement affichée.
    pub vues: Vec<RapportVue>,
    /// Sous macOS : nombre de fenêtres de sélection passées au-dessus de la barre de menus.
    pub fenetres_elevees: Option<usize>,
    pub selection: Option<RapportSelection>,
    pub presse_papiers: Option<String>,
    pub glisser_deposer: Vec<String>,
    pub saisie: RapportSaisie,
    pub erreurs: Vec<String>,
    /// Ce que les bibliothèques ont écrit dans leur journal, avertissements et erreurs.
    pub avertissements: Vec<String>,
}

#[derive(Serialize)]
pub struct RapportEcran {
    pub ecran: Ecran,
    pub capture_reussie: bool,
    pub erreur: Option<String>,
    pub taille_pixels: Option<[u32; 2]>,
    pub duree_ms: f64,
    /// Vrai si l'image n'a qu'une couleur : signe d'une capture refusée en silence.
    pub image_unie: Option<bool>,
    pub fichier: Option<String>,
    pub details: Vec<String>,
}

#[derive(Serialize)]
pub struct RapportVue {
    pub rang_ecran: usize,
    /// Temps écoulé entre le lancement du programme et le premier affichage de cette vue.
    pub premier_affichage_ms: f64,
    pub taille_vue_points: [f32; 2],
    pub taille_image_pixels: [u32; 2],
    /// Pixels d'image par point de vue, mesurés sur chaque axe.
    pub pixels_par_point_mesures: [f32; 2],
    /// Densité annoncée par la fenêtre.
    pub densite_de_la_fenetre: Option<f32>,
    pub densite_egui: f32,
    /// Vrai si les pixels de l'image tombent un pour un sur ceux de l'écran, à 1 % près.
    pub un_pixel_pour_un: bool,
    pub rectangle_exterieur: Option<[f32; 4]>,
    pub rectangle_interieur: Option<[f32; 4]>,
    pub taille_du_moniteur_points: Option<[f32; 2]>,
    pub plein_ecran: Option<bool>,
    pub cote_maximal_de_texture: usize,
}

#[derive(Serialize)]
pub struct RapportSelection {
    pub rang_ecran: usize,
    pub zone_pixels: RectPx,
    pub fichier: String,
}

#[derive(Serialize, Default)]
pub struct RapportSaisie {
    pub texte: String,
    /// Un caractère composé doit donner un seul point de code : « é » est U+00E9, pas
    /// U+0065 suivi de U+0301, et encore moins U+00B4 suivi de U+0065.
    pub points_de_code: Vec<String>,
}

impl Rapport {
    pub fn en_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|e| format!("{{\"erreur\": \"{e}\"}}"))
    }

    /// Écrit le rapport, après y avoir versé ce que le journal a retenu jusqu'ici.
    pub fn ecrire(&mut self, dossier: &Path) -> Result<(), String> {
        self.avertissements = crate::journal::lignes();
        std::fs::create_dir_all(dossier).map_err(|e| format!("création de {} : {e}", dossier.display()))?;
        let chemin = dossier.join("rapport.json");
        std::fs::write(&chemin, self.en_json()).map_err(|e| format!("écriture de {} : {e}", chemin.display()))
    }
}
