//! Sélection, ordre et propriétés. Les masques ne figurent jamais parmi les
//! lignes manipulables. Leurs repères sont peints uniquement sur la toile.
use super::*;
use ccraft_coeur::{Couleur, classement::normaliser};

pub(super) struct Champ {
    indice: usize,
    nom: String,
    texte: String,
    depart: (String, String),
}

pub(in crate::appli) fn couleur(a: &Annotation) -> Option<Couleur> {
    match a {
        Annotation::Texte { couleur, fond, .. } => Some(fond.unwrap_or(*couleur)),
        Annotation::Etape { couleur, .. } => Some(*couleur),
        Annotation::Rectangle { trace, .. } | Annotation::Ellipse { trace, .. } => {
            trace.as_ref().map(|t| t.couleur)
        }
        Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. }
        | Annotation::Surligneur { trace, .. }
        | Annotation::Loupe { trace, .. } => Some(trace.couleur),
        _ => None,
    }
}
fn pixels(a: &Annotation) -> Option<f32> {
    match a {
        Annotation::Texte { taille, .. } | Annotation::Etape { taille, .. } => Some(*taille),
        Annotation::Rectangle { trace, .. } | Annotation::Ellipse { trace, .. } => {
            trace.as_ref().map(|t| t.epaisseur)
        }
        Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. }
        | Annotation::Surligneur { trace, .. } => Some(trace.epaisseur),
        _ => None,
    }
}
fn intitule(a: &Annotation, i: usize, nom: &str) -> String {
    if !nom.is_empty() {
        return nom.into();
    }
    let outil = nom_outil(styles::outil_de(a));
    match a {
        Annotation::Texte { texte, .. } => texte
            .lines()
            .find(|s| !s.trim().is_empty())
            .unwrap_or(outil)
            .chars()
            .take(96)
            .collect(),
        Annotation::Etape { numero, .. } => format!("{outil} {numero}"),
        _ => format!("{outil} {}", i + 1),
    }
}

// Les deux pictogrammes conservent une cible de 26 points et un nom accessible.
fn bascule(ui: &mut egui::Ui, verrou: bool, actif: bool, permis: bool, nom: &str) -> bool {
    let j = apparence::jetons();
    let r = ui
        .add_enabled(
            permis,
            egui::Button::selectable(actif, "").min_size(Vec2::splat(26.)),
        )
        .on_hover_text(nom);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, permis, actif, nom));
    let p = ui.painter();
    let c = r.rect.center();
    let pos = |x, y| c + Vec2::new(x, y);
    let teint = if !permis {
        j.texte_eteint
    } else if actif || r.hovered() {
        j.texte
    } else {
        j.texte_second
    };
    let trait_ = Stroke::new(1.45, teint);
    if verrou {
        p.rect_stroke(
            Rect::from_center_size(pos(0., 2.8), Vec2::new(11., 8.)),
            2.,
            trait_,
            StrokeKind::Middle,
        );
        let x = if actif { 0. } else { 2.8 };
        p.add(egui::Shape::line(
            vec![
                pos(-3.6 + x, -1.3),
                pos(-3.6 + x, -4.4),
                pos(-2. + x, -6.5),
                pos(2. + x, -6.5),
                pos(3.6 + x, -4.4),
                pos(3.6 + x, if actif { -1.3 } else { -3. }),
            ],
            trait_,
        ));
        p.circle_filled(pos(0., 2.6), 1., teint);
    } else {
        p.add(egui::Shape::closed_line(
            vec![
                pos(-7.5, 0.),
                pos(-4., -3.8),
                pos(0., -5.),
                pos(4., -3.8),
                pos(7.5, 0.),
                pos(4., 3.8),
                pos(0., 5.),
                pos(-4., 3.8),
            ],
            trait_,
        ));
        p.circle_stroke(c, 2.1, trait_);
        if actif {
            p.line_segment([pos(-7., -7.), pos(7., 7.)], trait_);
        }
    }
    r.clicked()
}

impl Appli {
    /// La liste des objets. `en_bas` : la hauteur qu'elle tient, dans le panneau ancré en bas ;
    /// ailleurs, elle partage la colonne avec les détails.
    pub(super) fn liste_objets(&mut self, ui: &mut egui::Ui, en_bas: Option<f32>) {
        let haut = ui.cursor().top();
        let t = &tr().espaces;
        let j = apparence::jetons();
        let Some(c) = &self.capture else {
            ui.weak(t.vide);
            return;
        };
        let d = c.edition.document();
        let masques = d.annotations.iter().filter(|a| a.est_un_masque()).count();
        let nb = d.annotations.len() - masques;
        let caches = d.objets.values().filter(|v| v.cache).count();
        let verrous = d.objets.values().filter(|v| v.verrouille).count();
        let comptes = |ui: &mut egui::Ui| {
            if caches > 0 {
                ui.weak(format!("{} · {caches}", t.caches))
                    .on_hover_text(t.pas_de_sortie);
            }
            if verrous > 0 {
                ui.weak(format!("{} · {verrous}", t.verrouilles));
            }
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.annotation);
            ui.weak(nb.to_string()).on_hover_text(t.aide_choix);
            // Le panneau du bas est court : sous la liste, les comptes n'y laisseraient pas
            // un objet entier.
            if en_bas.is_some() {
                ui.add_space(12.);
                comptes(ui);
            }
        });
        if masques > 0 {
            let nom = if self.poste.reperer {
                t.repere
            } else {
                t.reperer
            };
            let label = if masques == 1 {
                t.masque_unique
            } else {
                t.masques
            };
            if ui
                .add(
                    egui::Button::selectable(
                        self.poste.reperer,
                        RichText::new(format!("{label}   {masques}")).color(j.reussite),
                    )
                    .min_size(Vec2::new(ui.available_width(), 28.)),
                )
                .on_hover_text(format!("{nom}\n{}", t.protege))
                .clicked()
            {
                self.poste.reperer = !self.poste.reperer;
            }
        }
        if nb == 0 {
            ui.weak(t.vide);
            return;
        }
        if nb > 6 || !self.poste.filtre.is_empty() {
            ui.add(
                TextEdit::singleline(&mut self.poste.filtre)
                    .id_salt("filtre-des-objets")
                    .hint_text(t.filtrer)
                    .desired_width(f32::INFINITY)
                    .char_limit(90),
            );
        }
        ui.add_space(4.);
        let recherche = normaliser(&self.poste.filtre);
        let mut choix = None;
        let mut prop = None;
        let mut vus = 0;
        // Les actions ne doivent pas s’éloigner de la sélection sur une grande capture.
        let hauteur = if let Some(tenue) = en_bas {
            (tenue - (ui.cursor().top() - haut)).max(64.)
        } else {
            (ui.available_height() * 0.46).max(128.)
        };
        egui::ScrollArea::vertical()
            .id_salt("lignes-objets")
            .max_height(hauteur)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (i, a) in d.annotations.iter().enumerate().rev() {
                    if a.est_un_masque() {
                        continue;
                    }
                    let o = d.objets.get(&i).cloned().unwrap_or_default();
                    let outil = styles::outil_de(a);
                    let mut nom = intitule(a, i, &o.nom);
                    if let Some(g) = o.groupe {
                        nom = format!("{} {g} · {nom}", t.groupe);
                    }
                    if !recherche.is_empty()
                        && !normaliser(&format!("{} {}", nom, nom_outil(outil)))
                            .contains(&recherche)
                    {
                        continue;
                    }
                    vus += 1;
                    let selectionne = c.edition.selection().contains(&i);
                    let modifiable = c.edition.disponible(i);
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.;
                            let teint = couleur(a)
                                .map_or(j.texte_second, |c| Color32::from_rgb(c.r, c.v, c.b));
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                            icones::dessiner(
                                ui.painter(),
                                r,
                                icone_de(outil),
                                if modifiable { teint } else { j.texte_eteint },
                                j.chrome,
                            );
                            let w = (ui.available_width() - 60.).max(40.);
                            let ligne =
                                ui.add_enabled_ui(modifiable, |ui| {
                                    ui.add_sized(
                                        [w, 30.],
                                        egui::Button::selectable(selectionne, libelle(&nom))
                                            .truncate(),
                                    )
                                })
                                .inner
                                .on_hover_text(format!(
                                    "{} · {nom}\n{}",
                                    nom_outil(outil),
                                    t.aide_choix
                                ))
                                .on_disabled_hover_text(
                                    if o.cache { t.montrer } else { t.deverrouiller },
                                );
                            if ligne.clicked() {
                                choix = Some((
                                    i,
                                    ui.input(|s| s.modifiers.shift || s.modifiers.command),
                                ));
                            }
                            if bascule(
                                ui,
                                false,
                                o.cache,
                                !o.verrouille,
                                if o.cache { t.montrer } else { t.cacher },
                            ) {
                                prop = Some((i, Propriete::Cache(!o.cache)));
                            }
                            if bascule(
                                ui,
                                true,
                                o.verrouille,
                                true,
                                if o.verrouille {
                                    t.deverrouiller
                                } else {
                                    t.verrouiller
                                },
                            ) {
                                prop = Some((i, Propriete::Verrouille(!o.verrouille)));
                            }
                        });
                    });
                }
            });
        if vus == 0 {
            ui.weak(t.aucun_objet);
        }
        if en_bas.is_none() {
            comptes(ui);
        }
        if let Some((i, plus)) = choix {
            self.choisir_outil(Outil::Selection);
            if let Some(c) = &mut self.capture {
                if plus {
                    c.edition.basculer_dans_la_selection(i);
                } else {
                    c.edition.selectionner(Some(i));
                }
            }
        }
        if let Some((i, v)) = prop
            && let Some(c) = &mut self.capture
        {
            c.edition.modifier_objet(i, v);
        }
        if en_bas.is_none() {
            ui.separator();
            self.details_objets(ui);
        }
    }

    pub(super) fn details_objets(&mut self, ui: &mut egui::Ui) {
        let t = &tr().espaces;
        if self
            .capture
            .as_ref()
            .is_some_and(|c| c.edition.peut_organiser())
        {
            self.ordonner_objets(ui);
            // Les réglages restent disponibles quand le panneau dédié est fermé.
            if self.poste.compact
                || !self.plan().place(Panneau::Proprietes).ouvert
                || self.plan().place(Panneau::Proprietes).bord
                    == self.plan().place(Panneau::Objets).bord
            {
                self.proprietes(ui);
            }
        } else {
            ui.weak(t.tip);
        }
    }

    fn ordonner_objets(&mut self, ui: &mut egui::Ui) {
        let t = &tr().espaces;
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.menu_button(t.plan, |ui| {
                for (p, n) in [
                    (Plan::Premier, t.premier),
                    (Plan::Monter, t.monter),
                    (Plan::Descendre, t.descendre),
                    (Plan::Dernier, t.dernier),
                ] {
                    if ui
                        .add_enabled(self.autorise(Action::Plan(p)), egui::Button::new(n))
                        .clicked()
                    {
                        action = Some(Action::Plan(p));
                        ui.close();
                    }
                }
            });
            ui.menu_button(t.aligner, |ui| {
                for (i, n) in [t.gauche, t.milieu, t.droite, t.haut, t.centre, t.bas]
                    .into_iter()
                    .enumerate()
                {
                    if ui.button(n).clicked() {
                        action = Some(Action::Aligner(i));
                        ui.close();
                    }
                }
                ui.separator();
                for (i, n) in [t.horizontal, t.vertical].into_iter().enumerate() {
                    if ui
                        .add_enabled(self.autorise(Action::Repartir(i)), egui::Button::new(n))
                        .clicked()
                    {
                        action = Some(Action::Repartir(i));
                        ui.close();
                    }
                }
            });
            for (oui, nom) in [(true, t.grouper), (false, t.dissocier)] {
                if self.autorise(Action::Groupe(oui)) && ui.button(nom).clicked() {
                    action = Some(Action::Groupe(oui));
                }
            }
        });
        if let Some(a) = action {
            self.executer_action(a, ui.ctx());
        }
    }

    pub(super) fn proprietes(&mut self, ui: &mut egui::Ui) {
        let t = &tr().espaces;
        let j = apparence::jetons();
        let Some(c) = &self.capture else {
            ui.weak(t.vide);
            return;
        };
        let e = &c.edition;
        let selection = e.selection();
        let outil = selection.is_empty();
        let choix: Vec<_> = selection
            .iter()
            .map(|&i| &e.document().annotations[i])
            .collect();
        let courante = choix.first().map_or(self.outil, |a| styles::outil_de(a));
        let mixte = choix.iter().any(|a| styles::outil_de(a) != courante);
        let label = if mixte {
            t.choisis
        } else {
            nom_outil(courante)
        };
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            ui.weak(if outil { t.outil } else { t.selection });
            ui.strong(label);
            if choix.len() > 1 {
                ui.weak(format!("× {}", choix.len()));
            }
        });
        if !outil && !e.peut_organiser() {
            ui.weak(t.protege);
            return;
        }
        if outil && matches!(courante, Outil::Selection | Outil::Cadre | Outil::Rogner) {
            ui.weak(t.tip);
            return;
        }
        let mut couleurs = choix.iter().filter_map(|a| couleur(a));
        let premiere = if outil {
            (!matches!(courante, Outil::Masque | Outil::Projecteur | Outil::Tampon))
                .then_some(self.reglages.couleur)
        } else {
            couleurs.next()
        };
        let mut style = None;
        if let Some(c) = premiere {
            let different = couleurs.any(|v| v != c);
            ui.label(if different {
                format!("{} · {}", t.couleur, t.mixte)
            } else {
                t.couleur.to_owned()
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                for (i, (nom, v)) in palette().into_iter().enumerate() {
                    if composants::pastille(
                        ui,
                        Color32::from_rgb(v.r, v.v, v.b),
                        !different && c == v,
                        nom,
                    )
                    .clicked()
                    {
                        style = Some((COULEUR, i));
                    }
                }
            });
        }
        let tailles: Vec<_> = choix.iter().filter_map(|a| pixels(a)).collect();
        let texte_seul = matches!(choix[..], [Annotation::Texte { .. }]);
        let reglable = Reglable::de(courante, &[]);
        if reglable == Reglable::Tampon && !mixte {
            let actuelle = if outil {
                Some(self.reglages.opacite_du_tampon)
            } else {
                e.opacite_des_tampons()
            };
            ui.label(reglable.titre_des_tailles());
            ui.horizontal_wrapped(|ui| {
                for (i, v) in OPACITES.into_iter().enumerate() {
                    if ui
                        .selectable_label(actuelle == Some(v), libelle(&format!("{v} %")))
                        .clicked()
                    {
                        style = Some((OPACITE, i));
                    }
                }
            });
        }
        if !texte_seul
            && (!tailles.is_empty()
                || matches!(reglable, Reglable::Projecteur | Reglable::Loupe)
                || outil && courante != Outil::Tampon)
            && !(outil && courante == Outil::Masque && self.reglages.motif == Motif::Aplat)
        {
            ui.add_space(3.);
            let titre = match tailles.first() {
                Some(x) if !mixte && tailles.iter().all(|n| n == x) => {
                    format!("{} · {x} px", t.taille)
                }
                Some(_) => format!("{} · {}", t.taille, t.mixte),
                None => reglable.titre_des_tailles().into(),
            };
            ui.label(titre);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                for (i, v) in Taille::TOUTES.iter().enumerate() {
                    let nom = if mixte {
                        [t.petit, t.normal, t.grand][i]
                    } else {
                        reglable
                            .taille(i as u8, *v, self.reglages.forme == FormeEtape::Carre)
                            .1
                    };
                    let actif = if outil {
                        self.reglages.taille == *v
                    } else {
                        let mut r = self.reglages.clone();
                        r.taille = *v;
                        !mixte
                            && choix
                                .iter()
                                .all(|a| crate::modele::objets::meme_taille(a, &r))
                    };
                    if ui.selectable_label(actif, libelle(nom)).clicked() {
                        style = Some((TAILLE, i));
                    }
                }
            });
        }
        let mut delta = 0.;
        if texte_seul {
            ui.horizontal(|ui| {
                ui.label(t.taille);
                if ui.button("−").clicked() {
                    delta = -2.;
                }
                ui.label(format!("{} px", tailles[0]));
                if ui.button("+").clicked() {
                    delta = 2.;
                }
            });
        }
        let mut modification = None;
        if let [i] = selection {
            let i = *i;
            let nom = e
                .document()
                .objets
                .get(&i)
                .map(|v| v.nom.clone())
                .unwrap_or_default();
            let texte = match &e.document().annotations[i] {
                Annotation::Texte { texte, .. } => texte.clone(),
                _ => String::new(),
            };
            let depart = (nom, texte);
            if self
                .poste
                .champ
                .as_ref()
                .is_none_or(|s| s.indice != i || s.depart != depart)
            {
                self.poste.champ = Some(Champ {
                    indice: i,
                    nom: depart.0.clone(),
                    texte: depart.1.clone(),
                    depart,
                });
            }
            let s = self.poste.champ.as_mut().unwrap();
            ui.add_space(5.);
            ui.label(t.nom);
            let r = ui.add(
                TextEdit::singleline(&mut s.nom)
                    .id_salt(("nom-objet", i))
                    .hint_text(nom_outil(courante))
                    .desired_width(f32::INFINITY)
                    .char_limit(96),
            );
            let entree = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if texte_seul {
                ui.label(t.texte);
                ui.add(
                    TextEdit::multiline(&mut s.texte)
                        .id_salt(("texte-objet", i))
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                );
            }
            let change = s.nom != s.depart.0 || s.texte != s.depart.1;
            if change && (entree || ui.button(t.corriger).clicked()) {
                modification = Some((i, s.nom.clone(), s.texte.clone(), s.texte != s.depart.1));
            }
        } else {
            self.poste.champ = None;
        }
        if let Some((cle, index)) = style {
            if outil {
                self.appliquer(ui.ctx(), vec![Evenement::Clic { cle, index }]);
            } else if let Some(c) = &mut self.capture {
                if cle == COULEUR {
                    c.edition.colorer_selection(palette()[index].1);
                } else if cle == OPACITE {
                    c.edition.opacifier_les_tampons(OPACITES[index]);
                } else {
                    let mut r = self.reglages.clone();
                    r.taille = Taille::TOUTES[index];
                    c.edition.dimensionner_selection(&r);
                }
            }
        }
        if let Some(c) = &mut self.capture {
            if delta != 0. {
                c.edition.taille_du_texte_selectionne(delta);
            }
            if let Some((i, nom, texte, change)) = modification {
                if change && !c.edition.corriger_texte(i, &texte) {
                    self.signaler(t.invalide);
                } else {
                    c.edition.modifier_objet(i, Propriete::Nom(nom));
                    self.poste.champ = None;
                }
            }
        }
        ui.add_space(5.);
        if self.profils.confidentiel() || self.confidentielle() {
            ui.colored_label(j.reussite, t.proteger);
        }
    }
}
