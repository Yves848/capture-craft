//! La réalisation en AppKit (ADR 0024, ADR 0041). Tout ici vit sur le fil principal, celui d'egui
//! sous macOS : AppKit n'en accepte pas d'autre.
//!
//! L'état de chaque fenêtre — ses contrôles, la description qu'ils réalisent — est rangé
//! par fenêtre d'egui (`ViewportId`). La fenêtre de macOS se retrouve par son titre, celui
//! qu'egui lui a donné, puis se garde par une référence faible.
//!
//! Les contrôles appellent tous la même action, `agir:`, d'un objet `Cible` propre à la
//! fenêtre : leur étiquette (`tag`) y retrouve ce qu'ils sont, la cible en fait un
//! [`Evenement`] et réveille egui. Elle ne touche pas au registre des fenêtres : AppKit
//! appelle parfois ses délégués pendant qu'on lui parle, registre emprunté.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use block2::RcBlock;
use eframe::egui::{self, Color32, ViewportId};
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAlert, NSApplication, NSAutoresizingMaskOptions, NSBezelStyle, NSBitmapImageRep, NSButton,
    NSCellImagePosition, NSColor, NSControlStateValueOff, NSControlStateValueOn,
    NSDeviceRGBColorSpace, NSFont, NSFontWeightRegular, NSFontWeightSemibold, NSImage, NSImageView,
    NSLayoutAttribute, NSMenu, NSMenuItem, NSMenuPresentationStyle, NSMenuToolbarItem,
    NSModalResponse, NSSearchField, NSSearchToolbarItem, NSSegmentedControl, NSStackView,
    NSStepper, NSTextField, NSToolbar, NSToolbarDelegate, NSToolbarDisplayMode,
    NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem, NSToolbarItemGroup,
    NSToolbarItemGroupControlRepresentation, NSToolbarItemGroupSelectionMode, NSToolbarItemStyle,
    NSUserInterfaceLayoutOrientation, NSView, NSWindow, NSWindowToolbarStyle,
};
use objc2_foundation::{NSArray, NSEdgeInsets, NSSet, NSSize, NSString, NSURL};

use crate::chrome::{
    Apercu, Article, Barre, BoutonDePanneau, Element, Evenement, Genre, Groupe, Ligne, Menu,
    Panneau, Reglage, symbole,
};
use crate::composants::{self, Reponse};
use crate::icones::{self, Icone};

// --- Le registre des fenêtres ------------------------------------------------------------------

/// Ce qui tient au chrome d'une fenêtre.
struct Fenetre {
    fenetre: Weak<NSWindow>,
    cible: Retained<Cible>,
    /// La prochaine étiquette libre.
    etiquette: isize,
    barre: Option<BarreNative>,
    panneau: Option<PanneauNatif>,
    /// Les alertes posées, et la réponse qu'elles attendent.
    alertes: HashMap<egui::Id, Rc<Cell<Option<NSModalResponse>>>>,
    /// Le document que la fenêtre représente, tel qu'on le lui a dit.
    document: Option<(bool, Option<PathBuf>)>,
}

impl Fenetre {
    fn new(mtm: MainThreadMarker, ctx: &egui::Context, id: ViewportId, fenetre: &NSWindow) -> Self {
        Fenetre {
            fenetre: Weak::from_retained(&fenetre.retain()),
            cible: Cible::new(mtm, ctx.clone(), id),
            etiquette: 0,
            barre: None,
            panneau: None,
            alertes: HashMap::new(),
            document: None,
        }
    }

    /// Oublie les étiquettes d'un ensemble de contrôles défait.
    fn delier(&mut self, (premiere, derniere): (isize, isize)) {
        let mut liaisons = self.cible.ivars().liaisons.borrow_mut();
        for etiquette in premiere..=derniere {
            liaisons.remove(&etiquette);
        }
        self.cible
            .ivars()
            .objets
            .borrow_mut()
            .retain(|_, e| !(premiere..=derniere).contains(e));
    }

    /// Une étiquette nouvelle, liée à ce qu'elle désigne.
    fn lier(&mut self, liaison: Liaison) -> isize {
        self.etiquette += 1;
        self.cible
            .ivars()
            .liaisons
            .borrow_mut()
            .insert(self.etiquette, liaison);
        self.etiquette
    }
}

thread_local! {
    static FENETRES: RefCell<HashMap<ViewportId, Fenetre>> = RefCell::new(HashMap::new());
    /// Les fenêtres de macOS qu'une fenêtre d'egui a quittées pour une nouvelle.
    static QUITTEES: RefCell<Vec<Weak<NSWindow>>> = const { RefCell::new(Vec::new()) };
    /// Les images déjà faites, par icône : rastériser une icône dessinée coûte une passe
    /// d'egui.
    static IMAGES: RefCell<HashMap<String, Retained<NSImage>>> = RefCell::new(HashMap::new());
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
                    fenetres.insert(id, Fenetre::new(mtm, ctx, id, &trouvee));
                }
                trouvee
            }
        };
        let etat = fenetres.get_mut(&id)?;
        Some(f(mtm, &fenetre, etat))
    })
}

/// Les événements reçus par la fenêtre depuis la dernière passe.
///
/// Un contrôle d'AppKit change d'état dès qu'on le clique, avant que l'application ait dit
/// oui : la passe suivante remet donc chaque contrôle sur la description, même si elle n'a
/// pas changé — un clic refusé ne laisse pas un segment choisi à tort.
fn recus(etat: &mut Fenetre) -> Vec<Evenement> {
    let recus = std::mem::take(&mut *etat.cible.ivars().evenements.borrow_mut());
    if !recus.is_empty() {
        if let Some(barre) = &mut etat.barre {
            barre.resynchroniser = true;
        }
    }
    recus
}

// --- La cible des actions ---------------------------------------------------------------------

/// Ce que désigne une étiquette.
#[derive(Clone, Debug)]
enum Liaison {
    /// Un bouton : le `index`-ième de son groupe.
    Bouton {
        cle: &'static str,
        index: usize,
    },
    /// Un contrôle segmenté, ou un groupe de la barre fait d'un : le segment cliqué.
    Segments {
        cle: &'static str,
        genre: Genre,
        actifs: Vec<bool>,
    },
    Recherche {
        cle: &'static str,
    },
    Compteur {
        cle: &'static str,
    },
}

struct EtatDeLaCible {
    ctx: egui::Context,
    viewport: ViewportId,
    liaisons: RefCell<HashMap<isize, Liaison>>,
    /// L'étiquette de chaque contrôle, par son adresse : AppKit ne garde pas toujours celle
    /// qu'on lui donne (un groupe de la barre d'outils rend -1).
    objets: RefCell<HashMap<usize, isize>>,
    evenements: RefCell<Vec<Evenement>>,
}

define_class!(
    // SAFETY : NSObject n'impose rien à ses sous-classes ; `Cible` n'implémente pas `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CaptureCraftCible"]
    #[ivars = EtatDeLaCible]
    struct Cible;

    impl Cible {
        #[unsafe(method(agir:))]
        fn agir(&self, emetteur: &AnyObject) {
            self.recevoir(emetteur);
        }
    }

    unsafe impl NSObjectProtocol for Cible {}
);

impl Cible {
    fn new(mtm: MainThreadMarker, ctx: egui::Context, viewport: ViewportId) -> Retained<Cible> {
        let this = Self::alloc(mtm).set_ivars(EtatDeLaCible {
            ctx,
            viewport,
            liaisons: RefCell::new(HashMap::new()),
            objets: RefCell::new(HashMap::new()),
            evenements: RefCell::new(Vec::new()),
        });
        unsafe { msg_send![super(this), init] }
    }

    fn recevoir(&self, emetteur: &AnyObject) {
        let adresse = emetteur as *const AnyObject as usize;
        let marquee = self.ivars().objets.borrow().get(&adresse).copied();
        let etiquette: isize = marquee.unwrap_or_else(|| unsafe { msg_send![emetteur, tag] });
        let Some(liaison) = self.ivars().liaisons.borrow().get(&etiquette).cloned() else {
            return;
        };
        let evenement = match liaison {
            Liaison::Bouton { cle, index } => Some(Evenement::Clic { cle, index }),
            Liaison::Segments { cle, genre, actifs } => {
                segment_clique(emetteur, genre, &actifs).map(|index| Evenement::Clic { cle, index })
            }
            Liaison::Recherche { cle } => {
                emetteur
                    .downcast_ref::<NSSearchField>()
                    .map(|champ| Evenement::Texte {
                        cle,
                        texte: champ.stringValue().to_string(),
                    })
            }
            Liaison::Compteur { cle } => {
                emetteur
                    .downcast_ref::<NSStepper>()
                    .map(|pas| Evenement::Valeur {
                        cle,
                        valeur: pas.integerValue().max(0) as u32,
                    })
            }
        };
        if let Some(evenement) = evenement {
            self.ivars().evenements.borrow_mut().push(evenement);
            let ivars = self.ivars();
            ivars.ctx.request_repaint_of(ivars.viewport);
        }
    }
}

/// Le segment cliqué : celui qu'on vient de choisir, ou — pour des bascules — celui dont
/// l'état n'est plus celui que décrivait la fenêtre.
fn segment_clique(emetteur: &AnyObject, genre: Genre, actifs: &[bool]) -> Option<usize> {
    if let Some(groupe) = emetteur.downcast_ref::<NSToolbarItemGroup>() {
        return match genre {
            Genre::Bascules => {
                (0..actifs.len()).find(|&i| groupe.isSelectedAtIndex(i as isize) != actifs[i])
            }
            _ => usize::try_from(groupe.selectedIndex()).ok(),
        };
    }
    let segments = emetteur.downcast_ref::<NSSegmentedControl>()?;
    match genre {
        Genre::Bascules => {
            (0..actifs.len()).find(|&i| segments.isSelectedForSegment(i as isize) != actifs[i])
        }
        _ => usize::try_from(segments.selectedSegment()).ok(),
    }
}

/// Lie un contrôle à son étiquette, par son adresse et par son `tag`.
fn marquer(cible: &Cible, controle: &AnyObject, etiquette: isize) {
    let _: () = unsafe { msg_send![controle, setTag: etiquette] };
    cible
        .ivars()
        .objets
        .borrow_mut()
        .insert(controle as *const AnyObject as usize, etiquette);
}

/// La cible, en objet quelconque : ce qu'attendent les contrôles.
fn objet(cible: &Cible) -> &AnyObject {
    cible
}

/// L'action de tous les contrôles.
fn agir() -> Sel {
    sel!(agir:)
}

// --- Les images -------------------------------------------------------------------------------

/// L'image d'une icône : son SF Symbol, ou l'icône dessinée en image modèle.
fn image(icone: Icone, nom: &str) -> Retained<NSImage> {
    let cle = format!("{icone:?}");
    if let Some(image) = IMAGES.with(|i| i.borrow().get(&cle).cloned()) {
        return image;
    }
    let description = NSString::from_str(nom);
    let image = symbole(icone)
        .and_then(|s| {
            NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(s),
                Some(&description),
            )
        })
        .unwrap_or_else(|| {
            let (cote, masque) = icones::rasteriser(icone, 18.0, 2.0);
            let rvba: Vec<u8> = masque.iter().flat_map(|&a| [0, 0, 0, a]).collect();
            let image = image_rvba(&rvba, cote, 18.0);
            image.setTemplate(true);
            image
        });
    IMAGES.with(|i| i.borrow_mut().insert(cle, image.clone()));
    image
}

/// Une image faite de pixels RVBA prémultipliés, `cote` pixels de côté, `points` points.
fn image_rvba(rvba: &[u8], cote: usize, points: f64) -> Retained<NSImage> {
    let taille = NSSize::new(points, points);
    let representation = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            cote as isize,
            cote as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            (cote * 4) as isize,
            32,
        )
    }
    .expect("une image de pixels se fait toujours");
    // SAFETY : la représentation a alloué `cote × cote × 4` octets, qu'elle garde.
    unsafe {
        std::ptr::copy_nonoverlapping(rvba.as_ptr(), representation.bitmapData(), rvba.len());
    }
    representation.setSize(taille);
    let image = NSImage::initWithSize(NSImage::alloc(), taille);
    image.addRepresentation(&representation);
    image
}

/// La pastille d'une couleur : un disque, cerné d'un filet pour que le blanc se voie. De
/// plusieurs couleurs, un dégradé du haut gauche au bas droit — celui d'un fond de cadre.
fn pastille(couleurs: &[Color32]) -> Retained<NSImage> {
    let cle = format!("pastille-{couleurs:?}");
    if let Some(image) = IMAGES.with(|i| i.borrow().get(&cle).cloned()) {
        return image;
    }
    let (points, densite) = (16.0f32, 2.0f32);
    let cote = (points * densite) as usize;
    let rayon = 7.0 * densite;
    let centre = cote as f32 / 2.0;
    let mut rvba = Vec::with_capacity(cote * cote * 4);
    for y in 0..cote {
        for x in 0..cote {
            let d = ((x as f32 + 0.5 - centre).powi(2) + (y as f32 + 0.5 - centre).powi(2)).sqrt();
            let dedans = (rayon - d + 0.5).clamp(0.0, 1.0);
            // Le filet : un pixel gris sombre à 25 % au bord du disque.
            let filet = (1.0 - (d - (rayon - 1.0)).abs()).clamp(0.0, 1.0) * 0.25;
            let couleur = teinte(couleurs, (x + y) as f32 / (2 * cote - 2).max(1) as f32);
            let melange = |c: u8| (c as f32 * (1.0 - filet) + 60.0 * filet) * dedans;
            rvba.extend_from_slice(&[
                melange(couleur.r()) as u8,
                melange(couleur.g()) as u8,
                melange(couleur.b()) as u8,
                (dedans * 255.0) as u8,
            ]);
        }
    }
    let image = image_rvba(&rvba, cote, points as f64);
    IMAGES.with(|i| i.borrow_mut().insert(cle, image.clone()));
    image
}

/// La couleur à la place `t`, de 0 à 1, d'un dégradé de couleurs également espacées.
fn teinte(couleurs: &[Color32], t: f32) -> Color32 {
    match couleurs {
        [] => Color32::TRANSPARENT,
        [seule] => *seule,
        _ => {
            let segments = (couleurs.len() - 1) as f32;
            let i = ((t * segments).floor() as usize).min(couleurs.len() - 2);
            couleurs[i].lerp_to_gamma(couleurs[i + 1], t * segments - i as f32)
        }
    }
}

fn ns(texte: &str) -> Retained<NSString> {
    NSString::from_str(texte)
}

/// La bulle d'un bouton : ce qu'il fait, et sa touche.
fn bulle(article: &Article) -> Retained<NSString> {
    match &article.raccourci {
        Some(touche) => ns(&format!("{} ({touche})", article.nom)),
        None => ns(&article.nom),
    }
}

// --- La barre d'outils ----------------------------------------------------------------------

/// Ce que la barre d'outils a de natif.
struct BarreNative {
    description: Barre,
    barre: Retained<NSToolbar>,
    delegue: Retained<Delegue>,
    /// Les éléments, dans l'ordre de la description : début, centre, bout.
    elements: Vec<Realise>,
    /// L'image en vigueur de chaque action principale : la sienne, ou la coche.
    coches: HashMap<&'static str, bool>,
    /// Un clic est venu : remettre les contrôles sur la description.
    resynchroniser: bool,
}

/// Un élément de la description, réalisé.
struct Realise {
    natif: ElementNatif,
    /// Ses articles dans la barre, dans l'ordre : un seul, ou un menu et ses compteurs.
    articles: Vec<(Retained<NSString>, Retained<NSToolbarItem>)>,
    /// Les étiquettes de ses contrôles, la première et la dernière — aucune si la première
    /// passe la dernière.
    etiquettes: (isize, isize),
}

enum ElementNatif {
    /// Un bouton seul.
    Bouton(Retained<NSToolbarItem>),
    /// Des boutons dans une capsule.
    Boutons(Vec<Retained<NSToolbarItem>>),
    /// Un groupe à choix, en contrôle segmenté.
    Choix(Retained<NSToolbarItemGroup>, isize),
    Recherche(Retained<NSSearchToolbarItem>),
    /// Un menu (ADR 0041) : son bouton, les articles de chaque section — aucun pour un
    /// compteur —, et ses compteurs, posés à côté de lui dans la barre.
    Menu {
        bouton: Retained<NSMenuToolbarItem>,
        /// La clé de l'image du bouton : ce qui, s'il change, la fait reposer.
        apercu: RefCell<String>,
        sections: Vec<Vec<Retained<NSMenuItem>>>,
        compteurs: Vec<CompteurNatif>,
    },
}

/// Un compteur de la barre : son nom, sa valeur, son contrôle à pas.
struct CompteurNatif {
    nom: Retained<NSTextField>,
    chiffre: Retained<NSTextField>,
    pas: Retained<NSStepper>,
}

struct EtatDuDelegue {
    /// L'ordre des articles, espaces compris : ce que la barre montre d'office.
    ordre: RefCell<Vec<Retained<NSString>>>,
    /// Les articles, par identifiant : ceux qu'on pose, ou qu'on va poser.
    articles: RefCell<Vec<(Retained<NSString>, Retained<NSToolbarItem>)>>,
}

define_class!(
    // SAFETY : NSObject n'impose rien ; `Delegue` n'implémente pas `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CaptureCraftDelegueDeBarre"]
    #[ivars = EtatDuDelegue]
    struct Delegue;

    unsafe impl NSObjectProtocol for Delegue {}

    unsafe impl NSToolbarDelegate for Delegue {
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn article_de_barre(
            &self,
            _barre: &NSToolbar,
            identifiant: &NSString,
            _inseree: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            self.ivars()
                .articles
                .borrow()
                .iter()
                .find(|(id, _)| id.isEqualToString(identifiant))
                .map(|(_, article)| article.clone())
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn identifiants_par_defaut(&self, _barre: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_retained_slice(&self.ivars().ordre.borrow())
        }

        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn identifiants_permis(&self, _barre: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_retained_slice(&self.ivars().ordre.borrow())
        }
    }
);

impl Delegue {
    fn new(mtm: MainThreadMarker, etat: EtatDuDelegue) -> Retained<Delegue> {
        let this = Self::alloc(mtm).set_ivars(etat);
        unsafe { msg_send![super(this), init] }
    }
}

/// La forme d'un élément : ce qui, s'il change, le fait refaire plutôt que mettre à jour.
fn forme_d_element(element: &Element) -> String {
    let forme_de_groupe = |g: &Groupe| {
        format!(
            "{}:{:?}:{:?}",
            g.cle,
            g.genre,
            g.articles.iter().map(|a| a.icone).collect::<Vec<_>>()
        )
    };
    match element {
        Element::Groupe(g) => forme_de_groupe(g),
        Element::Principal { cle, .. } => format!("{cle}:principal"),
        Element::Recherche { cle, .. } => format!("{cle}:recherche"),
        Element::Menu(menu) => {
            let sections: Vec<String> = menu
                .sections
                .iter()
                .map(|s| {
                    let reglage = match &s.reglage {
                        Reglage::Groupe(g) => forme_de_groupe(g),
                        // Des lignes de noms : une de plus ou de moins refait le menu.
                        Reglage::Liste(g) => format!("{}:liste:{}", g.cle, g.articles.len()),
                        Reglage::Couleurs { cle, couleurs, .. } => format!("{cle}:{couleurs:?}"),
                        Reglage::Compteur { cle, .. } => format!("{cle}:compteur"),
                    };
                    format!("{:?}:{reglage}", s.titre)
                })
                .collect();
            format!("{}:menu:{sections:?}", menu.cle)
        }
    }
}

fn formes(elements: &[Element]) -> Vec<String> {
    elements.iter().map(forme_d_element).collect()
}

/// Réalise la barre d'outils de la fenêtre, et rend les clics reçus — rien si la fenêtre
/// de macOS est introuvable : l'appelant dessine alors la barre avec egui.
///
/// Quand seule la fin de son début change de forme — les menus de l'outil, à chaque
/// changement d'outil (ADR 0041) —, la barre n'est pas refaite : ses articles sont retirés et
/// posés à leur place, et le reste ne bouge pas.
pub fn barre(ctx: &egui::Context, barre: &Barre) -> Option<Vec<Evenement>> {
    avec_fenetre(ctx, |mtm, fenetre, etat| {
        let refaire = match &etat.barre {
            None => true,
            Some(b) => {
                let d = &b.description;
                formes(&d.centre) != formes(&barre.centre) || formes(&d.fin) != formes(&barre.fin)
            }
        };
        if refaire {
            if let Some(ancienne) = etat.barre.take() {
                for r in &ancienne.elements {
                    etat.delier(r.etiquettes);
                }
            }
            let native = construire_la_barre(mtm, fenetre, etat, barre);
            etat.barre = Some(native);
        } else if let Some(mut native) = etat.barre.take() {
            let avant = formes(&native.description.debut);
            let apres = formes(&barre.debut);
            if avant != apres {
                refaire_la_fin_du_debut(mtm, etat, &mut native, barre, &avant, &apres);
            } else if native.description != *barre || native.resynchroniser {
                mettre_a_jour_la_barre(&native, barre, &etat.cible);
                native.description = barre.clone();
                native.resynchroniser = false;
            }
            etat.barre = Some(native);
        }
        if let Some(native) = &mut etat.barre {
            confirmer(ctx, native);
        }
        recus(etat)
    })
}

fn construire_la_barre(
    mtm: MainThreadMarker,
    fenetre: &NSWindow,
    etat: &mut Fenetre,
    barre: &Barre,
) -> BarreNative {
    let cible = etat.cible.clone();
    let mut centre = Vec::new();
    let mut elements = Vec::new();
    for (section, centree) in [
        (&barre.debut, false),
        (&barre.centre, true),
        (&barre.fin, false),
    ] {
        for element in section.iter() {
            let realise = element_natif(mtm, etat, &cible, element);
            if centree {
                centre.extend(realise.articles.iter().map(|(id, _)| id.clone()));
            }
            elements.push(realise);
        }
    }
    let delegue = Delegue::new(
        mtm,
        EtatDuDelegue {
            ordre: RefCell::new(Vec::new()),
            articles: RefCell::new(Vec::new()),
        },
    );
    // Un identifiant à elle : AppKit porte chaque article posé ou retiré sur toutes les barres
    // du même identifiant, et deux fenêtres peuvent porter le même titre.
    static BARRES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let numero = BARRES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let identifiant = format!("capture-craft.barre.{numero}");
    let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(&identifiant));
    let native = BarreNative {
        description: barre.clone(),
        barre: toolbar,
        delegue,
        elements,
        coches: HashMap::new(),
        resynchroniser: false,
    };
    native.ranger_le_delegue();
    let toolbar = &native.barre;
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*native.delegue)));
    toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
    toolbar.setAllowsUserCustomization(false);
    toolbar.setAutosavesConfiguration(false);
    toolbar.setCenteredItemIdentifiers(&NSSet::from_retained_slice(&centre));
    fenetre.setToolbar(Some(toolbar));
    fenetre.setToolbarStyle(NSWindowToolbarStyle::Unified);
    mettre_a_jour_la_barre(&native, barre, &cible);
    native
}

impl BarreNative {
    /// Les sections de la description, en nombre d'éléments : début, centre, bout.
    fn longueurs(&self) -> [usize; 3] {
        [
            self.description.debut.len(),
            self.description.centre.len(),
            self.description.fin.len(),
        ]
    }

    /// Donne au délégué l'ordre de la barre et ses articles : un espace souple entre les
    /// sections — le centre se centre, le bout va au bout.
    fn ranger_le_delegue(&self) {
        let souple =
            || NSString::from_str(&unsafe { NSToolbarFlexibleSpaceItemIdentifier }.to_string());
        let [debut, centre, _] = self.longueurs();
        let mut ordre = Vec::new();
        let mut articles = Vec::new();
        for (n, r) in self.elements.iter().enumerate() {
            if (n == debut && centre > 0) || n == debut + centre {
                ordre.push(souple());
            }
            for (id, article) in &r.articles {
                ordre.push(id.clone());
                articles.push((id.clone(), article.clone()));
            }
        }
        // Un bout vide : l'espace souple, tout de même, après le reste.
        if self.elements.len() == debut + centre {
            ordre.push(souple());
        }
        *self.delegue.ivars().ordre.borrow_mut() = ordre;
        *self.delegue.ivars().articles.borrow_mut() = articles;
    }
}

/// La barre ne change de forme qu'à la fin de son début : retire les articles des éléments
/// qui ont changé, pose ceux de la nouvelle description à leur place, et met le reste à jour.
fn refaire_la_fin_du_debut(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    native: &mut BarreNative,
    barre: &Barre,
    avant: &[String],
    apres: &[String],
) {
    let cible = etat.cible.clone();
    let communs = avant.iter().zip(apres).take_while(|(a, b)| a == b).count();
    // Les articles de la barre avant le premier élément qui change.
    let index: usize = native.elements[..communs]
        .iter()
        .map(|r| r.articles.len())
        .sum();
    let retires: Vec<Realise> = native.elements.drain(communs..avant.len()).collect();
    for r in &retires {
        for _ in &r.articles {
            native.barre.removeItemAtIndex(index as isize);
        }
        etat.delier(r.etiquettes);
    }
    let poses: Vec<Realise> = barre.debut[communs..]
        .iter()
        .map(|element| element_natif(mtm, etat, &cible, element))
        .collect();
    let ajoutes: Vec<Retained<NSString>> = poses
        .iter()
        .flat_map(|r| r.articles.iter().map(|(id, _)| id.clone()))
        .collect();
    let fin = native.elements.split_off(communs);
    native.elements.extend(poses);
    native.elements.extend(fin);
    native.description = barre.clone();
    // Le délégué ne connaît plus que les nouveaux articles avant que la barre les lui
    // demande : un menu reposé porte le même identifiant que l'ancien.
    native.ranger_le_delegue();
    for (n, id) in ajoutes.iter().enumerate() {
        native
            .barre
            .insertItemWithItemIdentifier_atIndex(id, (index + n) as isize);
    }
    mettre_a_jour_la_barre(native, barre, &cible);
    native.resynchroniser = false;
}

fn cle_de(element: &Element) -> &'static str {
    match element {
        Element::Groupe(g) => g.cle,
        Element::Principal { cle, .. } | Element::Recherche { cle, .. } => cle,
        Element::Menu(menu) => menu.cle,
    }
}

/// Un bouton de la barre d'outils, au bord de la capsule de verre de macOS 26.
fn bouton_de_barre(
    mtm: MainThreadMarker,
    identifiant: &NSString,
    article: &Article,
    cible: &Cible,
    etiquette: isize,
) -> Retained<NSToolbarItem> {
    let bouton = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), identifiant);
    bouton.setImage(Some(&image(article.icone, &article.nom)));
    bouton.setLabel(&ns(&article.nom));
    bouton.setToolTip(Some(&bulle(article)));
    bouton.setBordered(true);
    bouton.setAutovalidates(false);
    marquer(cible, &bouton, etiquette);
    unsafe {
        bouton.setTarget(Some(objet(cible)));
        bouton.setAction(Some(agir()));
    }
    bouton.setEnabled(article.permis);
    bouton
}

fn element_natif(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    element: &Element,
) -> Realise {
    let premiere = etat.etiquette + 1;
    let identifiant = ns(&format!("capture-craft.{}", cle_de(element)));
    let (articles, natif) = element_natif_seul(mtm, etat, cible, &identifiant, element);
    Realise {
        natif,
        articles,
        etiquettes: (premiere, etat.etiquette),
    }
}

type ArticlesDeBarre = Vec<(Retained<NSString>, Retained<NSToolbarItem>)>;

fn element_natif_seul(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    identifiant: &NSString,
    element: &Element,
) -> (ArticlesDeBarre, ElementNatif) {
    let seul = |article: Retained<NSToolbarItem>| vec![(identifiant.retain(), article)];
    match element {
        Element::Groupe(groupe) if groupe.genre == Genre::Actions => {
            // AppKit ne sait pas glisser depuis sa barre : le bouton de glisser n'y est pas,
            // on glisse la capture elle-même.
            let montres: Vec<(usize, &Article)> = groupe
                .articles
                .iter()
                .enumerate()
                .filter(|(_, a)| !a.glissable)
                .collect();
            let boutons: Vec<Retained<NSToolbarItem>> = montres
                .iter()
                .map(|&(index, article)| {
                    let etiquette = etat.lier(Liaison::Bouton {
                        cle: groupe.cle,
                        index,
                    });
                    let id = ns(&format!("{identifiant}.{index}"));
                    bouton_de_barre(mtm, &id, article, cible, etiquette)
                })
                .collect();
            if boutons.len() == 1 {
                // Un bouton seul garde l'identifiant de l'élément.
                let etiquette = boutons[0].tag();
                let bouton = bouton_de_barre(mtm, identifiant, montres[0].1, cible, etiquette);
                return (seul(bouton.clone()), ElementNatif::Bouton(bouton));
            }
            let capsule = NSToolbarItemGroup::initWithItemIdentifier(
                NSToolbarItemGroup::alloc(mtm),
                identifiant,
            );
            capsule.setSubitems(&NSArray::from_retained_slice(&boutons));
            capsule.setLabel(&ns(&montres
                .iter()
                .map(|(_, a)| a.nom.as_str())
                .collect::<Vec<_>>()
                .join(", ")));
            let article: Retained<NSToolbarItem> = Retained::into_super(capsule);
            (seul(article), ElementNatif::Boutons(boutons))
        }
        Element::Groupe(groupe) => {
            let images: Vec<Retained<NSImage>> = groupe
                .articles
                .iter()
                .map(|a| image(a.icone, &a.nom))
                .collect();
            let etiquettes: Vec<Retained<NSString>> =
                groupe.articles.iter().map(|a| ns(&a.nom)).collect();
            let mode = if groupe.genre == Genre::Exclusif {
                NSToolbarItemGroupSelectionMode::SelectOne
            } else {
                NSToolbarItemGroupSelectionMode::SelectAny
            };
            let etiquette = etat.lier(Liaison::Segments {
                cle: groupe.cle,
                genre: groupe.genre,
                actifs: groupe.articles.iter().map(|a| a.actif).collect(),
            });
            let choix = unsafe {
                NSToolbarItemGroup::groupWithItemIdentifier_images_selectionMode_labels_target_action(
                    identifiant,
                    &NSArray::from_retained_slice(&images),
                    mode,
                    Some(&NSArray::from_retained_slice(&etiquettes)),
                    Some(objet(cible)),
                    Some(agir()),
                    mtm,
                )
            };
            choix.setControlRepresentation(NSToolbarItemGroupControlRepresentation::Expanded);
            marquer(cible, &choix, etiquette);
            if let Some(vue) = choix.view()
                && let Some(segments) = vue.downcast_ref::<NSSegmentedControl>()
            {
                marquer(cible, segments, etiquette);
            }
            let article: Retained<NSToolbarItem> = Retained::into_super(choix.clone());
            (seul(article), ElementNatif::Choix(choix, etiquette))
        }
        Element::Principal {
            cle,
            icone,
            texte,
            detail,
            raccourci,
            permis,
            ..
        } => {
            let etiquette = etat.lier(Liaison::Bouton { cle, index: 0 });
            let a = Article::new(*icone, texte.clone())
                .permis(*permis)
                .raccourci(raccourci.clone());
            let bouton = bouton_de_barre(mtm, identifiant, &a, cible, etiquette);
            bouton.setTitle(&ns(texte));
            bouton.setToolTip(Some(&ns(&match raccourci {
                Some(touche) => format!("{detail} ({touche})"),
                None => detail.clone(),
            })));
            // L'action principale de macOS 26 : la capsule teintée de l'accent. Avant 26, le
            // style n'existe pas, et l'appeler arrêterait l'application.
            if bouton.respondsToSelector(sel!(setStyle:)) {
                bouton.setStyle(NSToolbarItemStyle::Prominent);
            }
            (seul(bouton.clone()), ElementNatif::Bouton(bouton))
        }
        Element::Recherche { cle, invite, .. } => {
            let etiquette = etat.lier(Liaison::Recherche { cle });
            let recherche = NSSearchToolbarItem::initWithItemIdentifier(
                NSSearchToolbarItem::alloc(mtm),
                identifiant,
            );
            recherche.setPreferredWidthForSearchField(260.0);
            let champ = recherche.searchField();
            champ.setPlaceholderString(Some(&ns(invite)));
            champ.setSendsSearchStringImmediately(true);
            marquer(cible, &champ, etiquette);
            unsafe {
                champ.setTarget(Some(objet(cible)));
                champ.setAction(Some(agir()));
            }
            let article: Retained<NSToolbarItem> = Retained::into_super(recherche.clone());
            (seul(article), ElementNatif::Recherche(recherche))
        }
        Element::Menu(menu) => menu_natif(mtm, etat, cible, identifiant, menu),
    }
}

/// L'image du bouton d'un menu, et sa clé : ce qui, s'il change, la fait reposer.
fn image_d_apercu(apercu: &Apercu, nom: &str) -> (String, Retained<NSImage>) {
    match apercu {
        Apercu::Icone(icone) => (format!("{icone:?}"), image(*icone, nom)),
        Apercu::Couleurs(couleurs) => (format!("{couleurs:?}"), pastille(couleurs)),
    }
}

/// Un menu de la barre (ADR 0041) : un `NSMenuToolbarItem` au chevron, son `NSMenu` fait
/// d'une section par réglage — un titre, puis ses choix en palette —, et ses compteurs posés
/// à côté de lui dans la barre, en articles à eux : le contrôle à pas qu'avait la barre des
/// réglages, éprouvé, plutôt qu'une vue faite à la main dans un menu.
fn menu_natif(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    identifiant: &NSString,
    menu: &Menu,
) -> (ArticlesDeBarre, ElementNatif) {
    let bouton =
        NSMenuToolbarItem::initWithItemIdentifier(NSMenuToolbarItem::alloc(mtm), identifiant);
    let (apercu, image_du_bouton) = image_d_apercu(&menu.apercu, &menu.nom);
    bouton.setImage(Some(&image_du_bouton));
    bouton.setLabel(&ns(&menu.nom));
    bouton.setToolTip(Some(&ns(&menu.nom)));
    bouton.setShowsIndicator(true);
    let deroule = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(&menu.nom));
    deroule.setAutoenablesItems(false);
    let mut sections = Vec::new();
    let mut compteurs = Vec::new();
    let mut articles: ArticlesDeBarre = Vec::new();
    for section in &menu.sections {
        let mut faits = Vec::new();
        if let Reglage::Compteur {
            cle,
            etiquette,
            valeur,
            aide,
        } = &section.reglage
        {
            let (article, compteur) =
                compteur_de_barre(mtm, etat, cible, cle, etiquette, *valeur, aide);
            articles.push((ns(&format!("capture-craft.{cle}")), article));
            compteurs.push(compteur);
            sections.push(faits);
            continue;
        }
        if deroule.numberOfItems() > 0 {
            deroule.addItem(&NSMenuItem::separatorItem(mtm));
        }
        if let Some(titre) = &section.titre {
            deroule.addItem(&NSMenuItem::sectionHeaderWithTitle(&ns(titre), mtm));
        }
        let titre = section.titre.as_deref().unwrap_or(&menu.nom);
        match &section.reglage {
            Reglage::Groupe(groupe) => {
                let palette = palette(mtm, &deroule, titre);
                for (index, a) in groupe.articles.iter().enumerate() {
                    let article = article_de_menu(mtm, etat, cible, groupe.cle, index, &a.nom);
                    article.setImage(Some(&image(a.icone, &a.nom)));
                    article.setToolTip(Some(&bulle(a)));
                    palette.addItem(&article);
                    faits.push(article);
                }
            }
            // Des noms, en articles ordinaires du menu : une coche devant le choix en vigueur,
            // l'image du geste devant une action.
            Reglage::Liste(groupe) => {
                for (index, a) in groupe.articles.iter().enumerate() {
                    let article = article_de_menu(mtm, etat, cible, groupe.cle, index, &a.nom);
                    if groupe.genre == Genre::Actions {
                        article.setImage(Some(&image(a.icone, &a.nom)));
                    }
                    article.setEnabled(a.permis);
                    article.setState(etat_coche(a.actif && groupe.genre != Genre::Actions));
                    deroule.addItem(&article);
                    faits.push(article);
                }
            }
            Reglage::Couleurs { cle, couleurs, .. } => {
                let palette = palette(mtm, &deroule, titre);
                for (index, (nom, couleur)) in couleurs.iter().enumerate() {
                    let article = article_de_menu(mtm, etat, cible, cle, index, nom);
                    article.setImage(Some(&pastille(couleur)));
                    article.setToolTip(Some(&ns(nom)));
                    palette.addItem(&article);
                    faits.push(article);
                }
            }
            Reglage::Compteur { .. } => {}
        }
        sections.push(faits);
    }
    bouton.setMenu(&deroule);
    let article: Retained<NSToolbarItem> = Retained::into_super(bouton.clone());
    articles.insert(0, (identifiant.retain(), article));
    (
        articles,
        ElementNatif::Menu {
            bouton,
            apercu: RefCell::new(apercu),
            sections,
            compteurs,
        },
    )
}

/// Les choix d'une section, en palette (macOS 14) : une rangée de leurs images, posée dans le
/// menu à la place de l'article qui la porte — ce qu'on va choisir, pas son nom, qui passe
/// en bulle. Le titre de la section reste au-dessus, en en-tête.
fn palette(mtm: MainThreadMarker, deroule: &NSMenu, titre: &str) -> Retained<NSMenu> {
    let palette = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(titre));
    palette.setPresentationStyle(NSMenuPresentationStyle::Palette);
    palette.setAutoenablesItems(false);
    let porteur = NSMenuItem::new(mtm);
    porteur.setTitle(&ns(titre));
    porteur.setSubmenu(Some(&palette));
    deroule.addItem(&porteur);
    palette
}

/// Un article d'un menu de la barre, qui rend le clic `(cle, index)`.
fn article_de_menu(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    cle: &'static str,
    index: usize,
    nom: &str,
) -> Retained<NSMenuItem> {
    let article = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &ns(nom),
            Some(agir()),
            &ns(""),
        )
    };
    let etiquette = etat.lier(Liaison::Bouton { cle, index });
    marquer(cible, &article, etiquette);
    unsafe { article.setTarget(Some(objet(cible))) };
    article
}

/// Un compteur, en article de la barre : son nom, sa valeur, un contrôle à pas.
fn compteur_de_barre(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    cle: &'static str,
    etiquette: &str,
    valeur: u32,
    aide: &str,
) -> (Retained<NSToolbarItem>, CompteurNatif) {
    let nom = NSTextField::labelWithString(&ns(etiquette), mtm);
    nom.setTextColor(Some(&NSColor::secondaryLabelColor()));
    let chiffre = NSTextField::labelWithString(&ns(&valeur.to_string()), mtm);
    chiffre.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
        13.0,
        unsafe { NSFontWeightRegular },
    )));
    let pas = NSStepper::new(mtm);
    pas.setMinValue(0.0);
    pas.setMaxValue(9999.0);
    pas.setIncrement(1.0);
    pas.setValueWraps(false);
    pas.setIntegerValue(valeur as isize);
    pas.setToolTip(Some(&ns(aide)));
    let liaison = etat.lier(Liaison::Compteur { cle });
    marquer(cible, &pas, liaison);
    unsafe {
        pas.setTarget(Some(objet(cible)));
        pas.setAction(Some(agir()));
    }
    let vues: [Retained<NSView>; 3] = [
        Retained::into_super(Retained::into_super(nom.clone())),
        Retained::into_super(Retained::into_super(chiffre.clone())),
        Retained::into_super(Retained::into_super(pas.clone())),
    ];
    let pile = NSStackView::stackViewWithViews(&NSArray::from_retained_slice(&vues), mtm);
    pile.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    pile.setAlignment(NSLayoutAttribute::CenterY);
    pile.setSpacing(6.0);
    let article = NSToolbarItem::initWithItemIdentifier(
        NSToolbarItem::alloc(mtm),
        &ns(&format!("capture-craft.{cle}")),
    );
    article.setView(Some(&pile));
    article.setLabel(&ns(etiquette));
    article.setToolTip(Some(&ns(aide)));
    (article, CompteurNatif { nom, chiffre, pas })
}

/// Porte sur les contrôles ce qui a changé : permis, choisi, nom, texte.
fn mettre_a_jour_la_barre(native: &BarreNative, barre: &Barre, cible: &Cible) {
    let elements = barre.debut.iter().chain(&barre.centre).chain(&barre.fin);
    for (element, realise) in elements.zip(&native.elements) {
        match (element, &realise.natif) {
            (Element::Groupe(groupe), ElementNatif::Bouton(bouton)) => {
                if let Some(a) = groupe.articles.iter().find(|a| !a.glissable) {
                    bouton.setEnabled(a.permis);
                    bouton.setLabel(&ns(&a.nom));
                    bouton.setToolTip(Some(&bulle(a)));
                }
            }
            (Element::Groupe(groupe), ElementNatif::Boutons(boutons)) => {
                let montres = groupe.articles.iter().filter(|a| !a.glissable);
                for (a, bouton) in montres.zip(boutons) {
                    bouton.setEnabled(a.permis);
                    bouton.setToolTip(Some(&bulle(a)));
                }
            }
            (Element::Groupe(groupe), ElementNatif::Choix(choix, etiquette)) => {
                for (i, a) in groupe.articles.iter().enumerate() {
                    choix.setSelected_atIndex(a.actif, i as isize);
                }
                if let Some(Liaison::Segments { actifs, .. }) =
                    cible.ivars().liaisons.borrow_mut().get_mut(etiquette)
                {
                    *actifs = groupe.articles.iter().map(|a| a.actif).collect();
                }
                let sous = choix.subitems();
                for (i, a) in groupe.articles.iter().enumerate() {
                    if let Some(s) = sous.iter().nth(i) {
                        s.setEnabled(a.permis);
                        s.setToolTip(Some(&bulle(a)));
                    }
                }
            }
            (Element::Principal { permis, .. }, ElementNatif::Bouton(bouton)) => {
                bouton.setEnabled(*permis);
            }
            (
                Element::Recherche {
                    texte, focaliser, ..
                },
                ElementNatif::Recherche(recherche),
            ) => {
                let champ = recherche.searchField();
                if champ.stringValue().to_string() != *texte {
                    champ.setStringValue(&ns(texte));
                }
                if *focaliser {
                    recherche.beginSearchInteraction();
                }
            }
            (
                Element::Menu(menu),
                ElementNatif::Menu {
                    bouton,
                    apercu,
                    sections,
                    compteurs,
                },
            ) => {
                let (cle, image_du_bouton) = image_d_apercu(&menu.apercu, &menu.nom);
                if cle != *apercu.borrow() {
                    bouton.setImage(Some(&image_du_bouton));
                    *apercu.borrow_mut() = cle;
                }
                bouton.setLabel(&ns(&menu.nom));
                bouton.setToolTip(Some(&ns(&menu.nom)));
                let mut compteurs = compteurs.iter();
                for (section, faits) in menu.sections.iter().zip(sections) {
                    match &section.reglage {
                        Reglage::Groupe(groupe) | Reglage::Liste(groupe) => {
                            for (a, article) in groupe.articles.iter().zip(faits) {
                                article.setEnabled(a.permis);
                                article.setTitle(&ns(&a.nom));
                                let coche = a.actif && groupe.genre != Genre::Actions;
                                article.setState(etat_coche(coche));
                            }
                        }
                        Reglage::Couleurs { choisie, .. } => {
                            for (i, article) in faits.iter().enumerate() {
                                article.setState(etat_coche(*choisie == Some(i)));
                            }
                        }
                        Reglage::Compteur {
                            etiquette,
                            valeur,
                            aide,
                            ..
                        } => {
                            if let Some(c) = compteurs.next() {
                                c.pas.setIntegerValue(*valeur as isize);
                                c.pas.setToolTip(Some(&ns(aide)));
                                c.nom.setStringValue(&ns(etiquette));
                                c.chiffre.setStringValue(&ns(&valeur.to_string()));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// La coche d'un article de menu.
fn etat_coche(coche: bool) -> isize {
    if coche {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    }
}

/// L'action principale qui vient de réussir montre une coche, le temps de la voir.
fn confirmer(ctx: &egui::Context, native: &mut BarreNative) {
    let elements = native
        .description
        .debut
        .iter()
        .chain(&native.description.centre)
        .chain(&native.description.fin);
    for (element, realise) in elements.zip(&native.elements) {
        let (
            Element::Principal {
                cle,
                icone,
                texte,
                confirmation: Some(confirmation),
                ..
            },
            ElementNatif::Bouton(bouton),
        ) = (element, &realise.natif)
        else {
            continue;
        };
        let coche = composants::confirmee(ctx, composants::cle(confirmation));
        if native.coches.get(cle).copied().unwrap_or(false) != coche {
            let montree = if coche { Icone::Coche } else { *icone };
            bouton.setImage(Some(&image(montree, texte)));
            native.coches.insert(cle, coche);
        }
        if coche {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
    }
}

// --- Le panneau de l'accueil ------------------------------------------------------------------

struct PanneauNatif {
    description: Panneau,
    conteneur: Retained<NSView>,
    etiquettes: (isize, isize),
    /// La hauteur qu'il lui faut, en points.
    hauteur: f64,
}

/// Pose sur la fenêtre le panneau décrit, ou l'en retire (`None`) ; rend les clics reçus —
/// rien si la fenêtre de macOS est introuvable.
pub fn panneau(ctx: &egui::Context, panneau: Option<&Panneau>) -> Option<Vec<Evenement>> {
    avec_fenetre(ctx, |mtm, fenetre, etat| {
        let a_jour = match (&etat.panneau, panneau) {
            (Some(natif), Some(p)) => natif.description == *p,
            (None, None) => true,
            _ => false,
        };
        if !a_jour {
            if let Some(ancien) = etat.panneau.take() {
                ancien.conteneur.removeFromSuperview();
                etat.delier(ancien.etiquettes);
            }
            if let Some(p) = panneau
                && let Some(contenu) = fenetre.contentView()
            {
                let premiere = etat.etiquette + 1;
                let conteneur = construire_le_panneau(mtm, etat, &contenu, p);
                etat.panneau = Some(PanneauNatif {
                    description: p.clone(),
                    hauteur: conteneur.fittingSize().height,
                    conteneur,
                    etiquettes: (premiere, etat.etiquette),
                });
            }
        }
        // La fenêtre de l'accueil ne se redimensionne pas, et le texte d'AppKit est plus
        // grand que celui d'egui : quand les lignes s'ajoutent — un raccourci refusé, une
        // erreur —, la fenêtre s'agrandit plutôt que de laisser le bas passer dessous. egui
        // peut lui rendre sa taille en revenant à l'accueil : on regarde donc à chaque passe.
        if let Some(natif) = &etat.panneau
            && let Some(contenu) = fenetre.contentView()
        {
            let taille = contenu.bounds().size;
            if natif.hauteur > taille.height + 0.5 {
                fenetre.setContentSize(NSSize::new(taille.width, natif.hauteur.ceil()));
            }
        }
        recus(etat)
    })
}

fn construire_le_panneau(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    contenu: &NSView,
    panneau: &Panneau,
) -> Retained<NSView> {
    let cible = etat.cible.clone();
    let cadre = contenu.bounds();
    let conteneur = NSView::initWithFrame(NSView::alloc(mtm), cadre);
    conteneur.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    let marge = 22.0;
    let largeur_du_texte = cadre.size.width - 2.0 * marge - 28.0;

    // L'en-tête : l'icône de l'application, son nom, ce qu'elle fait.
    let icone = NSImageView::imageViewWithImage(
        &NSApplication::sharedApplication(mtm)
            .applicationIconImage()
            .unwrap_or_else(|| image(Icone::Viseur, &panneau.titre)),
        mtm,
    );
    icone.setTranslatesAutoresizingMaskIntoConstraints(false);
    icone
        .widthAnchor()
        .constraintEqualToConstant(56.0)
        .setActive(true);
    icone
        .heightAnchor()
        .constraintEqualToConstant(56.0)
        .setActive(true);
    let titre = NSTextField::labelWithString(&ns(&panneau.titre), mtm);
    titre.setFont(Some(&NSFont::systemFontOfSize_weight(20.0, unsafe {
        NSFontWeightSemibold
    })));
    let sous_titre = NSTextField::labelWithString(&ns(&panneau.sous_titre), mtm);
    sous_titre.setTextColor(Some(&NSColor::secondaryLabelColor()));
    let titres = pile_verticale(mtm, &[vue(&titre), vue(&sous_titre)], 2.0);
    let entete = NSStackView::stackViewWithViews(
        &NSArray::from_retained_slice(&[vue(&icone), vue(&titres)]),
        mtm,
    );
    entete.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    entete.setAlignment(NSLayoutAttribute::CenterY);
    entete.setSpacing(14.0);

    // Les lignes : ce qui est prêt, ce qui ne l'est pas.
    let mut vues = vec![vue(&entete)];
    for ligne in &panneau.lignes {
        vues.push(ligne_native(mtm, etat, &cible, ligne, largeur_du_texte));
    }
    let haut = pile_verticale(mtm, &vues, 10.0);
    if let Some(entete) = vues.first() {
        haut.setCustomSpacing_afterView(16.0, entete);
    }
    haut.setTranslatesAutoresizingMaskIntoConstraints(false);
    conteneur.addSubview(&haut);

    // Le bas : d'où vient la capture, les boutons, ce que fait la fermeture.
    let pied = petit(mtm, &panneau.pied);
    let note = petit(mtm, &panneau.note);
    let boutons: Vec<Retained<NSView>> = panneau
        .boutons
        .iter()
        .map(|b| bouton_de_panneau(mtm, etat, &cible, b))
        .collect();
    let rangee = NSStackView::stackViewWithViews(&NSArray::from_retained_slice(&boutons), mtm);
    rangee.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    rangee.setSpacing(12.0);
    for v in [&*pied, &*note] {
        v.setTranslatesAutoresizingMaskIntoConstraints(false);
        conteneur.addSubview(v);
    }
    rangee.setTranslatesAutoresizingMaskIntoConstraints(false);
    conteneur.addSubview(&rangee);

    let mut contraintes = vec![
        haut.topAnchor()
            .constraintEqualToAnchor_constant(&conteneur.topAnchor(), marge),
        haut.leadingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.leadingAnchor(), marge),
        note.leadingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.leadingAnchor(), marge),
        note.bottomAnchor()
            .constraintEqualToAnchor_constant(&conteneur.bottomAnchor(), -18.0),
        rangee
            .trailingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.trailingAnchor(), -marge),
        rangee
            .bottomAnchor()
            .constraintEqualToAnchor_constant(&note.topAnchor(), -14.0),
        pied.leadingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.leadingAnchor(), marge),
        pied.bottomAnchor()
            .constraintEqualToAnchor_constant(&rangee.topAnchor(), -12.0),
        // Le haut et le bas ne se chevauchent jamais : c'est la fenêtre qui grandit.
        pied.topAnchor()
            .constraintGreaterThanOrEqualToAnchor_constant(&haut.bottomAnchor(), 14.0),
    ];

    // Les réglages, en haut à droite.
    if let Some((cle, nom)) = &panneau.reglages {
        let etiquette = etat.lier(Liaison::Bouton { cle, index: 0 });
        let rouage = unsafe {
            NSButton::buttonWithImage_target_action(
                &image(Icone::Reglages, nom),
                Some(objet(&cible)),
                Some(agir()),
                mtm,
            )
        };
        rouage.setBordered(false);
        marquer(&cible, &rouage, etiquette);
        rouage.setToolTip(Some(&ns(nom)));
        rouage.setTranslatesAutoresizingMaskIntoConstraints(false);
        conteneur.addSubview(&rouage);
        contraintes.push(
            rouage
                .topAnchor()
                .constraintEqualToAnchor_constant(&conteneur.topAnchor(), 18.0),
        );
        contraintes.push(
            rouage
                .trailingAnchor()
                .constraintEqualToAnchor_constant(&conteneur.trailingAnchor(), -18.0),
        );
    }
    for c in contraintes {
        c.setActive(true);
    }
    contenu.addSubview(&conteneur);
    // egui peint dans une couche Metal ajoutée à la main sous la vue de la fenêtre ; AppKit
    // range les couches de ses vues sans la connaître. Le panneau passe devant elle quoi qu'il
    // range.
    conteneur.setWantsLayer(true);
    let couche: *mut AnyObject = unsafe { msg_send![&*conteneur, layer] };
    if !couche.is_null() {
        let _: () = unsafe { msg_send![couche, setZPosition: 1.0f64] };
    }
    conteneur
}

/// Une vue quelconque, en `NSView`.
fn vue(v: &NSView) -> Retained<NSView> {
    v.retain()
}

fn pile_verticale(
    mtm: MainThreadMarker,
    vues: &[Retained<NSView>],
    ecart: f64,
) -> Retained<NSStackView> {
    let pile = NSStackView::stackViewWithViews(&NSArray::from_retained_slice(vues), mtm);
    pile.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    pile.setAlignment(NSLayoutAttribute::Leading);
    pile.setSpacing(ecart);
    pile
}

fn petit(mtm: MainThreadMarker, texte: &str) -> Retained<NSTextField> {
    let etiquette = NSTextField::labelWithString(&ns(texte), mtm);
    etiquette.setFont(Some(&NSFont::systemFontOfSize(
        NSFont::smallSystemFontSize(),
    )));
    etiquette.setTextColor(Some(&NSColor::secondaryLabelColor()));
    etiquette
}

fn ligne_native(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    ligne: &Ligne,
    largeur: f64,
) -> Retained<NSView> {
    let icone = NSImageView::imageViewWithImage(&image(ligne.icone, &ligne.texte), mtm);
    let teinte = if ligne.alerte {
        NSColor::systemRedColor()
    } else {
        NSColor::secondaryLabelColor()
    };
    icone.setContentTintColor(Some(&teinte));
    let texte = NSTextField::wrappingLabelWithString(&ns(&ligne.texte), mtm);
    texte.setPreferredMaxLayoutWidth(largeur);
    texte.setSelectable(false);
    if !ligne.alerte {
        texte.setTextColor(Some(&NSColor::secondaryLabelColor()));
    }
    let rangee = NSStackView::stackViewWithViews(
        &NSArray::from_retained_slice(&[vue(&icone), vue(&texte)]),
        mtm,
    );
    rangee.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    rangee.setAlignment(NSLayoutAttribute::FirstBaseline);
    rangee.setSpacing(10.0);
    let Some((cle, titre)) = &ligne.bouton else {
        return vue(&rangee);
    };
    let etiquette = etat.lier(Liaison::Bouton { cle, index: 0 });
    let bouton = unsafe {
        NSButton::buttonWithTitle_target_action(&ns(titre), Some(objet(cible)), Some(agir()), mtm)
    };
    marquer(cible, &bouton, etiquette);
    let avec_bouton = pile_verticale(mtm, &[vue(&rangee), vue(&bouton)], 6.0);
    avec_bouton.setEdgeInsets(NSEdgeInsets {
        top: 0.0,
        left: 0.0,
        bottom: 0.0,
        right: 0.0,
    });
    vue(&avec_bouton)
}

fn bouton_de_panneau(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    b: &BoutonDePanneau,
) -> Retained<NSView> {
    let etiquette = etat.lier(Liaison::Bouton {
        cle: b.cle,
        index: 0,
    });
    let bouton = unsafe {
        NSButton::buttonWithTitle_target_action(
            &ns(&b.texte),
            Some(objet(cible)),
            Some(agir()),
            mtm,
        )
    };
    marquer(cible, &bouton, etiquette);
    bouton.setBezelStyle(NSBezelStyle::Push);
    if b.principal {
        // Le bouton par défaut : l'accent, et ↩.
        bouton.setKeyEquivalent(&ns("\r"));
        if let Some(icone) = b.icone {
            bouton.setImage(Some(&image(icone, &b.texte)));
            bouton.setImagePosition(NSCellImagePosition::ImageLeading);
        }
    }
    if let Some(touche) = &b.raccourci {
        bouton.setToolTip(Some(&ns(&format!("{} ({touche})", b.texte))));
    }
    vue(&bouton)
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
    use crate::chrome::Section;
    use objc2_app_kit::{
        NSApplicationActivationPolicy, NSBackingStoreType, NSControl, NSWindowStyleMask,
    };
    use objc2_foundation::{NSPoint, NSRect};

    /// Un SF Symbol que le système ne connaît pas ne fait aucune erreur : le bouton retombe
    /// sur l'icône dessinée, sans que personne le voie. Chaque nom de la table se demande donc
    /// au système.
    #[test]
    fn chaque_symbole_existe_sur_ce_mac() {
        let mut absents = Vec::new();
        for icone in icones::tests::TOUTES {
            if let Some(nom) = symbole(icone)
                && NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns(nom), None)
                    .is_none()
            {
                absents.push(nom);
            }
        }
        absents.sort();
        absents.dedup();
        assert!(absents.is_empty(), "SF Symbols inconnus : {absents:?}");
    }

    // --- Les essais sur le fil principal ------------------------------------------------------
    //
    // AppKit ne fait de fenêtre que sur le fil principal, et libtest n'y lance aucun test. Le
    // test ci-dessous relance donc son propre exécutable avec `VARIABLE` : avant `main`, le
    // constructeur `AVANT_MAIN` la voit, fait les essais sur le fil principal, et sort. Les
    // fenêtres ne sont jamais montrées : rien ne paraît à l'écran.

    const VARIABLE: &str = "CAPTURE_CRAFT_ESSAIS_APPKIT";
    const REUSSITE: &str = "essais AppKit : tous passés";

    #[test]
    fn le_chrome_d_appkit_se_realise_et_rend_ses_clics() {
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
        un_bouton_cache_ne_decale_pas_les_indices(mtm);
        un_clic_refuse_ne_laisse_pas_le_controle_change(mtm);
        les_menus_rendent_leurs_clics_et_changent_sans_refaire_la_barre(mtm);
        une_fenetre_refaite_sous_le_meme_titre_est_suivie(mtm);
        le_panneau_se_pose_et_se_retire(mtm);
        la_carte_de_la_vignette_rend_la_fenetre_a_l_accueil(mtm);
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

    /// Ce que ferait un clic : l'action du contrôle, envoyée à sa cible.
    fn cliquer(
        mtm: MainThreadMarker,
        cible: Option<Retained<AnyObject>>,
        action: Option<Sel>,
        de: &AnyObject,
    ) {
        let envoye = unsafe {
            NSApplication::sharedApplication(mtm).sendAction_to_from(
                action.expect("le contrôle a une action"),
                cible.as_deref(),
                Some(de),
            )
        };
        assert!(envoye, "l'action n'a trouvé personne");
    }

    fn avec_etat<R>(id: &str, f: impl FnOnce(&Fenetre) -> R) -> R {
        FENETRES.with(|f2| f(&f2.borrow()[&ViewportId::from_hash_of(id)]))
    }

    fn barre_d_essai(outil: usize) -> Barre {
        Barre {
            debut: vec![Element::Groupe(Groupe::new(
                "fichier",
                Genre::Actions,
                vec![
                    Article::new(Icone::Ouvrir, "Ouvrir"),
                    Article::new(Icone::Glisser, "Glisser").glissable(),
                    Article::new(Icone::Exporter, "Exporter"),
                ],
            ))],
            centre: vec![Element::Groupe(Groupe::new(
                "outils",
                Genre::Exclusif,
                [Icone::Selection, Icone::Fleche, Icone::Rectangle]
                    .into_iter()
                    .enumerate()
                    .map(|(i, icone)| Article::new(icone, format!("{icone:?}")).actif(i == outil))
                    .collect(),
            ))],
            fin: vec![
                Element::Recherche {
                    cle: "recherche",
                    texte: String::new(),
                    invite: "Chercher".into(),
                    focaliser: false,
                },
                Element::Principal {
                    cle: "copier",
                    icone: Icone::Copier,
                    texte: "Copier".into(),
                    detail: "Copier l'image".into(),
                    raccourci: None,
                    permis: true,
                    confirmation: None,
                },
            ],
        }
    }

    /// Le bouton de glisser n'est pas dans la barre d'AppKit : le bouton qui le suit doit
    /// garder son rang dans la description, sans quoi « Exporter » ferait autre chose.
    fn un_bouton_cache_ne_decale_pas_les_indices(mtm: MainThreadMarker) {
        let (ctx, f) = (egui::Context::default(), fenetre(mtm, "Essai indices"));
        let barre = barre_d_essai(0);
        // Sans fenêtre de macOS à ce titre, rien n'est réalisé : l'appelant dessinera.
        assert!(
            passe(&ctx, "absente", "Aucune fenêtre", |c| super::barre(
                c, &barre
            ))
            .is_none(),
            "une barre réalisée sans fenêtre"
        );
        passe(&ctx, "indices", "Essai indices", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        assert!(
            f.toolbar().is_some(),
            "la fenêtre n'a pas de barre d'outils"
        );
        let exporter = avec_etat("indices", |etat| {
            match &etat.barre.as_ref().expect("barre native").elements[0].natif {
                ElementNatif::Boutons(boutons) => {
                    assert_eq!(boutons.len(), 2, "le bouton de glisser est dans la barre");
                    boutons[1].clone()
                }
                _ => panic!("le groupe d'actions n'est pas une capsule de boutons"),
            }
        });
        cliquer(mtm, exporter.target(), exporter.action(), &exporter);
        let recus = passe(&ctx, "indices", "Essai indices", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        assert_eq!(
            recus,
            vec![Evenement::Clic {
                cle: "fichier",
                index: 2
            }]
        );
        // Le champ de recherche rend son texte.
        let champ = avec_etat("indices", |etat| {
            match &etat.barre.as_ref().unwrap().elements[2].natif {
                ElementNatif::Recherche(r) => r.searchField(),
                _ => panic!("la recherche n'est pas un champ de recherche"),
            }
        });
        champ.setStringValue(&ns("mire"));
        cliquer(mtm, champ.target(), champ.action(), &champ);
        let recus = passe(&ctx, "indices", "Essai indices", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        assert_eq!(
            recus,
            vec![Evenement::Texte {
                cle: "recherche",
                texte: "mire".into()
            }]
        );
        f.close();
    }

    /// Un contrôle d'AppKit change dès qu'on le clique. Si l'application refuse le
    /// changement, la description ne bouge pas — le contrôle doit pourtant revenir sur elle.
    fn un_clic_refuse_ne_laisse_pas_le_controle_change(mtm: MainThreadMarker) {
        let (ctx, f) = (egui::Context::default(), fenetre(mtm, "Essai refus"));
        let barre = barre_d_essai(0);
        passe(&ctx, "refus", "Essai refus", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        let outils = avec_etat("refus", |etat| {
            match &etat.barre.as_ref().unwrap().elements[1].natif {
                ElementNatif::Choix(choix, _) => choix.clone(),
                _ => panic!("les outils ne sont pas un groupe à choix"),
            }
        });
        assert_eq!(outils.selectedIndex(), 0);
        outils.setSelectedIndex(2);
        cliquer(mtm, outils.target(), outils.action(), &outils);
        let recus = passe(&ctx, "refus", "Essai refus", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        assert_eq!(
            recus,
            vec![Evenement::Clic {
                cle: "outils",
                index: 2
            }]
        );
        // L'application a refusé : même description à la passe suivante.
        passe(&ctx, "refus", "Essai refus", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        assert_eq!(
            outils.selectedIndex(),
            0,
            "le contrôle garde un choix que l'application a refusé"
        );
        // Accepté, il suit.
        let suivante = barre_d_essai(1);
        passe(&ctx, "refus", "Essai refus", |c| {
            super::barre(c, &suivante).expect("fenêtre trouvée")
        });
        assert_eq!(outils.selectedIndex(), 1);
        f.close();
    }

    /// Une barre d'éditeur en petit (ADR 0041) : les outils, le menu de la couleur, celui du
    /// style — avec le compteur du numéro, s'il le faut —, et Copier au bout.
    fn barre_a_menus(style: bool, compteur: bool, couleur: usize) -> Barre {
        let rouge = Color32::from_rgb(220, 40, 40);
        let bleu = Color32::from_rgb(20, 120, 250);
        let mut debut = vec![
            Element::Groupe(Groupe::new(
                "outils",
                Genre::Exclusif,
                [Icone::Selection, Icone::Fleche, Icone::Rectangle]
                    .into_iter()
                    .enumerate()
                    .map(|(i, icone)| Article::new(icone, format!("{icone:?}")).actif(i == 1))
                    .collect(),
            )),
            Element::Menu(Menu {
                cle: "menu-couleur",
                nom: "Couleur".into(),
                apercu: Apercu::Couleurs(vec![[rouge, bleu][couleur]]),
                sections: vec![Section::sans_titre(Reglage::Couleurs {
                    cle: "couleur",
                    couleurs: vec![("Rouge".into(), vec![rouge]), ("Bleu".into(), vec![bleu])],
                    choisie: Some(couleur),
                })],
            }),
        ];
        if style {
            let mut sections = vec![Section::new(
                "Flèche",
                Reglage::Groupe(Groupe::new(
                    "fleche",
                    Genre::Bascules,
                    vec![
                        Article::new(Icone::FlecheCourbe, "Courbe").actif(true),
                        Article::new(Icone::DoublePointe, "Double"),
                    ],
                )),
            )];
            if compteur {
                sections.push(Section::sans_titre(Reglage::Compteur {
                    cle: "numero",
                    etiquette: "Suivant".into(),
                    valeur: 3,
                    aide: "Le numéro de la prochaine étape".into(),
                }));
            }
            debut.push(Element::Menu(Menu {
                cle: "menu-style",
                nom: "Style".into(),
                apercu: Apercu::Icone(Icone::FlecheCourbe),
                sections,
            }));
        }
        Barre {
            debut,
            centre: Vec::new(),
            fin: vec![Element::Principal {
                cle: "copier",
                icone: Icone::Copier,
                texte: "Copier".into(),
                detail: "Copier l'image".into(),
                raccourci: None,
                permis: true,
                confirmation: None,
            }],
        }
    }

    /// Les identifiants des articles de la barre de la fenêtre, dans l'ordre.
    fn identifiants(f: &NSWindow) -> Vec<String> {
        f.toolbar()
            .expect("la fenêtre a une barre")
            .items()
            .iter()
            .map(|a| a.itemIdentifier().to_string())
            .collect()
    }

    /// Un menu de la barre (ADR 0041) rend le clic de ses articles sous la clé de leur
    /// section, coche ce que la description choisit, et pose son compteur à côté de lui. Quand
    /// les menus changent — à chaque changement d'outil —, seuls leurs articles sont retirés
    /// et posés : les outils restent le même contrôle, et les étiquettes ne s'empilent pas.
    fn les_menus_rendent_leurs_clics_et_changent_sans_refaire_la_barre(mtm: MainThreadMarker) {
        let (ctx, f) = (egui::Context::default(), fenetre(mtm, "Essai menus"));
        let realiser = |barre: &Barre| {
            passe(&ctx, "menus", "Essai menus", |c| {
                super::barre(c, barre).expect("fenêtre trouvée")
            })
        };
        realiser(&barre_a_menus(true, true, 0));
        let souple = unsafe { NSToolbarFlexibleSpaceItemIdentifier }.to_string();
        assert_eq!(
            identifiants(&f),
            [
                "capture-craft.outils",
                "capture-craft.menu-couleur",
                "capture-craft.menu-style",
                "capture-craft.numero",
                souple.as_str(),
                "capture-craft.copier",
            ]
        );
        let (outils, couleurs, style, pas) = avec_etat("menus", |etat| {
            let elements = &etat.barre.as_ref().unwrap().elements;
            let outils = elements[0].articles[0].1.clone();
            let couleurs = match &elements[1].natif {
                ElementNatif::Menu { sections, .. } => sections[0].clone(),
                _ => panic!("la couleur n'est pas un menu"),
            };
            let (style, pas) = match &elements[2].natif {
                ElementNatif::Menu {
                    sections,
                    compteurs,
                    ..
                } => (sections[0].clone(), compteurs[0].pas.clone()),
                _ => panic!("le style n'est pas un menu"),
            };
            (outils, couleurs, style, pas)
        });
        // Les choix d'une section sont une palette — une rangée de leurs images —, pas une
        // liste de noms ; et chaque section a la sienne.
        let palette = |articles: &[Retained<NSMenuItem>]| {
            // SAFETY : le menu d'un article, qu'on ne fait que lire.
            let menu = unsafe { articles[0].menu() }.expect("l'article est dans un menu");
            assert_eq!(
                menu.presentationStyle(),
                NSMenuPresentationStyle::Palette,
                "les choix sont une liste de noms"
            );
            menu
        };
        assert!(!std::ptr::eq(&*palette(&couleurs), &*palette(&style)));
        // Ce que la description choisit est coché, et rien d'autre.
        let etats = |articles: &[Retained<NSMenuItem>]| -> Vec<isize> {
            articles.iter().map(|a| a.state()).collect()
        };
        assert_eq!(
            etats(&couleurs),
            [NSControlStateValueOn, NSControlStateValueOff]
        );
        assert_eq!(
            etats(&style),
            [NSControlStateValueOn, NSControlStateValueOff]
        );
        // Les clics reviennent sous la clé de leur section.
        let double = &style[1];
        cliquer(mtm, double.target(), double.action(), double);
        let bleu = &couleurs[1];
        cliquer(mtm, bleu.target(), bleu.action(), bleu);
        pas.setIntegerValue(4);
        let controle: &NSControl = &pas;
        cliquer(mtm, controle.target(), controle.action(), &pas);
        let recus = realiser(&barre_a_menus(true, true, 0));
        assert_eq!(
            recus,
            vec![
                Evenement::Clic {
                    cle: "fleche",
                    index: 1
                },
                Evenement::Clic {
                    cle: "couleur",
                    index: 1
                },
                Evenement::Valeur {
                    cle: "numero",
                    valeur: 4
                },
            ]
        );
        // La passe suivante remet les contrôles sur la description : le nombre refusé s'en va,
        // la couleur acceptée se coche.
        realiser(&barre_a_menus(true, true, 1));
        assert_eq!(pas.integerValue(), 3, "le compteur garde un nombre refusé");
        assert_eq!(
            etats(&couleurs),
            [NSControlStateValueOff, NSControlStateValueOn]
        );

        // Les menus changent : la barre garde ses outils, et ses étiquettes.
        let liees = || avec_etat("menus", |etat| etat.cible.ivars().liaisons.borrow().len());
        let avant = liees();
        for (style, compteur) in [(true, false), (false, false), (true, true)] {
            realiser(&barre_a_menus(style, compteur, 1));
        }
        assert_eq!(liees(), avant, "les étiquettes s'empilent");
        realiser(&barre_a_menus(false, false, 1));
        assert_eq!(
            identifiants(&f),
            [
                "capture-craft.outils",
                "capture-craft.menu-couleur",
                souple.as_str(),
                "capture-craft.copier",
            ]
        );
        let outils_apres = avec_etat("menus", |etat| {
            etat.barre.as_ref().unwrap().elements[0].articles[0]
                .1
                .clone()
        });
        assert!(
            std::ptr::eq(&*outils, &*outils_apres),
            "la barre a été refaite : les outils ne sont plus le même contrôle"
        );
        assert!(
            f.toolbar()
                .unwrap()
                .items()
                .iter()
                .any(|a| std::ptr::eq(&*a, &*outils))
        );
        // Un menu remplacé par un menu de même clé — le style perd son compteur — est celui
        // que la barre montre, pas l'ancien du même identifiant, et il rend ses clics.
        realiser(&barre_a_menus(true, true, 1));
        realiser(&barre_a_menus(true, false, 1));
        let (style, bouton) = avec_etat("menus", |etat| {
            match &etat.barre.as_ref().unwrap().elements[2].natif {
                ElementNatif::Menu {
                    sections, bouton, ..
                } => (sections[0].clone(), bouton.clone()),
                _ => panic!("le style n'est pas un menu"),
            }
        });
        let montre = f.toolbar().unwrap().items().objectAtIndex(2);
        assert!(
            std::ptr::eq(&*montre, &**bouton),
            "la barre montre un autre menu que celui réalisé"
        );
        cliquer(mtm, style[0].target(), style[0].action(), &style[0]);
        assert_eq!(
            realiser(&barre_a_menus(true, false, 1)),
            vec![Evenement::Clic {
                cle: "fleche",
                index: 0
            }]
        );
        f.close();
    }

    /// Une fenêtre fermée puis rouverte porte le même titre que l'ancienne, qui peut vivre
    /// encore. Le chrome doit aller sur la nouvelle, et y rester.
    fn une_fenetre_refaite_sous_le_meme_titre_est_suivie(mtm: MainThreadMarker) {
        let ctx = egui::Context::default();
        let barre = barre_d_essai(0);
        let ancienne = fenetre(mtm, "Essai refaite");
        passe(&ctx, "refaite", "Essai refaite", |c| {
            super::barre(c, &barre).expect("fenêtre trouvée")
        });
        ancienne.close();
        let nouvelle = fenetre(mtm, "Essai refaite");
        let suivie = || {
            avec_etat("refaite", |etat| {
                etat.fenetre
                    .load()
                    .is_some_and(|f| std::ptr::eq(&*f, &*nouvelle))
            })
        };
        for passe_n in 0..3 {
            passe(&ctx, "refaite", "Essai refaite", |c| {
                super::barre(c, &barre).expect("fenêtre trouvée")
            });
            assert!(
                suivie(),
                "passe {passe_n} : le chrome n'est pas sur la nouvelle fenêtre"
            );
        }
        assert!(nouvelle.toolbar().is_some());
        nouvelle.close();
        drop(ancienne);
    }

    fn le_panneau_se_pose_et_se_retire(mtm: MainThreadMarker) {
        let (ctx, f) = (egui::Context::default(), fenetre(mtm, "Essai panneau"));
        let contenu = f.contentView().unwrap();
        let avant = contenu.subviews().count();
        let panneau = Panneau {
            titre: "Capture-Craft".into(),
            sous_titre: "Capturer.".into(),
            lignes: vec![Ligne {
                icone: Icone::Alerte,
                texte: "Le raccourci n'a pas pu être enregistré.".into(),
                alerte: true,
                bouton: Some(("reessayer", "Réessayer".into())),
            }],
            boutons: vec![BoutonDePanneau {
                cle: "capturer",
                texte: "Capturer une zone".into(),
                icone: Some(Icone::Viseur),
                principal: true,
                raccourci: None,
            }],
            note: "Fermer cette fenêtre quitte Capture-Craft.".into(),
            pied: "Capture : écran".into(),
            reglages: Some(("reglages", "Réglages".into())),
        };
        passe(&ctx, "panneau", "Essai panneau", |c| {
            super::panneau(c, Some(&panneau)).expect("fenêtre trouvée")
        });
        assert_eq!(contenu.subviews().count(), avant + 1);
        // La même description, de passe en passe : rien ne se refait.
        passe(&ctx, "panneau", "Essai panneau", |c| {
            super::panneau(c, Some(&panneau)).expect("fenêtre trouvée")
        });
        assert_eq!(contenu.subviews().count(), avant + 1);
        passe(&ctx, "panneau", "Essai panneau", |c| {
            super::panneau(c, None).expect("fenêtre trouvée")
        });
        assert_eq!(contenu.subviews().count(), avant);
        f.close();

        // L'accueil à sa taille réelle, chargé de tout ce qu'il peut dire : rien ne doit se
        // chevaucher, quitte à agrandir la fenêtre.
        let (ctx, f) = (
            egui::Context::default(),
            fenetre(mtm, "Essai accueil chargé"),
        );
        f.setContentSize(NSSize::new(520.0, 356.0));
        let longue = |debut: &str| {
            format!(
                "{debut} : /Users/quelqu-un/Pictures/Capture-Craft, un chemin assez long pour \
                 tenir sur plusieurs lignes, comme une erreur du système bien bavarde."
            )
        };
        let mut charge = panneau.clone();
        charge.lignes = (0..5)
            .map(|n| Ligne {
                icone: Icone::Alerte,
                texte: longue(&format!("Ligne {n}")),
                alerte: true,
                bouton: (n == 0).then(|| ("reessayer", "Réessayer".to_owned())),
            })
            .collect();
        passe(&ctx, "accueil-charge", "Essai accueil chargé", |c| {
            super::panneau(c, Some(&charge)).expect("fenêtre trouvée")
        });
        let conteneur = avec_etat("accueil-charge", |etat| {
            etat.panneau.as_ref().unwrap().conteneur.clone()
        });
        conteneur.layoutSubtreeIfNeeded();
        let vues = conteneur.subviews();
        // Le haut est la première vue posée ; le pied, la deuxième.
        let (haut, pied) = (vues.objectAtIndex(0).frame(), vues.objectAtIndex(1).frame());
        // AppKit compte les y depuis le bas.
        let bas_du_haut = haut.origin.y;
        let haut_du_pied = pied.origin.y + pied.size.height;
        assert!(
            bas_du_haut >= haut_du_pied + 13.5,
            "le haut de l'accueil chevauche son pied : {haut:?} sur {pied:?}"
        );
        assert!(
            f.contentView().unwrap().bounds().size.height > 356.0,
            "la fenêtre n'a pas grandi"
        );
        assert!(haut.origin.y + haut.size.height <= conteneur.bounds().size.height);
        f.close();
    }
}
