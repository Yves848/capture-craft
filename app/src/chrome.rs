//! Le chrome des fenêtres, décrit une fois (ADR 0024) : la barre d'outils — et ses menus,
//! où l'éditeur range les réglages de l'outil (ADR 0041) —, le panneau de l'accueil. Chaque
//! fenêtre décrit le sien à chaque passe, en données ; egui le dessine sous Windows et GNOME
//! (l'allure de l'ADR 0021), et sous macOS ce sont les contrôles d'AppKit qui le réalisent
//! (`appkit.rs`). Les clics reviennent dans les deux cas en [`Evenement`], que la fenêtre
//! applique.
//!
//! La barre de l'éditeur fait exception : un panneau flottant de deux rangées ([`Controles`]), le
//! même sous les trois systèmes et sur l'écran figé, qu'egui dessine aussi sous macOS
//! (`flottant.rs`, ADR 0058, ADR 0065).
//!
//! Une clé (`&'static str`) nomme chaque groupe : la fenêtre la donne en décrivant, et la
//! retrouve dans l'événement. Une clé ne vit que dans sa fenêtre.

use eframe::egui::{self, Align, Color32, Id, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2};

use crate::apparence;
use crate::composants;
use crate::flottant;
use crate::icones::{self, Icone};
use crate::plateforme;

// --- La description -----------------------------------------------------------------------

/// Un bouton d'un groupe.
#[derive(Clone, Debug, PartialEq)]
pub struct Article {
    pub icone: Icone,
    /// Ce qu'il fait — sa bulle, et son nom pour l'accessibilité.
    pub nom: String,
    pub raccourci: Option<String>,
    /// Choisi : l'outil en main, le style en vigueur, une bascule enclenchée.
    pub actif: bool,
    pub permis: bool,
    /// On l'emporte d'un glissé vers une autre application. AppKit ne sait pas glisser
    /// depuis une barre d'outils : il ne le montre pas, et l'on glisse la capture elle-même.
    pub glissable: bool,
}

impl Article {
    pub fn new(icone: Icone, nom: impl Into<String>) -> Article {
        Article {
            icone,
            nom: nom.into(),
            raccourci: None,
            actif: false,
            permis: true,
            glissable: false,
        }
    }

    pub fn actif(mut self, actif: bool) -> Self {
        self.actif = actif;
        self
    }

    pub fn permis(mut self, permis: bool) -> Self {
        self.permis = permis;
        self
    }

    pub fn raccourci(mut self, raccourci: Option<String>) -> Self {
        self.raccourci = raccourci;
        self
    }

    pub fn glissable(mut self) -> Self {
        self.glissable = true;
        self
    }
}

/// Comment se comportent les boutons d'un groupe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    /// Chacun fait quelque chose : ouvrir, annuler.
    Actions,
    /// Un seul est choisi : l'outil, le style.
    Exclusif,
    /// Chacun s'enclenche seul : les coins arrondis, un bord déchiré.
    Bascules,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Groupe {
    pub cle: &'static str,
    pub genre: Genre,
    pub articles: Vec<Article>,
    /// Le nom du menu où il se replie quand la barre dessinée manque de place (ADR 0041) :
    /// les outils, dans une fenêtre étroite. La barre d'AppKit a son propre débordement.
    pub repli: Option<String>,
}

impl Groupe {
    pub fn new(cle: &'static str, genre: Genre, articles: Vec<Article>) -> Groupe {
        Groupe {
            cle,
            genre,
            articles,
            repli: None,
        }
    }

    pub fn repliable(mut self, nom: impl Into<String>) -> Self {
        self.repli = Some(nom.into());
        self
    }
}

/// Un élément de la barre d'outils.
#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Groupe(Groupe),
    /// L'action principale, pleine de l'accent : « Copier ».
    Principal {
        cle: &'static str,
        icone: Icone,
        texte: String,
        detail: String,
        raccourci: Option<String>,
        permis: bool,
        /// Le nom de la confirmation (`composants::cle`) : le bouton montre une coche quand
        /// elle vient d'être donnée.
        confirmation: Option<&'static str>,
    },
    /// Le champ de recherche.
    Recherche {
        cle: &'static str,
        texte: String,
        invite: String,
        /// Lui donner le clavier à cette passe (⌘F).
        focaliser: bool,
    },
    /// Un bouton qui déroule des réglages : la couleur, le style (ADR 0041).
    Menu(Menu),
}

/// Un menu de la barre d'outils (ADR 0041) : un bouton qui montre le réglage en vigueur, et
/// déroule ce qu'on peut choisir, section par section. Un choix revient sous la clé de sa
/// section, comme d'un groupe posé dans la barre : la fenêtre n'a pas à savoir d'où il vient.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    /// La clé du menu lui-même ; ses choix ont celle de leur section.
    pub cle: &'static str,
    /// Ce qu'il règle — sa bulle, et son nom pour l'accessibilité.
    pub nom: String,
    pub apercu: Apercu,
    pub sections: Vec<Section>,
}

/// Ce que montre le bouton d'un menu, avant son chevron.
#[derive(Clone, Debug, PartialEq)]
pub enum Apercu {
    /// L'icône du choix en vigueur.
    Icone(Icone),
    /// La couleur en vigueur : une pastille — d'un dégradé, si elle en a plusieurs.
    Couleurs(Vec<Color32>),
}

/// Une section d'un menu : un titre, s'il en faut un pour la lire, et ce qu'on y règle.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub titre: Option<String>,
    pub reglage: Reglage,
}

impl Section {
    pub fn new(titre: impl Into<String>, reglage: Reglage) -> Section {
        Section {
            titre: Some(titre.into()),
            reglage,
        }
    }

    pub fn sans_titre(reglage: Reglage) -> Section {
        Section {
            titre: None,
            reglage,
        }
    }
}

/// La barre d'outils d'une fenêtre : ce qui se tient au début, au centre, et au bout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Barre {
    pub debut: Vec<Element>,
    pub centre: Vec<Element>,
    pub fin: Vec<Element>,
}

/// Ce qu'on règle dans une section d'un menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Reglage {
    /// Des choix : un seul (`Exclusif`), chacun le sien (`Bascules`), ou des gestes
    /// (`Actions`).
    Groupe(Groupe),
    /// Des pastilles de couleur, une seule choisie. Une pastille de plusieurs couleurs
    /// montre un dégradé, de la première à la dernière, du haut gauche au bas droit.
    Couleurs {
        cle: &'static str,
        couleurs: Vec<(String, Vec<Color32>)>,
        choisie: Option<usize>,
    },
    /// Des choix qui se lisent par leur nom — des thèmes qu'on a nommés soi-même —, en
    /// lignes : une coche devant le choix en vigueur d'un groupe `Exclusif`, l'icône devant
    /// chaque geste d'un groupe `Actions`.
    Liste(Groupe),
    /// Un nombre, un de plus, un de moins.
    Compteur {
        cle: &'static str,
        etiquette: String,
        valeur: u32,
        aide: String,
    },
}

/// Une ligne du panneau de l'accueil : une icône, une phrase, parfois un bouton.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub icone: Icone,
    pub texte: String,
    pub alerte: bool,
    pub bouton: Option<(&'static str, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoutonDePanneau {
    pub cle: &'static str,
    pub texte: String,
    pub icone: Option<Icone>,
    pub principal: bool,
    pub raccourci: Option<String>,
}

/// Une fenêtre faite toute de chrome — l'accueil : un titre, des lignes, des boutons.
#[derive(Clone, Debug, PartialEq)]
pub struct Panneau {
    pub titre: String,
    pub sous_titre: String,
    pub lignes: Vec<Ligne>,
    /// Les boutons, dans l'ordre où on les lit sous macOS ; l'action principale au bout.
    /// Windows et GNOME lisent la rangée à rebours, l'action principale en tête : le rendu
    /// s'en charge.
    pub boutons: Vec<BoutonDePanneau>,
    /// Sous les boutons, en petit.
    pub note: String,
    /// Au-dessus des boutons, en petit : d'où vient la capture.
    pub pied: String,
    /// Le bouton des réglages, en haut à droite : sa clé et son nom.
    pub reglages: Option<(&'static str, String)>,
}

/// Ce que le chrome a reçu.
#[derive(Clone, Debug, PartialEq)]
pub enum Evenement {
    /// Le bouton `index` du groupe `cle` — ou l'élément `cle` lui-même, à l'indice 0.
    Clic { cle: &'static str, index: usize },
    /// Le bouton `index` du groupe `cle` commence à être glissé.
    Glisse { cle: &'static str, index: usize },
    /// Le texte du champ `cle` a changé.
    Texte { cle: &'static str, texte: String },
    /// La valeur du compteur `cle` a changé.
    Valeur { cle: &'static str, valeur: u32 },
}

/// Le chrome est-il fait des contrôles du système ? Sous macOS seulement, et quand
/// l'allure est celle de macOS : `CAPTURE_CRAFT_SYSTEME` peut encore y montrer celle d'un
/// autre système, dessinée.
pub fn natif() -> bool {
    cfg!(target_os = "macos") && apparence::systeme() == apparence::Systeme::MacOs
}

/// Le SF Symbol de macOS qui dit la même chose que l'icône dessinée, s'il y en a un. Ce
/// qu'aucun symbole ne dit — une épaisseur, un style de cadre — garde l'icône dessinée.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn symbole(icone: Icone) -> Option<&'static str> {
    Some(match icone {
        Icone::Selection => "cursorarrow",
        Icone::Fleche => "arrow.up.right",
        Icone::Ligne => "line.diagonal",
        Icone::Rectangle => "rectangle",
        Icone::Ellipse => "circle",
        Icone::Crayon => "pencil.tip",
        Icone::Surligneur => "highlighter",
        Icone::Texte => "character.textbox",
        Icone::Masque => "mosaic",
        Icone::MasquageAssiste => "wand.and.stars",
        Icone::Numero => "1.circle",
        Icone::Projecteur => "flashlight.on.fill",
        Icone::Loupe => "plus.magnifyingglass",
        Icone::Tampon => "seal",
        Icone::TexteBulle => "text.bubble",
        Icone::Cadre => "photo.artframe",
        Icone::Rogner => "crop",
        Icone::Ouvrir => "folder",
        Icone::Enregistrer => "square.and.arrow.down",
        Icone::Annuler => "arrow.uturn.backward",
        Icone::Retablir => "arrow.uturn.forward",
        Icone::Copier => "doc.on.doc",
        Icone::Exporter => "square.and.arrow.up",
        Icone::Supprimer => "trash",
        Icone::TailleTexte(0) => "textformat.size.smaller",
        Icone::TailleTexte(1) => "textformat.size",
        Icone::TailleTexte(_) => "textformat.size.larger",
        Icone::Aplat => "rectangle.fill",
        Icone::Pixelisation => "checkerboard.rectangle",
        Icone::ZoneRectangle => "rectangle.dashed",
        Icone::ZoneEllipse => "circle.dashed",
        Icone::ZoneLasso => "lasso",
        Icone::ZoneLibre => "scribble",
        Icone::EtapeRonde => "1.circle.fill",
        Icone::EtapeCarree => "1.square.fill",
        Icone::Image => "photo",
        Icone::Coche => "checkmark",
        Icone::Alerte => "exclamationmark.triangle",
        Icone::Viseur => "viewfinder",
        Icone::Fenetre => "macwindow",
        Icone::Ecran => "display",
        Icone::Glisser => "hand.draw",
        Icone::Fermer => "xmark",
        Icone::Chercher => "magnifyingglass",
        Icone::Tiroir => "sidebar.left",
        Icone::Reglages => "gearshape",
        Icone::Theme => "paintpalette",
        Icone::Moins => "minus",
        Icone::Plus => "plus",
        Icone::Phylactere => "bubble.left",
        Icone::Aligner(0) => "align.horizontal.left",
        Icone::Aligner(1) => "align.horizontal.center",
        Icone::Aligner(2) => "align.horizontal.right",
        Icone::Aligner(3) => "align.vertical.top",
        Icone::Aligner(4) => "align.vertical.center",
        Icone::Aligner(_) => "align.vertical.bottom",
        Icone::Repartir(0) => "distribute.horizontal.center",
        Icone::Repartir(_) => "distribute.vertical.center",
        Icone::AlignementTexte(0) => "text.alignleft",
        Icone::AlignementTexte(1) => "text.aligncenter",
        Icone::AlignementTexte(_) => "text.alignright",
        // Formes et queues de bulle, habillage, liens de loupe, références : le système n'a
        // rien qui les dise ; l'icône dessinée les montre.
        _ => return None,
    })
}

// --- Le rendu par egui -----------------------------------------------------------------------

/// Le panneau flottant de l'éditeur et de l'annotation sur l'écran : ses deux rangées (issue #87,
/// ADR 0065).
#[derive(Clone, Debug, PartialEq)]
pub struct Controles {
    /// La première : les outils, et ce qui les précède.
    pub outils: Vec<Element>,
    /// La seconde : l'historique, et les menus de ce que règle l'outil en main…
    pub reglages: Vec<Element>,
    /// … puis, à l'autre bout, la sortie de l'image.
    pub sorties: Vec<Element>,
}

/// Ce qu'a donné un panneau dessiné.
pub struct ControlesDessines {
    pub evenements: Vec<Evenement>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub cadre: Rect,
    /// La place manquait : les outils sont dans un menu, et l'action principale n'a plus que
    /// son icône.
    #[cfg_attr(not(test), allow(dead_code))]
    pub replie: bool,
}

/// Entre les réglages et les sorties, au moins.
const ENTRE_REGLAGES_ET_SORTIES: f32 = 12.0;

/// Ce que le panneau garde pour l'outil en main : cinq menus et la corbeille, le plus qu'un
/// outil demande. Sa largeur ne suit pas ce qu'il porte : les outils bougeraient sous le
/// pointeur à chaque changement d'outil.
const RESERVE: f32 = 5.0 * flottant::LARGEUR_DE_MENU
    + 4.0 * flottant::ECART
    + flottant::ENTRE_GROUPES
    + flottant::COTE;

/// De combien l'écart entre deux outils grandit au plus, pour que leur rangée remplisse le
/// panneau.
const JEU_DES_OUTILS: f32 = 4.0;

/// La largeur du panneau, la même quel que soit l'outil en main.
pub fn largeur_du_panneau(ctx: &egui::Context, p: &Controles, replie: bool) -> f32 {
    let large = |elements: &[Element]| largeur_flottante(ctx, elements, replie);
    let menus = p
        .reglages
        .iter()
        .position(|e| matches!(e, Element::Menu(_)));
    let fixes = &p.reglages[..menus.unwrap_or(p.reglages.len())];
    let gardee = if menus.is_some() {
        large(fixes) + flottant::ENTRE_GROUPES + RESERVE
    } else {
        0.0
    };
    let seconde = large(&p.reglages).max(gardee) + ENTRE_REGLAGES_ET_SORTIES + large(&p.sorties);
    large(&p.outils).max(seconde) + 2.0 * flottant::AIR_DU_PANNEAU
}

/// Dessine le panneau flottant au milieu de `ui`, dans ce qu'il a de large (issue #83, ADR 0058) :
/// de nuit, les outils au-dessus, ce qu'ils règlent et la sortie de l'image au-dessous.
/// `sur_l_ecran` : posé sur l'écran figé, et non sur la toile de l'éditeur.
///
/// Dans une fenêtre trop étroite pour lui, les groupes repliables se replient chacun en un menu
/// (ADR 0041) et l'action principale perd son nom. Toutes les largeurs sont connues d'avance : la
/// forme se décide avant de dessiner, et ne bat pas d'une passe à l'autre.
pub fn dessiner_controles(
    ui: &mut Ui,
    panneau: &Controles,
    sur_l_ecran: bool,
) -> ControlesDessines {
    let ctx = ui.ctx().clone();
    let place = ui.max_rect();
    let largeur = |replie| largeur_du_panneau(&ctx, panneau, replie);
    // Un demi-point : la place donnée à cette largeur peut avoir été arrondie.
    let replie = largeur(false) > place.width() + 0.5;
    let taille = Vec2::new(
        largeur(replie).min(place.width()),
        flottant::HAUTEUR_DU_PANNEAU,
    );
    let cadre = Rect::from_center_size(place.center(), taille);
    flottant::poser_le_panneau(
        ui.painter(),
        cadre,
        flottant::ARRONDI_DU_PANNEAU,
        sur_l_ecran,
    );
    let dedans = cadre.shrink(flottant::AIR_DU_PANNEAU);
    let (haut, bas) = (
        dedans.with_max_y(dedans.top() + flottant::COTE),
        dedans.with_min_y(dedans.bottom() - flottant::COTE),
    );
    flottant::filet_des_rangees(ui.painter(), dedans.x_range(), cadre.center().y);
    let entre_outils: usize = panneau
        .outils
        .iter()
        .map(|e| match e {
            Element::Groupe(g) if !(replie && g.repli.is_some()) => g.articles.len().max(1) - 1,
            _ => 0,
        })
        .sum();
    let libre = haut.width() - largeur_flottante(&ctx, &panneau.outils, replie);
    let jeu = (libre / entre_outils.max(1) as f32).clamp(0.0, JEU_DES_OUTILS);
    let sorties = largeur_flottante(&ctx, &panneau.sorties, replie);
    let mut evenements = Vec::new();
    apparence::de_nuit(ui, |ui| {
        for (elements, rangee, jeu) in [
            (&panneau.outils, haut, jeu),
            (&panneau.reglages, bas, 0.0),
            (&panneau.sorties, bas.with_min_x(bas.right() - sorties), 0.0),
        ] {
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(rangee)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    rangee_flottante(ui, elements, replie, jeu, &mut evenements);
                },
            );
        }
    });
    ControlesDessines {
        evenements,
        cadre,
        replie,
    }
}

fn rangee_flottante(
    ui: &mut Ui,
    elements: &[Element],
    replie: bool,
    jeu: f32,
    evenements: &mut Vec<Evenement>,
) {
    for (n, element) in elements.iter().enumerate() {
        if n > 0 {
            let ecart = entre_flottants(&elements[n - 1], element);
            let (vide, _) =
                ui.allocate_exact_size(Vec2::new(ecart, flottant::COTE), Sense::hover());
            if ecart == flottant::ENTRE_GROUPES {
                flottant::filet(ui.painter(), vide.center().x, vide.y_range());
            }
        }
        element_flottant(ui, element, replie, jeu, evenements);
    }
}

/// Ce qu'occupent ces éléments, côte à côte.
fn largeur_flottante(ctx: &egui::Context, elements: &[Element], replie: bool) -> f32 {
    let un = |e: &Element| match e {
        Element::Groupe(g) if replie && g.repli.is_some() => flottant::LARGEUR_DE_MENU,
        Element::Groupe(g) => {
            let n = g.articles.len() as f32;
            n * flottant::COTE + (n - 1.0).max(0.0) * flottant::ECART
        }
        Element::Principal { .. } if replie => flottant::COTE,
        Element::Principal {
            texte, raccourci, ..
        } => flottant::largeur_du_principal(ctx, texte, raccourci.as_deref()),
        Element::Menu(_) => flottant::LARGEUR_DE_MENU,
        // Seule la barre de la bibliothèque a un champ de recherche.
        Element::Recherche { .. } => 0.0,
    };
    elements.iter().map(un).sum::<f32>()
        + elements
            .windows(2)
            .map(|p| entre_flottants(&p[0], &p[1]))
            .sum::<f32>()
}

/// L'écart entre deux éléments du panneau : celui de deux boutons entre deux menus, et autour de
/// l'action principale, dont la couleur la détache assez ; ailleurs, l'écart de deux groupes.
fn entre_flottants(a: &Element, b: &Element) -> f32 {
    let menus = matches!(a, Element::Menu(_)) && matches!(b, Element::Menu(_));
    let principale = |e: &Element| matches!(e, Element::Principal { .. });
    if menus || principale(a) || principale(b) {
        flottant::ECART
    } else {
        flottant::ENTRE_GROUPES
    }
}

fn element_flottant(
    ui: &mut Ui,
    element: &Element,
    replie: bool,
    jeu: f32,
    evenements: &mut Vec<Evenement>,
) {
    match element {
        Element::Groupe(groupe) if replie && groupe.repli.is_some() => {
            menu_egui(ui, &menu_du_repli(groupe), evenements)
        }
        Element::Groupe(groupe) => {
            for (index, a) in groupe.articles.iter().enumerate() {
                if index > 0 {
                    ui.add_space(flottant::ECART + jeu);
                }
                let bouton = flottant::Bouton {
                    raccourci: a.raccourci.as_deref(),
                    choisi: a.actif,
                    permis: a.permis,
                    ..flottant::Bouton::new(a.icone, &a.nom)
                };
                if bouton.montrer(ui).clicked() {
                    evenements.push(Evenement::Clic {
                        cle: groupe.cle,
                        index,
                    });
                }
            }
        }
        Element::Principal {
            cle,
            icone,
            texte,
            detail,
            raccourci,
            permis,
            confirmation,
        } => {
            let bouton = flottant::Bouton {
                detail: Some(detail),
                raccourci: raccourci.as_deref(),
                permis: *permis,
                principal: if replie {
                    flottant::Principal::Icone
                } else {
                    flottant::Principal::Ecrit
                },
                cle: confirmation.map(composants::cle),
                ..flottant::Bouton::new(*icone, texte)
            };
            if bouton.montrer(ui).clicked() {
                evenements.push(Evenement::Clic { cle, index: 0 });
            }
        }
        Element::Menu(menu) => menu_egui(ui, menu, evenements),
        Element::Recherche { .. } => {}
    }
}

/// Dessine la barre d'outils de la bibliothèque, à l'allure du système, dans `ui`, la rangée
/// que la fenêtre lui donne. Rend ce qu'elle a reçu.
pub fn dessiner_barre(ui: &mut Ui, barre: &Barre) -> Vec<Evenement> {
    let m = apparence::mesures();
    let rangee = ui.max_rect();
    // Sous macOS — dessiné —, la barre est aussi la barre de titre : ses vides déplacent la
    // fenêtre, et les boutons de la fenêtre en occupent la gauche.
    composants::barre_de_titre(ui, rangee);
    let retrait_gauche = if m.barre_fondue {
        plateforme::retrait_des_feux()
    } else {
        m.marge_barre
    };
    let utile = Rect::from_x_y_ranges(
        (rangee.left() + retrait_gauche)..=(rangee.right() - m.marge_barre),
        rangee.y_range(),
    );
    let mut evenements = Vec::new();

    // Le bout d'abord, de droite à gauche : le début en a besoin pour la largeur du champ
    // de recherche.
    let debut_droite = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(utile)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let mut precedent: Option<&Element> = None;
                for element in barre.fin.iter().rev() {
                    if let Some(p) = precedent {
                        entre_elements(ui, p, element);
                    }
                    element_egui(ui, element, None, &mut evenements);
                    precedent = Some(element);
                }
                ui.min_rect().left()
            },
        )
        .inner;
    let fin_gauche = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(utile)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let mut precedent: Option<&Element> = None;
                for element in &barre.debut {
                    if let Some(p) = precedent {
                        entre_elements(ui, p, element);
                    }
                    let place = (debut_droite - ui.cursor().left() - 16.0).clamp(140.0, 320.0);
                    element_egui(ui, element, Some(place), &mut evenements);
                    precedent = Some(element);
                }
                ui.min_rect().right()
            },
        )
        .inner;

    // Le centre, centré dans la fenêtre tant que le début et le bout le permettent.
    for element in &barre.centre {
        let Element::Groupe(groupe) = element else {
            continue;
        };
        let taille = composants::taille_de_groupe(groupe.articles.len());
        let x = (rangee.center().x - taille.x / 2.0)
            .min(debut_droite - 16.0 - taille.x)
            .max(fin_gauche + 16.0);
        let cadre = Rect::from_min_size(egui::pos2(x, rangee.center().y - taille.y / 2.0), taille);
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(cadre)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| element_egui(ui, element, None, &mut evenements),
        );
    }
    evenements
}

/// L'écart entre deux éléments de la barre : un peu d'air à côté de l'action principale,
/// l'écart d'un groupe à l'autre ailleurs.
fn entre_elements(ui: &mut Ui, a: &Element, b: &Element) {
    if matches!(a, Element::Principal { .. }) || matches!(b, Element::Principal { .. }) {
        ui.add_space(8.0);
    } else {
        composants::entre_groupes(ui);
    }
}

fn element_egui(
    ui: &mut Ui,
    element: &Element,
    place: Option<f32>,
    evenements: &mut Vec<Evenement>,
) {
    match element {
        Element::Groupe(groupe) => groupe_de_barre(ui, groupe, evenements),
        Element::Principal {
            cle,
            icone,
            texte,
            detail,
            raccourci,
            permis,
            confirmation,
        } => {
            let reponse = composants::bouton_principal_de_barre(
                ui,
                Some(*icone),
                texte,
                *permis,
                raccourci.as_deref(),
                Some(detail),
                confirmation.map(composants::cle),
            );
            if reponse.clicked() {
                evenements.push(Evenement::Clic { cle, index: 0 });
            }
        }
        Element::Recherche {
            cle,
            texte,
            invite,
            focaliser,
        } => {
            let m = apparence::mesures();
            let hauteur = if m.plateaux {
                m.hauteur_plateau
            } else {
                m.hauteur_bouton
            };
            let largeur = place.unwrap_or(240.0);
            let haut = ui.max_rect().center().y - hauteur / 2.0;
            let champ = Rect::from_min_size(
                egui::pos2(ui.cursor().left(), haut),
                Vec2::new(largeur, hauteur),
            );
            ui.allocate_rect(champ, Sense::hover());
            if let Some(texte) = champ_de_recherche(ui, champ, cle, texte, invite, *focaliser) {
                evenements.push(Evenement::Texte { cle, texte });
            }
        }
        Element::Menu(menu) => menu_egui(ui, menu, evenements),
    }
}

/// Le menu où se replie un groupe : son article choisi au bouton, tous dans le menu.
fn menu_du_repli(groupe: &Groupe) -> Menu {
    let montre = groupe
        .articles
        .iter()
        .find(|a| a.actif)
        .or(groupe.articles.first())
        .map_or(Icone::Selection, |a| a.icone);
    Menu {
        cle: groupe.cle,
        nom: groupe.repli.clone().unwrap_or_default(),
        apercu: Apercu::Icone(montre),
        sections: vec![Section::sans_titre(Reglage::Groupe(groupe.clone()))],
    }
}

/// Les tuiles d'une rangée de menu, au plus.
const TUILES_PAR_RANGEE: usize = 7;

/// Un menu de la barre : son bouton, et ce qu'il déroule. Il reste ouvert tant qu'on règle
/// un nombre ; un choix le ferme, comme un menu du système.
fn menu_egui(ui: &mut Ui, menu: &Menu, evenements: &mut Vec<Evenement>) {
    let apercu = match &menu.apercu {
        Apercu::Icone(icone) => flottant::Apercu::Icone(*icone),
        Apercu::Couleurs(couleurs) => flottant::Apercu::Couleurs(couleurs),
    };
    let bouton = flottant::menu(ui, apercu, &menu.nom);
    egui::Popup::menu(&bouton)
        // Hors du panneau, dont le bouton est au bord.
        .gap(flottant::AIR_DU_PANNEAU + 4.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            for (n, section) in menu.sections.iter().enumerate() {
                if n > 0 {
                    ui.separator();
                }
                if let Some(titre) = &section.titre {
                    composants::titre_de_section(ui, titre);
                }
                section_egui(ui, &section.reglage, evenements);
            }
        });
}

/// Une section de menu. Ses choix sont des tuiles — l'image de ce qu'on choisit, son nom
/// en bulle —, en rangées : le menu se lit d'un coup d'œil, comme une palette, plutôt que
/// comme une liste de mots. Ce sont les boutons de la barre, et le choix en cours s'y voit
/// de même.
fn section_egui(ui: &mut Ui, reglage: &Reglage, evenements: &mut Vec<Evenement>) {
    let j = apparence::jetons(ui.ctx());
    match reglage {
        Reglage::Groupe(groupe) => {
            for (r, rangee) in groupe.articles.chunks(TUILES_PAR_RANGEE).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = flottant::ECART;
                    for (i, a) in rangee.iter().enumerate() {
                        let tuile = flottant::Bouton {
                            raccourci: a.raccourci.as_deref(),
                            choisi: a.actif && groupe.genre != Genre::Actions,
                            permis: a.permis,
                            ..flottant::Bouton::new(a.icone, &a.nom)
                        };
                        if tuile.montrer(ui).clicked() {
                            evenements.push(Evenement::Clic {
                                cle: groupe.cle,
                                index: r * TUILES_PAR_RANGEE + i,
                            });
                            ui.close();
                        }
                    }
                });
            }
        }
        Reglage::Liste(groupe) => {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, a) in groupe.articles.iter().enumerate() {
                let coche = a.actif && groupe.genre != Genre::Actions;
                let icone = (groupe.genre == Genre::Actions).then_some(a.icone);
                if composants::ligne_de_menu(ui, icone, coche, a.permis, &a.nom).clicked() {
                    evenements.push(Evenement::Clic {
                        cle: groupe.cle,
                        index,
                    });
                    ui.close();
                }
            }
        }
        Reglage::Couleurs {
            cle,
            couleurs,
            choisie,
        } => {
            for (r, rangee) in couleurs.chunks(TUILES_PAR_RANGEE).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (i, (nom, couleur)) in rangee.iter().enumerate() {
                        let index = r * TUILES_PAR_RANGEE + i;
                        let choisie = *choisie == Some(index);
                        if composants::pastille_de(ui, couleur, choisie, nom).clicked() {
                            evenements.push(Evenement::Clic { cle, index });
                            ui.close();
                        }
                    }
                });
            }
        }
        Reglage::Compteur {
            cle,
            etiquette,
            valeur,
            aide,
        } => {
            let mut nouvelle = *valeur;
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(etiquette).color(j.texte_second));
                ui.add_space(8.0);
                if composants::compteur(ui, &mut nouvelle, aide) {
                    evenements.push(Evenement::Valeur {
                        cle,
                        valeur: nouvelle,
                    });
                }
            });
        }
    }
}

/// Un champ de recherche dessiné ; rend son texte s'il a changé. Échap l'efface.
pub fn champ_de_recherche(
    ui: &mut Ui,
    champ: Rect,
    cle: &'static str,
    texte: &str,
    invite: &str,
    focaliser: bool,
) -> Option<String> {
    let mut saisi = texte.to_owned();
    let reponse = composants::champ_de_recherche(
        ui,
        champ,
        &mut saisi,
        Id::unique(("recherche", cle)),
        invite,
    );
    if focaliser {
        reponse.request_focus();
    }
    if reponse.has_focus() && ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        saisi.clear();
    }
    (saisi != texte).then_some(saisi)
}

fn groupe_de_barre(ui: &mut Ui, groupe: &Groupe, evenements: &mut Vec<Evenement>) {
    let articles: Vec<composants::Article> = groupe
        .articles
        .iter()
        .map(|a| {
            composants::Article::new(a.icone, &a.nom)
                .actif(a.actif)
                .permis(a.permis)
                .raccourci(a.raccourci.as_deref())
        })
        .collect();
    let reponses = composants::groupe(ui, &articles, groupe.genre == Genre::Exclusif);
    for (index, (reponse, article)) in reponses.into_iter().zip(&groupe.articles).enumerate() {
        if article.glissable && article.permis {
            let poignee = reponse.interact(Sense::click_and_drag());
            if poignee.drag_started() {
                evenements.push(Evenement::Glisse {
                    cle: groupe.cle,
                    index,
                });
            }
            if poignee.clicked() {
                evenements.push(Evenement::Clic {
                    cle: groupe.cle,
                    index,
                });
            }
        } else if reponse.clicked() {
            evenements.push(Evenement::Clic {
                cle: groupe.cle,
                index,
            });
        }
    }
}

/// Dessine le panneau de l'accueil dans `ui`, toute la fenêtre. Rend aussi l'écart, en
/// points, entre la dernière ligne et le bas du panneau — négatif quand elles se chevauchent :
/// la fenêtre ne grandit pas d'elle-même avec ses lignes.
pub fn dessiner_panneau(ui: &mut Ui, panneau: &Panneau) -> (Vec<Evenement>, f32) {
    let ctx = ui.ctx().clone();
    let j = apparence::jetons(&ctx);
    let m = apparence::mesures();
    let mut evenements = Vec::new();
    let mut ecart = 0.0;
    egui::Frame::new()
        .fill(j.chrome)
        .inner_margin(egui::Margin::same(22))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.spacing_mut().item_spacing.y = 10.0;
            // Les réglages, en haut à droite, comme le rouage d'une fenêtre de macOS ou de
            // Windows 11 : dans un `Ui` à part, qui ne déplace rien d'autre.
            if let Some((cle, nom)) = &panneau.reglages {
                let coin = Rect::from_min_size(
                    egui::pos2(ui.max_rect().right() - m.bouton.x, ui.max_rect().top()),
                    m.bouton,
                );
                let mut rouage = ui.new_child(UiBuilder::new().max_rect(coin));
                if composants::bouton_icone(&mut rouage, Icone::Reglages, false, true, nom, None)
                    .clicked()
                {
                    evenements.push(Evenement::Clic { cle, index: 0 });
                }
            }
            // L'icône de l'application en tête, comme une fenêtre « À propos » de macOS.
            let icone = composants::icone_de_l_application(&ctx);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                ui.add(egui::Image::new((icone.id(), Vec2::splat(52.0))));
                ui.vertical(|ui| {
                    ui.add_space(5.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new(&panneau.titre)
                            .size(20.0)
                            .family(egui::FontFamily::Name(apparence::GRAS.into()))
                            .color(j.texte),
                    );
                    ui.label(RichText::new(&panneau.sous_titre).color(j.texte_second));
                });
            });
            ui.add_space(6.0);
            for ligne in &panneau.lignes {
                ligne_egui(ui, ligne);
                if let Some((cle, texte)) = &ligne.bouton {
                    ui.horizontal(|ui| {
                        ui.add_space(30.0);
                        if composants::bouton_secondaire(ui, texte).clicked() {
                            evenements.push(Evenement::Clic { cle, index: 0 });
                        }
                    });
                }
            }
            let haut = ui.cursor().top();
            let bas = ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                ui.label(RichText::new(&panneau.note).small().color(j.texte_second));
                ui.add_space(4.0);
                // Les boutons à droite ; l'action principale au bout de la rangée sous macOS,
                // en tête sous Windows.
                let rangee = Vec2::new(ui.available_width(), m.hauteur_bouton + 4.0);
                ui.allocate_ui_with_layout(rangee, Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    // Ailleurs, la rangée se lit à rebours : la capture, l'éditeur, la
                    // bibliothèque.
                    let mut ordre: Vec<&BoutonDePanneau> = panneau.boutons.iter().collect();
                    if !m.action_principale_au_bout {
                        ordre.reverse();
                    }
                    // De droite à gauche.
                    for bouton in ordre.into_iter().rev() {
                        let reponse = if bouton.principal {
                            composants::bouton_principal(
                                ui,
                                bouton.icone,
                                &bouton.texte,
                                true,
                                bouton.raccourci.as_deref(),
                                None,
                            )
                        } else {
                            composants::bouton_secondaire(ui, &bouton.texte)
                        };
                        if reponse.clicked() {
                            evenements.push(Evenement::Clic {
                                cle: bouton.cle,
                                index: 0,
                            });
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new(&panneau.pied).small().color(j.texte_second));
            });
            ecart = bas.response.rect.top() - haut;
        });
    (evenements, ecart)
}

/// Une ligne de l'accueil : une icône, un texte qui se replie.
fn ligne_egui(ui: &mut Ui, ligne: &Ligne) {
    let j = apparence::jetons(ui.ctx());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        let couleur = if ligne.alerte {
            j.erreur
        } else {
            j.texte_second
        };
        icones::dessiner(ui.painter(), carre, ligne.icone, couleur, j.chrome, 0.0);
        ui.add(
            egui::Label::new(RichText::new(&ligne.texte).color(if ligne.alerte {
                j.texte
            } else {
                j.texte_second
            }))
            .wrap(),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput};

    /// L'écart que laisse un accueil de la taille d'origine sous Windows avec ces lignes.
    fn ecart(lignes: Vec<Ligne>) -> f32 {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let panneau = Panneau {
            titre: "Capture-Craft".into(),
            sous_titre: String::new(),
            lignes,
            boutons: vec![BoutonDePanneau {
                cle: "capturer",
                texte: "Capturer".into(),
                icone: None,
                principal: true,
                raccourci: None,
            }],
            note: "xx".into(),
            pied: "xx".into(),
            reglages: None,
        };
        let mut ecart = f32::NAN;
        // Deux passes : la première découvre les textes.
        for _ in 0..2 {
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(580.0, 378.0))),
                ..RawInput::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| ecart = dessiner_panneau(ui, &panneau).1);
            sortie.textures_delta.clear();
        }
        ecart
    }

    fn ligne(texte: String, bouton: bool) -> Ligne {
        Ligne {
            icone: Icone::Alerte,
            texte,
            alerte: true,
            bouton: bouton.then(|| ("installer", "Installer".to_owned())),
        }
    }

    /// Une barre dessinée par egui, essayée comme par une personne : ce qu'on clique se
    /// trouve par son nom, que l'accessibilité donne avec sa place.
    struct Essai {
        ctx: egui::Context,
        largeur: f32,
        /// Les contrôles nommés de la dernière passe, et leur place.
        places: Vec<(String, Rect)>,
        /// Les textes peints à la dernière passe, et leur couleur.
        textes: Vec<(String, Color32)>,
        /// Les passes qu'egui a faites à la dernière image : plus d'une, la barre a changé de
        /// forme — ou bat.
        passes: usize,
    }

    impl Essai {
        fn new(largeur: f32) -> Essai {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            ctx.enable_accesskit();
            Essai {
                ctx,
                largeur,
                places: Vec::new(),
                textes: Vec::new(),
                passes: 0,
            }
        }

        /// Une passe, le panneau en haut d'une fenêtre de 500 points.
        fn passe(&mut self, barre: &Controles, evenements: Vec<egui::Event>) -> ControlesDessines {
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(self.largeur, 500.0),
                )),
                events: evenements,
                ..RawInput::default()
            };
            let mut dessinee = None;
            let largeur = self.largeur;
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                let rangee = Vec2::new(largeur, flottant::HAUTEUR_OUTILS);
                let rangee = Rect::from_min_size(Pos2::ZERO, rangee);
                ui.scope_builder(UiBuilder::new().max_rect(rangee), |ui| {
                    dessinee = Some(dessiner_controles(ui, barre, false));
                });
            });
            sortie.textures_delta.clear();
            self.textes = sortie
                .shapes
                .iter()
                .filter_map(|forme| match &forme.shape {
                    egui::Shape::Text(t) => {
                        let section = t.galley.job.sections.first()?.format.color;
                        let couleur =
                            t.override_text_color
                                .unwrap_or(if section == Color32::PLACEHOLDER {
                                    t.fallback_color
                                } else {
                                    section
                                });
                        Some((t.galley.text().to_owned(), couleur))
                    }
                    _ => None,
                })
                .collect();
            self.passes = sortie.platform_output.num_completed_passes;
            if sortie.platform_output.requested_discard() {
                // Une passe de plus demandée, qu'egui a refusée : la forme n'est pas posée.
                self.passes += 1;
            }
            self.places = sortie
                .platform_output
                .accesskit_update
                .map(|maj| {
                    maj.nodes
                        .iter()
                        .filter_map(|(_, n)| {
                            let b = n.bounds()?;
                            let place = Rect::from_min_max(
                                Pos2::new(b.x0 as f32, b.y0 as f32),
                                Pos2::new(b.x1 as f32, b.y1 as f32),
                            );
                            Some((n.label()?.to_owned(), place))
                        })
                        .collect()
                })
                .unwrap_or_default();
            dessinee.expect("la barre est dessinée")
        }

        /// Assez de passes pour que la barre ait trouvé sa forme.
        fn poser(&mut self, barre: &Controles) -> ControlesDessines {
            for _ in 0..3 {
                self.passe(barre, Vec::new());
            }
            self.passe(barre, Vec::new())
        }

        fn couleur(&self, texte: &str) -> Option<Color32> {
            self.textes
                .iter()
                .find(|(t, _)| t == texte)
                .map(|(_, couleur)| *couleur)
        }

        fn place(&self, nom: &str) -> Option<Rect> {
            self.places
                .iter()
                .find(|(n, _)| n == nom)
                .map(|(_, place)| *place)
        }

        /// Clique le contrôle de ce nom, et rend ce que la barre en a dit.
        fn cliquer(&mut self, barre: &Controles, nom: &str) -> Vec<Evenement> {
            let point = self
                .place(nom)
                .unwrap_or_else(|| panic!("« {nom} » n'est pas dans la barre"))
                .center();
            let bouton = |pressed| egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            let mut recus = Vec::new();
            for evenements in [
                vec![egui::Event::PointerMoved(point)],
                vec![bouton(true)],
                vec![bouton(false)],
                Vec::new(),
            ] {
                recus.extend(self.passe(barre, evenements).evenements);
            }
            recus
        }
    }

    fn menu_de_style() -> Controles {
        Controles {
            outils: Vec::new(),
            reglages: vec![Element::Menu(Menu {
                cle: "menu-style",
                nom: "Style".into(),
                apercu: Apercu::Icone(Icone::FlecheCourbe),
                sections: vec![
                    Section::new(
                        "Flèche",
                        Reglage::Groupe(Groupe::new(
                            "fleche",
                            Genre::Bascules,
                            vec![
                                Article::new(Icone::FlecheCourbe, "Courbe").actif(true),
                                Article::new(Icone::DoublePointe, "Double"),
                            ],
                        )),
                    ),
                    Section::sans_titre(Reglage::Couleurs {
                        cle: "couleur",
                        couleurs: vec![
                            ("Rouge".into(), vec![Color32::RED]),
                            ("Bleu".into(), vec![Color32::BLUE]),
                        ],
                        choisie: Some(0),
                    }),
                ],
            })],
            sorties: Vec::new(),
        }
    }

    /// Un menu de la barre (ADR 0041) s'ouvre sur un clic ; ses choix y sont des tuiles côte à
    /// côte, pas des lignes de texte. Un choix revient sous la clé de sa section — pas celle
    /// du menu —, et le menu se ferme.
    #[test]
    fn un_article_de_menu_rend_son_clic_sous_la_cle_de_sa_section() {
        let barre = menu_de_style();
        let mut essai = Essai::new(800.0);
        essai.poser(&barre);
        assert!(
            essai.place("Double").is_none(),
            "le menu est ouvert d'office"
        );
        assert_eq!(essai.cliquer(&barre, "Style"), Vec::new());
        let double = essai.place("Double").expect("le menu ne s'ouvre pas");
        let courbe = essai.place("Courbe").expect("le menu ne s'ouvre pas");
        assert!(
            double.width() < 1.5 * double.height(),
            "un choix est une ligne de texte, pas une tuile : {double:?}"
        );
        assert_eq!(
            courbe.center().y,
            double.center().y,
            "les choix d'une section ne sont pas côte à côte"
        );
        assert_eq!(
            essai.cliquer(&barre, "Double"),
            vec![Evenement::Clic {
                cle: "fleche",
                index: 1
            }]
        );
        assert!(essai.place("Double").is_none(), "le menu reste ouvert");
        essai.cliquer(&barre, "Style");
        assert_eq!(
            essai.cliquer(&barre, "Bleu"),
            vec![Evenement::Clic {
                cle: "couleur",
                index: 1
            }]
        );
    }

    /// Une liste de noms (issue #64) : des lignes l'une sous l'autre, larges de leur nom, et
    /// dont le clic revient sous la clé de leur groupe, comme celui d'une tuile.
    #[test]
    fn une_liste_de_menu_montre_des_lignes_et_rend_son_clic() {
        let barre = Controles {
            outils: Vec::new(),
            reglages: vec![Element::Menu(Menu {
                cle: "menu-theme",
                nom: "Thème".into(),
                apercu: Apercu::Icone(Icone::Theme),
                sections: vec![
                    Section::new(
                        "Thèmes",
                        Reglage::Liste(Groupe::new(
                            "themes",
                            Genre::Exclusif,
                            vec![
                                Article::new(Icone::Theme, "Capture-Craft"),
                                Article::new(Icone::Theme, "Charte de l'équipe").actif(true),
                            ],
                        )),
                    ),
                    Section::sans_titre(Reglage::Liste(Groupe::new(
                        "gestes",
                        Genre::Actions,
                        vec![
                            Article::new(Icone::Enregistrer, "Enregistrer").permis(false),
                            Article::new(Icone::Plus, "Nouveau thème…"),
                        ],
                    ))),
                ],
            })],
            sorties: Vec::new(),
        };
        let mut essai = Essai::new(800.0);
        // Sans fondu : le menu paraît à sa couleur dès qu'il s'ouvre.
        essai.ctx.all_styles_mut(|s| s.animation_time = 0.0);
        essai.poser(&barre);
        essai.cliquer(&barre, "Thème");
        essai.poser(&barre);
        let fourni = essai
            .place("Capture-Craft")
            .expect("le menu ne s'ouvre pas");
        let charte = essai.place("Charte de l'équipe").unwrap();
        let nouveau = essai.place("Nouveau thème…").unwrap();
        assert!(
            fourni.width() > 3.0 * fourni.height(),
            "un thème est une ligne, pas une tuile : {fourni:?}"
        );
        assert!(
            charte.top() >= fourni.bottom() - 0.5,
            "les lignes ne s'empilent pas"
        );
        // Le menu a la largeur de sa ligne la plus large, pas celle qu'egui offre pour le
        // mesurer ; et toutes ses lignes la prennent.
        assert!(fourni.width() < 300.0, "{fourni:?}");
        assert!(
            (fourni.width() - nouveau.width()).abs() < 0.5,
            "{fourni:?} {nouveau:?}"
        );
        // Un geste éteint se lit éteint.
        let j = apparence::Jetons::NUIT;
        assert_eq!(essai.couleur("Enregistrer"), Some(j.texte_eteint));
        assert_eq!(essai.couleur("Nouveau thème…"), Some(j.texte));
        // Un geste éteint ne rend rien ; un autre, son rang.
        assert_eq!(essai.cliquer(&barre, "Enregistrer"), Vec::new());
        assert_eq!(
            essai.cliquer(&barre, "Nouveau thème…"),
            vec![Evenement::Clic {
                cle: "gestes",
                index: 1
            }]
        );
        essai.cliquer(&barre, "Thème");
        assert_eq!(
            essai.cliquer(&barre, "Charte de l'équipe"),
            vec![Evenement::Clic {
                cle: "themes",
                index: 1
            }]
        );
    }

    /// Treize outils repliables et Copier au bout, comme la barre de l'éditeur.
    fn outils() -> Controles {
        let articles = (0..13)
            .map(|i| Article::new(Icone::Fleche, format!("o{i}")).actif(i == 2))
            .collect();
        Controles {
            outils: vec![Element::Groupe(
                Groupe::new("outils", Genre::Exclusif, articles).repliable("Outil"),
            )],
            reglages: Vec::new(),
            sorties: vec![Element::Principal {
                cle: "copier",
                icone: Icone::Copier,
                texte: "Copier".into(),
                detail: "Copier".into(),
                raccourci: None,
                permis: true,
                confirmation: None,
            }],
        }
    }

    /// Les outils se replient en un menu quand la fenêtre est trop étroite pour leur
    /// palette, et seulement alors : à chaque largeur, la barre dépliée tient, et la barre
    /// repliée n'aurait pas tenu dépliée. Le seuil est le même en élargissant et en
    /// rétrécissant, et la forme ne bat pas d'une passe à l'autre.
    #[test]
    fn les_outils_se_replient_faute_de_place_et_seulement_alors() {
        let barre = outils();
        let mut essai = Essai::new(1280.0);
        let mut seuil = |largeurs: Vec<u32>| {
            let mut formes = Vec::new();
            for largeur in largeurs {
                essai.largeur = largeur as f32;
                let posee = essai.poser(&barre);
                let encore = essai.passe(&barre, Vec::new());
                assert_eq!(posee.replie, encore.replie, "la barre bat à {largeur}");
                // Posée, elle ne demande plus de passe : une barre qui se replie et se
                // déplie dans la même image finirait chaque image sous la même forme.
                assert_eq!(essai.passes, 1, "la barre bat à {largeur}");
                let place = Rect::from_x_y_ranges(0.0..=largeur as f32, 0.0..=500.0);
                assert!(place.contains_rect(posee.cadre), "déborde à {largeur}");
                let libre = largeur as f32 - posee.cadre.width();
                formes.push((largeur, posee.replie, libre));
            }
            formes.sort_by_key(|f| f.0);
            // Repliée en dessous d'un seuil, dépliée au-dessus.
            let depliee = formes.iter().position(|f| !f.1).expect("jamais dépliée");
            assert!(formes[..depliee].iter().all(|f| f.1), "{formes:?}");
            assert!(formes[depliee..].iter().all(|f| !f.1), "{formes:?}");
            // Au seuil, elle vient à peine de tenir : un pas plus étroit, elle n'aurait pas
            // tenu dépliée.
            assert!(depliee > 0, "jamais repliée");
            assert!(formes[depliee].2 < 10.0, "repliée sans besoin : {formes:?}");
            formes[depliee].0
        };
        let en_elargissant = seuil((30..=130).map(|n| n * 10).collect());
        let en_retrecissant = seuil((30..=130).rev().map(|n| n * 10).collect());
        assert_eq!(en_elargissant, en_retrecissant);

        // Repliés, les outils sont un menu qui rend le clic de l'outil.
        essai.largeur = 1280.0;
        assert!(!essai.poser(&barre).replie);
        assert!(essai.place("Copier").unwrap().width() > 2.0 * flottant::COTE);
        essai.largeur = 400.0;
        assert!(essai.poser(&barre).replie);
        assert_eq!(essai.place("Copier").unwrap().width(), flottant::COTE);
        assert!(essai.place("o5").is_none(), "la palette est encore là");
        essai.cliquer(&barre, "Outil");
        assert_eq!(
            essai.cliquer(&barre, "o5"),
            vec![Evenement::Clic {
                cle: "outils",
                index: 5
            }]
        );
    }

    /// L'accueil dessiné par egui mesure ce que prennent ses lignes : une ligne repliée sur
    /// plusieurs et son bouton, et un débordement sur le bas du panneau. C'est sur cette
    /// mesure qu'il grandit — la mise à jour lui ajoute une ligne, un échec de `curl` la
    /// replie.
    #[test]
    fn l_ecart_de_l_accueil_mesure_ses_lignes() {
        let trois: Vec<Ligne> = (0..3).map(|_| ligne("xx".into(), false)).collect();
        let base = ecart(trois.clone());
        let mut quatre = trois;
        quatre.push(ligne("xx ".repeat(90), true));
        let avec = ecart(quatre);
        assert!(base - avec > 80.0, "{base} → {avec}");
        assert!(ecart((0..14).map(|_| ligne("xx".into(), false)).collect()) < 0.0);
    }
}
