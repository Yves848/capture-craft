use super::*;
fn deplacer(o: &mut Operation, dx: i64, dy: i64, taille: bool) {
    let source = matches!(o.action, Action::Effacer | Action::Aspect);
    let z = if source {
        &mut o.source
    } else {
        &mut o.destination
    };
    if taille {
        z.largeur = (i64::from(z.largeur) + dx).clamp(1, 1_000_000) as u32;
        z.hauteur = (i64::from(z.hauteur) + dy).clamp(1, 1_000_000) as u32;
    } else {
        z.x = (i64::from(z.x) + dx).clamp(0, 1_000_000) as u32;
        z.y = (i64::from(z.y) + dy).clamp(0, 1_000_000) as u32;
    }
    if source {
        o.destination = o.source
    }
    o.superposer = false;
}
pub(super) fn peindre(ui: &egui::Ui, tuiles: &Tuiles, cadre: Rect, k: f32) {
    let p = ui.painter().with_clip_rect(cadre.intersect(ui.clip_rect()));
    for (portion, tex) in tuiles {
        p.image(
            tex.id(),
            Rect::from_min_size(cadre.min + portion.min.to_vec2() * k, portion.size() * k),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::WHITE,
        );
    }
}
impl Atelier {
    fn clavier(&mut self, ui: &egui::Ui) {
        use egui::Key;
        if ui.ctx().egui_wants_keyboard_input() || self.vue != Vue::Proposee {
            return;
        }
        let mut e = self.etat().clone();
        let Some(i) = self.selection else { return };
        let Some(o) = e.operations.get_mut(i) else {
            return;
        };
        let (x, y, taille, dupliquer, supprimer) = ui.input(|s| {
            let pas = if s.modifiers.shift { 10 } else { 1 };
            let axe = |a, b| pas * (i64::from(s.key_pressed(a)) - i64::from(s.key_pressed(b)));
            (
                axe(Key::ArrowRight, Key::ArrowLeft),
                axe(Key::ArrowDown, Key::ArrowUp),
                s.modifiers.alt,
                s.modifiers.command && s.key_pressed(Key::D),
                s.key_pressed(Key::Delete) || s.key_pressed(Key::Backspace),
            )
        });
        if supprimer {
            // C'est le composant qui s'en va, d'où qu'il soit arrivé : retirer la seule
            // retouche le ramènerait à son départ. La croix de la liste fait cela.
            if o.active
                && matches!(
                    o.action,
                    Action::Deplacer | Action::Libelle | Action::Aspect
                )
            {
                let mut gomme = Operation::nouvelle(Action::Effacer, o.source);
                // Le fond d'une apparence est la nouvelle couleur, pas ce qu'il y a dessous.
                gomme.fond = o.fond.filter(|_| o.action != Action::Aspect);
                *o = gomme
            } else {
                e.operations.remove(i);
            }
            // Une touche tenue s'arrête là.
            self.selection = None;
        } else if dupliquer {
            let mut copie = o.clone();
            copie.action = Action::Dupliquer;
            self.poser_a_cote(&e, &mut copie);
            self.selection = Some(e.operations.len());
            e.operations.push(copie)
        } else if x != 0 || y != 0 {
            deplacer(o, x, y, taille)
        }
        self.modifier(e);
    }
    /// Pose une copie à la première place libre ; sans place, un peu décalée, et signalée.
    pub(super) fn poser_a_cote(&self, e: &EtatPrive, copie: &mut Operation) {
        match self.scene.place_libre(e, copie) {
            Some(place) => {
                copie.destination = place;
                copie.superposer = false
            }
            None => deplacer(copie, 12, 12, false),
        }
    }
    pub(super) fn dessiner(&mut self, ui: &mut egui::Ui, place: Vec2) {
        self.clavier(ui);
        let scene = if self.vue == Vue::Nouvelle {
            self.nouvelle.as_ref().unwrap_or(&self.scene)
        } else {
            &self.scene
        };
        let z = scene.zone();
        if self.toile.tuiles.is_empty() {
            let image = match self.vue {
                Vue::Observee | Vue::Nouvelle => scene.rendre(&EtatPrive::default(), true),
                Vue::Proposee => scene.apercu(self.etat()).map(|(image, fautives)| {
                    self.fautives = fautives;
                    image
                }),
            };
            self.refus = image.as_ref().err().copied();
            self.refus = self.refus.or(self.fautives.first().map(|f| f.1));
            let Ok(image) = image.or_else(|_| scene.rendre(&EtatPrive::default(), true)) else {
                return;
            };
            self.toile.tuiles = partage::charger(ui.ctx(), &image);
        }
        let taille = Vec2::new(z.largeur as f32, z.hauteur as f32);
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
            .id_salt("retouche-toile")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let cadre = Rect::from_center_size(r.center(), taille * k);
                peindre(ui, &self.toile.tuiles, cadre, k);
                if self.vue != Vue::Proposee {
                    return;
                }
                let p = ui.painter().with_clip_rect(cadre.intersect(ui.clip_rect()));
                let vue = |a: RectPx| {
                    Rect::from_min_size(
                        cadre.min + Vec2::new(a.x as f32 - z.x as f32, a.y as f32 - z.y as f32) * k,
                        Vec2::new(a.largeur as f32, a.hauteur as f32) * k,
                    )
                };
                let accent = Color32::from_rgb(35, 149, 255);
                let ambre = Color32::from_rgb(255, 169, 61);
                let souris = rep
                    .interact_pointer_pos()
                    .or_else(|| rep.hover_pos())
                    .filter(|p| cadre.contains(*p));
                let hit = |pos: Pos2| {
                    self.etat()
                        .operations
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, o)| o.active && vue(o.destination).expand(4.).contains(pos))
                        .map(|(i, _)| i)
                };
                let survol = souris.and_then(hit);
                let candidat = souris
                    .and_then(|pos| {
                        let mut it = self
                            .candidats
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| vue(c.zone).contains(pos));
                        if ui.input(|i| i.modifiers.alt) {
                            it.next_back()
                        } else {
                            it.next()
                        }
                    })
                    .map(|(i, _)| i);
                if let Some(r) = self.repere {
                    p.rect_stroke(vue(r), 2., Stroke::new(2., accent), StrokeKind::Outside);
                }
                for (i, c) in self.candidats.iter().enumerate() {
                    p.rect_stroke(
                        vue(c.zone),
                        2.,
                        Stroke::new(
                            if Some(i) == candidat { 2. } else { 0.6 },
                            if Some(i) == candidat {
                                ambre
                            } else {
                                ambre.gamma_multiply(0.44)
                            },
                        ),
                        StrokeKind::Inside,
                    );
                }
                for (i, o) in self
                    .etat()
                    .operations
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.active)
                {
                    let fautive = self.fautives.iter().any(|f| f.0 == i);
                    if fautive || Some(i) == self.selection || Some(i) == survol {
                        let a = vue(o.source);
                        let b = vue(o.destination);
                        if a != b {
                            p.rect_stroke(a, 2., Stroke::new(1.5, ambre), StrokeKind::Outside);
                            p.line_segment([a.center(), b.center()], Stroke::new(1., ambre));
                        }
                        p.rect_stroke(
                            b,
                            2.,
                            Stroke::new(2., if fautive { ambre } else { accent }),
                            StrokeKind::Outside,
                        );
                        p.rect_filled(Rect::from_center_size(b.max, Vec2::splat(9.)), 1., accent);
                    }
                }
                if rep.clicked() {
                    if let Some(i) = survol {
                        self.selection = Some(i)
                    } else if let Some(i) = candidat {
                        self.prendre(i)
                    } else {
                        self.selection = None
                    }
                    return;
                }
                if rep.drag_started()
                    && let Some(a) = ui
                        .input(|i| i.pointer.press_origin())
                        .filter(|p| cadre.contains(*p))
                {
                    let choix = hit(a);
                    let taille = choix.is_some_and(|i| {
                        vue(self.etat().operations[i].destination).max.distance(a) < 10.
                    });
                    self.toile.debut = Some((a, choix, taille));
                }
                if let Some((a, choix, taille)) = self.toile.debut
                    && let Some(b) = rep.interact_pointer_pos()
                {
                    let b = cadre.clamp(b);
                    let d = (b - a) / k;
                    let finalise = rep.drag_stopped();
                    if let Some(i) = choix {
                        let mut e = self.etat().clone();
                        let Some(o) = e.operations.get_mut(i) else {
                            return;
                        };
                        deplacer(o, d.x.round() as i64, d.y.round() as i64, taille);
                        let cible = vue(o.destination);
                        let conflit = self.scene.gene(&e, i).is_some();
                        p.rect_filled(
                            cible,
                            3.,
                            if conflit { ambre } else { accent }.gamma_multiply(0.3),
                        );
                        p.rect_stroke(
                            cible,
                            2.,
                            Stroke::new(2., if conflit { ambre } else { accent }),
                            StrokeKind::Outside,
                        );
                        if finalise {
                            self.selection = Some(i);
                            self.modifier(e)
                        }
                    } else {
                        let rect = Rect::from_two_pos(a, b);
                        p.rect_stroke(rect, 1., Stroke::new(1.5, accent), StrokeKind::Outside);
                        if finalise {
                            let deb = (rect.min - cadre.min) / k;
                            let fin = (rect.max - cadre.min) / k;
                            let x = deb.x.floor() as u32;
                            let y = deb.y.floor() as u32;
                            let r = RectPx {
                                x: z.x + x,
                                y: z.y + y,
                                largeur: (fin.x.ceil() as u32).min(z.largeur).saturating_sub(x),
                                hauteur: (fin.y.ceil() as u32).min(z.hauteur).saturating_sub(y),
                            };
                            self.ajouter(r, None);
                        }
                    }
                }
                if rep.drag_stopped() {
                    self.toile.debut = None
                }
            });
    }
}
