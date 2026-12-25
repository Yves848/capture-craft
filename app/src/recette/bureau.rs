use super::*;
pub(super) struct Panneau {
    nom: String,
    choisie: Option<Partagee>,
    cibles: Vec<Cible>,
    decalage: [f32; 2],
    dispositions: Vec<(String, String)>,
    dernier: Option<(Partagee, RectPx)>,
}
impl Panneau {
    pub fn nouveau(c: &Partage) -> Self {
        Self {
            nom: tr().recette.defaut.into(),
            choisie: None,
            cibles: vec![],
            decalage: [0.; 2],
            dispositions: atelier::catalogue(c),
            dernier: None,
        }
    }
    fn oublier(&mut self) {
        if let Some(p) = self.choisie.take() {
            let mut e = verrou(&p);
            e.bureau.palette = None;
            e.bureau.afficher_preuve = false;
        }
    }
    fn choisir(&mut self, p: &Partagee) {
        self.oublier();
        self.choisie = Some(p.clone());
        let e = verrou(p);
        self.nom = e.bureau.groupe.clone();
        self.decalage = e.bureau.decalage;
    }
}
impl Drop for Panneau {
    fn drop(&mut self) {
        self.oublier()
    }
}
impl Atelier {
    pub(super) fn suivre_palette(&mut self, ctx: &egui::Context) {
        if let Some(p) = &self.bureau.choisie {
            let mut e = verrou(p);
            if e.bureau.palette.is_some_and(|id| id != ctx.viewport_id()) {
                return;
            }
            if e.bureau.preuve_disponible != self.revue.is_some() {
                e.bureau.preuve_disponible = self.revue.is_some();
                atelier::rafraichir_palette(ctx, &e);
            }
            if std::mem::take(&mut e.bureau.afficher_preuve) && self.revue.is_some() {
                drop(e);
                self.page = Page::Resultats;
                self.changer_vue(Image::Preuve);
            }
        }
    }
    fn epingler(&mut self, ctx: &egui::Context, c: &Partage) -> Result<(), String> {
        let image = proteger(&self.a.image, &self.plan.zones);
        partage::verifier_sortie(c, self.a.document.as_ref(), &image)?;
        let coupe =
            ccraft_coeur::decouper(&image, Some(self.selection)).map_err(|e| e.to_string())?;
        partage::verifier_sortie(c, None, &coupe)?;
        if c.profils().confidentiel() || c.generation() != self.generation {
            return Err(tr().recette.confidentiel.into());
        }
        let p = atelier::poser(ctx, c, coupe, self.bureau.nom.trim().to_owned());
        verrou(&p).bureau.origine.clone_from(&self.a.chemin);
        self.bureau.choisir(&p);
        self.bureau.dernier = Some((p, self.selection));
        Ok(())
    }
    #[cfg(test)]
    pub fn epingler_a_l_essai(&mut self, ctx: &egui::Context, c: &Partage) {
        self.epingler(ctx, c).unwrap();
    }
    pub(super) fn epingles(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().recette;
        let ctx = ui.ctx().clone();
        ui.strong(t.selection);
        ui.label(t.zone);
        self.coordonnees(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label(t.groupe);
            ui.add(
                egui::TextEdit::singleline(&mut self.bureau.nom)
                    .id_salt("nom-du-groupe")
                    .char_limit(64)
                    .desired_width(145.),
            );
        });
        if ui
            .add_enabled(
                !self.bureau.nom.trim().is_empty() && self.vue == Image::Reference,
                egui::Button::new(t.epingler).fill(apparence::jetons().choisi),
            )
            .clicked()
        {
            self.message = self.epingler(&ctx, c).err().unwrap_or_default();
        }
        let actives = atelier::actives(&ctx);
        if self
            .bureau
            .choisie
            .as_ref()
            .is_some_and(|p| !actives.iter().any(|a| Arc::ptr_eq(a, p)))
        {
            self.bureau.oublier()
        }
        let mut noms = std::collections::BTreeSet::new();
        for p in &actives {
            let e = verrou(p);
            if e.bureau.image.is_some() {
                noms.insert(e.bureau.groupe.clone());
            }
        }
        if !noms.is_empty() {
            ui.separator();
            ui.strong(t.epingles);
            ui.horizontal_wrapped(|ui| {
                for nom in noms {
                    if ui.selectable_label(nom == self.bureau.nom, &nom).clicked() {
                        self.bureau.nom = nom;
                        self.bureau.oublier()
                    }
                }
            });
        }
        let groupe = actives
            .iter()
            .filter(|p| {
                let e = verrou(p);
                e.bureau.image.is_some() && e.bureau.groupe == self.bureau.nom.trim()
            })
            .collect::<Vec<_>>();
        for (n, p) in groupe.iter().enumerate() {
            let choisie = self
                .bureau
                .choisie
                .as_ref()
                .is_some_and(|a| Arc::ptr_eq(a, p));
            let (taille, suspendue) = {
                let e = verrou(p);
                (e.taille(), e.bureau.suspendue)
            };
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        choisie,
                        format!("#{}   {:.0} × {:.0}", n + 1, taille.x, taille.y),
                    )
                    .clicked()
                {
                    self.bureau.choisir(p)
                }
                if ui.small_button(tr().commun.fermer).clicked() {
                    verrou(p).demandes.fermer = true;
                    ctx.request_repaint_of(egui::ViewportId::ROOT)
                }
            });
            if suspendue {
                ui.colored_label(apparence::jetons().erreur, t.suspendue);
            }
        }
        if !groupe.is_empty() {
            let montrer = groupe.iter().all(|p| verrou(p).bureau.masquee);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if montrer { t.montrer } else { t.masquer })
                    .clicked()
                {
                    for p in &groupe {
                        verrou(p).bureau.masquee = !montrer
                    }
                    ctx.request_repaint_of(egui::ViewportId::ROOT)
                }
                if ui.button(t.fermer_groupe).clicked() {
                    for p in &groupe {
                        verrou(p).demandes.fermer = true
                    }
                    ctx.request_repaint_of(egui::ViewportId::ROOT)
                }
                if ui.button(t.sauver).clicked() {
                    self.message = atelier::sauver(&ctx, c, self.bureau.nom.trim())
                        .map_or_else(|e| e, |_| t.fait.into());
                    self.bureau.dispositions = atelier::catalogue(c);
                }
            });
        }
        if let Some(p) = self.bureau.choisie.clone()
            && groupe.iter().any(|a| Arc::ptr_eq(a, &p))
        {
            ui.separator();
            self.piloter(ui, &p);
        }
        if !self.bureau.dispositions.is_empty() {
            ui.separator();
            ui.strong(t.dispositions);
        }
        let mut restauree = false;
        for (id, nom) in &self.bureau.dispositions {
            ui.push_id(id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} · {}", nom, &id[..6]));
                    if ui.button(t.restaurer).clicked() {
                        match atelier::restaurer(&ctx, c, id) {
                            Ok(()) => {
                                self.bureau.nom = nom.clone();
                                restauree = true;
                                self.message = t.fait.into()
                            }
                            Err(e) => self.message = e,
                        }
                    }
                });
            });
        }
        if restauree {
            self.bureau.oublier();
        }
    }
    fn piloter(&mut self, ui: &mut egui::Ui, p: &Partagee) {
        let ctx = ui.ctx().clone();
        let t = &tr().recette;
        let mut e = verrou(p);
        let mut visible = !e.bureau.masquee;
        let mut zoom = atelier::zoom(&e);
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            change |= ui.checkbox(&mut visible, t.visible).changed();
            change |= ui
                .checkbox(&mut e.allure.verrouillee, t.traverser)
                .changed();
        });
        change |= ui
            .add(
                egui::Slider::new(&mut zoom, 0.1..=4.)
                    .text(t.taille)
                    .suffix("×")
                    .decimales(),
            )
            .changed();
        let mut palette = e.bureau.palette == Some(ctx.viewport_id());
        if ui.checkbox(&mut palette, t.palette).changed() {
            e.bureau.palette = palette.then(|| ctx.viewport_id());
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
        atelier::commandes(ui, &mut e);
        if std::mem::take(&mut e.bureau.afficher_preuve) && self.revue.is_some() {
            self.page = Page::Resultats;
            self.changer_vue(Image::Preuve)
        }
        ui.separator();
        ui.strong(t.attacher);
        if ui.button(t.relire).clicked() {
            self.bureau.cibles = ciblee::lister();
            self.message = if self.bureau.cibles.is_empty() {
                t.cible_inconnue.into()
            } else {
                String::new()
            };
        }
        let nom = e
            .bureau
            .cible
            .as_ref()
            .map(|f| f.titre.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(t.cibles)
            .to_owned();
        egui::ComboBox::from_id_salt("recette-cibles")
            .width(ui.available_width().max(40.))
            .selected_text(nom)
            .show_ui(ui, |ui| {
                for f in &self.bureau.cibles {
                    if ui
                        .selectable_label(false, format!("{} · {}", f.application, f.titre))
                        .clicked()
                    {
                        self.bureau.decalage = [0.; 2];
                        atelier::attacher(&mut e, Some(f.clone()), [0.; 2]);
                        change = true;
                    }
                }
            });
        if let Some(cible) = e.bureau.cible.clone() {
            // Glissée à la main, elle a changé de décalage.
            self.bureau.decalage = e.bureau.decalage;
            let mut placer = false;
            ui.horizontal_wrapped(|ui| {
                for (prefixe, d) in crate::textes::AXES_RECETTE
                    .into_iter()
                    .zip(&mut self.bureau.decalage)
                {
                    placer |= ui
                        .add(
                            egui::DragValue::new(d)
                                .prefix(prefixe)
                                .range(-65536.0..=65536.0)
                                .decimales(),
                        )
                        .changed();
                }
            });
            if let Some(r) = &self.revue
                && let Some((derniere, cadre)) = &self.bureau.dernier
                && Arc::ptr_eq(p, derniere)
                && ui.button(t.recaler).clicked()
            {
                let [x, y] = r.bilan.translation;
                self.bureau.decalage = [
                    (x as f64 + cadre.x as f64) as f32 / self.plan.echelles[0] as f32,
                    (y as f64 + cadre.y as f64) as f32 / self.plan.echelles[0] as f32,
                ];
                zoom = e
                    .bureau
                    .image
                    .as_ref()
                    .map_or(1., |i| echelle(i) as f32 / self.plan.echelles[0] as f32);
                placer = true;
            }
            if placer {
                atelier::attacher(&mut e, Some(cible.clone()), self.bureau.decalage);
                change = true
            }
            ui.horizontal_wrapped(|ui| {
                if bouton(ui, t.observer, !e.bureau.suspendue) {
                    self.demander(&ctx, Some(cible), false)
                }
                if ui.button(t.detacher).clicked() {
                    atelier::attacher(&mut e, None, [0.; 2]);
                    e.allure.verrouillee = false;
                    change = true
                }
            });
        }
        if change {
            e.bureau.masquee = !visible;
            atelier::actualiser(&ctx, &mut e, zoom)
        }
    }
}
