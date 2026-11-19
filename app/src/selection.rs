//! La sélection : une fenêtre par écran, plein cadre, sur l'image figée de cet écran. On y
//! trace une zone ; `Échap` annule, depuis n'importe laquelle.
//!
//! Une zone s'arrête au bord de l'écran où elle commence : la composer sur deux écrans de
//! densités différentes demanderait de rééchantillonner l'un des deux, et l'image serait
//! floue d'un côté. Le cadre le montre en ne dépassant pas ce bord.
//!
//! Ces fenêtres sont « différées » : eframe les dessine à part, à leurs propres événements.
//! Une fenêtre « immédiate » se dessine dans la passe de la fenêtre principale ; or celle-ci
//! est cachée pendant la capture, et eframe 0.37, quand il la réveille sur une minuterie, ne
//! sait pas y créer de fenêtre fille — il s'arrête net (« the user callback was never
//! called »). Une fenêtre différée est créée ailleurs, là où il a la boucle d'événements.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ccraft_coeur::{ImageRvba, RectPx};
use eframe::egui::{
    self, Color32, CursorIcon, FontId, Pos2, Rect, Stroke, StrokeKind, TextureOptions, Vec2,
    ViewportBuilder, ViewportId,
};

use crate::capture::geometrie::{reduire, selection_en_pixels};
use crate::capture::{Ecran, Placement};

/// Le début du titre des fenêtres de sélection : c'est par lui que macOS les retrouve pour
/// les passer au-dessus de la barre des menus.
const TITRE: &str = "capture-craft-selection";

/// Un écran figé : l'écran, son image, et ce qu'on y trace.
#[derive(Clone)]
pub struct EcranFige {
    pub ecran: Ecran,
    /// Partagée entre la chaîne, qui y découpe la zone, et la fenêtre qui la montre.
    pub image: Arc<ImageRvba>,
    texture: Option<egui::TextureHandle>,
    debut: Option<Pos2>,
}

impl EcranFige {
    pub fn new(ecran: Ecran, image: ImageRvba) -> Self {
        EcranFige {
            ecran,
            image: Arc::new(image),
            texture: None,
            debut: None,
        }
    }

    pub fn identifiant(&self) -> ViewportId {
        ViewportId::from_hash_of(("selection", self.ecran.rang))
    }

    /// Le titre de la fenêtre : c'est par lui que macOS la retrouve.
    pub fn titre(&self) -> String {
        format!("{TITRE}-{}", self.ecran.rang)
    }

    pub fn constructeur(&self) -> ViewportBuilder {
        let base = ViewportBuilder::default()
            .with_title(self.titre())
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_has_shadow(false)
            .with_always_on_top();
        match self.ecran.placement {
            Placement::Geometrie { origine, taille } => {
                base.with_position(origine).with_inner_size(taille)
            }
            Placement::Moniteur(rang) => base.with_monitor(rang),
        }
    }
}

/// Ce qui s'est passé dans une fenêtre de sélection.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Rien,
    Annulee,
    Choisie(RectPx),
}

/// Un verrou, même empoisonné : une fenêtre qui a paniqué ne doit pas bloquer les autres.
pub fn verrou<T>(partage: &Mutex<T>) -> MutexGuard<'_, T> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ce qu'une fenêtre de sélection a décidé, et sur quel écran ; la chaîne le lit.
pub type Issue = Arc<Mutex<Option<(usize, Action)>>>;

/// Montre la fenêtre de sélection de l'écran `indice` pour cette passe. Une décision y est
/// rangée dans `issue`, et la fenêtre principale est réveillée pour la lire.
pub fn montrer(ctx: &egui::Context, indice: usize, fige: &Arc<Mutex<EcranFige>>, issue: &Issue) {
    let (identifiant, constructeur) = {
        let f = verrou(fige);
        (f.identifiant(), f.constructeur())
    };
    let (fige, issue) = (Arc::clone(fige), Arc::clone(issue));
    ctx.show_viewport_deferred(identifiant, constructeur, move |ui, _| {
        let action = vue(ui, &mut verrou(&fige));
        if !matches!(action, Action::Rien) {
            *verrou(&issue) = Some((indice, action));
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    });
}

/// Une fenêtre de sélection : l'image figée de l'écran, plein cadre, et le tracé.
pub fn vue(ui: &mut egui::Ui, fige: &mut EcranFige) -> Action {
    let ctx = ui.ctx().clone();
    let cadre = ui.max_rect();
    let cote_maximal = ctx.input(|i| i.max_texture_side);

    if fige.texture.is_none() {
        // Une image plus grande que ce que la carte graphique accepte ferait échouer la
        // création de la texture : on montre une réduction. La découpe, elle, se fait
        // toujours dans l'image entière.
        let reduite;
        let source: &ImageRvba =
            if fige.image.largeur().max(fige.image.hauteur()) as usize > cote_maximal {
                reduite = reduire(&fige.image, cote_maximal as u32);
                &reduite
            } else {
                &fige.image
            };
        fige.texture = Some(ctx.load_texture(
            format!("ecran-{}", fige.ecran.rang),
            egui::ColorImage::from_rgba_unmultiplied(
                [source.largeur() as usize, source.hauteur() as usize],
                source.octets(),
            ),
            TextureOptions::NEAREST,
        ));
    }

    let taille_image = [fige.image.largeur(), fige.image.hauteur()];
    let vue = [cadre.width(), cadre.height()];
    let (pointeur, pressee, enfoncee, relachee, echap) = ui.input(|i| {
        (
            i.pointer.latest_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.key_pressed(egui::Key::Escape),
        )
    });
    let en_pixels = |a: Pos2, b: Pos2| {
        let (d, f) = (a - cadre.min, b - cadre.min);
        selection_en_pixels([d.x, d.y, f.x, f.y], vue, taille_image)
    };

    let mut action = Action::Rien;
    if echap {
        action = Action::Annulee;
    } else if pressee {
        fige.debut = pointeur;
    } else if relachee
        && let (Some(debut), Some(fin)) = (fige.debut.take(), pointeur)
        && let Some(zone) = en_pixels(debut, fin)
    {
        action = Action::Choisie(zone);
    }

    let peintre = ui.painter();
    if let Some(texture) = &fige.texture {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        peintre.image(texture.id(), cadre, tout, Color32::WHITE);

        let voile = Color32::from_black_alpha(110);
        let trait_clair = Stroke::new(1.0, Color32::WHITE);
        match (fige.debut, pointeur, enfoncee) {
            (Some(debut), Some(fin), true) => {
                // La zone s'arrête au bord de cet écran.
                let zone = Rect::from_two_pos(debut, fin).intersect(cadre);
                for bande in [
                    Rect::from_min_max(cadre.min, Pos2::new(cadre.max.x, zone.min.y)),
                    Rect::from_min_max(Pos2::new(cadre.min.x, zone.max.y), cadre.max),
                    Rect::from_min_max(
                        Pos2::new(cadre.min.x, zone.min.y),
                        Pos2::new(zone.min.x, zone.max.y),
                    ),
                    Rect::from_min_max(
                        Pos2::new(zone.max.x, zone.min.y),
                        Pos2::new(cadre.max.x, zone.max.y),
                    ),
                ] {
                    peintre.rect_filled(bande, 0.0, voile);
                }
                peintre.rect_stroke(zone, 0.0, trait_clair, StrokeKind::Outside);
                if let Some(px) = en_pixels(zone.min, zone.max) {
                    let au_dessus = zone.left_top() + Vec2::new(0.0, -28.0);
                    let position = if au_dessus.y < cadre.top() + 4.0 {
                        zone.left_top() + Vec2::new(6.0, 6.0)
                    } else {
                        au_dessus
                    };
                    etiquette(
                        peintre,
                        position,
                        &format!("{} × {}", px.largeur, px.hauteur),
                    );
                }
            }
            _ => {
                peintre.rect_filled(cadre, 0.0, Color32::from_black_alpha(36));
                if let Some(p) = pointeur.filter(|p| cadre.contains(*p)) {
                    peintre.hline(cadre.x_range(), p.y, trait_clair);
                    peintre.vline(p.x, cadre.y_range(), trait_clair);
                }
            }
        }

        if let Some(p) = pointeur.filter(|p| cadre.contains(*p)) {
            loupe(peintre, texture.id(), cadre, p, taille_image);
        }
    }
    if pointeur.is_some_and(|p| cadre.contains(p)) && fige.debut.is_none() {
        etiquette(
            peintre,
            cadre.left_top() + Vec2::new(18.0, 18.0),
            "Trace une zone · Échap pour annuler",
        );
    }
    ctx.set_cursor_icon(CursorIcon::Crosshair);
    action
}

fn etiquette(peintre: &egui::Painter, position: Pos2, texte: &str) {
    let galee =
        peintre.layout_no_wrap(texte.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let fond = Rect::from_min_size(position, galee.size()).expand2(Vec2::new(8.0, 4.0));
    peintre.rect_filled(fond, 5.0, Color32::from_black_alpha(200));
    peintre.galley(position, galee, Color32::WHITE);
}

/// Un agrandissement ×8 des pixels sous le pointeur, dessiné avec la texture déjà chargée.
fn loupe(
    peintre: &egui::Painter,
    texture: egui::TextureId,
    cadre: Rect,
    pointeur: Pos2,
    taille_image: [u32; 2],
) {
    const PIXELS_VUS: f32 = 21.0;
    const COTE: f32 = 168.0;
    let (l, h) = (taille_image[0] as f32, taille_image[1] as f32);
    let centre = Pos2::new(
        (pointeur.x - cadre.min.x) / cadre.width() * l,
        (pointeur.y - cadre.min.y) / cadre.height() * h,
    );
    let demi = PIXELS_VUS / 2.0;
    let uv = Rect::from_min_max(
        Pos2::new((centre.x - demi) / l, (centre.y - demi) / h),
        Pos2::new((centre.x + demi) / l, (centre.y + demi) / h),
    );
    let mut coin = pointeur + Vec2::new(24.0, 24.0);
    if coin.x + COTE > cadre.max.x {
        coin.x = pointeur.x - 24.0 - COTE;
    }
    if coin.y + COTE > cadre.max.y {
        coin.y = pointeur.y - 24.0 - COTE;
    }
    let zone = Rect::from_min_size(coin, Vec2::splat(COTE));
    peintre.rect_filled(zone, 6.0, Color32::BLACK);
    peintre.image(texture, zone.shrink(1.0), uv, Color32::WHITE);
    peintre.rect_stroke(
        zone,
        6.0,
        Stroke::new(2.0, Color32::WHITE),
        StrokeKind::Outside,
    );
    let milieu = zone.center();
    let trait_fin = Stroke::new(1.0, Color32::from_rgb(255, 80, 80));
    peintre.hline(zone.x_range(), milieu.y, trait_fin);
    peintre.vline(milieu.x, zone.y_range(), trait_fin);
}
