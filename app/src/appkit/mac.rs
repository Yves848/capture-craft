//! La réalisation en AppKit (ADR 0024, ADR 0066). Tout ici vit sur le fil principal, celui d'egui
//! sous macOS : AppKit n'en accepte pas d'autre.
//!
//! L'état de chaque fenêtre — ses alertes, le document qu'elle représente — est rangé par fenêtre
//! d'egui (`ViewportId`). La fenêtre de macOS se retrouve par son titre, celui qu'egui lui a
//! donné, puis se garde par une référence faible.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use block2::RcBlock;
use eframe::egui::{self, ViewportId};
use objc2::rc::{Retained, Weak};
use objc2::{MainThreadMarker, Message};
use objc2_app_kit::{NSAlert, NSApplication, NSModalResponse, NSWindow};
use objc2_foundation::{NSString, NSURL};

use crate::composants::Reponse;

// --- Le registre des fenêtres ------------------------------------------------------------------

/// Ce que l'application a posé sur une fenêtre.
struct Fenetre {
    fenetre: Weak<NSWindow>,
    /// Les alertes posées, et la réponse qu'elles attendent.
    alertes: HashMap<egui::Id, Rc<Cell<Option<NSModalResponse>>>>,
    /// Le document que la fenêtre représente, tel qu'on le lui a dit.
    document: Option<(bool, Option<PathBuf>)>,
}

impl Fenetre {
    fn new(fenetre: &NSWindow) -> Self {
        Fenetre {
            fenetre: Weak::from_retained(&fenetre.retain()),
            alertes: HashMap::new(),
            document: None,
        }
    }
}

thread_local! {
    static FENETRES: RefCell<HashMap<ViewportId, Fenetre>> = RefCell::new(HashMap::new());
    /// Les fenêtres de macOS qu'une fenêtre d'egui a quittées pour une nouvelle.
    static QUITTEES: RefCell<Vec<Weak<NSWindow>>> = const { RefCell::new(Vec::new()) };
}

/// Fait `f` sur la fenêtre de macOS de la fenêtre d'egui en cours, si on la trouve.
///
/// egui ne donne pas la fenêtre de macOS d'une fenêtre différée : on la reconnaît à son
/// titre. Le piège est la fenêtre refaite — fermée puis rouverte, elle porte le même titre
/// que l'ancienne, qui peut vivre encore un instant, invisible. Les fenêtres quittées sont
/// donc écartées de la recherche tant qu'elles vivent.
fn avec_fenetre<R>(
    ctx: &egui::Context,
    f: impl FnOnce(MainThreadMarker, &NSWindow, &mut Fenetre) -> R,
) -> Option<R> {
    let mtm = MainThreadMarker::new()?;
    let id = ctx.viewport_id();
    let titre = ctx.input(|i| i.viewport().title.clone())?;
    FENETRES.with(|fenetres| {
        let mut fenetres = fenetres.borrow_mut();
        let gardee = fenetres.get(&id).and_then(|f| f.fenetre.load());
        let fenetre = match gardee {
            Some(g) if g.isVisible() && g.title().to_string() == titre => g,
            _ => {
                QUITTEES.with(|q| q.borrow_mut().retain(|w| w.load().is_some()));
                let quittee = |f: &NSWindow| {
                    QUITTEES.with(|q| {
                        q.borrow()
                            .iter()
                            .any(|w| w.load().is_some_and(|w| std::ptr::eq(&*w, f)))
                    })
                };
                let candidates: Vec<Retained<NSWindow>> = NSApplication::sharedApplication(mtm)
                    .windows()
                    .iter()
                    .filter(|f| f.title().to_string() == titre && !quittee(f))
                    .collect();
                let est_gardee =
                    |f: &NSWindow| gardee.as_ref().is_some_and(|g| std::ptr::eq(&**g, f));
                // Une visible d'abord ; sinon, si la gardée est cachée, une autre qu'elle ;
                // sinon la gardée elle-même, qu'on montre encore.
                let trouvee = candidates
                    .iter()
                    .find(|f| f.isVisible())
                    .or_else(|| candidates.iter().find(|f| !est_gardee(f)))
                    .or_else(|| candidates.first())?
                    .clone();
                if !est_gardee(&trouvee) {
                    if let Some(ancienne) = &gardee {
                        QUITTEES.with(|q| q.borrow_mut().push(Weak::from_retained(ancienne)));
                    }
                    fenetres.insert(id, Fenetre::new(&trouvee));
                }
                trouvee
            }
        };
        let etat = fenetres.get_mut(&id)?;
        Some(f(mtm, &fenetre, etat))
    })
}

fn ns(texte: &str) -> Retained<NSString> {
    NSString::from_str(texte)
}

// --- L'alerte et le document -------------------------------------------------------------------

/// Pose l'alerte de macOS en feuille sur la fenêtre, la première fois qu'on la demande ;
/// rend la réponse quand elle est venue. `ordre` place les boutons, le premier étant celui
/// par défaut. Rien si la fenêtre de macOS est introuvable : l'appelant pose alors le
/// dialogue d'egui, plutôt que de laisser la fermeture attendre une alerte qui ne vient pas.
pub fn alerte(
    ctx: &egui::Context,
    id: egui::Id,
    titre: &str,
    texte: &str,
    etiquettes: [&str; 3],
    ordre: [Reponse; 3],
) -> Option<Option<Reponse>> {
    avec_fenetre(ctx, |mtm, fenetre, etat| {
        if let Some(reponse) = etat.alertes.get(&id) {
            let code = reponse.get()?;
            etat.alertes.remove(&id);
            let rang = (code - 1000).clamp(0, 2) as usize;
            return Some(ordre[rang]);
        }
        let alerte = NSAlert::new(mtm);
        alerte.setMessageText(&ns(titre));
        alerte.setInformativeText(&ns(texte));
        for reponse in ordre {
            let etiquette = match reponse {
                Reponse::Principale => etiquettes[0],
                Reponse::Autre => etiquettes[1],
                Reponse::Annuler => etiquettes[2],
            };
            let bouton = alerte.addButtonWithTitle(&ns(etiquette));
            match reponse {
                Reponse::Annuler => bouton.setKeyEquivalent(&ns("\u{1b}")),
                // « Ne pas enregistrer » : ⌘D, comme dans les alertes du système.
                Reponse::Autre => {
                    bouton.setKeyEquivalent(&ns("d"));
                    bouton
                        .setKeyEquivalentModifierMask(objc2_app_kit::NSEventModifierFlags::Command);
                }
                Reponse::Principale => {}
            }
        }
        let reponse = Rc::new(Cell::new(None));
        let (attendue, ctx, viewport) = (reponse.clone(), ctx.clone(), ctx.viewport_id());
        let fin = RcBlock::new(move |code: NSModalResponse| {
            attendue.set(Some(code));
            ctx.request_repaint_of(viewport);
        });
        alerte.beginSheetModalForWindow_completionHandler(fenetre, Some(&fin));
        etat.alertes.insert(id, reponse);
        None
    })
}

/// Ce que la fenêtre dit de son document : le point de son bouton de fermeture quand il
/// n'est pas enregistré, et son fichier, que ⌘-clic sur le titre montre dans le Finder.
pub fn document(ctx: &egui::Context, modifie: bool, chemin: Option<&Path>) {
    avec_fenetre(ctx, |_, fenetre, etat| {
        let voulu = (modifie, chemin.map(Path::to_path_buf));
        if etat.document.as_ref() == Some(&voulu) {
            return;
        }
        fenetre.setDocumentEdited(modifie);
        let url = chemin.map(|c| NSURL::fileURLWithPath(&ns(&c.to_string_lossy())));
        fenetre.setRepresentedURL(url.as_deref());
        etat.document = Some(voulu);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::MainThreadOnly;
    use objc2_app_kit::{NSApplicationActivationPolicy, NSBackingStoreType, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    // --- Les essais sur le fil principal ------------------------------------------------------
    //
    // AppKit ne fait de fenêtre que sur le fil principal, et libtest n'y lance aucun test. Le
    // test ci-dessous relance donc son propre exécutable avec `VARIABLE` : avant `main`, le
    // constructeur `AVANT_MAIN` la voit, fait les essais sur le fil principal, et sort. Les
    // fenêtres ne sont jamais montrées : rien ne paraît à l'écran.

    const VARIABLE: &str = "CAPTURE_CRAFT_ESSAIS_APPKIT";
    const REUSSITE: &str = "essais AppKit : tous passés";

    #[test]
    fn ce_que_l_application_laisse_a_appkit_se_pose() {
        let sortie = std::process::Command::new(std::env::current_exe().unwrap())
            .env(VARIABLE, "1")
            .output()
            .unwrap();
        let texte = format!(
            "{}{}",
            String::from_utf8_lossy(&sortie.stdout),
            String::from_utf8_lossy(&sortie.stderr)
        );
        assert!(
            sortie.status.success() && texte.contains(REUSSITE),
            "les essais AppKit ont échoué :\n{texte}"
        );
    }

    #[used]
    #[unsafe(link_section = "__DATA,__mod_init_func")]
    static AVANT_MAIN: extern "C" fn() = avant_main;

    extern "C" fn avant_main() {
        if std::env::var_os(VARIABLE).is_none() {
            return;
        }
        let code = match std::panic::catch_unwind(essais) {
            Ok(()) => {
                println!("{REUSSITE}");
                0
            }
            Err(_) => 1,
        };
        std::process::exit(code);
    }

    fn essais() {
        let mtm = MainThreadMarker::new().expect("le constructeur tourne sur le fil principal");
        // Ni Dock ni barre des menus pour ce processus d'essai.
        NSApplication::sharedApplication(mtm)
            .setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
        une_fenetre_refaite_sous_le_meme_titre_est_suivie(mtm);
        la_carte_de_la_vignette_rend_la_fenetre_a_l_accueil(mtm);
        une_tete_fondue_garde_sa_taille_et_ses_boutons(mtm);
    }

    /// L'accueil, la bibliothèque et les réglages dessinent sous leur barre de titre (ADR 0066).
    /// La fondre ne doit ni agrandir la fenêtre, ni laisser ses boutons hors de la tête : ils
    /// seraient sur le texte, sans que rien ne le signale.
    fn une_tete_fondue_garde_sa_taille_et_ses_boutons(mtm: MainThreadMarker) {
        use objc2_app_kit::NSWindowButton;
        let f = fenetre(mtm, "Essai tête");
        f.setStyleMask(f.styleMask() | NSWindowStyleMask::FullSizeContentView);
        f.setContentSize(NSSize::new(520.0, 384.0));
        crate::plateforme::fondre_les_barres_de_titre();
        assert!(f.toolbar().is_some(), "la barre de titre n'est pas fondue");
        let taille = f.contentView().unwrap().bounds().size;
        assert_eq!((taille.width, taille.height), (520.0, 384.0));

        let bouton = f.standardWindowButton(NSWindowButton::CloseButton).unwrap();
        let cadre = bouton.convertRect_toView(bouton.bounds(), None);
        let milieu = f.frame().size.height - cadre.origin.y - cadre.size.height / 2.0;
        assert!(
            (22.0..=30.0).contains(&milieu),
            "boutons à {milieu} du haut"
        );
        let retrait = crate::plateforme::retrait_des_feux();
        assert!((50.0..=110.0).contains(&retrait), "retrait de {retrait}");
        f.close();
    }

    /// La vignette et l'accueil partagent la fenêtre principale (issue #39). La carte la rend
    /// non opaque, aux coins arrondis par le calque de sa vue ; l'accueil qui suit doit la
    /// retrouver opaque, à angles droits et sans liseré — sinon il s'afficherait coins coupés,
    /// sans que rien ne le signale. Une vue sans calque ferait taire les deux.
    fn la_carte_de_la_vignette_rend_la_fenetre_a_l_accueil(mtm: MainThreadMarker) {
        let f = fenetre(mtm, "Essai carte");
        let vue = f.contentView().unwrap();
        crate::plateforme::forme_de_la_vue(&vue, Some(true));
        let calque = vue.layer().expect("la vue de la carte a un calque");
        assert!(!f.isOpaque(), "la carte laisse voir ses coins");
        assert_eq!(calque.cornerRadius(), crate::carte::RAYON_MACOS);
        assert!(calque.masksToBounds() && calque.borderWidth() > 0.0);
        assert!(f.hasShadow());
        // De passe en passe, la carte ne se refait pas.
        crate::plateforme::forme_de_la_vue(&vue, Some(false));
        assert_eq!(calque.cornerRadius(), crate::carte::RAYON_MACOS);

        crate::plateforme::forme_de_la_vue(&vue, None);
        assert!(f.isOpaque(), "l'accueil est opaque");
        assert_eq!(calque.cornerRadius(), 0.0);
        assert!(!calque.masksToBounds());
        assert_eq!(calque.borderWidth(), 0.0);
        f.close();
    }

    /// Une fenêtre jamais montrée.
    fn fenetre(mtm: MainThreadMarker, titre: &str) -> Retained<NSWindow> {
        let fenetre = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 600.0)),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                NSBackingStoreType::Buffered,
                true,
            )
        };
        // Sans quoi la fermer la libérerait une deuxième fois.
        unsafe { fenetre.setReleasedWhenClosed(false) };
        fenetre.setTitle(&ns(titre));
        fenetre
    }

    /// Une passe d'egui sur la fenêtre `titre`, vue comme la fenêtre d'egui `id`.
    fn passe<R>(
        ctx: &egui::Context,
        id: &str,
        titre: &str,
        f: impl FnOnce(&egui::Context) -> R,
    ) -> R {
        let id = ViewportId::from_hash_of(id);
        let mut entree = egui::RawInput {
            viewport_id: id,
            ..Default::default()
        };
        entree.viewports.insert(
            id,
            egui::ViewportInfo {
                title: Some(titre.to_owned()),
                ..Default::default()
            },
        );
        let mut rendu = None;
        let mut f = Some(f);
        let mut sortie = ctx.run_ui(entree, |ui| {
            if let Some(f) = f.take() {
                rendu = Some(f(ui.ctx()));
            }
        });
        sortie.textures_delta.clear();
        rendu.expect("la passe a eu lieu")
    }

    fn avec_etat<R>(id: &str, f: impl FnOnce(&Fenetre) -> R) -> R {
        FENETRES.with(|f2| f(&f2.borrow()[&ViewportId::from_hash_of(id)]))
    }

    /// Une fenêtre fermée puis rouverte porte le même titre que l'ancienne, qui peut vivre
    /// encore. Ce que l'application dit du document doit aller sur la nouvelle, et y rester.
    fn une_fenetre_refaite_sous_le_meme_titre_est_suivie(mtm: MainThreadMarker) {
        let ctx = egui::Context::default();
        let dire = |modifie| {
            passe(&ctx, "refaite", "Essai refaite", |c| {
                document(c, modifie, Some(Path::new("/tmp/essai.ccraft")));
            });
        };
        let ancienne = fenetre(mtm, "Essai refaite");
        dire(true);
        assert!(ancienne.isDocumentEdited());
        assert!(ancienne.representedURL().is_some());
        ancienne.close();
        let nouvelle = fenetre(mtm, "Essai refaite");
        for passe_n in 0..3 {
            dire(true);
            let suivie = avec_etat("refaite", |etat| {
                etat.fenetre
                    .load()
                    .is_some_and(|f| std::ptr::eq(&*f, &*nouvelle))
            });
            assert!(suivie, "passe {passe_n} : l'ancienne fenêtre est restée");
        }
        assert!(nouvelle.isDocumentEdited() && nouvelle.representedURL().is_some());
        dire(false);
        assert!(!nouvelle.isDocumentEdited());
        nouvelle.close();
        drop(ancienne);
    }
}
