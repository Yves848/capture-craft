//! Ce que Linux demande en propre — issue #82, ADR 0057. Les fonctions de `plateforme.rs`, de
//! `raccourci.rs` et de `capture` y mènent ; rien d'autre ne l'appelle.

pub mod fenetres;
pub mod glisser;
pub mod hyprland;
pub mod icone;
pub mod menu;
pub mod presse_papiers;

/// Demande au gestionnaire de fichiers de montrer `fichier`, choisi dans son dossier. Rend faux
/// si aucun ne sait le faire. Jamais sous test, comme `hyprland::dossier`.
pub fn montrer_le_fichier(fichier: &std::path::Path) -> bool {
    if cfg!(test) {
        return false;
    }
    let adresse = presse_papiers::adresse(fichier);
    std::process::Command::new("busctl")
        .args([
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
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
