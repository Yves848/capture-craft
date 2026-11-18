//! Les gestes que la boîte à outils graphique ne sait pas faire seule, ou fait trop tard.

/// Sous Windows, déclare le processus conscient de la densité de chaque écran, et dit si le
/// système l'a accepté. `None` sur les systèmes où la question ne se pose pas.
///
/// La boîte à outils le fait aussi, mais à la création de sa boucle d'événements — après la
/// capture, qui a déjà créé une file de messages sur son fil. Le système n'accepte ce
/// réglage qu'en début de vie du processus, et la boîte à outils ignore son refus : les
/// fenêtres seraient alors étirées, l'image figée floue, et l'essai condamnerait
/// l'architecture pour une faute d'ordre dans le prototype. Que la file de messages suffise
/// à provoquer ce refus n'a pas été constaté — le demander d'abord écarte la question.
#[cfg(target_os = "windows")]
pub fn densite_par_ecran() -> Option<String> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetProcessDpiAwarenessContext(regime: isize) -> i32;
    }
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    const PAR_ECRAN_V2: isize = -4;

    if unsafe { SetProcessDpiAwarenessContext(PAR_ECRAN_V2) } != 0 {
        Some("par écran, acceptée avant la capture".into())
    } else {
        Some(format!("refusée par le système : {}", std::io::Error::last_os_error()))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn densite_par_ecran() -> Option<String> {
    None
}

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
    interface: eframe::egui::Context,
) -> Result<(), String> {
    let au_depot = move |resultat: drag::DragResult, position: drag::CursorPosition| {
        if let Ok(mut j) = journal.lock() {
            j.push(format!("fin du glisser : {resultat:?} en ({}, {})", position.x, position.y));
        }
        // Le dépôt a lieu chez une autre application : sans ce réveil, l'interface ne
        // repasse pas, et le rapport ignore la fin du geste jusqu'au prochain mouvement.
        interface.request_repaint();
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
    _interface: eframe::egui::Context,
) -> Result<(), String> {
    Err("glisser-déposer non réalisé sous Linux dans ce prototype".into())
}
