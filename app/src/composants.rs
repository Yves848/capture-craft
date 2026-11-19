//! Les contrôles de l'éditeur, dessinés d'après les jetons de l'apparence (issue #7) :
//! bouton d'icône, bouton principal, pastille de couleur, touche de clavier, filet.
//!
//! Un bouton d'icône anime son icône au survol — l'avancement passe de 0 à 1 en 180 ms,
//! revient en 140 ms — et l'enfonce d'un rien quand on appuie.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, emath::easing,
};

use crate::apparence::{self, ARRONDI, BOUTON};
use crate::icones::{self, Icone};

const DUREE_SURVOL: f32 = 0.18;

/// L'avancement du survol d'un contrôle, de 0 à 1 : vite au départ, doux à l'arrivée.
pub fn survol(ui: &Ui, reponse: &Response, permis: bool) -> f32 {
    let survole = permis && reponse.hovered();
    let duree = if survole { DUREE_SURVOL } else { 0.14 };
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
        .animate_bool_with_time(reponse.id.with("presse"), appuye, 0.07)
}

/// Mélange une couleur translucide sur un fond opaque : ce que l'œil voit.
fn sur(fond: Color32, voile: Color32) -> Color32 {
    let a = voile.a() as f32 / 255.0;
    let canal = |f: u8, v: u8| (f as f32 * (1.0 - a) + v as f32).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(
        canal(fond.r(), voile.r()),
        canal(fond.g(), voile.g()),
        canal(fond.b(), voile.b()),
    )
}

/// Un bouton fait d'une icône. `actif` : l'outil en main, peint de l'accent.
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

/// Comme [`bouton_icone`], posé sur `fond` plutôt que sur le chrome.
pub fn bouton_icone_sur(
    ui: &mut Ui,
    icone: Icone,
    actif: bool,
    permis: bool,
    nom: &str,
    raccourci: Option<&str>,
    fond: Option<Color32>,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(BOUTON, BOUTON - 2.0), sens);
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, permis, actif, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let t = survol(ui, &reponse, permis);
    let presse = enfoncement(ui, &reponse, permis);
    let dessous = fond.unwrap_or(j.chrome);
    let arrondi = CornerRadius::same(ARRONDI);
    let peintre = ui.painter();
    let fond_bouton = if actif {
        let f = if t > 0.0 {
            j.accent.lerp_to_gamma(j.accent_survol, t)
        } else {
            j.accent
        };
        peintre.rect_filled(cadre, arrondi, f);
        f
    } else if permis && (t > 0.0 || presse > 0.0) {
        let voile = j
            .survol
            .lerp_to_gamma(j.presse, presse)
            .gamma_multiply(t.max(presse));
        peintre.rect_filled(cadre, arrondi, voile);
        sur(dessous, voile)
    } else {
        dessous
    };
    let couleur = if actif {
        j.sur_accent
    } else if permis {
        j.texte
    } else {
        j.texte_eteint
    };
    icones::dessiner(
        peintre,
        cadre_d_icone(ui, cadre, 20.0, presse),
        icone,
        couleur,
        fond_bouton,
        t,
    );
    infobulle(reponse, nom, raccourci)
}

/// L'action principale : un bouton plein, de l'accent, une icône et un mot.
pub fn bouton_principal(
    ui: &mut Ui,
    icone: Option<Icone>,
    texte: &str,
    permis: bool,
    raccourci: Option<&str>,
    detail: Option<&str>,
) -> Response {
    let j = apparence::jetons(ui.ctx());
    let police = FontId::proportional(13.0);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police.clone(), Color32::WHITE);
    let largeur_icone = if icone.is_some() { 16.0 + 6.0 } else { 0.0 };
    let largeur = 14.0 + largeur_icone + galee.size().x + 14.0;
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(largeur, BOUTON - 2.0), sens);
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, permis, texte));
    if ui.is_rect_visible(cadre) {
        let t = survol(ui, &reponse, permis);
        let presse = enfoncement(ui, &reponse, permis);
        let fond = if permis {
            j.accent
                .lerp_to_gamma(j.accent_survol, t)
                .lerp_to_gamma(j.accent, presse)
        } else {
            j.groupe
        };
        let encre = if permis { j.sur_accent } else { j.texte_eteint };
        let peintre = ui.painter();
        peintre.rect_filled(cadre, CornerRadius::same(ARRONDI), fond);
        let mut x = cadre.left() + 14.0;
        if let Some(icone) = icone {
            let carre =
                Rect::from_min_size(egui::pos2(x, cadre.center().y - 8.0), Vec2::splat(16.0));
            icones::dessiner(
                peintre,
                cadre_d_icone(ui, carre, 16.0, presse),
                icone,
                encre,
                fond,
                t,
            );
            x += largeur_icone;
        }
        peintre.text(
            egui::pos2(x, cadre.center().y),
            Align2::LEFT_CENTER,
            texte,
            police,
            encre,
        );
    }
    match detail {
        Some(detail) => infobulle(reponse, detail, raccourci),
        None if raccourci.is_some() => infobulle(reponse, texte, raccourci),
        None => reponse,
    }
}

/// Un bouton secondaire, pour les dialogues : cadre d'un filet, texte seul.
pub fn bouton_secondaire(ui: &mut Ui, texte: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let police = FontId::proportional(13.0);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police.clone(), j.texte);
    let (cadre, reponse) = ui.allocate_exact_size(
        Vec2::new(galee.size().x + 28.0, BOUTON - 2.0),
        Sense::click(),
    );
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, true, texte));
    let t = survol(ui, &reponse, true);
    let presse = enfoncement(ui, &reponse, true);
    let peintre = ui.painter();
    let arrondi = CornerRadius::same(ARRONDI);
    peintre.rect_filled(cadre, arrondi, j.bouton);
    if t > 0.0 || presse > 0.0 {
        peintre.rect_filled(
            cadre,
            arrondi,
            j.survol
                .lerp_to_gamma(j.presse, presse)
                .gamma_multiply(t.max(presse)),
        );
    }
    peintre.rect_stroke(
        cadre,
        arrondi,
        Stroke::new(1.0, j.bord_bouton),
        StrokeKind::Inside,
    );
    peintre.text(
        cadre.center(),
        Align2::CENTER_CENTER,
        texte,
        police,
        j.texte,
    );
    reponse
}

/// Une pastille de couleur. Choisie, un anneau d'accent l'entoure, séparé d'elle par le
/// fond.
pub fn pastille(ui: &mut Ui, couleur: Color32, choisie: bool, nom: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(24.0, 28.0), Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, choisie, nom));
    if ui.is_rect_visible(cadre) {
        let t = survol(ui, &reponse, true);
        let presse = enfoncement(ui, &reponse, true);
        let centre = cadre.center();
        let peintre = ui.painter();
        let rayon = 7.5 + 0.8 * t - 1.0 * presse;
        peintre.circle_filled(centre, rayon, couleur);
        // Une pastille de la couleur du fond, ou presque, s'y perdrait : un filet la cerne.
        let proche_du_fond = |c: Color32| {
            let lum = |c: Color32| c.r() as i32 + c.g() as i32 + c.b() as i32;
            (lum(c) - lum(j.chrome)).abs() < 240
        };
        if proche_du_fond(couleur) {
            peintre.circle_stroke(centre, rayon, Stroke::new(1.0, j.bord_bouton));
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

/// Un nombre qu'on règle : un de moins, le nombre — qu'on tape, ou qu'on tire de côté —, un
/// de plus. Rend vrai s'il a changé. Les deux boutons dispensent de taper des chiffres, qui
/// demandent ⇧ sur la rangée du haut d'un clavier AZERTY.
///
/// Le champ n'a pas de borne au-delà de celles du type : une borne plus étroite ramènerait
/// en silence un nombre plus grand, déjà dans le document, à la borne, au seul affichage.
pub fn compteur(ui: &mut Ui, valeur: &mut u32, nom: &str) -> bool {
    let avant = *valeur;
    ui.spacing_mut().item_spacing.x = 2.0;
    if bouton_icone(ui, Icone::Moins, false, *valeur > 0, "Un de moins", None).clicked() {
        *valeur = valeur.saturating_sub(1);
    }
    let champ = ui.add_sized(
        Vec2::new(48.0, BOUTON - 6.0),
        egui::DragValue::new(valeur).speed(0.05),
    );
    infobulle(champ, nom, None);
    if bouton_icone(
        ui,
        Icone::Plus,
        false,
        *valeur < u32::MAX,
        "Un de plus",
        None,
    )
    .clicked()
    {
        *valeur = valeur.saturating_add(1);
    }
    *valeur != avant
}

/// Une touche de clavier, dessinée : un cadre arrondi et son étiquette.
pub fn touche(ui: &mut Ui, etiquette: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let police = FontId::proportional(11.0);
    let galee = ui
        .painter()
        .layout_no_wrap(etiquette.to_owned(), police, j.texte_second);
    let taille = Vec2::new((galee.size().x + 10.0).max(18.0), 18.0);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::hover());
    let peintre = ui.painter();
    peintre.rect_filled(cadre, CornerRadius::same(4), j.groupe);
    peintre.rect_stroke(
        cadre,
        CornerRadius::same(4),
        Stroke::new(1.0, j.filet),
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

/// Un identifiant stable pour l'animation d'un élément qui n'est pas un contrôle.
pub fn id_d_animation(nom: &str) -> Id {
    Id::unique(("animation", nom))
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
pub fn bandeau(ctx: &egui::Context, zone: Rect, message: &mut Option<Message>, nom: &str) {
    let visible = message.as_ref().is_some_and(Message::visible);
    let t = ctx.animate_bool_with_time_and_easing(
        id_d_animation(&format!("bandeau-{nom}")),
        visible,
        if visible { 0.18 } else { 0.24 },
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
    let police = FontId::proportional(13.0);
    let largeur_max = (zone.width() - 96.0).clamp(120.0, 620.0);
    let galee = ctx.fonts_mut(|f| f.layout(m.texte.clone(), police, j.sur_bandeau, largeur_max));
    let taille = Vec2::new(
        16.0 + 18.0 + 10.0 + galee.size().x + 18.0,
        galee.size().y + 18.0,
    );
    let haut = zone.bottom() - 20.0 - taille.y + 8.0 * (1.0 - t);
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
            let arrondi = CornerRadius::same((taille.y / 2.0).min(18.0) as u8);
            peintre.add(
                egui::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Color32::from_black_alpha((70.0 * t) as u8),
                }
                .as_shape(cadre, arrondi),
            );
            peintre.rect_filled(cadre, arrondi, j.bandeau.gamma_multiply(t));
            let icone = Rect::from_min_size(
                egui::pos2(cadre.left() + 16.0, cadre.center().y - 9.0),
                Vec2::splat(18.0),
            );
            let (forme, couleur) = if erreur {
                (Icone::Alerte, j.erreur_sur_bandeau())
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
            fermer = reponse.on_hover_text("Fermer").clicked();
        });
    if fermer {
        *message = None;
    }
}
