//! Espaces du seul éditeur. La barre d'annotation sur écran figé garde ses
//! propres gestes et n'accède ni à la bibliothèque ni aux préférences de vue.
use super::*;
use crate::modele::nom_outil;
use crate::modele::objets::{Plan, Propriete};
use actions::{Action, Palette};
use memoire::{Bordure, DispositionEspace, Espace, Memoire, Panneau};
mod actions;
mod memoire;
pub(super) use memoire::Panneau as Volet;
mod objets;
pub(super) use objets::couleur as couleur_selection;

fn libelle(nom: &str) -> RichText {
    RichText::new(nom).color(apparence::jetons().texte)
}

#[derive(Default)]
pub(super) struct Poste {
    memoire: Memoire,
    palette: Option<Palette>,
    pub(super) concentration: bool,
    restaurer: Option<Vue>,
    pub(super) reperer: bool,
    compact: bool,
    revision: u64,
    enregistrer: bool,
    filtre: String,
    champ: Option<objets::Champ>,
}

impl Poste {
    pub fn ouvrir(cfg: &Partage) -> Self {
        Self {
            memoire: Memoire::ouvrir(cfg),
            ..Default::default()
        }
    }
    pub fn nouveau_document(&mut self) {
        self.champ = None;
        self.filtre.clear();
        self.reperer = self.memoire.ecran.actif == Espace::Confidentiel;
        self.restaurer = None;
        self.palette = None;
    }
}

impl Appli {
    fn plan(&self) -> DispositionEspace {
        self.poste.memoire.ecran.plan()
    }
    fn ecrire_plan(&mut self, ctx: &egui::Context) {
        self.tiroir_ouvert = self.plan().place(Panneau::Bibliotheque).ouvert;
        ctx.data_mut(|d| d.insert_temp(id_du_tiroir(), self.tiroir_ouvert));
        self.poste.enregistrer = true;
        ctx.request_repaint();
    }
    pub(super) fn basculer_panneau(&mut self, p: Panneau, ctx: &egui::Context) {
        if self.poste.concentration {
            self.concentrer();
        }
        let plan = self.plan();
        let place = plan.place(p);
        let voisins: Vec<_> = Panneau::TOUS
            .into_iter()
            .filter(|&q| {
                plan.place(q).ouvert && (self.poste.compact || plan.place(q).bord == place.bord)
            })
            .collect();
        let ouvert = plan.devant(&voisins) != Some(p);
        self.poste.memoire.ecran.ouvrir(p, ouvert);
        self.ecrire_plan(ctx);
    }
    fn espace(&mut self, e: Espace, ctx: &egui::Context) {
        if self.poste.concentration {
            self.concentrer();
        }
        self.poste.memoire.ecran.actif = e;
        self.poste.reperer = e == Espace::Confidentiel;
        self.ecrire_plan(ctx);
    }
    fn concentrer(&mut self) {
        let p = &mut self.poste;
        p.concentration = !p.concentration;
        if let Some(c) = &mut self.capture {
            if p.concentration {
                p.restaurer = Some(c.vue);
            } else if let Some(v) = p.restaurer.take() {
                c.vue = v;
            }
        }
    }

    /// Une saisie ou une boîte modale garde la priorité sur tous les raccourcis.
    pub(super) fn clavier_espace(&mut self, ctx: &egui::Context) -> bool {
        if self
            .poste
            .memoire
            .suivre(ctx, &self.titre, self.tiroir_ouvert)
        {
            self.tiroir_ouvert = self.plan().place(Panneau::Bibliotheque).ouvert;
            self.poste.reperer = self.poste.memoire.ecran.actif == Espace::Confidentiel;
            self.poste.enregistrer = false;
        }
        if self.poste.palette.is_some() {
            return true;
        }
        if self.en_attente.is_some()
            || self.dialogue_ouvert()
            || self.detourage.is_some()
            || egui::Popup::is_any_open(ctx)
        {
            return false;
        }
        if ctx.egui_wants_keyboard_input()
            || self
                .capture
                .as_ref()
                .is_some_and(|c| c.edition.texte_en_cours().is_some())
        {
            return false;
        }
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::K)))
        {
            self.poste.palette = Some(Palette::default());
            return true;
        }
        let en_geste = self
            .capture
            .as_ref()
            .is_some_and(|c| c.edition.geste_en_cours());
        if !en_geste
            && ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::F10)
                    || (self.poste.concentration
                        && self.outil != Outil::Rogner
                        && i.consume_key(Modifiers::NONE, Key::Escape))
            })
        {
            self.concentrer();
            return true;
        }
        false
    }

    pub(super) fn terminer_espace(&mut self, ctx: &egui::Context) {
        self.palette_actions(ctx);
        if self.poste.enregistrer && !ctx.input(|i| i.pointer.any_down()) {
            self.poste.enregistrer = false;
            self.poste
                .memoire
                .ecrire(self.confidentielle() || self.profils.confidentiel());
        }
    }

    pub(super) fn afficher_espaces(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let ctx = ui.ctx().clone();
        let t = &tr().espaces;
        if self.poste.concentration {
            // Le bouton de sortie reste atteignable sans connaître le raccourci.
            egui::Area::new(Id::unique("sortie-concentration"))
                .order(Order::Foreground)
                .anchor(egui::Align2::RIGHT_TOP, Vec2::new(-12., 10.))
                .show(&ctx, |ui| {
                    if ui.button(t.sortir).on_hover_text("F10").clicked() {
                        self.concentrer();
                    }
                });
            return;
        }
        let mut action = None;
        let e = self.poste.memoire.ecran.actif;
        let plan = self.plan();
        let etroit = ui.available_width() < 850.;
        let ouverte = self.capture.is_some();
        let confidentielle = self.confidentielle() || self.profils.confidentiel();
        egui::Panel::top("espaces-de-travail")
            .exact_size(39.)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(j.chrome)
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 28.;
                ui.horizontal_centered(|ui| {
                    ui.menu_button(format!("{}  ▾", e.nom()), |ui| {
                        ui.set_min_width(210.);
                        ui.weak(t.titre);
                        for choix in Espace::TOUS {
                            if ui
                                .selectable_label(choix == e, libelle(choix.nom()))
                                .clicked()
                            {
                                action = Some(Action::Espace(choix));
                                ui.close();
                            }
                        }
                        ui.separator();
                        for p in Panneau::TOUS {
                            if ui
                                .selectable_label(plan.place(p).ouvert, libelle(p.nom()))
                                .clicked()
                            {
                                action = Some(Action::Panneau(p));
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui.button(t.reinitialiser).clicked() {
                            action = Some(Action::Reinitialiser);
                            ui.close();
                        }
                        if ui.button(t.concentration).clicked() {
                            action = Some(Action::Concentration);
                            ui.close();
                        }
                        if self.poste.memoire.incident {
                            ui.colored_label(j.erreur, t.incident);
                        } else if !confidentielle {
                            ui.weak(t.disposition);
                        }
                    })
                    .response
                    .on_hover_text(t.precaution);
                    ui.separator();
                    if ui
                        .selectable_label(plan.place(Panneau::Objets).ouvert, libelle(t.objets))
                        .clicked()
                    {
                        action = Some(Action::Panneau(Panneau::Objets));
                    }
                    if !etroit
                        && ui
                            .selectable_label(
                                plan.place(Panneau::Proprietes).ouvert,
                                libelle(t.reglages),
                            )
                            .clicked()
                    {
                        action = Some(Action::Panneau(Panneau::Proprietes));
                    }
                    if ui.available_width() > 390. && e != Espace::Confidentiel {
                        let aide = match e {
                            Espace::Studio => Some((t.presentation, 11)),
                            Espace::Documentation => Some((tr().illustration.titre, 7)),
                            Espace::Comparaison => Some((tr().comparaison.autre, 3)),
                            _ => None,
                        };
                        if let Some((nom, index)) = aide
                            && ui.add_enabled(ouverte, egui::Button::new(nom)).clicked()
                        {
                            action = Some(Action::Sortie(index));
                        }
                    }
                    if (e == Espace::Confidentiel || confidentielle) && ui.available_width() > 325.
                    {
                        ui.colored_label(
                            if confidentielle { j.reussite } else { j.texte },
                            if confidentielle {
                                t.proteger
                            } else {
                                t.ordinaire
                            },
                        )
                        .on_hover_text(t.precaution);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let cmd =
                            ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::K));
                        let etiquette = if ui.available_width() > 225. {
                            format!("{}     {cmd}", t.actions)
                        } else {
                            t.actions.into()
                        };
                        if ui.button(etiquette).clicked() {
                            self.poste.palette = Some(Palette::default());
                        }
                        if ui.available_width() > 208.
                            && ui.button(t.concentration).on_hover_text("F10").clicked()
                        {
                            action = Some(Action::Concentration);
                        }
                        if ui.available_width() > 97.
                            && ui
                                .add_enabled(ouverte, egui::Button::new(t.publier))
                                .on_hover_text(t.apercu)
                                .clicked()
                        {
                            action = Some(Action::Sortie(2));
                        }
                    });
                });
            });
        if let Some(a) = action {
            self.executer_action(a, &ctx);
        }
        let plan = self.plan();
        let (w, h) = (ui.available_width(), ui.available_height());
        let manque = w < 820. || h < 450.;
        let ouverts: Vec<_> = Panneau::TOUS
            .into_iter()
            .filter(|&p| plan.place(p).ouvert)
            .collect();
        self.poste.compact = manque;
        if manque && !ouverts.is_empty() {
            // À l'étroit, une seule zone accueille les onglets. Ne pas modifier
            // les ancrages enregistrés pour la fenêtre de taille normale.
            let bord = if w < 600. && h > 420. {
                Bordure::Bas
            } else {
                Bordure::Droite
            };
            self.ancrage(ui, bord, &ouverts, true);
        } else {
            for bord in Bordure::TOUTES {
                let ici: Vec<_> = ouverts
                    .iter()
                    .copied()
                    .filter(|&p| plan.place(p).bord == bord)
                    .collect();
                if !ici.is_empty() {
                    self.ancrage(ui, bord, &ici, false);
                }
            }
        }
    }

    fn ancrage(&mut self, ui: &mut egui::Ui, bord: Bordure, liste: &[Panneau], compact: bool) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        let t = &tr().espaces;
        let plan = self.plan();
        let Some(p) = plan.devant(liste) else { return };
        let place = plan.place(p);
        let horizontal = bord == Bordure::Bas;
        let cle = (
            &self.poste.memoire.cle,
            self.poste.memoire.ecran.actif,
            bord,
            p,
            self.poste.revision,
            compact,
        );
        let id = Id::unique(("ancrage", cle));
        let (panneau, mini, maxi) = match bord {
            Bordure::Bas => (
                egui::Panel::bottom(id),
                136.,
                (ui.available_height() - 255.).clamp(136., 500.),
            ),
            Bordure::Gauche | Bordure::Droite => {
                let max = if p == Panneau::Bibliotheque {
                    LARGEUR_DU_TIROIR_MAX
                } else {
                    620.
                };
                let min = if p == Panneau::Bibliotheque {
                    LARGEUR_DU_TIROIR_MIN.max(185.)
                } else {
                    228.
                };
                let restant = if bord == Bordure::Gauche
                    && Panneau::TOUS
                        .into_iter()
                        .any(|q| plan.place(q).ouvert && plan.place(q).bord == Bordure::Droite)
                {
                    540.
                } else if compact {
                    235.
                } else {
                    330.
                };
                (
                    if bord == Bordure::Gauche {
                        egui::Panel::left(id)
                    } else {
                        egui::Panel::right(id)
                    },
                    min,
                    (ui.available_width() - restant).clamp(min, max),
                )
            }
        };
        let souhaite = if horizontal {
            place.hauteur
        } else {
            place.largeur
        };
        let mut choix = None;
        let mut nouveau_bord = None;
        let mut delta = 0.;
        let mut fermer = false;
        let r = panneau
            .default_size(souhaite.clamp(mini, maxi))
            .size_range(mini..=maxi)
            .resizable(true)
            .drag_to_open(false)
            .frame(Frame::new().fill(j.chrome))
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.horizontal(|ui| {
                    ui.add_space(5.);
                    ui.spacing_mut().item_spacing.x = 3.;
                    if liste.len() == 1 {
                        ui.strong(p.nom());
                    } else {
                        ui.menu_button(format!("{} ▾", p.nom()), |ui| {
                            for &q in liste {
                                if ui.selectable_label(q == p, libelle(q.nom())).clicked() {
                                    choix = Some(q);
                                    ui.close();
                                }
                            }
                        });
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("×").on_hover_text(t.fermer).clicked() {
                            fermer = true;
                        }
                        ui.menu_button("•••", |ui| {
                            ui.weak(t.ancrer);
                            for b in Bordure::TOUTES {
                                if ui
                                    .selectable_label(place.bord == b, libelle(b.nom()))
                                    .clicked()
                                {
                                    nouveau_bord = Some(b);
                                    ui.close();
                                }
                            }
                            ui.separator();
                            for (nom, d) in [(t.reduire, -32.), (t.agrandir, 32.)] {
                                if ui.button(nom).clicked() {
                                    delta = d;
                                    ui.close();
                                }
                            }
                        })
                        .response
                        .on_hover_text(t.desancrer);
                    });
                });
                ui.separator();
                if p == Panneau::Bibliotheque {
                    self.contenu_bibliotheque(ui);
                } else if horizontal && p == Panneau::Objets && ui.available_width() >= 640. {
                    ui.columns(2, |colonnes| {
                        Frame::new().inner_margin(Margin::symmetric(10, 5)).show(
                            &mut colonnes[0],
                            |ui| {
                                // Ce qui déborde défile : ajouté à la hauteur du panneau, il
                                // l'agrandirait à chaque passe.
                                let hauteur = ui.available_height();
                                egui::ScrollArea::vertical()
                                    .id_salt("liste-bas")
                                    .show(ui, |ui| self.liste_objets(ui, Some(hauteur)));
                            },
                        );
                        egui::ScrollArea::vertical()
                            .id_salt("details-bas")
                            .show(&mut colonnes[1], |ui| self.details_objets(ui));
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt(("objets", p))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            Frame::new()
                                .inner_margin(Margin::symmetric(10, 5))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    if p == Panneau::Objets {
                                        self.liste_objets(ui, None);
                                    } else {
                                        self.proprietes(ui);
                                    }
                                });
                        });
                }
            });
        let reel = if horizontal {
            r.response.rect.height()
        } else {
            r.response.rect.width()
        };
        let mut modifie = false;
        let plan = self.poste.memoire.ecran.modifier();
        if let Some(q) = choix {
            plan.devant = q;
            modifie = true;
        }
        let place = &mut plan.panneaux[p as usize];
        if fermer {
            place.ouvert = false;
            modifie = true;
        }
        if let Some(b) = nouveau_bord {
            place.bord = b;
            modifie = true;
        }
        if delta != 0. {
            place.dimensionner(place.taille() + delta);
            self.poste.revision += 1;
            modifie = true;
        } else if !compact
            && (reel - souhaite.clamp(mini, maxi)).abs() > 0.9
            && nouveau_bord.is_none()
        {
            place.dimensionner(reel);
            modifie = true;
        }
        if modifie {
            self.ecrire_plan(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appli::tests::{annoter, sans_configuration};

    /// Les hauteurs du panneau Objets ancré en bas, passe après passe : `passes` passes de
    /// l'éditeur entier dans une fenêtre de 1 280 × 800 points. Et, à la dernière, les textes
    /// peints en entier.
    fn hauteurs(a: &mut Appli, ctx: &egui::Context, passes: usize) -> (Vec<f32>, Vec<String>) {
        let mut textes = Vec::new();
        let hauteurs = (0..passes)
            .map(|_| {
                let entree = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 800.))),
                    ..Default::default()
                };
                let mut sortie = ctx.run_ui(entree, |ui| {
                    a.afficher(ui);
                });
                sortie.textures_delta.clear();
                textes = sortie
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        egui::Shape::Text(t) => s
                            .clip_rect
                            .expand(1.)
                            .contains_rect(t.visual_bounding_rect())
                            .then(|| t.galley.text().to_owned()),
                        _ => None,
                    })
                    .collect();
                a.plan().place(Panneau::Objets).hauteur
            })
            .collect();
        (hauteurs, textes)
    }

    /// Un éditeur, une capture de `objets` flèches, le panneau Objets seul, ancré en bas.
    fn objets_en_bas(ctx: &egui::Context, objets: usize) -> Appli {
        apparence::installer(ctx);
        let mut a = Appli::new(
            ctx,
            None,
            Err("sans bibliothèque".into()),
            sans_configuration(),
        );
        let image = ImageRvba::new(400, 300, [120, 150, 180, 255].repeat(400 * 300)).unwrap();
        a.charger(Source::Image(image));
        for _ in 0..objets {
            annoter(&mut a);
        }
        // La première passe reconnaît l'écran, et prend les ancrages qu'il avait.
        hauteurs(&mut a, ctx, 1);
        let plan = a.poste.memoire.ecran.modifier();
        for p in Panneau::TOUS {
            plan.panneaux[p as usize].ouvert = p == Panneau::Objets;
        }
        plan.panneaux[Panneau::Objets as usize].bord = Bordure::Bas;
        a.ecrire_plan(ctx);
        a
    }

    /// Les lignes « Objets cachés » et « Objets verrouillés » tiennent dans le panneau : sans
    /// leur place, elles le poussaient jusqu'à sa plus grande taille, et « Réduire » n'avait
    /// plus d'effet.
    #[test]
    fn un_objet_cache_ou_verrouille_ne_pousse_pas_le_panneau_du_bas() {
        for objets in [1, 12] {
            let ctx = egui::Context::default();
            let mut a = objets_en_bas(&ctx, objets);
            let depart = *hauteurs(&mut a, &ctx, 4).0.last().unwrap();
            assert_eq!(a.plan().place(Panneau::Objets).bord, Bordure::Bas);
            for propriete in [Propriete::Cache(true), Propriete::Verrouille(true)] {
                let edition = &mut a.capture.as_mut().unwrap().edition;
                assert!(edition.modifier_objet(0, propriete));
                let (suivies, _) = hauteurs(&mut a, &ctx, 6);
                assert!(
                    suivies.iter().all(|h| (h - depart).abs() < 1.),
                    "{objets} objets : {depart} puis {suivies:?}"
                );
            }
            // Sous une longue liste comme sous une courte, les deux comptes se lisent.
            let (_, textes) = hauteurs(&mut a, &ctx, 1);
            for compte in [tr().espaces.caches, tr().espaces.verrouilles] {
                let compte = format!("{compte} · 1");
                let vus = textes.iter().filter(|t| **t == compte).count();
                assert_eq!(vus, 1, "{objets} : {compte} ? {textes:?}");
            }
            // « Réduire », jusqu'au plus petit panneau, et il y reste.
            let place = &mut a.poste.memoire.ecran.modifier().panneaux[Panneau::Objets as usize];
            place.dimensionner(136.);
            a.poste.revision += 1;
            a.ecrire_plan(&ctx);
            let (reduites, _) = hauteurs(&mut a, &ctx, 6);
            assert!(
                reduites.iter().all(|h| *h == 136.),
                "{objets} : {reduites:?}"
            );
        }
    }
}
