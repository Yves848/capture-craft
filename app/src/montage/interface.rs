use super::*;
use crate::{
    actualisation::Issue,
    apparence,
    bibliotheque::Bibliotheque,
    composants,
    dialogues::{self, Demande, Place},
    modele::nom_outil,
};
use egui::{
    Button, Frame, Key, Rect, RichText, ScrollArea, Sense, Ui, ViewportCommand, WindowLevel, vec2,
};

fn principal(ui: &mut Ui, texte: &str, permis: bool) -> bool {
    composants::bouton_principal(ui, None, texte, permis, None, None).clicked()
}

impl Atelier {
    fn dialogue(&mut self, demande: Demande, suite: Fichier) {
        self.fichier = Some(Dialogue::nouveau(demande, suite));
    }
    fn basculer(&mut self, ctx: &egui::Context) {
        let (minimum, taille, niveau) = if let Some(t) = self.flottant.take() {
            (
                vec2(apparence::mesures().largeur_min_editeur, 420.),
                t,
                WindowLevel::Normal,
            )
        } else {
            self.flottant = Some(ctx.content_rect().size());
            (vec2(318., 300.), vec2(360., 480.), WindowLevel::AlwaysOnTop)
        };
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(minimum));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(taille));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(niveau));
        ctx.request_repaint();
    }

    fn historique(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        if ui
            .add_enabled(!self.avant.is_empty(), Button::new(t.annuler))
            .clicked()
        {
            self.annuler(false);
        }
        if ui
            .add_enabled(!self.apres.is_empty(), Button::new(t.retablir))
            .clicked()
        {
            self.annuler(true);
        }
    }

    fn sources(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        if principal(ui, t.capture, true) {
            self.demande = true;
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
        let choix = |titre| Demande::ouvrir(titre, t.filtre, &["png", "json"]);
        if ui.button(t.bibliotheque).clicked() {
            match Bibliotheque::du_systeme() {
                Ok(b) => self.dialogue(
                    choix(t.bibliotheque).depuis(Some(b.racine())),
                    Fichier::Source,
                ),
                Err(e) => self.message = e,
            }
        }
        if ui.button(t.fichier).clicked() {
            self.dialogue(choix(t.fichier), Fichier::Source);
        }
        if ui.button(t.coller).clicked() {
            self.ajouter(disque::coller().map(|p| vec![p]));
        }
    }

    fn barre(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        let plein = !self.projet.pieces.is_empty();
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.retour).clicked() {
                self.demander_fermeture();
            }
            ui.heading(t.titre);
            let mut nom = self.projet.nom.clone();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut nom)
                        .id_salt("nom-du-montage")
                        .char_limit(80)
                        .desired_width(172.)
                        .hint_text(t.nommer),
                )
                .changed()
            {
                // Le nom n’est pas dessiné dans le PNG.
                let apercu = self.apercu.take();
                self.modifier(|e| e.nom = nom);
                self.apercu = apercu;
            }
            if ui.button(t.ouvrir).clicked() {
                self.quitter = Some(Quitter::Ouvrir);
            }
            ui.add_enabled_ui(
                !self.prive && plein && !self.projet.nom.trim().is_empty(),
                |ui| {
                    ui.menu_button(t.sauver, |ui| {
                        ui.set_max_width(320.);
                        ui.label(t.sources);
                        if ui.button(t.confirmer).clicked() {
                            let nom: String = self
                                .projet
                                .nom
                                .chars()
                                .map(|c| {
                                    if c.is_alphanumeric() || c == '-' || c == ' ' {
                                        c
                                    } else {
                                        '_'
                                    }
                                })
                                .collect();
                            let mut d = Demande::enregistrer(
                                t.session,
                                &format!("{nom}.ccmontage"),
                                t.session,
                            );
                            d.filtre = Some((t.session.into(), &["ccmontage"]));
                            self.dialogue(d, Fichier::Projet);
                            ui.close();
                        }
                    });
                },
            );
            if principal(ui, t.sortie, plein) {
                self.sortie = true;
                self.outil = None;
                self.apercu = None;
                self.verifie = false;
                self.message.clear();
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            self.sources(ui);
            if ui.button(t.flotter).clicked() {
                self.basculer(ui.ctx());
            }
            ui.separator();
            self.historique(ui);
        });
    }

    fn mouvement(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        let n = self.projet.pieces.len();
        let k = self.projet.active;
        let ctx = ui.ctx().clone();
        let touche = |cle| ctx.input(|i| i.modifiers.alt && i.key_pressed(cle));
        if ui.add_enabled(k > 0, Button::new(t.haut)).clicked() || k > 0 && touche(Key::ArrowUp) {
            self.modifier(|e| e.deplacer(k - 1));
        } else if ui.add_enabled(k + 1 < n, Button::new(t.bas)).clicked()
            || k + 1 < n && touche(Key::ArrowDown)
        {
            self.modifier(|e| e.deplacer(k + 1));
        }
        if ui
            .add_enabled(n < montage::MAX_PIECES, Button::new(t.dupliquer))
            .clicked()
        {
            self.modifier(|e| {
                let mut p = e.pieces[e.active].clone();
                if e.mode == Disposition::Libre {
                    p.style.position = p.style.position.map(|x| x + 24);
                }
                e.active += 1;
                e.pieces.insert(e.active, p);
            });
        }
        if ui.button(t.retirer).clicked() {
            self.modifier(|e| {
                e.pieces.remove(e.active);
                e.active = e.active.min(e.pieces.len().saturating_sub(1));
            });
        }
    }

    fn plateau(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        let j = apparence::jetons();
        let n = self.projet.pieces.len();
        ui.strong(format!("{}    {}", t.plateau, n))
            .on_hover_text(t.ordre);
        self.vignettes
            .retain(|(v, _)| self.projet.pieces.iter().any(|p| Arc::ptr_eq(&p.prise, v)));
        let reste = if self.flottant.is_some() { 46. } else { 205. };
        let hauteur = (ui.available_height() - reste).max(85.);
        ScrollArea::vertical()
            .id_salt("liste-montage")
            .max_height(hauteur)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, p) in self.projet.pieces.iter().enumerate() {
                    let (r, rep) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 57.),
                        Sense::click_and_drag(),
                    );
                    if rep.clicked() || rep.drag_started() {
                        self.projet.active = i;
                    }
                    if rep.drag_started() {
                        self.glisse = Some(i);
                    }
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let actif = self.projet.active == i;
                    let fond = if actif {
                        j.choisi
                    } else if rep.hovered() {
                        j.survol
                    } else {
                        j.toile
                    };
                    let peintre = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    peintre.rect_filled(r, 6., fond);
                    if self.glisse.is_some() && rep.contains_pointer() {
                        peintre.hline(r.x_range(), r.top(), (2., j.accent));
                    }
                    if !self.vignettes.iter().any(|(v, _)| Arc::ptr_eq(v, &p.prise))
                        && let Ok(image) = p.image()
                    {
                        let im = crate::apercus::reduire_lisse(&image, [132, 88]);
                        let col = egui::ColorImage::from_rgba_unmultiplied(
                            [im.largeur() as usize, im.hauteur() as usize],
                            im.octets(),
                        );
                        self.vignettes.push((
                            p.prise.clone(),
                            ui.ctx().load_texture("montage", col, Default::default()),
                        ));
                    }
                    if let Some((_, tex)) = self
                        .vignettes
                        .iter()
                        .find(|(v, _)| Arc::ptr_eq(v, &p.prise))
                    {
                        let s = tex.size_vec2();
                        let k = (60. / s.x).min(42. / s.y);
                        peintre.image(
                            tex.id(),
                            Rect::from_center_size(r.left_center() + vec2(38., 0.), s * k),
                            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                            egui::Color32::WHITE,
                        );
                    }
                    let z = p.prise.document.zone_gardee();
                    let titre = if p.legende.is_empty() {
                        t.extrait
                    } else {
                        &p.legende
                    };
                    let texte = |y, s: String, taille, c| {
                        peintre.text(
                            r.left_center() + vec2(78., y),
                            egui::Align2::LEFT_CENTER,
                            s,
                            egui::FontId::proportional(taille),
                            c,
                        )
                    };
                    texte(-9., format!("{:02}   {}", i + 1, titre), 14., j.texte);
                    texte(
                        10.,
                        format!("{} × {}", z.largeur, z.hauteur),
                        12.,
                        if actif { j.texte } else { j.texte_second },
                    );
                    if rep.contains_pointer()
                        && ui.input(|i| i.pointer.any_released())
                        && let Some(de) = self.glisse.take()
                        && de != i
                    {
                        self.modifier(|e| {
                            e.active = de;
                            e.deplacer(i);
                        });
                        break;
                    }
                }
            });
        if ui.input(|i| i.pointer.any_released()) {
            self.glisse = None;
        }
        if n > 0 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().button_padding.x = 5.;
                self.mouvement(ui)
            });
        }
        if self.flottant.is_some() || self.projet.pieces.is_empty() {
            return;
        }
        ui.separator();
        let k = self.projet.active;
        let mut legende = self.projet.pieces[k].legende.clone();
        if ui
            .add(
                egui::TextEdit::singleline(&mut legende)
                    .id_salt("legende-de-l-image")
                    .char_limit(100)
                    .desired_width(ui.available_width())
                    .hint_text(t.legende),
            )
            .changed()
        {
            self.modifier(|e| e.pieces[k].legende = legende);
        }
        ui.horizontal_wrapped(|ui| {
            let mut s = self.projet.pieces[k].style;
            ui.label(t.taille);
            ui.add(
                egui::DragValue::new(&mut s.taille)
                    .range(10..=300)
                    .suffix("%"),
            );
            ui.label(t.bord);
            ui.add(egui::DragValue::new(&mut s.bord).range(0..=16));
            ui.checkbox(&mut s.ombre, t.ombre);
            if s != self.projet.pieces[k].style {
                self.modifier(|e| e.pieces[k].style = s);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(self.outil.is_some(), t.editer)
                .clicked()
            {
                self.outil = if self.outil.is_some() {
                    None
                } else {
                    Some(Outil::Fleche)
                };
            }
            if ui.button(t.reprendre).clicked() {
                let mut a = Actualisation::nouvelle((*self.projet.pieces[k].prise).clone());
                a.titre = Some(format!("{} · {:02}", t.reprendre, k + 1));
                self.reprise = Some(a);
                self.verifie = false;
            }
        });
        let versions = &self.projet.pieces[k].versions;
        if versions.is_empty() {
            ui.weak(t.aucune);
        } else {
            let mut restaurer = None;
            ui.menu_button(format!("{} ({})", t.precedent, versions.len()), |ui| {
                for (i, p) in versions.iter().enumerate() {
                    let z = p.document.zone_gardee();
                    if ui
                        .button(format!(
                            "{} {} · {} × {} · {}",
                            t.restaurer,
                            i + 1,
                            z.largeur,
                            z.hauteur,
                            p.document.annotations.len()
                        ))
                        .clicked()
                    {
                        restaurer = Some(i);
                        ui.close();
                    }
                }
            });
            if let Some(i) = restaurer {
                self.restaurer(i);
            }
        }
    }

    fn reglages(&mut self, ui: &mut Ui) {
        let t = &tr().montage;
        ui.horizontal_wrapped(|ui| {
            if self.outil.is_some() && !self.projet.pieces.is_empty() {
                for o in [
                    Outil::Selection,
                    Outil::Fleche,
                    Outil::Ellipse,
                    Outil::Rectangle,
                    Outil::Masque,
                    Outil::Rogner,
                ] {
                    ui.selectable_value(&mut self.outil, Some(o), nom_outil(o));
                }
                let p = &self.projet.pieces[self.projet.active];
                if ui
                    .add_enabled(p.prise.document.rognage.is_some(), Button::new(t.entier))
                    .clicked()
                {
                    let mut v = (*p.prise).clone();
                    v.document.rognage = None;
                    self.remplacer(v);
                }
                if ui.button(t.fin).clicked() {
                    self.outil = None;
                }
            } else {
                ui.strong(t.disposition);
                for (mode, nom) in [
                    (Disposition::Colonne, t.colonne),
                    (Disposition::Ligne, t.ligne),
                    (Disposition::Grille, t.grille),
                    (Disposition::Libre, t.libre),
                ] {
                    let texte = RichText::new(nom).color(apparence::jetons().texte);
                    if ui
                        .selectable_label(self.projet.mode == mode, texte)
                        .clicked()
                        && self.projet.mode != mode
                    {
                        let positions = self.apercu.as_ref().map(|a| a.plan.cadres.clone());
                        self.modifier(|e| {
                            if mode == Disposition::Libre
                                && let Some(zones) = positions
                            {
                                for (p, r) in e.pieces.iter_mut().zip(zones) {
                                    p.style.position = [r.x - e.espace, r.y - e.espace];
                                }
                            }
                            e.mode = mode;
                        });
                    }
                }
                let mut espace = self.projet.espace;
                ui.label(t.espace);
                if ui
                    .add(egui::DragValue::new(&mut espace).range(0..=160))
                    .changed()
                {
                    self.modifier(|e| e.espace = espace);
                }
            }
            if ui
                .button(if self.zoom { t.ajuster } else { t.zoom })
                .clicked()
            {
                self.zoom = !self.zoom;
            }
        });
        if self.outil.is_some() {
            ui.label(t.glisser);
        } else if self.projet.mode == Disposition::Libre {
            ui.label(t.reperes);
        }
    }

    fn zone(&mut self, ui: &mut Ui, c: &Partage) {
        Frame::new()
            .fill(apparence::jetons().toile)
            .inner_margin(14.)
            .show(ui, |ui| {
                ScrollArea::both()
                    .id_salt("toile-montage")
                    .auto_shrink([false, false])
                    .scroll_source(egui::scroll_area::ScrollSource {
                        drag: egui::scroll_area::ScrollSource::NONE.drag,
                        ..Default::default()
                    })
                    .show(ui, |ui| self.toile(ui, c));
            });
    }

    fn livraison(&mut self, ui: &mut Ui, c: &Partage) {
        let t = &tr().montage;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.modifier).clicked() {
                self.sortie = false;
                self.verifie = false;
                self.apercu = None;
                return;
            }
            ui.heading(t.sortie);
            if let Some(a) = &self.apercu {
                ui.label(format!("{} × {}", a.plan.largeur, a.plan.hauteur));
            }
            if ui
                .button(if self.zoom { t.ajuster } else { t.zoom })
                .clicked()
            {
                self.zoom = !self.zoom;
            }
        });
        if !self.sortie {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled(
                self.apercu.is_some() && !self.prive,
                egui::Checkbox::new(&mut self.verifie, t.controle),
            );
            let permis = self.livrable(c);
            if ui.add_enabled(permis, Button::new(t.copier)).clicked() {
                self.message = self
                    .copier(ui.ctx(), c)
                    .err()
                    .unwrap_or_else(|| t.copie.into());
            }
            if principal(ui, t.image, permis) {
                self.dialogue(
                    Demande::enregistrer(t.image, "montage.png", "png"),
                    Fichier::Image,
                );
            }
            if ui.add_enabled(permis, Button::new(t.separes)).clicked() {
                self.dialogue(Demande::dossier(t.separes), Fichier::Separes);
            }
        });
        self.zone(ui, c);
    }

    fn revoir_illustration(&mut self, ui: &mut Ui) {
        let Some((mut p, mut vue)) = self.a_revoir.take() else {
            return;
        };
        let t = &tr().illustration;
        ui.heading(t.titre);
        ui.label(t.revoir);
        let place = vec2(
            ui.available_width(),
            (ui.available_height() - 170.).max(60.),
        );
        let resultat = vue.montrer(ui, &p, None, place, false);
        if let Err(e) = &resultat {
            ui.label(e);
        }
        let Some(mut dessin) = p.document.illustration.take() else {
            return;
        };
        ScrollArea::vertical().max_height(90.).show(ui, |ui| {
            for forme in &mut dessin.objets {
                let mut ok = !forme.a_revoir;
                if ui
                    .checkbox(&mut ok, format!("{} · {}", t.verifier, forme.id))
                    .changed()
                {
                    forme.a_revoir = !ok;
                }
            }
        });
        let mut accepte = false;
        let mut annule = false;
        ui.horizontal_wrapped(|ui| {
            annule = ui.button(tr().commun.annuler).clicked();
            accepte = principal(
                ui,
                tr().montage.valider,
                resultat.is_ok() && dessin.objets.iter().all(|o| !o.a_revoir),
            );
        });
        if annule {
            return;
        }
        if accepte && dessin.valider(&p.document).is_ok() {
            p.document.illustration = Some(dessin);
            self.remplacer(p);
        } else {
            p.document.illustration = Some(dessin);
            self.a_revoir = Some((p, vue));
        }
    }

    pub fn afficher(&mut self, ui: &mut Ui, c: &Partage) -> bool {
        let t = &tr().montage;
        self.prive |= c.profils().confidentiel();
        if self.generation != c.generation() {
            self.generation = c.generation();
            self.verifie = false;
            self.apercu = None;
        }
        if self.a_revoir.is_some() {
            self.revoir_illustration(ui);
            return true;
        }
        if let Some(a) = &mut self.reprise {
            if let Some(issue) = a.afficher(ui, c) {
                self.reprise = None;
                if let Issue::Accepter(p) = issue {
                    self.remplacer(p);
                }
            }
            return true;
        }
        if let Some((suite, Some(p))) =
            dialogues::suivre(&mut self.fichier, ui.ctx(), Place::Fenetre)
        {
            let fichier = match suite {
                Fichier::Projet => p.with_extension("ccmontage"),
                Fichier::Image => p.with_extension("png"),
                _ => p,
            };
            if let Err(e) = self.traiter(suite, &fichier, c) {
                self.message = e;
            }
        }
        if self.fichier.is_some() {
            ui.disable();
        }
        if let Some(q) = self.quitter {
            if self.modifie && !self.abandon_confirme {
                ui.add_space(24.);
                ui.heading(t.abandon);
                ui.horizontal_wrapped(|ui| {
                    if principal(ui, t.rester, true) {
                        self.quitter = None;
                    }
                    if ui.button(t.abandonner).clicked() {
                        self.abandon_confirme = true;
                    }
                });
                return true;
            }
            self.quitter = None;
            self.abandon_confirme = false;
            if q == Quitter::Retour {
                if self.flottant.is_some() {
                    self.basculer(ui.ctx());
                }
                return false;
            }
            self.dialogue(
                Demande::ouvrir(t.ouvrir, t.session, &["ccmontage"]),
                Fichier::Ouvrir,
            );
        }
        ui.spacing_mut().item_spacing = vec2(7., 7.);
        ui.spacing_mut().button_padding = vec2(9., 5.);
        if self.prive {
            ui.colored_label(apparence::jetons().lien, t.prive);
        }
        if !self.message.is_empty() {
            ui.label(RichText::new(&self.message).strong());
        }
        if self.flottant.is_some() {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.agrandir).clicked() {
                    self.basculer(ui.ctx());
                }
                ui.strong(&self.projet.nom);
            });
            ui.horizontal_wrapped(|ui| self.sources(ui));
            self.plateau(ui);
        } else if self.sortie {
            self.livraison(ui, c);
        } else {
            self.barre(ui);
            ui.separator();
            ui.horizontal_top(|ui| {
                let largeur = (ui.available_width() * 0.32).clamp(280., 348.);
                ui.allocate_ui_with_layout(
                    vec2(largeur, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(largeur);
                        ScrollArea::vertical()
                            .id_salt("plateau-montage")
                            .show(ui, |ui| self.plateau(ui));
                    },
                );
                ui.separator();
                ui.vertical(|ui| {
                    self.reglages(ui);
                    self.zone(ui, c);
                });
            });
        }
        true
    }
}
