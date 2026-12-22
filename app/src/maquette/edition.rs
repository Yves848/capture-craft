use super::*;
fn couleur(ui: &mut egui::Ui, c: &mut Couleur) {
    let mut rgb = [c.r, c.v, c.b];
    if ui.color_edit_button_srgb(&mut rgb).changed() {
        *c = Couleur::opaque(rgb[0], rgb[1], rgb[2])
    }
}
fn cadre(ui: &mut egui::Ui, z: &mut RectPx) {
    ui.horizontal_wrapped(|ui| {
        for (valeur, prefixe, min) in [
            (&mut z.x, "x ", 0),
            (&mut z.y, "y ", 0),
            (&mut z.largeur, "↔ ", 1),
            (&mut z.hauteur, "↕ ", 1),
        ] {
            ui.add(
                egui::DragValue::new(valeur)
                    .range(min..=1_000_000u32)
                    .prefix(prefixe),
            );
        }
    });
}
fn propriete(ui: &mut egui::Ui, o: &mut Operation, candidats: &[Candidat]) {
    let t = &tr().maquette;
    ui.strong(t.origine);
    let ancien = o.source;
    cadre(ui, &mut o.source);
    if ancien == o.destination || matches!(o.action, Action::Effacer | Action::Aspect) {
        o.destination = o.source
    }
    if !matches!(o.action, Action::Effacer | Action::Aspect) {
        ui.strong(t.cible);
        let avant = o.destination;
        cadre(ui, &mut o.destination);
        if o.destination != avant || ancien != o.source {
            o.superposer = false
        }
        let n = i64::from(o.destination.x) - i64::from(o.source.x) - i64::from(o.source.largeur);
        if n >= 0 {
            ui.label(format!("{} · {n} px", t.distance));
        }
    }
    if o.action != Action::Dupliquer {
        ui.horizontal_wrapped(|ui| {
            let mut uni = o.fond.is_some();
            if ui.checkbox(&mut uni, t.fond).changed() {
                o.fond = uni.then(|| Couleur::opaque(240, 243, 248))
            }
            if let Some(c) = &mut o.fond {
                couleur(ui, c)
            }
        });
    }
    if matches!(o.action, Action::Libelle | Action::Aspect) {
        ui.horizontal(|ui| {
            ui.label(t.couleur);
            couleur(ui, &mut o.encre);
        });
    }
    if o.action == Action::Libelle {
        if let Some(s) = candidats
            .iter()
            .find(|c| c.texte.is_some() && illustration::contient(o.source, c.zone))
            .and_then(|c| c.texte.as_ref())
            && ui.button(t.entrer).clicked()
        {
            o.texte = s.clone()
        }
        ui.add(
            egui::TextEdit::multiline(&mut o.texte)
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .hint_text(t.libelle),
        );
        ui.label(t.police);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut o.taille)
                    .range(4..=512)
                    .suffix(" px"),
            );
            let mut gras = o.graisse == Graisse::Grasse;
            if ui.checkbox(&mut gras, t.gras).changed() {
                o.graisse = if gras {
                    Graisse::Grasse
                } else {
                    Graisse::Normale
                }
            }
            if ui.button(t.adapter).clicked()
                && let Ok((l, h)) = dimensions_texte(o)
            {
                o.destination.largeur = l + 4;
                o.destination.hauteur = h + 4;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (a, nom) in [
                (Alignement::Gauche, t.gauche),
                (Alignement::Centre, t.centre),
                (Alignement::Droite, t.droite),
            ] {
                ui.selectable_value(&mut o.alignement, a, nom);
            }
        });
    }
    if o.action == Action::Aspect {
        ui.horizontal_wrapped(|ui| {
            for (a, nom) in [
                (Etat::Normal, t.normal),
                (Etat::Actif, t.actif),
                (Etat::Selectionne, t.selection),
                (Etat::Desactive, t.desactive),
            ] {
                ui.selectable_value(&mut o.etat, a, nom);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (a, nom) in [
                (Icone::Aucune, "∅"),
                (Icone::Plus, "+"),
                (Icone::Moins, "−"),
                (Icone::Coche, "✓"),
            ] {
                ui.selectable_value(&mut o.icone, a, nom);
            }
        });
    }
}
impl Atelier {
    pub(super) fn ajouter(&mut self, z: RectPx, texte: Option<String>) {
        if !self.scene.libre(z) {
            self.message = Some(tr().maquette.conflit.into());
            return;
        }
        let mut o = if self.outil == Action::Libelle {
            self.scene
                .estimer(z)
                .unwrap_or_else(|_| Operation::nouvelle(self.outil, z))
        } else {
            Operation::nouvelle(self.outil, z)
        };
        if self.outil == Action::Libelle {
            o.texte = texte.unwrap_or_default()
        }
        if self.outil == Action::Aspect {
            o.etat = Etat::Selectionne;
            o.encre = Couleur::opaque(39, 112, 225)
        }
        if self.outil == Action::Dupliquer {
            o.destination.x = o.destination.x.saturating_add(z.largeur + 8)
        }
        let mut e = self.etat().clone();
        if e.operations.len() >= 512 {
            return;
        }
        self.selection = Some(e.operations.len());
        e.operations.push(o);
        self.modifier(e);
    }
    fn comparer(&mut self, c: &Partage, autre: bool) -> Resultat<()> {
        let t = &tr().maquette;
        let (image, nom) = if autre {
            let v = &self.projet.variantes[self.reference];
            (self.scene.rendre(v.etat(), false)?, v.nom.clone())
        } else {
            (self.scene.observee()?, t.observer.into())
        };
        let mut comparaison = Comparaison::nouvelle(
            Source::nouvelle(image, nom, Some(self.scene.document().clone())),
            Source::nouvelle(
                self.scene.rendre(self.etat(), false)?,
                t.proposer.into(),
                Some(self.scene.document().clone()),
            ),
            c,
        );
        comparaison.proteger();
        self.comparaison = Some(comparaison);
        Ok(())
    }
    pub(super) fn proprietes(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().maquette;
        let mut e = self.etat().clone();
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.variante);
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.projet.variantes[self.active].nom)
                        .desired_width(92.),
                )
                .changed()
            {
                self.modifie = true
            }
            if ui.button(t.comparer).clicked() {
                let r = self.comparer(c, false);
                self.essayer(r)
            }
        });
        if self.projet.variantes.len() > 1 {
            let mut supprimer = false;
            ui.horizontal_wrapped(|ui| {
                ui.label(t.reference);
                egui::ComboBox::from_id_salt("comparer-variante")
                    .width(80.)
                    .selected_text(&self.projet.variantes[self.reference].nom)
                    .show_ui(ui, |ui| {
                        for (i, v) in self.projet.variantes.iter().enumerate() {
                            ui.selectable_value(&mut self.reference, i, &v.nom);
                        }
                    });
                if ui
                    .add_enabled(self.reference != self.active, egui::Button::new(t.comparer))
                    .clicked()
                {
                    let r = self.comparer(c, true);
                    self.essayer(r)
                }
                supprimer = ui.button(t.supprimer).clicked();
            });
            if supprimer {
                self.projet.variantes.remove(self.active);
                self.active = 0;
                self.reference = 0;
                self.modifie = true;
                self.invalider();
                return;
            }
        }
        ui.separator();
        if self.detecter.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t.analyse);
                if ui.button(t.annuler).clicked() {
                    self.detecter = None
                }
            });
        } else if ui.button(t.detecter).clicked() {
            self.detecter(ui, c)
        }
        ui.label(RichText::new(t.choisir).color(apparence::jetons().texte_second));
        ui.separator();
        ui.strong(format!("{} · {}", t.effets, e.operations.len()));
        let mut retirer = None;
        for (i, o) in e.operations.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut o.active, "");
                    if ui
                        .selectable_label(
                            self.selection == Some(i),
                            format!("{} · {}", i + 1, nom(o.action)),
                        )
                        .clicked()
                    {
                        self.selection = Some(i)
                    }
                    if ui.small_button("×").on_hover_text(t.supprimer).clicked() {
                        retirer = Some(i)
                    }
                })
            });
        }
        if let Some(i) = retirer {
            e.operations.remove(i);
            self.selection = None;
        }
        if let Some(i) = self.selection
            && let Some(o) = e.operations.get_mut(i)
        {
            ui.separator();
            ui.push_id((self.active, i), |ui| propriete(ui, o, &self.candidats));
            if self.refus == Some(Refus::Collision) || o.superposer {
                ui.checkbox(&mut o.superposer, t.accepter);
            }
        }
        let mut rangee: Vec<_> = e
            .operations
            .iter_mut()
            .filter(|o| {
                o.active
                    && matches!(
                        o.action,
                        Action::Deplacer | Action::Dupliquer | Action::Libelle
                    )
            })
            .collect();
        if rangee.len() > 1 {
            ui.collapsing(t.aligner, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, label) in [t.gauche, t.centre, t.droite].iter().enumerate() {
                        if ui.button(*label).clicked() {
                            let a = rangee[0].destination;
                            for op in rangee.iter_mut().skip(1) {
                                let r = &mut op.destination;
                                r.x = (i64::from(a.x)
                                    + (i64::from(a.largeur) - i64::from(r.largeur)) * i as i64 / 2)
                                    .max(0) as u32;
                                op.superposer = false;
                            }
                        }
                    }
                });
                if ui.button(t.repartir).clicked() {
                    rangee.sort_by_key(|op| op.destination.x);
                    let a = rangee[0].destination;
                    let fin = rangee.last().unwrap().destination;
                    let total: i64 = rangee
                        .iter()
                        .map(|op| i64::from(op.destination.largeur))
                        .sum();
                    let pas = (i64::from(fin.x) + i64::from(fin.largeur) - i64::from(a.x) - total)
                        / (rangee.len() - 1) as i64;
                    let mut x = a.x;
                    for op in &mut rangee {
                        op.destination.x = x;
                        op.destination.y = a.y;
                        op.superposer = false;
                        x = x
                            .saturating_add(op.destination.largeur)
                            .saturating_add(pas.max(0) as u32);
                    }
                }
            });
        }
        ui.separator();
        ui.collapsing(t.ticket, |ui| {
            ui.label(t.notes);
            ui.add(egui::TextEdit::singleline(&mut e.titre).desired_width(f32::INFINITY));
            ui.add(
                egui::TextEdit::multiline(&mut e.description)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.add_enabled(
                self.scene.document().cadre.is_none(),
                egui::Checkbox::new(&mut e.reperes, t.reperes),
            );
            ui.label(e.resume());
        });
        if self.nouvelle.is_some() {
            let mut auto = self.regles.calage == Calage::Automatique;
            if ui.checkbox(&mut auto, t.auto).changed() {
                self.regles.calage = if auto {
                    Calage::Automatique
                } else {
                    Calage::Aucun
                };
            }
            ui.add(egui::Slider::new(&mut self.regles.seuil_pourcent, 0.0..=10.0).suffix(" %"));
        }
        self.modifier(e);
    }
}
