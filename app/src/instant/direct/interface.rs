use super::*;
use crate::{
    composants::{bouton_icone, bouton_principal},
    formulaire::Decimales,
    icones::Icone,
};
use scene::COULEURS;

fn montrer_image(
    ui: &mut egui::Ui,
    tex: &egui::TextureHandle,
    place: Vec2,
    sens: Sense,
) -> egui::Response {
    let taille = tex.size_vec2();
    let k = (place.x / taille.x).min(place.y / taille.y);
    let cadre = ui.allocate_exact_size(place, Sense::hover()).0;
    let r = Rect::from_center_size(cadre.center(), taille * k);
    ui.painter().image(
        tex.id(),
        r,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
    ui.interact(r, ui.make_persistent_id("miroir"), sens)
}

/// La fenêtre que le public regarde.
pub(super) fn fenetre_du_public() -> egui::ViewportBuilder {
    crate::plateforme::panneau(tr().direct.public, false)
        .with_inner_size([740., 410.])
        .with_min_inner_size([320., 180.])
}

impl Presentation {
    fn fenetre(&mut self, ctx: &egui::Context, c: &Partage) {
        let t = &tr().direct;
        let mut fermer = false;
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("public-direct"),
            fenetre_du_public(),
            |ui, _| {
                fermer = ui.input(|i| i.viewport().close_requested());
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(Color32::from_rgb(16, 23, 37)))
                    .show(ui, |ui| {
                        if self.direct
                            && self.autorise(c)
                            && let Some(tex) = &self.public
                        {
                            montrer_image(ui, tex, ui.available_size(), Sense::hover());
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    egui::RichText::new(t.pause).size(23.).color(Color32::WHITE),
                                )
                            });
                        }
                    });
            },
        );
        if fermer {
            self.fenetre_public = false;
            self.suspendre();
            ctx.request_repaint();
        }
    }

    fn flottante(&mut self, ctx: &egui::Context) {
        let t = &tr().direct;
        let taille = if self.reduite {
            [400., 54.]
        } else {
            [635., 145.]
        };
        let a_tenir = taille.map(f64::from);
        if !self.palette_montree {
            // Au milieu de l'écran, elle couvrirait la source, et la diffusion s'arrêterait.
            self.suivi = Default::default();
            self.place_de_la_palette = (self.cible.as_ref())
                .and_then(|c| crate::plateforme::place_a_cote(c.cadre, a_tenir));
        }
        let mut encore = crate::plateforme::tenir_la_taille(t.titre, a_tenir, &mut self.suivi);
        if let Some(place) = self.place_de_la_palette {
            if crate::plateforme::tenir_a(t.titre, place, true, &mut self.suivi) {
                encore = true;
            } else {
                self.place_de_la_palette = None;
            }
        }
        if encore {
            ctx.request_repaint();
        }
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("palette-direct"),
            crate::plateforme::panneau(t.titre, true)
                .with_inner_size(taille)
                .with_min_inner_size([320., 50.]),
            |ui, _| {
                if ui.input(|i| i.viewport().close_requested()) {
                    self.palette = false;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.choisir(Mode::Main)
                }
                egui::CentralPanel::default().show(ui, |ui| {
                    // Hyprland ne lui donne pas de barre de titre : elle se tient par son fond.
                    let fond = ui.make_persistent_id("fond");
                    if ui
                        .interact(ui.max_rect(), fond, Sense::drag())
                        .drag_started()
                    {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(if self.reduite { t.etendre } else { t.ranger })
                                .clicked()
                            {
                                self.reduite = !self.reduite;
                            }
                            if self.direct {
                                if ui.button(t.attente).clicked() {
                                    self.suspendre()
                                }
                            } else {
                                ui.label(t.prive);
                            }
                            if ui.button(t.ancrer).clicked() {
                                self.palette = false;
                            }
                            let nom = t.fermer_la_palette;
                            if bouton_icone(ui, Icone::Fermer, false, true, nom, None).clicked() {
                                self.palette = false;
                            }
                        });
                        if !self.reduite {
                            self.outils(ui);
                            ui.horizontal_wrapped(|ui| {
                                self.bouton_garder(ui);
                                if self.direct
                                    && self.fond.is_none()
                                    && ui
                                        .button(if self.gel { t.retour } else { t.figer })
                                        .clicked()
                                {
                                    self.figer()
                                }
                            });
                        }
                    });
                });
            },
        );
    }

    fn outils(&mut self, ui: &mut egui::Ui) {
        let t = &tr().direct;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            for (mode, icone, nom) in [
                (Mode::Main, Icone::Selection, t.souris),
                (Mode::Deplacer, Icone::ZoneRectangle, t.deplacer),
                (Mode::Crayon, Icone::Crayon, t.crayon),
                (Mode::Surligneur, Icone::Surligneur, t.surligner),
                (Mode::Fleche, Icone::Fleche, t.fleche),
                (Mode::Rectangle, Icone::Rectangle, t.rectangle),
                (Mode::Ellipse, Icone::Ellipse, t.ellipse),
                (Mode::Texte, Icone::Texte, t.texte),
                (Mode::Numero, Icone::Numero, t.numero),
                (Mode::Laser, Icone::Viseur, t.laser),
                (Mode::Projecteur, Icone::Projecteur, t.projecteur),
                (Mode::Loupe, Icone::Loupe, t.loupe),
                (Mode::Zoom, Icone::Plus, t.zoom),
            ] {
                if bouton_icone(ui, icone, self.stylet.mode == mode, true, nom, None).clicked() {
                    self.choisir(if self.stylet.mode == mode {
                        Mode::Main
                    } else {
                        mode
                    });
                }
            }
            ui.separator();
            let existe = self.scene().is_some_and(|s| !s.dessins.is_empty());
            if bouton_icone(ui, Icone::Annuler, false, existe, t.annuler, None).clicked()
                && let Some(s) = self.scene_mut()
            {
                s.dessins.pop();
                self.a_recalculer = true;
            }
            if bouton_icone(ui, Icone::Supprimer, false, existe, t.effacer, None).clicked()
                && let Some(s) = self.scene_mut()
            {
                s.dessins.clear();
                self.a_recalculer = true;
            }
        });
    }

    fn reglages(&mut self, ui: &mut egui::Ui) {
        let t = &tr().direct;
        let mode = self.stylet.mode;
        ui.horizontal_wrapped(|ui| {
            if mode == Mode::Main {
                ui.strong(t.souris);
                ui.label(t.main);
                return;
            }
            if mode == Mode::Masque {
                ui.strong(t.masque);
                return;
            }
            let s = &mut self.stylet;
            if mode != Mode::Deplacer {
                ui.label(t.couleur);
                for (couleur, nom) in COULEURS
                    .into_iter()
                    .zip([t.orange, t.bleu, t.vert, t.jaune])
                {
                    let (r, rep) = ui.allocate_exact_size(Vec2::splat(25.), Sense::click());
                    if rep.on_hover_text(nom).clicked() {
                        s.couleur = couleur;
                        self.a_recalculer = true;
                    }
                    ui.painter().circle_filled(
                        r.center(),
                        8.,
                        Color32::from_rgb(couleur.r, couleur.v, couleur.b),
                    );
                    if s.couleur == couleur {
                        ui.painter().circle_stroke(
                            r.center(),
                            11.,
                            Stroke::new(1.5, ui.visuals().text_color()),
                        );
                    }
                }
            }
            if mode.effet() {
                if mode == Mode::Laser {
                    ui.checkbox(&mut s.halo, t.halo);
                    ui.checkbox(&mut s.trainee, t.trainee);
                    ui.checkbox(&mut s.impulsion, t.impulsion);
                }
                if !cfg!(target_os = "linux")
                    && self.cible.is_some()
                    && self.direct
                    && !self.gel
                    && self.fond.is_none()
                {
                    ui.checkbox(&mut s.suivre, t.suivre);
                }
                return;
            }
            if mode != Mode::Deplacer {
                ui.label(t.epaisseur);
                ui.add(
                    egui::DragValue::new(&mut s.largeur)
                        .range(1.0..=12.0)
                        .speed(0.2)
                        .decimales(),
                );
                if self.revue.is_none() {
                    ui.label(t.duree);
                    ui.selectable_value(&mut s.duree, 0, t.permanent);
                    for sec in [2, 5, 10] {
                        ui.selectable_value(&mut s.duree, sec * 1000, format!("{sec} s"));
                    }
                }
            }
            ui.checkbox(&mut s.verrou, t.verrou);
        });
        if mode == Mode::Texte {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.texte);
                ui.add(
                    egui::TextEdit::singleline(&mut self.stylet.texte)
                        .id_salt("texte-du-direct")
                        .char_limit(180),
                );
                let texte = self.stylet.texte.trim().to_owned();
                if ui
                    .add_enabled(!texte.is_empty(), egui::Button::new(t.editer))
                    .clicked()
                    && let Some(s) = self.scene_mut()
                    && let Some(d) = s
                        .dessins
                        .iter_mut()
                        .rev()
                        .find(|d| matches!(d.objet, Annotation::Texte { .. }))
                    && let Annotation::Texte { texte: ancien, .. } = &mut d.objet
                {
                    *ancien = texte;
                    self.a_recalculer = true;
                }
            });
        }
    }

    fn geste(&mut self, ui: &mut egui::Ui, ms: u64) -> Resultat<()> {
        let Some(tex) = self.vue.as_ref() else {
            ui.spinner();
            return Ok(());
        };
        let Some(s) = self.scene() else { return Ok(()) };
        let [w, h] = taille(&s.base);
        let max = ui.ctx().input(|i| i.content_rect().height()) * 0.52;
        let place = Vec2::new(
            ui.available_width(),
            (ui.available_width() * h as f32 / w as f32).min(max),
        );
        let rep = montrer_image(ui, tex, place, Sense::click_and_drag());
        let r = rep.rect;
        let convertir = |p: Pos2| {
            let v = (r.clamp(p) - r.min) / r.size();
            Point::new(v.x * w as f32, v.y * h as f32)
        };
        let mode = self.stylet.mode;
        if mode == Mode::Main {
            return Ok(());
        }
        let (p, debut, appui, fin) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.press_origin(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
            )
        });
        if mode.effet() {
            if self.stylet.suivre
                && self.direct
                && !self.gel
                && self.fond.is_none()
                && self.cible.is_some()
            {
                return Ok(());
            }
            let point = p.filter(|_| rep.hovered()).map(convertir);
            if point != self.stylet.pointeur || appui != self.stylet.appuye {
                self.stylet.pointer(ms, point, appui);
                self.a_recalculer = true;
            }
            return Ok(());
        }
        let points = &mut self.stylet.points;
        if points.is_empty()
            && (rep.is_pointer_button_down_on() || rep.clicked() || (rep.hovered() && appui))
            && let Some(a) = debut.or(p)
            && r.contains(a)
        {
            points.push(convertir(a));
        }
        if points.is_empty() {
            return Ok(());
        }
        if let Some(p) = p
            && (appui || fin)
        {
            let q = convertir(p);
            if points.last() != Some(&q) {
                if points.len() > 1
                    && (!matches!(mode, Mode::Crayon | Mode::Surligneur) || points.len() >= 4096)
                {
                    points.pop();
                }
                points.push(q);
                self.a_recalculer = true;
            }
        }
        if mode == Mode::Masque
            && let Some(z) = self.stylet.masque()
        {
            let k = r.size() / Vec2::new(w as f32, h as f32);
            let d = Rect::from_min_size(
                r.min + Vec2::new(z.x as f32, z.y as f32) * k,
                Vec2::new(z.largeur as f32, z.hauteur as f32) * k,
            );
            ui.painter().rect_filled(d, 0., Color32::BLACK);
        }
        if fin {
            if mode == Mode::Masque {
                if let Some(z) = self.stylet.masque()
                    && self.prive.is_some()
                    && !self.direct
                {
                    self.masques.push(z);
                    self.occultation()?;
                }
                self.choisir(Mode::Main);
            } else {
                let permanent = self.revue.is_some();
                let mut stylet = std::mem::take(&mut self.stylet);
                let resultat = stylet.terminer(self.scene_mut().unwrap(), ms, permanent);
                stylet.points.clear();
                self.stylet = stylet;
                self.a_recalculer = true;
                resultat?;
            }
        } else if !appui {
            self.stylet.points.clear();
            self.a_recalculer = true;
        }
        Ok(())
    }
    fn depart(&mut self, ui: &mut egui::Ui) {
        let t = &tr().direct;
        ui.add_space(16.);
        ui.heading(t.source);
        ui.label(t.fenetre);
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            if bouton_principal(
                ui,
                Some(Icone::Fenetre),
                tr().instant.actualiser,
                true,
                None,
                None,
            )
            .clicked()
            {
                self.fenetres = Atelier::lister();
                self.message = Atelier::constat(&self.fenetres, ciblee::refus());
            }
            if ui.button(t.essai).clicked()
                && let Err(e) = self.simuler()
            {
                self.message = e;
            }
        });
        let mut choix = None;
        for f in &self.fenetres {
            if ui
                .selectable_label(false, format!("{} · {}", f.application, f.titre))
                .clicked()
            {
                choix = Some(f.clone());
            }
        }
        if let Some(f) = choix {
            if f.pid == 0 {
                if let Err(e) = self.simuler() {
                    self.message = e
                }
            } else {
                self.prendre_pour_source(&f, Atelier::lister());
            }
        }
        ui.add_space(12.);
        ui.label(t.conseil);
    }
    fn bouton_garder(&mut self, ui: &mut egui::Ui) {
        let t = &tr().direct;
        if self.revue.is_none()
            && bouton_principal(ui, None, t.garder, self.scene().is_some(), None, None).clicked()
            && let Err(e) = self.garder()
        {
            self.message = e
        }
    }
    fn conduite(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().direct;
        if self.revue.is_some() {
            return;
        }
        if self.direct {
            ui.horizontal_wrapped(|ui| {
                if bouton_principal(ui, None, t.attente, true, None, Some(t.stop)).clicked() {
                    self.suspendre()
                }
                if ui
                    .add_enabled(
                        self.fond.is_none(),
                        egui::Button::new(if self.gel { t.retour } else { t.figer })
                            .min_size(Vec2::new(153., 26.)),
                    )
                    .clicked()
                {
                    self.figer()
                }
                ui.separator();
                ui.label(t.tableau);
                for (fond, nom) in [
                    (None, t.source),
                    (Some(Fond::Blanc), t.blanc),
                    (Some(Fond::Noir), t.noir),
                    (Some(Fond::Grille), t.grille),
                ] {
                    if ui.selectable_label(self.fond == fond, nom).clicked()
                        && let Err(e) = self.tableau(fond)
                    {
                        self.message = e
                    }
                }
            });
        } else {
            ui.label(t.protege);
            ui.horizontal_wrapped(|ui| {
                if self.prive.is_some() {
                    if ui
                        .selectable_label(
                            self.stylet.mode == Mode::Masque,
                            format!("{} ({})", t.masque, self.masques.len()),
                        )
                        .clicked()
                    {
                        self.choisir(Mode::Masque);
                        self.verifie = false;
                    }
                    if ui
                        .add_enabled(!self.masques.is_empty(), egui::Button::new(t.retirer))
                        .clicked()
                    {
                        self.masques.pop();
                        if let Err(e) = self.occultation() {
                            self.perdre(e)
                        }
                    }
                } else if ui.button(t.modifier).clicked() {
                    self.apercu();
                }
                ui.checkbox(&mut self.verifie, t.confirmer);
                if bouton_principal(
                    ui,
                    Some(Icone::Ecran),
                    t.lancer,
                    self.verifie && self.prise.is_none(),
                    None,
                    None,
                )
                .clicked()
                {
                    self.montrer(c);
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            if self.exemple.is_some() {
                ui.label(t.simulation);
                if ui
                    .button(if self.echec { t.relancer } else { t.echec })
                    .clicked()
                {
                    self.echec = !self.echec;
                    self.actualiser_exemple();
                }
            } else if let Some(f) = &self.cible {
                ui.label(&f.application);
            }
            if ui
                .button(if self.fenetre_public {
                    t.fermer
                } else {
                    t.afficher
                })
                .clicked()
            {
                self.fenetre_public = !self.fenetre_public;
                if !self.fenetre_public {
                    self.suspendre()
                }
            }
            if ui.button(t.autre).clicked() {
                self.changer()
            }
        });
    }
    fn etapes(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().direct;
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} ({})", t.etapes, self.etapes.len()));
            if self.etapes.is_empty() {
                ui.weak(t.aucune);
                return;
            }
            if self.revue.is_some() && ui.button(t.ancien).clicked() {
                self.revue = None;
                self.transition();
            }
            for i in 0..self.etapes.len() {
                if ui
                    .selectable_label(self.revue == Some(i), (i + 1).to_string())
                    .on_hover_text(t.revoir)
                    .clicked()
                {
                    self.suspendre();
                    self.revue = Some(i);
                }
            }
        });
        if let Some(i) = self.revue {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.legende);
                ui.add(
                    egui::TextEdit::singleline(&mut self.etapes[i].legende)
                        .id_salt(("legende-du-direct", i)),
                );
                if ui.button(t.supprimer).clicked() {
                    self.etapes.remove(i);
                    self.revue = self.etapes.len().checked_sub(1).map(|j| j.min(i));
                    self.transition();
                }
            });
        }
        if !self.etapes.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.titre_guide);
                ui.add(egui::TextEdit::singleline(&mut self.titre).id_salt("titre-du-direct"));
                if ui
                    .add_enabled(!self.titre.trim().is_empty(), egui::Button::new(t.guide))
                    .clicked()
                {
                    self.message = self.guide(c).map_or_else(|e| e, |()| t.guide_ok.into());
                }
            });
        }
    }
    fn film(&mut self, ui: &mut egui::Ui, c: &Partage, ms: u64) -> Suite {
        let t = &tr().direct;
        let mut suite = Suite::Attendre;
        ui.horizontal_wrapped(|ui| {
            let e = &mut self.enregistrement;
            if e.debut.is_some() {
                ui.strong(format!(
                    "{} / {}",
                    (tr().instant.seconde)(e.fin),
                    (tr().instant.seconde)(DUREE)
                ));
                if ui.button(t.arreter).clicked() {
                    e.arreter(ms)
                }
            } else {
                let pret = e.film.nombre() > 0;
                if self.direct
                    && ui
                        .add_enabled(
                            self.montree.is_some(),
                            egui::Button::new(if pret { t.remplacer } else { t.enregistrer }),
                        )
                        .clicked()
                {
                    *e = Enregistrement {
                        debut: Some(ms),
                        ..Default::default()
                    };
                } else if pret {
                    ui.label(t.fini);
                    ui.label((tr().instant.seconde)(e.fin));
                    if ui.button(t.ouvrir).clicked()
                        && let Some(a) = e.ouvrir(c)
                    {
                        self.suspendre();
                        self.fenetre_public = false;
                        self.palette = false;
                        suite = Suite::Demo(a);
                    }
                }
            }
        });
        suite
    }
    fn contenu(&mut self, ui: &mut egui::Ui, c: &Partage, ms: u64) -> Suite {
        let t = &tr().direct;
        ui.visuals_mut().selection.stroke.color = crate::apparence::jetons().sur_accent;
        ui.add_space(6.);
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            ui.strong(if self.revue.is_some() {
                t.revoir
            } else if !self.direct {
                t.prive
            } else if self.public.is_none() {
                t.controle
            } else if self.fond.is_some() {
                t.tableau
            } else if self.gel {
                t.gele
            } else {
                t.direct
            });
            ui.weak(if crate::raccourci::direct_disponible() {
                t.raccourci
            } else {
                t.occupe
            });
            if self.scene().is_some()
                && ui
                    .button(if self.palette { t.ancrer } else { t.palette })
                    .clicked()
            {
                self.palette = !self.palette;
            }
            let libre = !self.question_posee();
            if (ui.add_enabled(libre, egui::Button::new(t.quitter))).clicked() {
                self.demander_la_fin();
            }
        });
        self.question(ui);
        ui.separator();
        if self.scene().is_none() {
            if self.prise.is_some() {
                ui.spinner();
            } else {
                self.depart(ui);
            }
        } else {
            self.conduite(ui, c);
            if self.scene().is_some() {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if !self.palette {
                        self.outils(ui);
                    }
                    self.bouton_garder(ui);
                });
                self.reglages(ui);
                ui.add_space(6.);
                if let Err(e) = self.geste(ui, ms) {
                    self.message = e;
                }
                ui.add_space(6.);
                ui.weak(t.aide);
            }
        }
        if !self.message.is_empty() {
            ui.strong(&self.message);
        }
        let suite = self.film(ui, c, ms);
        self.etapes(ui, c);
        if self.source.is_some() {
            ui.weak(t.conseil);
        }
        suite
    }
    pub(crate) fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> Suite {
        if !self.autorise(c) {
            self.suspendre();
            return Suite::Fermer;
        }
        let ctx = ui.ctx().clone();
        let ms = self.ms();
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.choisir(Mode::Main);
        }
        if let Err(e) = self.avancer(ms) {
            self.perdre(e)
        }
        let suite = egui::ScrollArea::vertical()
            .show(ui, |ui| self.contenu(ui, c, ms))
            .inner;
        if self.quitter {
            self.suspendre();
            return Suite::Fermer;
        }
        let palette = self.palette && self.scene().is_some();
        if palette {
            self.flottante(&ctx)
        }
        self.palette_montree = palette;
        if let Err(e) = self.rendre(&ctx, c, ms) {
            self.suspendre();
            self.message = e;
        }
        if self.fenetre_public {
            self.fenetre(&ctx, c)
        }
        if self.direct || self.prise.is_some() || self.scene().is_some() {
            ctx.request_repaint_after(Duration::from_millis(
                if self.direct || self.stylet.mode.effet() {
                    32
                } else {
                    100
                },
            ));
        }
        suite
    }
}
