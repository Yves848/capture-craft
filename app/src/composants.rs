//! Les contrôles de l'application, dessinés d'après l'allure du système (issue #7, puis
//! issue #16) : bouton d'icône, capsule de la barre d'outils de macOS, boutons de texte,
//! pastille de couleur, touche de clavier, filet, bandeau des messages.
//!
//! Un bouton d'icône anime son icône au survol — l'avancement passe de 0 à 1 en 180 ms,
//! revient en 140 ms — et l'enfonce d'un rien quand on appuie ; d'un coup si le système
//! demande de réduire les animations.
//!
//! Formes, tailles et couleurs viennent de `apparence` : une capsule de 28 pt sous macOS
//! 26, un bouton de 32 px aux coins de 4 sous Windows 11, de 34 aux coins de 6 sous GNOME.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Role, Sense, Shadow, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, emath::easing,
};

use crate::apparence::{self, Dialogue, Jetons, arrondi_de, pose_sur};
use crate::icones::{self, Icone};
use crate::langue::tr;

const DUREE_SURVOL: f32 = 0.18;

/// L'avancement du survol d'un contrôle, de 0 à 1 : vite au départ, doux à l'arrivée.
pub fn survol(ui: &Ui, reponse: &Response, permis: bool) -> f32 {
    let survole = permis && reponse.hovered();
    let duree = apparence::duree(if survole { DUREE_SURVOL } else { 0.14 });
    let t = ui.ctx().animate_bool_with_time_and_easing(
        reponse.id.with("survol"),
        survole,
        duree,
        easing::cubic_out,
    );
    relancer(ui.ctx(), survole, t);
    t
}

/// Une animation qui part de son repos n'en est pas encore sortie : egui ne demande alors
/// pas d'image suivante, et elle attendrait le prochain mouvement de la souris pour avancer.
/// Celle-ci la demande.
pub fn relancer(ctx: &egui::Context, cible: bool, t: f32) {
    if (cible && t <= 0.0) || (!cible && t >= 1.0) {
        ctx.request_repaint();
    }
}

/// Un carré d'icône centré dans `cadre`, calé sur les pixels de l'écran.
fn cadre_d_icone(ui: &Ui, cadre: Rect, cote: f32, presse: f32) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let cote = cote * (1.0 - 0.08 * presse);
    let coin = cadre.center() - Vec2::splat(cote / 2.0);
    let coin = egui::pos2((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
    Rect::from_min_size(coin, Vec2::splat(cote))
}

fn enfoncement(ui: &Ui, reponse: &Response, permis: bool) -> f32 {
    let appuye = permis && reponse.is_pointer_button_down_on();
    ui.ctx()
        .animate_bool_with_time(reponse.id.with("presse"), appuye, apparence::duree(0.07))
}

/// Un trait d'un pixel de l'écran, quelle que soit sa densité : le liseret de macOS, qui
/// fait un demi-point sur un écran Retina.
pub fn liseret(ctx: &egui::Context, couleur: Color32) -> Stroke {
    Stroke::new(1.0 / ctx.pixels_per_point(), couleur)
}

// --- La réponse d'un bouton qui copie ----------------------------------------------------

/// Combien de temps le bouton qui vient de copier le dit, par une coche à la place de son
/// icône.
const DUREE_COCHE: f32 = 1.4;

/// La clé d'un bouton qui confirme son geste : `confirmer` la marque, le bouton qui la porte
/// montre la coche.
pub fn cle(nom: &str) -> Id {
    Id::unique(("reussite", nom))
}

/// Marque la réussite d'un geste : le bouton qui porte cette clé change son icône en coche,
/// le temps de la voir (issue #16). Copier est la sortie du chemin court — le bouton le
/// confirme lui-même, là où l'œil est, que le geste vienne de lui ou du clavier.
pub fn confirmer(ctx: &egui::Context, cle: Id) {
    ctx.data_mut(|d| d.insert_temp(cle, Instant::now()));
    ctx.request_repaint();
}

/// La réussite marquée par `cle` se montre encore : le chrome d'AppKit, qui ne dessine pas
/// la coche lui-même, demande s'il doit la montrer (ADR 0024).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn confirmee(ctx: &egui::Context, cle: Id) -> bool {
    ctx.data(|d| d.get_temp::<Instant>(cle))
        .is_some_and(|depuis| depuis.elapsed().as_secs_f32() < DUREE_COCHE)
}

/// L'icône à montrer, et l'avancement de la coche : de 0 à 1 à son entrée, de 1 à 0 à sa
/// sortie.
fn icone_confirmee(ctx: &egui::Context, cle: Option<Id>, icone: Icone) -> (Icone, f32) {
    let Some(cle) = cle else {
        return (icone, 0.0);
    };
    let Some(depuis) = ctx.data(|d| d.get_temp::<Instant>(cle)) else {
        return (icone, 0.0);
    };
    let ecoule = depuis.elapsed().as_secs_f32();
    if ecoule >= DUREE_COCHE {
        ctx.data_mut(|d| d.remove::<Instant>(cle));
        return (icone, 0.0);
    }
    ctx.request_repaint();
    let entree = apparence::duree(0.22);
    let sortie = apparence::duree(0.2);
    let t = if entree > 0.0 && ecoule < entree {
        easing::back_out(ecoule / entree)
    } else if sortie > 0.0 && ecoule > DUREE_COCHE - sortie {
        (DUREE_COCHE - ecoule) / sortie
    } else {
        1.0
    };
    (Icone::Coche, t)
}

/// Dessine une icône, ou la coche qui la remplace un instant.
#[allow(clippy::too_many_arguments)]
fn dessiner_icone(
    ui: &Ui,
    cle: Option<Id>,
    cadre: Rect,
    cote: f32,
    presse: f32,
    icone: Icone,
    couleur: Color32,
    fond: Color32,
    t: f32,
) {
    let (montree, coche) = icone_confirmee(ui.ctx(), cle, icone);
    let peintre = ui.painter();
    if montree == Icone::Coche {
        let echelle = 0.7 + 0.3 * coche.clamp(0.0, 1.2);
        let carre = cadre_d_icone(ui, cadre, cote * echelle, 0.0);
        icones::dessiner(
            peintre,
            carre,
            Icone::Coche,
            couleur.gamma_multiply(coche.clamp(0.0, 1.0)),
            fond,
            0.0,
        );
    } else {
        icones::dessiner(
            peintre,
            cadre_d_icone(ui, cadre, cote, presse),
            icone,
            couleur,
            fond,
            t,
        );
    }
}

// --- Boutons d'icône et capsules ----------------------------------------------------------

/// Un bouton fait d'une icône. `actif` : l'outil en main, sur sa pastille.
pub fn bouton_icone(
    ui: &mut Ui,
    icone: Icone,
    actif: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
) -> Response {
    bouton_icone_sur(ui, icone, actif, permis, nom, raccourci, None)
}

/// Comme [`bouton_icone`], posé sur `fond` plutôt que sur le chrome — une capsule de la
/// barre d'outils de macOS.
pub fn bouton_icone_sur(
    ui: &mut Ui,
    icone: Icone,
    actif: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
    fond: Option<Color32>,
) -> Response {
    bouton_icone_complet(ui, icone, actif, permis, nom, raccourci, fond, None)
}

#[allow(clippy::too_many_arguments)]
pub fn bouton_icone_complet(
    ui: &mut Ui,
    icone: Icone,
    actif: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
    fond: Option<Color32>,
    cle: Option<Id>,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (cadre, reponse) = ui.allocate_exact_size(m.bouton, sens);
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, permis, actif, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let t = survol(ui, &reponse, permis);
    let presse = enfoncement(ui, &reponse, permis);
    let dessous = fond.unwrap_or(j.chrome);
    let arrondi = arrondi_de(cadre, m.arrondi_actif);
    let peintre = ui.painter();
    let fond_bouton = if actif {
        let f = if t > 0.0 || presse > 0.0 {
            pose_sur(j.actif, j.survol.gamma_multiply(t.max(presse)))
        } else {
            j.actif
        };
        let f = if apparence::systeme() == apparence::Systeme::Windows {
            // Fluent : l'accent coché s'atténue au survol, comme un bouton d'accent.
            j.actif
                .lerp_to_gamma(j.accent_survol, t)
                .lerp_to_gamma(j.accent_presse, presse)
        } else {
            f
        };
        peintre.rect_filled(cadre, arrondi, f);
        f
    } else if permis && (t > 0.0 || presse > 0.0) {
        let voile = j
            .survol
            .lerp_to_gamma(j.presse, presse)
            .gamma_multiply(t.max(presse));
        peintre.rect_filled(cadre, arrondi, voile);
        pose_sur(dessous, voile)
    } else {
        dessous
    };
    let couleur = if actif {
        j.sur_actif
    } else if permis {
        j.texte
    } else {
        j.texte_eteint
    };
    dessiner_icone(
        ui,
        cle,
        cadre,
        m.icone,
        presse,
        icone,
        couleur,
        fond_bouton,
        t,
    );
    infobulle(reponse, nom, raccourci)
}

/// La capsule de verre de macOS 26 qui groupe des boutons de la barre d'outils : un fond
/// presque uni, un liseret d'un pixel, une ombre à peine. Ailleurs, rien : les boutons sont
/// posés nus sur la barre. Rend la couleur sur laquelle les boutons sont posés.
pub fn plateau(ui: &Ui, cadre: Rect) -> Color32 {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    if !m.plateaux {
        return j.chrome;
    }
    let arrondi = arrondi_de(cadre, apparence::CAPSULE);
    let peintre = ui.painter();
    peintre.add(
        Shadow {
            offset: [0, 1],
            blur: 4,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 40 } else { 12 }),
        }
        .as_shape(cadre, arrondi),
    );
    peintre.rect_filled(cadre, arrondi, j.plateau);
    peintre.rect_stroke(
        cadre,
        arrondi,
        liseret(ui.ctx(), j.bord_plateau),
        StrokeKind::Inside,
    );
    j.plateau
}

/// Un bouton d'un groupe de la barre d'outils.
pub struct Article<'a> {
    pub icone: Icone,
    pub actif: bool,
    pub permis: bool,
    pub nom: &'a str,
    pub raccourci: Option<&'a str>,
}

impl<'a> Article<'a> {
    pub fn new(icone: Icone, nom: &'a str) -> Article<'a> {
        Article {
            icone,
            actif: false,
            permis: true,
            nom,
            raccourci: None,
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

    pub fn raccourci(mut self, raccourci: Option<&'a str>) -> Self {
        self.raccourci = raccourci;
        self
    }
}

/// Ce qu'occupe un groupe de `n` boutons d'icône, capsule comprise.
pub fn taille_de_groupe(n: usize) -> Vec2 {
    let m = apparence::mesures();
    let marge = marge_de_plateau();
    Vec2::new(
        n as f32 * (m.bouton.x + m.ecart) - m.ecart + 2.0 * marge,
        m.bouton.y + 2.0 * marge,
    )
}

fn marge_de_plateau() -> f32 {
    let m = apparence::mesures();
    if m.plateaux {
        (m.hauteur_plateau - m.bouton.y) / 2.0
    } else {
        0.0
    }
}

/// Un groupe de boutons d'icône de la barre d'outils, dans le sens de `ui` : sous macOS 26
/// dans une capsule de verre — et, s'il est `exclusif`, avec les filets d'un contrôle
/// segmenté entre ses boutons, comme le groupe à choix unique de `NSToolbar` ; ailleurs, nus
/// sur la barre. Rend la réponse de chaque bouton.
pub fn groupe(ui: &mut Ui, articles: &[Article], exclusif: bool) -> Vec<Response> {
    let m = apparence::mesures();
    let (cadre, _) = ui.allocate_exact_size(taille_de_groupe(articles.len()), Sense::hover());
    let fond = plateau(ui, cadre);
    let interieur = cadre.shrink(marge_de_plateau());
    let mut rangee = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(interieur)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    rangee.spacing_mut().item_spacing.x = m.ecart;
    let mut reponses = Vec::with_capacity(articles.len());
    let mut marques = Vec::with_capacity(articles.len());
    for a in articles {
        let r = bouton_icone_sur(
            &mut rangee,
            a.icone,
            a.actif,
            a.permis,
            a.nom,
            a.raccourci,
            Some(fond),
        );
        marques.push((r.rect, a.actif || (a.permis && r.hovered())));
        reponses.push(r);
    }
    if m.plateaux && exclusif {
        for paire in marques.windows(2) {
            let [(gauche, g), (droite, d)] = paire else {
                continue;
            };
            if !g && !d {
                filet_de_plateau(ui, (gauche.right() + droite.left()) / 2.0, cadre.center().y);
            }
        }
    }
    reponses
}

/// Entre deux boutons d'une capsule de macOS, le filet d'un contrôle segmenté — à mi-chemin
/// entre la capsule et l'encre, comme macOS le trace.
fn filet_de_plateau(ui: &Ui, x: f32, centre_y: f32) {
    let j = apparence::jetons(ui.ctx());
    let ppp = ui.ctx().pixels_per_point();
    let x = (x * ppp).round() / ppp;
    ui.painter().vline(
        x,
        (centre_y - 9.0)..=(centre_y + 9.0),
        Stroke::new(1.0, apparence::melange(j.plateau, j.texte, 0.5)),
    );
}

/// L'écart entre deux groupes de la barre d'outils : une capsule de macOS se tient seule,
/// ailleurs un filet les sépare.
pub fn entre_groupes(ui: &mut Ui) {
    if apparence::mesures().plateaux {
        ui.add_space(8.0);
    } else {
        filet_vertical(ui, 20.0);
    }
}

// --- Menus de la barre (ADR 0041) -----------------------------------------------------------

/// Ce que montre le bouton d'un menu de la barre.
pub enum Apercu<'a> {
    Icone(Icone),
    Couleurs(&'a [Color32]),
}

/// La place du chevron d'un bouton de menu : le V et son air. Elle était de 12 ; à 10, la
/// barre la plus chargée tient encore à 1280 points sous l'allure de Windows, son menu Thème
/// compris (issue #64).
const CHEVRON: f32 = 10.0;

/// Ce qu'occupe le bouton d'un menu de la barre, capsule comprise.
pub fn taille_de_menu() -> Vec2 {
    taille_de_groupe(1) + Vec2::new(CHEVRON, 0.0)
}

/// Le bouton d'un menu de la barre d'outils : ce qui est en vigueur — une icône, une
/// pastille —, et un chevron qui dit qu'il déroule. Sous macOS 26, dans sa capsule de verre ;
/// ailleurs, nu sur la barre. Menu ouvert, il reste comme survolé.
pub fn menu_de_barre(ui: &mut Ui, apercu: Apercu, nom: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let (cadre, reponse) = ui.allocate_exact_size(taille_de_menu(), Sense::click());
    reponse.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let ouvert = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&reponse));
    let fond = plateau(ui, cadre);
    let bouton = cadre.shrink(marge_de_plateau());
    let t = survol(ui, &reponse, true).max(if ouvert { 1.0 } else { 0.0 });
    let presse = enfoncement(ui, &reponse, true);
    let arrondi = arrondi_de(bouton, m.arrondi_actif);
    let dessous = if t > 0.0 || presse > 0.0 {
        let voile = j
            .survol
            .lerp_to_gamma(j.presse, presse)
            .gamma_multiply(t.max(presse));
        ui.painter().rect_filled(bouton, arrondi, voile);
        pose_sur(fond, voile)
    } else {
        fond
    };
    let place = Rect::from_min_size(
        bouton.min + Vec2::new(2.0, 0.0),
        Vec2::new(bouton.width() - CHEVRON - 2.0, bouton.height()),
    );
    match apercu {
        Apercu::Icone(icone) => icones::dessiner(
            ui.painter(),
            cadre_d_icone(ui, place, m.icone, presse),
            icone,
            j.texte,
            dessous,
            t,
        ),
        Apercu::Couleurs(couleurs) => {
            let centre = place.center();
            let rayon = 7.5 - presse;
            let peintre = ui.painter();
            match couleurs {
                [] => {}
                [seule] => {
                    peintre.circle_filled(centre, rayon, *seule);
                }
                _ => {
                    let pixel = 1.0 / ui.ctx().pixels_per_point();
                    peintre.add(disque_degrade(centre, rayon, couleurs, pixel));
                }
            }
            // Un filet la cerne : une pastille de la couleur de la barre s'y perdrait.
            peintre.circle_stroke(
                centre,
                rayon,
                Stroke::new(1.0, j.texte_eteint.gamma_multiply(0.6)),
            );
        }
    }
    // Le chevron : un V ouvert, discret.
    let c = egui::pos2(
        bouton.right() - CHEVRON / 2.0 - 2.0,
        bouton.center().y + 0.5,
    );
    ui.painter().line(
        vec![
            c + Vec2::new(-3.0, -1.5),
            c + Vec2::new(0.0, 1.5),
            c + Vec2::new(3.0, -1.5),
        ],
        Stroke::new(1.4, j.texte_second),
    );
    infobulle(reponse, nom, None)
}

/// L'écart entre deux menus de la barre : chacun dans sa capsule sous macOS, côte à côte
/// ailleurs — un filet entre eux couperait ce qui va ensemble.
pub fn entre_menus(ui: &mut Ui) {
    ui.add_space(if apparence::mesures().plateaux {
        8.0
    } else {
        2.0
    });
}

/// Le titre d'une section de menu, en petit.
pub fn titre_de_section(ui: &mut Ui, titre: &str) {
    let j = apparence::jetons(ui.ctx());
    ui.add_space(2.0);
    ui.label(
        egui::RichText::new(titre)
            .size(apparence::mesures().petit)
            .color(j.texte_second),
    );
}

/// Une ligne de menu : une coche ou une icône, puis un nom — ce qu'une tuile ne dit pas, un
/// nom qu'on a donné soi-même. Le survol la couvre de l'accent, comme un menu du système.
pub fn ligne_de_menu(
    ui: &mut Ui,
    icone: Option<Icone>,
    coche: bool,
    permis: bool,
    nom: &str,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    // Sans couleur à la mise en page : celle de la ligne — éteinte, survolée — se décide
    // après, et `galley` ne la pose que sur ce qui n'en a pas.
    let galee = ui.painter().layout_no_wrap(
        nom.to_owned(),
        egui::FontId::proportional(m.texte),
        Color32::PLACEHOLDER,
    );
    let hauteur = (galee.size().y + 8.0).max(24.0);
    // Sa largeur à elle tant qu'egui mesure le menu, qui offre alors 600 points ; ensuite,
    // celle du menu, que prend la plus large : les lignes s'alignent sous le survol.
    let naturelle = (galee.size().x + 52.0).max(200.0);
    let largeur = if ui.is_sizing_pass() {
        naturelle
    } else {
        naturelle.max(ui.available_width())
    };
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(largeur, hauteur), sens);
    reponse.widget_info(|| WidgetInfo::selected(Role::MenuItem, permis, coche, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let survole = permis && reponse.hovered();
    let peintre = ui.painter();
    if survole {
        peintre.rect_filled(cadre, CornerRadius::same(m.arrondi), j.accent);
    }
    let couleur = match (permis, survole) {
        (false, _) => j.texte_eteint,
        (true, true) => j.sur_accent,
        (true, false) => j.texte,
    };
    let fond = if survole {
        j.accent
    } else {
        ui.visuals().window_fill
    };
    let case = Rect::from_center_size(
        egui::pos2(cadre.left() + 16.0, cadre.center().y),
        Vec2::splat(16.0),
    );
    let montree = if coche { Some(Icone::Coche) } else { icone };
    if let Some(i) = montree {
        icones::dessiner(peintre, case, i, couleur, fond, 0.0);
    }
    peintre.galley(
        egui::pos2(cadre.left() + 32.0, cadre.center().y - galee.size().y / 2.0),
        galee,
        couleur,
    );
    reponse
}

// --- Boutons de texte ----------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Principal,
    Secondaire,
}

/// La forme d'un bouton de texte.
#[derive(Clone, Copy)]
struct Forme {
    hauteur: f32,
    rayon: u8,
    /// Une largeur imposée — les boutons d'un dialogue qui se partagent la rangée.
    largeur: Option<f32>,
    /// La clé de [`confirmer`] que le bouton écoute.
    cle: Option<Id>,
}

impl Forme {
    fn ordinaire() -> Forme {
        let m = apparence::mesures();
        Forme {
            hauteur: m.hauteur_bouton,
            rayon: m.arrondi,
            largeur: None,
            cle: None,
        }
    }

    fn de_barre() -> Forme {
        let m = apparence::mesures();
        Forme {
            hauteur: m.hauteur_bouton_barre,
            rayon: m.arrondi_bouton_barre,
            largeur: None,
            cle: None,
        }
    }
}

/// Le bord d'un bouton de Fluent : un filet, plus sombre en bas en thème clair, plus clair
/// en haut en thème sombre — l'élévation du bouton. Rien ailleurs.
fn bord_fluent(ui: &Ui, cadre: Rect, arrondi: CornerRadius, j: &Jetons, genre: Genre) {
    if apparence::systeme() != apparence::Systeme::Windows {
        return;
    }
    let peintre = ui.painter();
    let (bord, bas) = match genre {
        Genre::Secondaire => (j.bord_bouton, j.bord_bouton_bas),
        Genre::Principal => (
            Color32::from_white_alpha(20),
            Color32::from_black_alpha(if j.sombre { 36 } else { 102 }),
        ),
    };
    peintre.rect_stroke(cadre, arrondi, Stroke::new(1.0, bord), StrokeKind::Inside);
    // Le bas : un trait d'un pixel, entre les arrondis.
    let r = arrondi.sw as f32;
    let y = cadre.bottom() - 0.5 / ui.ctx().pixels_per_point();
    peintre.hline(
        (cadre.left() + r)..=(cadre.right() - r),
        y,
        liseret(ui.ctx(), bas),
    );
}

fn mesures_du_bouton(ui: &Ui, forme: Forme, avec_icone: bool, texte: &str) -> (f32, f32, f32) {
    let m = apparence::mesures();
    let police = FontId::proportional(m.texte);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police.clone(), Color32::WHITE);
    let cote_icone = (m.texte + 3.0).round();
    let largeur_icone = if avec_icone { cote_icone + 6.0 } else { 0.0 };
    let retrait = if forme.rayon == apparence::CAPSULE {
        16.0
    } else {
        (forme.hauteur * 0.5).clamp(11.0, 14.0)
    };
    let largeur = forme
        .largeur
        .unwrap_or(retrait + largeur_icone + galee.size().x + retrait);
    (largeur, largeur_icone + galee.size().x, largeur_icone)
}

pub fn gain_du_bouton_compact(ui: &Ui, texte: &str) -> f32 {
    mesures_du_bouton(ui, Forme::de_barre(), true, texte).0 - apparence::mesures().bouton.x
}

#[allow(clippy::too_many_arguments)]
fn bouton_texte(
    ui: &mut Ui,
    genre: Genre,
    forme: Forme,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let (largeur, contenu, largeur_icone) = mesures_du_bouton(ui, forme, icone.is_some(), texte);
    let cote_icone = (m.texte + 3.0).round();
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(largeur, forme.hauteur), sens);
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, permis, texte));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let t = survol(ui, &reponse, permis);
    let presse = enfoncement(ui, &reponse, permis);
    let arrondi = arrondi_de(cadre, forme.rayon);
    let (fond, encre) = match (genre, permis) {
        (Genre::Principal, true) => (
            j.accent
                .lerp_to_gamma(j.accent_survol, t)
                .lerp_to_gamma(j.accent_presse, presse),
            j.sur_accent,
        ),
        (Genre::Principal, false) => (j.groupe, j.texte_eteint),
        (Genre::Secondaire, _) => {
            let voile = j
                .survol
                .lerp_to_gamma(j.presse, presse)
                .gamma_multiply(t.max(presse));
            (
                pose_sur(j.bouton, voile),
                if permis { j.texte } else { j.texte_eteint },
            )
        }
    };
    ui.painter().rect_filled(cadre, arrondi, fond);
    if permis {
        bord_fluent(ui, cadre, arrondi, &j, genre);
    }
    // Le contenu, centré : icône facultative, puis le mot.
    let mut x = cadre.center().x - contenu / 2.0;
    if let Some(icone) = icone {
        let carre = Rect::from_min_size(
            egui::pos2(x, cadre.center().y - cote_icone / 2.0),
            Vec2::splat(cote_icone),
        );
        dessiner_icone(
            ui, forme.cle, carre, cote_icone, presse, icone, encre, fond, t,
        );
        x += largeur_icone;
    }
    ui.painter().text(
        egui::pos2(x, cadre.center().y),
        Align2::LEFT_CENTER,
        texte,
        FontId::proportional(m.texte),
        encre,
    );
    reponse
}

/// L'action principale : un bouton plein, de l'accent, une icône facultative et un mot.
pub fn bouton_principal(
    ui: &mut Ui,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
    raccourci: Option<&str>,
    detail: Option<&str>,
) -> Response {
    bouton_principal_confirme(ui, icone, texte, permis, raccourci, detail, None)
}

/// Comme [`bouton_principal`], qui montre la coche quand `cle` est confirmée.
pub fn bouton_principal_confirme(
    ui: &mut Ui,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
    raccourci: Option<&str>,
    detail: Option<&str>,
    cle: Option<Id>,
) -> Response {
    let forme = Forme {
        cle,
        ..Forme::ordinaire()
    };
    let reponse = bouton_texte(ui, Genre::Principal, forme, icone, texte, permis);
    infobulle_de_bouton(reponse, texte, raccourci, detail)
}

/// L'action principale posée dans la barre d'outils : sous macOS 26, la capsule « mise en
/// avant », teintée de l'accent, de la hauteur des autres capsules.
pub fn bouton_principal_de_barre(
    ui: &mut Ui,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
    raccourci: Option<&str>,
    detail: Option<&str>,
    cle: Option<Id>,
) -> Response {
    let forme = Forme {
        cle,
        ..Forme::de_barre()
    };
    let reponse = bouton_texte(ui, Genre::Principal, forme, icone, texte, permis);
    infobulle_de_bouton(reponse, texte, raccourci, detail)
}

fn infobulle_de_bouton(
    reponse: Response,
    texte: &str,
    raccourci: Option<&str>,
    detail: Option<&str>,
) -> Response {
    match detail {
        Some(detail) => infobulle(reponse, detail, raccourci),
        None if raccourci.is_some() => infobulle(reponse, texte, raccourci),
        None => reponse,
    }
}

/// Un bouton ordinaire : le fond d'un bouton du système, texte seul.
pub fn bouton_secondaire(ui: &mut Ui, texte: &str) -> Response {
    bouton_texte(ui, Genre::Secondaire, Forme::ordinaire(), None, texte, true)
}

fn bouton_de_dialogue(
    ui: &mut Ui,
    texte: &str,
    principal: bool,
    largeur: f32,
    hauteur: f32,
    rayon: u8,
) -> Response {
    let genre = if principal {
        Genre::Principal
    } else {
        Genre::Secondaire
    };
    let forme = Forme {
        hauteur,
        rayon,
        largeur: Some(largeur),
        cle: None,
    };
    bouton_texte(ui, genre, forme, None, texte, true)
}

// --- Dialogues ---------------------------------------------------------------------------------

/// Le rôle d'un bouton de dialogue : il décide de sa place, qui change d'un système à
/// l'autre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reponse {
    /// L'action attendue, de l'accent, que ↩ déclenche.
    Principale,
    /// Une autre issue — « Ne pas enregistrer ».
    Autre,
    /// Renoncer : Échap la déclenche.
    Annuler,
}

/// L'ordre des boutons d'un dialogue sur ce système, de gauche à droite — ou de haut en bas
/// pour l'alerte de macOS, aux boutons empilés.
pub fn ordre_des_reponses(dialogue: Dialogue) -> [Reponse; 3] {
    match dialogue {
        // NSAlert : le bouton par défaut en tête, Annuler, puis l'autre issue.
        Dialogue::Alerte => [Reponse::Principale, Reponse::Annuler, Reponse::Autre],
        // ContentDialog : Primary, Secondary, Close.
        Dialogue::Contenu => [Reponse::Principale, Reponse::Autre, Reponse::Annuler],
        // AdwAlertDialog : Annuler d'abord, l'action suggérée au bout.
        Dialogue::Adwaita => [Reponse::Annuler, Reponse::Autre, Reponse::Principale],
    }
}

/// L'icône de l'application, en texture, pour l'alerte de macOS et l'accueil.
pub fn icone_de_l_application(ctx: &egui::Context) -> egui::TextureHandle {
    let id = Id::unique("icone-de-l-application");
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let cote = 128;
    let image = crate::icone_application::rendre(cote, crate::icone_application::Variante::Carre);
    let texture = ctx.load_texture(
        "icone-de-l-application",
        egui::ColorImage::from_rgba_unmultiplied([cote as usize, cote as usize], image.octets()),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// Une question posée par une fenêtre, avec trois issues : la forme du système — l'alerte
/// de macOS, le `ContentDialog` de Windows 11, l'`AdwAlertDialog` de GNOME. `etiquettes`
/// nomme la principale, l'autre et l'annulation. Rend l'issue choisie ; Échap, ou un clic
/// hors du dialogue, annule ; ↩ choisit la principale.
pub fn dialogue(
    ctx: &egui::Context,
    id: Id,
    titre: &str,
    texte: &str,
    etiquettes: [&str; 3],
) -> Option<Reponse> {
    // Sous macOS, l'alerte du système, en feuille sur la fenêtre (ADR 0024).
    if crate::chrome::natif()
        && let Some(reponse) = crate::appkit::alerte(
            ctx,
            id,
            titre,
            texte,
            etiquettes,
            ordre_des_reponses(Dialogue::Alerte),
        )
    {
        return reponse;
    }
    let j = apparence::jetons(ctx);
    let m = apparence::mesures();
    let etiquette = |r: Reponse| match r {
        Reponse::Principale => etiquettes[0],
        Reponse::Autre => etiquettes[1],
        Reponse::Annuler => etiquettes[2],
    };
    let ordre = ordre_des_reponses(m.dialogue);
    let mut choix = None;
    let cadre = egui::Frame::new()
        .fill(j.fenetre)
        .stroke(liseret(ctx, j.filet))
        .corner_radius(CornerRadius::same(m.arrondi_fenetre))
        .shadow(apparence::ombre_de_fenetre(&j, m))
        .inner_margin(egui::Margin::ZERO);
    let modal = egui::Modal::new(id)
        .frame(cadre)
        .backdrop_color(Color32::from_black_alpha(if j.sombre { 90 } else { 40 }))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            match m.dialogue {
                Dialogue::Alerte => {
                    let largeur = 260.0;
                    let marge = 16.0;
                    ui.set_width(largeur);
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 22,
                            right: 22,
                            top: 22,
                            bottom: 0,
                        })
                        .show(ui, |ui| {
                            ui.set_width(largeur - 44.0);
                            let icone = icone_de_l_application(ui.ctx());
                            ui.add(egui::Image::new((icone.id(), Vec2::splat(56.0))));
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new(titre)
                                    .font(apparence::gras(m.texte))
                                    .color(j.texte),
                            );
                            ui.add_space(10.0);
                            ui.label(egui::RichText::new(texte).color(j.texte));
                        });
                    ui.add_space(16.0);
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: marge as i8,
                            right: marge as i8,
                            top: 0,
                            bottom: marge as i8,
                        })
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 6.0;
                                for r in ordre {
                                    if bouton_de_dialogue(
                                        ui,
                                        etiquette(r),
                                        r == Reponse::Principale,
                                        largeur - 2.0 * marge,
                                        28.0,
                                        apparence::CAPSULE,
                                    )
                                    .clicked()
                                    {
                                        choix = Some(r);
                                    }
                                }
                            });
                        });
                }
                Dialogue::Contenu => {
                    let largeur = 520.0;
                    ui.set_width(largeur);
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_width(largeur - 48.0);
                            ui.label(
                                egui::RichText::new(titre)
                                    .font(apparence::gras(m.titre))
                                    .color(j.texte),
                            );
                            ui.add_space(12.0);
                            ui.label(egui::RichText::new(texte).color(j.texte));
                            ui.add_space(4.0);
                        });
                    // La bande des boutons, au fond un ton plus sombre, aux coins bas
                    // arrondis comme le dialogue.
                    let reste = ui.available_rect_before_wrap();
                    let bande = Rect::from_min_size(reste.min, Vec2::new(largeur, 80.0));
                    let r = m.arrondi_fenetre;
                    ui.painter().rect_filled(
                        bande,
                        CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: r,
                            se: r,
                        },
                        j.pied_dialogue,
                    );
                    ui.painter()
                        .hline(bande.x_range(), bande.top(), Stroke::new(1.0, j.filet));
                    let ecart = 8.0;
                    let chaque = (largeur - 48.0 - 2.0 * ecart) / 3.0;
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(bande.shrink(24.0))
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = ecart;
                            for r in ordre {
                                if bouton_de_dialogue(
                                    ui,
                                    etiquette(r),
                                    r == Reponse::Principale,
                                    chaque,
                                    m.hauteur_bouton,
                                    m.arrondi,
                                )
                                .clicked()
                                {
                                    choix = Some(r);
                                }
                            }
                        },
                    );
                    ui.allocate_rect(bande, Sense::hover());
                }
                Dialogue::Adwaita => {
                    let largeur = 440.0;
                    ui.set_width(largeur);
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 30,
                            right: 30,
                            top: 32,
                            bottom: 24,
                        })
                        .show(ui, |ui| {
                            ui.set_width(largeur - 60.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(titre)
                                        .font(apparence::gras(m.titre))
                                        .color(j.texte),
                                );
                                ui.add_space(10.0);
                                ui.add(
                                    egui::Label::new(egui::RichText::new(texte).color(j.texte))
                                        .halign(egui::Align::Center)
                                        .wrap(),
                                );
                            });
                        });
                    // Côte à côte, de largeurs égales, s'ils y tiennent ; sinon empilés, la
                    // réponse suggérée en haut, comme le fait libadwaita.
                    let ecart = 12.0;
                    let utile = largeur - 48.0;
                    let chaque = (utile - 2.0 * ecart) / 3.0;
                    let police = egui::FontId::proportional(m.texte);
                    let plus_large = etiquettes
                        .iter()
                        .map(|e| {
                            ui.painter()
                                .layout_no_wrap((*e).to_owned(), police.clone(), j.texte)
                                .size()
                                .x
                        })
                        .fold(0.0, f32::max);
                    let empiles = plus_large + 2.0 * 16.0 > chaque;
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 0,
                            bottom: 24,
                        })
                        .show(ui, |ui| {
                            let mut rangee = |ui: &mut Ui, r: Reponse, largeur: f32| {
                                if bouton_de_dialogue(
                                    ui,
                                    etiquette(r),
                                    r == Reponse::Principale,
                                    largeur,
                                    40.0,
                                    apparence::CAPSULE,
                                )
                                .clicked()
                                {
                                    choix = Some(r);
                                }
                            };
                            if empiles {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = ecart;
                                    for r in ordre.into_iter().rev() {
                                        rangee(ui, r, utile);
                                    }
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = ecart;
                                    for r in ordre {
                                        rangee(ui, r, chaque);
                                    }
                                });
                            }
                        });
                }
            }
        });
    if choix.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        choix = Some(Reponse::Principale);
    }
    if modal.should_close() && choix.is_none() {
        choix = Some(Reponse::Annuler);
    }
    choix
}

// --- Le reste --------------------------------------------------------------------------------

/// Une pastille de couleur. Choisie, un anneau d'accent l'entoure, séparé d'elle par le
/// fond.
pub fn pastille(ui: &mut Ui, couleur: Color32, choisie: bool, nom: &str) -> Response {
    pastille_de(ui, &[couleur], choisie, nom)
}

/// Une pastille d'une couleur, ou d'un dégradé de plusieurs, du haut gauche au bas droit :
/// celui d'un fond de cadre (issue #44).
pub fn pastille_de(ui: &mut Ui, couleurs: &[Color32], choisie: bool, nom: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let couleur = couleurs.first().copied().unwrap_or(Color32::TRANSPARENT);
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(24.0, 28.0), Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, choisie, nom));
    if ui.is_rect_visible(cadre) {
        let t = survol(ui, &reponse, true);
        let presse = enfoncement(ui, &reponse, true);
        let centre = cadre.center();
        let peintre = ui.painter();
        let rayon = 7.5 + 0.8 * t - 1.0 * presse;
        if couleurs.len() > 1 {
            let pixel = 1.0 / ui.ctx().pixels_per_point();
            peintre.add(disque_degrade(centre, rayon, couleurs, pixel));
        } else {
            peintre.circle_filled(centre, rayon, couleur);
        }
        // Une pastille de la couleur du fond, ou presque, s'y perdrait : un filet la cerne.
        let proche_du_fond = |c: Color32| {
            let lum = |c: Color32| c.r() as i32 + c.g() as i32 + c.b() as i32;
            (lum(c) - lum(j.chrome)).abs() < 240
        };
        if proche_du_fond(couleur) {
            peintre.circle_stroke(centre, rayon, Stroke::new(1.0, j.texte_eteint));
        }
        if choisie {
            peintre.circle_stroke(centre, 10.6, Stroke::new(2.0, j.accent));
        } else if t > 0.0 {
            peintre.circle_stroke(
                centre,
                10.6,
                Stroke::new(1.0, j.texte_second.gamma_multiply(t)),
            );
        }
    }
    infobulle(reponse, nom, None)
}

/// Un disque peint d'un dégradé, en éventail : le centre et 32 points du tour, chacun de la
/// couleur de sa place sur la diagonale ; la carte graphique mêle entre eux. Son bord s'adoucit
/// sur un `pixel` d'écran, comme celui des disques unis d'egui : un maillage nu se découpe en
/// escalier à côté d'eux.
fn disque_degrade(centre: egui::Pos2, rayon: f32, couleurs: &[Color32], pixel: f32) -> egui::Shape {
    let teinte = |p: egui::Pos2| {
        let t = (((p.x - centre.x) + (p.y - centre.y)) / (4.0 * rayon) + 0.5).clamp(0.0, 1.0);
        let segments = (couleurs.len() - 1) as f32;
        let i = ((t * segments).floor() as usize).min(couleurs.len() - 2);
        let reste = t * segments - i as f32;
        couleurs[i].lerp_to_gamma(couleurs[i + 1], reste)
    };
    let mut maillage = egui::Mesh::default();
    maillage.colored_vertex(centre, teinte(centre));
    const TOUR: u32 = 32;
    // Deux tours : le disque plein, un demi-pixel en deçà du rayon ; puis sa lisière, un
    // demi-pixel au-delà, transparente.
    for k in 0..TOUR {
        let direction = Vec2::angled(k as f32 / TOUR as f32 * std::f32::consts::TAU);
        let p = centre + direction * rayon;
        maillage.colored_vertex(centre + direction * (rayon - pixel / 2.0), teinte(p));
        maillage.colored_vertex(
            centre + direction * (rayon + pixel / 2.0),
            Color32::TRANSPARENT,
        );
    }
    let dedans = |k: u32| 1 + 2 * (k % TOUR);
    let dehors = |k: u32| 2 + 2 * (k % TOUR);
    for k in 0..TOUR {
        maillage.add_triangle(0, dedans(k), dedans(k + 1));
        maillage.add_triangle(dedans(k), dehors(k), dehors(k + 1));
        maillage.add_triangle(dedans(k), dehors(k + 1), dedans(k + 1));
    }
    egui::Shape::mesh(maillage)
}

/// Un nombre qu'on règle : un de moins, le nombre — qu'on tape, ou qu'on tire de côté —, un
/// de plus. Rend vrai s'il a changé. Les deux boutons dispensent de taper des chiffres, qui
/// demandent ⇧ sur la rangée du haut d'un clavier AZERTY.
///
/// Le champ n'a pas de borne au-delà de celles du type : une borne plus étroite ramènerait
/// en silence un nombre plus grand, déjà dans le document, à la borne, au seul affichage.
pub fn compteur(ui: &mut Ui, valeur: &mut u32, nom: &str) -> bool {
    let avant = *valeur;
    ui.spacing_mut().item_spacing.x = 2.0;
    // Moins, le champ, plus — de gauche à droite à la lecture, quel que soit le sens où se
    // pose la rangée.
    let mut parties = [0, 1, 2];
    if ui.layout().prefer_right_to_left() {
        parties.reverse();
    }
    for partie in parties {
        match partie {
            0 => {
                if bouton_icone(
                    ui,
                    Icone::Moins,
                    false,
                    *valeur > 0,
                    tr().commun.un_de_moins,
                    None,
                )
                .clicked()
                {
                    *valeur = valeur.saturating_sub(1);
                }
            }
            1 => {
                let champ = ui.add_sized(
                    Vec2::new(48.0, apparence::mesures().bouton.y - 6.0),
                    egui::DragValue::new(valeur).speed(0.05),
                );
                infobulle(champ, nom, None);
            }
            _ => {
                if bouton_icone(
                    ui,
                    Icone::Plus,
                    false,
                    *valeur < u32::MAX,
                    tr().commun.un_de_plus,
                    None,
                )
                .clicked()
                {
                    *valeur = valeur.saturating_add(1);
                }
            }
        }
    }
    *valeur != avant
}

/// Une touche de clavier, dessinée : un cadre arrondi et son étiquette.
pub fn touche(ui: &mut Ui, etiquette: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let police = FontId::proportional(m.petit);
    let galee = ui
        .painter()
        .layout_no_wrap(etiquette.to_owned(), police, j.texte_second);
    let hauteur = (m.petit + 7.0).round();
    let taille = Vec2::new((galee.size().x + 10.0).max(hauteur), hauteur);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::hover());
    let peintre = ui.painter();
    let arrondi = CornerRadius::same(m.arrondi_touche);
    peintre.rect_filled(cadre, arrondi, j.groupe);
    peintre.rect_stroke(
        cadre,
        arrondi,
        liseret(ui.ctx(), j.filet),
        StrokeKind::Inside,
    );
    peintre.galley(cadre.center() - galee.size() / 2.0, galee, j.texte_second);
    reponse
}

/// Un filet vertical entre deux groupes.
pub fn filet_vertical(ui: &mut Ui, hauteur: f32) {
    let j = apparence::jetons(ui.ctx());
    let (cadre, _) = ui.allocate_exact_size(Vec2::new(9.0, hauteur), Sense::hover());
    let x = (cadre.center().x * ui.ctx().pixels_per_point()).round() / ui.ctx().pixels_per_point();
    ui.painter()
        .vline(x, cadre.y_range(), Stroke::new(1.0, j.filet));
}

/// L'infobulle d'un contrôle : son nom, et sa touche s'il en a une.
pub fn infobulle(reponse: Response, nom: &str, raccourci: Option<&str>) -> Response {
    let nom = nom.to_owned();
    let raccourci = raccourci.map(str::to_owned);
    reponse.on_hover_ui(move |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(&nom);
            if let Some(raccourci) = &raccourci {
                touche(ui, raccourci);
            }
        });
    })
}

/// Le champ de recherche d'une barre d'outils, dans `cadre` : la capsule de verre de macOS
/// 26, la `TextBox` de Fluent au bas souligné, l'entrée grise de GNOME. Une loupe devant,
/// une croix pour l'effacer quand il n'est pas vide. Rend la réponse de la saisie.
pub fn champ_de_recherche(
    ui: &mut Ui,
    cadre: Rect,
    texte: &mut String,
    id: Id,
    invite: &str,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let m = apparence::mesures();
    let systeme = apparence::systeme();
    let focalise = ui.ctx().memory(|mem| mem.has_focus(id));
    let arrondi = match systeme {
        apparence::Systeme::MacOs if m.plateaux => arrondi_de(cadre, apparence::CAPSULE),
        _ => CornerRadius::same(m.arrondi),
    };
    let (fond, bord) = match systeme {
        apparence::Systeme::MacOs if m.plateaux => (j.plateau, Some(j.bord_plateau)),
        apparence::Systeme::MacOs => (j.champ, Some(j.bord_champ)),
        apparence::Systeme::Windows => (
            if focalise { j.fenetre } else { j.champ },
            Some(j.bord_champ),
        ),
        apparence::Systeme::Linux => (j.champ, None),
    };
    let peintre = ui.painter();
    if systeme == apparence::Systeme::MacOs && m.plateaux {
        peintre.add(
            Shadow {
                offset: [0, 1],
                blur: 4,
                spread: 0,
                color: Color32::from_black_alpha(if j.sombre { 40 } else { 12 }),
            }
            .as_shape(cadre, arrondi),
        );
    }
    peintre.rect_filled(cadre, arrondi, fond);
    if let Some(bord) = bord {
        peintre.rect_stroke(cadre, arrondi, liseret(ui.ctx(), bord), StrokeKind::Inside);
    }
    // Ce qui dit que le champ a la main : l'anneau d'accent de macOS et de GNOME, le bas
    // d'accent de Fluent — et, au repos, le bas plus sombre de Fluent.
    match systeme {
        apparence::Systeme::Windows => {
            let (epaisseur, couleur) = if focalise {
                (2.0, j.accent)
            } else {
                (1.0, j.texte_second)
            };
            let r = arrondi.sw as f32;
            peintre.rect_filled(
                Rect::from_min_max(
                    egui::pos2(cadre.left() + r * 0.5, cadre.bottom() - epaisseur),
                    egui::pos2(cadre.right() - r * 0.5, cadre.bottom()),
                ),
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: arrondi.sw,
                    se: arrondi.se,
                },
                couleur,
            );
        }
        _ if focalise => {
            let anneau = cadre.expand(if systeme == apparence::Systeme::Linux {
                1.0
            } else {
                2.0
            });
            peintre.rect_stroke(
                anneau,
                arrondi_de(anneau, arrondi.nw.saturating_add(2)),
                Stroke::new(
                    if systeme == apparence::Systeme::Linux {
                        2.0
                    } else {
                        3.0
                    },
                    j.accent.gamma_multiply(0.5),
                ),
                StrokeKind::Inside,
            );
        }
        _ => {}
    }
    let cote = m.icone.min(16.0);
    let loupe = Rect::from_min_size(
        egui::pos2(
            cadre.left()
                + if arrondi.nw as f32 >= cadre.height() / 2.0 {
                    12.0
                } else {
                    9.0
                },
            cadre.center().y - cote / 2.0,
        ),
        Vec2::splat(cote),
    );
    icones::dessiner(peintre, loupe, Icone::Chercher, j.texte_second, fond, 0.0);
    let effacer = !texte.is_empty();
    let saisie = Rect::from_min_max(
        egui::pos2(loupe.right() + 6.0, cadre.top()),
        egui::pos2(
            cadre.right() - if effacer { 30.0 } else { 10.0 },
            cadre.bottom(),
        ),
    );
    let hauteur = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
    let saisie = Rect::from_center_size(saisie.center(), Vec2::new(saisie.width(), hauteur));
    let reponse = ui.put(
        saisie,
        egui::TextEdit::singleline(texte)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::symmetric(0, 2))
            .hint_text(egui::RichText::new(invite).color(j.texte_second))
            .desired_width(saisie.width()),
    );
    if effacer {
        let croix = Rect::from_center_size(
            egui::pos2(cadre.right() - 16.0, cadre.center().y),
            Vec2::splat(22.0),
        );
        let effacer = ui.interact(croix, id.with("effacer"), Sense::click());
        let t = survol(ui, &effacer, true);
        if t > 0.0 {
            ui.painter()
                .circle_filled(croix.center(), 10.0, j.survol.gamma_multiply(t));
        }
        icones::dessiner(
            ui.painter(),
            Rect::from_center_size(croix.center(), Vec2::splat(14.0)),
            Icone::Fermer,
            j.texte_second,
            fond,
            t,
        );
        if effacer
            .on_hover_text(tr().commun.effacer_la_recherche)
            .clicked()
        {
            texte.clear();
        }
    }
    reponse
}

/// Un échec dit dans une fenêtre : l'icône d'alerte, de la couleur des échecs, puis le
/// texte dans l'encre ordinaire — le rouge du système ne se lit pas assez en texte.
pub fn echec(ui: &mut Ui, texte: &str) {
    let j = apparence::jetons(ui.ctx());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let cote = (ui.text_style_height(&egui::TextStyle::Body)).round();
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(cote), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.fenetre, 0.0);
        ui.add(egui::Label::new(egui::RichText::new(texte).color(j.texte)).wrap());
    });
}

/// Un identifiant stable pour l'animation d'un élément qui n'est pas un contrôle.
pub fn id_d_animation(nom: &str) -> Id {
    Id::unique(("animation", nom))
}

/// Une rangée vide de la barre d'outils, sous macOS, est la barre de titre : on y déplace
/// la fenêtre, et un double-clic l'agrandit, comme le veut le réglage du Dock. `rangee` est
/// la barre entière ; les contrôles posés dessus gardent leurs clics.
pub fn barre_de_titre(ui: &Ui, rangee: Rect) {
    if !apparence::mesures().barre_fondue {
        return;
    }
    let reponse = ui.interact(
        rangee,
        ui.scope_id().with("barre-de-titre"),
        Sense::click_and_drag(),
    );
    if reponse.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if reponse.double_clicked() {
        crate::plateforme::double_clic_sur_la_barre_de_titre(ui.ctx());
    }
}

/// Combien de temps un message reste affiché : un échec plus longtemps qu'une confirmation.
const DUREE_MESSAGE: Duration = Duration::from_secs(4);
const DUREE_ECHEC: Duration = Duration::from_secs(10);

/// Un message du bandeau : une confirmation, ou un échec.
pub struct Message {
    pub texte: String,
    pub erreur: bool,
    pub depuis: Instant,
}

impl Message {
    pub fn info(texte: impl Into<String>) -> Message {
        Message {
            texte: texte.into(),
            erreur: false,
            depuis: Instant::now(),
        }
    }

    pub fn echec(texte: impl Into<String>) -> Message {
        Message {
            texte: texte.into(),
            erreur: true,
            depuis: Instant::now(),
        }
    }

    fn duree(&self) -> Duration {
        if self.erreur {
            DUREE_ECHEC
        } else {
            DUREE_MESSAGE
        }
    }

    pub fn visible(&self) -> bool {
        self.depuis.elapsed() < self.duree()
    }
}

/// Le bandeau des messages, en bas de `zone` : il paraît, reste le temps d'être lu, et
/// s'efface ; un clic le ferme. `nom` distingue les bandeaux de deux fenêtres.
///
/// Sa forme est celle du système : une gélule sombre sous macOS et GNOME — le toast
/// d'Adwaita —, une carte de Fluent qui suit le thème sous Windows.
pub fn bandeau(ctx: &egui::Context, zone: Rect, message: &mut Option<Message>, nom: &str) {
    let visible = message.as_ref().is_some_and(Message::visible);
    let t = ctx.animate_bool_with_time_and_easing(
        id_d_animation(&format!("bandeau-{nom}")),
        visible,
        apparence::duree(if visible { 0.18 } else { 0.24 }),
        easing::cubic_out,
    );
    relancer(ctx, visible, t);
    let Some(m) = message.as_ref() else {
        return;
    };
    if visible {
        ctx.request_repaint_after(m.duree().saturating_sub(m.depuis.elapsed()));
    }
    if t <= 0.0 {
        return;
    }
    let j = apparence::jetons(ctx);
    let mesures = apparence::mesures();
    let carte = mesures.dialogue == Dialogue::Contenu;
    let police = FontId::proportional(mesures.texte);
    let largeur_max = (zone.width() - 96.0).clamp(120.0, 620.0);
    let galee = ctx.fonts_mut(|f| f.layout(m.texte.clone(), police, j.sur_bandeau, largeur_max));
    let (retrait, hauteur_min) = if carte { (14.0, 48.0) } else { (16.0, 36.0) };
    let taille = Vec2::new(
        retrait + 18.0 + 10.0 + galee.size().x + retrait + 2.0,
        (galee.size().y + 18.0).max(hauteur_min),
    );
    let glissement = if apparence::allure().mouvement_reduit {
        0.0
    } else {
        8.0
    };
    let haut = zone.bottom() - 20.0 - taille.y + glissement * (1.0 - t);
    let cadre = Rect::from_min_size(egui::pos2(zone.center().x - taille.x / 2.0, haut), taille);
    let erreur = m.erreur;
    let mut fermer = false;
    egui::Area::new(Id::unique(("bandeau-des-messages", nom)))
        .order(egui::Order::Foreground)
        .fixed_pos(cadre.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
            let peintre = ui.painter();
            let arrondi = if carte {
                CornerRadius::same(mesures.arrondi_fenetre)
            } else {
                arrondi_de(cadre, apparence::CAPSULE)
            };
            peintre.add(
                Shadow {
                    offset: [0, if carte { 8 } else { 4 }],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha(((if carte { 46.0 } else { 70.0 }) * t) as u8),
                }
                .as_shape(cadre, arrondi),
            );
            peintre.rect_filled(cadre, arrondi, j.bandeau.gamma_multiply(t));
            if carte {
                peintre.rect_stroke(
                    cadre,
                    arrondi,
                    Stroke::new(1.0, j.filet.gamma_multiply(t)),
                    StrokeKind::Inside,
                );
            }
            let icone = Rect::from_min_size(
                egui::pos2(cadre.left() + retrait, cadre.center().y - 9.0),
                Vec2::splat(18.0),
            );
            let (forme, couleur) = if erreur {
                (Icone::Alerte, j.erreur_sur_bandeau)
            } else if carte {
                // Fluent : l'icône d'un succès en vert, celle d'un échec en rouge.
                (
                    Icone::Coche,
                    if j.sombre {
                        Color32::from_rgb(0x6c, 0xcb, 0x5f)
                    } else {
                        Color32::from_rgb(0x0f, 0x7b, 0x0f)
                    },
                )
            } else {
                (Icone::Coche, j.sur_bandeau)
            };
            icones::dessiner(
                peintre,
                icone,
                forme,
                couleur.gamma_multiply(t),
                j.bandeau,
                0.0,
            );
            peintre.galley_with_override_text_color(
                egui::pos2(
                    icone.right() + 10.0,
                    cadre.center().y - galee.size().y / 2.0,
                ),
                galee,
                j.sur_bandeau.gamma_multiply(t),
            );
            fermer = reponse.on_hover_text(tr().commun.fermer).clicked();
        });
    if fermer {
        *message = None;
    }
}
