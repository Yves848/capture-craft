use super::fichiers::Operation;
use super::*;
fn bouton(ui: &mut egui::Ui, texte: &str, actif: bool) -> bool {
    ui.add_enabled(actif, egui::Button::new(texte)).clicked()
}
fn axe(a: Axe) -> &'static str {
    if a == Axe::Lignes { "y" } else { "x" }
}
fn bandes(ui: &mut egui::Ui, v: &mut Vec<Bande>, p: &Prise) {
    let mut retirer = None;
    for (i, b) in v.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                ui.monospace(axe(b.axe));
                ui.add(egui::DragValue::new(&mut b.debut).range(0..=b.fin - 1));
                ui.label("–");
                ui.add(
                    egui::DragValue::new(&mut b.fin).range(b.debut + 1..=b.axe.taille(p.original)),
                );
                ui.weak(format!("{} px", b.fin - b.debut));
                if ui
                    .button("×")
                    .on_hover_text(tr().synthese.supprimer)
                    .clicked()
                {
                    retirer = Some(i)
                }
            });
        });
    }
    if let Some(i) = retirer {
        v.remove(i);
    }
}
fn decoupe(ui: &mut egui::Ui, vue: &mut Vue, plan: &mut Plan, p: &Prise) {
    let t = &tr().synthese;
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut plan.garder, false, t.retirer);
        ui.selectable_value(&mut plan.garder, true, t.conserver);
    });
    ui.horizontal(|ui| {
        ui.selectable_value(&mut vue.axe, Axe::Lignes, t.horizontal);
        ui.selectable_value(&mut vue.axe, Axe::Colonnes, t.vertical);
    });
    ui.checkbox(&mut vue.accroche, t.accroche)
        .on_hover_text(t.alt);
    ui.add_space(6.);
    ui.label(t.tracer);
    ui.add_space(10.);
    ui.strong(t.selection);
    if plan.bandes.is_empty() {
        ui.weak(t.aucune);
    }
    bandes(ui, &mut plan.bandes, p);
    let n = vue.axe.taille(p.original);
    if bouton(ui, t.ajouter, n > 1) {
        let debut = n * 2 / 5;
        plan.bandes.push(Bande {
            axe: vue.axe,
            debut,
            fin: (n * 3 / 5).max(debut + 1),
        });
    }
    if !plan.protections.is_empty() {
        ui.add_space(10.);
        ui.strong(t.protections);
        ui.push_id("protection", |ui| bandes(ui, &mut plan.protections, p));
    }
}
fn style(ui: &mut egui::Ui, plan: &mut Plan) {
    let t = &tr().synthese;
    for (mode, nom, r) in [
        (Mode::Presentation, t.presentation, Raccord::Invisible),
        (Mode::Documentation, t.documentation, Raccord::Legende),
        (Mode::Preuve, t.preuve, Raccord::Legende),
    ] {
        if ui.radio_value(&mut plan.mode, mode, nom).changed() {
            plan.raccord = r
        }
    }
    ui.separator();
    ui.strong(t.raccords);
    if plan.mode == Mode::Preuve {
        ui.label(t.obligatoire);
        return;
    }
    for (r, nom) in [
        (Raccord::Invisible, t.invisible),
        (Raccord::Droit, t.droit),
        (Raccord::Ondule, t.ondule),
        (Raccord::Dechire, t.dechire),
        (Raccord::Pointille, t.pointille),
        (Raccord::Legende, t.legende),
    ] {
        if plan.mode == Mode::Documentation && r == Raccord::Invisible {
            continue;
        }
        ui.selectable_value(&mut plan.raccord, r, nom);
    }
}
fn nature(n: Nature) -> &'static str {
    let t = &tr().synthese;
    match n {
        Nature::Marge => t.marge,
        Nature::Vide => t.vide,
        Nature::Repetition => t.repetition,
        Nature::Alerte => t.alerte,
        Nature::Entete => t.entete,
        Nature::Total => t.total,
        Nature::Reference => t.reference,
    }
}
impl Atelier {
    fn suggestions(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().synthese;
        let v = &mut self.vue;
        ui.horizontal_wrapped(|ui| {
            for (i, n) in [t.vides, t.journal, t.tableau].iter().enumerate() {
                if ui.selectable_value(&mut v.nature, i, *n).changed() {
                    v.choix.clear()
                }
            }
        });
        if v.page.is_none() {
            ui.weak(t.aide_ocr);
            if v.lecture.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.lecture);
                });
            } else if ui.button(t.texte).clicked() {
                self.lecture(ui.ctx(), c);
                return;
            }
        }
        let liste = match (v.nature, v.page.as_ref()) {
            (0, _) => v.analyse.propositions.clone(),
            (1, Some(p)) => {
                ui.horizontal(|ui| {
                    ui.label(t.contexte);
                    if ui
                        .add(egui::DragValue::new(&mut v.contexte).range(0..=100))
                        .changed()
                    {
                        v.choix.clear()
                    }
                });
                journal(p, v.contexte)
            }
            (_, Some(p)) => tableau(p),
            _ => return,
        };
        if liste.is_empty() {
            ui.weak(t.aucun);
            return;
        }
        v.choix.resize(liste.len(), false);
        if bouton(ui, t.appliquer_choix, v.choix.iter().any(|b| *b)) {
            let plan = &mut self.serie.projet.etat.courant().plan;
            let choix = liste
                .iter()
                .zip(&v.choix)
                .filter_map(|(s, c)| c.then_some(s.bande));
            if v.nature == 2 {
                plan.protections.extend(choix)
            } else {
                let garder = v.nature == 1;
                if plan.garder != garder {
                    plan.bandes.clear();
                    plan.garder = garder
                }
                plan.bandes.extend(choix);
            }
            v.choix.fill(false);
            v.onglet = Onglet::Decoupe;
            v.apercu = false;
        }
        for (s, c) in liste.iter().zip(&mut v.choix) {
            let b = s.bande;
            ui.checkbox(
                c,
                format!(
                    "{} · {} {}–{}",
                    nature(s.nature),
                    axe(b.axe),
                    b.debut,
                    b.fin
                ),
            );
        }
    }
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().synthese;
        let j = apparence::jetons();
        let avant = self.serie.projet.etat.clone();
        let etat = &mut self.serie.projet.etat;
        ui.strong(t.extrait);
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("extraits")
                .width(ui.available_width() - 4.)
                .selected_text(&etat.extrait().nom)
                .show_ui(ui, |ui| {
                    for (i, e) in etat.extraits.iter().enumerate() {
                        ui.selectable_value(&mut etat.actif, i, &e.nom);
                    }
                });
        });
        let mut nom = self
            .vue
            .nom
            .take()
            .filter(|(i, _)| *i == etat.actif)
            .map_or_else(|| etat.extrait().nom.clone(), |(_, n)| n);
        let champ = ui.add(egui::TextEdit::singleline(&mut nom).id_salt("nom-de-l-extrait"));
        if champ.has_focus() {
            self.vue.nom = Some((etat.actif, nom))
        } else if champ.lost_focus() {
            let n = nom.trim();
            if n.is_empty()
                || n.len() > 256
                || etat
                    .extraits
                    .iter()
                    .enumerate()
                    .any(|(i, e)| i != etat.actif && e.nom.to_lowercase() == n.to_lowercase())
            {
                self.avis = t.invalide.into()
            } else {
                etat.courant().nom = n.into()
            }
        }
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.nouveau, etat.extraits.len() < 64) {
                etat.ajouter(nom_libre(etat), Plan::default(), false);
                self.vue.apercu = false
            }
            if bouton(ui, t.dupliquer, etat.extraits.len() < 64) {
                let e = etat.extrait().clone();
                etat.ajouter(nom_libre(etat), e.plan, e.revoir);
                etat.courant().issu_modele = e.issu_modele
            }
            if bouton(ui, t.supprimer, etat.extraits.len() > 1) {
                etat.extraits.remove(etat.actif);
                etat.actif = etat.actif.min(etat.extraits.len() - 1)
            }
        });
        ui.add_space(7.);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (o, n) in [
                (Onglet::Decoupe, t.reglage),
                (Onglet::Style, t.format),
                (Onglet::Suggestions, t.suggestions),
            ] {
                if ui.selectable_value(&mut self.vue.onglet, o, n).changed() {
                    self.vue.apercu = o == Onglet::Style
                }
            }
        });
        ui.add_space(5.);
        match self.vue.onglet {
            Onglet::Decoupe => decoupe(
                ui,
                &mut self.vue,
                &mut etat.courant().plan,
                &self.serie.prise,
            ),
            Onglet::Style => style(ui, &mut etat.courant().plan),
            Onglet::Suggestions => self.suggestions(ui, c),
        }
        let e = self.serie.projet.etat.courant();
        if let Ok(b) = self.serie.prise.bilan(&e.plan) {
            if self.serie.prise.a_des_loupes() {
                ui.separator();
                if b.loupes {
                    ui.colored_label(j.erreur, t.loupes);
                }
                ui.checkbox(&mut e.plan.sans_loupes, t.enlever);
                if b.loupes
                    && ui.button(t.cibles).clicked()
                    && let Err(i) = self.serie.prise.conserver_cibles(&mut e.plan)
                {
                    self.avis = erreur(i)
                }
            }
            for (n, libelle) in [(b.annotations, t.touches), (b.masques, t.masques)] {
                if n > 0 {
                    ui.colored_label(j.erreur, format!("{libelle} · {n}"));
                }
            }
            if self.serie.fiches[self.serie.actif].ambigu {
                ui.colored_label(j.erreur, t.reperes);
                if bouton(ui, t.manuelle, self.serie.projet.etat.extraits.len() < 64) {
                    self.serie.fiches[self.serie.actif].ambigu = false;
                    self.serie
                        .projet
                        .etat
                        .ajouter(nom_libre(&avant), Plan::default(), true);
                    self.vue.apercu = false;
                    self.vue.onglet = Onglet::Decoupe;
                }
            } else if e.revoir {
                ui.label(t.revoir);
                let rendu = self.vue.rendu.as_ref().is_some_and(|(p, _)| p == &e.plan);
                if bouton(
                    ui,
                    t.valider,
                    rendu && self.vue.apercu && !b.loupes && !b.coupes.is_empty(),
                ) {
                    e.revoir = false
                }
            }
            if self.serie.projet.etat.extrait().plan.mode == Mode::Preuve && !b.coupes.is_empty() {
                ui.separator();
                ui.strong(t.origine);
                for b in b.coupes {
                    let o = b.axe.origine(self.serie.prise.original);
                    ui.monospace(format!(
                        "{} [{} – {}[ px",
                        axe(b.axe),
                        o + b.debut,
                        o + b.fin
                    ));
                }
            }
        }
        self.modifier(avant);
    }
    fn entete(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().synthese;
        let mut ouvert = true;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.retour).clicked()
                || (!ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|i| i.key_pressed(egui::Key::Escape))
                    && self.dialogue.is_none())
            {
                self.fermer = self.serie.fiches.iter().any(|f| f.modifie);
                ouvert = self.fermer
            }
            ui.heading(t.titre);
            ui.menu_button(t.fichier, |ui| {
                for (f, n) in [
                    (Fichier::Sauver, t.projet),
                    (Fichier::Ouvrir, t.ouvrir),
                    (Fichier::Nouvelle, t.nouvelle),
                    (Fichier::Modele, t.modele),
                    (Fichier::Appliquer, t.appliquer),
                ] {
                    let permis =
                        f != Fichier::Ouvrir || !self.serie.fiches[self.serie.actif].modifie;
                    if ui
                        .add_enabled(permis, egui::Button::new(n))
                        .on_disabled_hover_text(t.remplace)
                        .clicked()
                    {
                        self.demander(f);
                        ui.close()
                    }
                }
                if self.serie.fiches.len() > 1 && ui.button(t.essai).clicked() {
                    match Modele::creer(&self.serie.prise, &self.serie.projet.etat.extrait().plan) {
                        Ok(m) => self.lancer(ui.ctx(), c, Operation::Recaler(m)),
                        Err(e) => self.avis = erreur(e),
                    }
                    ui.close()
                }
            });
            // Le modificateur appartient à l’événement. Il peut déjà
            // avoir été relâché quand la fenêtre reçoit la frappe.
            let (annuler, refaire) = if ui.ctx().egui_wants_keyboard_input() {
                (false, false)
            } else {
                ui.input_mut(|i| {
                    let refaire = i.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                        egui::Key::Z,
                    )) || i.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        egui::Key::Y,
                    ));
                    let annuler = i.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        egui::Key::Z,
                    ));
                    (annuler, refaire)
                })
            };
            if (bouton(ui, t.annuler, self.serie.projet.peut_annuler()) || annuler)
                && self.serie.projet.peut_annuler()
            {
                self.serie.projet.annuler();
                self.serie.fiches[self.serie.actif].modifie = true
            }
            if (bouton(ui, t.retablir, self.serie.projet.peut_retablir()) || refaire)
                && self.serie.projet.peut_retablir()
            {
                self.serie.projet.retablir();
                self.serie.fiches[self.serie.actif].modifie = true
            }
            ui.separator();
            ui.selectable_value(&mut self.vue.apercu, false, t.source);
            ui.selectable_value(&mut self.vue.apercu, true, t.resultat);
            ui.selectable_value(&mut self.vue.zoom, 0., t.ajuster);
            ui.selectable_value(&mut self.vue.zoom, 1., "100 %");
            ui.selectable_value(&mut self.vue.zoom, 2., "200 %");
            ui.separator();
            let e = self.serie.projet.etat.extrait();
            let ok = !e.revoir
                && !self.serie.fiches[self.serie.actif].ambigu
                && self
                    .serie
                    .prise
                    .bilan(&e.plan)
                    .is_ok_and(|b| !b.loupes && !b.coupes.is_empty());
            if bouton(ui, t.copier, ok) {
                self.avis = self
                    .copier(ui.ctx(), c)
                    .err()
                    .unwrap_or_else(|| t.copie.into())
            }
            ui.add_enabled_ui(ok, |ui| {
                ui.menu_button(t.livrer, |ui| {
                    for (f, n) in [
                        (Fichier::Png, t.png),
                        (Fichier::Studio, t.studio),
                        (Fichier::Guide, t.guide),
                        (Fichier::Lot, t.lot),
                    ] {
                        if (f != Fichier::Lot || self.serie.fiches.len() > 1)
                            && ui.button(n).clicked()
                        {
                            self.demander(f);
                            ui.close()
                        }
                    }
                });
            });
        });
        if self.serie.fiches.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.strong(t.serie);
                let mut indice = self.serie.actif;
                if bouton(ui, t.precedent, indice > 0) {
                    indice -= 1
                }
                egui::ComboBox::from_id_salt("serie")
                    .selected_text(format!("{} / {}", indice + 1, self.serie.fiches.len()))
                    .show_ui(ui, |ui| {
                        for (i, f) in self.serie.fiches.iter().enumerate() {
                            let e = if i == self.serie.actif {
                                Some(&self.serie.projet)
                            } else {
                                f.projet.as_ref()
                            };
                            let marque = if f.ambigu {
                                "!"
                            } else if e.is_none_or(|p| {
                                p.etat.extrait().revoir || p.etat.extrait().plan.bandes.is_empty()
                            }) {
                                "..."
                            } else {
                                "✓"
                            };
                            ui.selectable_value(&mut indice, i, format!("{} {marque}", i + 1));
                        }
                    });
                if bouton(ui, t.suivant, indice + 1 < self.serie.fiches.len()) {
                    indice += 1
                }
                if indice != self.serie.actif
                    && let Err(e) = self.changer(indice)
                {
                    self.avis = e
                }
                ui.weak(t.lot_aide);
            });
        }
        if self.fermer {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.modifie);
                if ui.button(t.continuer).clicked() {
                    self.fermer = false
                }
                if ui.button(t.abandon).clicked() {
                    ouvert = false
                }
            });
        }
        ouvert
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        if c.profils().confidentiel() {
            return false;
        }
        if let Some(a) = &mut self.studio {
            if !a.afficher(ui, c) {
                self.studio = None
            }
            return true;
        }
        let t = &tr().synthese;
        if self.suivre_travail(ui, c) {
            return true;
        }
        if let Some((choix, Some(f))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            self.avis = match self.fichier(choix, &f, c) {
                Ok(Some(op)) => {
                    self.lancer(ui.ctx(), c, op);
                    return true;
                }
                Ok(None) if matches!(choix, Fichier::Nouvelle | Fichier::Ouvrir) => String::new(),
                Ok(None) => t.fait.into(),
                Err(e) => e,
            };
        }
        if let Some(rx) = &self.vue.lecture {
            match rx.try_recv() {
                Ok(Ok(p)) => {
                    self.vue.analyse = Analyse::lire(&self.serie.prise.source, Some(&p));
                    self.vue.page = Some(p);
                    self.vue.lecture = None
                }
                Ok(Err(e)) => {
                    self.avis = e;
                    self.vue.lecture = None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.avis = t.change.into();
                    self.vue.lecture = None
                }
                _ => {}
            }
        }
        ui.visuals_mut().selection.stroke.color = apparence::jetons().sur_accent;
        if !self.entete(ui, c) {
            return false;
        }
        ui.separator();
        if !self.avis.is_empty() {
            ui.label(&self.avis);
        }
        if let Ok(b) = self
            .serie
            .prise
            .bilan(&self.serie.projet.etat.extrait().plan)
        {
            let z = self.serie.prise.original;
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!(
                    "{} × {} → {} × {} px",
                    z.largeur, z.hauteur, b.largeur, b.hauteur
                ));
                if self.serie.fiches[self.serie.actif].modifie {
                    ui.strong("•");
                }
                if b.loupes {
                    ui.colored_label(apparence::jetons().erreur, t.loupes);
                }
            });
        }
        let w = ui.available_width();
        let h = (ui.available_height() - 6.).max(95.);
        let panneau = (w * 0.28).clamp(253., 336.);
        let place = Vec2::new((w - panneau - 18.).max(70.), h);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.toile(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical().max_height(h).show(ui, |ui| {
                        ui.set_width(panneau - 12.);
                        self.panneau(ui, c)
                    });
                },
            );
        });
        true
    }
}
