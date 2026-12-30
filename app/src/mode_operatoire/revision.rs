//! Révision par étape. L'approbation globale reste indisponible tant qu'une
//! seule capture ou une légende attend une décision.
use super::*;
use ccraft_coeur::guide::Motif;

fn a_traiter(e: &Etape) -> bool {
    !matches!(e.etat(), Etat::Inchangee | Etat::Validee)
}

pub(super) fn choix(ui: &mut egui::Ui, invite: &str, inv: &Inventaire) -> Option<Fiche> {
    let mut choix = None;
    egui::ComboBox::from_id_salt(invite)
        .selected_text(invite)
        .width(190.)
        .show_ui(ui, |ui| {
            for f in &inv.captures {
                let titre = match &f.projet {
                    Some(p) => format!("{p} · {}", f.nom),
                    None => f.nom.clone(),
                };
                if ui.selectable_label(false, titre).clicked() {
                    choix = Some(f.clone());
                }
            }
        });
    choix
}

pub(super) fn relire(ui: &mut egui::Ui, e: &mut Etape, inventaire: &Inventaire) -> Option<i8> {
    let t = &tr().mode_operatoire;
    let j = apparence::jetons();
    let mut geste = None;
    if let Some(s) = &mut e.suivi
        && s.info.legende != e.legende
    {
        s.info.legende = e.legende.clone();
        s.info.rouvrir();
    }
    let etat = e.etat();
    let a_redessiner = e.a_redessiner().is_some();
    ui.horizontal_wrapped(|ui| {
        let (indice, couleur) = match etat {
            Etat::Inchangee => (0, j.reussite),
            Etat::ARevoir => (1, j.texte),
            Etat::NonVerifiee => (2, j.texte_second),
            Etat::Confidentialite => (3, j.erreur),
            Etat::Validee => (4, j.reussite),
        };
        ui.add_sized(
            [144., 24.],
            egui::Label::new(RichText::new(t.etats[indice]).color(couleur))
                .halign(egui::Align::Min),
        );
        if let Some(s) = &mut e.suivi {
            if ui.button(t.agrandir).clicked() {
                geste = Some(3)
            }
            if let Some(m) = s.incident {
                ui.colored_label(
                    j.erreur,
                    match m {
                        Motif::SourceAbsente => t.absence,
                        Motif::SourceModifiee => t.modifiee,
                        _ => t.guide_invalide,
                    },
                );
            } else {
                let masque = s.info.masque_a_controler();
                let valide = matches!(etat, Etat::Validee | Etat::Inchangee);
                if a_redessiner {
                    ui.label(t.numero_perime);
                }
                let label = if masque {
                    t.masques
                } else if valide {
                    t.revoir
                } else {
                    t.valider
                };
                if ui
                    .add_enabled(
                        !s.info.conflit && !a_redessiner,
                        egui::Button::new(label).min_size(Vec2::new(192., 24.)),
                    )
                    .clicked()
                {
                    if masque {
                        s.info.verifier_masques();
                    } else if valide {
                        s.info.rouvrir();
                    } else {
                        if s.info.etat == Etat::NonVerifiee {
                            s.info.rouvrir();
                        }
                        s.info.valider();
                    }
                }
            }
        }
        if ui.button(tr().commun.annoter).clicked() {
            geste = Some(5);
        }
        if ui.button(tr().actualisation.actualiser).clicked() {
            geste = Some(4);
        }
        if let Some(f) = choix(ui, t.rattacher, inventaire) {
            e.variante = None;
            e.nom = f.nom.clone();
            e.fiche = f;
            e.suivi = None;
        }
    });
    geste
}

/// Les fichiers de l'image que montre l'étape `e` : les siens, ceux d'une autre, ou ceux d'une
/// langue. `dossier` est celui que nomme la lecture du guide.
fn fichiers_de<'a>(etapes: &'a [Etape], e: &'a Etape, dossier: Option<&str>) -> &'a Fiche {
    let Some(dossier) = dossier else {
        return &e.fiche;
    };
    match dossier.split_once('/') {
        Some((_, code)) => e.ecrans.get(code).map(|p| &p.fiche),
        None => etapes.iter().find(|e| e.id == dossier).map(|e| &e.fiche),
    }
    .unwrap_or(&e.fiche)
}

/// Les images entières, lues hors du fil de l'interface. À demander une fois par passe.
pub(super) fn entieres<'a>(place: &'a mut Option<Apercus>, ctx: &egui::Context) -> &'a mut Apercus {
    let entieres = place.get_or_insert_with(|| Apercus::entiers(ctx));
    entieres.nouvelle_image();
    entieres
}

/// L'image d'une étape jusqu'à ses bords, jamais plus grande que ses pixels ni que `hauteur`.
pub(super) fn entiere(ui: &mut egui::Ui, entieres: &mut Apercus, f: &Fiche, hauteur: f32) {
    let Some(signature) = f.signature else {
        ui.label(tr().classement.indisponible);
        return;
    };
    match entieres.apercu(&f.visible, signature) {
        Apercu::Pret(tex) | Apercu::Attente(Some(tex)) => {
            let image = egui::Image::new(tex)
                .fit_to_original_size(1. / ui.ctx().pixels_per_point())
                .max_size(Vec2::new(ui.available_width(), hauteur));
            ui.add(image);
        }
        Apercu::Attente(None) => {
            ui.spinner();
        }
        Apercu::Echec(e) => {
            ui.colored_label(apparence::jetons().erreur, e);
        }
    }
}

impl Dialogue {
    pub(super) fn commandes_guide(
        &mut self,
        ui: &mut egui::Ui,
        c: &Partage,
        inventaire: &Inventaire,
    ) {
        let t = &tr().mode_operatoire;
        let j = apparence::jetons();
        if self.atelier.prive {
            ui.colored_label(j.erreur, t.prive);
            return;
        }
        if self.atelier.catalogue.is_none() {
            match versions::catalogue(c) {
                Ok(l) => self.atelier.catalogue = Some(l),
                Err(e) => {
                    self.echec = Some(e);
                    self.atelier.catalogue = Some(vec![]);
                }
            }
        }
        let mut ouvrir = None;
        let restant = self.etapes.iter().filter(|e| a_traiter(e)).count();
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr().procedure.titre).clicked() {
                self.atelier.procedure = Some(Default::default());
            }
            let liste = self.atelier.catalogue.as_deref().unwrap_or_default();
            egui::ComboBox::from_id_salt("versions-guide")
                .width(185.)
                .selected_text(t.ouvrir)
                .show_ui(ui, |ui| {
                    if liste.is_empty() {
                        ui.label(t.aucune);
                    }
                    for (p, texte) in liste {
                        if ui.selectable_label(false, texte).clicked() {
                            ouvrir = Some(p.clone());
                        }
                    }
                });
            if let Some(f) = choix(ui, t.ajouter, inventaire) {
                let e = Etape::nouvelle(f.clone(), f.nom);
                self.atelier.montrer = Some(e.id.clone());
                self.etapes.push(e);
            }
            if ui
                .add_enabled(!self.etapes.is_empty(), egui::Button::new(t.sauver))
                .clicked()
            {
                self.sauvegarder(ui.ctx(), c, false);
            }
        });
        if !self.etapes.is_empty()
            && self.atelier.version.is_none()
            && ui.button(tr().illustration.lot).clicked()
        {
            self.illustrer();
        }
        if !self.etapes.is_empty() && ouvrir.is_some() {
            self.atelier.remplacement = ouvrir.take();
        }
        if self.atelier.remplacement.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.ouvrir_confirmer);
                if ui.button(tr().commun.annuler).clicked() {
                    self.atelier.remplacement = None;
                }
                if ui.button(t.confirmer).clicked() {
                    ouvrir = self.atelier.remplacement.take();
                }
            });
        }
        if let Some(p) = ouvrir
            && let Err(e) = self.ouvrir_dossier(p, inventaire, c)
        {
            self.echec = Some(e)
        }
        if let Some(m) = &self.atelier.message {
            ui.colored_label(j.reussite, m);
        }
        if let Some(date) = self.atelier.version.as_ref().map(|v| v.guide.date.clone()) {
            ui.horizontal_wrapped(|ui| {
                let titre = if self.version_prete() {
                    t.validee
                } else {
                    t.brouillon
                };
                ui.label(format!("{titre} · {date}"));
                ui.strong(format!(
                    "{}  {restant} / {}",
                    t.progression,
                    self.etapes.len()
                ));
                ui.checkbox(&mut self.atelier.filtre, t.filtre);
                if ui
                    .add_enabled(restant > 0, egui::Button::new(t.suivante))
                    .clicked()
                    || ui.input(|i| i.key_pressed(egui::Key::F6))
                {
                    let start = self
                        .etapes
                        .iter()
                        .position(|e| Some(&e.id) == self.atelier.cible.as_ref())
                        .map_or(0, |i| i + 1);
                    if let Some(e) = self
                        .etapes
                        .iter()
                        .cycle()
                        .skip(start)
                        .take(self.etapes.len())
                        .find(|e| a_traiter(e))
                    {
                        self.atelier.cible = Some(e.id.clone());
                        self.atelier.montrer = Some(e.id.clone());
                        self.atelier.apercu = false;
                    }
                }
                if ui
                    .button(if self.atelier.apercu {
                        t.termine
                    } else {
                        t.apercu_guide
                    })
                    .clicked()
                {
                    self.atelier.apercu = !self.atelier.apercu;
                }
            });
            ui.horizontal_wrapped(|ui| {
                let action = if self.version_prete() {
                    tr().lecture_guide.lire
                } else {
                    tr().lecture_guide.apercu
                };
                if composants::bouton_secondaire(ui, action).clicked() {
                    self.ouvrir_lecture();
                }
                if composants::bouton_principal(
                    ui,
                    None,
                    t.approuver,
                    restant == 0 && !self.etapes.is_empty() && !self.version_prete(),
                    None,
                    None,
                )
                .clicked()
                {
                    self.sauvegarder(ui.ctx(), c, true);
                }
                if ui
                    .add_enabled(
                        !self.etapes.is_empty(),
                        egui::Button::new(tr().lecture_guide.titre),
                    )
                    .clicked()
                {
                    self.atelier.parcours = Some(Default::default());
                }
                if !self.etapes.is_empty() && ui.button(tr().illustration.lot).clicked() {
                    self.illustrer();
                }
            });
            self.commandes_texte(ui);
            self.choisir_langue(ui);
            if !self.version_prete() {
                ui.colored_label(j.texte_second, t.revision_requise);
            }
        }
    }

    /// Le guide tel qu'il se lira, dans la langue choisie : chaque image entière.
    pub(super) fn previsualiser(&mut self, ui: &mut egui::Ui, hauteur: Option<f32>) {
        let langue = self.atelier.langue.as_deref();
        let lecture = self.proposition().and_then(|g| g.lecture(langue));
        let titre = lecture
            .as_ref()
            .map_or_else(|| self.titre_ou_defaut(), |l| l.guide.titre.clone());
        let entieres = entieres(&mut self.atelier.entieres, ui.ctx());
        super::defiler(ui, hauteur, |ui| {
            ui.heading(titre);
            if langue.is_some() && lecture.is_none() {
                ui.label(tr().lecture_guide.manque_traduction);
                return;
            }
            for (i, e) in self.etapes.iter().enumerate() {
                ui.separator();
                let mot = lecture
                    .as_ref()
                    .map_or(tr().mode_operatoire.etape, |l| l.terme.as_str());
                ui.strong(format!("{} {}", mot, i + 1));
                ui.label(lecture.as_ref().map_or(&e.legende, |l| &l.lignes[i]));
                let image = lecture.as_ref().map(|l| l.images[i].dossier.as_str());
                entiere(
                    ui,
                    entieres,
                    fichiers_de(&self.etapes, e, image),
                    f32::INFINITY,
                );
                if langue.is_none_or(|l| l == "original")
                    && let Some(ajout) = e.suivi.as_ref().and_then(|s| s.info.ajout.as_ref())
                {
                    ui.label(ajout);
                }
            }
        });
    }

    pub(super) fn examiner(&mut self, rang: usize, c: &Partage) {
        use crate::comparaison::{Comparaison, Source};
        let e = &self.etapes[rang];
        let Some(s) = &e.suivi else { return };
        let comparer = || {
            let a = Source::fichier(&e.fiche.visible, c)?;
            let b = if s.incident == Some(Motif::SourceModifiee) {
                Source::fichier(&s.info.source, c)?
            } else {
                Source::nouvelle((*a.image).clone(), e.nom.clone(), None)
            };
            let mut examen = Comparaison::nouvelle(a, b, c);
            examen.proteger();
            Ok::<_, String>(examen)
        };
        match comparer() {
            Ok(examen) => self.atelier.examen = Some(examen),
            Err(e) => self.echec = Some(e),
        }
    }
}
