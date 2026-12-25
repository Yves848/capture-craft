use super::*;
use crate::{composants::bouton_principal, selection::texture};
fn principal(ui: &mut egui::Ui, texte: &str, permis: bool) -> bool {
    bouton_principal(ui, None, texte, permis, None, None).clicked()
}
impl Travail {
    pub(in crate::instant) fn afficher(
        &mut self,
        ui: &mut egui::Ui,
        c: &Partage,
        generation: u64,
    ) -> Suite {
        if let Some(a) = &mut self.demo {
            if !a.afficher(ui, c) {
                self.demo = None;
                ui.ctx().request_repaint()
            }
            return Suite::Continuer;
        }
        let j = crate::apparence::jetons();
        ui.visuals_mut().selection.stroke.color = j.sur_accent;
        let t = &tr().exemple;
        if let Some(rx) = &self.reception {
            match rx.try_recv() {
                Ok(Ok(s)) => {
                    self.serie = Some(s);
                    self.reception = None
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(100));
                }
                r => {
                    self.message = if let Ok(Err(e)) = r {
                        e
                    } else {
                        tr().instant.invalide.into()
                    };
                    self.reception = None
                }
            }
        }
        let mut fermer = false;
        ui.horizontal_wrapped(|ui| {
            fermer = ui.button(tr().instant.retour).clicked();
            ui.separator();
            ui.heading(t.titre);
            ui.weak(if self.synthese { t.essai } else { t.prive });
        });
        if fermer {
            return Suite::Fermer;
        }
        let Some(mut s) = self.serie.take() else {
            if self.reception.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.lecture);
                    ui.label(format!(
                        "{} / {}",
                        self.progression.load(Ordering::Relaxed),
                        self.total
                    ));
                });
            } else {
                ui.label(&self.message);
            }
            return Suite::Continuer;
        };
        if let Some((action, Some(p))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            self.message = match s.fichier(c, generation, action, &p) {
                Ok(()) => tr().instant.succes.into(),
                Err(e) => e,
            };
            self.texture = None;
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        let mut sortie = None;
        ui.add_enabled_ui(self.dialogue.is_none(), |ui| {
            ui.separator();
            if !s.valide {
                self.modeles(ui, &mut s, &mut sortie)
            }
            let largeur = ui.available_width();
            let hauteur = ui.available_height().max(180.);
            if largeur >= 820. {
                let droite = (largeur * 0.32).clamp(325., 415.);
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(largeur - droite - 22., hauteur),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("images-exemples")
                                .show(ui, |ui| {
                                    ui.set_width(largeur - droite - 38.);
                                    self.planche(ui, &mut s, hauteur, &mut sortie);
                                });
                        },
                    );
                    ui.separator();
                    ui.allocate_ui_with_layout(
                        Vec2::new(droite, hauteur),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt(("controle-exemples", self.courant, s.valide))
                                .max_height(hauteur)
                                .show(ui, |ui| {
                                    ui.set_width(droite - 20.);
                                    self.controle(ui, &mut s);
                                });
                        },
                    );
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("exemples-etroit")
                    .show(ui, |ui| {
                        self.planche(ui, &mut s, 460., &mut sortie);
                        self.controle(ui, &mut s);
                    });
            }
        });
        let mut suite = Suite::Continuer;
        if let Some(action) = sortie {
            let d = match action {
                Action::Png => Some(Demande::dossier(t.png)),
                Action::Sauver => Some(Demande::enregistrer(t.sauver, "exemples.json", "json")),
                Action::Charger => Some(Demande::ouvrir(t.charger, "json", &["json"])),
                Action::Guide => {
                    self.message = match s.guide(c, generation) {
                        Ok(()) => t.ok.into(),
                        Err(e) => e,
                    };
                    None
                }
                Action::Film => {
                    match s.film(c, generation) {
                        Ok(a) => suite = Suite::Film(Box::new(a)),
                        Err(e) => self.message = e,
                    }
                    None
                }
            };
            if let Some(d) = d {
                self.dialogue = Some(Dialogue::nouveau(d, action))
            }
            ui.ctx().request_repaint();
        }
        self.serie = Some(s);
        suite
    }
    fn choisir(&mut self, i: usize) {
        self.courant = i;
        self.zone = None;
        self.texture = None;
        self.debut = None;
        self.message.clear();
    }
    fn modeles(&mut self, ui: &mut egui::Ui, s: &mut Serie, action: &mut Option<Action>) {
        let t = &tr().exemple;
        let mut regles = s.politique.regles;
        let mut autres = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.modele);
            for (regle, nom) in [
                (Regles::COMMERCIAL, t.commercial),
                (Regles::TUTORIEL, t.tutoriel),
                (Regles::SUPPORT, t.support),
            ] {
                ui.selectable_value(&mut regles, regle, nom);
            }
            ui.separator();
            autres = ui.button(t.autres).clicked();
            ui.menu_button(t.personnaliser, |ui| {
                egui::Grid::new("politique").show(ui, |ui| {
                    for n in NATURES {
                        ui.label(nature(n));
                        ui.add_enabled_ui(n != Nature::Secret, |ui| {
                            ui.horizontal(|ui| {
                                for (m, nom) in [
                                    (Mode::Exemple, t.fictif),
                                    (Mode::Role, t.role),
                                    (Mode::Aplat, t.aplat),
                                ] {
                                    ui.selectable_value(&mut regles.modes[n as usize], m, nom);
                                }
                            });
                        });
                        ui.end_row();
                    }
                });
                ui.separator();
                ui.weak(t.regles);
                for (a, l) in [(Action::Sauver, t.sauver), (Action::Charger, t.charger)] {
                    if ui.button(l).clicked() {
                        *action = Some(a);
                        ui.close()
                    }
                }
            });
        });
        if autres || regles != s.politique.regles {
            if autres {
                s.politique.graine += 1
            }
            s.politique.regles = regles;
            s.invalider();
            self.texture = None;
            self.message.clear()
        }
    }
    fn planche(&mut self, ui: &mut egui::Ui, s: &mut Serie, h: f32, action: &mut Option<Action>) {
        let t = &tr().exemple;
        let n = s.vues.len();
        ui.horizontal_wrapped(|ui| {
            ui.strong(if s.valide { t.apercu_final } else { t.serie });
            ui.separator();
            if !s.valide {
                for (a, l) in [
                    (Affichage::Original, t.origine),
                    (Affichage::Aplats, t.aplats),
                    (Affichage::Exemples, t.exemples),
                ] {
                    if ui.selectable_value(&mut self.affichage, a, l).changed() {
                        self.texture = None;
                        self.debut = None
                    }
                }
            }
            ui.toggle_value(&mut self.zoom, "100 %");
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.courant > 0, egui::Button::new("‹"))
                .on_hover_text(t.precedente)
                .clicked()
            {
                self.choisir(self.courant - 1)
            }
            ui.strong(format!("{} / {n}", self.courant + 1));
            if ui
                .add_enabled(self.courant + 1 < n, egui::Button::new("›"))
                .on_hover_text(t.suivante)
                .clicked()
            {
                self.choisir(self.courant + 1)
            }
            if let Some(ms) = s.vues[self.courant].temps.first() {
                ui.label((tr().instant.seconde)(*ms));
            }
            let vues = s.vues.iter().filter(|v| v.verifiee).count();
            ui.label(format!("{}  {vues}/{n}", t.verifiees));
            let points: usize = (0..n).map(|i| s.problemes(i)).sum();
            if points > 0
                && ui
                    .button(format!("{}  {points}  ›", t.points))
                    .on_hover_text(t.suivant)
                    .clicked()
                && let Some(i) = (1..=n)
                    .map(|d| (d + self.courant) % n)
                    .find(|i| s.problemes(*i) > 0)
            {
                self.choisir(i);
                self.zone = s.vues[i].zones.iter().position(|z| s.politique.ambigu(z))
            }
        });
        let i = self.courant;
        let v = &s.vues[i];
        if self.texture.is_none() {
            let image;
            let source = if self.affichage == Affichage::Original {
                &*v.base
            } else {
                match s.image(i, self.affichage == Affichage::Aplats) {
                    Ok(p) => {
                        image = p;
                        &image
                    }
                    Err(e) => {
                        ui.label(e);
                        return;
                    }
                }
            };
            self.texture = Some(texture(ui.ctx(), "exemples", source))
        }
        let tex = self.texture.as_ref().unwrap();
        let dim = tex.size_vec2();
        let hauteur = (h - 220.).clamp(180., 700.);
        let w = ui.available_width();
        let k = if self.zoom {
            1.
        } else {
            (w / dim.x).min(hauteur / dim.y).min(1.5)
        };
        let mut ajouter = None;
        egui::ScrollArea::both()
            .id_salt(("toile-exemple", i))
            .max_height(hauteur)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let (r, rep) = ui.allocate_exact_size(dim * k, Sense::click_and_drag());
                ui.painter().image(
                    tex.id(),
                    r,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
                if s.valide {
                    return;
                }
                let image = Rect::from_min_size(
                    r.min,
                    Vec2::new(v.base.largeur() as f32, v.base.hauteur() as f32) * k,
                );
                let encadrer = |r, c| {
                    ui.painter()
                        .rect_stroke(r, 3., Stroke::new(2., c), StrokeKind::Inside)
                };
                for (j, z) in v.zones.iter().enumerate() {
                    let cadre = vue::rapport(z.rect, r.min, k);
                    if rep.clicked()
                        && rep
                            .interact_pointer_pos()
                            .is_some_and(|p| cadre.contains(p))
                    {
                        self.zone = Some(j)
                    }
                    if self.zone == Some(j) {
                        encadrer(cadre, Color32::from_rgb(27, 139, 232));
                    } else if s.politique.ambigu(z) {
                        encadrer(cadre, Color32::from_rgb(231, 139, 16));
                    }
                }
                if rep.drag_started() {
                    self.debut = ui.input(|e| e.pointer.press_origin())
                }
                if let (Some(a), Some(b)) = (self.debut, rep.interact_pointer_pos()) {
                    let zone = Rect::from_two_pos(a, b).intersect(image);
                    if zone.is_positive() {
                        encadrer(zone, Color32::from_rgb(18, 158, 180));
                    }
                    if rep.drag_stopped() {
                        ajouter = vue::rectangle(zone, image, taille(&v.base))
                    }
                }
                if rep.drag_stopped() {
                    self.debut = None
                }
            });
        if let Some(rect) = ajouter {
            let v = &mut s.vues[i];
            self.zone = Some(v.zones.len());
            v.zones.push(CiblePrivee {
                rect,
                donnee: Donnee {
                    nature: Nature::Nom,
                    valeur: String::new(),
                },
                doute: true,
                choix: Choix::Masquer,
                manuelle: true,
            });
            v.verifiee = false;
            self.texture = None;
            self.affichage = Affichage::Exemples;
        }
        if !s.valide {
            ui.weak(if self.affichage == Affichage::Original {
                t.original
            } else {
                t.instruction
            });
        }
        egui::ScrollArea::horizontal()
            .id_salt("bande-exemples")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (j, v) in s.vues.iter().enumerate() {
                        let etat = if v.verifiee {
                            "✓"
                        } else if s.problemes(j) > 0 {
                            "!"
                        } else {
                            "·"
                        };
                        let temps = v
                            .temps
                            .first()
                            .map_or_else(String::new, |m| (tr().instant.seconde)(*m));
                        if ui
                            .selectable_label(
                                j == self.courant,
                                format!(" {etat}  {}  {temps} ", j + 1),
                            )
                            .clicked()
                        {
                            self.choisir(j)
                        }
                    }
                });
            });
        ui.separator();
        if s.valide {
            ui.horizontal_wrapped(|ui| {
                if principal(ui, t.png, true) {
                    *action = Some(Action::Png)
                }
                if ui.button(t.guide).clicked() {
                    *action = Some(Action::Guide)
                }
                if !s.vues[0].temps.is_empty() && ui.button(t.film).clicked() {
                    *action = Some(Action::Film)
                }
            });
            if ui.button(t.revoir).clicked() {
                s.valide = false
            }
        } else {
            ui.weak(t.alerte);
            ui.horizontal_wrapped(|ui| {
                let i = self.courant;
                let permis = s.problemes(i) == 0
                    && self.affichage == Affichage::Exemples
                    && !s.politique.interdit();
                if ui
                    .add_enabled(
                        permis,
                        egui::Checkbox::new(&mut s.vues[i].verifiee, t.verifier),
                    )
                    .changed()
                    && s.vues[i].verifiee
                    && let Some(j) = (1..n).map(|d| (d + i) % n).find(|j| !s.vues[*j].verifiee)
                {
                    self.choisir(j)
                }
                if principal(
                    ui,
                    t.finaliser,
                    s.pret() && self.affichage == Affichage::Exemples,
                ) {
                    s.valide = true;
                    self.zone = None;
                    self.texture = None;
                    self.message.clear();
                }
            });
        }
    }
    fn controle(&mut self, ui: &mut egui::Ui, s: &mut Serie) {
        let t = &tr().exemple;
        let i = self.courant;
        let v = &mut s.vues[i];
        let p = &mut s.politique;
        ui.heading(t.relecture);
        ui.add_space(6.);
        if v.lecture_incomplete && !s.valide {
            ui.colored_label(ui.visuals().warn_fg_color, t.incomplet);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(t.fichier);
            ui.strong(sorties::nom(i)).on_hover_text(t.neutre);
        });
        if !v.nom.is_empty() && !s.valide && self.affichage == Affichage::Original {
            ui.weak(format!("{} → {}", v.nom, sorties::nom(i)));
        }
        let mut relire = champ(ui, t.titre_guide, &mut s.titre, p, s.valide);
        relire |= champ(ui, t.legende, &mut v.legende, p, s.valide);
        if s.valide {
            return;
        }
        if relire {
            s.relever();
            self.texture = None;
            return;
        }
        ui.separator();
        ui.strong(format!("{}  ·  {}", t.occurrences, v.zones.len()));
        let mut retirer = None;
        for (j, z) in v.zones.iter_mut().enumerate() {
            let doute = p.ambigu(z);
            let ancien = z.choix;
            let (mut valeur, _) = p.substitution(&z.donnee, z.choix, z.doute);
            if valeur.is_empty() {
                valeur = t.masque.into()
            }
            let nom = if z.manuelle {
                t.zone
            } else {
                nature(z.donnee.nature)
            };
            let actif = self.zone == Some(j);
            ui.push_id((i, j), |ui| {
                if ui
                    .selectable_label(
                        actif,
                        format!("{}  ·  {valeur}", if doute { t.ambigu } else { nom }),
                    )
                    .clicked()
                {
                    self.zone = if actif { None } else { Some(j) }
                }
                if doute || actif {
                    if !z.manuelle {
                        ui.label(&z.donnee.valeur);
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t.garder).clicked() {
                            z.choix = Choix::Masquer
                        }
                        if z.donnee.nature != Nature::Secret {
                            let candidats = p.dico.candidats(&z.donnee);
                            ui.menu_button(t.lier, |ui| {
                                for (k, e) in p.dico.entites().iter().enumerate() {
                                    // Un identifiant peut être celui d'une personne.
                                    let personne =
                                        matches!(e.nature, Nature::Nom | Nature::Courriel)
                                            && matches!(
                                                z.donnee.nature,
                                                Nature::Nom | Nature::Identifiant
                                            );
                                    if !z.manuelle && e.nature != z.donnee.nature && !personne {
                                        continue;
                                    }
                                    if e.nature == Nature::Secret {
                                        continue;
                                    }
                                    let nom = if candidats.contains(&k) {
                                        format!("• {}", e.valeur)
                                    } else {
                                        e.valeur.clone()
                                    };
                                    if ui.button(nom).clicked() {
                                        z.choix = Choix::Lier(k);
                                        if z.manuelle {
                                            z.donnee.nature = e.nature
                                        }
                                        ui.close();
                                    }
                                }
                            });
                        }
                        if z.manuelle && ui.button(t.retirer).clicked() {
                            retirer = Some(j)
                        }
                        if !z.manuelle
                            && ancien != Choix::Auto
                            && ui.button(tr().commun.annuler).clicked()
                        {
                            z.choix = Choix::Auto
                        }
                    });
                }
            });
            if ancien != z.choix {
                v.verifiee = false;
                self.texture = None;
                self.message.clear()
            }
        }
        if let Some(j) = retirer {
            v.zones.remove(j);
            v.verifiee = false;
            self.zone = None;
            self.texture = None
        }
        let mut modifie = false;
        ui.separator();
        ui.collapsing(t.association, |ui| {
            for (j, d) in p.dico.entites().iter().enumerate() {
                if d.nature == Nature::Secret {
                    continue;
                }
                let exemple = p.dico.exemple(j, d.nature, p.graine);
                ui.label(format!("{} → {exemple}", d.valeur));
                modifie |= ui
                    .add(
                        egui::TextEdit::singleline(&mut p.roles[j])
                            .id_salt(("role", j))
                            .hint_text(t.personnalise)
                            .char_limit(48),
                    )
                    .changed();
            }
        });
        if p.interdit() {
            ui.colored_label(ui.visuals().error_fg_color, t.interdit);
        }
        if modifie {
            s.invalider();
            self.texture = None
        }
    }
}
fn champ(ui: &mut egui::Ui, nom: &str, champ: &mut Champ, p: &Politique, finalise: bool) -> bool {
    let t = &tr().exemple;
    ui.label(nom);
    if !finalise
        && ui
            .add(
                egui::TextEdit::singleline(&mut champ.brut)
                    .id_salt(("exemple", nom))
                    .desired_width(f32::INFINITY)
                    .char_limit(2048),
            )
            .changed()
    {
        champ.mentions = relever(&champ.brut);
        champ.accepte = false;
        return true;
    }
    if finalise || !champ.mentions.is_empty() {
        ui.strong(champ.protege(p));
        if champ.a_revoir() && ui.button(t.corriger).on_hover_text(t.confirmer).clicked() {
            champ.accepte = true
        }
    }
    false
}
