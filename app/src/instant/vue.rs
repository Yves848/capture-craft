use super::*;
use crate::{
    apparence,
    composants::{annonce, bouton_principal},
    icones::Icone,
    selection::texture,
};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Affichage {
    pub aller: bool,
    pub zoom: f32,
    texture: Option<(usize, egui::TextureHandle)>,
    miniatures: BTreeMap<usize, egui::TextureHandle>,
    origine: Option<Pos2>,
    ecarts: bool,
    /// Les deux états comparés, l'écart, et un cadre par endroit qui change.
    mesure: Option<(usize, usize, Ecart, Vec<RectPx>)>,
}
fn bouton(ui: &mut egui::Ui, t: &str, permis: bool) -> bool {
    ui.add_enabled(permis, egui::Button::new(t)).clicked()
}
fn temps(ms: u64) -> String {
    (tr().instant.seconde)(ms)
}
pub(super) fn rapport(rect: RectPx, origine: Pos2, k: f32) -> Rect {
    Rect::from_min_size(
        origine + Vec2::new(rect.x as f32, rect.y as f32) * k,
        Vec2::new(rect.largeur as f32, rect.hauteur as f32) * k,
    )
}
pub(super) fn rectangle(r: Rect, zone: Rect, [w, h]: [u32; 2]) -> Option<RectPx> {
    let intersection = r.intersect(zone);
    if !intersection.is_positive() {
        return None;
    }
    let k = Vec2::new(w as f32 / zone.width(), h as f32 / zone.height());
    let a = (intersection.min - zone.min) * k;
    let b = (intersection.max - zone.min) * k;
    let (x, y) = (a.x.floor() as u32, a.y.floor() as u32);
    let largeur = (b.x.ceil() as u32).min(w).saturating_sub(x);
    let hauteur = (b.y.ceil() as u32).min(h).saturating_sub(y);
    (largeur > 0 && hauteur > 0).then_some(RectPx {
        x,
        y,
        largeur,
        hauteur,
    })
}

impl Atelier {
    pub(super) fn contenu(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().instant;
        let j = apparence::jetons();
        ui.visuals_mut().selection.stroke.color = j.sur_accent;
        let mut retour = false;
        if self.protege {
            ui.horizontal_wrapped(|ui| {
                retour = ui.button(format!("‹  {}", tr().exemple.titre)).clicked();
                ui.heading(tr().demo.titre);
            });
            annonce(ui, &self.message);
            if !retour {
                self.afficher_demo(ui, c)
            }
            return !retour;
        }
        let presente = self.film.nombre() > 0;
        ui.horizontal_wrapped(|ui| {
            let nom = if presente { t.abandon } else { t.retour };
            retour = bouton(ui, nom, !self.retenue.posee);
            ui.separator();
            ui.heading(t.titre);
            if presente {
                ui.separator();
                for (id, nom) in [
                    (Onglet::Prise, t.preparer),
                    (Onglet::Film, t.film),
                    (Onglet::Regle, t.regles),
                    (Onglet::Sequence, t.sequence),
                    (Onglet::Demo, tr().demo.titre),
                ] {
                    if ui.selectable_value(&mut self.onglet, id, nom).clicked() {
                        self.vue.origine = None
                    }
                }
            }
            if presente && !self.protege && ui.button(tr().exemple.titre).clicked() {
                self.serie_enregistree(c)
            }
            if (presente || self.cible.is_some()) && ui.button(t.effacer).clicked() {
                *self = Self::nouveau(c);
                ui.ctx().request_repaint()
            }
        });
        if retour && self.peut_finir() {
            return false;
        }
        ui.separator();
        annonce(ui, &self.message);
        if self.message.is_empty() && presente {
            ui.add_space(ui.spacing().interact_size.y);
        }
        if self.onglet == Onglet::Demo && presente {
            self.afficher_demo(ui, c);
            return true;
        }
        self.demo.en_pause();
        if self.onglet == Onglet::Prise || self.film.nombre() == 0 {
            egui::ScrollArea::vertical()
                .id_salt("instant-choix")
                .show(ui, |ui| {
                    let largeur = ui.available_width().min(760.);
                    ui.horizontal_top(|ui| {
                        ui.add_space(((ui.available_width() - largeur) * 0.5).max(0.));
                        ui.vertical(|ui| {
                            ui.set_width((largeur - 12.).max(200.));
                            self.preparer(ui)
                        });
                    });
                });
            return true;
        }
        let max = self.film.vues().len() - 1;
        if ui.is_enabled() && ui.ctx().memory(|m| m.focused().is_none()) {
            let i = ui.input(|e| {
                if e.key_pressed(egui::Key::ArrowRight) {
                    Some((self.courant + 1).min(max))
                } else if e.key_pressed(egui::Key::ArrowLeft) {
                    Some(self.courant.saturating_sub(1))
                } else if e.key_pressed(egui::Key::Home) {
                    Some(0)
                } else if e.key_pressed(egui::Key::End) {
                    Some(max)
                } else {
                    None
                }
            });
            if let Some(i) = i {
                self.choisir(i)
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(if self.exemple { t.exemple } else { t.memoire });
            ui.label(format!(
                "{}   ·   {} {}   ·   {} {}   ·   {} {}",
                temps(self.film.duree()),
                t.nombre,
                self.film.nombre(),
                t.etats,
                max + 1,
                (tr().commun.decimal)(self.film.octets() as f32 / 1048576.),
                t.unite
            ));
            if self.film.retirees() > 0 {
                ui.weak(t.tronque);
            }
        });
        let largeur = ui.available_width();
        let hauteur = (ui.available_height() - 6.).max(150.);
        if largeur < 620. {
            egui::ScrollArea::vertical()
                .id_salt("instant-etroit")
                .show(ui, |ui| {
                    self.toile(ui, Vec2::new(largeur, hauteur.max(420.) * 0.68));
                    self.outils(ui, c);
                });
        } else {
            let droite = (largeur * 0.31).clamp(270., 360.);
            let gauche = Vec2::new(largeur - droite - 22., hauteur);
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    gauche,
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.toile(ui, gauche),
                );
                ui.separator();
                ui.allocate_ui_with_layout(
                    Vec2::new(droite, hauteur),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt(("instant-outils", self.onglet as u8))
                            .max_height(hauteur)
                            .show(ui, |ui| {
                                ui.set_width(droite - 15.);
                                self.outils(ui, c)
                            });
                    },
                );
            });
        }
        true
    }

    fn preparer(&mut self, ui: &mut egui::Ui) {
        let t = &tr().instant;
        ui.add_space(12.);
        ui.heading(t.source);
        ui.add_space(6.);
        if self.film.nombre() == 0 {
            ui.label(t.vide);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.actualiser).clicked() {
                    self.fenetres = Self::lister();
                    self.cible = None;
                    self.message = Self::constat(&self.fenetres, ciblee::refus());
                }
                if ui.button(tr().demo.exemple).clicked()
                    && let Err(e) = self.exemple_demo()
                {
                    self.message = e
                }
                if ui.button(t.essai).clicked()
                    && let Err(e) = self.demonstration()
                {
                    self.message = e
                }
            });
            if !self.fenetres.is_empty() {
                egui::ScrollArea::vertical()
                    .max_height(190.)
                    .show(ui, |ui| {
                        for f in &self.fenetres {
                            if ui
                                .selectable_label(
                                    self.cible.as_ref() == Some(f),
                                    format!("{} · {}", f.application, f.titre),
                                )
                                .clicked()
                            {
                                self.cible = Some(f.clone());
                                if self.dimensions.take().is_some() {
                                    self.regle = Regle::default();
                                    self.temoin = None;
                                }
                                self.message.clear();
                            }
                        }
                    });
            }
        } else {
            ui.strong(
                self.cible
                    .as_ref()
                    .map_or(if self.exemple { t.exemple } else { t.perdu }, |f| {
                        &f.application
                    }),
            );
            ui.weak(t.nouvelle);
        }
        ui.add_space(14.);
        ui.separator();
        ui.add_space(8.);
        let p = &mut self.programme;
        ui.horizontal_wrapped(|ui| {
            for (m, nom) in [
                (Mode::Manuel, t.manuel),
                (Mode::Auto, t.auto),
                (Mode::Differe, t.differe),
                (Mode::Rafale, t.rafale),
                (Mode::Intervalle, t.intervalle),
                (Mode::Demo, tr().demo.titre),
            ] {
                if ui.selectable_value(&mut p.mode, m, nom).changed() {
                    p.pas = match m {
                        Mode::Rafale | Mode::Demo => 100,
                        Mode::Intervalle => 2000,
                        _ => 200,
                    };
                    p.delai = if m == Mode::Differe { 3 } else { 0 };
                }
            }
        });
        ui.add_space(10.);
        if p.mode == Mode::Demo {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr().demo.duree);
                for n in [5, 10, 15, 30] {
                    ui.selectable_value(&mut p.secondes, n, format!("{n} s"));
                }
            });
            if self.regle.zone.is_some() && self.film.nombre() > 0 {
                ui.checkbox(&mut self.limiter, tr().demo.recadrer);
            } else {
                self.limiter = false;
                ui.weak(tr().demo.cadre);
            }
            if cfg!(target_os = "linux") {
                ui.weak(tr().demo.manuel);
            } else {
                ui.checkbox(&mut self.suivre_souris, tr().demo.direct);
            }
        }
        if matches!(p.mode, Mode::Manuel | Mode::Auto) {
            if p.secondes == 15 {
                p.secondes = 10
            }
            ui.horizontal(|ui| {
                ui.label(t.memoire);
                for n in [5, 10, 30] {
                    ui.selectable_value(&mut p.secondes, n, format!("{n} s"));
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(t.delai);
            ui.add(
                egui::DragValue::new(&mut p.delai)
                    .range(0..=600)
                    .suffix(" s"),
            );
            if p.mode != Mode::Differe {
                ui.label(t.pas);
                let limite = if p.mode == Mode::Intervalle {
                    3600000
                } else {
                    2000
                };
                ui.add(
                    egui::DragValue::new(&mut p.pas)
                        .range(50..=limite)
                        .speed(10.)
                        .suffix(" ms"),
                );
            }
            if matches!(p.mode, Mode::Rafale | Mode::Intervalle) {
                ui.label(t.nombre);
                ui.add(egui::DragValue::new(&mut p.nombre).range(2..=600));
            }
        });
        if p.mode == Mode::Auto {
            ui.add_space(8.);
            if self.film.nombre() > 0 {
                if ui.button(t.regles).clicked() {
                    self.onglet = Onglet::Regle
                }
            } else {
                self.criteres(ui);
                ui.weak(t.apercu);
            }
        }
        ui.add_space(10.);
        ui.weak(t.plafond);
        ui.weak(t.indicateur);
        ui.add_space(12.);
        let nom = if self.film.nombre() > 0 {
            t.remplacer
        } else {
            t.demarrer
        };
        if bouton_principal(
            ui,
            Some(Icone::Viseur),
            nom,
            self.cible.is_some() && self.analyse.is_none(),
            None,
            None,
        )
        .clicked()
        {
            if let Err(e) = self.demarrer() {
                self.message = e
            }
            ui.ctx().request_repaint();
        }
    }

    fn outils(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().instant;
        ui.add_space(7.);
        match self.onglet {
            Onglet::Film => {
                ui.heading(t.film);
                ui.label(t.navigation);
                ui.add_space(10.);
                self.details(ui);
                ui.separator();
                self.zones(ui);
                ui.separator();
                if ui.button(t.choix).clicked() {
                    self.sequence = self.film.sequence(self.courant);
                    self.valide = false;
                    self.onglet = Onglet::Sequence;
                }
            }
            Onglet::Regle => self.declencheur(ui, c),
            Onglet::Sequence => self.preuve(ui),
            Onglet::Prise | Onglet::Demo => {}
        }
        ui.add_space(5.);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.copier).clicked() {
                self.message = match self.copier(ui.ctx(), c) {
                    Ok(()) => {
                        self.noter_la_sortie(Sortie::Png);
                        t.copie.into()
                    }
                    Err(e) => e,
                }
            }
            if ui.button(t.png).clicked() {
                self.demander(Sortie::Png)
            }
        });
    }

    fn details(&self, ui: &mut egui::Ui) {
        let t = &tr().instant;
        let v = &self.film.vues()[self.courant];
        ui.label(format!(
            "{}  {} – {}",
            t.temps,
            temps(v.debut()),
            temps(v.fin())
        ));
        ui.label(format!("{}  {} ms", t.constate, v.fin() - v.debut()));
        if self.courant + 1 == self.film.vues().len() {
            ui.weak(t.ouvert);
        }
        if let Some((_, _, e, _)) = &self.vue.mesure
            && self.vue.ecarts
        {
            ui.label(format!("{}  {} / {}", t.pixels, e.pixels, e.total));
        }
    }

    fn criteres(&mut self, ui: &mut egui::Ui) {
        let t = &tr().instant;
        let r = &mut self.regle;
        ui.horizontal_wrapped(|ui| {
            for (critere, nom) in [
                (Critere::Changement, t.visuel),
                (Critere::Temoin, t.temoin),
                (Critere::Couleur, t.couleur),
                (Critere::Texte, t.texte),
            ] {
                ui.selectable_value(&mut r.critere, critere, nom);
            }
        });
        if r.critere != Critere::Changement {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut r.disparition, false, t.apparition);
                ui.selectable_value(&mut r.disparition, true, t.disparition);
            });
        }
        if r.critere == Critere::Texte {
            ui.add(
                egui::TextEdit::singleline(&mut r.texte)
                    .id_salt("texte-attendu")
                    .char_limit(128)
                    .hint_text(t.lecture),
            );
        } else {
            if r.critere == Critere::Couleur {
                ui.horizontal(|ui| {
                    ui.color_edit_button_srgb(&mut r.couleur);
                    for v in &mut r.couleur {
                        ui.add(egui::DragValue::new(v));
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.label(t.tolerance);
                ui.add(egui::DragValue::new(&mut r.tolerance));
            });
            ui.horizontal(|ui| {
                ui.label(if r.critere == Critere::Temoin {
                    t.difference
                } else {
                    t.part
                });
                ui.add(
                    egui::DragValue::new(&mut r.pour_mille)
                        .range(1..=1000)
                        .suffix(" ‰"),
                );
            });
        }
        ui.horizontal(|ui| {
            ui.label(t.maintien);
            ui.add(
                egui::DragValue::new(&mut r.maintien_ms)
                    .range(0..=30000)
                    .speed(20.)
                    .suffix(" ms"),
            );
        });
    }
    fn zones(&mut self, ui: &mut egui::Ui) {
        let t = &tr().instant;
        ui.horizontal_wrapped(|ui| {
            for (outil, nom, n) in [
                (Outil::Zone, t.zone, usize::from(self.regle.zone.is_some())),
                (Outil::Ignorer, t.exclure, self.regle.ignorees.len()),
                (Outil::Masque, t.masquer, self.regle.masques.len()),
            ] {
                ui.selectable_value(&mut self.outil, outil, format!("{nom} ({n})"));
            }
        });
        ui.weak(t.definir);
        let existe = match self.outil {
            Outil::Zone => self.regle.zone.is_some(),
            Outil::Ignorer => !self.regle.ignorees.is_empty(),
            Outil::Masque => !self.regle.masques.is_empty(),
        };
        if bouton(ui, t.retirer, existe) {
            match self.outil {
                Outil::Zone => self.regle.zone = None,
                Outil::Ignorer => {
                    self.regle.ignorees.pop();
                }
                Outil::Masque => {
                    self.regle.masques.pop();
                }
            }
            self.invalider();
        }
    }
    fn declencheur(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().instant;
        ui.heading(t.regles);
        let avant = self.regle.clone();
        self.criteres(ui);
        if self.regle.critere == Critere::Temoin {
            if ui.button(t.retenir).clicked() {
                self.temoin = Some(self.film.vues()[self.courant].image.clone());
                self.invalider()
            }
            if self.temoin.is_some() {
                if ui.button(t.oublier).clicked() {
                    self.temoin = None;
                    self.invalider()
                }
            } else {
                ui.weak(t.manque);
            }
        }
        if avant != self.regle {
            self.invalider()
        }
        ui.separator();
        self.zones(ui);
        ui.add_space(6.);
        if self.analyse.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t.simulation);
            });
        } else if bouton_principal(ui, None, t.simuler, true, None, None).clicked() {
            self.simuler(c, ui.ctx())
        }
        if !self.evenements.is_empty() {
            ui.label(format!("{}  {}", t.evenements, self.evenements.len()));
            ui.horizontal_wrapped(|ui| {
                for n in 0..self.evenements.len() {
                    let i = self.evenements[n];
                    if ui
                        .selectable_label(i == self.courant, temps(self.film.vues()[i].debut()))
                        .clicked()
                    {
                        self.choisir(i)
                    }
                }
            });
        }
        if self.cible.is_some() && ui.button(t.armer).clicked() {
            self.onglet = Onglet::Prise;
            self.programme.mode = Mode::Auto;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.enregistrer).clicked() {
                self.demander(Sortie::Regle)
            }
            if ui.button(t.charger).clicked() {
                self.demander(Sortie::Ouvrir)
            }
        });
        ui.weak(t.prive);
    }

    fn preuve(&mut self, ui: &mut egui::Ui) {
        let t = &tr().instant;
        ui.heading(t.sequence);
        for (n, nom) in [t.avant, t.incident, t.apres].iter().enumerate() {
            let i = self.sequence[n];
            let valeur = i.map_or_else(|| "—".into(), |i| temps(self.film.vues()[i].debut()));
            if ui
                .add_enabled(
                    i.is_some(),
                    egui::Button::new(format!("{nom}    {valeur}"))
                        .selected(i == Some(self.courant)),
                )
                .clicked()
                && let Some(i) = i
            {
                self.choisir(i)
            }
        }
        self.details(ui);
        let i = self.courant;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.choix).clicked() {
                self.sequence = self.film.sequence(i);
                self.valide = false
            }
            if bouton(ui, t.precedent, self.sequence[1].is_some_and(|j| i < j)) {
                self.sequence[0] = Some(i);
                self.valide = false
            }
            if bouton(ui, t.suivant, self.sequence[1].is_some_and(|j| i > j)) {
                self.sequence[2] = Some(i);
                self.valide = false
            }
        });
        ui.separator();
        self.zones(ui);
        ui.weak(t.protection);
        if self.triplet().is_none() {
            ui.label(t.incomplet);
            return;
        }
        ui.checkbox(&mut self.valide, t.verifier);
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.ticket, self.valide) {
                self.demander(Sortie::Ticket)
            }
            if bouton(ui, t.guide, self.valide) {
                self.demander(Sortie::Guide)
            }
        });
    }
}
impl Atelier {
    fn toile(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let t = &tr().instant;
        let j = apparence::jetons();
        let courant = self.courant;
        let len = self.film.vues().len();
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, "◀", courant > 0) {
                self.choisir(courant - 1)
            }
            ui.monospace(format!("{}/{}", courant + 1, len));
            if bouton(ui, "▶", courant + 1 < len) {
                self.choisir(courant + 1)
            }
            ui.separator();
            for (k, nom) in [(0., t.ajuster), (1., "100 %"), (2., "200 %")] {
                ui.selectable_value(&mut self.vue.zoom, k, nom);
            }
            ui.checkbox(&mut self.vue.ecarts, t.ecarts);
        });
        let i = self.courant;
        let etat = &self.film.vues()[i];
        let image = etat.image.clone();
        let mut comparaison = i.checked_sub(1);
        if self.onglet == Onglet::Sequence {
            if Some(i) == self.sequence[1] {
                comparaison = self.sequence[0]
            }
            if Some(i) == self.sequence[2] {
                comparaison = self.sequence[1]
            }
        }
        if self.vue.ecarts
            && let Some(a) = comparaison
        {
            if (self.vue.mesure.as_ref()).is_none_or(|(p, q, ..)| (*p, *q) != (a, i)) {
                self.vue.mesure = self
                    .regle
                    .localiser(&self.film.vues()[a].image, &image)
                    .ok()
                    .map(|(e, zones)| (a, i, e, zones));
            }
        } else {
            self.vue.mesure = None
        }
        if self.vue.texture.as_ref().is_none_or(|(n, _)| *n != i) {
            let Ok(source) = proteger(&image, &self.regle.masques, None) else {
                return;
            };
            self.vue.texture = Some((i, texture(ui.ctx(), "instant", &source)));
        }
        let tex = self.vue.texture.as_ref().unwrap().1.id();
        let taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
        let fenetre = Vec2::new(place.x, (place.y - 163.).max(95.));
        let k = if self.vue.zoom == 0. {
            ((fenetre.x - 14.) / taille.x)
                .min((fenetre.y - 14.) / taille.y)
                .max(0.001)
        } else {
            self.vue.zoom / ui.ctx().pixels_per_point()
        };
        let mut ajoute = None;
        egui::Frame::new()
            .fill(j.toile)
            .corner_radius(8.)
            .show(ui, |ui| {
                ui.set_max_size(fenetre);
                egui::ScrollArea::both()
                    .id_salt("instant-image")
                    .auto_shrink([false, false])
                    .scroll_source(egui::scroll_area::ScrollSource {
                        drag: egui::scroll_area::DragScroll::Never,
                        ..Default::default()
                    })
                    .max_width(fenetre.x)
                    .max_height(fenetre.y)
                    .show(ui, |ui| {
                        let (r, rep) = ui
                            .allocate_exact_size(fenetre.max(taille * k), Sense::click_and_drag());
                        let ppp = ui.ctx().pixels_per_point();
                        let image_rect = crate::composants::au_milieu(r, taille * k, ppp);
                        let paint = ui.painter();
                        paint.image(
                            tex,
                            image_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                            Color32::WHITE,
                        );
                        let tracer = |r: Rect, c: Color32| {
                            paint.rect_stroke(r, 2., Stroke::new(2., c), StrokeKind::Inside);
                        };
                        if self.onglet == Onglet::Regle || self.onglet == Onglet::Film {
                            if let Some(z) = self.regle.zone {
                                tracer(rapport(z, image_rect.min, k), j.lien)
                            }
                            for &z in &self.regle.ignorees {
                                tracer(rapport(z, image_rect.min, k), Color32::GOLD)
                            }
                        }
                        for &z in self.vue.mesure.iter().flat_map(|(.., zones)| zones) {
                            tracer(rapport(z, image_rect.min, k), j.erreur)
                        }
                        if rep.drag_started() {
                            self.vue.origine = ui.input(|e| e.pointer.press_origin())
                        }
                        if let Some(a) = self.vue.origine
                            && let Some(b) = rep.interact_pointer_pos()
                        {
                            let rect = Rect::from_two_pos(a, b).intersect(image_rect);
                            if rect.is_positive() {
                                tracer(rect, j.accent)
                            }
                            if rep.drag_stopped() {
                                ajoute =
                                    rectangle(rect, image_rect, [image.largeur(), image.hauteur()])
                            }
                        }
                        if rep.drag_stopped() {
                            self.vue.origine = None
                        }
                    });
            });
        ui.horizontal_wrapped(|ui| {
            ui.monospace(format!(
                "{} – {}   ·   ×{}",
                temps(etat.debut()),
                temps(etat.fin()),
                etat.nombre()
            ));
            if let Some((_, _, e, _)) = &self.vue.mesure {
                ui.colored_label(j.erreur, format!("{}  {}", t.pixels, e.pixels));
            }
        });
        if let Some(z) = ajoute {
            match self.outil {
                Outil::Zone => self.regle.zone = Some(z),
                Outil::Masque if self.regle.masques.len() < 32 => self.regle.masques.push(z),
                Outil::Ignorer if self.regle.ignorees.len() < 32 => self.regle.ignorees.push(z),
                _ => {
                    self.message = t.invalide.into();
                    return;
                }
            }
            self.invalider();
            ui.ctx().request_repaint();
        }
        self.pellicule(ui, place.x);
    }
    fn pellicule(&mut self, ui: &mut egui::Ui, largeur: f32) {
        let j = apparence::jetons();
        let mut choix = None;
        let mut visibles = vec![];
        egui::ScrollArea::horizontal()
            .id_salt("instant-film")
            .max_width(largeur)
            .max_height(100.)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, v) in self.film.vues().iter().enumerate() {
                        let (r, reponse) =
                            ui.allocate_exact_size(Vec2::new(107., 82.), Sense::click());
                        if self.vue.aller && i == self.courant {
                            reponse.scroll_to_me(Some(egui::Align::Center))
                        }
                        if !ui.is_rect_visible(r) {
                            continue;
                        }
                        visibles.push(i);
                        if reponse.clicked() {
                            choix = Some(i)
                        }
                        if !self.vue.miniatures.contains_key(&i)
                            && let Ok(im) = proteger(&v.image, &self.regle.masques, None)
                        {
                            let petite = crate::capture::geometrie::reduire(&im, 190);
                            self.vue
                                .miniatures
                                .insert(i, texture(ui.ctx(), "instant-mini", &petite));
                        }
                        let actif = i == self.courant;
                        let marquer = self.evenements.contains(&i);
                        let bord = if actif {
                            j.bord_du_choisi
                        } else if marquer {
                            j.reussite
                        } else {
                            j.bord
                        };
                        let p = ui.painter();
                        p.rect_filled(
                            r,
                            6.,
                            if actif {
                                j.choisi
                            } else if reponse.hovered() {
                                j.survol
                            } else {
                                j.toile
                            },
                        );
                        if let Some(tex) = self.vue.miniatures.get(&i) {
                            let d = tex.size_vec2();
                            let k = (99. / d.x).min(52. / d.y);
                            p.image(
                                tex.id(),
                                Rect::from_center_size(r.center_top() + Vec2::new(0., 31.), d * k),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        p.rect_stroke(
                            r,
                            6.,
                            Stroke::new(if actif || marquer { 2. } else { 1. }, bord),
                            StrokeKind::Inside,
                        );
                        let label =
                            format!("{}{}", if marquer { "● " } else { "" }, temps(v.debut()));
                        p.text(
                            r.center_bottom() - Vec2::new(0., 5.),
                            egui::Align2::CENTER_BOTTOM,
                            label,
                            egui::FontId::proportional(12.),
                            if actif { j.sur_accent } else { j.texte },
                        );
                    }
                });
            });
        self.vue.miniatures.retain(|i, _| visibles.contains(i));
        self.vue.aller = false;
        if let Some(i) = choix {
            self.choisir(i);
            ui.ctx().request_repaint()
        }
    }
}
