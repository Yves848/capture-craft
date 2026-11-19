//! Les gestes que la boîte à outils ne sait pas faire seule : l'icône dans la barre des menus
//! ou la zone de notification, le glisser-déposer d'un fichier, les fenêtres de sélection
//! au-dessus de tout, l'ouverture d'un dossier, l'attribut « caché » de Windows.
//!
//! Sous Linux, l'icône et le glisser n'existent pas : les deux bibliothèques qui les
//! portent demandent GTK. L'accueil y reste à l'écran, et on quitte en le fermant.

use std::path::Path;

/// Sous Windows, déclare le processus conscient de la densité de chaque écran. À faire en
/// tout premier : le système n'accepte ce réglage qu'en début de vie du processus, et une
/// fenêtre créée avant serait étirée — l'image figée floue sur un écran à 150 %.
#[cfg(target_os = "windows")]
pub fn densite_par_ecran() -> Result<(), String> {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        .map_err(|e| format!("densité par écran refusée par le système : {e}"))
}

#[cfg(not(target_os = "windows"))]
pub fn densite_par_ecran() -> Result<(), String> {
    Ok(())
}

/// Sous macOS : sans icône dans le Dock tant que seul l'accueil, la vignette ou la
/// sélection sont là ; avec, quand l'éditeur est ouvert — une fenêtre qu'on veut retrouver
/// par ⌘⇥.
#[cfg(target_os = "macos")]
pub fn dans_le_dock(oui: bool) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    let Some(fil) = MainThreadMarker::new() else {
        return;
    };
    let politique = if oui {
        NSApplicationActivationPolicy::Regular
    } else {
        NSApplicationActivationPolicy::Accessory
    };
    NSApplication::sharedApplication(fil).setActivationPolicy(politique);
}

#[cfg(not(target_os = "macos"))]
pub fn dans_le_dock(_oui: bool) {}

/// Sous macOS, met l'application au premier plan : une application sans icône dans le Dock
/// ne reçoit pas le clavier — `Échap` irait à l'application d'avant.
#[cfg(target_os = "macos")]
pub fn au_premier_plan() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    if let Some(fil) = MainThreadMarker::new() {
        #[allow(deprecated)]
        NSApplication::sharedApplication(fil).activateIgnoringOtherApps(true);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn au_premier_plan() {}

/// Ce que le système a fait d'une fenêtre de sélection qu'on voulait poser sur son écran,
/// au-dessus de tout.
#[derive(Clone, Debug, PartialEq)]
pub enum Pose {
    /// La fenêtre n'existe pas encore : eframe ne la crée qu'après la passe qui la montre.
    Attendue,
    Posee,
    /// Le système l'a laissée ailleurs, ou plus bas, que demandé : le détail dit où.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Refusee(String),
}

/// Sous macOS, pose la fenêtre de sélection titrée `titre` exactement sur `cadre` — le
/// cadre de son écran, dans le repère des écrans —, au-dessus de la barre des menus, du
/// Dock et de tout le reste, sur tous les bureaux ; puis relit ce que le système en a fait.
///
/// La panne de l'issue #9 : « ma barre des menus apparaît en double ». Une fenêtre de
/// sélection restée sous la barre des menus — au niveau « flottant » qu'egui lui donne, ou
/// à un niveau que la barre de macOS 26 dépasse — laisse la vraie barre par-dessus l'image
/// figée de la barre, et cette vraie barre est celle de Capture-Craft, passé au premier
/// plan. Le niveau de l'économiseur d'écran est au-dessus des deux. Avant cette issue, la
/// fenêtre n'était élevée qu'aux six premières passes, et rien ne vérifiait qu'elle l'avait
/// été.
///
/// egui ne donne la fenêtre du système que pour la fenêtre principale : les fenêtres de
/// sélection se retrouvent par leur titre.
#[cfg(target_os = "macos")]
pub fn poser_au_dessus_de_tout(titre: &str, cadre: Option<[f64; 4]>) -> Pose {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSScreen, NSScreenSaverWindowLevel, NSWindowCollectionBehavior,
    };
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};

    let Some(fil) = MainThreadMarker::new() else {
        return Pose::Refusee("appelée hors du fil principal".into());
    };
    let Some(fenetre) = NSApplication::sharedApplication(fil)
        .windows()
        .iter()
        .find(|f| f.title().to_string() == titre)
    else {
        return Pose::Attendue;
    };
    fenetre.setLevel(NSScreenSaverWindowLevel);
    fenetre.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    let voulu = match cadre {
        Some(cadre) => {
            // L'écran d'indice 0 est l'écran principal : celui de la barre des menus, dont
            // l'origine est (0, 0) dans les deux repères.
            let Some(principal) = NSScreen::screens(fil).firstObject() else {
                return Pose::Refusee("macOS ne liste aucun écran".into());
            };
            let [x, y, l, h] =
                crate::capture::geometrie::cadre_appkit(cadre, principal.frame().size.height);
            Some(CGRect::new(CGPoint::new(x, y), CGSize::new(l, h)))
        }
        None => None,
    };
    let proche = |a: CGRect, b: CGRect| {
        (a.origin.x - b.origin.x).abs() < 0.5
            && (a.origin.y - b.origin.y).abs() < 0.5
            && (a.size.width - b.size.width).abs() < 0.5
            && (a.size.height - b.size.height).abs() < 0.5
    };
    if let Some(voulu) = voulu
        && !proche(fenetre.frame(), voulu)
    {
        fenetre.setFrame_display(voulu, true);
    }
    let (niveau, obtenu) = (fenetre.level(), fenetre.frame());
    let mut ecarts = Vec::new();
    if niveau != NSScreenSaverWindowLevel {
        ecarts.push(format!(
            "niveau {niveau} au lieu de {NSScreenSaverWindowLevel}"
        ));
    }
    if let Some(voulu) = voulu
        && !proche(obtenu, voulu)
    {
        let dire = |r: CGRect| {
            format!(
                "({:.0}, {:.0}) {:.0} × {:.0}",
                r.origin.x, r.origin.y, r.size.width, r.size.height
            )
        };
        ecarts.push(format!(
            "posée en {} au lieu de {}",
            dire(obtenu),
            dire(voulu)
        ));
    }
    if ecarts.is_empty() {
        Pose::Posee
    } else {
        Pose::Refusee(ecarts.join(", "))
    }
}

/// Ailleurs que sous macOS, la boîte à outils pose la fenêtre en plein écran sur son
/// moniteur, au premier plan : il n'y a rien à reprendre.
#[cfg(not(target_os = "macos"))]
pub fn poser_au_dessus_de_tout(_titre: &str, _cadre: Option<[f64; 4]>) -> Pose {
    Pose::Posee
}

/// Une position du repère du système — celui des écrans — en points d'egui pour la
/// fenêtre principale. egui la convertit en pixels par la densité de la fenêtre là où elle
/// est : sous Windows, où le repère est en pixels, on divise d'avance par cette densité ;
/// sous macOS, le repère est déjà en points.
pub fn vers_points(position: [f64; 2], densite_de_la_fenetre: f32) -> [f32; 2] {
    if cfg!(target_os = "windows") {
        let d = f64::from(densite_de_la_fenetre.max(0.1));
        [(position[0] / d) as f32, (position[1] / d) as f32]
    } else {
        [position[0] as f32, position[1] as f32]
    }
}

/// Ouvre un dossier dans le Finder, l'Explorateur, ou le gestionnaire de fichiers.
pub fn ouvrir_dossier(dossier: &Path) -> Result<(), String> {
    let programme = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(programme)
        .arg(dossier)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{programme} : {e}"))
}

/// Montre un fichier dans le Finder ou l'Explorateur, choisi dans son dossier. Sous Linux,
/// où rien ne le permet de façon commune, ouvre seulement son dossier.
pub fn montrer_dans_le_dossier(fichier: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let commande = {
        let mut c = std::process::Command::new("open");
        c.arg("-R").arg(fichier);
        c
    };
    #[cfg(target_os = "windows")]
    let commande = {
        // `explorer` lit `/select,` et le chemin d'un seul tenant, entre guillemets : la mise
        // entre guillemets de la bibliothèque standard l'entourerait tout entier.
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("explorer");
        c.raw_arg(format!("/select,\"{}\"", fichier.display()));
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let commande = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(fichier.parent().unwrap_or(Path::new(".")));
        c
    };
    let mut commande = commande;
    commande
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{:?} : {e}", commande.get_program()))
}

/// Sous Windows, cache un dossier : le point en tête de nom n'y cache rien.
#[cfg(target_os = "windows")]
pub fn cacher(dossier: &Path) -> Result<(), String> {
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW};
    use windows::core::HSTRING;
    unsafe { SetFileAttributesW(&HSTRING::from(dossier.as_os_str()), FILE_ATTRIBUTE_HIDDEN) }
        .map_err(|e| format!("{} : {e}", dossier.display()))
}

#[cfg(not(target_os = "windows"))]
pub fn cacher(_dossier: &Path) -> Result<(), String> {
    Ok(())
}

/// Lance le glisser-déposer d'un fichier depuis la fenêtre principale. `apercu` : l'image,
/// en PNG, qui suit le pointeur. Sous Windows, ne rend la main qu'une fois le fichier
/// déposé ou le geste abandonné.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn glisser_fichier(
    fenetre: &eframe::Frame,
    fichier: std::path::PathBuf,
    apercu: Vec<u8>,
    interface: eframe::egui::Context,
) -> Result<(), String> {
    let au_depot = move |_resultat: drag::DragResult, _position: drag::CursorPosition| {
        // Le dépôt a lieu chez une autre application : sans ce réveil, l'interface ne
        // repasse pas avant le prochain mouvement de la souris.
        interface.request_repaint();
    };
    drag::start_drag(
        fenetre,
        drag::DragItem::Files(vec![fichier]),
        drag::Image::Raw(apercu),
        au_depot,
        drag::Options::default(),
    )
    .map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn glisser_fichier(
    _fenetre: &eframe::Frame,
    _fichier: std::path::PathBuf,
    _apercu: Vec<u8>,
    _interface: eframe::egui::Context,
) -> Result<(), String> {
    Err("le glisser-déposer vers une autre application n'existe pas encore sous Linux".into())
}

/// Lance le glisser-déposer d'un fichier depuis une fenêtre fille, retrouvée par son
/// `titre` : eframe ne donne la fenêtre du système que pour la fenêtre principale, et la
/// bibliothèque est une fenêtre à elle (issue #10). Sous macOS, la session de glisser part
/// de la vue de cette fenêtre ; sous Windows, `DoDragDrop` ne lit pas la fenêtre, mais la
/// bibliothèque de glisser en demande une.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn glisser_depuis(
    titre: &str,
    fichier: std::path::PathBuf,
    apercu: Vec<u8>,
    interface: eframe::egui::Context,
) -> Result<(), String> {
    let poignee = Poignee::de_la_fenetre(titre)?;
    let au_depot = move |_resultat: drag::DragResult, _position: drag::CursorPosition| {
        interface.request_repaint();
    };
    drag::start_drag(
        &poignee,
        drag::DragItem::Files(vec![fichier]),
        drag::Image::Raw(apercu),
        au_depot,
        drag::Options::default(),
    )
    .map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn glisser_depuis(
    _titre: &str,
    _fichier: std::path::PathBuf,
    _apercu: Vec<u8>,
    _interface: eframe::egui::Context,
) -> Result<(), String> {
    Err("le glisser-déposer vers une autre application n'existe pas encore sous Linux".into())
}

/// Met une image aplatie dans le presse-papiers, en PNG — le format de l'export ; il n'en
/// existe pas d'autre. `png` : la même image déjà encodée, quand on l'a — le fichier
/// visible d'une capture rangée —, pour ne pas l'encoder deux fois.
///
/// Toute copie d'image passe par ici (issue #19). Sous macOS, egui confie l'image à arboard,
/// qui l'écrit en `NSImage` : le presse-papiers ne reçoit que du TIFF non compressé — 6,4 Mo
/// pour 1600 × 1000 pixels, contre 350 Ko en PNG, mesuré sur macOS 27 —, et l'application
/// qui colle en fait un fichier `.tiff`. Ici, le presse-papiers reçoit `public.png`, seul :
/// une application qui ne lit que le TIFF le reçoit encore, converti par le système à sa
/// demande — arboard aussi, quand on colle dans l'éditeur.
///
/// Sous Windows et Linux, arboard écrit déjà du PNG : le format « PNG » avant `CF_DIBV5`
/// sous Windows — ce dernier pour les applications qui ne lisent pas le PNG —, `image/png`
/// sous Linux. La copie y reste celle d'egui.
#[cfg(target_os = "macos")]
pub fn copier_image(
    _interface: &eframe::egui::Context,
    image: &ccraft_coeur::ImageRvba,
    png: Option<&[u8]>,
) -> Result<(), String> {
    let encodee;
    let png = match png {
        Some(png) => png,
        None => {
            encodee = ccraft_coeur::encoder_png(image).map_err(|e| e.to_string())?;
            &encodee
        }
    };
    ecrire_png(&objc2_app_kit::NSPasteboard::generalPasteboard(), png)
}

#[cfg(not(target_os = "macos"))]
pub fn copier_image(
    interface: &eframe::egui::Context,
    image: &ccraft_coeur::ImageRvba,
    _png: Option<&[u8]>,
) -> Result<(), String> {
    interface.copy_image(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [image.largeur() as usize, image.hauteur() as usize],
        image.octets(),
    ));
    Ok(())
}

/// Remplace le contenu de `presse_papiers` par `png`, sous le seul type `public.png`.
#[cfg(target_os = "macos")]
fn ecrire_png(presse_papiers: &objc2_app_kit::NSPasteboard, png: &[u8]) -> Result<(), String> {
    use objc2_app_kit::NSPasteboardTypePNG;
    use objc2_foundation::NSData;
    presse_papiers.clearContents();
    let donnees = NSData::with_bytes(png);
    // SAFETY : une constante d'AppKit, lue seulement.
    let type_png = unsafe { NSPasteboardTypePNG };
    if presse_papiers.setData_forType(Some(&donnees), type_png) {
        Ok(())
    } else {
        Err("le presse-papiers a refusé l'image".into())
    }
}

/// La fenêtre du système d'une fenêtre fille d'egui.
#[cfg(target_os = "macos")]
struct Poignee {
    /// Gardée tant que la poignée vit : le pointeur ci-dessous en dépend.
    _vue: objc2::rc::Retained<objc2_app_kit::NSView>,
    vue: std::ptr::NonNull<std::ffi::c_void>,
}

#[cfg(target_os = "macos")]
impl Poignee {
    fn de_la_fenetre(titre: &str) -> Result<Poignee, String> {
        use objc2::MainThreadMarker;
        use objc2_app_kit::NSApplication;
        let fil = MainThreadMarker::new().ok_or("appelée hors du fil principal")?;
        let fenetre = NSApplication::sharedApplication(fil)
            .windows()
            .iter()
            .find(|f| f.title().to_string() == titre)
            .ok_or_else(|| format!("fenêtre « {titre} » introuvable"))?;
        let vue = fenetre
            .contentView()
            .ok_or_else(|| format!("fenêtre « {titre} » sans contenu"))?;
        let pointeur = std::ptr::NonNull::from(&*vue).cast();
        Ok(Poignee {
            _vue: vue,
            vue: pointeur,
        })
    }
}

#[cfg(target_os = "macos")]
impl raw_window_handle::HasWindowHandle for Poignee {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let brute = raw_window_handle::RawWindowHandle::AppKit(
            raw_window_handle::AppKitWindowHandle::new(self.vue),
        );
        // La vue est retenue par `_vue` aussi longtemps que la poignée.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(brute) })
    }
}

#[cfg(target_os = "windows")]
struct Poignee(std::num::NonZeroIsize);

#[cfg(target_os = "windows")]
impl Poignee {
    fn de_la_fenetre(titre: &str) -> Result<Poignee, String> {
        use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
        use windows::core::{HSTRING, PCWSTR};
        let fenetre = unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(titre)) }
            .map_err(|e| format!("fenêtre « {titre} » introuvable : {e}"))?;
        std::num::NonZeroIsize::new(fenetre.0 as isize)
            .map(Poignee)
            .ok_or_else(|| format!("fenêtre « {titre} » introuvable"))
    }
}

#[cfg(target_os = "windows")]
impl raw_window_handle::HasWindowHandle for Poignee {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let brute = raw_window_handle::RawWindowHandle::Win32(
            raw_window_handle::Win32WindowHandle::new(self.0),
        );
        // La fenêtre appartient à ce processus, et vit tant que la bibliothèque est ouverte.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(brute) })
    }
}

/// Ce que demande le menu de l'icône.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
pub enum ActionDuMenu {
    Capturer,
    Bibliotheque,
    Editeur,
    /// Les réglages (issue #21).
    Reglages,
    Accueil,
    Quitter,
}

/// L'icône de la barre des menus (macOS) ou de la zone de notification (Windows), et son
/// menu. Absente sous Linux.
pub struct BarreDesMenus {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    _icone: tray_icon::TrayIcon,
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    ids: Vec<(tray_icon::menu::MenuId, ActionDuMenu)>,
    actions: std::sync::mpsc::Receiver<ActionDuMenu>,
}

impl BarreDesMenus {
    /// À appeler une fois la boucle d'événements lancée — à la création de l'application.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn installer(ctx: &eframe::egui::Context, raccourci: &str) -> Result<Self, String> {
        use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
        use tray_icon::{Icon, TrayIconBuilder};

        // Sous macOS, le raccourci se montre en équivalent clavier, aligné à droite comme
        // dans tout menu d'Apple — c'est celui de `raccourci::touche()`. Sous Windows, une
        // tabulation l'aligne à droite.
        #[cfg(target_os = "macos")]
        let (capturer, equivalent) = {
            use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
            let _ = raccourci;
            (
                "Capturer une zone".to_owned(),
                Some(Accelerator::new(
                    Modifiers::SHIFT | Modifiers::META,
                    Code::Digit4,
                )),
            )
        };
        #[cfg(not(target_os = "macos"))]
        let (capturer, equivalent) = (format!("Capturer une zone\t{raccourci}"), None);
        let elements = [
            (capturer, ActionDuMenu::Capturer),
            (
                "Ouvrir la bibliothèque".to_owned(),
                ActionDuMenu::Bibliotheque,
            ),
            ("Ouvrir l'éditeur".to_owned(), ActionDuMenu::Editeur),
            (
                format!("{}…", crate::reglages::nom()),
                ActionDuMenu::Reglages,
            ),
            ("Capture-Craft…".to_owned(), ActionDuMenu::Accueil),
        ];
        let menu = Menu::new();
        let mut ids = Vec::new();
        for (texte, action) in elements {
            let raccourci_du_menu = if action == ActionDuMenu::Capturer {
                equivalent
            } else {
                None
            };
            let element = MenuItem::new(texte, true, raccourci_du_menu);
            ids.push((element.id().clone(), action));
            menu.append(&element).map_err(|e| e.to_string())?;
        }
        let quitter = MenuItem::new("Quitter Capture-Craft", true, None);
        ids.push((quitter.id().clone(), ActionDuMenu::Quitter));
        menu.append_items(&[&PredefinedMenuItem::separator(), &quitter])
            .map_err(|e| e.to_string())?;

        let modele = cfg!(target_os = "macos");
        let cote = 36;
        let icone =
            Icon::from_rgba(pictogramme(cote, modele), cote, cote).map_err(|e| e.to_string())?;
        let barre = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(format!("Capture-Craft — {raccourci}"));
        #[cfg(target_os = "macos")]
        let barre = barre.with_icon_templated(icone);
        #[cfg(target_os = "windows")]
        let barre = barre.with_icon(icone);
        let barre = barre.build().map_err(|e| e.to_string())?;

        let (vers, actions) = std::sync::mpsc::channel();
        let table = ids.clone();
        let reveil = ctx.clone();
        MenuEvent::set_event_handler(Some(move |evenement: MenuEvent| {
            if let Some((_, action)) = table.iter().find(|(id, _)| *id == evenement.id) {
                let _ = vers.send(*action);
                reveil.request_repaint();
            }
        }));
        Ok(BarreDesMenus {
            _icone: barre,
            ids,
            actions,
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn installer(_ctx: &eframe::egui::Context, _raccourci: &str) -> Result<Self, String> {
        Err("pas d'icône dans la zone de notification sous Linux".into())
    }

    /// La prochaine action demandée, s'il y en a une.
    pub fn action(&self) -> Option<ActionDuMenu> {
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        let _ = &self.ids;
        self.actions.try_recv().ok()
    }
}

/// L'icône de la barre des menus : les quatre coins d'un viseur autour d'une zone.
///
/// Sous macOS, une icône « modèle » : noire, son opacité seule compte, et le système la
/// teinte selon le thème de la barre. Sous Windows, la zone de notification ne teinte rien :
/// un carré de l'accent, les coins en blanc, se voit sur une barre claire comme sombre.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "windows", test)),
    allow(dead_code)
)]
pub fn pictogramme(cote: u32, modele: bool) -> Vec<u8> {
    let c = cote as f32;
    let s = c / 20.0; // la grille de 20 des icônes de l'interface (ADR 0009)
    let trait_ = 1.75 * s;
    let (a, b) = (3.5 * s, 16.5 * s);
    let bras = 4.5 * s;
    // Les huit segments des quatre coins.
    let segments = [
        ([a, a], [a + bras, a]),
        ([a, a], [a, a + bras]),
        ([b, a], [b - bras, a]),
        ([b, a], [b, a + bras]),
        ([a, b], [a + bras, b]),
        ([a, b], [a, b - bras]),
        ([b, b], [b - bras, b]),
        ([b, b], [b, b - bras]),
    ];
    let distance_segment = |p: [f32; 2], (d, f): ([f32; 2], [f32; 2])| {
        let (vx, vy) = (f[0] - d[0], f[1] - d[1]);
        let (wx, wy) = (p[0] - d[0], p[1] - d[1]);
        let t = ((wx * vx + wy * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
        ((wx - t * vx).powi(2) + (wy - t * vy).powi(2)).sqrt()
    };
    // Un carré aux coins arrondis, pour le fond de Windows.
    let fond = |p: [f32; 2]| {
        let r = 4.0 * s;
        let demi = c / 2.0 - 0.5 * s;
        let q = [
            (p[0] - c / 2.0).abs() - (demi - r),
            (p[1] - c / 2.0).abs() - (demi - r),
        ];
        let dehors = (q[0].max(0.0).powi(2) + q[1].max(0.0).powi(2)).sqrt();
        dehors + q[0].max(q[1]).min(0.0) - r
    };
    let mut octets = Vec::with_capacity((cote * cote * 4) as usize);
    for y in 0..cote {
        for x in 0..cote {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let d = segments
                .iter()
                .map(|&seg| distance_segment(p, seg))
                .fold(f32::INFINITY, f32::min);
            let couverture = (trait_ / 2.0 - d + 0.5).clamp(0.0, 1.0);
            if modele {
                octets.extend_from_slice(&[0, 0, 0, (couverture * 255.0).round() as u8]);
            } else {
                let plein = (0.5 - fond(p)).clamp(0.0, 1.0);
                // L'accent du thème clair, et le blanc des coins par-dessus.
                let melange =
                    |accent: f32| (accent * (1.0 - couverture) + 255.0 * couverture).round() as u8;
                octets.extend_from_slice(&[
                    melange(0.0),
                    melange(104.0),
                    melange(214.0),
                    (plein * 255.0).round() as u8,
                ]);
            }
        }
    }
    octets
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(octets: &[u8], cote: u32, x: u32, y: u32) -> u8 {
        octets[((y * cote + x) * 4 + 3) as usize]
    }

    #[test]
    fn le_pictogramme_dessine_quatre_coins_et_rien_au_milieu() {
        let cote = 36;
        let octets = pictogramme(cote, true);
        assert_eq!(octets.len(), (cote * cote * 4) as usize);
        // Les quatre coins du viseur sont pleins, le centre et les bords vides.
        for (x, y) in [(7, 6), (28, 6), (7, 29), (28, 29)] {
            assert!(alpha(&octets, cote, x, y) > 200, "coin ({x}, {y}) vide");
        }
        assert_eq!(alpha(&octets, cote, 18, 18), 0);
        assert_eq!(alpha(&octets, cote, 0, 0), 0);
        // Symétrique : un coin mal placé se verrait ici.
        for y in 0..cote {
            for x in 0..cote {
                assert_eq!(
                    alpha(&octets, cote, x, y),
                    alpha(&octets, cote, cote - 1 - x, y),
                    "({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn le_pictogramme_de_windows_a_un_fond() {
        let cote = 32;
        let octets = pictogramme(cote, false);
        assert_eq!(alpha(&octets, cote, 16, 16), 255);
        assert_eq!(
            &octets[((16 * cote + 16) * 4) as usize..][..3],
            [0, 104, 214]
        );
    }

    /// Issue #19 : une copie qui passerait par `copy_image` d'egui redonnerait du TIFF sous
    /// macOS, sans rien signaler. Toute copie d'image passe donc par [`copier_image`].
    #[test]
    fn toute_copie_d_image_passe_par_copier_image() {
        fn sources(dossier: &Path, trouvees: &mut Vec<std::path::PathBuf>) {
            for entree in std::fs::read_dir(dossier).unwrap() {
                let chemin = entree.unwrap().path();
                if chemin.is_dir() {
                    sources(&chemin, trouvees);
                } else if chemin.extension().is_some_and(|e| e == "rs") {
                    trouvees.push(chemin);
                }
            }
        }
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut fichiers = Vec::new();
        sources(&racine, &mut fichiers);
        assert!(
            fichiers.len() > 10,
            "les sources ne sont pas là : {racine:?}"
        );
        let fautifs: Vec<_> = fichiers
            .iter()
            .filter(|f| !f.ends_with("plateforme.rs"))
            .filter(|f| std::fs::read_to_string(f).unwrap().contains("copy_image("))
            .collect();
        assert!(
            fautifs.is_empty(),
            "copie d'image hors de plateforme::copier_image : {fautifs:?}"
        );
    }

    /// Issue #19 : le presse-papiers de macOS reçoit le PNG, pas le TIFF qu'écrit arboard —
    /// et celui qui demande du TIFF, comme arboard quand on colle dans l'éditeur, en reçoit
    /// encore. Sur un presse-papiers à part : celui de l'utilisateur n'est pas touché.
    #[cfg(target_os = "macos")]
    #[test]
    fn le_presse_papiers_de_macos_recoit_du_png() {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeTIFF};
        let mut octets = Vec::new();
        for y in 0..40u32 {
            for x in 0..60u32 {
                octets.extend_from_slice(&[(x * 4) as u8, (y * 6) as u8, 90, 255]);
            }
        }
        let image = ccraft_coeur::ImageRvba::new(60, 40, octets).unwrap();
        let png = ccraft_coeur::encoder_png(&image).unwrap();

        let presse_papiers = NSPasteboard::pasteboardWithUniqueName();
        let resultat = ecrire_png(&presse_papiers, &png);
        let (type_png, type_tiff) = unsafe { (NSPasteboardTypePNG, NSPasteboardTypeTIFF) };
        let types: Vec<String> = presse_papiers
            .types()
            .map(|t| t.iter().map(|t| t.to_string()).collect())
            .unwrap_or_default();
        let lu = presse_papiers.dataForType(type_png).map(|d| d.to_vec());
        let tiff = presse_papiers.dataForType(type_tiff).map(|d| d.len());
        let () = unsafe { objc2::msg_send![&presse_papiers, releaseGlobally] };

        assert_eq!(resultat, Ok(()));
        assert_eq!(
            types.first().map(String::as_str),
            Some("public.png"),
            "le premier type offert n'est pas le PNG : {types:?}"
        );
        assert_eq!(
            lu.as_deref(),
            Some(png.as_slice()),
            "le PNG lu n'est pas celui écrit"
        );
        assert!(
            tiff.is_some_and(|n| n > 0),
            "le TIFF n'est plus offert : coller dans l'éditeur ne marcherait plus"
        );
    }

    #[test]
    fn une_position_du_systeme_devient_des_points_d_egui() {
        let p = vers_points([3000.0, 300.0], 1.5);
        if cfg!(target_os = "windows") {
            assert_eq!(p, [2000.0, 200.0]);
        } else {
            assert_eq!(p, [3000.0, 300.0]);
        }
    }
}
