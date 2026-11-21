//! La réalisation en AppKit (ADR 0024). Tout ici vit sur le fil principal, celui d'egui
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
    NSCellImagePosition, NSColor, NSDeviceRGBColorSpace, NSFont, NSFontWeightRegular,
    NSFontWeightSemibold, NSImage, NSImageView, NSLayoutAttribute, NSModalResponse, NSSearchField,
    NSSearchToolbarItem, NSSegmentSwitchTracking, NSSegmentedControl, NSStackView, NSStepper,
    NSTextField, NSTitlebarAccessoryViewController, NSToolbar, NSToolbarDelegate,
    NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem, NSToolbarItemGroup,
    NSToolbarItemGroupControlRepresentation, NSToolbarItemGroupSelectionMode, NSToolbarItemStyle,
    NSUserInterfaceLayoutOrientation, NSView, NSWindow, NSWindowToolbarStyle,
};
use objc2_foundation::{NSArray, NSEdgeInsets, NSPoint, NSRect, NSSet, NSSize, NSString, NSURL};

use crate::chrome::{
    Article, Barre, BoutonDePanneau, Element, Evenement, Genre, Ligne, Panneau, Rangee, Reglage,
    symbole,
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
    rangee: Option<RangeeNative>,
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
            rangee: None,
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
        if let Some(rangee) = &mut etat.rangee {
            rangee.resynchroniser = true;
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
    _barre: Retained<NSToolbar>,
    _delegue: Retained<Delegue>,
    /// Les éléments, dans l'ordre de la description : début, centre, bout.
    elements: Vec<ElementNatif>,
    /// L'image en vigueur de chaque action principale : la sienne, ou la coche.
    coches: HashMap<&'static str, bool>,
    /// Les étiquettes de ses contrôles, la première et la dernière.
    etiquettes: (isize, isize),
    /// Un clic est venu : remettre les contrôles sur la description.
    resynchroniser: bool,
}

enum ElementNatif {
    /// Un bouton seul.
    Bouton(Retained<NSToolbarItem>),
    /// Des boutons dans une capsule.
    Boutons(Vec<Retained<NSToolbarItem>>),
    /// Un groupe à choix, en contrôle segmenté.
    Choix(Retained<NSToolbarItemGroup>, isize),
    Recherche(Retained<NSSearchToolbarItem>),
}

struct EtatDuDelegue {
    ordre: Vec<Retained<NSString>>,
    centre: Vec<Retained<NSString>>,
    articles: Vec<(Retained<NSString>, Retained<NSToolbarItem>)>,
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
                .iter()
                .find(|(id, _)| id.isEqualToString(identifiant))
                .map(|(_, article)| article.clone())
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn identifiants_par_defaut(&self, _barre: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_retained_slice(&self.ivars().ordre)
        }

        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn identifiants_permis(&self, _barre: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_retained_slice(&self.ivars().ordre)
        }
    }
);

impl Delegue {
    fn new(mtm: MainThreadMarker, etat: EtatDuDelegue) -> Retained<Delegue> {
        let this = Self::alloc(mtm).set_ivars(etat);
        unsafe { msg_send![super(this), init] }
    }
}

/// La forme d'une barre : ce qui, s'il change, la fait refaire plutôt que mettre à jour.
fn forme_de_barre(barre: &Barre) -> Vec<String> {
    [&barre.debut, &barre.centre, &barre.fin]
        .iter()
        .enumerate()
        .flat_map(|(n, elements)| {
            elements.iter().map(move |e| match e {
                Element::Groupe(g) => format!(
                    "{n}:{}:{:?}:{:?}",
                    g.cle,
                    g.genre,
                    g.articles.iter().map(|a| a.icone).collect::<Vec<_>>()
                ),
                Element::Principal { cle, .. } => format!("{n}:{cle}:principal"),
                Element::Recherche { cle, .. } => format!("{n}:{cle}:recherche"),
            })
        })
        .collect()
}

/// Réalise la barre d'outils de la fenêtre, et rend les clics reçus — rien si la fenêtre
/// de macOS est introuvable : l'appelant dessine alors la barre avec egui.
pub fn barre(ctx: &egui::Context, barre: &Barre) -> Option<Vec<Evenement>> {
    avec_fenetre(ctx, |mtm, fenetre, etat| {
        let refaire = etat
            .barre
            .as_ref()
            .is_none_or(|b| forme_de_barre(&b.description) != forme_de_barre(barre));
        if refaire {
            if let Some(ancienne) = etat.barre.take() {
                etat.delier(ancienne.etiquettes);
            }
            let native = construire_la_barre(mtm, fenetre, etat, barre);
            etat.barre = Some(native);
        } else if let Some(native) = &mut etat.barre
            && (native.description != *barre || native.resynchroniser)
        {
            mettre_a_jour_la_barre(native, barre, &etat.cible);
            native.description = barre.clone();
            native.resynchroniser = false;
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
    let premiere = etat.etiquette + 1;
    let mut ordre = Vec::new();
    let mut centre = Vec::new();
    let mut articles = Vec::new();
    let mut elements = Vec::new();
    let sections = [
        (&barre.debut, false),
        (&barre.centre, true),
        (&barre.fin, false),
    ];
    for (n, (section, centree)) in sections.into_iter().enumerate() {
        // Un espace souple entre les sections : le centre se centre, le bout va au bout.
        if n > 0 && (!section.is_empty() || n == 2) {
            ordre.push(NSString::from_str(
                &unsafe { NSToolbarFlexibleSpaceItemIdentifier }.to_string(),
            ));
        }
        for element in section.iter() {
            let identifiant = ns(&format!("capture-craft.{}", cle_de(element)));
            let (article, natif) = element_natif(mtm, etat, &cible, &identifiant, element);
            ordre.push(identifiant.clone());
            if centree {
                centre.push(identifiant.clone());
            }
            articles.push((identifiant, article));
            elements.push(natif);
        }
    }
    let delegue = Delegue::new(
        mtm,
        EtatDuDelegue {
            ordre,
            centre: centre.clone(),
            articles,
        },
    );
    let identifiant = format!("capture-craft.barre.{}", fenetre.title());
    let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), &ns(&identifiant));
    toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegue)));
    toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
    toolbar.setAllowsUserCustomization(false);
    toolbar.setAutosavesConfiguration(false);
    toolbar.setCenteredItemIdentifiers(&NSSet::from_retained_slice(&delegue.ivars().centre));
    fenetre.setToolbar(Some(&toolbar));
    fenetre.setToolbarStyle(NSWindowToolbarStyle::Unified);
    let mut native = BarreNative {
        description: barre.clone(),
        _barre: toolbar,
        _delegue: delegue,
        elements,
        coches: HashMap::new(),
        etiquettes: (premiere, etat.etiquette),
        resynchroniser: false,
    };
    mettre_a_jour_la_barre(&mut native, barre, &cible);
    native
}

fn cle_de(element: &Element) -> &'static str {
    match element {
        Element::Groupe(g) => g.cle,
        Element::Principal { cle, .. } | Element::Recherche { cle, .. } => cle,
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
    identifiant: &NSString,
    element: &Element,
) -> (Retained<NSToolbarItem>, ElementNatif) {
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
                let seul = bouton_de_barre(mtm, identifiant, montres[0].1, cible, etiquette);
                return (seul.clone(), ElementNatif::Bouton(seul));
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
            let article: Retained<NSToolbarItem> = Retained::into_super(capsule.clone());
            (article, ElementNatif::Boutons(boutons))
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
            (article, ElementNatif::Choix(choix, etiquette))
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
            (bouton.clone(), ElementNatif::Bouton(bouton))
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
            (article, ElementNatif::Recherche(recherche))
        }
    }
}

/// Porte sur les contrôles ce qui a changé : permis, choisi, nom, texte.
fn mettre_a_jour_la_barre(native: &mut BarreNative, barre: &Barre, cible: &Cible) {
    let elements = barre.debut.iter().chain(&barre.centre).chain(&barre.fin);
    for (element, natif) in elements.zip(&native.elements) {
        match (element, natif) {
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
            _ => {}
        }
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
    for (element, natif) in elements.zip(&native.elements) {
        let (
            Element::Principal {
                cle,
                icone,
                texte,
                confirmation: Some(confirmation),
                ..
            },
            ElementNatif::Bouton(bouton),
        ) = (element, natif)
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

// --- La barre des réglages --------------------------------------------------------------------

/// La barre des réglages : un accessoire de la barre de titre, sous la barre d'outils.
struct RangeeNative {
    description: Rangee,
    _accessoire: Retained<NSTitlebarAccessoryViewController>,
    controles: Vec<ControleNatif>,
    etiquettes: (isize, isize),
    resynchroniser: bool,
}

enum ControleNatif {
    Etiquette(Retained<NSTextField>),
    Segments(Retained<NSSegmentedControl>, isize),
    Compteur(
        Retained<NSStepper>,
        Retained<NSTextField>,
        Retained<NSTextField>,
    ),
}

/// La hauteur de la barre des réglages, en points.
const HAUTEUR_DE_LA_RANGEE: f64 = 40.0;

/// La forme d'une rangée : ce qui, s'il change, la fait refaire.
fn forme_de_rangee(rangee: &Rangee) -> Vec<String> {
    rangee
        .debut
        .iter()
        .map(|r| (0, r))
        .chain(rangee.fin.iter().map(|r| (1, r)))
        .map(|(n, r)| match r {
            Reglage::Etiquette { .. } => format!("{n}:etiquette"),
            Reglage::Groupe(g) => format!(
                "{n}:{}:{:?}:{:?}",
                g.cle,
                g.genre,
                g.articles.iter().map(|a| a.icone).collect::<Vec<_>>()
            ),
            Reglage::Couleurs { cle, couleurs, .. } => format!("{n}:{cle}:{couleurs:?}"),
            Reglage::Compteur { cle, .. } => format!("{n}:{cle}:compteur"),
        })
        .collect()
}

/// Réalise la barre des réglages de la fenêtre, et rend les clics reçus — rien si la
/// fenêtre de macOS est introuvable.
pub fn rangee(ctx: &egui::Context, rangee: &Rangee) -> Option<Vec<Evenement>> {
    avec_fenetre(ctx, |mtm, fenetre, etat| {
        let refaire = etat
            .rangee
            .as_ref()
            .is_none_or(|r| forme_de_rangee(&r.description) != forme_de_rangee(rangee));
        if refaire {
            let ancienne = etat.rangee.take();
            if let Some(ancienne) = &ancienne {
                etat.delier(ancienne.etiquettes);
            }
            let accessoire = ancienne.map(|r| r._accessoire);
            let native = construire_la_rangee(mtm, fenetre, etat, rangee, accessoire);
            etat.rangee = Some(native);
        } else if let Some(native) = &mut etat.rangee
            && (native.description != *rangee || native.resynchroniser)
        {
            mettre_a_jour_la_rangee(native, rangee, &etat.cible);
            native.description = rangee.clone();
            native.resynchroniser = false;
        }
        recus(etat)
    })
}

fn construire_la_rangee(
    mtm: MainThreadMarker,
    fenetre: &NSWindow,
    etat: &mut Fenetre,
    rangee: &Rangee,
    accessoire: Option<Retained<NSTitlebarAccessoryViewController>>,
) -> RangeeNative {
    let cible = etat.cible.clone();
    let premiere = etat.etiquette + 1;
    let conteneur = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(800.0, HAUTEUR_DE_LA_RANGEE),
        ),
    );
    let mut controles = Vec::new();
    let pile = |vues: &[Retained<NSView>]| {
        let pile = NSStackView::stackViewWithViews(&NSArray::from_retained_slice(vues), mtm);
        pile.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
        pile.setAlignment(NSLayoutAttribute::CenterY);
        pile.setSpacing(8.0);
        pile.setTranslatesAutoresizingMaskIntoConstraints(false);
        pile
    };
    let mut vues_du_debut = Vec::new();
    for reglage in &rangee.debut {
        vues_du_debut.extend(reglage_natif(mtm, etat, &cible, reglage, &mut controles));
    }
    let mut vues_du_bout = Vec::new();
    for reglage in &rangee.fin {
        vues_du_bout.extend(reglage_natif(mtm, etat, &cible, reglage, &mut controles));
    }
    let debut = pile(&vues_du_debut);
    // Un peu plus d'air entre deux groupes qu'entre une étiquette et sa valeur.
    for vue in vues_du_debut.iter() {
        if vue.downcast_ref::<NSSegmentedControl>().is_some() {
            debut.setCustomSpacing_afterView(16.0, vue);
        }
    }
    if let Some(premiere) = vues_du_debut.first() {
        debut.setCustomSpacing_afterView(16.0, premiere);
    }
    let bout = pile(&vues_du_bout);
    conteneur.addSubview(&debut);
    conteneur.addSubview(&bout);
    for contrainte in [
        debut
            .leadingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.leadingAnchor(), 14.0),
        debut
            .centerYAnchor()
            .constraintEqualToAnchor(&conteneur.centerYAnchor()),
        bout.trailingAnchor()
            .constraintEqualToAnchor_constant(&conteneur.trailingAnchor(), -14.0),
        bout.centerYAnchor()
            .constraintEqualToAnchor(&conteneur.centerYAnchor()),
    ] {
        contrainte.setActive(true);
    }
    let accessoire = match accessoire {
        Some(a) => {
            a.setView(&conteneur);
            a
        }
        None => {
            let a = NSTitlebarAccessoryViewController::new(mtm);
            a.setLayoutAttribute(NSLayoutAttribute::Bottom);
            a.setView(&conteneur);
            fenetre.addTitlebarAccessoryViewController(&a);
            a
        }
    };
    RangeeNative {
        description: rangee.clone(),
        _accessoire: accessoire,
        controles,
        etiquettes: (premiere, etat.etiquette),
        resynchroniser: false,
    }
}

fn reglage_natif(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    reglage: &Reglage,
    controles: &mut Vec<ControleNatif>,
) -> Vec<Retained<NSView>> {
    match reglage {
        Reglage::Etiquette { texte, touche } => {
            let etiquette = NSTextField::labelWithString(&ns(texte), mtm);
            etiquette.setFont(Some(&NSFont::systemFontOfSize_weight(13.0, unsafe {
                NSFontWeightSemibold
            })));
            if let Some(touche) = touche {
                etiquette.setToolTip(Some(&ns(&(crate::langue::tr().commun.touche)(touche))));
            }
            controles.push(ControleNatif::Etiquette(etiquette.clone()));
            vec![Retained::into_super(Retained::into_super(etiquette))]
        }
        Reglage::Groupe(groupe) => {
            let images: Vec<Retained<NSImage>> = groupe
                .articles
                .iter()
                .map(|a| image(a.icone, &a.nom))
                .collect();
            let segments = segments(
                mtm,
                etat,
                cible,
                groupe.cle,
                groupe.genre,
                &images,
                &groupe.articles,
            );
            for (i, a) in groupe.articles.iter().enumerate() {
                segments.setToolTip_forSegment(Some(&bulle(a)), i as isize);
            }
            let etiquette = segments.tag();
            controles.push(ControleNatif::Segments(segments.clone(), etiquette));
            vec![Retained::into_super(Retained::into_super(segments))]
        }
        Reglage::Couleurs {
            cle,
            couleurs,
            choisie,
        } => {
            let images: Vec<Retained<NSImage>> =
                couleurs.iter().map(|(_, c)| pastille(c)).collect();
            let articles: Vec<Article> = couleurs
                .iter()
                .enumerate()
                .map(|(i, (nom, _))| {
                    Article::new(Icone::Image, nom.clone()).actif(*choisie == Some(i))
                })
                .collect();
            let segments = segments(mtm, etat, cible, cle, Genre::Exclusif, &images, &articles);
            for (i, (nom, _)) in couleurs.iter().enumerate() {
                segments.setToolTip_forSegment(Some(&ns(nom)), i as isize);
            }
            let etiquette = segments.tag();
            controles.push(ControleNatif::Segments(segments.clone(), etiquette));
            vec![Retained::into_super(Retained::into_super(segments))]
        }
        Reglage::Compteur {
            cle,
            etiquette,
            valeur,
            aide,
        } => {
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
            pas.setIntegerValue(*valeur as isize);
            pas.setToolTip(Some(&ns(aide)));
            let liaison = etat.lier(Liaison::Compteur { cle });
            marquer(cible, &pas, liaison);
            unsafe {
                pas.setTarget(Some(objet(cible)));
                pas.setAction(Some(agir()));
            }
            controles.push(ControleNatif::Compteur(
                pas.clone(),
                nom.clone(),
                chiffre.clone(),
            ));
            vec![
                Retained::into_super(Retained::into_super(nom)),
                Retained::into_super(Retained::into_super(chiffre)),
                Retained::into_super(Retained::into_super(pas)),
            ]
        }
    }
}

/// Un contrôle segmenté, lié à `cle`.
fn segments(
    mtm: MainThreadMarker,
    etat: &mut Fenetre,
    cible: &Cible,
    cle: &'static str,
    genre: Genre,
    images: &[Retained<NSImage>],
    articles: &[Article],
) -> Retained<NSSegmentedControl> {
    let mode = match genre {
        Genre::Actions => NSSegmentSwitchTracking::Momentary,
        Genre::Exclusif => NSSegmentSwitchTracking::SelectOne,
        Genre::Bascules => NSSegmentSwitchTracking::SelectAny,
    };
    let segments = unsafe {
        NSSegmentedControl::segmentedControlWithImages_trackingMode_target_action(
            &NSArray::from_retained_slice(images),
            mode,
            Some(objet(cible)),
            Some(agir()),
            mtm,
        )
    };
    let etiquette = etat.lier(Liaison::Segments {
        cle,
        genre,
        actifs: articles.iter().map(|a| a.actif).collect(),
    });
    marquer(cible, &segments, etiquette);
    etat_des_segments(&segments, genre, articles);
    segments
}

fn etat_des_segments(segments: &NSSegmentedControl, genre: Genre, articles: &[Article]) {
    for (i, a) in articles.iter().enumerate() {
        segments.setEnabled_forSegment(a.permis, i as isize);
        if genre != Genre::Actions {
            segments.setSelected_forSegment(a.actif, i as isize);
        }
    }
    if genre == Genre::Exclusif && !articles.iter().any(|a| a.actif) {
        segments.setSelectedSegment(-1);
    }
}

fn mettre_a_jour_la_rangee(native: &mut RangeeNative, rangee: &Rangee, cible: &Cible) {
    let reglages = rangee.debut.iter().chain(&rangee.fin);
    for (reglage, controle) in reglages.zip(&native.controles) {
        match (reglage, controle) {
            (Reglage::Etiquette { texte, .. }, ControleNatif::Etiquette(etiquette)) => {
                etiquette.setStringValue(&ns(texte));
            }
            (Reglage::Groupe(groupe), ControleNatif::Segments(segments, etiquette)) => {
                etat_des_segments(segments, groupe.genre, &groupe.articles);
                for (i, a) in groupe.articles.iter().enumerate() {
                    segments.setToolTip_forSegment(Some(&bulle(a)), i as isize);
                }
                garder_les_actifs(cible, *etiquette, groupe.articles.iter().map(|a| a.actif));
            }
            (Reglage::Couleurs { choisie, .. }, ControleNatif::Segments(segments, _)) => {
                segments.setSelectedSegment(choisie.map_or(-1, |c| c as isize));
            }
            (
                Reglage::Compteur {
                    etiquette,
                    valeur,
                    aide,
                    ..
                },
                ControleNatif::Compteur(pas, nom, chiffre),
            ) => {
                pas.setIntegerValue(*valeur as isize);
                pas.setToolTip(Some(&ns(aide)));
                nom.setStringValue(&ns(etiquette));
                chiffre.setStringValue(&ns(&valeur.to_string()));
            }
            _ => {}
        }
    }
}

/// Ce que la cible croit choisi, pour reconnaître la bascule qu'on vient de cliquer.
fn garder_les_actifs(cible: &Cible, etiquette: isize, actifs: impl Iterator<Item = bool>) {
    if let Some(Liaison::Segments { actifs: gardes, .. }) =
        cible.ivars().liaisons.borrow_mut().get_mut(&etiquette)
    {
        *gardes = actifs.collect();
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
    use crate::chrome::Groupe;
    use objc2_app_kit::{
        NSApplicationActivationPolicy, NSBackingStoreType, NSControl, NSWindowStyleMask,
    };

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
        la_barre_des_reglages_rend_ses_clics_et_se_refait_sans_s_empiler(mtm);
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
            match &etat.barre.as_ref().expect("barre native").elements[0] {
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
            match &etat.barre.as_ref().unwrap().elements[2] {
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
            match &etat.barre.as_ref().unwrap().elements[1] {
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

    fn rangee_d_essai(avec_compteur: bool) -> Rangee {
        let mut debut = vec![
            Reglage::Etiquette {
                texte: "Cadre".into(),
                touche: Some("C".into()),
            },
            Reglage::Groupe(Groupe::new(
                "bascules",
                Genre::Bascules,
                vec![
                    Article::new(Icone::Coins, "Coins").actif(true),
                    Article::new(Icone::FondBlanc, "Fond blanc"),
                ],
            )),
        ];
        if avec_compteur {
            debut.push(Reglage::Compteur {
                cle: "numero",
                etiquette: "Prochain".into(),
                valeur: 3,
                aide: "Le numéro de la prochaine étape".into(),
            });
        }
        Rangee {
            debut,
            fin: Vec::new(),
        }
    }

    fn la_barre_des_reglages_rend_ses_clics_et_se_refait_sans_s_empiler(mtm: MainThreadMarker) {
        let (ctx, f) = (egui::Context::default(), fenetre(mtm, "Essai réglages"));
        let rangee = rangee_d_essai(true);
        passe(&ctx, "reglages", "Essai réglages", |c| {
            super::rangee(c, &rangee).expect("fenêtre trouvée")
        });
        assert_eq!(f.titlebarAccessoryViewControllers().count(), 1);
        let (bascules, pas) = avec_etat("reglages", |etat| {
            let controles = &etat.rangee.as_ref().unwrap().controles;
            let bascules = match &controles[1] {
                ControleNatif::Segments(s, _) => s.clone(),
                _ => panic!("les bascules ne sont pas un contrôle segmenté"),
            };
            let pas = match &controles[2] {
                ControleNatif::Compteur(pas, _, _) => pas.clone(),
                _ => panic!("le compteur n'a pas de pas"),
            };
            (bascules, pas)
        });
        // La deuxième bascule, cliquée : c'est elle qui est rendue, pas la première, déjà mise.
        bascules.setSelected_forSegment(true, 1);
        let controle: &NSControl = &bascules;
        cliquer(mtm, controle.target(), controle.action(), &bascules);
        let recus = passe(&ctx, "reglages", "Essai réglages", |c| {
            super::rangee(c, &rangee).expect("fenêtre trouvée")
        });
        assert_eq!(
            recus,
            vec![Evenement::Clic {
                cle: "bascules",
                index: 1
            }]
        );
        passe(&ctx, "reglages", "Essai réglages", |c| {
            super::rangee(c, &rangee).expect("fenêtre trouvée")
        });
        assert!(
            !bascules.isSelectedForSegment(1),
            "la bascule refusée reste mise"
        );
        assert!(bascules.isSelectedForSegment(0));
        pas.setIntegerValue(4);
        let controle: &NSControl = &pas;
        cliquer(mtm, controle.target(), controle.action(), &pas);
        let recus = passe(&ctx, "reglages", "Essai réglages", |c| {
            super::rangee(c, &rangee).expect("fenêtre trouvée")
        });
        assert_eq!(
            recus,
            vec![Evenement::Valeur {
                cle: "numero",
                valeur: 4
            }]
        );
        // Une autre forme : la barre se refait, dans le même accessoire, et les étiquettes
        // des contrôles défaits sont oubliées.
        let liees = |id| avec_etat(id, |etat| etat.cible.ivars().liaisons.borrow().len());
        let avant = liees("reglages");
        for avec in [false, true, false, true] {
            let autre = rangee_d_essai(avec);
            passe(&ctx, "reglages", "Essai réglages", |c| {
                super::rangee(c, &autre).expect("fenêtre trouvée")
            });
        }
        assert_eq!(f.titlebarAccessoryViewControllers().count(), 1);
        assert_eq!(liees("reglages"), avant, "les étiquettes s'empilent");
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
