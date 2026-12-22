use super::*;
pub(super) fn position_numero(r: Rect, origine: Pos2, point: bool) -> Pos2 {
    if r.width() <= 28. || r.height() <= 28. {
        return r.center();
    }
    let mut pos = origine;
    if point {
        pos.y += if origine.y < r.center().y { 30. } else { -30. };
    }
    pos.clamp(r.min + Vec2::splat(13.), r.max - Vec2::splat(13.))
}

fn tracer(ui: &egui::Ui, r: Rect, k: f32, [x, y, w, h]: Zone, n: usize, actif: bool) {
    let origine = r.min + Vec2::new(x as f32, y as f32) * k;
    let zone = Rect::from_min_size(origine, Vec2::new(w as f32, h as f32) * k);
    let couleur = if actif {
        crate::apparence::jetons().accent
    } else {
        Color32::DARK_GRAY
    };
    let p = ui.painter();
    if w > 1 || h > 1 {
        p.rect_stroke(
            zone,
            2.,
            Stroke::new(4., Color32::WHITE),
            StrokeKind::Middle,
        );
        p.rect_stroke(zone, 2., Stroke::new(2., couleur), StrokeKind::Middle);
    }
    let point = w == 1 && h == 1;
    let pos = position_numero(r, origine, point);
    if point {
        p.line_segment([origine, pos], Stroke::new(4., Color32::WHITE));
        p.line_segment([origine, pos], Stroke::new(2., couleur));
    }
    p.circle_filled(pos, 12., Color32::WHITE);
    p.circle_filled(pos, 10., couleur);
    p.text(
        pos,
        egui::Align2::CENTER_CENTER,
        n.to_string(),
        egui::FontId::proportional(11.),
        Color32::WHITE,
    );
}
pub(super) fn pixels(image: &Image, r: Rect, a: Pos2, b: Pos2) -> Zone {
    let local = |p: Pos2| {
        (
            ((p.x - r.left()) / r.width() * image.largeur as f32) as u32,
            ((p.y - r.top()) / r.height() * image.hauteur as f32) as u32,
        )
    };
    let (x, y) = local(a.clamp(r.min, r.max));
    let (u, v) = local(b.clamp(r.min, r.max));
    let (x, u) = (x.min(image.largeur - 1), u.min(image.largeur - 1));
    let (y, v) = (y.min(image.hauteur - 1), v.min(image.hauteur - 1));
    [x.min(u), y.min(v), x.abs_diff(u) + 1, y.abs_diff(v) + 1]
}
impl Interface {
    pub(super) fn planche(&mut self, ui: &mut egui::Ui, d: &Dossier, h: f32) {
        let t = &tr().relecture;
        let v = &d.vues[self.vue];
        let fil = self
            .tableau
            .index
            .filter(|_| self.onglet == Onglet::Retours)
            .map(|i| &d.fils[i]);
        let mut versions = vec![v.images.len()];
        if let Some(f) = fil
            && f.version < v.images.len()
        {
            versions.insert(0, f.version)
        }
        let double = versions.len() > 1;
        let disponible = Vec2::new((ui.available_width() - 18.).max(60.), (h - 50.).max(80.));
        egui::ScrollArea::both()
            .id_salt((
                "vues-relecture",
                self.vue,
                self.tableau.index,
                self.zoom,
                double,
            ))
            .max_height(h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (col, &numero) in versions.iter().enumerate() {
                    let actuelle = numero == v.images.len();
                    let image = &v.images[numero - 1];
                    let cle = (self.vue, numero);
                    if self.textures[col].as_ref().is_none_or(|(id, _)| *id != cle) {
                        match image.pixels() {
                            Ok(i) => {
                                self.textures[col] = Some((cle, texture(ui.ctx(), "relecture", &i)))
                            }
                            Err(e) => {
                                ui.label(erreur(e));
                                return;
                            }
                        }
                    }
                    let Some((_, tex)) = &self.textures[col] else {
                        return;
                    };
                    ui.strong(format!(
                        "{} · V{} · {}",
                        if actuelle { t.apres } else { t.avant },
                        numero,
                        v.nom
                    ));
                    let dim = Vec2::new(image.largeur as f32, image.hauteur as f32);
                    let taille = if double {
                        (disponible.y - 30.).max(70.) / 2.
                    } else {
                        disponible.y
                    };
                    let k = if self.zoom {
                        1.
                    } else {
                        (disponible.x / dim.x).min(taille / dim.y).min(1.5)
                    };
                    let (r, rep) = ui
                        .horizontal(|ui| {
                            ui.add_space(((disponible.x - dim.x * k) * 0.5).max(0.));
                            ui.allocate_exact_size(dim * k, Sense::click_and_drag())
                        })
                        .inner;
                    ui.painter().image(
                        tex.id(),
                        r,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                    if let Some(f) = fil {
                        let recherche = &mut self.tableau.recherche;
                        let index = self.tableau.index.unwrap_or(0);
                        if !actuelle || !double {
                            if let Some(z) = f.initial.zone {
                                tracer(ui, r, k, z, index + 1, true)
                            }
                        } else if f.initial.zone.is_some() {
                            if rep.drag_started() {
                                recherche.debut = ui.input(|e| e.pointer.press_origin())
                            }
                            if (rep.clicked() || rep.dragged() || rep.drag_stopped())
                                && let Some(p) = rep.interact_pointer_pos()
                            {
                                let a = if rep.clicked() {
                                    p
                                } else {
                                    recherche.debut.unwrap_or(p)
                                };
                                recherche.choisie = Some(pixels(image, r, a, p));
                                if rep.drag_stopped() {
                                    recherche.debut = None
                                }
                            }
                            // Une seule cible à la fois, même si plusieurs suggestions
                            // se recouvrent. La première reste grise jusqu'au choix.
                            if recherche.choisie.is_none()
                                && !f.pret(v)
                                && let Some(&premiere) = recherche.resultats.first()
                            {
                                tracer(ui, r, k, premiere, 1, false);
                            }
                            if let Some(z) = recherche
                                .choisie
                                .or_else(|| f.pret(v).then(|| f.cible().1).flatten())
                            {
                                let n = recherche
                                    .resultats
                                    .iter()
                                    .position(|&a| a == z)
                                    .unwrap_or(index);
                                tracer(ui, r, k, z, n + 1, true)
                            }
                        }
                    }
                    ui.add_space(8.);
                }
            });
    }
}
