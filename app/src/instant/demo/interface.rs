use super::*;
use crate::{apparence, composants::bouton_principal, selection::texture};

fn temps(t: u64) -> String {
    (tr().instant.seconde)(t)
}
fn choix<T: PartialEq + Copy>(ui: &mut egui::Ui, v: &mut T, items: &[(T, &str)]) {
    ui.horizontal_wrapped(|ui| {
        for &(id, nom) in items {
            ui.selectable_value(v, id, nom);
        }
    });
}
impl Atelier {
    pub(in crate::instant) fn afficher_demo(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let mut d = std::mem::take(&mut self.demo);
        d.options.exemples = self.protege;
        let action = match d.afficher(ui, self, c) {
            Ok(action) => action,
            Err(e) => {
                if self.message != e {
                    self.message = e;
                    ui.ctx().request_repaint();
                }
                None
            }
        };
        self.demo = d;
        if let Some(action) = action {
            self.demander(action)
        }
    }
}
impl Demo {
    fn afficher(
        &mut self,
        ui: &mut egui::Ui,
        a: &mut Atelier,
        c: &Partage,
    ) -> Resultat<Option<Sortie>> {
        let t = &tr().demo;
        self.suivre(ui.ctx(), a)?;
        if self.panne {
            if ui.button(t.reessayer).clicked() {
                self.analyser()
            }
            return Ok(None);
        }
        if self.examen.is_some() || self.calcul.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.strong(if self.examen.is_some() {
                    t.detection
                } else {
                    t.encodage
                });
                if ui.button(t.annuler).clicked() {
                    self.calcul = None;
                    if self.examen.take().is_some() {
                        self.panne = true
                    }
                }
            });
            return Ok(None);
        }
        let Ok(plan) = self.plan(a) else {
            ui.label(t.hors);
            return Ok(None);
        };
        let prev = self.options.clone();
        let dernier = self
            .livraison
            .as_ref()
            .map_or(plan.duree, |l| *l.animation.temps.last().unwrap());
        if let Some(debut) = self.lecture {
            self.temps = (debut.elapsed().as_millis() as u64).min(dernier);
            if self.temps >= dernier {
                self.en_pause()
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(25))
            }
        }
        if let Some(indice) = self.selection.take() {
            let v = plan
                .vues
                .iter()
                .find(|v| v.indice >= indice)
                .unwrap_or_else(|| plan.vues.last().unwrap());
            self.temps = v.debut;
        }
        let controle = self.panneau == Panneau::Masques;
        let n = if let Some(l) = &self.livraison {
            l.animation
                .temps
                .partition_point(|&ms| ms <= self.temps)
                .saturating_sub(1)
                .min(plan.vues.len() - 1)
        } else {
            plan.vues
                .partition_point(|v| v.debut <= self.temps)
                .saturating_sub(1)
        };
        if !controle {
            a.courant = plan.vues[n].indice
        }
        let (w, h) = (ui.available_width(), ui.available_height());
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if self.livraison.is_some() {
                ui.strong(t.relu);
            } else {
                ui.strong(if self.options.guide { t.guide } else { t.vrai });
            }
            ui.label(format!(
                "{} · {} {} · {} {}",
                temps(dernier),
                plan.vues.len(),
                t.images,
                t.chronologie,
                temps(if controle {
                    a.film.vues()[a.courant].debut() - a.film.vues()[0].debut()
                } else {
                    plan.vues[n].source
                })
            ));
            if plan.ajout > 0 {
                ui.label(format!("{} +{}", t.supplement, temps(plan.ajout)));
            }
        });
        let large = w >= 720.;
        let droit = (w * 0.32).clamp(314., 382.);
        let hauteur = (h - 39.).max(260.);
        let gauche = if large { w - droit - 24. } else { w - 4. };
        let resultat = egui::ScrollArea::vertical()
            .id_salt("demo-ensemble")
            .show(ui, |ui| {
                let montrer =
                    |ui: &mut egui::Ui, demo: &mut Demo, a: &mut Atelier| -> Resultat<()> {
                        ui.vertical(|ui| {
                            ui.set_width(gauche);
                            demo.apercu(
                                ui,
                                a,
                                &plan,
                                n,
                                Vec2::new(
                                    gauche,
                                    if large {
                                        (hauteur - 164.).max(175.)
                                    } else {
                                        245.
                                    },
                                ),
                            )?;
                            demo.navigation(ui, a, &plan, n, dernier);
                            Ok(())
                        })
                        .inner
                    };
                if large {
                    ui.horizontal_top(|ui| -> Resultat<()> {
                        montrer(ui, self, a)?;
                        ui.separator();
                        ui.vertical(|ui| {
                            ui.set_width(droit - 9.);
                            self.inspecteur(ui, a, c, &plan, &mut action)
                        })
                        .inner
                    })
                    .inner
                } else {
                    montrer(ui, self, a)?;
                    ui.separator();
                    self.inspecteur(ui, a, c, &plan, &mut action)
                }
            })
            .inner;
        if self.options != prev {
            if self.options.incident != prev.incident {
                self.analyser()
            } else {
                self.modifier()
            }
            self.selection = Some(a.courant);
            a.message.clear();
            ui.ctx().request_repaint();
            action = None
        }
        resultat?;
        Ok(action)
    }

    fn apercu(
        &mut self,
        ui: &mut egui::Ui,
        a: &mut Atelier,
        plan: &Plan,
        n: usize,
        taille_dispo: Vec2,
    ) -> Resultat<()> {
        let masques = self.panneau == Panneau::Masques;
        let correction = masques || self.poser;
        let i = a.courant;
        let controle = self.controle.as_ref().ok_or(tr().demo.changer)?;
        let image = &a.film.vues()[i].image;
        let cle = if correction { usize::MAX - i } else { n };
        if self.texture.as_ref().is_none_or(|(j, _)| *j != cle) {
            let t = if let Some(l) = &self.livraison {
                texture(ui.ctx(), "demo", &l.animation.images[n])
            } else {
                let vue = if correction {
                    proteger(image, &controle.masques[i], None).map_err(erreur)?
                } else {
                    rendu::composer(&a.film, controle, &self.options, plan, n)?
                };
                texture(ui.ctx(), "demo", &vue)
            };
            self.texture = Some((cle, t))
        }
        let tex = &self.texture.as_ref().unwrap().1;
        let (cadre, _) = ui.allocate_exact_size(taille_dispo, Sense::hover());
        let j = apparence::jetons();
        ui.painter().rect_filled(cadre, 8., j.toile);
        let dim = tex.size_vec2();
        let k = ((cadre.width() - 14.) / dim.x)
            .min((cadre.height() - 14.) / dim.y)
            .max(0.01);
        let rect = Rect::from_center_size(cadre.center(), dim * k);
        ui.painter().image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::WHITE,
        );
        if !correction {
            return Ok(());
        }
        let rep = ui.interact(
            rect,
            ui.scope_id().with("demo-mask"),
            Sense::click_and_drag(),
        );
        if masques {
            if rep.drag_started() {
                self.debut = ui.input(|e| e.pointer.press_origin())
            }
            if let (Some(p), Some(q)) = (self.debut, rep.interact_pointer_pos()) {
                let zone = Rect::from_two_pos(p, q).intersect(rect);
                ui.painter()
                    .rect_stroke(zone, 2., Stroke::new(2., j.accent), StrokeKind::Inside);
                if rep.drag_stopped()
                    && let Some(r) = super::super::vue::rectangle(zone, rect, taille(image))
                {
                    if a.regle.masques.len() >= 32 {
                        return Err(tr().instant.limite.into());
                    }
                    a.regle.masques.push(r);
                    a.invalider();
                    self.analyser();
                    ui.ctx().request_repaint()
                }
            }
            if rep.drag_stopped() {
                self.debut = None
            }
        } else if rep.clicked()
            && let Some(p) = rep.interact_pointer_pos()
        {
            let point = [
                ((p.x - rect.min.x) / rect.width() * image.largeur() as f32) as u32,
                ((p.y - rect.min.y) / rect.height() * image.hauteur() as f32) as u32,
            ];
            let ms = a.film.vues()[i].debut();
            self.options.reperes.retain(|g| g.ms != ms);
            self.options.reperes.push(Geste {
                ms,
                point,
                clic: true,
                manuel: true,
            });
            self.poser = false;
        }
        Ok(())
    }

    fn navigation(&mut self, ui: &mut egui::Ui, a: &mut Atelier, p: &Plan, n: usize, fin: u64) {
        let t = &tr().demo;
        let s = &tr().instant;
        let revue = self.panneau == Panneau::Masques;
        let max = if revue {
            a.film.vues().len() - 1
        } else {
            p.vues.len() - 1
        };
        let i = if revue { a.courant } else { n };
        let mut choix = None;
        let mut jouer = false;
        if ui.is_enabled() && ui.ctx().memory(|m| m.focused().is_none()) {
            ui.input(|k| {
                if k.key_pressed(egui::Key::ArrowLeft) {
                    choix = Some(i.saturating_sub(1))
                }
                if k.key_pressed(egui::Key::ArrowRight) {
                    choix = Some((i + 1).min(max))
                }
                if k.key_pressed(egui::Key::Home) {
                    choix = Some(0)
                }
                if k.key_pressed(egui::Key::End) {
                    choix = Some(max)
                }
                jouer = k.key_pressed(egui::Key::Space);
            })
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("◀").clicked() {
                choix = Some(i.saturating_sub(1))
            }
            ui.label(format!("{} / {}", i + 1, max + 1));
            if ui.button("▶").clicked() {
                choix = Some((i + 1).min(max))
            }
            if !revue {
                if ui
                    .button(if self.lecture.is_some() {
                        t.pause
                    } else {
                        t.lecture
                    })
                    .clicked()
                    || jouer
                {
                    if self.lecture.is_some() {
                        self.en_pause()
                    } else {
                        if self.temps >= fin {
                            self.temps = 0
                        }
                        self.lecture = Some(Instant::now() - Duration::from_millis(self.temps));
                        self.poser = false;
                    }
                }
                ui.label(format!("{} / {}", temps(self.temps), temps(fin)));
            } else {
                ui.label(temps(a.film.vues()[i].debut() - a.film.vues()[0].debut()));
            }
        });
        if !revue {
            ui.spacing_mut().slider_width = (ui.available_width() - 6.).max(50.);
            if ui
                .add(egui::Slider::new(&mut self.temps, 0..=fin).show_value(false))
                .changed()
            {
                self.en_pause()
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (indice, role) in a.sequence.into_iter().zip([s.avant, s.incident, s.apres]) {
                if let Some(v) = indice
                    && ui.selectable_label(a.courant == v, role).clicked()
                {
                    choix = if revue {
                        Some(v)
                    } else {
                        p.vues.iter().position(|f| f.indice == v)
                    }
                }
            }
        });
        if let Some(idx) = choix {
            self.en_pause();
            if revue {
                a.courant = idx
            } else {
                self.temps = self
                    .livraison
                    .as_ref()
                    .map_or(p.vues[idx].debut, |l| l.animation.temps[idx])
            }
            ui.ctx().request_repaint()
        }
        let ecart = a.film.ecart_maximal();
        ui.weak(format!("{} · {}", t.mesure, temps(ecart)))
            .on_hover_text(t.aide);
    }

    fn inspecteur(
        &mut self,
        ui: &mut egui::Ui,
        a: &mut Atelier,
        c: &Partage,
        p: &Plan,
        action: &mut Option<Sortie>,
    ) -> Resultat<()> {
        let t = &tr().demo;
        let s = &tr().instant;
        if let Some(l) = self.livraison.as_ref() {
            let img = &l.animation.images[0];
            ui.heading(t.relu);
            ui.label(format!(
                "{} · {} × {} · {} {}",
                self.extension().to_uppercase(),
                img.largeur(),
                img.hauteur(),
                (tr().commun.centiemes)(l.animation.octets.len() as f32 / 1048576.),
                s.unite
            ));
            ui.label(format!("{} {}", l.animation.octets.len(), t.octets));
            ui.separator();
            if bouton_principal(ui, None, t.exporter, true, None, None).clicked() {
                *action = Some(Sortie::Animation)
            }
            if ui
                .add_enabled(!l.documents.is_empty(), egui::Button::new(t.lot))
                .clicked()
            {
                *action = Some(Sortie::DossierDemo)
            }
            if l.documents.is_empty() {
                ui.weak(t.trio);
            }
            if ui.button(t.original).clicked() {
                self.modifier();
                self.panneau = Panneau::Export;
            }
            return Ok(());
        }
        let avant = self.panneau;
        choix(
            ui,
            &mut self.panneau,
            &[
                (Panneau::Options, t.reglages),
                (Panneau::Masques, t.securite),
                (Panneau::Export, t.sorties),
            ],
        );
        if avant != self.panneau {
            self.en_pause();
            self.poser = false;
            self.texture = None;
            if avant == Panneau::Masques {
                self.selection = Some(a.courant)
            }
        }
        ui.separator();
        match self.panneau {
            Panneau::Options => {
                let o = &mut self.options;
                choix(ui, &mut o.guide, &[(false, t.vrai), (true, t.guide)]);
                if o.guide {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t.maintien);
                        ui.add(
                            egui::DragValue::new(&mut o.maintien)
                                .range(200..=5000)
                                .speed(20.)
                                .suffix(" ms"),
                        );
                    });
                }
                ui.label(format!("{} · {}", s.incident, temps(p.observee)));
                if ui.button(s.choix).clicked() {
                    o.incident = a.courant;
                    a.sequence = a.film.sequence(a.courant);
                    a.valide = false;
                }
                ui.separator();
                ui.label(t.cible);
                choix(
                    ui,
                    &mut o.grossissement,
                    &[(100, "100 %"), (150, "150 %"), (200, "200 %")],
                );
                if o.grossissement > 100
                    && self.controle.as_ref().is_some_and(|c| c.cible.is_none())
                    && !p
                        .vues
                        .iter()
                        .any(|v| v.indice == o.incident && v.geste.is_some())
                {
                    ui.weak(t.placer);
                }
                ui.separator();
                ui.checkbox(&mut o.curseur, t.curseur);
                ui.checkbox(&mut o.halo, t.halo);
                ui.checkbox(&mut o.trajet, t.trajet);
                ui.toggle_value(&mut self.poser, t.marquer);
                if self.poser {
                    self.en_pause();
                    ui.weak(t.placer);
                }
                let ms = a.film.vues()[a.courant].debut();
                if self.options.reperes.iter().any(|g| g.ms == ms) {
                    ui.strong(t.ajoute);
                    if ui.button(t.effacer).clicked() {
                        self.options.reperes.retain(|g| g.ms != ms)
                    }
                } else if a
                    .gestes
                    .iter()
                    .any(|g| a.film.index(g.ms) == Some(a.courant))
                {
                    ui.label(t.reel);
                }
            }
            Panneau::Masques => {
                ui.weak(t.protections);
                let Some(b) = self.controle.as_mut() else {
                    return Ok(());
                };
                if a.regle.masques.is_empty() {
                    ui.weak(t.aucun);
                }
                let nb = b.masques[a.courant]
                    .len()
                    .saturating_sub(a.regle.masques.len());
                ui.label(format!("{} · {}", t.supplementaires, nb));
                ui.strong(format!(
                    "{} · {}",
                    t.suspect,
                    b.a_revoir.len() - b.confirmes.len()
                ));
                ui.horizontal_wrapped(|ui| {
                    for &i in &b.a_revoir {
                        let prefixe = if b.confirmes.contains(&i) { "✓ " } else { "" };
                        if ui
                            .selectable_label(a.courant == i, format!("{}{}", prefixe, i + 1))
                            .clicked()
                        {
                            a.courant = i
                        }
                    }
                });
                if b.a_revoir.contains(&a.courant) {
                    let mut ok = b.confirmes.contains(&a.courant);
                    if ui.checkbox(&mut ok, t.confirmer).changed() {
                        b.confirmes.retain(|i| *i != a.courant);
                        if ok {
                            b.confirmes.push(a.courant)
                        }
                        self.modifier()
                    }
                }
                if !a.regle.masques.is_empty() && ui.button(s.retirer).clicked() {
                    a.regle.masques.pop();
                    a.invalider();
                    self.analyser()
                }
            }
            Panneau::Export => {
                let o = &mut self.options;
                choix(
                    ui,
                    &mut o.format,
                    &[(Format::Gif, "GIF"), (Format::Mp4, "MP4")],
                );
                ui.horizontal_wrapped(|ui| {
                    ui.label(t.largeur);
                    ui.add(
                        egui::DragValue::new(&mut o.largeur)
                            .range(96..=1920)
                            .speed(5.)
                            .suffix(" px"),
                    );
                });
                match o.format {
                    Format::Gif => {
                        ui.label(t.couleurs);
                        choix(
                            ui,
                            &mut o.couleurs,
                            &[(64, "64"), (128, "128"), (256, "256")],
                        );
                        ui.label(t.boucles);
                        choix(
                            ui,
                            &mut o.boucles,
                            &[(0, t.infini), (1, "1"), (3, "3"), (5, "5")],
                        );
                    }
                    Format::Mp4 => {
                        ui.label(t.qualite);
                        choix(
                            ui,
                            &mut o.qp,
                            &[(30, t.legere), (21, t.standard), (15, t.haute)],
                        );
                    }
                }
                ui.label(t.cadence);
                choix(
                    ui,
                    &mut o.pas,
                    &[
                        (0, t.tout),
                        (100, "10/s"),
                        (200, "5/s"),
                        (500, "2/s"),
                        (1000, "1/s"),
                    ],
                );
                ui.weak(t.preserver);
                ui.separator();
                let pret = self.controle.as_ref().is_some_and(Controle::pret);
                if !pret {
                    ui.label(t.changer);
                }
                if a.regle.masques.is_empty() {
                    ui.weak(t.aucun);
                }
                ui.add_enabled_ui(pret, |ui| {
                    ui.checkbox(&mut self.valide, t.valider);
                });
                if bouton_principal(ui, None, t.preparer, self.autorise(), None, None).clicked() {
                    self.preparer(ui.ctx(), c, a, self.plan(a)?)?;
                }
            }
        }
        Ok(())
    }
}
