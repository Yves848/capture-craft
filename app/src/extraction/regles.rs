use super::*;
fn type_de(n: Type) -> &'static str {
    let t = &tr().extraction;
    match n {
        Type::Texte => t.texte,
        Type::Nombre => t.nombre,
        Type::Devise => t.devise,
        Type::Date => t.date,
        Type::Url => "URL",
        Type::Courriel => t.courriel,
    }
}
fn liste(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}
fn saisie(ui: &mut egui::Ui, titre: &str, v: &mut String) -> bool {
    ui.label(titre);
    ui.add(
        egui::TextEdit::singleline(v)
            .id_salt(("regle", titre))
            .desired_width(f32::INFINITY),
    )
    .changed()
}
impl Atelier {
    pub(super) fn champ_actif(&mut self, i: usize) {
        self.champ = i.min(self.modele.champs.len().saturating_sub(1));
        if let Some(champ) = self.modele.champs.get(self.champ) {
            self.libelles = champ.libelles.join(", ");
            self.somme = champ.somme.join(", ");
        } else {
            self.libelles.clear();
            self.somme.clear()
        }
    }
    pub(super) fn regles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().extraction;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.importer).clicked() {
                self.demander(Fichier::Ouvrir)
            }
            if ui
                .add_enabled(self.modele.valide(), egui::Button::new(t.sauver))
                .clicked()
            {
                self.demander(Fichier::Sauver)
            }
            if ui.button(t.dupliquer).clicked() {
                self.modele.nom.push_str(" (2)");
            }
        });
        saisie(ui, t.nom, &mut self.modele.nom);
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.modele.langue, "fr".into(), t.fr);
            ui.selectable_value(&mut self.modele.langue, "en".into(), t.en);
        });
        ui.separator();
        ui.strong(t.champs);
        ui.horizontal_wrapped(|ui| {
            let mut choix = None;
            for (i, c) in self.modele.champs.iter().enumerate() {
                if ui.selectable_label(i == self.champ, &c.nom).clicked() {
                    choix = Some(i)
                }
            }
            if ui
                .add_enabled(self.modele.champs.len() < 64, egui::Button::new(t.ajout))
                .clicked()
            {
                let n = self.modele.champs.len();
                self.modele.champs.push(Champ {
                    nom: format!("{} {}", t.champ, n + 1),
                    obligatoire: true,
                    ..Default::default()
                });
                choix = Some(n)
            }
            if let Some(i) = choix {
                self.champ_actif(i)
            }
        });
        let extrait = self.selection();
        if let Some(c) = self.modele.champs.get_mut(self.champ) {
            saisie(ui, t.colonne, &mut c.nom);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("nature")
                    .selected_text(type_de(c.nature))
                    .show_ui(ui, |ui| {
                        for v in Type::TOUS {
                            ui.selectable_value(&mut c.nature, v, type_de(v));
                        }
                    });
                ui.checkbox(&mut c.obligatoire, t.requis);
                ui.checkbox(&mut c.repeter, t.repeter);
            });
            ui.horizontal_wrapped(|ui| {
                let p = c.position;
                for (v, s) in [
                    (Position::Libelle, t.libelle),
                    (Position::Fixe, t.fixe),
                    (Position::Relative, t.relative),
                ] {
                    ui.selectable_value(&mut c.position, v, s);
                }
                if p != c.position {
                    c.zone = None;
                    self.rectangle = c.position != Position::Libelle;
                }
            });
            if saisie(ui, t.reperes, &mut self.libelles) {
                c.libelles = liste(&self.libelles)
            }
            if !extrait.is_empty()
                && !extrait.contains([',', '\n'])
                && extrait.len() <= 256
                && ui.button(format!("{} · {}", t.alias, extrait)).clicked()
            {
                if !c.libelles.contains(&extrait) {
                    c.libelles.push(extrait);
                }
                self.libelles = c.libelles.join(", ");
            }
            if c.position != Position::Libelle {
                ui.weak(t.dessiner);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(self.zone.is_some(), egui::Button::new(t.utiliser))
                        .clicked()
                        && let (Some(z), Some(a)) = (self.zone, self.apercu.as_ref())
                    {
                        c.zone = Some(if c.position == Position::Fixe {
                            z
                        } else {
                            relative(z, a.zone)
                        });
                    }
                    if let Some(z) = c.zone {
                        ui.monospace(format!("{}, {} · {} × {}", z.x, z.y, z.largeur, z.hauteur));
                    }
                });
            }
            ui.collapsing(t.options, |ui| {
                saisie(ui, t.prefixe, &mut c.prefixe);
                saisie(ui, t.motif, &mut c.motif);
                if saisie(ui, t.somme, &mut self.somme) {
                    c.somme = liste(&self.somme)
                }
            });
            if ui.button(t.retirer).clicked() {
                self.modele.champs.remove(self.champ);
                self.champ_actif(self.champ)
            }
        }
        ui.separator();
        let ok = self.modele.valide();
        if !ok {
            ui.weak(t.invalide);
        } else if self.modele != self.applique {
            ui.weak(t.modifie);
        }
        if crate::composants::bouton_principal(ui, None, t.tester, ok, None, None).clicked() {
            if self.applique != self.modele {
                self.applique = self.modele.clone();
                self.changer(Mode::Modele);
            }
            self.edition = false;
            if let Some(i) = self.fiches.iter().position(Fiche::probleme) {
                self.choisir(i)
            }
        }
    }
}
