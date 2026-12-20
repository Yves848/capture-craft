//! Le chrome des fenêtres, décrit une fois (ADR 0024) : le panneau flottant de l'éditeur — et ses
//! menus, où se rangent les réglages de l'outil (ADR 0041) —, la tête de la bibliothèque,
//! l'accueil. Chaque fenêtre décrit le sien à chaque passe, en données ; egui le dessine, de nuit
//! et de la même forme sous les trois systèmes (`flottant.rs`, ADR 0065, ADR 0066). Les clics
//! reviennent en [`Evenement`], que la fenêtre applique.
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
    /// On l'emporte d'un glissé vers une autre application.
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
    /// les outils, dans une fenêtre étroite.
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

/// La tête de la bibliothèque : la recherche, puis ce qu'on fait de la capture choisie.
#[derive(Clone, Debug, PartialEq)]
pub struct Tete {
    pub recherche: Recherche,
    pub gestes: Vec<Element>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recherche {
    pub cle: &'static str,
    pub texte: String,
    pub invite: String,
    /// Lui donner le clavier à cette passe (⌘F).
    pub focaliser: bool,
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

/// Une ligne d'état de l'accueil : une icône, une phrase, parfois un bouton.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub icone: Icone,
    pub texte: String,
    pub alerte: bool,
    pub bouton: Option<(&'static str, String)>,
}

/// Une action de l'accueil : une rangée entière, son icône devant.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub cle: &'static str,
    pub icone: Icone,
    pub nom: String,
    /// Ce qu'elle fait, ou ce qu'elle ouvre ; coupé s'il est trop long, et entier en bulle.
    pub detail: String,
    pub raccourci: Option<String>,
    /// La première, qu'on vient chercher : elle paraît choisie.
    pub principale: bool,
}

/// L'accueil : un titre, des actions, ce qui a à se dire, et ce qui est prêt.
#[derive(Clone, Debug, PartialEq)]
pub struct Panneau {
    pub titre: String,
    pub sous_titre: String,
    /// Le bouton des réglages, en haut à droite : sa clé et son nom.
    pub reglages: Option<(&'static str, String)>,
    pub actions: Vec<Action>,
    /// Sous les actions : ce qui ne va pas, une mise à jour, des épingles. Vide le plus souvent.
    pub lignes: Vec<Ligne>,
    /// En bas à gauche, quand le raccourci répond ; en bulle, qui prend les captures.
    pub pret: Option<(String, String)>,
    /// En bas à droite : ce que devient l'application, la fenêtre fermée.
    pub note: String,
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
    {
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
    }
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
                let mut reponse = bouton.montrer(ui);
                let cle = groupe.cle;
                if a.glissable && a.permis {
                    reponse = reponse.interact(Sense::click_and_drag());
                    if reponse.drag_started() {
                        evenements.push(Evenement::Glisse { cle, index });
                    }
                }
                if reponse.clicked() {
                    evenements.push(Evenement::Clic { cle, index });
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
    }
}

/// Ce que la tête garde à la recherche, au moins, avant que l'action principale perde son nom.
const RECHERCHE_MIN: f32 = 170.0;

/// La hauteur d'une tête de fenêtre. Sous macOS, elle est aussi la barre de titre : ses tuiles
/// s'alignent sur les boutons de la fenêtre.
pub fn hauteur_de_tete() -> f32 {
    if apparence::mesures().barre_fondue {
        54.0
    } else {
        62.0
    }
}

/// La marge d'une fenêtre, à gauche et à droite de sa tête et de son pied.
pub const MARGE_DE_FENETRE: f32 = 14.0;
/// Le pied d'une fenêtre.
pub const HAUTEUR_DE_PIED: f32 = 44.0;

/// Dessine la tête de la bibliothèque dans `ui`, la rangée que la fenêtre lui donne : la
/// recherche prend ce que les gestes laissent. Rend ce qu'elle a reçu.
pub fn dessiner_tete(ui: &mut Ui, tete: &Tete) -> Vec<Evenement> {
    let ctx = ui.ctx().clone();
    let rangee = ui.max_rect();
    // Sous macOS, la tête est aussi la barre de titre : ses vides déplacent la fenêtre, et les
    // boutons de la fenêtre en occupent la gauche.
    composants::barre_de_titre(ui, rangee);
    let gauche = if apparence::mesures().barre_fondue {
        plateforme::retrait_des_feux() + 4.0
    } else {
        MARGE_DE_FENETRE + 4.0
    };
    let utile = rangee
        .with_min_x(rangee.left() + gauche)
        .with_max_x(rangee.right() - MARGE_DE_FENETRE);
    let entre = 16.0;
    let pleine = largeur_flottante(&ctx, &tete.gestes, false);
    let replie = utile.width() - pleine - entre < RECHERCHE_MIN;
    let largeur = largeur_flottante(&ctx, &tete.gestes, replie);
    let mut evenements = Vec::new();
    let debut = utile.right() - largeur;
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(utile.with_min_x(debut))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            rangee_flottante(ui, &tete.gestes, replie, 0.0, &mut evenements);
        },
    );
    let r = &tete.recherche;
    let champ = utile.with_max_x(debut - entre);
    let mut saisi = r.texte.clone();
    let reponse = composants::saisie_de_recherche(
        ui,
        champ,
        &mut saisi,
        Id::unique(("recherche", r.cle)),
        &r.invite,
        composants::Saisie {
            loupe: 20.0,
            police: egui::FontId::proportional(apparence::mesures().texte + 3.0),
            fond: apparence::jetons().chrome,
        },
    );
    if r.focaliser {
        reponse.request_focus();
    }
    if reponse.has_focus() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        saisi.clear();
    }
    if saisi != r.texte {
        evenements.push(Evenement::Texte {
            cle: r.cle,
            texte: saisi,
        });
    }
    evenements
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
    let j = apparence::jetons();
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

/// La hauteur d'une action de l'accueil, et l'écart entre deux.
const ACTION: f32 = 66.0;
const ENTRE_ACTIONS: f32 = 2.0;

/// Dessine l'accueil dans `ui`, toute la fenêtre. Rend aussi l'écart, en points, entre la
/// dernière ligne et le pied — négatif quand elles se chevauchent : la fenêtre ne grandit pas
/// d'elle-même avec ses lignes.
pub fn dessiner_panneau(ui: &mut Ui, panneau: &Panneau) -> (Vec<Evenement>, f32) {
    let ctx = ui.ctx().clone();
    let j = apparence::jetons();
    let m = apparence::mesures();
    let mut evenements = Vec::new();
    let fenetre = ui.max_rect();
    ui.painter().rect_filled(fenetre, 0.0, j.chrome);

    // La tête : l'icône de l'application, son nom, et les réglages. Sous macOS, les boutons de
    // la fenêtre sont au-dessus.
    let haut = if m.barre_fondue { 46.0 } else { 16.0 };
    composants::barre_de_titre(ui, fenetre.with_max_y(fenetre.top() + haut + 48.0));
    let marge = 22.0;
    let icone = Rect::from_min_size(fenetre.min + Vec2::new(marge, haut), Vec2::splat(48.0));
    let image = composants::icone_de_l_application(&ctx);
    egui::Image::new((image.id(), icone.size())).paint_at(ui, icone);
    let x = icone.right() + 12.0;
    let titre = ui
        .painter()
        .layout_no_wrap(panneau.titre.clone(), apparence::gras(19.0), j.texte);
    let sous_titre = ui.painter().layout_no_wrap(
        panneau.sous_titre.clone(),
        egui::FontId::proportional(m.petit),
        j.texte_second,
    );
    let y = icone.center().y - (titre.size().y + 2.0 + sous_titre.size().y) / 2.0;
    let dessous = y + titre.size().y + 2.0;
    ui.painter().galley(egui::pos2(x, y), titre, j.texte);
    ui.painter()
        .galley(egui::pos2(x, dessous), sous_titre, j.texte_second);
    if let Some((cle, nom)) = &panneau.reglages {
        let coin = Rect::from_min_size(
            egui::pos2(
                fenetre.right() - 20.0 - flottant::COTE,
                icone.center().y - flottant::COTE / 2.0,
            ),
            Vec2::splat(flottant::COTE),
        );
        let mut place = ui.new_child(UiBuilder::new().max_rect(coin));
        let bouton = flottant::Bouton::new(Icone::Reglages, nom);
        if bouton.montrer(&mut place).clicked() {
            evenements.push(Evenement::Clic { cle, index: 0 });
        }
    }
    let filet = icone.bottom() + 14.0;
    composants::filet(ui.painter(), fenetre.x_range(), filet);

    let pied = fenetre.with_min_y(fenetre.bottom() - HAUTEUR_DE_PIED);
    let milieu = Rect::from_min_max(
        egui::pos2(fenetre.left() + 12.0, filet + 11.0),
        egui::pos2(fenetre.right() - 12.0, pied.top()),
    );
    let bas = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(milieu)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing.y = ENTRE_ACTIONS;
                for action in &panneau.actions {
                    if action_egui(ui, action).clicked() {
                        evenements.push(Evenement::Clic {
                            cle: action.cle,
                            index: 0,
                        });
                    }
                }
                ui.spacing_mut().item_spacing.y = 8.0;
                if !panneau.lignes.is_empty() {
                    ui.add_space(8.0);
                }
                for ligne in &panneau.lignes {
                    ligne_egui(ui, ligne, &mut evenements);
                }
                ui.min_rect().bottom()
            },
        )
        .inner;

    // Le pied, par-dessus une dernière ligne qui déborderait le temps que la fenêtre grandisse.
    poser_le_pied(ui.painter(), pied);
    let petit = egui::FontId::proportional(m.petit);
    let y = pied.center().y;
    let mut gauche = pied.left() + marge;
    if let Some((texte, detail)) = &panneau.pret {
        ui.painter()
            .circle_filled(egui::pos2(gauche + 3.5, y), 3.5, j.reussite);
        let galee = ui
            .painter()
            .layout_no_wrap(texte.clone(), petit.clone(), j.reussite);
        let place = Rect::from_min_size(
            egui::pos2(gauche + 14.0, y - galee.size().y / 2.0),
            galee.size(),
        );
        ui.painter().galley(place.min, galee, j.reussite);
        ui.interact(place, ui.scope_id().with("pret"), Sense::hover())
            .on_hover_text(detail);
        gauche = place.right() + 16.0;
    }
    let largeur = pied.right() - marge - gauche;
    let note = composants::ligne_coupee(&ctx, &panneau.note, petit, j.texte_second, largeur);
    ui.painter().galley(
        egui::pos2(
            pied.right() - marge - note.size().x,
            y - note.size().y / 2.0,
        ),
        note,
        j.texte_second,
    );
    (evenements, pied.top() - bas)
}

/// Le fond du pied d'une fenêtre, un ton plus sombre, sous un filet.
pub fn poser_le_pied(peintre: &egui::Painter, pied: Rect) {
    peintre.rect_filled(pied, 0.0, apparence::jetons().toile);
    composants::filet(peintre, pied.x_range(), pied.top());
}

/// Une action de l'accueil : sa tuile, son nom, ce qu'elle fait, et au bout sa touche ou le
/// chevron de ce qui s'ouvre.
fn action_egui(ui: &mut Ui, action: &Action) -> egui::Response {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let (cadre, reponse, t) = composants::rangee(ui, ACTION, 12, action.principale, &action.nom);
    let ctx = ui.ctx().clone();
    let peintre = ui.painter();
    let tuile = Rect::from_center_size(
        egui::pos2(cadre.left() + 11.0 + 22.0, cadre.center().y),
        Vec2::splat(44.0),
    );
    flottant::tuile(peintre, tuile, action.icone, action.principale, t);
    let bout = match &action.raccourci {
        Some(touche) => {
            let gauche = cadre.right() - 14.0 - flottant::largeur_de_la_touche(&ctx, touche);
            flottant::touche(
                peintre,
                egui::pos2(gauche, cadre.center().y),
                touche,
                j.texte,
            );
            gauche
        }
        None => {
            let pointe = egui::pos2(cadre.right() - 17.0, cadre.center().y);
            let trait_ = egui::Stroke::new(1.6, j.texte_second);
            let points = [(-2.5, -4.5), (2.0, 0.0), (-2.5, 4.5)];
            peintre.line(
                points.map(|(x, y)| pointe + Vec2::new(x, y)).to_vec(),
                trait_,
            );
            pointe.x - 6.0
        }
    };
    let x = tuile.right() + 14.0;
    let largeur = bout - 12.0 - x;
    let nom = composants::ligne_coupee(
        &ctx,
        &action.nom,
        apparence::gras(m.texte + 1.5),
        j.texte,
        largeur,
    );
    let detail = composants::ligne_coupee(
        &ctx,
        &action.detail,
        egui::FontId::proportional(m.petit + 0.5),
        j.texte_second,
        largeur,
    );
    let coupe = detail.elided;
    let y = cadre.center().y - (nom.size().y + 3.0 + detail.size().y) / 2.0;
    let dessous = y + nom.size().y + 3.0;
    peintre.galley(egui::pos2(x, y), nom, j.texte);
    peintre.galley(egui::pos2(x, dessous), detail, j.texte_second);
    if coupe {
        reponse.on_hover_text(&action.detail)
    } else {
        reponse
    }
}

/// Une ligne d'état de l'accueil : une icône, un texte qui se replie, et son bouton dessous.
fn ligne_egui(ui: &mut Ui, ligne: &Ligne, evenements: &mut Vec<Evenement>) {
    let j = apparence::jetons();
    ui.horizontal_top(|ui| {
        ui.add_space(24.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
        let (teinte, encre) = if ligne.alerte {
            (j.erreur, j.texte)
        } else {
            (j.texte_second, j.texte_second)
        };
        icones::dessiner(ui.painter(), carre, ligne.icone, teinte, j.chrome, 0.0);
        ui.vertical(|ui| {
            ui.add(egui::Label::new(RichText::new(&ligne.texte).color(encre)).wrap());
            if let Some((cle, texte)) = &ligne.bouton
                && composants::bouton_secondaire(ui, texte).clicked()
            {
                evenements.push(Evenement::Clic { cle, index: 0 });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput};

    /// Un accueil à trois actions, avec ces lignes.
    fn accueil(lignes: Vec<Ligne>) -> Panneau {
        let action = |cle, nom: &str, principale: bool| Action {
            cle,
            icone: Icone::Viseur,
            nom: nom.into(),
            detail: "xx".into(),
            raccourci: principale.then(|| "⇧⌘4".to_owned()),
            principale,
        };
        Panneau {
            titre: "Capture-Craft".into(),
            sous_titre: String::new(),
            reglages: Some(("reglages", "Réglages".into())),
            actions: vec![
                action("capturer", "Capturer une zone", true),
                action("bibliotheque", "Ouvrir la bibliothèque", false),
                action("editeur", "Ouvrir l'éditeur", false),
            ],
            lignes,
            pret: Some(("⇧⌘4 prêt".into(), "xx".into())),
            note: "xx".into(),
        }
    }

    /// L'écart que laisse un accueil de la taille d'origine sous Windows avec ces lignes.
    fn ecart(lignes: Vec<Ligne>) -> f32 {
        let mut essai = Essai::new(560.0);
        let panneau = accueil(lignes);
        let mut ecart = f32::NAN;
        // Deux passes : la première découvre les textes.
        for _ in 0..2 {
            essai.peindre(Vec::new(), |ui| ecart = dessiner_panneau(ui, &panneau).1);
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

    /// Un chrome dessiné par egui, essayé comme par une personne : ce qu'on clique se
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
            let mut dessinee = None;
            let largeur = self.largeur;
            self.peindre(evenements, |ui| {
                let rangee = Vec2::new(largeur, flottant::HAUTEUR_OUTILS);
                let rangee = Rect::from_min_size(Pos2::ZERO, rangee);
                ui.scope_builder(UiBuilder::new().max_rect(rangee), |ui| {
                    dessinee = Some(dessiner_controles(ui, barre, false));
                });
            });
            dessinee.expect("la barre est dessinée")
        }

        /// Une passe de `dessiner` dans une fenêtre de 500 points de haut, et ce qu'elle a peint.
        fn peindre(&mut self, evenements: Vec<egui::Event>, mut dessiner: impl FnMut(&mut Ui)) {
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(self.largeur, 500.0),
                )),
                events: evenements,
                ..RawInput::default()
            };
            let mut sortie = self.ctx.run_ui(entree, |ui| dessiner(ui));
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
            let mut recus = Vec::new();
            for evenements in self.clic(nom) {
                recus.extend(self.passe(barre, evenements).evenements);
            }
            recus
        }

        /// Ce que fait la souris pour cliquer le contrôle de ce nom, passe par passe.
        fn clic(&self, nom: &str) -> [Vec<egui::Event>; 4] {
            let point = self
                .place(nom)
                .unwrap_or_else(|| panic!("« {nom} » n'est pas montré"))
                .center();
            let bouton = |pressed| egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            [
                vec![egui::Event::PointerMoved(point)],
                vec![bouton(true)],
                vec![bouton(false)],
                Vec::new(),
            ]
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

    /// L'accueil mesure ce que prennent ses lignes : une ligne repliée sur plusieurs et son
    /// bouton, et un débordement sur le pied. C'est sur cette mesure qu'il grandit — la mise à
    /// jour lui ajoute une ligne, un échec de `curl` la replie.
    #[test]
    fn l_ecart_de_l_accueil_mesure_ses_lignes() {
        let une = vec![ligne("xx".into(), false)];
        let base = ecart(une.clone());
        assert!(ecart(Vec::new()) > base);
        let mut deux = une;
        deux.push(ligne("xx ".repeat(90), true));
        let avec = ecart(deux);
        assert!(base - avec > 80.0, "{base} → {avec}");
        assert!(ecart((0..14).map(|_| ligne("xx".into(), false)).collect()) < 0.0);
    }

    /// Chaque action de l'accueil est une rangée entière, qu'on clique n'importe où ; les
    /// réglages et le bouton d'une ligne d'état rendent leur clé à eux.
    #[test]
    fn chaque_rangee_de_l_accueil_rend_sa_cle() {
        let panneau = accueil(vec![ligne("Version 2 à installer".into(), true)]);
        let mut essai = Essai::new(560.0);
        let passe = |essai: &mut Essai, evenements| {
            let mut recus = Vec::new();
            essai.peindre(evenements, |ui| recus = dessiner_panneau(ui, &panneau).0);
            recus
        };
        for _ in 0..2 {
            passe(&mut essai, Vec::new());
        }
        for (nom, cle) in [
            ("Capturer une zone", "capturer"),
            ("Ouvrir la bibliothèque", "bibliotheque"),
            ("Ouvrir l'éditeur", "editeur"),
            ("Réglages", "reglages"),
            ("Installer", "installer"),
        ] {
            let mut recus = Vec::new();
            for evenements in essai.clic(nom) {
                recus.extend(passe(&mut essai, evenements));
            }
            assert_eq!(recus, [Evenement::Clic { cle, index: 0 }], "{nom}");
        }
        let rangee = essai.place("Ouvrir la bibliothèque").unwrap();
        assert!(rangee.width() > 500.0, "{rangee:?}");
    }

    /// L'invite d'une recherche et ce qu'on y tape se centrent sur la loupe : egui pose le texte
    /// d'un champ en haut de la place qu'il prend, plus haute que sa ligne.
    #[test]
    fn le_texte_de_la_recherche_se_centre_sur_la_loupe() {
        for tape in ["", "journal"] {
            let cadre = Rect::from_min_size(Pos2::new(20.0, 10.0), Vec2::new(300.0, 40.0));
            let mut texte = tape.to_owned();
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let mut sortie = None;
            for _ in 0..2 {
                let mut rendu = ctx.run_ui(RawInput::default(), |ui| {
                    let allure = composants::Saisie {
                        loupe: 20.0,
                        police: egui::FontId::proportional(16.0),
                        fond: Color32::BLACK,
                    };
                    let id = egui::Id::unique("essai");
                    composants::saisie_de_recherche(ui, cadre, &mut texte, id, "Chercher", allure);
                });
                rendu.textures_delta.clear();
                sortie = Some(rendu);
            }
            let voulu = if tape.is_empty() { "Chercher" } else { tape };
            let centre = sortie
                .unwrap()
                .shapes
                .iter()
                .find_map(|forme| match &forme.shape {
                    egui::Shape::Text(t) if t.galley.text() == voulu => {
                        Some(t.pos.y + t.galley.size().y / 2.0)
                    }
                    _ => None,
                })
                .expect("le texte est peint");
            assert!(
                (centre - cadre.center().y).abs() <= 1.0,
                "« {voulu} » est à {centre}, la loupe à {}",
                cadre.center().y
            );
        }
    }

    /// La tête de la bibliothèque : ses gestes ne débordent pas et la recherche garde sa place,
    /// de la fenêtre la plus étroite à une large ; un geste se clique, et celui qui se glisse
    /// rend les deux.
    #[test]
    fn la_tete_tient_et_rend_ses_gestes() {
        let tete = Tete {
            recherche: Recherche {
                cle: "recherche",
                texte: String::new(),
                invite: "Chercher".into(),
                focaliser: false,
            },
            gestes: vec![
                Element::Groupe(Groupe::new(
                    "annoter",
                    Genre::Actions,
                    vec![
                        Article::new(Icone::Crayon, "Annoter"),
                        Article::new(Icone::Glisser, "Glisser").glissable(),
                        Article::new(Icone::Ouvrir, "Ouvrir"),
                        Article::new(Icone::Supprimer, "Jeter").permis(false),
                        Article::new(Icone::Exporter, "Exporter"),
                    ],
                )),
                Element::Principal {
                    cle: "copier",
                    icone: Icone::Copier,
                    texte: "Copier".into(),
                    detail: "Copier".into(),
                    raccourci: Some("Ctrl+C".into()),
                    permis: true,
                    confirmation: None,
                },
            ],
        };
        let passe = |essai: &mut Essai, evenements| {
            let mut recus = Vec::new();
            essai.peindre(evenements, |ui| {
                let place = Vec2::new(ui.max_rect().width(), hauteur_de_tete());
                let place = Rect::from_min_size(Pos2::ZERO, place);
                ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
                    recus = dessiner_tete(ui, &tete);
                });
            });
            recus
        };
        for largeur in [480.0, 620.0, 1000.0, 2000.0] {
            let mut essai = Essai::new(largeur);
            for _ in 0..2 {
                passe(&mut essai, Vec::new());
            }
            let copier = essai.place("Copier").unwrap();
            let annoter = essai.place("Annoter").unwrap();
            assert!(copier.right() <= largeur - MARGE_DE_FENETRE + 0.5);
            assert!(annoter.left() > RECHERCHE_MIN, "{annoter:?} à {largeur}");
            // Son nom s'écrit tant qu'il laisse sa place à la recherche. Entre les deux, cela
            // dépend du système : sous macOS, les boutons de la fenêtre en prennent à gauche.
            let nommee = copier.width() > 2.0 * flottant::COTE;
            if !(500.0..1000.0).contains(&largeur) {
                assert_eq!(nommee, largeur > 500.0, "{copier:?} à {largeur}");
            }
        }
        let mut essai = Essai::new(1000.0);
        passe(&mut essai, Vec::new());
        passe(&mut essai, Vec::new());
        for (nom, attendu) in [("Annoter", Some(0)), ("Glisser", Some(1)), ("Jeter", None)] {
            let mut recus = Vec::new();
            for evenements in essai.clic(nom) {
                recus.extend(passe(&mut essai, evenements));
            }
            let attendu: Vec<_> = attendu
                .map(|index| Evenement::Clic {
                    cle: "annoter",
                    index,
                })
                .into_iter()
                .collect();
            assert_eq!(recus, attendu, "{nom}");
        }
        let [vers, presser, lacher, _] = essai.clic("Glisser");
        let ici = essai.place("Glisser").unwrap().center();
        let loin = vec![egui::Event::PointerMoved(ici + Vec2::new(0.0, 60.0))];
        let mut recus = Vec::new();
        for evenements in [vers, presser, loin, lacher] {
            recus.extend(passe(&mut essai, evenements));
        }
        assert_eq!(
            recus,
            [Evenement::Glisse {
                cle: "annoter",
                index: 1
            }]
        );
    }
}
