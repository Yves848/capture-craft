//! Les deux gestes que la boîte à outils graphique ne sait pas faire seule.

/// Sous macOS, passe les fenêtres dont le titre commence par `prefixe` au-dessus de la
/// barre de menus et du Dock, et les rend présentes sur tous les bureaux. Rend le nombre de
/// fenêtres touchées, ou `None` sur les systèmes où ce n'est pas nécessaire.
///
/// egui ne donne accès qu'à la fenêtre racine : on retrouve donc les autres par leur titre,
/// dans la liste des fenêtres de l'application. C'est un bricolage de prototype, et le
/// rapport dit combien de fenêtres il a trouvées.
#[cfg(target_os = "macos")]
pub fn elever_fenetres(prefixe: &str) -> Option<usize> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSWindowCollectionBehavior};

    // Un cran au-dessus de la barre de menus (24) et de ses menus déroulants (25).
    const NIVEAU: isize = 26;

    let fil_principal = MainThreadMarker::new()?;
    let application = NSApplication::sharedApplication(fil_principal);
    let mut touchees = 0;
    for fenetre in application.windows().iter() {
        if fenetre.title().to_string().starts_with(prefixe) {
            fenetre.setLevel(NIVEAU);
            fenetre.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
            touchees += 1;
        }
    }
    Some(touchees)
}

#[cfg(not(target_os = "macos"))]
pub fn elever_fenetres(_prefixe: &str) -> Option<usize> {
    None
}

/// Lance le glisser-déposer d'un fichier depuis la fenêtre racine.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn glisser_fichier(
    fenetre: &eframe::Frame,
    fichier: std::path::PathBuf,
    apercu: std::path::PathBuf,
    journal: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> Result<(), String> {
    let au_depot = move |resultat: drag::DragResult, position: drag::CursorPosition| {
        if let Ok(mut j) = journal.lock() {
            j.push(format!("fin du glisser : {resultat:?} en ({}, {})", position.x, position.y));
        }
    };
    drag::start_drag(
        fenetre,
        drag::DragItem::Files(vec![fichier]),
        drag::Image::File(apercu),
        au_depot,
        drag::Options::default(),
    )
    .map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn glisser_fichier(
    _fenetre: &eframe::Frame,
    _fichier: std::path::PathBuf,
    _apercu: std::path::PathBuf,
    _journal: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> Result<(), String> {
    Err("glisser-déposer non réalisé sous Linux dans ce prototype".into())
}
