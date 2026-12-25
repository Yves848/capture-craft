use super::*;
fn pixels(z: RectPx) -> Rect {
    Rect::from_min_size(
        Pos2::new(z.x as f32, z.y as f32),
        Vec2::new(z.largeur as f32, z.hauteur as f32),
    )
}
impl Apercu {
    fn peindre(&self, ui: &egui::Ui, cadre: Rect, origine: Pos2, k: f32) {
        let peintre = ui.painter_at(cadre);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.));
        for (portion, texture) in &self.tuiles {
            let r = Rect::from_min_size(origine + portion.min.to_vec2() * k, portion.size() * k);
            if cadre.intersects(r) {
                peintre.image(texture.id(), r, uv, egui::Color32::WHITE);
            }
        }
    }
}
impl Atelier {
    pub(super) fn detail(&self, ui: &mut egui::Ui) {
        let Some(a) = self.apercu.as_ref().filter(|a| a.index == self.actif) else {
            return;
        };
        let Some(z) = self.cellule().and_then(|c| c.zone) else {
            return;
        };
        let r = pixels(z);
        let (cadre, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 68.), Sense::hover());
        let k = ((cadre.width() - 16.) / r.width())
            .min(52. / r.height())
            .clamp(0.01, 5.);
        let origine = cadre.center() - r.center().to_vec2() * k;
        ui.painter()
            .rect_filled(cadre, 6., apparence::jetons().toile);
        a.peindre(ui, cadre.shrink(2.), origine, k);
        ui.painter().rect_stroke(
            Rect::from_center_size(cadre.center(), r.size() * k).expand(2.),
            3.,
            Stroke::new(1.5, apparence::jetons().choisi),
            StrokeKind::Inside,
        );
    }
    pub(super) fn selection(&self) -> String {
        let Some(page) = &self.fiches[self.actif].page else {
            return String::new();
        };
        if let Some((a, b)) = self.passage {
            return page.passage(a, b);
        }
        if let Some(z) = self.zone {
            return page.choisir(z).texte();
        }
        String::new()
    }
    pub(super) fn image(&mut self, ui: &mut egui::Ui, h: f32) {
        let t = &tr().extraction;
        let j = apparence::jetons();
        let (fond, rep) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), h.max(92.)),
            Sense::click_and_drag(),
        );
        let p = ui.painter_at(fond);
        p.rect_filled(fond, 8., j.toile);
        let Some(a) = self.apercu.as_ref().filter(|a| a.index == self.actif) else {
            let msg = if self.fiches[self.actif].erreur.is_some() {
                t.erreur
            } else {
                t.lecture
            };
            p.text(
                fond.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::default(),
                j.texte_second,
            );
            return;
        };
        let taille = pixels(a.zone).size();
        let k = ((fond.width() - 20.) / taille.x)
            .min((fond.height() - 20.) / taille.y)
            .max(0.001);
        let rect = Rect::from_center_size(fond.center(), taille * k);
        a.peindre(ui, rect, rect.min, k);
        let vers = |z: RectPx| {
            let r = pixels(z);
            Rect::from_min_size(rect.min + r.min.to_vec2() * k, r.size() * k)
        };
        let Some(page) = &self.fiches[self.actif].page else {
            return;
        };
        let point = |v: Pos2| ((rect.clamp(v) - rect.min) / k).to_pos2();
        let mot = |pt: Pos2| {
            page.mots
                .iter()
                .flatten()
                .position(|m| pixels(m.zone).expand(2. / k).contains(pt))
        };
        if rep.drag_started() || rep.clicked() {
            self.debut = ui
                .input(|i| i.pointer.press_origin())
                .or(rep.interact_pointer_pos())
                .filter(|v| rect.contains(*v))
                .map(point);
            self.passage = None;
            self.zone = None;
        }
        if (rep.dragged() || rep.clicked() || rep.drag_stopped())
            && let (Some(debut), Some(pos)) = (self.debut, rep.interact_pointer_pos())
        {
            let fin = point(pos);
            if !self.rectangle
                && let Some(i) = mot(debut)
            {
                let n = mot(fin)
                    .or_else(|| {
                        page.mots
                            .iter()
                            .flatten()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| {
                                pixels(a.zone)
                                    .distance_sq_to_pos(fin)
                                    .total_cmp(&pixels(b.zone).distance_sq_to_pos(fin))
                            })
                            .map(|(i, _)| i)
                    })
                    .unwrap_or(i);
                self.passage = Some((i, n));
                self.zone = page
                    .mots
                    .iter()
                    .flatten()
                    .skip(i.min(n))
                    .take(i.abs_diff(n) + 1)
                    .map(|m| m.zone)
                    .reduce(union);
            } else {
                let r = Rect::from_two_pos(debut, fin);
                if r.width() > 1. && r.height() > 1. {
                    self.zone = Some(RectPx {
                        x: r.min.x as u32,
                        y: r.min.y as u32,
                        largeur: r.width() as u32,
                        hauteur: r.height() as u32,
                    });
                }
            }
        }
        let survol = rep.hover_pos().filter(|v| rect.contains(*v)).map(point);
        if survol.is_some() {
            ui.ctx().set_cursor_icon(if self.rectangle {
                egui::CursorIcon::Crosshair
            } else {
                egui::CursorIcon::Text
            });
        }
        if self.passage.is_some() || survol.is_some() {
            for (i, m) in page.mots.iter().flatten().enumerate() {
                let r = vers(m.zone);
                if self
                    .passage
                    .is_some_and(|(a, b)| (a.min(b)..=a.max(b)).contains(&i))
                {
                    p.rect_filled(r.expand(1.), 2., j.choisi.gamma_multiply(0.35));
                    p.rect_stroke(
                        r.expand(1.),
                        2.,
                        Stroke::new(1., j.choisi),
                        StrokeKind::Outside,
                    );
                } else if survol.is_some_and(|q| pixels(m.zone).contains(q)) {
                    p.line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        Stroke::new(1.5, j.choisi),
                    );
                }
            }
        }
        let cible = if self.edition {
            self.modele
                .champs
                .get(self.champ)
                .and_then(|c| c.cible(a.zone))
        } else {
            self.cellule().and_then(|c| c.zone)
        };
        if self.passage.is_none()
            && let Some(z) = self.zone.or(cible)
        {
            p.rect_stroke(
                vers(z).expand(2.),
                3.,
                Stroke::new(2., j.choisi),
                StrokeKind::Outside,
            );
        }
    }
    /// Les passages gardés, dans leur ordre : ce que donne **Copier les extraits**.
    pub(super) fn reunis(&self) -> String {
        let textes: Vec<_> = self.extraits.iter().map(|x| x.texte.as_str()).collect();
        textes.join("\n")
    }
    pub(super) fn extraits(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().extraction;
        let s = self.selection();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!s.is_empty(), egui::Button::new(t.copier))
                .clicked()
            {
                self.avis = self
                    .verifier(c, &[self.actif])
                    .and_then(|_| crate::plateforme::copier_texte(ui.ctx(), &s))
                    .map_or_else(|e| e, |_| t.copie.into());
            }
            if ui
                .add_enabled(!s.is_empty(), egui::Button::new(t.extraire_zone))
                .clicked()
                && let Some(zone) = self.zone
            {
                self.extraits.push(Extrait {
                    source: self.actif,
                    zone,
                    texte: s.clone(),
                });
            }
            if self.zone.is_some() && ui.button(t.tout).clicked() {
                self.passage = None;
                self.zone = None;
            }
        });
        if !s.is_empty() {
            ui.add(egui::Label::new(s).truncate().selectable(false));
        }
        if !self.extraits.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{} · {}", t.extraits, self.extraits.len()));
                if ui.button(t.reunir).clicked() {
                    let ids: Vec<_> = self.extraits.iter().map(|x| x.source).collect();
                    let s = self.reunis();
                    self.avis = self
                        .verifier(c, &ids)
                        .and_then(|_| crate::plateforme::copier_texte(ui.ctx(), &s))
                        .map_or_else(|e| e, |_| t.copie.into());
                }
            });
            egui::ScrollArea::vertical()
                .id_salt("extraits")
                .max_height(90.)
                .show(ui, |ui| {
                    for i in 0..self.extraits.len() {
                        let mut enlever = false;
                        ui.horizontal(|ui| {
                            let e = &self.extraits[i];
                            if ui
                                .selectable_label(false, format!("{} {}", t.source, e.source + 1))
                                .clicked()
                            {
                                let (n, z) = (e.source, e.zone);
                                self.choisir(n);
                                self.zone = Some(z);
                                self.passage = None;
                            }
                            if ui.add_enabled(i > 0, egui::Button::new(t.monter)).clicked() {
                                self.extraits.swap(i, i - 1)
                            }
                            if ui
                                .add_enabled(
                                    i + 1 < self.extraits.len(),
                                    egui::Button::new(t.descendre),
                                )
                                .clicked()
                            {
                                self.extraits.swap(i, i + 1)
                            }
                            enlever = ui.button(t.retirer).clicked();
                            ui.add(
                                egui::Label::new(&self.extraits[i].texte)
                                    .truncate()
                                    .selectable(false),
                            );
                        });
                        if enlever {
                            self.extraits.remove(i);
                            break;
                        }
                    }
                });
        }
    }
}
