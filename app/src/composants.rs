//! Les contrôles ordinaires de l'application, de nuit et de la même forme sous les trois systèmes
//! (issue #89, ADR 0066) : petit bouton d'icône, boutons de texte, pastille de couleur, touche de
//! clavier, champ de recherche, dialogues, bandeau des messages. Les boutons d'outils, eux, sont
//! dans `flottant`.
//!
//! Au survol, un fond paraît sous le bouton et son icône s'éclaircit, en 180 ms ; il s'en va en 140
//! ms. D'un coup si le système demande de réduire les animations. L'icône, elle, ne bouge pas : elle
//! ne se montre nette qu'aux tailles où elle est dessinée (ADR 0067).

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Role, Sense, Shadow, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, emath::easing,
};

use crate::apparence::{self, Dialogue, arrondi_de, pose_sur};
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

/// Le cadre d'une icône de `taille`, au milieu de `cadre` et calé sur les pixels de l'écran.
pub fn cadre_d_icone(ui: &Ui, cadre: Rect, taille: Vec2) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let coin = cadre.center() - taille / 2.0;
    let coin = egui::pos2((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
    Rect::from_min_size(coin, taille)
}

pub fn enfoncement(ui: &Ui, reponse: &Response, permis: bool) -> f32 {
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
        easing::cubic_out(ecoule / entree)
    } else if sortie > 0.0 && ecoule > DUREE_COCHE - sortie {
        (DUREE_COCHE - ecoule) / sortie
    } else {
        1.0
    };
    (Icone::Coche, t)
}

/// Dessine une icône de `taille`, ou la coche qui la remplace un instant.
#[allow(clippy::too_many_arguments)]
pub fn dessiner_icone(
    ui: &Ui,
    cle: Option<Id>,
    cadre: Rect,
    taille: Vec2,
    icone: Icone,
    couleur: Color32,
    fond: Color32,
) {
    let carre = cadre_d_icone(ui, cadre, taille);
    let (montree, coche) = icone_confirmee(ui.ctx(), cle, icone);
    // Un bouton dont l'icône est une coche la montre comme une autre.
    if montree != icone {
        let couleur = couleur.gamma_multiply(coche.clamp(0.0, 1.0));
        icones::dessiner(ui.painter(), carre, Icone::Coche, couleur, fond);
    } else {
        icones::dessiner(ui.painter(), carre, icone, couleur, fond);
    }
}

// --- Boutons d'icône ----------------------------------------------------------------------

/// Un petit bouton fait d'une icône, posé sur le chrome. `actif` : ce qui est choisi.
pub fn bouton_icone(
    ui: &mut Ui,
    icone: Icone,
    actif: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
) -> Response {
    let j = apparence::jetons();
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
    let voile = j
        .survol
        .lerp_to_gamma(j.presse, presse)
        .gamma_multiply(t.max(presse));
    let dessous = if actif {
        j.fond_choisi(j.chrome)
    } else {
        j.chrome
    };
    let fond = pose_sur(dessous, voile);
    if actif || t > 0.0 || presse > 0.0 {
        let arrondi = CornerRadius::same(m.arrondi);
        ui.painter().rect_filled(cadre, arrondi, fond);
    }
    let couleur = match (permis, actif) {
        (false, _) => j.texte_eteint,
        (true, true) => j.texte,
        (true, false) => apparence::melange(j.icone, j.texte, t),
    };
    let taille = Vec2::splat(m.icone);
    dessiner_icone(ui, None, cadre, taille, icone, couleur, fond);
    infobulle(reponse, nom, raccourci)
}

/// Un filet horizontal d'un pixel, en haut de ce qu'il sépare.
pub fn filet(peintre: &egui::Painter, x: egui::Rangef, y: f32) {
    let pixel = 1.0 / peintre.ctx().pixels_per_point();
    let y = (y / pixel).round() * pixel + pixel / 2.0;
    peintre.hline(x, y, Stroke::new(pixel.max(1.0), apparence::jetons().filet));
}

/// Une ligne de texte, coupée d'un « … » à `largeur`.
pub fn ligne_coupee(
    ctx: &egui::Context,
    texte: &str,
    police: FontId,
    couleur: Color32,
    largeur: f32,
) -> std::sync::Arc<egui::Galley> {
    let format = egui::text::TextFormat::simple(police, couleur);
    let mut job = egui::text::LayoutJob::single_section(texte.to_owned(), format);
    job.wrap = egui::text::TextWrapping::truncate_at_width(largeur.max(0.0));
    ctx.fonts_mut(|f| f.layout_job(job))
}

/// Une rangée qu'on presse, large de ce qui est offert : une rubrique, un projet, une action.
/// Choisie, elle a un fond plus clair. Rend aussi l'avancement de son survol, pour ce
/// qu'on y peint.
pub fn rangee(
    ui: &mut Ui,
    hauteur: f32,
    arrondi: u8,
    choisie: bool,
    nom: &str,
) -> (Rect, Response, f32) {
    let j = apparence::jetons();
    let taille = Vec2::new(ui.available_width(), hauteur);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, true, choisie, nom));
    let t = survol(ui, &reponse, true);
    fond_de_rangee(ui.painter(), cadre, arrondi, choisie, t, j.chrome);
    (cadre, reponse, t)
}

/// Le fond de ce qui se choisit, posé sur `dessous` : plus clair s'il l'est, un voile au survol
/// sinon.
pub fn fond_de_rangee(
    peintre: &egui::Painter,
    cadre: Rect,
    arrondi: u8,
    choisie: bool,
    survol: f32,
    dessous: Color32,
) {
    let j = apparence::jetons();
    let coins = CornerRadius::same(arrondi);
    if choisie {
        peintre.rect_filled(cadre, coins, j.fond_choisi(dessous));
    }
    if survol > 0.0 {
        peintre.rect_filled(cadre, coins, j.survol.gamma_multiply(survol * 0.7));
    }
}

// --- Dans un menu de la barre (ADR 0041) ----------------------------------------------------

/// Le titre d'une section de menu, en petit.
pub fn titre_de_section(ui: &mut Ui, titre: &str) {
    let j = apparence::jetons();
    ui.add_space(2.0);
    ui.label(
        egui::RichText::new(titre)
            .size(apparence::mesures().petit)
            .color(j.texte_second),
    );
}

/// Une ligne de menu : une coche ou une icône, puis un nom — ce qu'une tuile ne dit pas, un
/// nom qu'on a donné soi-même.
pub fn ligne_de_menu(
    ui: &mut Ui,
    icone: Option<Icone>,
    coche: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
) -> Response {
    let j = apparence::jetons();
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
    let touche = raccourci.map(|touche| {
        let police = egui::FontId::proportional(m.petit);
        ui.painter()
            .layout_no_wrap(touche.to_owned(), police, j.texte_second)
    });
    let pour_la_touche = touche.as_ref().map_or(0.0, |t| t.size().x + 16.0);
    let hauteur = (galee.size().y + 8.0).max(28.0);
    // Sa largeur à elle tant qu'egui mesure le menu, qui offre alors 600 points ; ensuite,
    // celle du menu, que prend la plus large : les lignes s'alignent sous le survol.
    let naturelle = (galee.size().x + 52.0 + pour_la_touche).max(200.0);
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
    let mut fond = ui.visuals().window_fill;
    if survole {
        fond = pose_sur(fond, j.survol);
        peintre.rect_filled(cadre, CornerRadius::same(m.arrondi), fond);
    }
    let couleur = if permis { j.texte } else { j.texte_eteint };
    let case = Rect::from_center_size(
        egui::pos2(cadre.left() + 16.0, cadre.center().y),
        Vec2::splat(16.0),
    );
    let montree = if coche { Some(Icone::Coche) } else { icone };
    if let Some(i) = montree {
        icones::dessiner(peintre, case, i, couleur, fond);
    }
    peintre.galley(
        egui::pos2(cadre.left() + 32.0, cadre.center().y - galee.size().y / 2.0),
        galee,
        couleur,
    );
    if let Some(touche) = touche {
        let coin = egui::pos2(
            cadre.right() - 12.0 - touche.size().x,
            cadre.center().y - touche.size().y / 2.0,
        );
        peintre.galley(coin, touche, j.texte_second);
    }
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
}

impl Forme {
    fn ordinaire() -> Forme {
        let m = apparence::mesures();
        Forme {
            hauteur: m.hauteur_bouton,
            rayon: m.arrondi,
            largeur: None,
        }
    }
}

/// L'icône d'un bouton de texte.
const ICONE_D_UN_BOUTON: f32 = 16.0;

fn mesures_du_bouton(ui: &Ui, forme: Forme, avec_icone: bool, texte: &str) -> (f32, f32, f32) {
    let m = apparence::mesures();
    let police = FontId::proportional(m.texte);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police.clone(), Color32::WHITE);
    let cote_icone = ICONE_D_UN_BOUTON;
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

#[allow(clippy::too_many_arguments)]
fn bouton_texte(
    ui: &mut Ui,
    genre: Genre,
    forme: Forme,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
) -> Response {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let (largeur, contenu, largeur_icone) = mesures_du_bouton(ui, forme, icone.is_some(), texte);
    let cote_icone = ICONE_D_UN_BOUTON;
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
    let voile = j
        .survol
        .lerp_to_gamma(j.presse, presse)
        .gamma_multiply(t.max(presse));
    let fond = match genre {
        Genre::Principal if permis => j.accent,
        _ => pose_sur(j.groupe, voile),
    };
    let encre = match genre {
        _ if !permis => j.texte_eteint,
        Genre::Principal => j.sur_accent,
        Genre::Secondaire => j.texte,
    };
    if genre == Genre::Principal && permis {
        crate::flottant::poser_le_plein(ui.painter(), cadre, arrondi.nw, t, presse);
    } else {
        ui.painter().rect_filled(cadre, arrondi, fond);
    }
    // Le contenu, centré : icône facultative, puis le mot.
    let mut x = cadre.center().x - contenu / 2.0;
    if let Some(icone) = icone {
        let carre = Rect::from_min_size(
            egui::pos2(x, cadre.center().y - cote_icone / 2.0),
            Vec2::splat(cote_icone),
        );
        let taille = Vec2::splat(cote_icone);
        dessiner_icone(ui, None, carre, taille, icone, encre, fond);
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

/// L'action principale : un bouton plein, bleu, une icône facultative et un mot.
pub fn bouton_principal(
    ui: &mut Ui,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
    raccourci: Option<&str>,
    detail: Option<&str>,
) -> Response {
    let forme = Forme::ordinaire();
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

/// Un bouton ordinaire, texte seul.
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
    if crate::appkit::natif()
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
    dialogue_dessine(ctx, id, titre, texte, etiquettes)
}

/// Ce qui voile une fenêtre sous son dialogue, en opacité du noir.
pub const VOILE_D_UN_DIALOGUE: u8 = 120;

/// La même question, toujours dessinée par egui : là où l'alerte du système passerait sous la
/// fenêtre, au-dessus de tout, qui la pose.
pub fn dialogue_dessine(
    ctx: &egui::Context,
    id: Id,
    titre: &str,
    texte: &str,
    etiquettes: [&str; 3],
) -> Option<Reponse> {
    let j = apparence::jetons();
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
        .shadow(apparence::ombre_de_fenetre(m))
        .inner_margin(egui::Margin::ZERO);
    let modal = egui::Modal::new(id)
        .frame(cadre)
        .backdrop_color(Color32::from_black_alpha(VOILE_D_UN_DIALOGUE))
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
                    // La bande des boutons, sous un filet, aux coins bas arrondis comme le
                    // dialogue.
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
                        j.chrome,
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

/// Une pastille de couleur. Choisie, un anneau blanc l'entoure, séparé d'elle par le fond : il se
/// voit autour de toute couleur, le bleu des contrôles compris.
pub fn pastille(ui: &mut Ui, couleur: Color32, choisie: bool, nom: &str) -> Response {
    pastille_de(ui, &[couleur], choisie, nom)
}

/// Ce que prend une pastille, son anneau compris.
pub const PASTILLE: Vec2 = Vec2::new(26.0, 28.0);

/// Une pastille d'une couleur, ou d'un dégradé de plusieurs, du haut gauche au bas droit :
/// celui d'un fond de cadre (issue #44).
pub fn pastille_de(ui: &mut Ui, couleurs: &[Color32], choisie: bool, nom: &str) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(PASTILLE, Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, choisie, nom));
    if ui.is_rect_visible(cadre) {
        let t = survol(ui, &reponse, true);
        let presse = enfoncement(ui, &reponse, true);
        let centre = cadre.center();
        disque(ui, centre, 9.0 - presse, couleurs);
        let anneau = |largeur, couleur| {
            let trait_ = Stroke::new(largeur, couleur);
            ui.painter().circle_stroke(centre, 12.0, trait_);
        };
        if choisie {
            anneau(2.0, Color32::WHITE);
        } else if t > 0.0 {
            anneau(1.0, Color32::from_white_alpha(110).gamma_multiply(t));
        }
    }
    infobulle(reponse, nom, None)
}

/// Un disque d'une couleur, ou d'un dégradé de plusieurs, cerné d'un filet : de la couleur de
/// ce qui le porte, il s'y perdrait.
pub fn disque(ui: &Ui, centre: egui::Pos2, rayon: f32, couleurs: &[Color32]) {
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
    let filet = Stroke::new(1.0, Color32::from_white_alpha(56));
    peintre.circle_stroke(centre, rayon - 0.5, filet);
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

/// Ce que prend un [`compteur`] : ses deux boutons, son champ, et leurs écarts.
pub const LARGEUR_COMPTEUR: f32 = 2.0 * 30.0 + CHAMP_DU_COMPTEUR + 2.0 * ENTRE_PARTIES;
const CHAMP_DU_COMPTEUR: f32 = 48.0;
const ENTRE_PARTIES: f32 = 2.0;

/// Un nombre qu'on règle : un de moins, le nombre — qu'on tape, ou qu'on tire de côté —, un
/// de plus. Rend vrai s'il a changé. Les deux boutons dispensent de taper des chiffres, qui
/// demandent ⇧ sur la rangée du haut d'un clavier AZERTY.
///
/// Le champ n'a pas de borne au-delà de celles du type : une borne plus étroite ramènerait
/// en silence un nombre plus grand, déjà dans le document, à la borne, au seul affichage.
pub fn compteur(ui: &mut Ui, valeur: &mut u32, nom: &str) -> bool {
    let avant = *valeur;
    ui.spacing_mut().item_spacing.x = ENTRE_PARTIES;
    // Un champ prend au moins la hauteur d'un bouton : plus haut que sa place, son nombre descendrait.
    let hauteur = apparence::mesures().bouton.y - 6.0;
    ui.spacing_mut().interact_size.y = hauteur;
    ui.spacing_mut().button_padding.y = 0.0;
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
                    Vec2::new(CHAMP_DU_COMPTEUR, hauteur),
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
    let j = apparence::jetons();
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
    peintre.rect_filled(cadre, arrondi, Color32::from_white_alpha(26));
    peintre.galley(cadre.center() - galee.size() / 2.0, galee, j.texte_second);
    reponse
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

/// Le fond et le bord d'un champ de saisie, à peindre avant lui ; bleu, le bord dit qu'il a le
/// clavier.
pub fn cadre_de_champ(focalise: bool) -> egui::Frame {
    let j = apparence::jetons();
    let bord = if focalise { j.accent } else { j.bord_champ };
    egui::Frame::new()
        .fill(j.champ)
        .stroke(Stroke::new(1.0, bord))
        .corner_radius(CornerRadius::same(apparence::mesures().arrondi))
}

/// Un champ de recherche dans `cadre` : une loupe devant, une croix pour l'effacer quand il
/// n'est pas vide. Rend la réponse de la saisie.
pub fn champ_de_recherche(
    ui: &mut Ui,
    cadre: Rect,
    texte: &mut String,
    id: Id,
    invite: &str,
) -> Response {
    let focalise = ui.ctx().memory(|mem| mem.has_focus(id));
    let champ = cadre_de_champ(focalise);
    let (fond, arrondi) = (champ.fill, champ.corner_radius);
    // Au repos, son fond le dit assez ; le bord paraît avec le clavier.
    let bord = if focalise { champ.stroke } else { Stroke::NONE };
    ui.painter()
        .rect(cadre, arrondi, fond, bord, StrokeKind::Inside);
    let allure = Saisie {
        loupe: 20.0,
        police: egui::TextStyle::Body.resolve(ui.style()),
        fond,
    };
    let dedans = cadre.shrink2(Vec2::new(9.0, 0.0));
    saisie_de_recherche(ui, dedans, texte, id, invite, allure)
}

/// L'allure d'une saisie : le côté de sa loupe, sa police, et ce qui la porte.
pub struct Saisie {
    pub loupe: f32,
    pub police: FontId,
    pub fond: Color32,
}

/// La saisie d'une recherche, sans cadre : la loupe, le texte, et la croix au bout.
pub fn saisie_de_recherche(
    ui: &mut Ui,
    cadre: Rect,
    texte: &mut String,
    id: Id,
    invite: &str,
    allure: Saisie,
) -> Response {
    let Saisie {
        loupe: cote,
        police,
        fond,
    } = allure;
    let j = apparence::jetons();
    let loupe = Rect::from_min_size(
        egui::pos2(cadre.left(), cadre.center().y - cote / 2.0),
        Vec2::splat(cote),
    );
    icones::dessiner(ui.painter(), loupe, Icone::Chercher, j.texte_second, fond);
    let effacer = !texte.is_empty();
    let saisie = Rect::from_min_max(
        egui::pos2(loupe.right() + 8.0, cadre.top()),
        egui::pos2(
            cadre.right() - if effacer { 26.0 } else { 0.0 },
            cadre.bottom(),
        ),
    );
    // egui donne à un champ la hauteur d'un bouton au moins, et y pose le texte en haut : à la
    // hauteur de sa ligne, il se centre sur la loupe.
    let hauteur = ui.ctx().fonts_mut(|f| f.row_height(&police));
    let saisie = Rect::from_center_size(saisie.center(), Vec2::new(saisie.width(), hauteur));
    let mut place = ui.new_child(egui::UiBuilder::new().max_rect(saisie));
    place.spacing_mut().interact_size.y = hauteur;
    let reponse = place.add(
        egui::TextEdit::singleline(texte)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .font(police)
            .align(egui::Align2::LEFT_CENTER)
            .hint_text(egui::RichText::new(invite).color(j.texte_second))
            .desired_width(saisie.width()),
    );
    if effacer {
        let croix = Rect::from_center_size(
            egui::pos2(cadre.right() - 10.0, cadre.center().y),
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
            Rect::from_center_size(croix.center(), Vec2::splat(16.0)),
            Icone::Fermer,
            j.texte_second,
            fond,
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
    let j = apparence::jetons();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let cote = (ui.text_style_height(&egui::TextStyle::Body)).round();
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(cote), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.fenetre);
        ui.add(egui::Label::new(egui::RichText::new(texte).color(j.texte)).wrap());
    });
}

/// Un identifiant stable pour l'animation d'un élément qui n'est pas un contrôle.
pub fn id_d_animation(nom: &str) -> Id {
    Id::unique(("animation", nom))
}

/// La tête d'une fenêtre, sous macOS, est aussi sa barre de titre : on y déplace
/// la fenêtre, et un double-clic l'agrandit, comme le veut le réglage du Dock. `rangee` est
/// la tête entière ; les contrôles posés dessus gardent leurs clics.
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
/// s'efface ; un clic le ferme. `nom` distingue les bandeaux de deux fenêtres. C'est une
/// pastille, comme l'état de l'éditeur ; le bord d'un échec est de sa couleur.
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
    let j = apparence::jetons();
    let mesures = apparence::mesures();
    let police = FontId::proportional(mesures.texte);
    let largeur_max = (zone.width() - 96.0).clamp(120.0, 620.0);
    let galee = ctx.fonts_mut(|f| f.layout(m.texte.clone(), police, j.texte, largeur_max));
    const RETRAIT: f32 = 16.0;
    let taille = Vec2::new(
        RETRAIT + 18.0 + 10.0 + galee.size().x + RETRAIT + 2.0,
        (galee.size().y + 18.0).max(36.0),
    );
    let glissement = if apparence::allure().mouvement_reduit {
        0.0
    } else {
        8.0
    };
    let haut = zone.bottom() - 8.0 - taille.y + glissement * (1.0 - t);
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
            let arrondi = CornerRadius::same(crate::flottant::ARRONDI_PASTILLE);
            peintre.add(
                Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha((110.0 * t) as u8),
                }
                .as_shape(cadre, arrondi),
            );
            let fond = j.chrome;
            let bord = if erreur { j.erreur } else { j.accent };
            peintre.rect(
                cadre,
                arrondi,
                fond.gamma_multiply(t),
                Stroke::new(1.0, bord.gamma_multiply(t)),
                StrokeKind::Inside,
            );
            let icone = Rect::from_min_size(
                egui::pos2(cadre.left() + RETRAIT, cadre.center().y - 9.0),
                Vec2::splat(18.0),
            );
            let (montree, couleur) = if erreur {
                (Icone::Alerte, j.erreur)
            } else {
                (Icone::Coche, j.reussite)
            };
            icones::dessiner(peintre, icone, montree, couleur.gamma_multiply(t), fond);
            peintre.galley_with_override_text_color(
                egui::pos2(
                    icone.right() + 10.0,
                    cadre.center().y - galee.size().y / 2.0,
                ),
                galee,
                j.texte.gamma_multiply(t),
            );
            fermer = reponse.on_hover_text(tr().commun.fermer).clicked();
        });
    if fermer {
        *message = None;
    }
}

/// Le message d'un atelier, au-dessus de ses champs. Vide, il compte encore pour un objet :
/// egui numérote ce qui suit, et un champ en cours de saisie dont le numéro change perd la
/// main. C'est ce qui arrivait quand la première lettre tapée effaçait le message.
pub fn annonce(ui: &mut Ui, message: &str) {
    if message.is_empty() {
        ui.skip_ahead_auto_ids(1);
    } else {
        ui.label(message);
    }
}

/// egui centre une fenêtre sur la taille qu'elle avait à la passe d'avant, et ne redessine rien
/// quand cette taille change. Sans cet appel, elle attend le premier geste pour se replacer, et le
/// clic tombe à côté.
pub fn recentrer(ctx: &egui::Context, fenetre: &egui::Response) {
    let taille = fenetre.rect.size();
    let id = fenetre.id.with("taille");
    let avant = ctx.data_mut(|d| {
        let avant = d.get_temp::<Vec2>(id);
        d.insert_temp(id, taille);
        avant
    });
    if avant != Some(taille) {
        ctx.request_repaint();
    }
}

/// Ce qui efface un travail se demande : la question, puis les deux réponses. L'appelant laisse
/// à sa place, grisé, le bouton qui l'a posée : le second clic d'un double-clic y tombe, et ne
/// répond à rien. Rend vrai quand la réponse est oui.
pub fn question(ui: &mut Ui, posee: &mut bool, question: &str, oui: &str, non: &str) -> bool {
    let mut accord = false;
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(apparence::jetons().erreur, question);
        accord = ui.button(oui).clicked();
        if accord || ui.button(non).clicked() {
            *posee = false;
        }
    });
    accord
}

/// Une place dont l'identité ne dépend pas de ce qui la précède. Un nombre n'a pas d'identité à
/// lui dans egui : sous un message qui apparaît, il perdrait le clavier au milieu de la frappe,
/// ou la souris au milieu d'un glisser.
pub fn fixe<R>(ui: &mut Ui, nom: &str, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.scope_id().with(nom);
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), contenu)
        .inner
}

/// Où poser une image au milieu de `cadre`, son coin sur un pixel de l'écran : au milieu exact,
/// une image de dimensions impaires tombe entre deux pixels, et paraît floue à 100 %.
pub fn au_milieu(cadre: egui::Rect, taille: egui::Vec2, pixels_par_point: f32) -> egui::Rect {
    use egui::emath::GuiRounding as _;
    let coin = cadre.center() - taille / 2.0;
    egui::Rect::from_min_size(coin.round_to_pixels(pixels_par_point), taille)
}

/// Une fenêtre simulée, pour les tests qui cliquent et tapent.
#[cfg(test)]
pub mod banc {
    use eframe::egui::{
        self, Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, Vec2,
        vec2,
    };

    pub struct Texte {
        pub texte: String,
        pub place: Rect,
        pub couleur: Color32,
    }

    pub struct Fenetre {
        ctx: egui::Context,
        /// Les textes de la dernière passe, et leur place.
        pub textes: Vec<Texte>,
        /// Les images de la dernière passe, tuile par tuile.
        pub images: Vec<Rect>,
        /// Celle d'un écran courant ; un essai la réduit pour voir ce qui déborde.
        pub taille: Vec2,
        temps: f64,
        /// La dernière passe en demande une autre aussitôt.
        suite: bool,
    }

    impl Fenetre {
        pub fn nouvelle() -> Self {
            let ctx = egui::Context::default();
            crate::apparence::installer(&ctx);
            Self {
                ctx,
                textes: Vec::new(),
                images: Vec::new(),
                taille: vec2(1280.0, 900.0),
                temps: 0.0,
                suite: false,
            }
        }

        pub fn contexte(&self) -> egui::Context {
            self.ctx.clone()
        }

        pub fn passe<R>(&mut self, events: Vec<Event>, mut contenu: impl FnMut(&mut Ui) -> R) {
            fn relever(forme: Shape, vers: &mut Vec<Texte>, images: &mut Vec<Rect>) {
                match forme {
                    Shape::Vec(formes) => {
                        formes.into_iter().for_each(|f| relever(f, vers, images));
                    }
                    Shape::Mesh(m) => images.push(m.calc_bounds()),
                    Shape::Text(t) => {
                        let section = t.galley.job.sections.first();
                        let couleur = section.map_or(t.fallback_color, |s| s.format.color);
                        let couleur = t.override_text_color.unwrap_or(couleur);
                        vers.push(Texte {
                            texte: t.galley.text().to_owned(),
                            place: t.visual_bounding_rect(),
                            couleur: if couleur == Color32::PLACEHOLDER {
                                t.fallback_color
                            } else {
                                couleur
                            },
                        });
                    }
                    _ => {}
                }
            }
            // Un appui de plus de 0,8 s n'est plus un clic.
            self.temps += 0.1;
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.taille)),
                time: Some(self.temps),
                events,
                ..Default::default()
            };
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                contenu(ui);
            });
            sortie.textures_delta.clear();
            self.suite = (sortie.viewport_output.values()).any(|v| v.repaint_delay.is_zero());
            self.textes.clear();
            self.images.clear();
            for forme in sortie.shapes {
                relever(forme.shape, &mut self.textes, &mut self.images);
            }
        }

        /// Les passes que la fenêtre demande d'elle-même, puis plus rien : ce que voit
        /// l'utilisateur avant de bouger la souris.
        pub fn reposer<R>(&mut self, mut contenu: impl FnMut(&mut Ui) -> R) {
            for _ in 0..200 {
                self.passe(vec![], &mut contenu);
                if !self.suite {
                    return;
                }
            }
            panic!("la fenêtre se redessine sans fin");
        }

        /// Une image de cette taille est à l'écran, son coin sur un pixel : à 100 %, elle est
        /// nette.
        pub fn montre_nette(&self, taille: Vec2) -> bool {
            let image = self
                .images
                .iter()
                .find(|r| (r.size() - taille).length() < 0.01);
            let coin = image.expect("l'image n'est pas à l'écran").min;
            (coin - coin.round()).length() < 0.01
        }

        pub fn affiche(&self, texte: &str) -> bool {
            self.textes.iter().any(|t| t.texte == texte)
        }

        /// Le texte affiché à la dernière passe.
        pub fn texte(&self, texte: &str) -> &Texte {
            let trouve = self.textes.iter().find(|t| t.texte == texte);
            trouve.unwrap_or_else(|| {
                let tous: Vec<_> = self.textes.iter().map(|t| &t.texte).collect();
                panic!("« {texte} » n'est pas dans {tous:?}")
            })
        }

        /// Un clic au milieu de `texte`, tel qu'il est affiché.
        pub fn cliquer<R>(&mut self, texte: &str, contenu: impl FnMut(&mut Ui) -> R) {
            self.cliquer_le(0, texte, contenu);
        }

        /// Le même, sur le `rang`-ième des textes identiques : les boutons d'une liste.
        pub fn cliquer_le<R>(
            &mut self,
            rang: usize,
            texte: &str,
            mut contenu: impl FnMut(&mut Ui) -> R,
        ) {
            self.passe(vec![], &mut contenu);
            let mut memes = self.textes.iter().filter(|t| t.texte == texte);
            let pos = match memes.nth(rang) {
                Some(t) => t.place.center(),
                None => self.texte(texte).place.center(),
            };
            self.cliquer_a(pos, contenu);
        }

        /// Un clic à cette place, quoi qu'il s'y trouve.
        pub fn cliquer_a<R>(&mut self, pos: Pos2, mut contenu: impl FnMut(&mut Ui) -> R) {
            self.passe(vec![Event::PointerMoved(pos)], &mut contenu);
            for pressed in [true, false] {
                let bouton = Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                self.passe(vec![bouton], &mut contenu);
            }
            self.passe(vec![], &mut contenu);
        }

        pub fn touche<R>(&mut self, key: Key, mut contenu: impl FnMut(&mut Ui) -> R) {
            for pressed in [true, false] {
                let touche = Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                };
                self.passe(vec![touche], &mut contenu);
            }
        }

        /// Une lettre par passe, comme au clavier.
        pub fn taper<R>(&mut self, texte: &str, mut contenu: impl FnMut(&mut Ui) -> R) {
            for lettre in texte.chars() {
                self.passe(vec![Event::Text(lettre.into())], &mut contenu);
            }
            self.passe(vec![], &mut contenu);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// 112.2 : sans identité à lui, un champ de texte prend un numéro d'ordre. Un message qui
    /// apparaît ou s'efface au-dessus le décale : le clavier est perdu, et les lettres suivantes
    /// avec. Chaque champ de l'application se nomme donc.
    #[test]
    fn chaque_champ_de_texte_garde_le_clavier_quand_un_message_bouge() {
        fn relever(dossier: &Path, sans_nom: &mut Vec<String>) {
            for e in std::fs::read_dir(dossier).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    relever(&p, sans_nom);
                    continue;
                }
                if p.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let source = std::fs::read_to_string(&p).unwrap();
                for (motif, nomme) in [
                    (["TextEdit::", "singleline("].concat(), true),
                    (["TextEdit::", "multiline("].concat(), true),
                    (["text_edit_", "singleline("].concat(), false),
                    (["text_edit_", "multiline("].concat(), false),
                ] {
                    for (i, _) in source.match_indices(&motif) {
                        // L'argument, puis ce qui le suit aussitôt.
                        let mut ouvertes = 1;
                        let suite = &source[i + motif.len()..];
                        let fin = suite.find(|c| {
                            ouvertes += match c {
                                '(' => 1,
                                ')' => -1,
                                _ => 0,
                            };
                            ouvertes == 0
                        });
                        let apres = suite[fin.unwrap() + 1..].trim_start();
                        if !nomme || !(apres.starts_with(".id(") || apres.starts_with(".id_salt("))
                        {
                            let ligne = source[..i].lines().count();
                            sans_nom.push(format!("{}:{ligne}", p.display()));
                        }
                    }
                }
            }
        }
        let mut sans_nom = Vec::new();
        relever(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut sans_nom,
        );
        assert!(
            sans_nom.is_empty(),
            "champs sans identité, à nommer par `.id_salt(…)` : {sans_nom:#?}"
        );
    }
}
