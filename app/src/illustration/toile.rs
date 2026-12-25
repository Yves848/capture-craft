use super::*;

fn coordonnees(a: Point, b: Point, z: RectPx) -> Option<RectPx> {
    let x = (a.x.min(b.x).floor() as u32).max(z.x);
    let y = (a.y.min(b.y).floor() as u32).max(z.y);
    let droite = (a.x.max(b.x).ceil() as u32).min(z.x + z.largeur);
    let bas = (a.y.max(b.y).ceil() as u32).min(z.y + z.hauteur);
    if droite <= x + 1 || bas <= y + 1 {
        return None;
    }
    Some(RectPx {
        x,
        y,
        largeur: droite - x,
        hauteur: bas - y,
    })
}

impl Atelier {
    fn deplacer(&mut self, dx: i64, dy: i64, taille: bool) {
        let (l, h) = (
            self.prise.document.origine.largeur,
            self.prise.document.origine.hauteur,
        );
        self.modifier(|i, ids| {
            if taille {
                for o in &mut i.objets {
                    if ids.contains(&o.id) {
                        let z = &mut o.cadre;
                        z.largeur = (i64::from(z.largeur) + dx).clamp(1, i64::from(l - z.x)) as u32;
                        z.hauteur = (i64::from(z.hauteur) + dy).clamp(1, i64::from(h - z.y)) as u32;
                    }
                }
            } else {
                i.ajuster(ids, dx, dy, l, h)
            }
        });
    }
    pub(super) fn dessiner(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let z = self.prise.document.zone_gardee();
        let taille = Vec2::new(z.largeur as f32, z.hauteur as f32);
        if self.vue.tuiles.is_empty() {
            let mut d = self.document();
            d.cadre = None;
            match self.vue_choisie {
                Affichage::Originale => d.illustration = None,
                Affichage::Commune => d.illustration = self.commune.clone(),
                Affichage::Variante => {}
            }
            let Ok(image) = self
                .prise
                .origine()
                .and_then(|o| o.aplatir(&d).map_err(|e| e.to_string()))
            else {
                ui.colored_label(apparence::jetons().erreur, tr().illustration.indisponible);
                return;
            };
            self.vue.tuiles = partage::charger(ui.ctx(), &image);
        }
        let k = ((place.x - 12.) / taille.x)
            .min((place.y - 12.) / taille.y)
            .max(0.001)
            * self.zoom;
        ui.painter().rect_filled(
            Rect::from_min_size(ui.cursor().min, place),
            6.,
            apparence::jetons().toile,
        );
        egui::ScrollArea::both()
            .id_salt("toile-de-simplification")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let cadre = Rect::from_center_size(r.center(), taille * k);
                let p = ui.painter().with_clip_rect(cadre.intersect(ui.clip_rect()));
                for (portion, tex) in &self.vue.tuiles {
                    p.image(
                        tex.id(),
                        Rect::from_min_size(
                            cadre.min + portion.min.to_vec2() * k,
                            portion.size() * k,
                        ),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                }
                if self.vue_choisie != Affichage::Variante {
                    return;
                }
                let point = |a: Pos2| {
                    let v = (cadre.clamp(a) - cadre.min) / k;
                    Point::new(v.x + z.x as f32, v.y + z.y as f32)
                };
                let vue = |zone: RectPx| {
                    Rect::from_min_size(
                        cadre.min
                            + Vec2::new(zone.x as f32 - z.x as f32, zone.y as f32 - z.y as f32) * k,
                        Vec2::new(zone.largeur as f32, zone.hauteur as f32) * k,
                    )
                };
                let accent = Color32::from_rgb(39, 142, 250);
                let ambre = Color32::from_rgb(218, 142, 35);
                for o in &self.suggestions {
                    let b = vue(o.cadre);
                    p.rect_filled(b, 3., ambre.gamma_multiply(0.23));
                    p.rect_stroke(b, 3., Stroke::new(1.5, ambre), StrokeKind::Inside);
                }
                for o in &self.courant.objets {
                    let b = vue(o.cadre);
                    if self.selection.contains(&o.id) {
                        p.rect_stroke(b, 1., Stroke::new(2., accent), StrokeKind::Outside);
                        p.rect_filled(Rect::from_center_size(b.max, Vec2::splat(9.)), 1., accent);
                    } else if o.a_revoir {
                        p.rect_stroke(b, 2., Stroke::new(2., ambre), StrokeKind::Inside);
                    }
                }
                if rep.clicked() || rep.drag_started() {
                    let pos = ui
                        .input(|i| i.pointer.press_origin())
                        .or_else(|| rep.interact_pointer_pos());
                    if let Some(pos) = pos.filter(|p| cadre.contains(*p)) {
                        let a = point(pos);
                        let mut redimensionner = false;
                        if self.outil.is_none() {
                            let ajoute = ui.input(|i| i.modifiers.shift);
                            let touche = self.courant.objets.iter().rev().find(|o| {
                                self.selection.contains(&o.id)
                                    && vue(o.cadre).max.distance(pos) <= 9.
                            });
                            redimensionner = touche.is_some();
                            let objet = touche.or_else(|| {
                                self.courant
                                    .objets
                                    .iter()
                                    .rev()
                                    .find(|o| illustration::dans(o.cadre, a))
                            });
                            if let Some(o) = objet {
                                if !ajoute && !self.selection.contains(&o.id) {
                                    self.selection.clear();
                                }
                                if !self.selection.contains(&o.id) {
                                    self.selection.push(o.id);
                                } else if ajoute && rep.clicked() {
                                    self.selection.retain(|id| *id != o.id);
                                }
                            } else if !ajoute {
                                self.selection.clear();
                            }
                        }
                        self.vue.debut = Some((a, redimensionner));
                    }
                }
                if let Some((a, taille)) = self.vue.debut
                    && let Some(b) = rep.interact_pointer_pos().map(point)
                {
                    let (dx, dy) = ((b.x - a.x).round() as i64, (b.y - a.y).round() as i64);
                    if rep.dragged() {
                        if self.outil.is_some() || self.selection.is_empty() {
                            if let Some(r) = coordonnees(a, b, z) {
                                p.rect_stroke(
                                    vue(r),
                                    2.,
                                    Stroke::new(2., accent),
                                    StrokeKind::Inside,
                                );
                            }
                        } else {
                            for o in self
                                .courant
                                .objets
                                .iter()
                                .filter(|o| self.selection.contains(&o.id))
                            {
                                let mut b = vue(o.cadre);
                                let delta = Vec2::new(dx as f32, dy as f32) * k;
                                if taille {
                                    b.max += delta
                                } else {
                                    b = b.translate(delta)
                                }
                                p.rect_stroke(
                                    b,
                                    1.,
                                    Stroke::new(2., Color32::WHITE),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                    }
                    if rep.drag_stopped() {
                        if let Some(forme) = self.outil {
                            if let Some(zone) = coordonnees(a, b, z) {
                                let id = self.courant.prochain_id();
                                let o = Objet::nouveau(id, zone, forme, self.encre);
                                self.modifier(|i, _| i.objets.push(o));
                                self.selection.clear();
                            }
                        } else if self.selection.is_empty() {
                            if let Some(zone) = coordonnees(a, b, z) {
                                self.selection = self
                                    .courant
                                    .objets
                                    .iter()
                                    .filter(|o| illustration::touche(o.cadre, zone))
                                    .map(|o| o.id)
                                    .collect();
                            }
                        } else {
                            self.deplacer(dx, dy, taille);
                        }
                    }
                }
                if rep.clicked() || rep.drag_stopped() {
                    self.vue.debut = None;
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn le_geste_revient_en_pixels_de_la_capture_rognee() {
        let z = RectPx {
            x: 100,
            y: 50,
            largeur: 320,
            hauteur: 240,
        };
        assert_eq!(
            coordonnees(Point::new(208.6, 180.2), Point::new(90., 40.), z),
            Some(RectPx {
                x: 100,
                y: 50,
                largeur: 109,
                hauteur: 131
            })
        );
    }
}
