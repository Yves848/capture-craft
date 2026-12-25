//! Le chrome des fenêtres, décrit une fois (ADR 0024) : la barre de l'éditeur, les réglages de
//! l'outil en main (ADR 0041, ADR 0067), la tête de la bibliothèque, l'accueil. Chaque fenêtre
//! décrit le sien à chaque passe, en données ; egui le dessine, de nuit et de la même forme sous
//! les trois systèmes (`flottant.rs`, ADR 0066). Les clics reviennent en [`Evenement`], que la
//! fenêtre applique.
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
    /// Ce que son nom ne dit pas : la bulle d'une ligne de menu.
    pub aide: Option<&'static str>,
}

impl Article {
    pub fn new(icone: Icone, nom: impl Into<String>) -> Article {
        Article {
            icone,
            nom: nom.into(),
            raccourci: None,
            actif: false,
            permis: true,
            aide: None,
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

    pub fn aide(mut self, aide: &'static str) -> Self {
        self.aide = Some(aide);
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
    /// Le rang des articles qu'un filet sépare de celui d'avant : les familles d'outils.
    pub coupures: Vec<usize>,
}

impl Groupe {
    pub fn new(cle: &'static str, genre: Genre, articles: Vec<Article>) -> Groupe {
        Groupe {
            cle,
            genre,
            articles,
            repli: None,
            coupures: Vec::new(),
        }
    }

    pub fn coupe_avant(mut self, rangs: Vec<usize>) -> Self {
        self.coupures = rangs;
        self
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
    Profil(String),
    /// L'icône du choix en vigueur.
    Icone(Icone),
    /// La couleur en vigueur : une pastille — d'un dégradé, si elle en a plusieurs.
    Couleurs(Vec<Color32>),
    /// Une icône et le nom de ce qui est en vigueur : un thème.
    Nom(Icone, String),
    /// Rien que le chevron : d'autres façons de faire ce que fait le bouton d'à côté.
    Chevron,
}

impl Apercu {
    fn a_dessiner(&self) -> flottant::Apercu<'_> {
        match self {
            Apercu::Profil(nom) => flottant::Apercu::Profil(nom),
            Apercu::Icone(icone) => flottant::Apercu::Icone(*icone),
            Apercu::Couleurs(couleurs) => flottant::Apercu::Couleurs(couleurs),
            Apercu::Nom(icone, nom) => flottant::Apercu::Nom(*icone, nom),
            Apercu::Chevron => flottant::Apercu::Chevron,
        }
    }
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
    /// Le bord gauche de la grille : la recherche s'y aligne.
    pub alignee_sur: f32,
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

/// Une action de l'accueil.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub cle: &'static str,
    pub icone: Icone,
    /// Celle de son badge ; la principale n'en a pas.
    pub teinte: Color32,
    pub nom: String,
    /// Ce qu'elle fait, ou ce qu'elle ouvre : écrit sous la principale, en bulle pour les autres.
    pub detail: String,
    /// Combien de choses elle ouvre.
    pub nombre: Option<usize>,
    pub raccourci: Option<String>,
    /// Celle qu'on vient chercher : pleine, au-dessus des autres.
    pub principale: bool,
}

/// Les dernières captures de l'accueil, la plus récente d'abord.
#[derive(Clone, Debug, PartialEq)]
pub struct Recentes {
    pub cle: &'static str,
    pub titre: String,
    /// Ce qui se lit à leur place quand il n'y en a pas.
    pub vide: String,
    pub captures: Vec<CaptureRecente>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CaptureRecente {
    pub nom: String,
    /// Son aperçu et sa taille, une fois lu.
    pub image: Option<(egui::TextureId, Vec2)>,
}

/// L'accueil : s'il est prêt, des actions, les dernières captures, et ce qui a à se dire.
#[derive(Clone, Debug, PartialEq)]
pub struct Panneau {
    pub titre: String,
    /// « Prêt à capturer », quand le raccourci répond.
    pub sous_titre: String,
    /// Sa bulle : qui prend les captures.
    pub detail: Option<String>,
    /// Le bouton des réglages, en haut à droite : sa clé et son nom.
    pub reglages: Option<(&'static str, String)>,
    pub actions: Vec<Action>,
    pub recentes: Recentes,
    /// Dessous : ce qui ne va pas, une mise à jour, des épingles. Vide le plus souvent.
    pub lignes: Vec<Ligne>,
    /// Tout en bas : ce que devient l'application, la fenêtre fermée.
    pub note: String,
}

/// Ce que le chrome a reçu.
#[derive(Clone, Debug, PartialEq)]
pub enum Evenement {
    /// Le bouton `index` du groupe `cle` — ou l'élément `cle` lui-même, à l'indice 0.
    Clic { cle: &'static str, index: usize },
    /// Le texte du champ `cle` a changé.
    Texte { cle: &'static str, texte: String },
    /// La valeur du compteur `cle` a changé.
    Valeur { cle: &'static str, valeur: u32 },
}

// --- Le rendu par egui -----------------------------------------------------------------------

/// Ce qu'on a sous la main pour annoter, dans l'éditeur comme sur l'écran figé (ADR 0067) : une
/// rangée, et sous elle les réglages de l'outil en main.
#[derive(Clone, Debug, PartialEq)]
pub struct Controles {
    /// Au début de la rangée : le tiroir, le fichier.
    pub debut: Vec<Element>,
    /// En son milieu.
    pub outils: Vec<Element>,
    /// À son bout : l'historique, et la sortie de l'image.
    pub sorties: Vec<Element>,
    /// Ce que règle l'outil en main, ou ce qui est choisi : les menus y montrent ce qu'ils
    /// peuvent de leurs sections.
    pub reglages: Vec<Element>,
}

/// Ce qu'a donné une rangée dessinée.
pub struct ControlesDessines {
    pub evenements: Vec<Evenement>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub cadre: Rect,
    #[cfg_attr(not(test), allow(dead_code))]
    pub forme: Forme,
}

/// Ce qu'une rangée cède quand la place manque, un pas après l'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Forme {
    Pleine,
    /// L'action principale n'a plus que son icône.
    SansNom,
    /// Les outils sont en plus dans un menu.
    Repliee,
}

impl Forme {
    const TOUTES: [Forme; 3] = [Forme::Pleine, Forme::SansNom, Forme::Repliee];
}

/// L'air entre le début d'une rangée, ses outils et son bout, au moins.
const ENTRE_PARTIES: f32 = 12.0;
/// Entre le bord de la fenêtre et ce que porte sa tête.
const BORD_DE_LA_BARRE: f32 = 10.0;

/// La largeur d'une rangée sous cette forme : elle ne dépend pas de l'outil en main, dont les
/// réglages sont ailleurs — rien n'y bouge sous le pointeur.
pub fn largeur_de_la_barre(ctx: &egui::Context, c: &Controles, forme: Forme) -> f32 {
    let parties = [&c.debut, &c.outils, &c.sorties];
    let pleines = parties.iter().filter(|p| !p.is_empty()).count();
    let large: f32 = parties.iter().map(|p| largeur_de(ctx, p, forme)).sum();
    large + ENTRE_PARTIES * pleines.saturating_sub(1) as f32
}

/// La première forme qui tient dans `place`, ou la plus étroite.
fn forme_pour(ctx: &egui::Context, c: &Controles, place: f32) -> Forme {
    Forme::TOUTES
        .into_iter()
        // Un demi-point : la place donnée à cette largeur peut avoir été arrondie.
        .find(|f| largeur_de_la_barre(ctx, c, *f) <= place + 0.5)
        .unwrap_or(Forme::Repliee)
}

/// Dessine la barre de l'éditeur dans `ui`, la tête de la fenêtre : le début à gauche, les outils
/// au milieu de la fenêtre, la sortie à droite. Toutes les largeurs sont connues d'avance : la
/// forme se décide avant de dessiner, et ne bat pas d'une passe à l'autre.
pub fn dessiner_la_barre(ui: &mut Ui, c: &Controles) -> ControlesDessines {
    let ctx = ui.ctx().clone();
    let tete = ui.max_rect();
    composants::barre_de_titre(ui, tete);
    let utile = Rect::from_min_max(
        tete.min + Vec2::new(debut_de_tete(BORD_DE_LA_BARRE), 0.0),
        tete.max - Vec2::new(BORD_DE_LA_BARRE, 0.0),
    );
    let forme = forme_pour(&ctx, c, utile.width());
    let large = |elements: &[Element]| largeur_de(&ctx, elements, forme);
    let apres = |largeur: f32| {
        if largeur > 0.0 {
            largeur + ENTRE_PARTIES
        } else {
            0.0
        }
    };
    let (debut, outils, sorties) = (large(&c.debut), large(&c.outils), large(&c.sorties));
    // Au milieu de la fenêtre, ou poussés par ce qui les borde.
    let milieu = (tete.center().x - outils / 2.0)
        .min(utile.right() - apres(sorties) - outils)
        .max(utile.left() + apres(debut));
    let mut evenements = Vec::new();
    let mut bords = Rect::NOTHING;
    for (elements, gauche, largeur) in [
        (&c.debut, utile.left(), debut),
        (&c.outils, milieu, outils),
        (&c.sorties, utile.right() - sorties, sorties),
    ] {
        let place = Rect::from_x_y_ranges(gauche..=gauche + largeur, utile.y_range());
        if largeur > 0.0 {
            bords = bords.union(place);
            rangee_de(ui, place, elements, forme, &mut evenements);
        }
    }
    ControlesDessines {
        evenements,
        cadre: bords,
        forme,
    }
}

/// Dessine la rangée sur l'écran figé : un panneau au milieu de `ui`, en haut de ce qu'il a.
pub fn dessiner_sur_l_ecran(ui: &mut Ui, c: &Controles) -> ControlesDessines {
    let ctx = ui.ctx().clone();
    let place = ui.max_rect();
    let air = flottant::AIR_DU_PANNEAU;
    let forme = forme_pour(&ctx, c, place.width() - 2.0 * air);
    let largeur = largeur_de_la_barre(&ctx, c, forme) + 2.0 * air;
    let cadre = Rect::from_min_size(
        egui::pos2(place.center().x - largeur / 2.0, place.top()),
        Vec2::new(largeur, flottant::HAUTEUR_DU_PANNEAU),
    );
    flottant::poser_le_panneau(ui.painter(), cadre, flottant::ARRONDI_DU_PANNEAU, true);
    let mut evenements = Vec::new();
    let mut x = cadre.left() + air;
    for elements in [&c.debut, &c.outils, &c.sorties] {
        let large = largeur_de(&ctx, elements, forme);
        if large > 0.0 {
            let partie = Rect::from_x_y_ranges(x..=x + large, cadre.y_range().shrink(air));
            rangee_de(ui, partie, elements, forme, &mut evenements);
            x += large + ENTRE_PARTIES;
        }
    }
    ControlesDessines {
        evenements,
        cadre,
        forme,
    }
}

/// Rassemble des commandes sans changer les clés et les indices que l'éditeur reçoit.
pub fn regrouper(elements: &[Element], cle: &'static str, nom: &str, icone: Icone) -> Element {
    let mut sections = Vec::new();
    for e in elements {
        match e {
            Element::Groupe(g) => sections.push(Section::sans_titre(Reglage::Groupe(g.clone()))),
            Element::Menu(m) => sections.extend(m.sections.clone()),
            Element::Principal { .. } => unreachable!("action principale dans un menu"),
        }
    }
    Element::Menu(Menu {
        cle,
        nom: nom.into(),
        apercu: Apercu::Icone(icone),
        sections,
    })
}

/// Une ligne de profil, une par outil, une pour les menus et une pour Copier.
pub fn hauteur_laterale(c: &Controles) -> f32 {
    let outils = c
        .outils
        .iter()
        .map(|e| match e {
            Element::Groupe(g) => g.articles.len(),
            _ => 0,
        })
        .sum::<usize>();
    (3 + outils) as f32 * (flottant::COTE + flottant::ECART) + 2.0 * flottant::AIR_DU_PANNEAU
}

pub fn dessiner_palette(ui: &mut Ui, c: &Controles) -> Vec<Evenement> {
    let cadre = ui.max_rect();
    flottant::poser_le_panneau(ui.painter(), cadre, flottant::ARRONDI_DU_PANNEAU, true);
    let mut faits = Vec::new();
    let interieur = cadre.shrink(flottant::AIR_DU_PANNEAU);
    let mut y = interieur.top();
    let mut suivant = || {
        let r = Rect::from_min_size(
            egui::pos2(interieur.left(), y),
            Vec2::new(interieur.width(), flottant::COTE),
        );
        y += flottant::COTE + flottant::ECART;
        r
    };
    rangee_de(ui, suivant(), &c.debut, Forme::Pleine, &mut faits);
    let mut menus = Vec::new();
    for e in &c.outils {
        let Element::Groupe(g) = e else {
            menus.push(e.clone());
            continue;
        };
        for (index, a) in g.articles.iter().enumerate() {
            let r = suivant();
            let reponse = ui.interact(
                r,
                ui.scope_id().with(("outil-lateral", index)),
                Sense::click(),
            );
            reponse.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, a.actif, &a.nom)
            });
            let t = flottant::teinte(flottant::Etat {
                choisi: a.actif,
                survol: composants::survol(ui, &reponse, true),
                presse: composants::enfoncement(ui, &reponse, true),
                eteint: false,
            });
            flottant::poser(ui.painter(), r, flottant::ARRONDI, &t);
            let carre = Rect::from_center_size(
                egui::pos2(r.left() + 17.0, r.center().y),
                Vec2::splat(20.0),
            );
            icones::dessiner(
                ui.painter(),
                carre,
                a.icone,
                t.encre,
                apparence::jetons().chrome,
            );
            let nom = composants::ligne_coupee(
                ui.ctx(),
                &a.nom,
                egui::FontId::proportional(apparence::mesures().texte),
                t.encre,
                r.width() - 70.0,
            );
            ui.painter().galley(
                r.left_center() + Vec2::new(34.0, -nom.size().y / 2.0),
                nom,
                t.encre,
            );
            if let Some(touche) = &a.raccourci {
                flottant::touche(
                    ui.painter(),
                    r.right_center() - Vec2::new(28.0, 0.0),
                    touche,
                    t.encre,
                );
            }
            if reponse.clicked() {
                faits.push(Evenement::Clic { cle: g.cle, index });
            }
        }
    }
    menus.extend(c.reglages.iter().cloned());
    let (copier, autres) = c.sorties.split_last().expect("copier");
    menus.extend(autres.iter().cloned());
    rangee_de(ui, suivant(), &menus, Forme::Pleine, &mut faits);
    let largeur = largeur_de(ui.ctx(), std::slice::from_ref(copier), Forme::Pleine);
    let place = suivant();
    let centre = Rect::from_center_size(place.center(), Vec2::new(largeur, place.height()));
    rangee_de(
        ui,
        centre,
        std::slice::from_ref(copier),
        Forme::Pleine,
        &mut faits,
    );
    faits
}

/// Ces éléments, de gauche à droite dans `place`.
fn rangee_de(
    ui: &mut Ui,
    place: Rect,
    elements: &[Element],
    forme: Forme,
    evenements: &mut Vec<Evenement>,
) {
    let interieur = UiBuilder::new()
        .max_rect(place)
        .layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(interieur, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (n, element) in elements.iter().enumerate() {
            if n > 0 {
                espacer(ui, entre(&elements[n - 1], element));
            }
            dessiner_un(ui, element, forme, evenements);
        }
    });
}

/// Laisse `ecart`, avec un filet en son milieu si c'est celui de deux groupes.
fn espacer(ui: &mut Ui, ecart: f32) {
    let (vide, _) = ui.allocate_exact_size(Vec2::new(ecart, flottant::COTE), Sense::hover());
    if ecart == flottant::ENTRE_GROUPES {
        flottant::filet(ui.painter(), vide.center().x, vide.y_range());
    }
}

/// Ce qu'occupent ces éléments, côte à côte.
fn largeur_de(ctx: &egui::Context, elements: &[Element], forme: Forme) -> f32 {
    let un = |e: &Element| match e {
        Element::Groupe(g) if forme == Forme::Repliee && g.repli.is_some() => {
            flottant::largeur_de_menu(ctx, &menu_du_repli(g).apercu.a_dessiner())
        }
        Element::Groupe(g) => largeur_d_un_groupe(g),
        Element::Principal { icone, .. } if forme != Forme::Pleine => flottant::largeur(*icone),
        Element::Principal {
            texte, raccourci, ..
        } => flottant::largeur_du_principal(ctx, texte, raccourci.as_deref()),
        Element::Menu(m) => flottant::largeur_de_menu(ctx, &m.apercu.a_dessiner()),
    };
    elements.iter().map(un).sum::<f32>()
        + elements
            .windows(2)
            .map(|p| entre(&p[0], &p[1]))
            .sum::<f32>()
}

fn largeur_d_un_groupe(g: &Groupe) -> f32 {
    let boutons: f32 = g.articles.iter().map(|a| flottant::largeur(a.icone)).sum();
    let ecarts: f32 = (1..g.articles.len()).map(|i| ecart_avant(g, i)).sum();
    boutons + ecarts
}

/// L'écart avant l'article `rang` de ce groupe.
fn ecart_avant(g: &Groupe, rang: usize) -> f32 {
    if g.coupures.contains(&rang) {
        flottant::ENTRE_GROUPES
    } else {
        flottant::ECART
    }
}

/// L'écart entre deux éléments : celui de deux groupes ; moins autour de l'action principale,
/// dont la couleur la détache assez.
fn entre(a: &Element, b: &Element) -> f32 {
    let principale = |e: &Element| matches!(e, Element::Principal { .. });
    let accole = matches!(b, Element::Menu(m) if m.apercu == Apercu::Chevron);
    if principale(a) && accole {
        flottant::ECART
    } else if principale(a) || principale(b) {
        flottant::ECART + 6.0
    } else {
        flottant::ENTRE_GROUPES
    }
}

fn dessiner_un(ui: &mut Ui, element: &Element, forme: Forme, evenements: &mut Vec<Evenement>) {
    match element {
        Element::Groupe(groupe) if forme == Forme::Repliee && groupe.repli.is_some() => {
            menu_egui(ui, &menu_du_repli(groupe), evenements)
        }
        Element::Groupe(groupe) => groupe_egui(ui, groupe, evenements),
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
                principal: if forme == Forme::Pleine {
                    flottant::Principal::Ecrit
                } else {
                    flottant::Principal::Icone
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

/// Les boutons d'un groupe, côte à côte.
fn groupe_egui(ui: &mut Ui, groupe: &Groupe, evenements: &mut Vec<Evenement>) {
    let cle = groupe.cle;
    for (index, a) in groupe.articles.iter().enumerate() {
        if index > 0 {
            espacer(ui, ecart_avant(groupe, index));
        }
        let bouton = flottant::Bouton {
            raccourci: a.raccourci.as_deref(),
            choisi: a.actif && groupe.genre != Genre::Actions,
            permis: a.permis,
            ..flottant::Bouton::new(a.icone, &a.nom)
        };
        if bouton.montrer(ui).clicked() {
            evenements.push(Evenement::Clic { cle, index });
        }
    }
}

// --- Les réglages de l'outil en main ----------------------------------------------------------

/// Ce que les réglages montrent dans `place` points : pour chaque élément, combien de sections de
/// son menu sont à découvert. Chaque menu en montre d'abord une — la couleur, le style, la
/// taille —, puis la suivante, tant qu'elles tiennent ; le reste garde son bouton de menu.
fn sections_montrees(ctx: &egui::Context, elements: &[Element], place: f32) -> Vec<usize> {
    // Tout, d'abord : sans plus aucun menu, cela peut tenir où une section de moins et le bouton
    // de son menu ne tiendraient pas.
    let tout = elements.iter().map(|e| match e {
        Element::Menu(m) => m
            .sections
            .iter()
            .take_while(|s| !matches!(s.reglage, Reglage::Liste(_)))
            .count(),
        _ => 0,
    });
    let tout: Vec<usize> = tout.collect();
    if largeur_des_reglages(ctx, elements, &tout) <= place {
        return tout;
    }
    let mut montrees = vec![0; elements.len()];
    let mut rang = 0;
    loop {
        let mut encore = false;
        for (i, element) in elements.iter().enumerate() {
            let Element::Menu(menu) = element else {
                continue;
            };
            // Une liste de noms ne se lit que dans un menu ; et ce qui suit une section restée
            // dans le menu y reste avec elle.
            let montrable = montrees[i] == rang
                && menu
                    .sections
                    .get(rang)
                    .is_some_and(|s| !matches!(s.reglage, Reglage::Liste(_)));
            if montrable {
                encore = true;
                montrees[i] += 1;
                if largeur_des_reglages(ctx, elements, &montrees) > place {
                    montrees[i] -= 1;
                }
            }
        }
        if !encore {
            return montrees;
        }
        rang += 1;
    }
}

/// Les morceaux d'un élément, tels qu'ils se posent : ses sections à découvert, puis le menu de
/// celles qui restent.
fn morceaux(element: &Element, montrees: usize) -> (&[Section], Option<Menu>) {
    let Element::Menu(menu) = element else {
        return (&[], None);
    };
    let (a_decouvert, reste) = menu.sections.split_at(montrees);
    let menu = (!reste.is_empty()).then(|| Menu {
        // Ce qui est en vigueur se voit déjà, à découvert : le bouton dit qu'il y en a plus.
        apercu: if montrees > 0 {
            Apercu::Icone(Icone::Reglages)
        } else {
            menu.apercu.clone()
        },
        sections: reste.to_vec(),
        ..menu.clone()
    });
    (a_decouvert, menu)
}

fn largeur_des_reglages(ctx: &egui::Context, elements: &[Element], montrees: &[usize]) -> f32 {
    let mut largeurs = Vec::new();
    for (element, n) in elements.iter().zip(montrees) {
        if !matches!(element, Element::Menu(_)) {
            let seul = std::slice::from_ref(element);
            largeurs.push(largeur_de(ctx, seul, Forme::Pleine));
            continue;
        }
        let (sections, menu) = morceaux(element, *n);
        largeurs.extend(sections.iter().map(|s| largeur_d_un_reglage(ctx, s)));
        largeurs.extend(menu.map(|m| flottant::largeur_de_menu(ctx, &m.apercu.a_dessiner())));
    }
    let ecarts = flottant::ENTRE_GROUPES * largeurs.len().saturating_sub(1) as f32;
    largeurs.iter().sum::<f32>() + ecarts
}

/// L'étiquette d'un nombre à régler, et son air avant lui.
const APRES_L_ETIQUETTE: f32 = 8.0;

fn largeur_d_un_reglage(ctx: &egui::Context, section: &Section) -> f32 {
    match &section.reglage {
        Reglage::Groupe(g) => largeur_d_un_groupe(g),
        Reglage::Couleurs { couleurs, .. } => composants::PASTILLE.x * couleurs.len() as f32,
        Reglage::Compteur { etiquette, .. } => {
            etiquette_de(ctx, etiquette).size().x + APRES_L_ETIQUETTE + composants::LARGEUR_COMPTEUR
        }
        // Jamais à découvert.
        Reglage::Liste(_) => f32::INFINITY,
    }
}

fn etiquette_de(ctx: &egui::Context, texte: &str) -> std::sync::Arc<egui::Galley> {
    let j = apparence::jetons();
    let police = egui::FontId::proportional(apparence::mesures().texte);
    composants::ligne_coupee(ctx, texte, police, j.texte_second, f32::INFINITY)
}

/// Le panneau des réglages, sa place prise : où il se tient, et ce qui s'y montre à découvert. Les
/// deux vont ensemble : redemandé pour la seule largeur du panneau, le choix pourrait différer.
pub struct PlaceDesReglages {
    pub cadre: Rect,
    montrees: Vec<usize>,
}

/// La place du panneau des réglages : centré sur `centre`, son haut en `haut`, dans `bornes`.
pub fn place_des_reglages(
    ctx: &egui::Context,
    elements: &[Element],
    bornes: egui::Rangef,
    centre: f32,
    haut: f32,
) -> PlaceDesReglages {
    let air = 2.0 * flottant::AIR_DU_PANNEAU;
    let montrees = sections_montrees(ctx, elements, bornes.span() - air);
    let largeur = largeur_des_reglages(ctx, elements, &montrees) + air;
    let gauche = (centre - largeur / 2.0)
        .min(bornes.max - largeur)
        .max(bornes.min);
    let cadre = Rect::from_min_size(
        egui::pos2(gauche.round(), haut),
        Vec2::new(largeur, flottant::HAUTEUR_DU_PANNEAU),
    );
    PlaceDesReglages { cadre, montrees }
}

/// Dessine les réglages de l'outil en main sur leur panneau, à la place que donne
/// [`place_des_reglages`]. Les couleurs et les styles s'y voient et se prennent d'un clic ; ce qui
/// ne tient pas est dans un menu (ADR 0067).
pub fn dessiner_les_reglages(
    ui: &mut Ui,
    elements: &[Element],
    place: &PlaceDesReglages,
    sur_l_ecran: bool,
) -> Vec<Evenement> {
    let cadre = place.cadre;
    let air = flottant::AIR_DU_PANNEAU;
    let rayon = flottant::ARRONDI_DU_PANNEAU;
    flottant::poser_le_panneau(ui.painter(), cadre, rayon, sur_l_ecran);
    let mut evenements = Vec::new();
    let interieur = UiBuilder::new()
        .max_rect(cadre.shrink(air))
        .layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(interieur, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut premier = true;
        let mut separer = |ui: &mut Ui| {
            if !std::mem::take(&mut premier) {
                espacer(ui, flottant::ENTRE_GROUPES);
            }
        };
        for (element, &n) in elements.iter().zip(&place.montrees) {
            if !matches!(element, Element::Menu(_)) {
                separer(ui);
                dessiner_un(ui, element, Forme::Pleine, &mut evenements);
                continue;
            }
            let (sections, menu) = morceaux(element, n);
            for section in sections {
                separer(ui);
                reglage_a_decouvert(ui, &section.reglage, &mut evenements);
            }
            if let Some(menu) = menu {
                separer(ui);
                menu_egui(ui, &menu, &mut evenements);
            }
        }
    });
    evenements
}

/// Un réglage à découvert : les mêmes choix que dans un menu, sur une ligne.
fn reglage_a_decouvert(ui: &mut Ui, reglage: &Reglage, evenements: &mut Vec<Evenement>) {
    match reglage {
        Reglage::Groupe(groupe) => groupe_egui(ui, groupe, evenements),
        Reglage::Couleurs {
            cle,
            couleurs,
            choisie,
        } => {
            for (index, (nom, couleur)) in couleurs.iter().enumerate() {
                let choisie = *choisie == Some(index);
                if composants::pastille_de(ui, couleur, choisie, nom).clicked() {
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
            let galee = etiquette_de(ui.ctx(), etiquette);
            let taille = galee.size() + Vec2::new(APRES_L_ETIQUETTE, 0.0);
            let (place, _) = ui.allocate_exact_size(taille, Sense::hover());
            ui.painter()
                .galley(place.min, galee, apparence::jetons().texte_second);
            let mut nouvelle = *valeur;
            let change = ui
                .scope(|ui| composants::compteur(ui, &mut nouvelle, aide))
                .inner;
            if change {
                evenements.push(Evenement::Valeur {
                    cle,
                    valeur: nouvelle,
                });
            }
        }
        // Jamais à découvert.
        Reglage::Liste(_) => {}
    }
}

/// Là où commence ce que porte une tête de fenêtre, depuis son bord gauche : sous macOS, après
/// les boutons de la fenêtre ; ailleurs, à `marge`.
fn debut_de_tete(marge: f32) -> f32 {
    if apparence::mesures().barre_fondue {
        plateforme::retrait_des_feux() + 2.0
    } else {
        marge
    }
}

/// Ouvre la page qui remplace le contenu d'une fenêtre — le Studio, une comparaison, l'aperçu —,
/// si `dessiner` en a une : il rend alors ce qu'elle a donné. Sous macOS, elle se dessine sous la
/// barre de titre, dont les boutons couvriraient sinon ses premiers mots (issue #308) ; la bande
/// qui les porte déplace la fenêtre. Une page ouverte d'ici n'a pas à le savoir.
pub fn page<R>(ui: &mut Ui, dessiner: impl FnOnce(&mut Ui) -> Option<R>) -> Option<R> {
    if !apparence::mesures().barre_fondue {
        return dessiner(ui);
    }
    let fenetre = ui.max_rect();
    let haut = fenetre.top() + HAUTEUR_DE_TETE;
    let mut dessous = ui.new_child(
        UiBuilder::new()
            .id_salt("page")
            .max_rect(fenetre.with_min_y(haut)),
    );
    // Sans page, rien n'a été dessiné : la fenêtre garde sa propre tête.
    let rendu = dessiner(&mut dessous)?;
    plateforme::fondre_les_barres_de_titre();
    let bande = fenetre.with_max_y(haut);
    ui.painter()
        .rect_filled(bande, 0, apparence::jetons().chrome);
    composants::barre_de_titre(ui, bande);
    Some(rendu)
}

/// Ce que la tête garde à la recherche, au moins, avant que l'action principale perde son nom.
const RECHERCHE_MIN: f32 = 170.0;

/// La hauteur d'une tête de fenêtre. Sous macOS, elle est aussi la barre de titre, dont c'est la
/// hauteur : ses boutons s'alignent sur ceux de la fenêtre.
pub const HAUTEUR_DE_TETE: f32 = 52.0;

/// La marge d'une fenêtre, à gauche et à droite de sa tête et de son pied.
pub const MARGE_DE_FENETRE: f32 = 14.0;
/// Le pied d'une fenêtre.
pub const HAUTEUR_DE_PIED: f32 = 40.0;

/// Dessine la tête de la bibliothèque dans `ui`, la rangée que la fenêtre lui donne : la
/// recherche prend ce que les gestes laissent. Rend ce qu'elle a reçu.
pub fn dessiner_tete(ui: &mut Ui, tete: &Tete) -> Vec<Evenement> {
    let ctx = ui.ctx().clone();
    let rangee = ui.max_rect();
    // Sous macOS, la tête est aussi la barre de titre : ses vides déplacent la fenêtre, et les
    // boutons de la fenêtre en occupent la gauche.
    composants::barre_de_titre(ui, rangee);
    let gauche = debut_de_tete(MARGE_DE_FENETRE + 4.0).max(tete.alignee_sur);
    let utile = rangee
        .with_min_x(rangee.left() + gauche)
        .with_max_x(rangee.right() - BORD_DE_LA_BARRE);
    let entre = 16.0;
    let pleine = largeur_de(&ctx, &tete.gestes, Forme::Pleine);
    let forme = if utile.width() - pleine - entre < RECHERCHE_MIN {
        Forme::SansNom
    } else {
        Forme::Pleine
    };
    let largeur = largeur_de(&ctx, &tete.gestes, forme);
    let mut evenements = Vec::new();
    let debut = utile.right() - largeur;
    let place = utile.with_min_x(debut);
    rangee_de(ui, place, &tete.gestes, forme, &mut evenements);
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
            police: egui::FontId::proportional(apparence::mesures().texte + 2.0),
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
    let bouton = flottant::menu(ui, menu.apercu.a_dessiner(), &menu.nom);
    if matches!(menu.apercu, Apercu::Profil(_)) {
        menu_des_profils(&bouton, menu, evenements);
        return;
    }
    egui::Popup::menu(&bouton)
        // Hors du panneau, dont le bouton est au bord.
        .gap(flottant::AIR_DU_PANNEAU + 6.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let max = (ui.ctx().content_rect().height() - 88.0).max(64.0);
            egui::ScrollArea::vertical()
                .max_height(max)
                .auto_shrink([true, true])
                .show(ui, |ui| {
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
        });
}

/// Le clavier d'un menu de profils reste dans le menu. Entrée choisit une ligne
/// sans déclencher la copie de l'écran figé.
fn menu_des_profils(bouton: &egui::Response, menu: &Menu, evenements: &mut Vec<Evenement>) {
    let Some(Section {
        reglage: Reglage::Liste(g),
        ..
    }) = menu.sections.first()
    else {
        return;
    };
    let actif = g.articles.iter().position(|a| a.actif).unwrap_or_default();
    let nb = g.articles.len();
    let cle = bouton.id.with("ligne-du-profil");
    if bouton.clicked() {
        bouton.ctx.data_mut(|d| d.insert_temp(cle, actif));
    }
    egui::Popup::menu(bouton).gap(6.0).width(260.0).show(|ui| {
        let mut rang = ui
            .ctx()
            .data(|d| d.get_temp::<usize>(cle))
            .unwrap_or(actif)
            .min(nb);
        let (haut, bas, entree, fermer) = ui.input_mut(|i| {
            let mut touche = |k| i.consume_key(egui::Modifiers::NONE, k);
            (
                touche(egui::Key::ArrowUp),
                touche(egui::Key::ArrowDown),
                touche(egui::Key::Enter),
                touche(egui::Key::Escape),
            )
        });
        if fermer {
            ui.close();
            return;
        }
        if haut || bas {
            rang = (rang + if haut { nb } else { 1 }) % (nb + 1);
            ui.ctx().data_mut(|d| d.insert_temp(cle, rang));
        }
        let max = (ui.ctx().content_rect().height() - 110.0).clamp(72.0, 352.0);
        egui::ScrollArea::vertical()
            .max_height(max)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut tour = 0;
                for section in &menu.sections {
                    let Reglage::Liste(g) = &section.reglage else {
                        continue;
                    };
                    if tour > 0 {
                        ui.separator();
                    }
                    for (index, a) in g.articles.iter().enumerate() {
                        let (cadre, ligne) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 32.0),
                            Sense::click(),
                        );
                        let j = apparence::jetons();
                        ligne.widget_info(|| {
                            egui::WidgetInfo::selected(egui::Role::MenuItem, true, a.actif, &a.nom)
                        });
                        let fond = if rang == tour {
                            j.choisi
                        } else if ligne.hovered() {
                            apparence::pose_sur(j.fenetre, j.survol)
                        } else {
                            j.fenetre
                        };
                        ui.painter().rect_filled(cadre, 6.0, fond);
                        if a.actif || g.genre == Genre::Actions {
                            let carre = Rect::from_center_size(
                                cadre.left_center() + Vec2::new(16.0, 0.0),
                                Vec2::splat(16.0),
                            );
                            icones::dessiner(ui.painter(), carre, a.icone, j.texte, fond);
                        }
                        let nom = composants::ligne_coupee(
                            ui.ctx(),
                            &a.nom,
                            egui::FontId::proportional(apparence::mesures().texte),
                            j.texte,
                            (cadre.width() - 42.0).max(0.0),
                        );
                        ui.painter().galley(
                            cadre.left_center() + Vec2::new(32.0, -nom.size().y / 2.0),
                            nom,
                            j.texte,
                        );
                        let ligne = ligne.on_hover_text(&a.nom);
                        if rang == tour && (haut || bas) {
                            ligne.scroll_to_me(None);
                        }
                        if ligne.clicked() || (entree && rang == tour) {
                            evenements.push(Evenement::Clic { cle: g.cle, index });
                            ui.close();
                        }
                        tour += 1;
                    }
                }
            });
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
                let touche = a.raccourci.as_deref();
                let mut ligne =
                    composants::ligne_de_menu(ui, icone, coche, a.permis, &a.nom, touche);
                if let Some(aide) = a.aide {
                    ligne = ligne.on_hover_text(aide);
                }
                if ligne.clicked() {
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

/// Les mesures de l'accueil : sa marge, l'action principale, les autres, les dernières captures et
/// la ligne du bas.
const MARGE_DU_PANNEAU: f32 = 20.0;
const HAUTEUR_PRINCIPALE: f32 = 88.0;
const HAUTEUR_D_UNE_ACTION: f32 = 54.0;
const ENTRE_ACTIONS: f32 = 10.0;
const RECENTE: Vec2 = Vec2::new(110.0, 69.0);
/// Combien l'accueil montre de captures.
pub const RECENTES: usize = 4;
const HAUTEUR_DE_LA_NOTE: f32 = 40.0;

/// Dessine l'accueil dans `ui`, toute la fenêtre. Rend aussi l'écart, en points, entre la
/// dernière ligne et le pied — négatif quand elles se chevauchent : la fenêtre ne grandit pas
/// d'elle-même avec ses lignes.
pub fn dessiner_panneau(ui: &mut Ui, panneau: &Panneau) -> (Vec<Evenement>, f32) {
    let ctx = ui.ctx().clone();
    let j = apparence::jetons();
    let m = apparence::mesures();
    let mut evenements = Vec::new();
    let fenetre = ui.max_rect();
    flottant::poser_la_fenetre(ui.painter(), fenetre);

    // La tête : l'icône de l'application, son nom, s'il est prêt, et les réglages. Sous macOS, les
    // boutons de la fenêtre sont au-dessus, les réglages en face d'eux.
    let haut = if m.barre_fondue { 50.0 } else { 18.0 };
    composants::barre_de_titre(ui, fenetre.with_max_y(fenetre.top() + haut + 44.0));
    let marge = MARGE_DU_PANNEAU;
    let icone = Rect::from_min_size(fenetre.min + Vec2::new(marge, haut), Vec2::splat(44.0));
    let image = composants::icone_de_l_application(&ctx);
    egui::Image::new((image.id(), icone.size())).paint_at(ui, icone);
    let x = icone.right() + 13.0;
    let titre = ui
        .painter()
        .layout_no_wrap(panneau.titre.clone(), apparence::gras(19.0), j.texte);
    let sous_titre = ui.painter().layout_no_wrap(
        panneau.sous_titre.clone(),
        egui::FontId::proportional(m.petit),
        j.texte_second,
    );
    let y = icone.center().y - (titre.size().y + 2.0 + sous_titre.size().y) / 2.0;
    let dessous = egui::pos2(x, y + titre.size().y + 2.0);
    let place = Rect::from_min_size(dessous, sous_titre.size());
    ui.painter().galley(egui::pos2(x, y), titre, j.texte);
    ui.painter().galley(dessous, sous_titre, j.texte_second);
    if let Some(detail) = &panneau.detail {
        ui.interact(place, ui.scope_id().with("pret"), Sense::hover())
            .on_hover_text(detail);
    }
    if let Some((cle, nom)) = &panneau.reglages {
        let milieu = if m.barre_fondue {
            fenetre.top() + HAUTEUR_DE_TETE / 2.0
        } else {
            icone.center().y
        };
        let coin = Rect::from_min_size(
            egui::pos2(
                fenetre.right() - 12.0 - flottant::COTE,
                milieu - flottant::COTE / 2.0,
            ),
            Vec2::splat(flottant::COTE),
        );
        let mut place = ui.new_child(UiBuilder::new().max_rect(coin));
        let bouton = flottant::Bouton::new(Icone::Reglages, nom);
        if bouton.montrer(&mut place).clicked() {
            evenements.push(Evenement::Clic { cle, index: 0 });
        }
    }

    let pied = fenetre.with_min_y(fenetre.bottom() - HAUTEUR_DE_LA_NOTE);
    let milieu = Rect::from_min_max(
        egui::pos2(fenetre.left() + marge, icone.bottom() + 18.0),
        egui::pos2(fenetre.right() - marge, pied.top()),
    );
    let bas = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(milieu)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(ENTRE_ACTIONS);
                let (principales, autres): (Vec<_>, Vec<_>) =
                    panneau.actions.iter().partition(|a| a.principale);
                for action in principales {
                    if action_principale(ui, action).clicked() {
                        evenements.push(Evenement::Clic {
                            cle: action.cle,
                            index: 0,
                        });
                    }
                }
                let large = ui.available_width() + ENTRE_ACTIONS;
                let large = large / autres.len().max(1) as f32 - ENTRE_ACTIONS;
                ui.horizontal(|ui| {
                    for action in autres {
                        if action_egui(ui, action, large).clicked() {
                            evenements.push(Evenement::Clic {
                                cle: action.cle,
                                index: 0,
                            });
                        }
                    }
                });
                recentes_egui(ui, &panneau.recentes, &mut evenements);
                ui.spacing_mut().item_spacing.y = 8.0;
                if !panneau.lignes.is_empty() {
                    ui.add_space(4.0);
                }
                for ligne in &panneau.lignes {
                    ligne_egui(ui, ligne, &mut evenements);
                }
                ui.min_rect().bottom()
            },
        )
        .inner;

    // Ce que devient l'application, la fenêtre fermée : en bas, discret.
    let petit = egui::FontId::proportional(m.petit);
    let largeur = pied.width() - 2.0 * marge;
    let note = composants::ligne_coupee(&ctx, &panneau.note, petit, j.texte_second, largeur);
    let coin = pied.center() - note.size() / 2.0;
    ui.painter().galley(coin, note, j.texte_second);
    (evenements, pied.top() - bas)
}

/// Les dernières captures de l'accueil : un clic ouvre l'une d'elles dans l'éditeur. Sans aucune,
/// il le dit : une place vide ferait croire qu'elles manquent.
fn recentes_egui(ui: &mut Ui, recentes: &Recentes, evenements: &mut Vec<Evenement>) {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let large = ui.available_width();
    ui.add_space(4.0);
    let petit = egui::FontId::proportional(m.petit);
    let titre = composants::ligne_coupee(ui.ctx(), &recentes.titre, petit, j.texte_second, large);
    let (place, _) = ui.allocate_exact_size(Vec2::new(large, titre.size().y), Sense::hover());
    ui.painter()
        .galley(place.min + Vec2::new(4.0, 0.0), titre, j.texte_second);
    let (rangee, _) = ui.allocate_exact_size(Vec2::new(large, RECENTE.y), Sense::hover());
    let coins = egui::CornerRadius::same(7);
    if recentes.captures.is_empty() {
        ui.painter()
            .rect_filled(rangee, coins, egui::Color32::from_white_alpha(8));
        let police = egui::FontId::proportional(m.texte);
        let vide =
            composants::ligne_coupee(ui.ctx(), &recentes.vide, police, j.texte_second, large);
        let coin = rangee.center() - vide.size() / 2.0;
        ui.painter().galley(coin, vide, j.texte_second);
        return;
    }
    let pas = (large - RECENTE.x) / (RECENTES - 1) as f32;
    for (index, recente) in recentes.captures.iter().take(RECENTES).enumerate() {
        let coin = egui::pos2((rangee.left() + index as f32 * pas).round(), rangee.top());
        let cadre = Rect::from_min_size(coin, RECENTE);
        let id = ui.scope_id().with(("recente", index));
        let reponse = ui.interact(cadre, id, Sense::click());
        reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &recente.nom));
        let t = composants::survol(ui, &reponse, true);
        let peintre = ui.painter();
        let ombre = egui::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: egui::Color32::from_black_alpha(110),
        };
        peintre.add(ombre.as_shape(cadre, coins));
        peintre.rect_filled(cadre, coins, j.bloc);
        if let Some((texture, taille)) = recente.image {
            let uv = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            // Elle remplit sa case ; une petite image, elle, reste entière au milieu.
            let s = (cadre.width() / taille.x)
                .max(cadre.height() / taille.y)
                .min(1.0);
            let image = Rect::from_center_size(cadre.center(), taille * s).intersect(cadre);
            peintre.add(
                egui::epaint::RectShape::filled(image, coins, egui::Color32::WHITE)
                    .with_texture(texture, uv),
            );
        }
        let bord = egui::Stroke::new(1.0, egui::Color32::from_white_alpha(26));
        peintre.rect_stroke(cadre, coins, bord, egui::StrokeKind::Inside);
        if t > 0.0 {
            let anneau = egui::Stroke::new(2.0, j.bord_du_choisi.gamma_multiply(t));
            let dehors = egui::CornerRadius::same(9);
            let cadre = cadre.expand(2.0);
            peintre.rect_stroke(cadre, dehors, anneau, egui::StrokeKind::Outside);
        }
        if reponse.on_hover_text(&recente.nom).clicked() {
            let cle = recentes.cle;
            evenements.push(Evenement::Clic { cle, index });
        }
    }
}

/// L'action qu'on vient chercher : pleine, sur toute la largeur, sa touche au bout.
fn action_principale(ui: &mut Ui, action: &Action) -> egui::Response {
    let m = apparence::mesures();
    let taille = Vec2::new(ui.available_width(), HAUTEUR_PRINCIPALE);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &action.nom));
    let t = composants::survol(ui, &reponse, true);
    let presse = composants::enfoncement(ui, &reponse, true);
    let ctx = ui.ctx().clone();
    let peintre = ui.painter();
    let blanc = egui::Color32::WHITE;
    flottant::poser_le_halo(peintre, cadre, 14);
    flottant::poser_le_plein(peintre, cadre, 14, t, presse);
    let rond = Rect::from_center_size(
        egui::pos2(cadre.left() + 18.0 + 24.0, cadre.center().y),
        Vec2::splat(48.0),
    );
    peintre.rect_filled(
        rond,
        egui::CornerRadius::same(13),
        egui::Color32::from_white_alpha(38),
    );
    let carre = Rect::from_center_size(rond.center(), Vec2::splat(24.0));
    icones::dessiner(
        peintre,
        carre,
        action.icone,
        blanc,
        egui::Color32::TRANSPARENT,
    );
    let mut bout = cadre.right() - 18.0;
    if let Some(touche) = &action.raccourci {
        bout -= flottant::largeur_de_la_touche(&ctx, touche);
        flottant::touche(peintre, egui::pos2(bout, cadre.center().y), touche, blanc);
    }
    let x = rond.right() + 15.0;
    let largeur = bout - 12.0 - x;
    let gras = apparence::gras(m.texte + 3.0);
    let nom = composants::ligne_coupee(&ctx, &action.nom, gras, blanc, largeur);
    let police = egui::FontId::proportional(m.texte);
    // Blanc, comme le nom : une encre plus douce ne se lirait plus sur le haut du dégradé.
    let detail = composants::ligne_coupee(&ctx, &action.detail, police, blanc, largeur);
    let y = cadre.center().y - (nom.size().y + 3.0 + detail.size().y) / 2.0;
    let dessous = y + nom.size().y + 3.0;
    peintre.galley(egui::pos2(x, y), nom, blanc);
    peintre.galley(egui::pos2(x, dessous), detail, blanc);
    reponse
}

/// Une autre action de l'accueil, large de `largeur` : son badge, son nom, et un nombre au bout
/// s'il y en a un. Ce qu'elle fait est dans sa bulle.
fn action_egui(ui: &mut Ui, action: &Action, largeur: f32) -> egui::Response {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let taille = Vec2::new(largeur, HAUTEUR_D_UNE_ACTION);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &action.nom));
    let t = composants::survol(ui, &reponse, true);
    let presse = composants::enfoncement(ui, &reponse, true);
    let ctx = ui.ctx().clone();
    let peintre = ui.painter();
    let voile = (18.0 + 14.0 * t + 10.0 * presse) as u8;
    let coins = egui::CornerRadius::same(12);
    peintre.rect_filled(cadre, coins, egui::Color32::from_white_alpha(voile));
    let badge = Rect::from_center_size(
        egui::pos2(cadre.left() + 14.0 + 13.0, cadre.center().y),
        Vec2::splat(26.0),
    );
    flottant::badge(peintre, badge, action.icone, action.teinte);
    let mut bout = cadre.right() - 14.0;
    if let Some(nombre) = action.nombre {
        let police = egui::FontId::proportional(m.texte);
        let nombre = nombre.to_string();
        let galee = composants::ligne_coupee(&ctx, &nombre, police, j.texte_second, 80.0);
        bout -= galee.size().x;
        let y = cadre.center().y - galee.size().y / 2.0;
        peintre.galley(egui::pos2(bout, y), galee, j.texte_second);
        bout -= 10.0;
    }
    let x = badge.right() + 11.0;
    let gras = apparence::gras(m.texte);
    let nom = composants::ligne_coupee(&ctx, &action.nom, gras, j.texte, bout - x);
    let y = cadre.center().y - nom.size().y / 2.0;
    peintre.galley(egui::pos2(x, y), nom, j.texte);
    if action.detail.is_empty() {
        reponse
    } else {
        reponse.on_hover_text(&action.detail)
    }
}

/// Une ligne d'état de l'accueil : une icône, un texte qui se replie, et son bouton dessous.
fn ligne_egui(ui: &mut Ui, ligne: &Ligne, evenements: &mut Vec<Evenement>) {
    let j = apparence::jetons();
    ui.horizontal_top(|ui| {
        ui.add_space(4.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        let (teinte, encre) = if ligne.alerte {
            (j.erreur, j.texte)
        } else {
            (j.texte_second, j.texte_second)
        };
        icones::dessiner(ui.painter(), carre, ligne.icone, teinte, j.chrome);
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

/// Relance l'essai `nom` sous l'allure de macOS, qui se fixe au démarrage, dans un dossier
/// personnel vide. Vrai dans l'essai relancé : c'est à lui de vérifier.
#[cfg(test)]
pub fn sous_l_allure_de_macos(nom: &str) -> bool {
    const VARIABLE: &str = "CAPTURE_CRAFT_ESSAI_SOUS_MACOS";
    if std::env::var_os(VARIABLE).is_some() {
        println!("essai relancé");
        return true;
    }
    let maison = std::env::temp_dir().join(format!(
        "capture-craft-maison-{}-{}",
        std::process::id(),
        nom.replace("::", "-")
    ));
    std::fs::create_dir_all(&maison).unwrap();
    let sortie = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", nom, "--nocapture"])
        .env(VARIABLE, "1")
        .env("CAPTURE_CRAFT_SYSTEME", "macos")
        .env("HOME", &maison)
        .env("XDG_CONFIG_HOME", maison.join(".config"))
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&maison);
    let texte = format!(
        "{}{}",
        String::from_utf8_lossy(&sortie.stdout),
        String::from_utf8_lossy(&sortie.stderr)
    );
    // Un nom d'essai qui n'existe plus réussirait sans rien vérifier.
    assert!(
        sortie.status.success() && texte.contains("essai relancé"),
        "sous l'allure de macOS :\n{texte}"
    );
    false
}

/// Refuse un texte peint là où macOS pose les boutons de la fenêtre, et une page sans texte, qui
/// n'aurait rien prouvé.
#[cfg(test)]
pub fn rien_sous_les_boutons(page: &str, formes: &[egui::Shape]) {
    fn textes(forme: &egui::Shape, vers: &mut Vec<(String, Rect)>) {
        match forme {
            egui::Shape::Vec(formes) => formes.iter().for_each(|f| textes(f, vers)),
            egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
                vers.push((t.galley.text().to_owned(), t.visual_bounding_rect()));
            }
            _ => {}
        }
    }
    let mut ecrits = Vec::new();
    formes.iter().for_each(|f| textes(f, &mut ecrits));
    assert!(!ecrits.is_empty(), "{page} : rien n'est écrit");
    let boutons = Rect::from_min_size(
        egui::Pos2::ZERO,
        Vec2::new(plateforme::retrait_des_feux(), HAUTEUR_DE_TETE),
    );
    let dessous: Vec<_> = ecrits.iter().filter(|t| t.1.intersects(boutons)).collect();
    assert!(
        dessous.is_empty(),
        "{page} : sous les boutons de la fenêtre, {dessous:?}"
    );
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
            teinte: flottant::BLEU,
            nom: nom.into(),
            detail: "xx".into(),
            nombre: None,
            raccourci: principale.then(|| "⇧⌘4".to_owned()),
            principale,
        };
        Panneau {
            titre: "Capture-Craft".into(),
            sous_titre: "Prêt à capturer".into(),
            detail: None,
            reglages: Some(("reglages", "Réglages".into())),
            actions: vec![
                action("capturer", "Capturer une zone", true),
                action("bibliotheque", "Ouvrir la bibliothèque", false),
                action("editeur", "Ouvrir l'éditeur", false),
            ],
            recentes: Recentes {
                cle: "recente",
                titre: "Dernières captures".into(),
                vide: "xx".into(),
                captures: ["a", "b"]
                    .map(|nom| CaptureRecente {
                        nom: nom.into(),
                        image: None,
                    })
                    .into(),
            },
            lignes,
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
        /// La place des réglages, sous la barre : toute la largeur, ou moins.
        place: f32,
        /// Leur panneau, à la dernière passe.
        panneau: Rect,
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
                place: largeur,
                panneau: Rect::NOTHING,
                places: Vec::new(),
                textes: Vec::new(),
                passes: 0,
            }
        }

        /// Une passe, la barre en haut d'une fenêtre de 500 points et les réglages dessous.
        fn passe(&mut self, barre: &Controles, evenements: Vec<egui::Event>) -> ControlesDessines {
            let mut dessinee = None;
            let mut recus = Vec::new();
            let mut panneau = Rect::NOTHING;
            let (largeur, place) = (self.largeur, self.place);
            self.peindre(evenements, |ui| {
                let rangee = Vec2::new(largeur, HAUTEUR_DE_TETE);
                let rangee = Rect::from_min_size(Pos2::ZERO, rangee);
                ui.scope_builder(UiBuilder::new().max_rect(rangee), |ui| {
                    dessinee = Some(dessiner_la_barre(ui, barre));
                });
                if !barre.reglages.is_empty() {
                    let bornes = egui::Rangef::new(0.0, place);
                    let (centre, haut) = (bornes.center(), HAUTEUR_DE_TETE);
                    let place = place_des_reglages(ui.ctx(), &barre.reglages, bornes, centre, haut);
                    panneau = place.cadre;
                    recus.extend(dessiner_les_reglages(ui, &barre.reglages, &place, false));
                }
            });
            self.panneau = panneau;
            let mut dessinee = dessinee.expect("la barre est dessinée");
            dessinee.evenements.extend(recus);
            dessinee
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
            debut: Vec::new(),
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
                            ("Vert".into(), vec![Color32::GREEN]),
                            ("Noir".into(), vec![Color32::BLACK]),
                        ],
                        choisie: Some(0),
                    }),
                    // Plus étroite que le bouton du menu qu'elle remplace, à découvert.
                    Section::sans_titre(Reglage::Groupe(Groupe::new(
                        "ombre",
                        Genre::Bascules,
                        vec![Article::new(Icone::Ombre, "Ombre")],
                    ))),
                ],
            })],
            sorties: Vec::new(),
        }
    }

    /// Les réglages se montrent tant qu'ils tiennent (issue #89) : sans place, un menu ; avec un
    /// peu plus, sa première section à découvert et le reste dans le menu ; avec toute la place,
    /// plus de menu. Jamais ils ne débordent ni ne laissent de vide à leur bout, et un choix rend
    /// la même clé partout.
    #[test]
    fn les_reglages_se_montrent_tant_qu_ils_tiennent() {
        let barre = menu_de_style();
        let mut essai = Essai::new(800.0);
        let mut formes = Vec::new();
        for place in (60..=400).step_by(10) {
            essai.place = place as f32;
            essai.poser(&barre);
            let vu = ["Double", "Bleu", "Ombre", "Style"].map(|nom| essai.place(nom));
            let a_droite = essai.places.iter().map(|(_, r)| r.right());
            let a_droite = a_droite.fold(0.0, f32::max);
            let panneau = essai.panneau;
            assert!(panneau.right() <= place as f32, "déborde à {place}");
            let vide = panneau.right() - flottant::AIR_DU_PANNEAU - a_droite;
            assert!(vide.abs() < 1.5, "{vide} points de vide à {place}");
            let forme = vu.map(|r| r.is_some());
            if formes.last() != Some(&forme) {
                formes.push(forme);
            }
            for (nom, cle, index) in [
                ("Double", "fleche", 1),
                ("Bleu", "couleur", 1),
                ("Ombre", "ombre", 0),
            ] {
                if essai.place(nom).is_some() {
                    let clic = Evenement::Clic { cle, index };
                    assert_eq!(essai.cliquer(&barre, nom), [clic], "à {place}");
                }
            }
        }
        let [menu, melee, decouvert] = [
            [false, false, false, true],
            [true, false, false, true],
            [true, true, true, false],
        ];
        assert_eq!(formes, [menu, melee, decouvert]);
    }

    /// Un menu de la barre (ADR 0041) s'ouvre sur un clic ; ses choix y sont des tuiles côte à
    /// côte, pas des lignes de texte. Un choix revient sous la clé de sa section — pas celle
    /// du menu —, et le menu se ferme.
    #[test]
    fn un_article_de_menu_rend_son_clic_sous_la_cle_de_sa_section() {
        let barre = menu_de_style();
        let mut essai = Essai::new(800.0);
        essai.place = 60.0;
        essai.poser(&barre);
        assert!(
            essai.place("Double").is_none(),
            "le menu est ouvert d'office"
        );
        assert_eq!(essai.cliquer(&barre, "Style"), Vec::new());
        let double = essai.place("Double").expect("le menu ne s'ouvre pas");
        let courbe = essai.place("Courbe").expect("le menu ne s'ouvre pas");
        assert!(
            double.width() < 2.0 * double.height(),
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
            debut: Vec::new(),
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
            debut: vec![Element::Groupe(Groupe::new(
                "debut",
                Genre::Actions,
                vec![Article::new(Icone::Ouvrir, "Ouvrir")],
            ))],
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

    /// Quand la place manque, « Copier » perd son nom, puis les outils se replient en un menu, et
    /// seulement alors : à chaque largeur rien ne se chevauche ni ne sort de la fenêtre, et au
    /// seuil la forme plus large tient à peine. Le seuil est le même en élargissant et en
    /// rétrécissant, et la forme ne bat pas d'une passe à l'autre.
    #[test]
    fn la_barre_cede_son_nom_puis_ses_outils_faute_de_place() {
        let barre = outils();
        let mut essai = Essai::new(1280.0);
        let mut seuils = |largeurs: Vec<u32>| {
            let mut formes = Vec::new();
            for largeur in largeurs {
                essai.largeur = largeur as f32;
                let posee = essai.poser(&barre);
                let encore = essai.passe(&barre, Vec::new());
                assert_eq!(posee.forme, encore.forme, "la barre bat à {largeur}");
                // Posée, elle ne demande plus de passe : une barre qui se replie et se
                // déplie dans la même image finirait chaque image sous la même forme.
                assert_eq!(essai.passes, 1, "la barre bat à {largeur}");
                let noms = ["Ouvrir", "o0", "o12", "Outil", "Copier"];
                let places: Vec<_> = noms.iter().filter_map(|nom| essai.place(nom)).collect();
                assert!(places[0].left() >= 0.0, "déborde à {largeur}");
                assert!(places.last().unwrap().right() <= largeur as f32);
                let entre = places.windows(2).map(|p| p[1].left() - p[0].right());
                let libre: f32 = entre.clone().sum();
                assert!(entre.fold(f32::MAX, f32::min) >= 0.0, "{places:?}");
                formes.push((largeur, posee.forme, libre));
            }
            formes.sort_by_key(|f| f.0);
            assert!(formes.is_sorted_by(|a, b| a.1 >= b.1), "{formes:?}");
            [Forme::SansNom, Forme::Pleine].map(|forme| {
                let rang = formes.iter().position(|f| f.1 <= forme).unwrap();
                assert!(rang > 0, "jamais plus étroite que {forme:?}");
                let (largeur, _, libre) = formes[rang];
                // Au seuil, les onze outils entre le premier et le dernier, et l'air des parties.
                let un = flottant::largeur(Icone::Fleche) + flottant::ECART;
                let outils = 11.0 * un + flottant::ECART;
                assert!(libre - outils < 40.0, "cède sans besoin à {largeur}");
                largeur
            })
        };
        let en_elargissant = seuils((30..=130).map(|n| n * 10).collect());
        let en_retrecissant = seuils((30..=130).rev().map(|n| n * 10).collect());
        assert_eq!(en_elargissant, en_retrecissant);

        // Repliés, les outils sont un menu qui rend le clic de l'outil.
        essai.largeur = 1280.0;
        assert_eq!(essai.poser(&barre).forme, Forme::Pleine);
        assert!(essai.place("Copier").unwrap().width() > 2.0 * flottant::COTE);
        essai.largeur = 400.0;
        assert_eq!(essai.poser(&barre).forme, Forme::Repliee);
        assert!(essai.place("Copier").unwrap().width() < 2.0 * flottant::COTE);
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
        // Celle qu'on vient chercher prend la largeur ; les autres se la partagent.
        let large = |nom| essai.place(nom).unwrap().width();
        assert!(large("Capturer une zone") > 500.0);
        assert!(large("Ouvrir la bibliothèque") > 230.0);
    }

    /// Le nombre d'un compteur se lit sur la ligne de son étiquette : plus haut que sa place, son
    /// champ la débordait par le bas.
    #[test]
    fn le_nombre_d_un_compteur_est_sur_la_ligne_de_son_etiquette() {
        let reglage = Reglage::Compteur {
            cle: "suivant",
            etiquette: "Suivant".into(),
            valeur: 3,
            aide: "xx".into(),
        };
        let menu = Element::Menu(Menu {
            cle: "menu",
            nom: "Style".into(),
            apercu: Apercu::Icone(Icone::Numero),
            sections: vec![Section::sans_titre(reglage)],
        });
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut centres = Vec::new();
        for _ in 0..2 {
            let mut sortie = ctx.run_ui(RawInput::default(), |ui| {
                let elements = std::slice::from_ref(&menu);
                let bornes = egui::Rangef::new(0.0, 600.0);
                let place = place_des_reglages(ui.ctx(), elements, bornes, 300.0, 20.0);
                dessiner_les_reglages(ui, elements, &place, false);
            });
            sortie.textures_delta.clear();
            let textes = sortie.shapes.iter().filter_map(|forme| match &forme.shape {
                egui::Shape::Text(t) => Some(t.pos.y + t.galley.size().y / 2.0),
                _ => None,
            });
            centres = textes.collect();
        }
        assert_eq!(centres.len(), 2, "{centres:?}");
        assert!((centres[0] - centres[1]).abs() <= 1.0, "{centres:?}");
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
    /// de la fenêtre la plus étroite à une large ; un geste se clique, et un geste éteint ne rend
    /// rien.
    #[test]
    fn la_tete_tient_et_rend_ses_gestes() {
        let tete = Tete {
            alignee_sur: 0.0,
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
                let place = Vec2::new(ui.max_rect().width(), HAUTEUR_DE_TETE);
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
            assert!(
                copier.right() <= largeur - BORD_DE_LA_BARRE + 0.5,
                "{copier:?} à {largeur}"
            );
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
        for (nom, attendu) in [("Annoter", Some(0)), ("Ouvrir", Some(1)), ("Jeter", None)] {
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
    }
}
