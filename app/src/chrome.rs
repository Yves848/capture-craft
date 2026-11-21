//! Le chrome des fenêtres, décrit une fois (ADR 0024) : la barre d'outils, la barre des
//! réglages de l'éditeur, le panneau de l'accueil. Chaque fenêtre décrit le sien à chaque
//! passe, en données ; egui le dessine sous Windows et GNOME (l'allure de l'ADR 0021), et
//! sous macOS ce sont les contrôles d'AppKit qui le réalisent (`appkit.rs`). Les clics
//! reviennent dans les deux cas en [`Evenement`], que la fenêtre applique.
//!
//! Une clé (`&'static str`) nomme chaque groupe : la fenêtre la donne en décrivant, et la
//! retrouve dans l'événement. Une clé ne vit que dans sa fenêtre.

use eframe::egui::{self, Align, Color32, Id, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2};

use crate::apparence;
use crate::composants;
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
}

impl Groupe {
    pub fn new(cle: &'static str, genre: Genre, articles: Vec<Article>) -> Groupe {
        Groupe {
            cle,
            genre,
            articles,
        }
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
}

/// La barre d'outils d'une fenêtre : ce qui se tient au début, au centre, et au bout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Barre {
    pub debut: Vec<Element>,
    pub centre: Vec<Element>,
    pub fin: Vec<Element>,
}

/// Un élément de la barre des réglages de l'éditeur.
#[derive(Clone, Debug, PartialEq)]
pub enum Reglage {
    /// Ce qu'on règle — l'outil, l'annotation choisie —, et sa touche.
    Etiquette {
        texte: String,
        touche: Option<String>,
    },
    Groupe(Groupe),
    /// Des pastilles de couleur, une seule choisie. Une pastille de plusieurs couleurs
    /// montre un dégradé, de la première à la dernière, du haut gauche au bas droit.
    Couleurs {
        cle: &'static str,
        couleurs: Vec<(String, Vec<Color32>)>,
        choisie: Option<usize>,
    },
    /// Un nombre, un de plus, un de moins.
    Compteur {
        cle: &'static str,
        etiquette: String,
        valeur: u32,
        aide: String,
    },
}

/// La barre des réglages : ce qui se tient au début, et au bout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rangee {
    pub debut: Vec<Reglage>,
    pub fin: Vec<Reglage>,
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
        Icone::Numero => "1.circle",
        Icone::Projecteur => "flashlight.on.fill",
        Icone::Loupe => "plus.magnifyingglass",
        Icone::TexteBulle => "text.bubble",
        Icone::Cadre => "photo.artframe",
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
        Icone::Glisser => "hand.draw",
        Icone::Fermer => "xmark",
        Icone::Chercher => "magnifyingglass",
        Icone::Tiroir => "sidebar.left",
        Icone::Reglages => "gearshape",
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

/// Dessine la barre d'outils dans `ui`, la rangée que la fenêtre lui donne.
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
            if composants::bouton_principal_de_barre(
                ui,
                Some(*icone),
                texte,
                *permis,
                raccourci.as_deref(),
                Some(detail),
                confirmation.map(composants::cle),
            )
            .clicked()
            {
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

/// Dessine la barre des réglages dans `ui`.
pub fn dessiner_rangee(ui: &mut Ui, rangee: &Rangee) -> Vec<Evenement> {
    let mut evenements = Vec::new();
    let zone = ui.max_rect().shrink2(Vec2::new(14.0, 0.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(zone)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            // De droite à gauche : le dernier réglage d'abord, et un filet entre deux.
            for (n, reglage) in rangee.fin.iter().rev().enumerate() {
                if n > 0 {
                    ui.add_space(4.0);
                    composants::filet_vertical(ui, 18.0);
                }
                reglage_egui(ui, reglage, &mut evenements);
            }
        },
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(zone)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // Une colonne de largeur fixe après l'étiquette : changer d'outil ne déplace pas
            // les réglages.
            let colonne = ui.min_rect().left() + 132.0;
            for reglage in &rangee.debut {
                match reglage {
                    Reglage::Etiquette { .. } => {
                        reglage_egui(ui, reglage, &mut evenements);
                        ui.add_space((colonne - ui.min_rect().right()).max(4.0));
                    }
                    // L'écart avant le filet est celui que laisse le réglage d'avant.
                    _ => {
                        composants::filet_vertical(ui, 18.0);
                        reglage_egui(ui, reglage, &mut evenements);
                        ui.add_space(4.0);
                    }
                }
            }
        },
    );
    evenements
}

/// Les rangs `0..n` dans l'ordre où les poser pour qu'ils se lisent de gauche à droite : à
/// rebours dans une mise en page de droite à gauche, où chacun se pose à gauche du précédent.
fn dans_l_ordre_de_lecture(ui: &Ui, n: usize) -> Vec<usize> {
    if ui.layout().prefer_right_to_left() {
        (0..n).rev().collect()
    } else {
        (0..n).collect()
    }
}

fn reglage_egui(ui: &mut Ui, reglage: &Reglage, evenements: &mut Vec<Evenement>) {
    let j = apparence::jetons(ui.ctx());
    match reglage {
        Reglage::Etiquette { texte, touche } => {
            ui.label(RichText::new(texte).color(j.texte));
            if let Some(touche) = touche {
                composants::touche(ui, touche);
            }
        }
        Reglage::Groupe(groupe) => {
            ui.spacing_mut().item_spacing.x = 2.0;
            for index in dans_l_ordre_de_lecture(ui, groupe.articles.len()) {
                let a = &groupe.articles[index];
                if composants::bouton_icone(
                    ui,
                    a.icone,
                    a.actif,
                    a.permis,
                    &a.nom,
                    a.raccourci.as_deref(),
                )
                .clicked()
                {
                    evenements.push(Evenement::Clic {
                        cle: groupe.cle,
                        index,
                    });
                }
            }
        }
        Reglage::Couleurs {
            cle,
            couleurs,
            choisie,
        } => {
            ui.spacing_mut().item_spacing.x = 0.0;
            for index in dans_l_ordre_de_lecture(ui, couleurs.len()) {
                let (nom, couleur) = &couleurs[index];
                if composants::pastille_de(ui, couleur, *choisie == Some(index), nom).clicked() {
                    evenements.push(Evenement::Clic { cle, index });
                }
            }
        }
        Reglage::Compteur {
            cle,
            etiquette,
            valeur,
            aide,
        } => {
            let mut nouvelle = *valeur;
            let mut change = false;
            for partie in dans_l_ordre_de_lecture(ui, 2) {
                if partie == 0 {
                    ui.label(RichText::new(etiquette).color(j.texte_second));
                } else {
                    change = composants::compteur(ui, &mut nouvelle, aide);
                }
            }
            if change {
                evenements.push(Evenement::Valeur {
                    cle,
                    valeur: nouvelle,
                });
            }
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

    /// La fin de la rangée se pose de droite à gauche, mais se lit de gauche à droite comme
    /// son début : les articles d'un groupe dans leur ordre, et le compteur — moins, la
    /// valeur, plus — à droite de son étiquette. Vu à l'envers sous Xvfb, le 2026-11-21 :
    /// aligner allait du bas à la gauche, et le compteur se lisait « + 0 − Écart ».
    #[test]
    fn la_fin_de_la_rangee_se_lit_de_gauche_a_droite() {
        use egui::{Event, PointerButton};
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let rangee = Rangee {
            debut: Vec::new(),
            fin: vec![
                Reglage::Groupe(Groupe::new(
                    "groupe",
                    Genre::Actions,
                    (0..3)
                        .map(|i| Article::new(Icone::Aligner(i), "x"))
                        .collect(),
                )),
                Reglage::Compteur {
                    cle: "compteur",
                    etiquette: "E".into(),
                    valeur: 5,
                    aide: "a".into(),
                },
            ],
        };
        let passe = |evenements: Vec<Event>| {
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 40.0))),
                events: evenements,
                ..RawInput::default()
            };
            let mut recus = Vec::new();
            let mut sortie = ctx.run_ui(entree, |ui| recus = dessiner_rangee(ui, &rangee));
            sortie.textures_delta.clear();
            recus
        };
        passe(Vec::new());
        // Un clic tous les 3 points, de gauche à droite, au milieu de la rangée.
        let mut vus = Vec::new();
        for x in (240..600).step_by(3) {
            let p = Pos2::new(x as f32, 20.0);
            let bouton = |pressed| Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            passe(vec![Event::PointerMoved(p)]);
            passe(vec![bouton(true)]);
            vus.extend(passe(vec![bouton(false)]));
            // Hors de tout, pour qu'un champ saisi au clic rende la main.
            passe(vec![Event::PointerGone]);
        }
        let mut articles: Vec<usize> = vus
            .iter()
            .filter_map(|e| match e {
                Evenement::Clic {
                    cle: "groupe",
                    index,
                } => Some(*index),
                _ => None,
            })
            .collect();
        articles.dedup();
        assert_eq!(articles, [0, 1, 2], "{vus:?}");
        let mut valeurs: Vec<u32> = vus
            .iter()
            .filter_map(|e| match e {
                Evenement::Valeur {
                    cle: "compteur",
                    valeur,
                } => Some(*valeur),
                _ => None,
            })
            .collect();
        valeurs.dedup();
        assert_eq!(valeurs, [4, 6], "{vus:?}");
    }
}
