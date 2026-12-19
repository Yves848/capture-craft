//! Le menu du clic droit d'une vignette ou d'une épingle — issue #82, ADR 0057.
//!
//! winit n'ouvre pas de menu sous Wayland, et celui d'egui ne sort pas de sa fenêtre : sur une
//! vignette de 280 points, ou une épingle plus petite encore, il serait coupé. Il s'ouvre donc
//! dans une fenêtre à lui, transparente, sur toute la part utile de l'écran : un clic à côté le
//! ferme, comme tout menu. Le choix fait suit le chemin de ceux du menu du système
//! (`plateforme::choix_des_menus`).

use std::sync::Mutex;

use eframe::egui;

use super::hyprland::{self, Moniteur};
use crate::capture::nos_fenetres::Ephemere;
use crate::epingle::menu_d_egui;
use crate::langue::tr;
use crate::plateforme::ElementDeMenu;
use crate::selection::verrou;

struct Ouvert {
    numero: u64,
    elements: Vec<ElementDeMenu>,
    /// Où il s'ouvre dans sa fenêtre, et la taille de celle-ci, en points.
    place: [f64; 2],
    taille: [f64; 2],
    /// Sa fenêtre a eu le clavier : le perdre le ferme.
    active: bool,
}

static OUVERT: Mutex<Option<Ouvert>> = Mutex::new(None);
static CHOIX: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// La part utile de l'écran où est `pointeur`, et la place du pointeur dans elle.
fn ou_l_ouvrir(
    [x, y]: [f64; 2],
    moniteurs: &[Moniteur],
) -> Option<(&Moniteur, [f64; 2], [f64; 2])> {
    let ecran = hyprland::le_plus_proche([x, y], moniteurs)?;
    let [x0, y0, l, h] = ecran.zone_utile;
    Some((
        ecran,
        [(x - x0).clamp(0.0, l), (y - y0).clamp(0.0, h)],
        [l, h],
    ))
}

/// Ouvre le menu sous le pointeur, à la place de celui qui serait resté ouvert.
pub fn ouvrir(elements: &[ElementDeMenu]) -> Result<(), String> {
    let (pointeur, moniteurs) = (hyprland::pointeur()?, hyprland::moniteurs()?);
    let (ecran, place, taille) =
        ou_l_ouvrir(pointeur, &moniteurs).ok_or(tr().capture.aucun_ecran)?;
    hyprland::preparer_le_menu(ecran)?;
    let mut ouvert = verrou(&OUVERT);
    let numero = ouvert.as_ref().map_or(0, |m| m.numero + 1);
    *ouvert = Some(Ouvert {
        numero,
        elements: elements.to_vec(),
        place,
        taille,
        active: false,
    });
    Ok(())
}

/// Montre le menu ouvert, s'il y en a un : à chaque passe de la fenêtre principale, eframe
/// fermant la fenêtre qu'on ne montre pas.
pub fn montrer(ctx: &egui::Context) {
    let Some((numero, [l, h])) = verrou(&OUVERT).as_ref().map(|m| (m.numero, m.taille)) else {
        return;
    };
    let constructeur = egui::ViewportBuilder::default()
        .with_title(Ephemere::Menu.titre(numero))
        .with_app_id(hyprland::APPLICATION)
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_inner_size([l as f32, h as f32]);
    ctx.show_viewport_deferred(
        egui::ViewportId::from_hash_of(("menu", numero)),
        constructeur,
        |ui, _| dessiner(ui),
    );
}

fn dessiner(ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let mut tenu = verrou(&OUVERT);
    let Some(menu) = tenu.as_mut() else {
        return;
    };
    let focus = ctx.input(|i| i.viewport().focused);
    menu.active |= focus == Some(true);
    let mut reste =
        !(menu.active && focus == Some(false)) && !ctx.input(|i| i.viewport().close_requested());
    let [x, y] = menu.place.map(|v| v as f32 / ctx.zoom_factor());
    let choisi = egui::Popup::new(
        egui::Id::unique(("menu-contextuel", menu.numero)),
        ctx.clone(),
        egui::PopupAnchor::Position(egui::pos2(x, y)),
        ui.layer_id(),
    )
    .kind(egui::PopupKind::Menu)
    .layout(egui::Layout::top_down_justified(egui::Align::Min))
    .open_bool(&mut reste)
    .show(|ui| menu_d_egui(ui, &menu.elements))
    .and_then(|reponse| reponse.inner);
    let fini = choisi.is_some() || !reste;
    if let Some(choisi) = choisi {
        verrou(&CHOIX).push(choisi);
    }
    if fini {
        *tenu = None;
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

/// Les choix faits depuis le dernier appel.
pub fn choix() -> Vec<String> {
    std::mem::take(&mut *verrou(&CHOIX))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sur le deuxième écran, la place se compte depuis le coin de sa part utile : le menu
    /// s'ouvrirait sinon hors de sa fenêtre, sans paraître.
    #[test]
    fn le_menu_s_ouvre_sous_le_pointeur() {
        let moniteurs = hyprland::ecrans_d_essai();
        let (ecran, place, taille) = ou_l_ouvrir([1500.0, 130.0], &moniteurs).unwrap();
        let [x0, y0, l, h] = ecran.zone_utile;
        assert_eq!(ecran.nom, "DP-2");
        assert_eq!(place, [1500.0 - x0, 130.0 - y0]);
        assert_eq!(taille, [l, h]);
    }
}
