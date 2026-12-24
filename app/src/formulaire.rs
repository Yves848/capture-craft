//! Les contrôles d'un formulaire (issue #89, ADR 0066) : ce dont les réglages sont faits. Des blocs
//! de lignes séparées d'un filet ; dans une ligne, un nom dans une colonne, puis un interrupteur,
//! des segments, une glissière, un champ ou une liste. La même forme sous les trois systèmes.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, Response, RichText,
    Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, emath::Numeric,
};

use crate::apparence;
use crate::composants;
use crate::flottant;
use crate::icones::{self, Icone};

/// La colonne des noms : « Opacité », « Couleur »… tiennent aussi dans le texte plus grand de
/// Windows et de GNOME.
const LARGEUR_DES_ETIQUETTES: f32 = 78.0;
/// La hauteur d'une ligne, hors de l'air que le filet laisse autour de lui.
const LIGNE: f32 = 30.0;

/// Un nombre déjà mis en forme, avec la virgule de la langue de l'écran.
pub fn a_la_virgule(nombre: impl std::fmt::Display) -> String {
    nombre
        .to_string()
        .replace('.', crate::langue::tr().commun.virgule)
}

/// Un champ ou une glissière dont le nombre a des décimales. egui les écrit et ne les lit qu'avec
/// un point : « 1,5 », tapé dans l'interface française, était ignoré sans un mot.
pub trait Decimales {
    fn decimales(self) -> Self;
}
fn ecrire(v: f64, decimales: RangeInclusive<usize>) -> String {
    a_la_virgule(egui::emath::format_with_decimals_in_range(v, decimales))
}
fn lire(texte: &str) -> Option<f64> {
    (crate::langue::tr().commun.lire_un_decimal)(texte)
}
impl Decimales for egui::DragValue<'_> {
    fn decimales(self) -> Self {
        self.custom_formatter(ecrire).custom_parser(lire)
    }
}
impl Decimales for egui::Slider<'_> {
    fn decimales(self) -> Self {
        self.custom_formatter(ecrire).custom_parser(lire)
    }
}

/// Le titre d'un bloc, au-dessus de lui.
pub fn titre(ui: &mut Ui, texte: &str) {
    let j = apparence::jetons();
    ui.add_space(8.0);
    let police = apparence::gras(apparence::mesures().petit + 1.0);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police, j.texte_second);
    let taille = Vec2::new(ui.available_width(), galee.size().y);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::hover());
    reponse.widget_info(|| WidgetInfo::labeled(Role::Label, true, texte));
    ui.painter()
        .galley(cadre.min + Vec2::new(4.0, 0.0), galee, j.texte_second);
}

/// Le texte, sans coupure possible devant un deux-points, un point-virgule, ni dans des
/// guillemets : une ligne ne commence pas par un signe.
fn insecable(texte: &str) -> String {
    let mut texte = texte.replace("« ", "«\u{a0}");
    for signe in [':', ';', '?', '!', '»', '%'] {
        texte = texte.replace(&format!(" {signe}"), &format!("\u{a0}{signe}"));
    }
    texte
}

/// Un bloc de lignes.
pub fn bloc<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let j = apparence::jetons();
    Frame::new()
        .fill(j.bloc)
        .stroke(Stroke::new(1.0, j.filet))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            contenu(ui)
        })
        .inner
}

/// Le filet entre deux lignes d'un bloc.
pub fn separer(ui: &mut Ui) {
    let (place, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    composants::filet(ui.painter(), place.x_range(), place.top());
}

/// Une ligne : son nom dans la colonne, ses contrôles ensuite.
pub fn ligne<R>(ui: &mut Ui, nom: &str, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let j = apparence::jetons();
    ui.horizontal(|ui| {
        ui.set_min_height(LIGNE);
        let taille = Vec2::new(LARGEUR_DES_ETIQUETTES, LIGNE);
        let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
        ui.painter().text(
            cadre.left_center(),
            egui::Align2::LEFT_CENTER,
            nom,
            FontId::proportional(apparence::mesures().texte),
            j.texte_second,
        );
        contenu(ui)
    })
    .inner
}

/// Une phrase d'explication, sous un réglage.
pub fn note(ui: &mut Ui, texte: &str) {
    let j = apparence::jetons();
    let texte = RichText::new(insecable(texte)).size(apparence::mesures().petit);
    ui.add(egui::Label::new(texte.color(j.texte_second)).wrap());
}

/// Ce qui ne va pas : l'icône d'alerte, et le texte dans l'encre ordinaire.
pub fn avertir(ui: &mut Ui, texte: &str) {
    let j = apparence::jetons();
    ui.horizontal_top(|ui| {
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.bloc);
        let texte = RichText::new(insecable(texte)).size(apparence::mesures().petit);
        ui.add(egui::Label::new(texte.color(j.texte)).wrap());
    });
}

/// Oui ou non : le nom, une phrase dessous s'il en faut une, l'interrupteur au bout. Toute la
/// ligne se clique.
pub fn interrupteur(ui: &mut Ui, valeur: &mut bool, nom: &str, detail: Option<&str>) -> Response {
    basculer(ui, valeur, nom, detail, true)
}

/// Un oui qu'on ne change pas, pour dire qu'il l'est toujours.
pub fn toujours(ui: &mut Ui, nom: &str) {
    basculer(ui, &mut true, nom, None, false);
}

fn basculer(
    ui: &mut Ui,
    valeur: &mut bool,
    nom: &str,
    detail: Option<&str>,
    permis: bool,
) -> Response {
    const PISTE: Vec2 = Vec2::new(36.0, 21.0);
    let j = apparence::jetons();
    let m = apparence::mesures();
    let largeur = ui.available_width();
    let texte = largeur - PISTE.x - 14.0;
    let ecrire = |ui: &Ui, texte_: &str, taille, couleur| {
        ui.painter().layout(
            insecable(texte_),
            FontId::proportional(taille),
            couleur,
            texte,
        )
    };
    let encre = if permis { j.texte } else { j.texte_second };
    let nom_ecrit = ecrire(ui, nom, m.texte, encre);
    let detail = detail.map(|d| ecrire(ui, d, m.petit, j.texte_second));
    let hauteur = nom_ecrit.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 3.0);
    let taille = Vec2::new(largeur, hauteur.max(PISTE.y + 5.0));
    let sens = if permis {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (cadre, mut reponse) = ui.allocate_exact_size(taille, sens);
    if permis && reponse.clicked() {
        *valeur = !*valeur;
        reponse.mark_changed();
    }
    reponse.widget_info(|| WidgetInfo::selected(Role::CheckBox, permis, *valeur, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let survol = composants::survol(ui, &reponse, permis);
    let peintre = ui.painter();
    let haut = cadre.center().y - hauteur / 2.0;
    let dessous = haut + nom_ecrit.size().y + 3.0;
    peintre.galley(egui::pos2(cadre.left(), haut), nom_ecrit, encre);
    if let Some(detail) = detail {
        peintre.galley(egui::pos2(cadre.left(), dessous), detail, j.texte_second);
    }
    let piste = Rect::from_min_size(
        egui::pos2(cadre.right() - PISTE.x, cadre.center().y - PISTE.y / 2.0),
        PISTE,
    );
    let t =
        ui.ctx()
            .animate_bool_with_time(reponse.id.with("piste"), *valeur, apparence::duree(0.14));
    let peintre = ui.painter();
    let rayon = CornerRadius::same(11);
    peintre.rect(
        piste,
        rayon,
        apparence::pose_sur(j.champ, j.survol.gamma_multiply(survol)),
        Stroke::new(1.0, j.bord),
        StrokeKind::Inside,
    );
    if t > 0.0 {
        let plein = if permis { j.accent } else { j.choisi };
        let part = if permis { t } else { 0.45 * t };
        peintre.rect_filled(piste, rayon, plein.gamma_multiply(part));
    }
    let x = egui::lerp(
        (piste.left() + PISTE.y / 2.0)..=(piste.right() - PISTE.y / 2.0),
        t,
    );
    let bouton = if permis {
        Color32::WHITE
    } else {
        j.texte_second
    };
    peintre.circle_filled(egui::pos2(x, piste.center().y), 7.5, bouton);
    reponse
}

/// Une case à cocher, son texte à sa droite : ce qu'on retient dans une liste. Un réglage, lui, est
/// un [`interrupteur`]. Toute la ligne se clique.
pub fn case(ui: &mut Ui, valeur: &mut bool, texte: &str, police: FontId) -> Response {
    const COTE: f32 = 18.0;
    const AIR: f32 = 9.0;
    let j = apparence::jetons();
    let largeur = ui.available_width();
    let galee = ui
        .painter()
        .layout(texte.to_owned(), police, j.texte, largeur - COTE - AIR);
    let taille = Vec2::new(largeur, galee.size().y.max(COTE) + 8.0);
    let (cadre, mut reponse) = ui.allocate_exact_size(taille, Sense::click());
    if reponse.clicked() {
        *valeur = !*valeur;
        reponse.mark_changed();
    }
    reponse.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *valeur, texte));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let survol = composants::survol(ui, &reponse, true);
    let place = cadre.with_max_x(cadre.left() + COTE);
    let carre = composants::cadre_d_icone(ui, place, Vec2::splat(COTE));
    let peintre = ui.painter();
    let coins = CornerRadius::same(5);
    if *valeur {
        let bleu = apparence::melange(j.accent, j.accent_survol, survol);
        peintre.rect_filled(carre, coins, bleu);
        let coche = carre.shrink(1.0);
        icones::dessiner(peintre, coche, Icone::Coche, j.sur_accent, bleu);
    } else {
        let fond = apparence::pose_sur(j.champ, j.survol.gamma_multiply(survol));
        let bord = Stroke::new(1.0, j.texte_second);
        peintre.rect(carre, coins, fond, bord, StrokeKind::Inside);
    }
    let x = cadre.left() + COTE + AIR;
    let y = cadre.center().y - galee.size().y / 2.0;
    peintre.galley(egui::pos2(x, y), galee, j.texte);
    reponse
}

/// Des choix exclusifs côte à côte : rend celui qu'on vient de cliquer. Le choix en vigueur est
/// bleu, et bordé.
pub fn segments(ui: &mut Ui, nom: &str, choix: &[&str], actif: usize) -> Option<usize> {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let police = |choisi| {
        if choisi {
            apparence::gras(m.texte)
        } else {
            FontId::proportional(m.texte)
        }
    };
    let ecrire = |ui: &Ui, texte: &str, choisi| {
        ui.painter()
            .layout_no_wrap(texte.to_owned(), police(choisi), j.texte)
    };
    // La plus large des deux graisses : choisir n'élargit pas la rangée.
    let largeurs: Vec<f32> = choix
        .iter()
        .map(|t| {
            let [a, b] = [true, false].map(|choisi| ecrire(ui, t, choisi).size().x);
            (a.max(b) + 22.0).ceil()
        })
        .collect();
    let taille = Vec2::new(largeurs.iter().sum::<f32>() + 4.0, m.hauteur_bouton);
    let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
    ui.painter()
        .rect_filled(cadre, CornerRadius::same(m.arrondi), j.champ);
    let mut x = cadre.left() + 2.0;
    let mut clique = None;
    for (rang, (texte, largeur)) in choix.iter().zip(&largeurs).enumerate() {
        let case = Rect::from_min_size(
            egui::pos2(x, cadre.top() + 2.0),
            Vec2::new(*largeur, cadre.height() - 4.0),
        );
        x += largeur;
        let choisi = rang == actif;
        let reponse = ui.interact(case, ui.scope_id().with((nom, rang)), Sense::click());
        reponse.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, choisi, *texte));
        let t = composants::survol(ui, &reponse, !choisi);
        let arrondi = m.arrondi - 1;
        composants::fond_de_rangee(ui.painter(), case, arrondi, choisi, t, j.champ);
        let galee = ecrire(ui, texte, choisi);
        let encre = if choisi { j.texte } else { j.texte_second };
        ui.painter().galley_with_override_text_color(
            case.center() - galee.size() / 2.0,
            galee,
            encre,
        );
        if reponse.clicked() && !choisi {
            clique = Some(rang);
        }
    }
    clique
}

/// Comment une glissière montre et lit son nombre.
#[derive(Clone, Copy)]
pub struct Echelle {
    pub suffixe: &'static str,
    /// Le pas d'un geste ; zéro, sans pas.
    pub pas: f64,
    pub logarithmique: bool,
    /// Un nombre à une décimale, écrit comme dans la langue de l'interface.
    pub decimal: bool,
}

impl Echelle {
    /// Des entiers, suivis de `suffixe`.
    pub const fn entiere(suffixe: &'static str) -> Echelle {
        Echelle {
            suffixe,
            pas: 1.0,
            logarithmique: false,
            decimal: false,
        }
    }
}

/// Un nombre à régler : une glissière, remplie jusqu'à lui, et sa valeur au bout, qu'on peut aussi
/// taper. Rend si le geste l'a changé.
pub fn glissiere<N: Numeric>(
    ui: &mut Ui,
    valeur: &mut N,
    plage: RangeInclusive<N>,
    echelle: Echelle,
) -> bool {
    const VALEUR: f32 = 62.0;
    let j = apparence::jetons();
    let (min, max) = (plage.start().to_f64(), plage.end().to_f64());
    let largeur = (ui.available_width() - VALEUR - 10.0).clamp(80.0, 400.0);
    // La glissière d'egui porte le geste, le clavier et l'accessibilité ; ce qu'elle peint est
    // invisible, et refait dessous.
    let glisse = ui
        .scope(|ui| {
            ui.spacing_mut().slider_width = largeur;
            ui.spacing_mut().interact_size.y = LIGNE;
            let w = &mut ui.visuals_mut().widgets;
            for etat in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                etat.bg_fill = Color32::TRANSPARENT;
                etat.fg_stroke = Stroke::NONE;
                etat.bg_stroke = Stroke::NONE;
            }
            let mut curseur = egui::Slider::new(valeur, plage.clone())
                .show_value(false)
                .logarithmic(echelle.logarithmique);
            if echelle.pas > 0.0 {
                curseur = curseur.step_by(echelle.pas);
            }
            ui.add(curseur)
        })
        .inner;
    let cadre = glisse.rect;
    let v = valeur.to_f64();
    let part = if echelle.logarithmique {
        (v / min).ln() / (max / min).ln()
    } else {
        (v - min) / (max - min)
    };
    let piste = Rect::from_center_size(cadre.center(), Vec2::new(cadre.width() - 4.0, 5.0));
    let x = egui::lerp(
        (piste.left() + 8.0)..=(piste.right() - 8.0),
        part.clamp(0.0, 1.0) as f32,
    );
    let survol = composants::survol(ui, &glisse, true);
    let peintre = ui.painter();
    peintre.rect(
        piste,
        CornerRadius::same(3),
        j.champ,
        Stroke::new(1.0, j.bord_champ),
        StrokeKind::Inside,
    );
    peintre.rect_filled(piste.with_max_x(x), CornerRadius::same(3), j.accent);
    let centre = egui::pos2(x, piste.center().y);
    peintre.circle_filled(
        centre + Vec2::new(0.0, 1.0),
        9.0,
        Color32::from_black_alpha(70),
    );
    peintre.circle_filled(centre, 8.0 + 0.7 * survol, Color32::WHITE);

    let c = &crate::langue::tr().commun;
    let place = Vec2::new(ui.available_width().max(VALEUR), LIGNE);
    let tapee = ui
        .allocate_ui_with_layout(place, Layout::right_to_left(Align::Center), |ui| {
            // La valeur finit au bord du bloc, comme un interrupteur.
            ui.spacing_mut().button_padding.x = 2.0;
            let mut nombre = egui::DragValue::new(valeur)
                .range(plage)
                .speed((max - min) / 400.0)
                .suffix(echelle.suffixe);
            if echelle.decimal {
                nombre = nombre
                    .custom_formatter(|v, _| (c.decimal)(v as f32))
                    .custom_parser(|texte| (c.lire_un_decimal)(texte));
            }
            ui.add(nombre)
        })
        .inner;
    glisse.changed() || tapee.changed()
}

/// Un champ d'une ligne, de `max` caractères au plus.
pub fn champ(ui: &mut Ui, id: egui::Id, texte: &mut String, max: usize, largeur: f32) {
    let focalise = ui.memory(|mem| mem.has_focus(id));
    composants::cadre_de_champ(focalise)
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(texte)
                    .id(id)
                    .frame(Frame::NONE)
                    .char_limit(max)
                    .desired_width(largeur - 18.0),
            );
        });
}

/// Un champ de plusieurs lignes, large de ce qui est offert.
pub fn champ_multiligne(ui: &mut Ui, id: egui::Id, texte: &mut String, invite: &str) {
    let j = apparence::jetons();
    let focalise = ui.memory(|mem| mem.has_focus(id));
    composants::cadre_de_champ(focalise)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(texte)
                    .id(id)
                    .frame(Frame::NONE)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text(RichText::new(invite).color(j.texte_second)),
            );
        });
}

/// Une liste déroulante, à la forme d'un champ.
pub fn liste(
    ui: &mut Ui,
    nom: &str,
    en_vigueur: &str,
    largeur: f32,
    contenu: impl FnOnce(&mut Ui),
) {
    let j = apparence::jetons();
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        for (etat, fond) in [
            (&mut w.inactive, j.champ),
            (&mut w.hovered, apparence::pose_sur(j.champ, j.survol)),
            (&mut w.active, apparence::pose_sur(j.champ, j.presse)),
            (&mut w.open, apparence::pose_sur(j.champ, j.survol)),
        ] {
            etat.weak_bg_fill = fond;
            etat.bg_stroke = Stroke::new(1.0, j.bord_champ);
        }
        egui::ComboBox::from_id_salt(nom)
            .selected_text(en_vigueur)
            .width(largeur)
            .height(320.0)
            .show_ui(ui, |ui| {
                *ui.visuals_mut() = ui.ctx().global_style().visuals.clone();
                contenu(ui);
            });
    });
}

/// La tête d'une page : le badge de sa rubrique, son nom, et ce qu'elle règle.
pub fn tete(ui: &mut Ui, (icone, teinte): (Icone, Color32), nom: &str, detail: Option<&str>) {
    let j = apparence::jetons();
    let m = apparence::mesures();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 13.0;
        let (badge, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
        flottant::badge(ui.painter(), badge, icone, teinte);
        let largeur = ui.available_width();
        let nom = ui
            .painter()
            .layout_no_wrap(nom.to_owned(), apparence::gras(18.0), j.texte);
        let detail = detail.map(|d| {
            let police = FontId::proportional(m.petit);
            ui.painter()
                .layout(insecable(d), police, j.texte_second, largeur)
        });
        let hauteur = nom.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 2.0);
        let (cadre, _) =
            ui.allocate_exact_size(Vec2::new(largeur, hauteur.max(44.0)), Sense::hover());
        let haut = cadre.center().y - hauteur / 2.0;
        let dessous = haut + nom.size().y + 2.0;
        ui.painter()
            .galley(egui::pos2(cadre.left(), haut), nom, j.texte);
        if let Some(detail) = detail {
            ui.painter()
                .galley(egui::pos2(cadre.left(), dessous), detail, j.texte_second);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une virgule tapée au clavier compte, dans un champ comme à côté d'une glissière.
    #[test]
    fn un_nombre_a_virgule_s_ecrit_et_se_lit_en_francais() {
        for glissiere in [false, true] {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let mut k = 2.25_f64;
            let mut vus = String::new();
            let touche = |key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            // Le rail d'une glissière prend le clavier avant son nombre.
            let rail = if glissiere {
                vec![touche(egui::Key::Tab)]
            } else {
                vec![]
            };
            let gestes = [
                vec![],
                rail,
                vec![touche(egui::Key::Tab)],
                vec![],
                vec![egui::Event::Text("1,5".into())],
                vec![touche(egui::Key::Enter)],
                vec![],
            ];
            for events in gestes {
                let entree = egui::RawInput {
                    events,
                    ..Default::default()
                };
                let mut sortie = ctx.run_ui(entree, |ui| {
                    if glissiere {
                        ui.add(egui::Slider::new(&mut k, 0.0..=12.0).decimales());
                    } else {
                        ui.add(egui::DragValue::new(&mut k).decimales());
                    }
                });
                sortie.textures_delta.clear();
                if vus.is_empty() {
                    vus = format!("{:?}", sortie.shapes);
                }
            }
            assert!(vus.contains("\"2,25\""), "glissière {glissiere}");
            assert_eq!(k, 1.5, "glissière {glissiere}");
        }
    }

    /// Une case se coche d'un clic au bout de son texte, pas seulement sur son carré.
    #[test]
    fn une_case_se_coche_d_un_clic_sur_sa_ligne() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut cochee = false;
        let bout = egui::pos2(220.0, 20.0);
        let bouton = |pressed| egui::Event::PointerButton {
            pos: bout,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let gestes = [
            vec![],
            vec![egui::Event::PointerMoved(bout)],
            vec![bouton(true)],
            vec![bouton(false)],
        ];
        for events in gestes {
            let entree = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                let ligne = Rect::from_min_size(egui::pos2(10.0, 10.0), Vec2::new(240.0, 26.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(ligne), |ui| {
                    case(ui, &mut cochee, "Courriels", FontId::proportional(13.0));
                });
            });
            sortie.textures_delta.clear();
        }
        assert!(cochee, "le clic au bout de la ligne n'a rien coché");
    }
}
