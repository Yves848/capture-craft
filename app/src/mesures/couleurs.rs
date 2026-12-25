use super::*;
fn couleur(c: Couleur) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.v, c.b, c.a)
}
fn choisir(ui: &mut egui::Ui, c: &mut Couleur) -> bool {
    let mut rgba = [c.r, c.v, c.b, c.a];
    let change = ui.color_edit_button_srgba_unmultiplied(&mut rgba).changed();
    if change {
        let [r, v, b, a] = rgba;
        *c = Couleur { r, v, b, a }
    }
    change
}
impl Inspecteur {
    pub(super) fn points_fond(&self) -> Vec<Position> {
        if self.styles[1] {
            return vec![];
        }
        let Some(e) = &self.echantillons[1] else {
            return vec![];
        };
        let z = e.zone;
        let mut points = vec![];
        for i in [0, 1, 2] {
            for j in [0, 1, 2] {
                let q = [z.x + (z.largeur - 1) * i / 2, z.y + (z.hauteur - 1) * j / 2];
                if self.vue.photo.pixel(q).is_some() && !points.contains(&q) {
                    points.push(q)
                }
            }
        }
        points
    }
    pub(super) fn prelever(&mut self, z: RectPx) {
        let Some(e) = self.vue.photo.prelever(z) else {
            self.message = Some(tr().mesures.partiel);
            return;
        };
        self.message = None;
        self.couleurs[self.cible] = e.moyenne;
        self.styles[self.cible] = false;
        self.gradient = self.vue.photo.degrade(z).map(|g| (z, g));
        self.echantillons[self.cible] = Some(e);
        if self.onglet == Onglet::Contraste {
            self.cible = 1 - self.cible
        }
    }
    fn paire(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        ui.horizontal_wrapped(|ui| {
            ui.label(t.methode);
            ui.add(
                egui::DragValue::new(&mut self.taille)
                    .range(1..=201)
                    .suffix(" px"),
            );
            if ui.button(t.permuter).clicked() {
                self.couleurs.swap(0, 1);
                self.echantillons.swap(0, 1);
                self.styles.swap(0, 1);
                self.cible = 1 - self.cible;
            }
        });
        ui.columns(2, |colonnes| {
            for (i, ui) in colonnes.iter_mut().enumerate() {
                ui.selectable_value(&mut self.cible, i, [t.encre, t.fond][i]);
                ui.horizontal_wrapped(|ui| {
                    if choisir(ui, &mut self.couleurs[i]) {
                        self.styles[i] = true;
                    }
                    let texte = self.couleurs[i].to_string();
                    if ui.small_button(&texte).clicked() {
                        ui.ctx().copy_text(texte);
                    }
                });
                if !self.styles[i]
                    && let Some(e) = &self.echantillons[i]
                {
                    let z = e.zone;
                    ui.weak(format!("({},{}) · {} × {}", z.x, z.y, z.largeur, z.hauteur));
                    ui.weak(format!("{} px", e.n));
                } else {
                    ui.weak(t.style);
                }
            }
        });
    }
    fn retenir(&mut self, couleur: Couleur) {
        let n = (1..)
            .find(|n| !self.palette.iter().any(|c| c.nom == format!("c{n}")))
            .unwrap();
        self.palette.push(Nuance {
            nom: format!("c{n}"),
            couleur,
        });
    }
    pub(super) fn pipette(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        self.paire(ui);
        ui.weak(t.pipette);
        let c = self.couleurs[self.cible];
        for n in notations(c) {
            if ui.small_button(&n).on_hover_text(t.copier).clicked() {
                ui.ctx().copy_text(n);
            }
        }
        if ui.button(t.ajouter).clicked() {
            self.retenir(c)
        }
        if let Some(e) = &self.echantillons[self.cible] {
            ui.strong(t.palette_locale);
            let palette = e.palette.clone();
            ui.horizontal_wrapped(|ui| {
                for x in palette {
                    if ui
                        .add(egui::Button::new("  ").fill(couleur(x)))
                        .on_hover_text(x.to_string())
                        .clicked()
                    {
                        self.retenir(x)
                    }
                }
            });
        }
        if let Some((observee, g)) = &mut self.gradient {
            ui.separator();
            ui.strong(t.degrade);
            if g.erreur > 24 {
                ui.label(t.complexe);
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(t.direction);
                choisir(ui, &mut g.de);
                ui.add(
                    egui::DragValue::new(&mut g.angle)
                        .range(0.0..=360.0)
                        .suffix("°")
                        .decimales(),
                );
                choisir(ui, &mut g.a);
            });
            let (r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.), Sense::hover());
            let pas = r.size() / Vec2::new(72., 12.);
            let z = Some(*observee);
            for j in 0..12 {
                for i in 0..72 {
                    let x = (i % 36) as f64 / 35.;
                    let y = j as f64 / 11.;
                    let c = if i < 36 {
                        z.and_then(|z| {
                            self.vue.photo.pixel([
                                z.x + ((z.largeur - 1) as f64 * x) as u32,
                                z.y + ((z.hauteur - 1) as f64 * y) as u32,
                            ])
                        })
                    } else {
                        Some(g.point(x, y))
                    };
                    if let Some(c) = c {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                r.min + pas * Vec2::new(i as f32, j as f32),
                                pas + Vec2::splat(0.6),
                            ),
                            0.,
                            couleur(c),
                        );
                    }
                }
            }
            if ui.small_button(g.css()).clicked() {
                ui.ctx().copy_text(g.css());
            }
        }
        ui.separator();
        ui.strong(t.palette);
        let mut action = None;
        let n = self.palette.len();
        for (i, nuance) in self.palette.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    choisir(ui, &mut nuance.couleur);
                    ui.add(
                        egui::TextEdit::singleline(&mut nuance.nom)
                            .id_salt("nom-de-la-nuance")
                            .desired_width(96.),
                    );
                    for (id, nom, ok) in [
                        (0, "↑", i > 0),
                        (1, "↓", i + 1 < n),
                        (2, "⊕", i > 0),
                        (3, "×", true),
                    ] {
                        if ui
                            .add_enabled(ok, egui::Button::new(nom).small())
                            .on_hover_text(if id == 2 { t.fusion } else { nom })
                            .clicked()
                        {
                            action = Some((i, id));
                        }
                    }
                })
            });
        }
        match action {
            Some((i, 0)) => self.palette.swap(i, i - 1),
            Some((i, 1)) => self.palette.swap(i, i + 1),
            Some((i, 2)) => {
                let b = self.palette.remove(i).couleur;
                let a = &mut self.palette[i - 1].couleur;
                let m = |x: u8, y: u8| (u16::from(x) + u16::from(y)).div_ceil(2) as u8;
                *a = Couleur {
                    r: m(a.r, b.r),
                    v: m(a.v, b.v),
                    b: m(a.b, b.b),
                    a: m(a.a, b.a),
                };
            }
            Some((i, _)) => {
                self.palette.remove(i);
            }
            None => {}
        }
        if let Some((css, json)) = exporter(&self.palette) {
            ui.horizontal_wrapped(|ui| {
                if bouton(ui, t.css, !self.prive) {
                    ui.ctx().copy_text(css)
                }
                if bouton(ui, t.json, !self.prive) {
                    ui.ctx().copy_text(json)
                }
            });
        } else if !self.palette.is_empty() {
            ui.label(t.collision);
        }
        ui.weak(t.espace);
    }
    pub(super) fn contraste(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        self.paire(ui);
        ui.weak(t.estimation);
        ui.separator();
        ui.strong(t.categorie);
        ui.horizontal_wrapped(|ui| {
            for (v, n) in [
                (Usage::Texte, t.courant),
                (Usage::Grand, t.grand),
                (Usage::Objet, t.objet),
            ] {
                ui.selectable_value(&mut self.usage, Some(v), n);
            }
        });
        let [a, b] = self.couleurs;
        let exemple = |ui: &mut egui::Ui, a, b| {
            let (r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.), Sense::hover());
            ui.painter().rect_filled(r, 5., couleur(b));
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                t.apercu,
                egui::FontId::proportional(17.),
                couleur(a),
            );
        };
        exemple(ui, a, b);
        if let Some(ratio) = contraste(a, b) {
            ui.heading(a_la_virgule(format_args!("{ratio:.3} ∶ 1")));
            let points = self.points_fond();
            let rapports: Vec<_> = points
                .iter()
                .filter_map(|&p| contraste(a, self.vue.photo.pixel(p)?))
                .collect();
            let min = rapports.iter().copied().fold(ratio, f64::min);
            let max = rapports.iter().copied().fold(ratio, f64::max);
            if max - min > 0.001 {
                ui.label(format!(
                    "{} · {}",
                    t.varie,
                    a_la_virgule(format_args!("{min:.3} – {max:.3}"))
                ));
            }
            if let Some(usage) = self.usage {
                for aaa in [false, true] {
                    let niveau = if aaa { "AAA" } else { "AA" };
                    let etat = match usage.satisfait(min, aaa) {
                        None => t.na,
                        Some(_) if rapports.len() != points.len() => t.indetermine,
                        Some(true) => t.succes,
                        Some(false) => t.echec,
                    };
                    let seuil = usage
                        .seuil(aaa)
                        .map_or_else(String::new, |s| a_la_virgule(format_args!(" ≥ {s}")));
                    ui.strong(format!("{niveau}{seuil}  ·  {etat}"));
                }
                ui.checkbox(&mut self.fond, t.fond);
                let i = usize::from(self.fond);
                if let Some((x, r)) = corriger(
                    self.couleurs[i],
                    self.couleurs[1 - i],
                    usage.seuil(false).unwrap(),
                ) && x != self.couleurs[i]
                {
                    ui.strong(format!(
                        "{} · {}",
                        t.correction,
                        a_la_virgule(format_args!("{r:.3} ∶ 1"))
                    ));
                    let mut e = self.couleurs;
                    e[i] = x;
                    exemple(ui, e[0], e[1]);
                    if ui.button(format!("{}  {x}", t.copier)).clicked() {
                        ui.ctx().copy_text(x.to_string())
                    }
                }
            }
        } else {
            ui.label(t.opaque);
        }
        ui.separator();
        ui.strong(t.simulation);
        ui.horizontal_wrapped(|ui| {
            for (v, n) in [
                (Vision::Original, t.original),
                (Vision::Protanopie, t.protanopie),
                (Vision::Deuteranopie, t.deuteranopie),
                (Vision::Tritanopie, t.tritanopie),
            ] {
                if ui.selectable_value(&mut self.vision, v, n).changed() {
                    self.tuiles.clear();
                }
            }
        });
        ui.weak(t.symbole);
    }
}
