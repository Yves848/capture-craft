//! La barre et le panneau de personnalisation sont communs aux deux surfaces.
//! Le changement de profil porte seulement sur les prochains gestes.
use super::*;
use crate::formulaire;
use crate::modele::nom_outil;
use ccraft_coeur::{PROFILS_MAX, Profils};

pub(super) const PROFILS: &str = "profils";
pub(super) const PERSONNALISER: &str = "personnaliser-profils";
pub(super) const AUTRES_OUTILS: &str = "autres-outils";

pub(crate) fn nom_du_profil(profils: &Profils, i: usize) -> &str {
    if i == ccraft_coeur::CONFIDENTIEL {
        tr().partage.confidentiel
    } else if i == 2 {
        tr().profils.complet
    } else {
        &profils.liste[i].nom
    }
}

pub(super) struct Personnalisation {
    depart: Profils,
    edition: Profils,
}

#[derive(Clone, Copy)]
struct Deplacement(usize);

impl Personnalisation {
    fn ajouter(&mut self, dupliquer: bool) {
        let p = &mut self.edition;
        if p.liste.len() >= PROFILS_MAX {
            return;
        }
        let mut ajout = if dupliquer {
            p.liste[p.actif].clone()
        } else {
            Profils::default().liste.remove(0)
        };
        let base = if dupliquer {
            nom_du_profil(p, p.actif)
        } else {
            tr().profils.nouveau
        };
        let base: String = base.chars().take(35).collect();
        ajout.nom = (1..)
            .map(|n| format!("{base} {n}"))
            .find(|nom| !p.liste.iter().any(|a| meme_nom(&a.nom, nom)))
            .unwrap();
        p.actif = p.liste.len();
        p.liste.push(ajout);
    }

    fn montrer(&mut self, ui: &mut egui::Ui) {
        let t = &tr().profils;
        let p = &mut self.edition;
        let nom = nom_du_profil(p, p.actif).to_owned();
        let possible = p.liste.len() < PROFILS_MAX;
        let mut ajout = None;
        ui.horizontal_wrapped(|ui| {
            formulaire::liste(ui, "profils-a-editer", &nom, 194.0, |ui| {
                for i in 0..p.liste.len() {
                    let nom = nom_du_profil(p, i).to_owned();
                    ui.selectable_value(&mut p.actif, i, nom);
                }
            });
            if ui
                .add_enabled(possible, egui::Button::new(t.nouveau))
                .clicked()
            {
                ajout = Some(false)
            }
            if ui
                .add_enabled(possible, egui::Button::new(t.dupliquer))
                .clicked()
            {
                ajout = Some(true)
            }
        });
        if let Some(dupliquer) = ajout {
            self.ajouter(dupliquer);
        }
        let p = &mut self.edition;
        let i = p.actif;
        let profil = &mut p.liste[i];
        ui.add_space(6.0);
        if i < Profils::default().liste.len() {
            if ui.button(t.reinitialiser).clicked() {
                *profil = Profils::default().liste.remove(i);
            }
        } else {
            ui.horizontal(|ui| {
                ui.label(t.nom);
                ui.add(
                    TextEdit::singleline(&mut profil.nom)
                        .id_salt("nom-du-profil")
                        .char_limit(40)
                        .desired_width(240.0),
                );
            });
        }
        let outils = &mut profil.outils;
        ui.add_space(6.0);
        ui.label(RichText::new(t.aide).color(apparence::jetons().texte_second));
        let hauteur = (ui.ctx().content_rect().height() - 282.0).clamp(96.0, 450.0);
        egui::ScrollArea::vertical()
            .max_height(hauteur)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                super::partage::regles(ui, &mut profil.partage, i == ccraft_coeur::CONFIDENTIEL);
                composants::titre_de_section(ui, t.visible);
                let mut mouvement = None;
                let mut enlever = None;
                for (rang, &outil) in outils.iter().enumerate() {
                    let ligne = ui
                        .push_id(rang, |ui| {
                            ui.horizontal(|ui| {
                                let id = ui.make_persistent_id("deplacer-outil");
                                ui.dnd_drag_source(id, Deplacement(rang), |ui| {
                                    let (cadre, _) =
                                        ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                                    icones::dessiner(
                                        ui.painter(),
                                        cadre,
                                        icone_de(outil),
                                        apparence::jetons().icone,
                                        apparence::jetons().fenetre,
                                    );
                                    ui.add_sized(
                                        [128.0, 26.0],
                                        egui::Label::new(nom_outil(outil))
                                            .halign(Align::Min)
                                            .truncate(),
                                    );
                                });
                                ui.monospace(outil.touche().to_ascii_uppercase().to_string());
                                if ui
                                    .add_enabled(rang > 0, egui::Button::new(t.avant))
                                    .clicked()
                                {
                                    mouvement = Some((rang, rang - 1));
                                }
                                if ui
                                    .add_enabled(
                                        rang + 1 < outils.len(),
                                        egui::Button::new(t.apres),
                                    )
                                    .clicked()
                                {
                                    mouvement = Some((rang, rang + 1));
                                }
                                if ui.button(t.retirer).clicked() {
                                    enlever = Some(rang);
                                }
                            })
                            .response
                        })
                        .inner;
                    if let Some(de) = ligne.dnd_hover_payload::<Deplacement>() {
                        let y = if de.0 < rang {
                            ligne.rect.bottom()
                        } else {
                            ligne.rect.top()
                        };
                        ui.painter().hline(
                            ligne.rect.x_range(),
                            y,
                            Stroke::new(2.0, flottant::BLEU),
                        );
                    }
                    if let Some(de) = ligne.dnd_release_payload::<Deplacement>() {
                        mouvement = Some((de.0, rang));
                    }
                }
                if let Some(rang) = enlever {
                    outils.remove(rang);
                }
                if let Some((de, vers)) = mouvement
                    && de < outils.len()
                    && vers < outils.len()
                {
                    let outil = outils.remove(de);
                    outils.insert(vers, outil);
                }
                if outils.len() < Outil::TOUS.len() {
                    composants::titre_de_section(ui, t.masque);
                    ui.horizontal_wrapped(|ui| {
                        for outil in Outil::TOUS {
                            if !outils.contains(&outil)
                                && ui
                                    .button(format!("+ {}", nom_outil(outil)))
                                    .on_hover_text(t.ajouter)
                                    .clicked()
                            {
                                outils.push(outil);
                            }
                        }
                    });
                }
            });
    }
}

impl Appli {
    pub(super) fn selecteur_de_profil(&self) -> Element {
        let t = &tr().profils;
        let p = &self.profils;
        let nom = nom_du_profil(p, p.actif);
        let liste = (0..p.liste.len())
            .map(|i| chrome::Article::new(Icone::Coche, nom_du_profil(p, i)).actif(i == p.actif))
            .collect();
        Element::Menu(Menu {
            cle: PROFILS,
            nom: crate::textes::deux_points(t.titre, nom),
            apercu: Apercu::Profil(nom.into()),
            sections: vec![
                Section::sans_titre(Reglage::Liste(Groupe::new(PROFILS, Genre::Exclusif, liste))),
                Section::sans_titre(Reglage::Liste(Groupe::new(
                    PERSONNALISER,
                    Genre::Actions,
                    vec![chrome::Article::new(Icone::Reglages, t.personnaliser)],
                ))),
            ],
        })
    }

    pub(super) fn outils_du_profil(&self) -> impl Iterator<Item = Outil> + '_ {
        self.profils.liste[self.profils.actif]
            .outils
            .iter()
            .copied()
            .filter(|o| self.session.is_none() || *o != Outil::Rogner)
    }

    pub(super) fn barre_du_profil(&self, limite: usize, familles: bool) -> Vec<Element> {
        let tous = Outil::TOUS
            .into_iter()
            .filter(|o| self.session.is_none() || *o != Outil::Rogner);
        let mut groupe = self.groupe_des_outils(self.outils_du_profil().take(limite));
        let complet = groupe.articles.len() == tous.clone().count();
        if !familles || !complet {
            groupe.coupures.clear();
        }
        let mut elements = vec![];
        if !groupe.articles.is_empty() {
            elements.push(Element::Groupe(groupe));
        }
        if !complet {
            let mut liste = self.groupe_des_outils(tous);
            liste.cle = AUTRES_OUTILS;
            let icone = if self
                .outils_du_profil()
                .take(limite)
                .any(|o| o == self.outil)
            {
                Icone::Plus
            } else {
                icone_de(self.outil)
            };
            elements.push(Element::Menu(Menu {
                cle: AUTRES_OUTILS,
                nom: tr().profils.autres.into(),
                apercu: Apercu::Icone(icone),
                sections: vec![Section::sans_titre(Reglage::Groupe(liste))],
            }));
        }
        elements
    }

    fn memoriser_les_profils(&mut self) -> bool {
        if let Err(raison) = self.configuration.enregistrer_les_profils(&self.profils) {
            self.profils = self.configuration.profils();
            self.signaler((tr().profils.echec)(&raison));
            return false;
        }
        true
    }

    pub(super) fn memoriser_le_style(&mut self) {
        self.profils.liste[self.profils.actif].styles =
            Some(self.styles.vers_theme(&self.theme.nom));
        self.memoriser_les_profils();
    }

    fn charger_le_profil(&mut self) {
        self.proteger_la_capture();
        let profil = &self.profils.liste[self.profils.actif];
        self.styles = Styles::du_theme(profil.styles.as_ref().unwrap_or(&self.theme));
        self.styles.porter_sur(self.outil, &mut self.reglages);
    }

    pub(super) fn activer_le_profil(&mut self, rang: usize) {
        if rang >= self.profils.liste.len()
            || rang == self.profils.actif
            || self
                .capture
                .as_ref()
                .is_some_and(|c| c.edition.geste_en_cours())
        {
            return;
        }
        self.profils.actif = rang;
        if self.memoriser_les_profils() {
            self.charger_le_profil();
        }
    }

    pub(super) fn profil_au_clavier(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input()
            || egui::Popup::is_any_open(ctx)
            || self.personnalisation.is_some()
            || self.en_attente.is_some()
            || self
                .capture
                .as_ref()
                .is_some_and(|c| c.edition.texte_en_cours().is_some() || c.edition.geste_en_cours())
        {
            return;
        }
        let direction = ctx.input(|i| {
            if i.events.iter().any(|e| matches!(e, Event::Ime(_))) {
                return None;
            }
            i.events.iter().find_map(|e| match e {
                Event::Key {
                    key: Key::J,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } if !modifiers.command
                    && !modifiers.alt
                    && !modifiers.ctrl
                    && !modifiers.mac_cmd =>
                {
                    Some(modifiers.shift)
                }
                _ => None,
            })
        });
        if let Some(avant) = direction {
            let n = self.profils.liste.len();
            self.activer_le_profil((self.profils.actif + if avant { n - 1 } else { 1 }) % n);
        }
    }

    pub(super) fn suivre_les_profils(&mut self) {
        let p = self.configuration.profils();
        if self.profils != p {
            self.profils = p;
            self.charger_le_profil();
        }
    }

    pub(super) fn personnaliser(&mut self) {
        self.personnalisation = Some(Personnalisation {
            depart: self.profils.clone(),
            edition: self.profils.clone(),
        });
    }

    pub(super) fn dialogue_des_profils(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.personnalisation.take() else {
            return;
        };
        let t = &tr().profils;
        let mut enregistrer = false;
        let mut annuler = false;
        let cadre = Frame::new()
            .fill(apparence::jetons().fenetre)
            .inner_margin(Margin::same(18))
            .corner_radius(12);
        let modal = egui::Modal::new(Id::unique("personnalisation-profils"))
            .frame(cadre)
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 60.0).clamp(240.0, 500.0));
                ui.heading(t.titre);
                ui.add_space(10.0);
                d.montrer(ui);
                let valide = d.edition.verifier(&[]).is_ok();
                if !valide {
                    composants::echec(ui, t.invalide);
                }
                let conflit = d.depart != self.profils;
                if conflit {
                    composants::echec(ui, t.indisponible);
                }
                ui.separator();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    enregistrer = composants::bouton_principal(
                        ui,
                        Some(Icone::Enregistrer),
                        tr().commun.enregistrer,
                        valide && !conflit,
                        None,
                        None,
                    )
                    .clicked();
                    annuler = composants::bouton_secondaire(ui, tr().commun.annuler).clicked();
                });
            });
        if enregistrer {
            match self.configuration.enregistrer_les_profils(&d.edition) {
                Ok(()) => {
                    self.profils = d.edition;
                    self.charger_le_profil();
                    return;
                }
                Err(raison) => self.signaler((t.echec)(&raison)),
            }
        }
        if !annuler && !modal.should_close() {
            self.personnalisation = Some(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dupliquer_renommer_reordonner_et_reinitialiser_isolement() {
        let depart = Profils::default();
        let mut d = Personnalisation {
            edition: depart.clone(),
            depart: depart.clone(),
        };
        d.ajouter(true);
        assert_eq!(d.edition.actif, 4);
        d.edition.liste[4].nom = "Recette".into();
        d.edition.liste[4].outils.reverse();
        assert_eq!(d.edition.liste[2], depart.liste[2]);
        d.edition.liste[2].outils.clear();
        d.edition.liste[2] = Profils::default().liste.remove(2);
        assert_eq!(d.edition.liste[4].outils[0], Outil::Rogner);
        assert!(d.edition.verifier(&[]).is_ok());
    }
}
