//! Ce que Linux demande en propre — issue #82, ADR 0057. Les fonctions de `plateforme.rs`, de
//! `raccourci.rs` et de `capture` y mènent ; rien d'autre ne l'appelle.

pub mod fenetres;
pub mod glisser;
pub mod hyprland;
pub mod icone;
pub mod menu;
pub mod presse_papiers;
pub mod programme;

/// Demande au gestionnaire de fichiers de montrer `fichier`, choisi dans son dossier. Rend faux
/// si aucun ne sait le faire. Jamais sous test, comme `hyprland::dossier`.
pub fn montrer_le_fichier(fichier: &std::path::Path) -> bool {
    if cfg!(test) {
        return false;
    }
    let adresse = presse_papiers::adresse(fichier);
    // Un gestionnaire qui ne répond pas retient `busctl` vingt-cinq secondes, et l'interface avec
    // lui.
    let mut commande = std::process::Command::new("busctl");
    commande.args([
        "--user",
        "call",
        "org.freedesktop.FileManager1",
        "/org/freedesktop/FileManager1",
        "org.freedesktop.FileManager1",
        "ShowItems",
        "ass",
        "1",
        &adresse,
        "",
    ]);
    programme::attendre(&mut commande, std::time::Duration::from_secs(5))
        .is_ok_and(|s| s.status.success())
}
