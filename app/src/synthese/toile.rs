use super::*;
fn zone(r: Rect, b: Bande, k: f32) -> Rect {
    let (a, z) = (b.debut as f32 * k, b.fin as f32 * k);
    match b.axe {
        Axe::Lignes => {
            Rect::from_min_max(r.min + Vec2::new(0., a), Pos2::new(r.right(), r.top() + z))
        }
        Axe::Colonnes => Rect::from_min_max(
            r.min + Vec2::new(a, 0.),
            Pos2::new(r.left() + z, r.bottom()),
        ),
    }
}
pub(super) fn proche(plan: &Plan, axe: Axe, px: u32, k: f32) -> Option<(usize, bool)> {
    plan.bandes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.axe == axe)
        .flat_map(|(i, b)| {
            [
                (b.debut.abs_diff(px), i, true),
                (b.fin.abs_diff(px), i, false),
            ]
        })
        .min()
        .filter(|(d, _, _)| *d as f32 * k <= 6.)
        .map(|(_, i, debut)| (i, debut))
}
impl Atelier {
    fn deplacer(&mut self, ui: &egui::Ui, r: Rect, k: f32, rep: &egui::Response) {
        let s = &self.serie.prise.source;
        let axe = self.vue.axe;
        let n = axe.taille(s.zone());
        let convertir = |p: Pos2| {
            let v = (p - r.min) / k;
            ((if axe == Axe::Lignes { v.y } else { v.x }).round() as u32).min(n)
        };
        let ajuster = |q| {
            if self.vue.accroche && !ui.input(|s| s.modifiers.alt) {
                self.vue
                    .analyse
                    .ajuster(axe, q, ((7. / k) as u32).clamp(2, 20))
            } else {
                q
            }
        };
        if let Some(p) = rep.hover_pos()
            && r.contains(p)
        {
            ui.ctx().set_cursor_icon(
                if proche(&self.serie.projet.etat.extrait().plan, axe, convertir(p), k).is_some() {
                    if axe == Axe::Lignes {
                        egui::CursorIcon::ResizeVertical
                    } else {
                        egui::CursorIcon::ResizeHorizontal
                    }
                } else {
                    egui::CursorIcon::Crosshair
                },
            );
        }
        if rep.drag_started()
            && let Some(p) = ui.input(|s| s.pointer.press_origin())
            && r.contains(p)
        {
            let q = convertir(p);
            let avant = self.serie.projet.etat.clone();
            let geste = proche(&avant.extrait().plan, axe, q, k)
                .map_or_else(|| Geste::Tracer(ajuster(q)), |(i, d)| Geste::Bord(i, d));
            self.vue.glissement = Some(Glissement { geste, avant });
        }
        if rep.dragged()
            && let Some(p) = rep.interact_pointer_pos()
            && let Some(g) = &self.vue.glissement
        {
            let q = ajuster(convertir(p));
            let plan = &mut self.serie.projet.etat.courant().plan;
            plan.bandes.clone_from(&g.avant.extrait().plan.bandes);
            match g.geste {
                Geste::Tracer(a) if a != q => plan.bandes.push(Bande {
                    axe,
                    debut: a.min(q),
                    fin: a.max(q),
                }),
                Geste::Bord(i, d) => {
                    if let Some(b) = plan.bandes.get_mut(i) {
                        if d {
                            b.debut = q.min(b.fin - 1)
                        } else {
                            b.fin = q.max(b.debut + 1)
                        }
                    }
                }
                _ => {}
            }
        }
        if rep.drag_stopped()
            && let Some(g) = self.vue.glissement.take()
        {
            self.modifier(g.avant)
        }
    }
    pub(super) fn toile(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let t = &tr().synthese;
        let j = apparence::jetons();
        let plan = self.serie.projet.etat.extrait().plan.clone();
        let s = &self.serie.prise.source;
        let bilan = self.serie.prise.bilan(&plan);
        let b = match &bilan {
            Ok(b) => Some(b),
            Err(e) => {
                ui.label(erreur(*e));
                None
            }
        };
        let mut taille = Vec2::new(s.image.largeur() as f32, s.image.hauteur() as f32);
        if self.vue.apercu {
            if let Some(b) = b {
                taille = Vec2::new(b.largeur as f32, b.hauteur as f32)
            }
            if self.vue.rendu.as_ref().is_none_or(|(p, _)| p != &plan) {
                match self.serie.prise.rendre(&plan) {
                    Ok(i) => self.vue.rendu = Some((plan.clone(), partage::charger(ui.ctx(), &i))),
                    Err(e) => {
                        ui.centered_and_justified(|ui| ui.label(erreur(e)));
                        return;
                    }
                }
            }
        } else if self
            .vue
            .tuiles
            .as_ref()
            .is_none_or(|(sans, _)| *sans != plan.sans_loupes)
        {
            self.vue.tuiles = Some((
                plan.sans_loupes,
                partage::charger(ui.ctx(), self.serie.prise.image(&plan)),
            ));
        }
        let k = if self.vue.zoom == 0. {
            ((place.x - 24.) / taille.x)
                .min((place.y - 24.) / taille.y)
                .clamp(0.0001, 2.)
        } else {
            self.vue.zoom
        };
        let dimensions = place.max(taille * k + Vec2::splat(22.));
        egui::ScrollArea::both()
            .id_salt(("toile", self.vue.apercu))
            .max_width(place.x)
            .max_height(place.y)
            .show(ui, |ui| {
                let (fond, rep) = ui.allocate_exact_size(dimensions, Sense::click_and_drag());
                let ppp = ui.ctx().pixels_per_point();
                let r = crate::composants::au_milieu(fond, taille * k, ppp);
                let peintre = ui.painter_at(fond);
                peintre.rect_filled(fond, 6., j.toile);
                let tuiles = if self.vue.apercu {
                    &self.vue.rendu.as_ref().unwrap().1
                } else {
                    &self.vue.tuiles.as_ref().unwrap().1
                };
                for (portion, texture) in tuiles {
                    let cible =
                        Rect::from_min_size(r.min + portion.min.to_vec2() * k, portion.size() * k);
                    if ui.is_rect_visible(cible) {
                        peintre.image(
                            texture.id(),
                            cible,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                            Color32::WHITE,
                        );
                    }
                }
                if self.vue.apercu {
                    return;
                }
                if let Some(b) = b {
                    for &c in &b.coupes {
                        let z = zone(r, c, k);
                        peintre.rect_filled(
                            z,
                            0.,
                            Color32::from_rgba_unmultiplied(164, 39, 48, 90),
                        );
                        let mut x = z.left() - z.height();
                        let p = peintre.with_clip_rect(z.intersect(peintre.clip_rect()));
                        while x < z.right() {
                            p.line_segment(
                                [Pos2::new(x, z.bottom()), Pos2::new(x + z.height(), z.top())],
                                Stroke::new(1., Color32::from_white_alpha(78)),
                            );
                            x += 12.;
                        }
                    }
                }
                for b in &plan.protections {
                    let z = zone(r, *b, k);
                    peintre.rect_filled(z, 0., Color32::from_rgba_unmultiplied(17, 158, 113, 48));
                    peintre.rect_stroke(
                        z,
                        0.,
                        Stroke::new(1.5, Color32::from_rgb(6, 140, 96)),
                        StrokeKind::Inside,
                    );
                }
                for &b in &plan.bandes {
                    let z = zone(r, b, k);
                    let couleur = if plan.garder {
                        Color32::from_rgb(12, 134, 94)
                    } else {
                        Color32::from_rgb(204, 66, 54)
                    };
                    peintre.rect_stroke(z, 0., Stroke::new(1.5, couleur), StrokeKind::Inside);
                    if b.axe != self.vue.axe {
                        continue;
                    }
                    let (points, taille) = if b.axe == Axe::Lignes {
                        ([z.center_top(), z.center_bottom()], Vec2::new(27., 7.))
                    } else {
                        ([z.left_center(), z.right_center()], Vec2::new(7., 27.))
                    };
                    for p in points {
                        let poignee = Rect::from_center_size(p, taille);
                        peintre.rect_filled(poignee, 4., couleur);
                        peintre.rect_stroke(
                            poignee,
                            4.,
                            Stroke::new(1., Color32::WHITE),
                            StrokeKind::Inside,
                        );
                    }
                }
                if let Some(g) = &self.vue.glissement
                    && let Some(p) = rep.interact_pointer_pos()
                {
                    let i = match g.geste {
                        Geste::Bord(i, _) => i,
                        Geste::Tracer(_) => plan.bandes.len().saturating_sub(1),
                    };
                    if let Some(b) = plan.bandes.get(i) {
                        let texte = format!("{}–{} · {} px", b.debut, b.fin, b.fin - b.debut);
                        let pos = p + Vec2::new(15., -28.);
                        let galley = peintre.layout_no_wrap(
                            texte,
                            egui::FontId::monospace(13.),
                            Color32::WHITE,
                        );
                        peintre.rect_filled(
                            Rect::from_min_size(pos, galley.size()).expand(5.),
                            4.,
                            Color32::BLACK,
                        );
                        peintre.galley(pos, galley, Color32::WHITE);
                    }
                }
                self.deplacer(ui, r, k, &rep);
                if plan.bandes.is_empty() {
                    rep.on_hover_text(t.tracer);
                }
            });
    }
}
