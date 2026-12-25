use super::*;
fn etat(e: Etat) -> &'static str {
    let t = &tr().diffusion;
    match e {
        Etat::Figee => t.figee,
        Etat::Actuelle => t.actuelle,
        Etat::ARevoir => t.revoir,
        Etat::Absente => t.absente,
        Etat::Ambigue => t.ambigue,
        Etat::Deplacee => t.deplacee,
        Etat::Modifiee => t.modifiee,
    }
}
fn champ(ui: &mut egui::Ui, label: &str, valeur: &mut String) {
    ui.label(label);
    ui.add(
        egui::TextEdit::singleline(valeur)
            .id_salt(("diffusion", label))
            .desired_width(f32::INFINITY),
    );
}
impl Atelier {
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        if c.profils().confidentiel() {
            return false;
        }
        ui.visuals_mut().selection.stroke.color = crate::apparence::jetons().sur_accent;
        let t = &tr().diffusion;
        let mut retour = false;
        if let Some((a, Some(p))) = dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
            && let Err(e) = self.verifier(c).and_then(|_| self.choisir(a, p, c))
        {
            self.message = erreur(e)
        }
        if let Some(rx) = &self.attente {
            match rx.try_recv() {
                Ok(Ok(a)) => {
                    self.analyse = Some(a);
                    self.attente = None
                }
                Err(mpsc::TryRecvError::Empty) => ui
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100)),
                autre => {
                    self.attente = None;
                    self.message = erreur(if let Ok(Err(e)) = autre {
                        e
                    } else {
                        Refus::Source
                    })
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            retour = ui.button(t.retour).clicked();
            ui.heading(t.titre);
            ui.separator();
            ui.add_enabled_ui(self.dialogue.is_none(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (o, s) in [
                        (Onglet::Depot, t.sorties),
                        (Onglet::Actualiser, t.mise),
                        (Onglet::Journal, t.journal),
                    ] {
                        if ui.selectable_value(&mut self.onglet, o, s).changed() {
                            self.invalider();
                            if let Err(e) = self.actualiser_journal() {
                                self.message = erreur(e)
                            }
                        }
                    }
                })
            });
        });
        ui.separator();
        if self.verifier(c).is_err() {
            ui.label(t.protection);
            return !retour;
        }
        if !self.message.is_empty() {
            ui.strong(&self.message);
        }
        ui.add_enabled_ui(self.dialogue.is_none(), |ui| {
            if self.plan.is_none() && self.retrait.is_none() {
                ui.horizontal_wrapped(|ui| {
                    if self.onglet != Onglet::Journal && ui.button(t.ouvrir).clicked() {
                        self.ouvrir(Ouvrir::Source)
                    }
                    if self.onglet == Onglet::Actualiser && ui.button(t.corriger).clicked() {
                        self.ouvrir(Ouvrir::Correction)
                    }
                    if self.onglet == Onglet::Depot && self.destination.cible == Cible::Markdown {
                        if ui.button(t.article).clicked() {
                            self.ouvrir(Ouvrir::Document)
                        }
                    } else if ui.button(t.dossier).clicked() {
                        self.ouvrir(Ouvrir::Dossier)
                    }
                    if let Some(p) = &self.dossier {
                        ui.label(p.display().to_string())
                            .on_hover_text(t.dossier_choisi);
                        if ui.button(t.ouvrir_dossier).clicked()
                            && let Err(e) = plateforme::ouvrir_dossier(p)
                        {
                            self.message = e
                        }
                    }
                });
            }
            if self.exemple && self.onglet == Onglet::Actualiser && self.dossier.is_none() {
                ui.label(t.exemple);
            }
            if self.attente.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.lecture);
                });
            }
            if !self.copie.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if self.destination.cible == Cible::Markdown {
                            t.copier
                        } else {
                            t.copier_ticket
                        })
                        .clicked()
                    {
                        self.message = plateforme::copier_texte(ui.ctx(), &self.copie)
                            .map(|_| t.copie.into())
                            .unwrap_or_else(|e| e);
                    }
                    ui.monospace(&self.copie);
                });
            }
            ui.separator();
            let h = ui.available_height().max(120.);
            if self.onglet == Onglet::Journal {
                egui::ScrollArea::vertical()
                    .id_salt("lot-history")
                    .show(ui, |ui| {
                        if let Err(e) = self.journal(ui, c) {
                            self.message = erreur(e)
                        }
                    });
            } else if ui.available_width() > 760. {
                ui.columns(2, |colonnes| {
                    egui::ScrollArea::vertical()
                        .id_salt("lot-preview")
                        .max_height(h)
                        .show(&mut colonnes[0], |ui| self.images(ui, h));
                    egui::ScrollArea::vertical()
                        .id_salt(("lot-controls", self.plan.is_some()))
                        .max_height(h)
                        .show(&mut colonnes[1], |ui| self.options(ui, c));
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt(("lot-narrow", self.plan.is_some()))
                    .show(ui, |ui| {
                        self.images(ui, h.min(460.));
                        self.options(ui, c)
                    });
            }
        });
        !retour
    }
    fn images(&mut self, ui: &mut egui::Ui, h: f32) {
        let t = &tr().diffusion;
        let double = self.onglet == Onglet::Actualiser;
        let _ = self.rendu();
        let hauteur = if double { h / 2. } else { h };
        for n in (if double { 0 } else { 1 })..=1 {
            let Some(i) = (if n == 0 {
                self.source.as_ref().map(|s| &s.pixels)
            } else {
                self.rendu.as_ref().map(|(_, i)| i)
            }) else {
                continue;
            };
            let label = if !double {
                t.presentation
            } else if n == 0 {
                t.avant
            } else {
                t.apres
            };
            ui.horizontal_wrapped(|ui| {
                ui.strong(label);
                ui.weak(format!("{} × {} px", i.largeur(), i.hauteur()))
                    .on_hover_text(t.taille);
            });
            let tex = self.textures[n].get_or_insert_with(|| texture(ui.ctx(), "diffusion", i));
            let k = ((ui.available_width() - 12.).max(40.) / i.largeur() as f32)
                .min((hauteur - 56.).max(90.) / i.hauteur() as f32)
                .min(1.5);
            let taille = egui::vec2(i.largeur() as f32 * k, i.hauteur() as f32 * k);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - taille.x) * 0.5).max(0.));
                ui.image((tex.id(), taille))
            });
            ui.add_space(8.);
        }
        if !self.connus.is_empty() {
            ui.collapsing(t.liens, |ui| {
                for p in &self.connus {
                    ui.label(p.display().to_string());
                }
            });
        }
    }
    fn options(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let r = if self.plan.is_some() {
            self.controle(ui, c)
        } else {
            self.reglages(ui, c)
        };
        if let Err(e) = r {
            if matches!(e, Refus::Conflit | Refus::Source) {
                self.invalider()
            }
            self.message = erreur(e)
        }
    }
    fn reglages(&mut self, ui: &mut egui::Ui, c: &Partage) -> Bilan<()> {
        let t = &tr().diffusion;
        let actualiser = self.onglet == Onglet::Actualiser;
        if !actualiser {
            ui.strong(t.cible);
            ui.horizontal_wrapped(|ui| {
                for cible in [Cible::Markdown, Cible::GitLab, Cible::GitHub, Cible::Jira] {
                    if ui
                        .selectable_value(&mut self.destination.cible, cible, cible.nom())
                        .changed()
                    {
                        self.copie.clear();
                        self.complement = false;
                    }
                }
            });
            if self.destination.cible != Cible::Markdown {
                ui.checkbox(&mut self.complement, t.preuve);
            } else if let Some(p) = &self.document {
                ui.monospace(p.display().to_string());
            }
            champ(ui, t.libelle, &mut self.description);
        }
        champ(ui, t.nom, &mut self.destination.nom);
        ui.horizontal_wrapped(|ui| {
            for (s, label) in [
                (Style::Simple, t.simple),
                (Style::Cadre, t.cadre),
                (Style::Compact, t.compact),
            ] {
                ui.selectable_value(&mut self.destination.style, s, label);
            }
        });
        ui.collapsing(t.favoris, |ui| {
            if ui
                .add_enabled(self.dossier.is_some(), egui::Button::new(t.garder))
                .clicked()
                && let Err(e) = self.favori(None)
            {
                self.message = erreur(e)
            }
            for (n, (base, d)) in self.favoris.clone().into_iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(format!(
                            "{} · {} · {}",
                            base.display(),
                            d.nom,
                            d.cible.nom()
                        ))
                        .clicked()
                    {
                        if let Err(e) = self.choisir(Ouvrir::Dossier, base, c) {
                            self.message = erreur(e)
                        } else {
                            self.destination = d;
                            self.complement = false;
                        }
                    }
                    if ui.small_button(t.oublier).clicked()
                        && let Err(e) = self.favori(Some(n))
                    {
                        self.message = erreur(e)
                    }
                });
            }
        });
        ui.separator();
        let mut ok = self.source.is_some() && self.dossier.is_some();
        if actualiser {
            ok &= self.correction.is_some();
            ui.weak(t.technique);
            if ui
                .add_enabled(
                    ok && self.attente.is_none(),
                    egui::Button::new(if self.analyse.is_some() {
                        t.relire
                    } else {
                        t.rechercher
                    }),
                )
                .clicked()
            {
                self.rechercher(c)?;
            }
            if let Some(a) = &mut self.analyse {
                ok &= usages(ui, a, &mut self.rang);
            } else {
                return Ok(());
            }
        } else {
            ok &= !self.description.trim().is_empty()
                && (self.destination.cible != Cible::Markdown || self.document.is_some());
            ui.weak(t.sortie);
        }
        ui.add_space(6.);
        if principal(ui, t.preparer, ok) {
            self.preparer()?
        }
        Ok(())
    }
    fn controle(&mut self, ui: &mut egui::Ui, c: &Partage) -> Bilan<()> {
        let t = &tr().diffusion;
        let plan = self.plan.as_ref().ok_or(Refus::Choix)?;
        ui.heading(t.lot);
        ui.label(plan.base.display().to_string());
        for (f, b) in &plan.fichiers {
            ui.strong(f.display().to_string());
            if self.onglet == Onglet::Actualiser && f.extension().is_some_and(|s| s == "md") {
                let contenu = std::str::from_utf8(b).map_err(|_| Refus::Texte)?;
                ui.collapsing(format!("{} · {}", t.nouveau_texte, f.display()), |ui| {
                    ui.label(contenu);
                });
            }
        }
        if !plan.apercu.is_empty() {
            ui.monospace(&plan.apercu);
        }
        if let Some(a) = &self.analyse {
            for u in a.inv.usages.iter().filter(|u| u.choisi) {
                ui.separator();
                ui.strong(format!(
                    "{} · {} {}",
                    u.document.display(),
                    t.ligne,
                    u.reference.ligne
                ));
                ui.weak(format!("{} · {}", t.ancien, u.image.display()));
                let png = plan
                    .fichiers
                    .keys()
                    .find(|f| {
                        f.parent() == u.document.parent()
                            && f.extension().is_some_and(|s| s == "png")
                    })
                    .and_then(|f| f.file_name()?.to_str())
                    .ok_or(Refus::Source)?;
                let texte = &a.inv.documents[&u.document];
                let lien = balise(texte, &u.reference, png, &u.alt)?;
                ui.label(format!("{} · {lien}", t.remplacer));
                if !u.legende.is_empty() {
                    ui.label(&u.legende);
                }
            }
        }
        ui.separator();
        ui.label(t.alerte);
        ui.checkbox(&mut self.accord, t.verifier);
        let mut r = Ok(());
        ui.horizontal_wrapped(|ui| {
            if principal(ui, t.appliquer, self.accord) {
                r = self.appliquer(c);
            }
            if ui.button(t.modifier).clicked() {
                self.plan = None;
                self.accord = false;
                self.message.clear()
            }
        });
        r
    }
    fn journal(&mut self, ui: &mut egui::Ui, c: &Partage) -> Bilan<()> {
        let t = &tr().diffusion;
        let Some(p) = &self.dossier else {
            ui.label(t.choix);
            return Ok(());
        };
        if self.historique.is_empty() {
            ui.label(t.vide);
            return Ok(());
        }
        ui.weak(t.conserver);
        let mut fin = None;
        for (id, j) in &self.historique {
            ui.separator();
            let action = match j.operation.as_str() {
                "depot" => t.deposer,
                "revision" => t.revision,
                "ticket" => t.ticket,
                _ => t.complement,
            };
            let date = chrono::DateTime::from_timestamp_millis(j.date as i64)
                .map(|d| {
                    let d = d.with_timezone(&chrono::Local);
                    format!("{} {}", d.date_naive(), d.format("%R"))
                })
                .unwrap_or_default();
            ui.strong(format!("{date} · {action} · {}", &id[..8]));
            for f in j.crees.keys() {
                ui.label(f.display().to_string());
            }
            if j.annule {
                ui.weak(t.retire);
                continue;
            }
            if let Some((courant, visa)) = &self.retrait {
                if courant == id {
                    ui.label(t.precaution);
                    if principal(ui, t.confirmer, true) {
                        fin = Some((id.clone(), visa.clone()));
                    }
                    if ui.button(t.modifier).clicked() {
                        self.retrait = None
                    }
                }
            } else if ui.button(t.annuler).clicked() {
                self.retrait = Some((id.clone(), disque::annuler(p, &self.prive, id, None)?));
            }
        }
        if let Some((id, visa)) = fin {
            self.retirer(c, &id, &visa)?
        }
        Ok(())
    }
}
fn usages(ui: &mut egui::Ui, a: &mut Analyse, n: &mut usize) -> bool {
    let t = &tr().diffusion;
    let total = a.inv.usages.len();
    if a.inv.ignores != 0 {
        ui.weak(format!("{} · {}", t.ignores, a.inv.ignores));
    }
    if total == 0 {
        ui.label(t.aucun);
        return false;
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button(t.precedent).clicked() {
            *n = (*n + total - 1) % total
        }
        ui.label(format!("{}/{total}", *n + 1));
        if ui.button(t.suivant).clicked() {
            *n = (*n + 1) % total
        }
        egui::ComboBox::from_id_salt("uses")
            .selected_text(a.inv.usages[*n].document.display().to_string())
            .show_ui(ui, |ui| {
                for (j, u) in a.inv.usages.iter().enumerate() {
                    ui.selectable_value(
                        n,
                        j,
                        format!(
                            "{} · {} {} · {}",
                            u.document.display(),
                            t.ligne,
                            u.reference.ligne,
                            etat(u.etat)
                        ),
                    );
                }
            });
    });
    let u = &mut a.inv.usages[*n];
    ui.strong(format!(
        "{} · {} {}",
        u.document.display(),
        t.ligne,
        u.reference.ligne
    ));
    ui.label(format!("{} · {}", etat(u.etat), u.image.display()));
    if let Some(f) = &u.retrouvee {
        ui.label(f.display().to_string());
    }
    if !matches!(u.etat, Etat::Figee | Etat::Actuelle) {
        if u.etat != Etat::ARevoir && ui.checkbox(&mut u.rattache, t.rattacher).changed() {
            u.choisi = false
        }
        let avant = u.reference.legende(&a.inv.documents[&u.document]);
        ui.weak(format!("{} · {} {}", t.avant_texte, u.reference.alt, avant));
        let prop = suggestion(&a.mots[0], &a.mots[1], &format!("{} {}", u.alt, u.legende));
        if let Some((ancien, nouveau)) = prop {
            ui.strong(format!("{} · {ancien} → {nouveau}", t.suggestion));
            if ui.button(t.accepter).clicked() {
                u.alt = u.alt.replace(&ancien, &nouveau);
                u.legende = u.legende.replace(&ancien, &nouveau);
                u.choisi = false;
            }
        } else if a.mots.iter().any(Vec::is_empty) {
            ui.weak(t.indisponible);
        }
        let avant = (u.alt.clone(), u.legende.clone());
        champ(ui, t.alt, &mut u.alt);
        if u.reference.contexte.is_some() {
            champ(ui, t.legende, &mut u.legende)
        }
        if avant.0 != u.alt || avant.1 != u.legende {
            u.choisi = false
        }
        ui.add_enabled_ui(u.permis(), |ui| {
            ui.checkbox(&mut u.choisi, t.inclure);
        });
    } else {
        ui.label(&u.alt);
    }
    let retenus = a.inv.usages.iter().filter(|u| u.choisi).count();
    ui.strong(format!("{} · {retenus}", t.retenus));
    retenus > 0
}
