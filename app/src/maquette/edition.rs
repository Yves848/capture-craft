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
/// Les textes reconnus dans une sélection, et leur place.
fn textes_lus(candidats: &[Candidat], z: RectPx) -> impl Iterator<Item = (RectPx, &str)> {
    candidats
        .iter()
        .filter(move |c| illustration::contient(z, c.zone))
        .filter_map(|c| Some((c.zone, c.texte.as_deref()?)))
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
        if let Some((_, s)) = textes_lus(candidats, o.source).next()
            && ui.button(t.entrer).clicked()
        {
            o.texte = s.into()
        }
        ui.add(
            egui::TextEdit::multiline(&mut o.texte)
                .id_salt("libelle-de-la-retouche")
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
/// Aligne la retouche choisie sur un composant repéré, ou les autres sur la première.
pub(super) fn aligner_la_rangee(
    operations: &mut [Operation],
    choisie: Option<usize>,
    repere: Option<RectPx>,
    vertical: bool,
    part: u32,
) {
    let sur = match repere {
        Some(r) => r,
        None => match operations.iter().find(|o| mobile(o)) {
            Some(o) => o.destination,
            None => return,
        },
    };
    let seule = choisie.filter(|&i| repere.is_some() && operations.get(i).is_some_and(mobile));
    for (i, o) in operations.iter_mut().enumerate() {
        if mobile(o) && seule.is_none_or(|s| s == i) {
            let place = aligner(o.destination, sur, vertical, part);
            if place != o.destination {
                o.destination = place;
                o.superposer = false
            }
        }
    }
}
/// Une retouche active qui a une destination à elle.
fn mobile(o: &Operation) -> bool {
    o.active
        && matches!(
            o.action,
            Action::Deplacer | Action::Dupliquer | Action::Libelle
        )
}
/// Le nom d'un composant repéré, dans une liste : son texte, ou sa place.
fn designer(c: &Candidat) -> String {
    let z = c.zone;
    match &c.texte {
        Some(s) => (tr().maquette.repere)(&s.chars().take(24).collect::<String>(), z.x, z.y),
        None => format!("{}, {} · {} × {}", z.x, z.y, z.largeur, z.hauteur),
    }
}
impl Atelier {
    /// Prend un composant repéré avec l'outil en main. D'un bouton, le libellé laisse l'icône ;
    /// une zone tracée à la main reste celle qu'on a tracée.
    pub(super) fn prendre(&mut self, i: usize) {
        let Candidat {
            mut zone,
            ref texte,
        } = self.candidats[i];
        let texte = texte.clone();
        if self.outil == Action::Libelle && texte.is_none() {
            let mut lus = textes_lus(&self.candidats, zone).map(|l| l.0);
            zone = match (lus.next(), lus.next()) {
                (lu, None) => self.scene.sans_icone(zone, lu),
                _ => zone,
            }
        }
        self.ajouter(zone, texte)
    }
    pub(super) fn ajouter(&mut self, z: RectPx, texte: Option<String>) {
        if !self.scene.libre(z) {
            self.message = Some(tr().maquette.conflit.into());
            return;
        }
        let mut o = if self.outil == Action::Libelle {
            // Un texte reconnu dans la sélection affine la mesure.
            let lu = texte
                .as_deref()
                .or_else(|| textes_lus(&self.candidats, z).next().map(|l| l.1));
            self.scene
                .estimer(z, lu)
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
            self.poser_a_cote(self.etat(), &mut o)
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
            (self.scene.rendre(v.etat(), false)?, designation(v))
        } else {
            (self.scene.observee()?, t.observer.into())
        };
        let mut comparaison = Comparaison::nouvelle(
            Source::nouvelle(image, nom, Some(self.scene.document().clone())),
            Source::nouvelle(
                self.scene.rendre(self.etat(), false)?,
                designation(self.variante()),
                Some(self.scene.document().clone()),
            ),
            c,
        );
        comparaison.proteger();
        comparaison.constater();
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
                        .id_salt("nom-de-la-variante")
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
                self.retirer_la_variante();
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
            // Les contours se choisissent dans la proposition.
            if self.vue != Vue::Proposee {
                self.vue = Vue::Proposee;
                self.invalider()
            }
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
                });
                let signalee = self.fautives.iter().find(|f| f.0 == i).map(|f| f.1);
                let protegee = (o.active && !self.scene.permet(o)).then_some(Refus::Protection);
                if let Some(r) = signalee.or(protegee) {
                    ui.colored_label(apparence::jetons().erreur, motif(r));
                }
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
            if mobile(o) {
                // Ce qui l'entoure dans la proposition : les composants restés en place, et la
                // destination des autres retouches.
                let (source, place) = (o.source, o.destination);
                let garde_la_source = o.action == Action::Dupliquer;
                let autres = e
                    .operations
                    .iter()
                    .enumerate()
                    .filter(|(j, o)| *j != i && o.active)
                    .map(|(_, o)| o.destination);
                let voisins = self
                    .candidats
                    .iter()
                    .map(|c| c.zone)
                    .filter(|z| garde_la_source || !illustration::touche(source, *z))
                    .chain(garde_la_source.then_some(source))
                    .chain(autres);
                let [cote, hauteur] = ecarts(place, voisins);
                ui.label((t.voisins)(cote, hauteur));
            }
            let o = &mut e.operations[i];
            let chevauche = |f: &(usize, Refus)| {
                f.0 == i && matches!(f.1, Refus::Collision | Refus::Recouvrement)
            };
            if self.fautives.iter().any(chevauche) || o.superposer {
                ui.checkbox(&mut o.superposer, t.accepter);
            }
        }
        let mobiles = e.operations.iter().filter(|o| mobile(o)).count();
        if mobiles > 1 || mobiles == 1 && !self.candidats.is_empty() {
            ui.collapsing(t.aligner, |ui| {
                // Les composants repérés les plus proches, sans celui qu'on déplace.
                let choisie = self.selection.and_then(|i| e.operations.get(i));
                let mut proches: Vec<&Candidat> = self
                    .candidats
                    .iter()
                    .filter(|c| choisie.is_none_or(|o| !illustration::touche(o.source, c.zone)))
                    .collect();
                if let Some(o) = choisie {
                    let milieu = |z: RectPx| (2 * z.x + z.largeur, 2 * z.y + z.hauteur);
                    let (x, y) = milieu(o.destination);
                    proches.sort_by_key(|c| {
                        let (u, v) = milieu(c.zone);
                        u.abs_diff(x) + v.abs_diff(y)
                    });
                }
                ui.label(t.sur);
                egui::ComboBox::from_id_salt("repere-alignement")
                    .width(ui.available_width().min(220.))
                    .selected_text(match self.repere {
                        None => t.premiere.to_owned(),
                        Some(r) => self
                            .candidats
                            .iter()
                            .find(|c| c.zone == r)
                            .map_or(String::new(), designer),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.repere, None, t.premiere);
                        for c in proches.iter().take(16) {
                            ui.selectable_value(&mut self.repere, Some(c.zone), designer(c));
                        }
                    });
                for (vertical, noms) in [
                    (false, [t.gauche, t.centre, t.droite]),
                    (true, [t.haut, t.milieu, t.bas]),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        for (part, nom) in noms.into_iter().enumerate() {
                            if ui.button(nom).clicked() {
                                aligner_la_rangee(
                                    &mut e.operations,
                                    self.selection,
                                    self.repere,
                                    vertical,
                                    part as u32,
                                );
                            }
                        }
                    });
                }
                let mut rangee: Vec<_> = e.operations.iter_mut().filter(|o| mobile(o)).collect();
                if rangee.len() > 1 && ui.button(t.repartir).clicked() {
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
            let propose = e.titre_propose(en());
            ui.add(
                egui::TextEdit::singleline(&mut e.titre)
                    .id_salt("titre-du-ticket")
                    .hint_text(propose)
                    .desired_width(f32::INFINITY),
            );
            ui.add(
                egui::TextEdit::multiline(&mut e.description)
                    .id_salt("description-du-ticket")
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.add_enabled(
                self.scene.document().cadre.is_none(),
                egui::Checkbox::new(&mut e.reperes, t.reperes),
            );
            ui.label(t.liste);
            let proposee = e.resume(en());
            let mut liste = e.descriptif.clone().unwrap_or_else(|| proposee.clone());
            if ui
                .add(
                    egui::TextEdit::multiline(&mut liste)
                        .id_salt("liste-du-ticket")
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                e.descriptif = (liste != proposee).then_some(liste)
            }
            if e.descriptif.is_some() && ui.button(t.liste_proposee).clicked() {
                e.descriptif = None
            }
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
            ui.horizontal(|ui| {
                let nom = ui.label(tr().comparaison.seuil).id;
                ui.add(
                    egui::Slider::new(&mut self.regles.seuil_pourcent, 0.0..=10.0)
                        .suffix(" %")
                        .decimales(),
                )
                .labelled_by(nom);
            });
        }
        self.modifier(e);
    }
}
