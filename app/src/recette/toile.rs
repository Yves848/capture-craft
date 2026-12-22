use super::*;
impl Atelier {
    pub(super) fn coordonnees(&mut self, ui: &mut egui::Ui) {
        let t = &tr().recette;
        let r = &mut self.selection;
        let z = entier(&self.a.image);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut r.x)
                    .prefix("x ")
                    .range(0..=z.largeur - 1),
            );
            ui.add(
                egui::DragValue::new(&mut r.y)
                    .prefix("y ")
                    .range(0..=z.hauteur - 1),
            );
            ui.add(
                egui::DragValue::new(&mut r.largeur)
                    .prefix("↔ ")
                    .range(1..=z.largeur - r.x),
            );
            ui.add(
                egui::DragValue::new(&mut r.hauteur)
                    .prefix("↕ ")
                    .range(1..=z.hauteur - r.y),
            );
            r.largeur = r.largeur.clamp(1, z.largeur - r.x);
            r.hauteur = r.hauteur.clamp(1, z.hauteur - r.y);
            if ui.small_button(t.tout).clicked() {
                *r = z
            }
        });
    }
    pub(super) fn toile(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let brut = self.vue == Image::Observation && self.revue.is_none();
        let dim = if brut {
            self.b
                .as_ref()
                .map(|b| entier(&b.image))
                .unwrap_or(entier(&self.a.image))
        } else {
            entier(&self.a.image)
        };
        if self.tuiles[0].is_empty() {
            let charger = |i: &ImageRvba| partage::charger(ui.ctx(), i);
            self.tuiles[0] = match (&self.revue, self.vue) {
                (Some(r), Image::Preuve) => charger(&annoter(r)),
                (Some(r), Image::Observation) => charger(&r.observation),
                (Some(r), Image::Superposition) => {
                    self.tuiles[1] = charger(&r.observation);
                    charger(&r.reference)
                }
                (None, Image::Observation) if let Some(b) = &self.b => charger(&b.image),
                _ => charger(&proteger(&self.a.image, &self.plan.zones)),
            }
        }
        let j = apparence::jetons();
        let taille = Vec2::new(dim.largeur as f32, dim.hauteur as f32);
        let k = ((place.x - 24.) / taille.x)
            .min((place.y - 24.) / taille.y)
            .max(0.001)
            * self.zoom;
        ui.painter()
            .rect_filled(Rect::from_min_size(ui.cursor().min, place), 8., j.toile);
        egui::ScrollArea::both()
            .id_salt("recette-toile")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let cadre = Rect::from_center_size(r.center(), taille * k);
                let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                for (index, tuiles) in self.tuiles.iter().enumerate() {
                    for (portion, texture) in tuiles {
                        p.image(
                            texture.id(),
                            Rect::from_min_size(
                                cadre.min + portion.min.to_vec2() * k,
                                portion.size() * k,
                            ),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                            Color32::WHITE.gamma_multiply(if index == 0 {
                                1.
                            } else {
                                self.opacite
                            }),
                        );
                    }
                }
                if brut || self.vue == Image::Preuve {
                    return;
                }
                let point = |[x, y]: Point| cadre.min + Vec2::new(x as f32, y as f32) * k;
                let pixel = |q: Pos2| {
                    let v = (q - cadre.min) / k;
                    [
                        (v.x as u32).min(dim.largeur - 1),
                        (v.y as u32).min(dim.hauteur - 1),
                    ]
                };
                let tracer = |r: RectPx, c: Color32, w: f32| {
                    let z = Rect::from_min_size(
                        point([r.x, r.y]),
                        Vec2::new(r.largeur as f32, r.hauteur as f32) * k,
                    );
                    p.rect_stroke(z, 0., Stroke::new(w, c), StrokeKind::Inside);
                };
                if self.page == Page::Calage {
                    if let Some(n) = self.pose
                        && rep.clicked()
                        && let Some(q) = rep.interact_pointer_pos().filter(|v| cadre.contains(*v))
                    {
                        self.points[n] = Some(pixel(q));
                        self.pose = self.points.iter().position(Option::is_none);
                        self.plan.calage =
                            Calage::Reperes(self.points.map(|p| p.unwrap_or_default()));
                    }
                    for (nom, q) in ["A", "B"].into_iter().zip(self.points) {
                        if let Some(q) = q {
                            let pos = point(q);
                            p.circle_filled(pos, 10., j.choisi);
                            p.text(
                                pos,
                                egui::Align2::CENTER_CENTER,
                                nom,
                                egui::FontId::proportional(13.),
                                j.sur_accent,
                            );
                        }
                    }
                }
                if matches!(self.page, Page::Zones | Page::Epingles) && self.vue == Image::Reference
                {
                    if rep.drag_started() {
                        self.depart = ui
                            .input(|s| s.pointer.press_origin())
                            .filter(|q| cadre.contains(*q))
                            .map(pixel)
                    }
                    if let Some([a, b]) = self.depart
                        && let Some(q) = rep.interact_pointer_pos()
                    {
                        let [x, y] = pixel(q);
                        self.selection = RectPx {
                            x: a.min(x),
                            y: b.min(y),
                            largeur: x.abs_diff(a) + 1,
                            hauteur: y.abs_diff(b) + 1,
                        };
                    }
                    if rep.drag_stopped() {
                        self.depart = None
                    }
                    tracer(self.selection, j.accent, 2.);
                }
                for z in &self.plan.zones {
                    tracer(z.cadre, j.texte_second, 1.);
                }
                if let Some(r) = &self.revue
                    && self.page == Page::Resultats
                    && let Some(m) = r.bilan.mesures.get(self.choix)
                {
                    tracer(m.zone.cadre, j.accent, 2.);
                    if let Some(obs) = m.observe {
                        tracer(obs, j.erreur, 1.);
                    }
                }
            });
    }
}
