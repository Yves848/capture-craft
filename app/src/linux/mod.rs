//! Ce que Linux demande en propre — issue #82, ADR 0057. Les fonctions de `plateforme.rs`, de
//! `raccourci.rs` et de `capture` y mènent ; rien d'autre ne l'appelle.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub mod fenetres;
pub mod glisser;
pub mod hyprland;
pub mod icone;
pub mod menu;
pub mod presse_papiers;
pub mod programme;

/// Demande au gestionnaire de fichiers de montrer `fichier`, choisi dans son dossier. Rend faux
/// si aucun ne sait le faire. Jamais sous test, comme `hyprland::dossier`.
pub fn montrer_le_fichier(fichier: &Path) -> bool {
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

/// Le bureau est parti. La fin d'une session coupe la connexion de l'application comme le ferait
/// une panne : la relancer ne mène à rien. Il lâche ses clients un instant avant sa prise.
pub fn bureau_parti() -> bool {
    use std::env::var_os;
    let Some(prise) = prise_de_wayland(var_os("WAYLAND_DISPLAY"), var_os("XDG_RUNTIME_DIR")) else {
        return false;
    };
    ne_repond_plus(&prise)
}

/// Demandé plusieurs fois : un programme en cours de lancement tient encore la prise un instant.
fn ne_repond_plus(prise: &Path) -> bool {
    (0..5).any(|essai| {
        if essai > 0 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        !ecoute(prise)
    })
}

fn prise_de_wayland(ecran: Option<OsString>, execution: Option<OsString>) -> Option<PathBuf> {
    let ecran = ecran.filter(|v| !v.is_empty())?;
    // Un chemin absolu l'emporte sur le dossier d'exécution.
    Some(PathBuf::from(execution.filter(|v| !v.is_empty())?).join(ecran))
}

fn ecoute(prise: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(prise).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fermer la session écrivait un faux incident, puis trois relances sans bureau.
    #[test]
    fn un_bureau_parti_se_reconnait_a_sa_prise() {
        let dossier = std::env::temp_dir().join(format!("cc-bureau-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let prise = prise_de_wayland(Some("wayland-9".into()), Some(dossier.clone().into()));
        let prise = prise.unwrap();
        assert_eq!(prise, dossier.join("wayland-9"));
        assert!(ne_repond_plus(&prise));
        let bureau = std::os::unix::net::UnixListener::bind(&prise).unwrap();
        assert!(!ne_repond_plus(&prise));
        // Arrêté net, il laisse le fichier de sa prise.
        drop(bureau);
        assert!(prise.exists() && ne_repond_plus(&prise));
        std::fs::remove_dir_all(&dossier).unwrap();
        // Sous X11, rien à demander.
        assert_eq!(prise_de_wayland(None, Some(dossier.into())), None);
        let absolu = prise_de_wayland(Some("/run/w".into()), Some("/run/user/1".into()));
        assert_eq!(absolu, Some("/run/w".into()));
    }
}
