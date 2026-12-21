use super::*;
pub(super) fn normaliser(z: RectPx, f: &Format) -> RectPx {
    let relatif =
        |v: u32, l: u32| ((u64::from(v) * 10_000 + u64::from(l / 2)) / u64::from(l)) as u32;
    RectPx {
        x: relatif(z.x, f.largeur),
        y: relatif(z.y, f.hauteur),
        largeur: relatif(z.largeur, f.largeur).max(1),
        hauteur: relatif(z.hauteur, f.hauteur).max(1),
    }
}
impl Atelier {
    pub(super) fn selectionner(&mut self, id: Id, plus: bool) {
        let s = &self.projet.actuel;
        let liste = || s.pages[self.page].blocs.iter().chain(&s.communs);
        let groupe = liste().find(|b| b.id == id).and_then(|b| b.groupe);
        let retirer = plus && self.selection.contains(&id);
        if !plus {
            self.selection.clear()
        }
        for b in liste().filter(|b| b.id == id || groupe.is_some() && b.groupe == groupe) {
            if retirer {
                self.selection.remove(&b.id);
            } else {
                self.selection.insert(b.id);
            }
        }
        self.panneau = Panneau::Element;
    }
    fn positions(&self) -> Vec<(Id, RectPx, bool)> {
        let s = &self.projet.actuel;
        let k = self.cle();
        let correctifs = s.variante(&k);
        s.places(&k)
            .unwrap_or_default()
            .into_iter()
            .map(|(b, z)| {
                let verrou = correctifs
                    .is_some_and(|v| v.corrections.iter().any(|r| r.id == b.id && r.verrou));
                (b.id, z, b.verrou || verrou)
            })
            .collect()
    }
    pub(super) fn placer(&mut self, changements: &[(Id, RectPx)]) {
        let k = self.cle();
        let places = self.positions();
        let s = &mut self.projet.actuel;
        if self.local {
            for &(id, z) in changements {
                s.corriger(&k, id).cadre = Some(z);
            }
        } else {
            let f = &mut s.formats[self.format];
            f.disposition = None;
            let p = &mut s.pages[self.page];
            p.disposition = Disposition::Libre;
            for b in p.blocs.iter_mut().chain(&mut s.communs) {
                if let Some((_, z)) = changements.iter().find(|(i, _)| *i == b.id) {
                    b.cadre = normaliser(*z, f);
                } else if let Some((_, z, _)) = places.iter().find(|(i, _, _)| *i == b.id) {
                    b.cadre = normaliser(*z, f);
                }
            }
        }
    }
    pub(super) fn ensemble(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let sel = &self.selection;
        let s = &mut self.projet.actuel;
        let groupe = s
            .pages
            .iter()
            .flat_map(|p| &p.blocs)
            .chain(&s.communs)
            .filter_map(|b| b.groupe)
            .max()
            .unwrap_or_default()
            .saturating_add(1);
        ui.horizontal_wrapped(|ui| {
            let grouper = ui.button(t.grouper).clicked();
            let degrouper = ui.button(t.degrouper).clicked();
            let verrou = ui.button(t.verrouiller).clicked();
            let cible = !s.pages[self.page]
                .blocs
                .iter()
                .chain(&s.communs)
                .filter(|b| sel.contains(&b.id))
                .all(|b| b.verrou);
            for b in s.pages[self.page]
                .blocs
                .iter_mut()
                .chain(&mut s.communs)
                .filter(|b| sel.contains(&b.id))
            {
                if grouper || degrouper {
                    b.groupe = grouper.then_some(groupe)
                }
                if verrou {
                    b.verrou = cible
                }
            }
        });
        let mut places: Vec<_> = self
            .positions()
            .into_iter()
            .filter(|(i, _, _)| sel.contains(i))
            .collect();
        if places.is_empty() || places.iter().any(|e| e.2) {
            return;
        }
        places.sort_by_key(|e| e.1.x);
        let x = places[0].1.x;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.aligner).clicked() {
                self.placer(
                    &places
                        .iter()
                        .map(|&(i, z, _)| (i, RectPx { x, ..z }))
                        .collect::<Vec<_>>(),
                )
            }
            if bouton(ui, t.distribuer, places.len() > 2) {
                let fin = places.last().unwrap().1;
                let largeur = places.iter().map(|e| e.1.largeur).sum::<u32>();
                let ecart =
                    (fin.x + fin.largeur - x).saturating_sub(largeur) / (places.len() as u32 - 1);
                let mut gauche = x;
                self.placer(
                    &places
                        .iter()
                        .map(|&(i, z, _)| {
                            let v = RectPx { x: gauche, ..z };
                            gauche += z.largeur + ecart;
                            (i, v)
                        })
                        .collect::<Vec<_>>(),
                );
            }
        });
    }
    fn deplacer(&mut self, d: Vec2, taille: bool, aimant: bool) {
        if d == Vec2::ZERO {
            return;
        }
        let places = self.positions();
        let f = &self.projet.actuel.formats[self.format];
        if places
            .iter()
            .any(|(i, _, v)| *v && self.selection.contains(i))
        {
            return;
        }
        let mut changements = vec![];
        let deplacer =
            |x: u32, delta: f32, max: u32| (x as f32 + delta).round().clamp(0., max as f32) as u32;
        for &(i, mut z, _) in places.iter().filter(|(i, _, _)| self.selection.contains(i)) {
            if taille {
                z.largeur = deplacer(z.largeur, d.x, f.largeur.saturating_sub(z.x)).max(1);
                z.hauteur = deplacer(z.hauteur, d.y, f.hauteur.saturating_sub(z.y)).max(1);
            } else {
                z.x = deplacer(z.x, d.x, f.largeur.saturating_sub(z.largeur));
                z.y = deplacer(z.y, d.y, f.hauteur.saturating_sub(z.hauteur));
                if aimant {
                    for (_, r, _) in places
                        .iter()
                        .filter(|(i, _, _)| !self.selection.contains(i))
                    {
                        if z.x.abs_diff(r.x) < 5 {
                            z.x = r.x;
                        }
                        if z.y.abs_diff(r.y) < 5 {
                            z.y = r.y;
                        }
                    }
                    if z.x.abs_diff(f.largeur.saturating_sub(z.largeur) / 2) < 5 {
                        z.x = f.largeur.saturating_sub(z.largeur) / 2
                    }
                    if z.y.abs_diff(f.hauteur.saturating_sub(z.hauteur) / 2) < 5 {
                        z.y = f.hauteur.saturating_sub(z.hauteur) / 2
                    }
                }
            }
            changements.push((i, z));
        }
        if !changements.is_empty() {
            self.placer(&changements);
        }
    }
    pub(super) fn dessiner(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let f = &self.projet.actuel.formats[self.format];
        let taille = Vec2::new(f.largeur as f32, f.hauteur as f32);
        let k = if self.taille_reelle {
            1. / ui.ctx().pixels_per_point()
        } else {
            ((place.x - 26.) / taille.x)
                .min((place.y - 26.) / taille.y)
                .max(0.001)
                * self.zoom
        };
        ui.painter().rect_filled(
            Rect::from_min_size(ui.cursor().min, place),
            6.,
            apparence::jetons().toile,
        );
        let zones = self.positions();
        let mut mouvement = None;
        egui::ScrollArea::both()
            .id_salt("studio-toile")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let cadre = Rect::from_center_size(r.center(), taille * k);
                let peintre = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                let Some(v) = &self.apercu else { return };
                let tuiles = self.essai.as_ref().map_or(&v.tuiles, |q| &q.tuiles);
                for (p, tex) in tuiles {
                    peintre.image(
                        tex.id(),
                        Rect::from_min_size(cadre.min + p.min.to_vec2() * k, p.size() * k),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                }
                let zone = |s: RectPx| {
                    Rect::from_min_size(
                        cadre.min + Vec2::new(s.x as f32, s.y as f32) * k,
                        Vec2::new(s.largeur as f32, s.hauteur as f32) * k,
                    )
                };
                if self.guide && self.essai.is_none() {
                    for &(id, z, verrou) in &zones {
                        let b = zone(z);
                        let active = self.selection.contains(&id);
                        let alerte = v.alertes.iter().any(|(i, _)| *i == id);
                        if !active && !alerte {
                            continue;
                        }
                        let teinte = if alerte {
                            Color32::from_rgb(233, 124, 23)
                        } else {
                            Color32::from_rgb(30, 129, 243)
                        };
                        peintre.rect_stroke(b, 2., Stroke::new(1.5, teinte), StrokeKind::Outside);
                        if active && !verrou {
                            peintre.rect_filled(
                                Rect::from_center_size(b.max, Vec2::splat(9.)),
                                1.,
                                teinte,
                            );
                        }
                        if self.liens {
                            let s = &self.projet.actuel;
                            if let Some(Nature::Detail(parent)) = s.pages[self.page]
                                .blocs
                                .iter()
                                .chain(&s.communs)
                                .find(|b| b.id == id)
                                .map(|b| b.nature)
                                && let Some((_, z, _)) = zones.iter().find(|q| q.0 == parent)
                            {
                                peintre.line_segment(
                                    [b.center(), zone(*z).center()],
                                    Stroke::new(1.5, teinte),
                                );
                            }
                        }
                    }
                }
                if self.essai.is_some() {
                    return;
                }
                let origine = ui
                    .input(|s| s.pointer.press_origin())
                    .or_else(|| rep.interact_pointer_pos());
                let hit = origine.and_then(|p| {
                    zones
                        .iter()
                        .rev()
                        .find(|(_, z, _)| zone(*z).expand(4.).contains(p))
                });
                if (rep.clicked() || rep.drag_started())
                    && let Some(&(id, _, _)) = hit
                {
                    if rep.clicked() || !self.selection.contains(&id) {
                        self.selectionner(id, ui.input(|s| s.modifiers.shift));
                    }
                } else if rep.clicked() {
                    self.selection.clear();
                }
                if rep.drag_started() {
                    self.deplacement = origine;
                }
                if rep.dragged()
                    && let (Some(a), Some(b)) = (self.deplacement, rep.interact_pointer_pos())
                {
                    let delta = ((b - a) / k).round();
                    let taille = hit.is_some_and(|(_, z, _)| {
                        origine.is_some_and(|p| p.distance(zone(*z).max) < 13.)
                    });
                    mouvement =
                        Some((delta, taille, self.aimant && !ui.input(|s| s.modifiers.alt)));
                    self.deplacement = Some(a + delta * k);
                }
                if rep.drag_stopped() {
                    self.deplacement = None
                }
            });
        if !ui.ctx().egui_wants_keyboard_input() {
            use egui::Key;
            let (delta, taille) = ui.input(|s| {
                let axe = |p, n| (i32::from(s.key_pressed(p)) - i32::from(s.key_pressed(n))) as f32;
                (
                    Vec2::new(
                        axe(Key::ArrowRight, Key::ArrowLeft),
                        axe(Key::ArrowDown, Key::ArrowUp),
                    ) * if s.modifiers.shift { 10. } else { 1. },
                    s.modifiers.alt,
                )
            });
            if delta != Vec2::ZERO {
                mouvement = Some((delta, taille, false));
            }
        }
        if let Some((d, t, a)) = mouvement {
            self.deplacer(d, t, a);
        }
    }
}
