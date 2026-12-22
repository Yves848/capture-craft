use super::*;
const BLEU: Color32 = Color32::from_rgb(28, 139, 255);
const OR: Color32 = Color32::from_rgb(255, 176, 54);
const SOMBRE: Color32 = Color32::from_rgb(15, 35, 59);
impl Inspecteur {
    fn deplacer(&mut self, mut q: Position, aimant: bool, rayon: u32) {
        self.guides = [false; 2];
        self.ambigu = false;
        if aimant {
            for axe in 0..2 {
                let b = self.vue.photo.guides(q, axe, rayon);
                if let Some(&v) = b.first() {
                    if b.get(1)
                        .is_some_and(|x| x.abs_diff(q[axe]) == v.abs_diff(q[axe]))
                    {
                        self.ambigu = true;
                        continue;
                    }
                    q[axe] = v;
                    self.guides[axe] = true;
                }
            }
        }
        *match self.point {
            0 => &mut self.selection.a,
            1 => &mut self.selection.b,
            _ => &mut self.selection.c,
        } = q;
    }
    fn clavier(&mut self, ui: &egui::Ui) {
        use egui::Key;
        if ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        let [dx, dy] = ui.input(|s| {
            let pas = if s.modifiers.shift { 10 } else { 1 };
            let v = |p, n| pas * (i64::from(s.key_pressed(p)) - i64::from(s.key_pressed(n)));
            [
                v(Key::ArrowRight, Key::ArrowLeft),
                v(Key::ArrowDown, Key::ArrowUp),
            ]
        });
        if dx == 0 && dy == 0 {
            return;
        }
        let z = self.vue.photo.zone();
        let [x, y] = [self.selection.a, self.selection.b, self.selection.c][self.point];
        let axe = |x: u32, a, b, d: i64| ((i64::from(x) + d) as u32).clamp(a, b);
        let x = if i64::from(x) + dx < 0 {
            z.x
        } else {
            axe(x, z.x, z.x + z.largeur, dx)
        };
        let y = if i64::from(y) + dy < 0 {
            z.y
        } else {
            axe(y, z.y, z.y + z.hauteur, dy)
        };
        self.deplacer([x, y], false, 0);
    }
    pub(super) fn dessiner(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let pipette = matches!(self.onglet, Onglet::Couleurs | Onglet::Contraste);
        if !pipette {
            self.clavier(ui);
        }
        if self.tuiles.is_empty() {
            let image = self.vue.photo.image();
            self.tuiles = if self.vision == Vision::Original {
                partage::charger(ui.ctx(), image)
            } else {
                partage::charger(ui.ctx(), &self.vision.image(image))
            };
        }
        let z = self.vue.photo.zone();
        let taille = Vec2::new(z.largeur as f32, z.hauteur as f32);
        let k = ((place.x - 22.) / taille.x)
            .min((place.y - 22.) / taille.y)
            .max(0.001)
            * self.zoom;
        ui.painter().rect_filled(
            Rect::from_min_size(ui.cursor().min, place),
            6.,
            apparence::jetons().toile,
        );
        egui::ScrollArea::both()
            .id_salt("toile-inspecteur")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let cadre = Rect::from_center_size(r.center(), taille * k);
                let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                for (portion, tex) in &self.tuiles {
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
                let pos = |[x, y]: Position| {
                    cadre.min + Vec2::new(x as f32 - z.x as f32, y as f32 - z.y as f32) * k
                };
                let vue = |s: RectPx| {
                    Rect::from_min_size(
                        pos([s.x, s.y]),
                        Vec2::new(s.largeur as f32, s.hauteur as f32) * k,
                    )
                };
                let pixel = |q: Pos2| {
                    let v = (q - cadre.min) / k;
                    [
                        z.x + (v.x as u32).min(z.largeur - 1),
                        z.y + (v.y as u32).min(z.hauteur - 1),
                    ]
                };
                let souris = rep.interact_pointer_pos().filter(|q| cadre.contains(*q));
                let aimant = self.accroche && !pipette && !ui.input(|s| s.modifiers.alt);
                let rayon = (5. / k).round().clamp(1., 10.) as u32;
                if rep.drag_started()
                    && let Some(o) = ui
                        .input(|s| s.pointer.press_origin())
                        .filter(|q| cadre.contains(*q))
                {
                    let n = if self.selection.axe == Axe::Angle {
                        3
                    } else {
                        2
                    };
                    let point = [self.selection.a, self.selection.b, self.selection.c]
                        .into_iter()
                        .take(n)
                        .position(|q| pos(q).distance(o) < 10.);
                    self.ajuster = point.is_some() && !pipette;
                    if self.ajuster {
                        self.point = point.unwrap_or(1);
                    } else {
                        self.point = 0;
                        self.deplacer(pixel(o), aimant, rayon);
                        self.point = 1;
                    }
                }
                if let Some(q) = souris {
                    if rep.dragged() || rep.drag_stopped() {
                        self.deplacer(pixel(q), aimant, rayon);
                        if rep.drag_stopped() && pipette {
                            self.prelever(self.zone());
                        }
                    } else if rep.clicked() {
                        let [x, y] = pixel(q);
                        if pipette {
                            let n = self.taille;
                            let gauche = x.saturating_sub(n / 2);
                            let haut = y.saturating_sub(n / 2);
                            let z = RectPx {
                                x: gauche,
                                y: haut,
                                largeur: x.saturating_add(n - n / 2) - gauche,
                                hauteur: y.saturating_add(n - n / 2) - haut,
                            };
                            self.prelever(z);
                        } else if self.onglet == Onglet::Composants
                            && let Some(s) = self
                                .suggestions
                                .iter()
                                .filter(|s| vue(**s).contains(q))
                                .min_by_key(|s| u64::from(s.largeur) * u64::from(s.hauteur))
                                .copied()
                        {
                            self.choisir(s)
                        } else {
                            self.deplacer([x, y], aimant, rayon);
                        }
                    }
                }
                let etiquette = |q: Pos2, texte: &str, fond: Color32| {
                    let police = egui::FontId::proportional(13.);
                    let galley = p.layout_no_wrap(texte.to_owned(), police, Color32::WHITE);
                    let taille = galley.size() + Vec2::new(12., 6.);
                    let b = Rect::from_center_size(q, taille);
                    p.rect_filled(b, 4., fond);
                    p.galley(b.min + Vec2::new(6., 3.), galley, Color32::WHITE);
                };
                if pipette {
                    for (i, e) in self.echantillons.iter().enumerate() {
                        if let Some(e) = e {
                            let b = vue(e.zone).expand(1.);
                            p.rect_stroke(
                                b,
                                1.,
                                Stroke::new(2., if i == 0 { BLEU } else { OR }),
                                StrokeKind::Outside,
                            );
                            etiquette(b.left_top() - Vec2::new(0., 15.), ["A", "B"][i], SOMBRE);
                            if i == 1 && self.onglet == Onglet::Contraste {
                                for q in self.points_fond() {
                                    p.circle_stroke(pos(q), 4., Stroke::new(2., OR));
                                }
                            }
                        }
                    }
                    if let Some(q) = rep.hover_pos().filter(|q| cadre.contains(*q))
                        && let Some(c) = self.vue.photo.pixel(pixel(q))
                    {
                        p.circle_stroke(q, 7., Stroke::new(3., SOMBRE));
                        p.circle_stroke(q, 6., Stroke::new(1., Color32::WHITE));
                        etiquette(q + Vec2::new(0., 24.), &c.to_string(), SOMBRE);
                    }
                    if rep.dragged() {
                        p.rect_stroke(
                            vue(self.zone()),
                            1.,
                            Stroke::new(1.5, BLEU),
                            StrokeKind::Inside,
                        );
                    }
                    return;
                }
                if self.onglet == Onglet::Composants {
                    for s in &self.suggestions {
                        p.rect_stroke(vue(*s), 1., Stroke::new(1., BLEU), StrokeKind::Outside);
                    }
                    for (i, g) in self.groupe.iter().enumerate().filter(|(_, g)| !g.exclu) {
                        p.rect_stroke(vue(g.cadre), 1., Stroke::new(1.5, OR), StrokeKind::Inside);
                        etiquette(vue(g.cadre).right_top(), &(i + 1).to_string(), SOMBRE);
                    }
                    let q = pos(self.repere);
                    p.vline(q.x, cadre.y_range(), Stroke::new(1., OR));
                    p.hline(cadre.x_range(), q.y, Stroke::new(1., OR));
                }
                if self.depart.is_none() {
                    for (i, c) in self.cotes.iter().enumerate() {
                        if self.active != Some(i) {
                            for (a, b) in c.lignes() {
                                p.line_segment([pos(a), pos(b)], Stroke::new(1.5, OR));
                            }
                        }
                    }
                }
                let c = &self.selection;
                let lignes = c.lignes();
                for &(a, b) in &lignes {
                    p.line_segment([pos(a), pos(b)], Stroke::new(4., Color32::WHITE));
                    p.line_segment([pos(a), pos(b)], Stroke::new(2., BLEU));
                }
                let q = pos([c.a, c.b, c.c][self.point]);
                if self.guides[0] {
                    p.vline(q.x, cadre.y_range(), Stroke::new(1., BLEU));
                }
                if self.guides[1] {
                    p.hline(cadre.x_range(), q.y, Stroke::new(1., BLEU));
                }
                for (i, u) in [c.a, c.b, c.c]
                    .into_iter()
                    .enumerate()
                    .take(if c.axe == Axe::Angle { 3 } else { 2 })
                {
                    p.circle_filled(pos(u), 6., Color32::WHITE);
                    p.circle_filled(pos(u), 4.5, if i == self.point { OR } else { BLEU });
                    etiquette(pos(u) + Vec2::new(0., 18.), ["A", "B", "C"][i], SOMBRE);
                }
                let milieu = pos(lignes[0].0).lerp(pos(lignes[0].1), 0.5);
                etiquette(milieu - Vec2::new(0., 20.), &c.texte(), SOMBRE);
            });
    }
}
