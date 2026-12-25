use super::*;
fn etat(c: Option<Choix>) -> &'static str {
    let t = &tr().relecture;
    match c {
        None => t.etat_initial,
        Some(Choix::Accepter) => t.accepte,
        Some(Choix::Refuser) => t.refuse,
        Some(Choix::Reporter) => t.reporte,
        Some(Choix::Preciser) => t.precise,
        Some(Choix::Rouvrir) => t.rouvert,
        Some(Choix::Rattacher) => t.rattache,
        Some(Choix::Valider) => t.valide,
        Some(Choix::Revoir) => t.revoir,
    }
}
const DECISIONS: [Option<Choix>; 9] = [
    None,
    Some(Choix::Accepter),
    Some(Choix::Refuser),
    Some(Choix::Reporter),
    Some(Choix::Preciser),
    Some(Choix::Rouvrir),
    Some(Choix::Rattacher),
    Some(Choix::Valider),
    Some(Choix::Revoir),
];
fn priorites() -> [&'static str; 4] {
    let t = &tr().relecture;
    [t.suggestion, t.question, t.probleme, t.blocage]
}
pub(super) fn discussion(ui: &mut egui::Ui, f: &Fil) {
    ui.label(format!(
        "{} · {}",
        priorites()[f.initial.nature as usize],
        etat(f.dernier())
    ));
    for m in f.messages() {
        ui.strong(&m.auteur);
        ui.label(&m.texte);
    }
}
pub(super) fn historique(ui: &mut egui::Ui, f: &Fil) {
    for d in &f.historique {
        ui.label(format!("V{} · {}", d.version, etat(Some(d.choix))));
        if !d.motif.is_empty() {
            ui.label(&d.motif);
        }
    }
}
fn filtre(ui: &mut egui::Ui, nom: &str, i: &mut usize, valeurs: &[&str]) {
    let t = &tr().relecture;
    egui::ComboBox::from_id_salt(nom)
        .width(119.)
        .selected_text(if *i == 0 { nom } else { valeurs[*i - 1] })
        .show_ui(ui, |ui| {
            ui.selectable_value(i, 0, t.filtre);
            for (j, v) in valeurs.iter().enumerate() {
                ui.selectable_value(i, j + 1, *v);
            }
        });
}
impl Tableau {
    pub(super) fn indices(&self, d: &Dossier) -> Vec<usize> {
        let auteur = self.auteur.trim().to_lowercase();
        d.fils
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (self.vue == 0 || self.vue == f.initial.vue + 1)
                    && (self.priorite == 0 || self.priorite == f.initial.nature as usize + 1)
                    && (self.etat == 0 || f.ouvert() == (self.etat == 1))
                    && (self.decision == 0 || f.dernier() == DECISIONS[self.decision - 1])
                    && (auteur.is_empty()
                        || f.messages()
                            .any(|m| m.auteur.to_lowercase().contains(&auteur)))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub(super) fn choisir(&mut self, i: Option<usize>) {
        if self.index != i {
            self.index = i;
            self.motif.clear();
            self.reponse.clear();
            self.recherche = Recherche::default()
        }
    }
}
impl Interface {
    pub(super) fn filtres(&mut self, ui: &mut egui::Ui, d: &Dossier) {
        let t = &tr().relecture;
        ui.horizontal_wrapped(|ui| {
            self.bouton(ui, t.importer, Action::Importer);
            self.bouton(ui, t.corriger, Action::Corriger);
            let b = &mut self.tableau;
            ui.add(
                egui::TextEdit::singleline(&mut b.auteur)
                    .id_salt("auteur-cherche")
                    .hint_text(t.participant)
                    .desired_width(95.),
            );
            filtre(ui, t.nature, &mut b.priorite, &priorites());
            filtre(ui, t.etat, &mut b.etat, &[t.ouverts, t.clos]);
            filtre(ui, t.decision, &mut b.decision, &DECISIONS.map(etat));
            filtre(
                ui,
                t.vue,
                &mut b.vue,
                &d.vues.iter().map(|v| v.nom.as_str()).collect::<Vec<_>>(),
            );
            ui.toggle_value(&mut self.zoom, "100 %");
        });
        let b = &mut self.tableau;
        let liste = b.indices(d);
        if !b.index.is_some_and(|i| liste.contains(&i)) {
            b.choisir(liste.first().copied())
        }
        if let Some(i) = b.index {
            let n = liste.len();
            let pos = liste.iter().position(|v| *v == i).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{}/{}", pos + 1, n));
                let touche =
                    ui.input(|e| e.key_pressed(egui::Key::F6).then_some(e.modifiers.shift));
                if ui.button(t.precedent).clicked() || touche == Some(true) {
                    b.choisir(Some(liste[(pos + n - 1) % n]))
                }
                if ui.button(t.suivant).clicked() || touche == Some(false) {
                    b.choisir(Some(liste[(pos + 1) % n]))
                }
                egui::ComboBox::from_id_salt("retours")
                    .width(250.)
                    .selected_text(format!("{} · {}", i + 1, d.fils[i].initial.auteur))
                    .show_ui(ui, |ui| {
                        for k in liste {
                            let f = &d.fils[k];
                            let m = &f.initial;
                            if ui
                                .selectable_label(
                                    k == i,
                                    format!(
                                        "{} · {} · {} · {}",
                                        k + 1,
                                        m.auteur,
                                        etat(f.dernier()),
                                        m.texte.chars().take(56).collect::<String>()
                                    ),
                                )
                                .clicked()
                            {
                                b.choisir(Some(k))
                            }
                        }
                    });
            });
            if let Some(j) = b.index {
                self.vue = d.fils[j].initial.vue
            }
        }
    }
    pub(super) fn retours(&mut self, ui: &mut egui::Ui, d: &mut Dossier, c: &Partage) {
        let t = &tr().relecture;
        let Some(i) = self.tableau.index else {
            ui.label(if d.fils.is_empty() { t.vide } else { t.aucun });
            return;
        };
        let f = &d.fils[i];
        let v = &d.vues[self.vue];
        let b = &mut self.tableau;
        let mut action = None;
        ui.strong(format!("{} · {}", i + 1, v.nom));
        discussion(ui, f);
        ui.separator();
        if v.images.len() > f.version {
            if f.initial.zone.is_some() {
                let r = &mut b.recherche;
                if let Some(rx) = &r.rx {
                    match rx.try_recv() {
                        Ok((zones, incomplet)) => {
                            r.rx = None;
                            r.resultats = zones;
                            self.message = if r.resultats.is_empty() {
                                t.absent
                            } else {
                                t.choisir
                            }
                            .into();
                            if incomplet {
                                self.message.push(' ');
                                self.message.push_str(t.incomplet);
                            }
                        }
                        Err(mpsc::TryRecvError::Disconnected) => {
                            r.rx = None;
                            self.message = t.absent.into()
                        }
                        Err(mpsc::TryRecvError::Empty) => {
                            ui.spinner();
                            ui.weak(t.chercher);
                            ui.ctx()
                                .request_repaint_after(std::time::Duration::from_millis(100));
                        }
                    }
                }
                if !f.pret(v) && r.rx.is_none() && ui.button(t.suivi).clicked() {
                    let (n, z) = f.cible();
                    if let Some(z) = z {
                        let a = v.images[n - 1].clone();
                        let b = v.actuelle().clone();
                        let langue = c.langue_du_texte();
                        let (tx, rx) = mpsc::channel();
                        r.rx = Some(rx);
                        r.choisie = None;
                        r.resultats.clear();
                        std::thread::spawn(move || {
                            if let (Ok(a), Ok(b)) = (a.pixels(), b.pixels()) {
                                let lire = |image: &ImageRvba| {
                                    crate::lecture::lire_les_mots(image, langue.as_deref())
                                        .unwrap_or_default()
                                };
                                let anciens = lire(&a);
                                let nouveaux = lire(&b);
                                let _ = tx.send((
                                    propositions(z, &a, &b, &anciens, &nouveaux),
                                    anciens.is_empty() || nouveaux.is_empty(),
                                ));
                            }
                        });
                    }
                }
                if !r.resultats.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t.propositions);
                        for (j, z) in r.resultats.iter().enumerate() {
                            ui.selectable_value(&mut r.choisie, Some(*z), (j + 1).to_string());
                        }
                    });
                }
                ui.weak(t.manuel);
                if principal(ui, t.rattacher, r.choisie.is_some()) {
                    action = Some((Choix::Rattacher, r.choisie))
                }
            } else {
                ui.weak(t.toute);
            }
            if b.recherche.choisie.is_none()
                && f.pret(v)
                && f.ouvert()
                && ui.button(t.valider).clicked()
            {
                action = Some((Choix::Valider, None))
            }
            ui.separator();
        }
        ui.label(t.motif);
        ui.add(
            egui::TextEdit::multiline(&mut b.motif)
                .id_salt("motif")
                .desired_rows(2),
        );
        ui.horizontal_wrapped(|ui| {
            for (choix, label) in [
                (Choix::Accepter, t.accepter),
                (Choix::Refuser, t.refuser),
                (Choix::Reporter, t.reporter),
                (Choix::Preciser, t.preciser),
                (Choix::Rouvrir, t.rouvrir),
            ] {
                if ui.button(label).clicked() {
                    action = Some((choix, None))
                }
            }
        });
        ui.weak(t.requis);
        ui.collapsing(t.historique, |ui| historique(ui, f));
        let mut repondre = false;
        ui.collapsing(t.repondre, |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut b.signature)
                    .id_salt("signature")
                    .hint_text(t.participant),
            );
            ui.add(
                egui::TextEdit::multiline(&mut b.reponse)
                    .id_salt("reponse")
                    .hint_text(t.reponse)
                    .desired_rows(2),
            );
            repondre = ui
                .add_enabled(
                    f.pret(v) && !b.signature.trim().is_empty() && !b.reponse.trim().is_empty(),
                    egui::Button::new(t.repondre),
                )
                .clicked();
        });
        ui.weak(t.examen);
        let resultat = if repondre {
            d.repondre(
                i,
                disque::identifiant(),
                b.signature.clone(),
                b.reponse.clone(),
            )
        } else if let Some((choix, zone)) = action {
            d.decider(i, choix, zone, b.motif.clone())
        } else {
            return;
        };
        match resultat {
            Ok(()) => {
                if repondre {
                    b.reponse.clear()
                } else {
                    b.motif.clear()
                }
                b.recherche = Recherche::default();
                self.modifier(d);
                ui.ctx().request_repaint()
            }
            Err(e) => self.message = erreur(e),
        }
    }
}
