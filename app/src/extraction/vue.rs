use super::*;
fn nom(mode: Mode) -> &'static str {
    let t = &tr().extraction;
    match mode {
        Mode::Texte => t.texte,
        Mode::Tableau => t.tableau,
        Mode::Code => t.code,
        Mode::Journaux => t.journaux,
        Mode::Donnees => t.donnees,
        Mode::Modele => t.modele,
    }
}
fn motif(a: Alerte) -> &'static str {
    let t = &tr().extraction;
    match a {
        Alerte::Ambigu => t.ambigu,
        Alerte::Incertain => t.incertain,
        Alerte::Absent => t.absent,
        Alerte::Masque => t.masque,
        Alerte::Multiple => t.multiple,
        Alerte::Type => t.type_incorrect,
        Alerte::Date => t.date_ambigu,
        Alerte::Decalage => t.decalage,
        Alerte::Calcul => t.calcul,
        Alerte::Colonne => t.manque,
        Alerte::Doublon => t.doublon,
    }
}
impl Atelier {
    /// Vrai si sortir perdrait un travail : la question se pose.
    fn retenir_la_sortie(&mut self) -> bool {
        self.quitter = self.a_perdre();
        self.quitter
    }
    fn entete(&mut self, ui: &mut egui::Ui) -> bool {
        let t = &tr().extraction;
        let mut ouvert = true;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            ui.add_space(10.);
            for m in Mode::TOUS {
                if ui.selectable_label(m == self.mode, nom(m)).clicked() && self.mode != m {
                    self.changer(m);
                }
            }
            ui.separator();
            if ui.button(tr().commun.fermer).clicked() {
                ouvert = self.retenir_la_sortie()
            }
        });
        if self.quitter {
            let modele = self.modele != self.garde;
            let dit = match (self.corrige, modele) {
                (true, true) => format!("{} {}", t.corrections_perdues, t.modele_perdu),
                (_, true) => t.modele_perdu.to_owned(),
                _ => t.corrections_perdues.to_owned(),
            };
            let (oui, non) = (tr().synthese.abandon, tr().direct.rester);
            ouvert &= !crate::composants::question(ui, &mut self.quitter, &dit, oui, non);
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let n = self.fiches.len();
            ui.strong(format!("{} {} / {n}", t.source, self.actif + 1));
            if n > 1 {
                if ui.button(t.avant).clicked() {
                    self.choisir((self.actif + n - 1) % n)
                }
                if ui.button(t.apres).clicked() {
                    self.choisir((self.actif + 1) % n)
                }
            }
            if ui.button(t.ajouter).clicked() {
                self.demander(Fichier::Ajouter)
            }
            if ui.button(t.dossier).clicked() {
                self.demander(Fichier::Dossier)
            }
            if self.occupe() {
                ui.spinner();
                ui.label(format!(
                    "{} / {n}",
                    n - self.file.len() - usize::from(self.lecture.is_some())
                ));
                if ui
                    .button(if self.pause { t.reprendre } else { t.pause })
                    .clicked()
                {
                    self.pause = !self.pause
                }
            } else if ui.button(t.actualiser).clicked() {
                self.recharger()
            }
        });
        ouvert
    }
    fn grille(&mut self, ui: &mut egui::Ui, h: f32) {
        let t = &tr().extraction;
        let g = &self.fiches[self.actif].etat.grille;
        if g.lignes.is_empty() {
            ui.weak(t.vide);
            return;
        }
        let mut choix = None;
        let j = apparence::jetons();
        let une = g.noms.len() == 1;
        let largeur = if une {
            ui.available_width() - 12.
        } else {
            (ui.available_width() / g.noms.len() as f32 - 10.).clamp(88., 240.)
        };
        let affichage = egui::ScrollArea::both()
            .id_salt(("grille", self.actif, self.mode as u8))
            .max_height(h.max(84.))
            .min_scrolled_height(72.)
            .auto_shrink([false, true]);
        affichage.show(ui, |ui| {
            egui::Grid::new(("extraction", self.actif, self.mode as u8))
                .spacing(Vec2::new(4., 4.))
                .striped(true)
                .show(ui, |ui| {
                    if !une {
                        for (i, s) in g.noms.iter().enumerate() {
                            let nom = match self.mode {
                                Mode::Journaux => [t.horodatage, t.niveau, t.lien, t.message][i],
                                Mode::Donnees => [t.nature, t.valeur][i],
                                _ => s,
                            };
                            ui.add_sized(
                                [largeur, 22.],
                                egui::Label::new(egui::RichText::new(nom).strong()).truncate(),
                            );
                        }
                        ui.end_row();
                    }
                    for (y, r) in g.lignes.iter().enumerate() {
                        for (x, c) in r.iter().enumerate() {
                            let s = if c.largeur == 0 {
                                "·".to_owned()
                            } else if c.valeur.is_empty() {
                                "—".to_owned()
                            } else {
                                self.valeur_affichee(c, x)
                            };
                            let mut texte = egui::RichText::new(if c.alerte.is_some() {
                                format!("!  {s}")
                            } else if c.decision {
                                format!("✓  {s}")
                            } else {
                                s
                            });
                            if c.alerte.is_some() && self.case != (y, x) {
                                texte = texte.color(j.erreur);
                            }
                            if matches!(self.mode, Mode::Code | Mode::Journaux) {
                                texte = texte.monospace()
                            }
                            let actif = self.case == (y, x);
                            let bouton = egui::Button::selectable(actif, texte)
                                .right_text("")
                                .truncate();
                            let rep = ui.add_sized([largeur, 26.], bouton);
                            if rep.clicked() && c.largeur > 0 {
                                choix = Some((y, x))
                            }
                            if let Some(a) = c.alerte {
                                rep.on_hover_text(motif(a));
                            }
                        }
                        ui.end_row();
                    }
                });
        });
        if let Some(pos) = choix {
            self.passage = None;
            self.zone = None;
            self.selectionner(pos)
        }
    }
    pub(super) fn corriger(&mut self, mut valeur: String, confirme: bool) {
        let (y, x) = self.case;
        if self.mode == Mode::Modele {
            let c = &self.applique.champs[x];
            if (valeur.trim().is_empty() && c.obligatoire)
                || self
                    .cellule()
                    .is_some_and(|c| c.alerte == Some(Alerte::Masque))
            {
                return;
            }
            if !confirme {
                match c.corriger(&valeur, &self.applique.langue) {
                    Ok(v) => valeur = v,
                    Err(a) => {
                        self.avis = motif(a).into();
                        return;
                    }
                }
            }
        }
        let doute = self.cellule().is_some_and(|c| c.alerte.is_some());
        let recalcul = (self.mode == Mode::Modele && !confirme).then(|| self.applique.clone());
        self.changer_etat(|e| {
            let ligne = &mut e.grille.lignes[y];
            ligne[x].corriger(valeur);
            if let Some(m) = recalcul {
                m.controler_sommes(ligne, Some(x))
            }
        });
        self.selectionner((y, x));
        if doute {
            self.suivante()
        }
    }
    fn cellule_ui(&mut self, ui: &mut egui::Ui, config: &Partage) {
        let t = &tr().extraction;
        let Some(c) = self.cellule() else { return };
        let (y, x) = self.case;
        let a = c.alerte;
        let suggestion = c.suggestion.clone();
        let valeur = c.valeur.clone();
        let initiale = self.valeur_affichee(c, x);
        let fusion = c.largeur > 1;
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} · {} × {}", t.valeur, y + 1, x + 1));
            if let Some(a) = a {
                ui.colored_label(apparence::jetons().erreur, motif(a));
            }
        });
        self.detail(ui);
        if self.mode == Mode::Donnees
            && x == 1
            && a.is_none()
            && ui
                .add_enabled(
                    !valeur.is_empty() && valeur == self.valeur,
                    egui::Button::new(tr().commun.copier),
                )
                .clicked()
        {
            self.avis = self
                .verifier(config, &[self.actif])
                .and_then(|_| crate::plateforme::copier_texte(ui.ctx(), &valeur))
                .map_or_else(|e| e, |_| t.copie.into());
            return;
        }
        if self.mode != Mode::Modele && ui.button(t.ligne).clicked() {
            self.changer_etat(|e| {
                e.grille.lignes.remove(y);
            });
            self.premiere_case();
            return;
        }
        if a == Some(Alerte::Masque) {
            return;
        }
        let entree = if self.mode == Mode::Journaux && x == 3 {
            egui::TextEdit::multiline(&mut self.valeur)
                .id_salt("valeur-de-la-case")
                .desired_rows(3)
        } else {
            egui::TextEdit::singleline(&mut self.valeur).id_salt("valeur-de-la-case")
        };
        let rep = ui.add(entree.desired_width(f32::INFINITY));
        let appliquer = rep.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal_wrapped(|ui| {
            if let Some(s) = suggestion
                && ui.button(format!("{} · {s}", t.proposer)).clicked()
            {
                self.corriger(s, false)
            }
            if a.is_some()
                && (self.mode != Mode::Modele || !valeur.is_empty())
                && ui.button(t.garder).clicked()
            {
                self.corriger(valeur.clone(), true)
            }
            if (ui
                .add_enabled(initiale != self.valeur, egui::Button::new(t.corriger))
                .clicked()
                || appliquer)
                && initiale != self.valeur
            {
                self.corriger(self.valeur.clone(), false)
            }
            if self.mode == Mode::Modele
                && a == Some(Alerte::Decalage)
                && !self.applique.champs[x].libelles.is_empty()
                && ui.button(t.tester_lot).clicked()
            {
                self.modele.champs[x].position = Position::Libelle;
                self.modele.champs[x].zone = None;
                self.champ_actif(x);
                self.edition = true;
            }
            if self.mode == Mode::Tableau {
                let g = &self.fiches[self.actif].etat.grille;
                let libre = g.lignes.iter().flatten().all(|c| c.largeur == 1);
                let n = g.noms.len();
                if ui
                    .add_enabled(
                        fusion || x + 1 < n,
                        egui::Button::new(if fusion { t.separer } else { t.fusion }),
                    )
                    .clicked()
                {
                    self.changer_etat(|e| {
                        if fusion {
                            e.grille.separer(y, x)
                        } else {
                            e.grille.fusionner(y, x)
                        };
                    });
                    self.selectionner((y, x));
                }
                if ui
                    .add_enabled(libre && n < 256, egui::Button::new(t.inserer))
                    .clicked()
                {
                    self.changer_etat(|e| {
                        e.grille.colonne(x, true);
                    });
                    self.selectionner((y, x))
                }
                if ui
                    .add_enabled(libre && n > 1, egui::Button::new(t.supprimer))
                    .clicked()
                {
                    self.changer_etat(|e| {
                        e.grille.colonne(x, false);
                    });
                    self.selectionner((y, x.min(n - 2)))
                }
            }
        });
    }
    fn resultat(&mut self, ui: &mut egui::Ui, h: f32, config: &Partage) {
        let t = &tr().extraction;
        if self.mode == Mode::Modele {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.edition, true, t.champs);
                ui.selectable_value(&mut self.edition, false, t.resultat);
            });
            if self.edition {
                self.regles(ui);
                return;
            }
            if self.modele != self.applique {
                ui.weak(t.modifie);
                return;
            }
        }
        let f = &self.fiches[self.actif];
        let ecartee = f.etat.ecartee;
        let doublon = f.doublon.filter(|_| !f.etat.confirme);
        let erreur = f.erreur.clone();
        let alertes = self
            .fiches
            .iter()
            .filter(|f| !f.etat.ecartee)
            .map(|f| {
                f.etat.grille.alertes().count()
                    + usize::from(f.doublon.is_some() && !f.etat.confirme)
                    + usize::from(
                        f.erreur.is_some() || f.page.is_some() && f.etat.grille.sans_resultat(),
                    )
            })
            .sum::<usize>();
        ui.horizontal_wrapped(|ui| {
            ui.strong(if ecartee { t.ecartee } else { t.resultat });
            if alertes > 0 {
                ui.colored_label(
                    apparence::jetons().erreur,
                    format!("{} · {alertes}", t.relire),
                );
                if ui.button(t.suivant).clicked() {
                    self.suivante();
                    self.passage = None;
                    self.zone = None;
                }
            }
            if ui
                .button(if ecartee {
                    t.reprendre_source
                } else {
                    t.ecarter
                })
                .clicked()
            {
                self.changer_etat(|e| e.ecartee = !e.ecartee);
                if !ecartee {
                    self.suivante()
                }
            }
        });
        if ecartee {
            return;
        }
        if let Some(e) = erreur {
            ui.colored_label(apparence::jetons().erreur, e);
            return;
        }
        if let Some(autre) = doublon {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{} · {} {}", t.doublon, t.source, autre + 1));
                if ui.button(t.garder_deux).clicked() {
                    self.changer_etat(|e| e.confirme = true)
                }
                if ui.button(format!("{} {}", t.source, autre + 1)).clicked() {
                    self.choisir(autre)
                }
            });
        }
        if self.mode == Mode::Code {
            ui.horizontal(|ui| {
                ui.label(t.langage);
                egui::ComboBox::from_id_salt("langage")
                    .selected_text(if self.langage.is_empty() {
                        t.brut
                    } else {
                        &self.langage
                    })
                    .show_ui(ui, |ui| {
                        for l in LANGAGES {
                            ui.selectable_value(
                                &mut self.langage,
                                l.to_string(),
                                if l.is_empty() { t.brut } else { l },
                            );
                        }
                    });
            });
        }
        if self.fiches[self.actif].page.is_none() {
            ui.weak(t.lecture);
            return;
        }
        let g = &self.fiches[self.actif].etat.grille;
        if !g.lignes.is_empty() && g.sans_resultat() {
            ui.colored_label(apparence::jetons().erreur, t.vide);
        } else {
            ui.weak(t.doute);
        }
        self.grille(ui, h - 285.);
        self.cellule_ui(ui, config)
    }
    fn pied(&mut self, ui: &mut egui::Ui) {
        let t = &tr().extraction;
        let j = apparence::jetons();
        let ok = !self.occupe()
            && !self.fiches.iter().any(Fiche::probleme)
            && self.fiches.iter().any(|f| !f.etat.ecartee)
            && (self.mode != Mode::Modele || self.applique == self.modele);
        ui.horizontal_wrapped(|ui| {
            let n = self
                .fiches
                .iter()
                .filter(|f| !f.etat.ecartee)
                .map(|f| f.etat.grille.lignes.len())
                .sum::<usize>();
            ui.label(format!("{} · {n}", t.resultats));
            if !self.historique.is_empty() {
                ui.weak(format!("{} · {}", t.revision, self.historique.len()));
                if ui.button(t.annuler).clicked() {
                    self.annuler()
                }
            }
            if !self.avis.is_empty() {
                ui.colored_label(
                    if self.avis == t.copie || self.avis == t.ecrit {
                        j.reussite
                    } else {
                        j.erreur
                    },
                    &self.avis,
                );
            }
        });
        if self.edition {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(t.format);
            let ancien = self.format;
            egui::ComboBox::from_id_salt("format")
                .selected_text(self.format.nom())
                .width(100.)
                .show_ui(ui, |ui| {
                    for s in Sortie::TOUTES {
                        ui.selectable_value(&mut self.format, s, s.nom());
                    }
                });
            if self.format != ancien {
                self.simulation = None;
                self.avis.clear()
            }
            if ui
                .add_enabled(
                    ok,
                    egui::Button::new(t.apercu).selected(self.simulation.is_some()),
                )
                .clicked()
            {
                if self.simulation.is_some() {
                    self.simulation = None
                } else {
                    let fmt = if self.format == Sortie::Xlsx {
                        Sortie::Tsv
                    } else {
                        self.format
                    };
                    self.preparer(ui.ctx(), fmt, Destination::Apercu);
                }
            }
            if ui.add_enabled(ok, egui::Button::new(t.exporter)).clicked() {
                self.demander(Fichier::Exporter)
            }
            let fmt = if self.format == Sortie::Xlsx {
                Sortie::Tsv
            } else {
                self.format
            };
            let copier = format!("{} · {}", tr().commun.copier, fmt.nom());
            if crate::composants::bouton_principal(ui, None, &copier, ok, None, None).clicked() {
                self.preparer(ui.ctx(), fmt, Destination::Copier);
            }
        });
    }
    fn colonne_image(&mut self, ui: &mut egui::Ui, c: &Partage, h: f32) {
        let t = &tr().extraction;
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.protege);
            ui.selectable_value(&mut self.rectangle, false, t.selection);
            ui.selectable_value(&mut self.rectangle, true, t.zone);
        });
        self.image(ui, h - if self.extraits.is_empty() { 112. } else { 228. });
        self.extraits(ui, c);
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage, d: Option<&Document>) -> bool {
        if c.profils().confidentiel() || self.generation.is_some_and(|v| v != c.generation()) {
            return false;
        }
        if let Entree::Editeur { source, .. } = &self.fiches[0].entree
            && !d.is_some_and(|d| ccraft_coeur::guide::identite(d) == source.empreinte)
        {
            return false;
        }
        self.generation = Some(c.generation());
        self.suivre(ui.ctx(), c);
        let demande = self.quitter.then(|| self.modele.clone());
        if let Some((choix, Some(f))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
            && let Err(e) = self.fichiers(choix, &f, ui.ctx())
        {
            self.avis = e
        }
        if self.dialogue.is_some() {
            ui.spinner();
            return true;
        }
        if self.terminer(ui) {
            return true;
        }
        let t = &tr().extraction;
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !ui.ctx().egui_wants_keyboard_input() {
            if self.simulation.take().is_none() && !self.retenir_la_sortie() {
                return false;
            }
        }
        ui.visuals_mut().selection.stroke.color = apparence::jetons().sur_accent;
        ui.spacing_mut().item_spacing = Vec2::new(8., 7.);
        ui.spacing_mut().interact_size.y = 28.;
        if !self.entete(ui) {
            return false;
        }
        ui.separator();
        let h = (ui.available_height()
            - if ui.available_width() < 730. {
                154.
            } else {
                100.
            })
        .max(160.);
        if let Some(s) = &self.simulation {
            ui.strong(t.apercu);
            egui::ScrollArea::both()
                .max_height(h - 36.)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(s).monospace())
                            .selectable(false)
                            .extend(),
                    );
                });
        } else {
            egui::ScrollArea::vertical()
                .id_salt("lecture")
                .max_height(h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if ui.available_width() < 730. {
                        self.colonne_image(ui, c, 310.);
                        ui.separator();
                        self.resultat(ui, 425., c);
                    } else {
                        let largeur =
                            (ui.available_width() * 0.55).min(ui.available_width() - 350.);
                        ui.horizontal_top(|ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(largeur, h),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_max_width(largeur);
                                    self.colonne_image(ui, c, h)
                                },
                            );
                            ui.separator();
                            let w = ui.available_width();
                            ui.allocate_ui_with_layout(
                                Vec2::new(w, h),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_max_width(w);
                                    self.resultat(ui, h, c)
                                },
                            );
                        });
                    }
                });
        }
        ui.separator();
        self.pied(ui);
        // La question portait sur un autre modèle : elle se repose.
        self.quitter &= demande.is_none_or(|m| m == self.modele);
        true
    }
}
