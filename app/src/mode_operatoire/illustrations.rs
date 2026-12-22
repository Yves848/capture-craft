//! L'application d'une recette se prépare à part. Ni l'étape ouverte ni la
//! galerie ne sont modifiées si l'auteur interrompt le lot.
use super::*;
use crate::{
    actualisation::Prise,
    illustration::{Atelier, Issue as Decision},
};
use ccraft_coeur::illustration::{self, Illustration, Style};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Lot {
    rang: usize,
    actif: Option<Atelier>,
    terminees: BTreeMap<String, Prise>,
    exclues: Vec<String>,
    echecs: Vec<String>,
    communes: BTreeMap<String, Illustration>,
    recette: Option<Style>,
    pause: bool,
    erreur: Option<String>,
}

impl Lot {
    fn suivant(&mut self) {
        self.rang += 1;
        self.actif = None;
        self.erreur = None;
    }
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage, etapes: &[Etape]) -> Option<bool> {
        let t = &tr().illustration;
        let mut fin = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "{} / {}",
                (self.rang + 1).min(etapes.len()),
                etapes.len()
            ));
            for (titre, n) in [
                (t.traite, self.terminees.len()),
                (t.ecarte, self.exclues.len()),
                (t.echec_lot, self.echecs.len()),
            ] {
                ui.label(format!("{titre} · {n}"));
            }
            if self.rang < etapes.len()
                && ui
                    .button(if self.pause { t.lot_suite } else { t.lot_pause })
                    .clicked()
            {
                self.pause = !self.pause;
            }
        });
        if self.pause || self.rang == etapes.len() {
            ui.label(t.lot_aide);
            if ui.button(tr().commun.annuler).clicked() {
                return Some(false);
            }
            if !self.pause
                && ui
                    .add_enabled(!self.terminees.is_empty(), egui::Button::new(t.serie))
                    .clicked()
            {
                return Some(true);
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, e) in etapes.iter().enumerate() {
                    let statut = if self.terminees.contains_key(&e.id) {
                        t.traite
                    } else if self.exclues.contains(&e.id) {
                        t.ecarte
                    } else if self.echecs.contains(&e.id) {
                        t.echec_lot
                    } else {
                        continue;
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{} · {statut} · {}", i + 1, e.nom));
                        if ui.button(t.nouvel_essai).clicked() {
                            self.rang = i;
                            self.actif = None;
                            self.erreur = None;
                            self.pause = false;
                            self.terminees.remove(&e.id);
                            self.echecs.retain(|id| id != &e.id);
                            self.exclues.retain(|id| id != &e.id);
                        }
                    });
                }
            });
            return None;
        }
        let e = &etapes[self.rang];
        if self.terminees.contains_key(&e.id)
            || self.exclues.contains(&e.id)
            || self.echecs.contains(&e.id)
        {
            self.suivant();
            ui.ctx().request_repaint();
            return None;
        }
        if self.actif.is_none() && self.erreur.is_none() {
            match e.prise() {
                Ok(p) => {
                    let mut a = Atelier::nouveau(p, c);
                    if let Some(style) = &self.recette
                        && a.courant.objets.is_empty()
                    {
                        a.courant.style = style.clone();
                    }
                    self.actif = Some(a);
                }
                Err(raison) => self.erreur = Some(raison),
            }
        }
        if let Some(erreur) = &self.erreur {
            ui.colored_label(apparence::jetons().erreur, erreur);
            if ui.button(t.nouvel_essai).clicked() {
                self.erreur = None;
            }
            if ui.button(t.exclure).clicked() {
                self.echecs.push(e.id.clone());
                self.suivant();
            }
            if ui.button(tr().commun.annuler).clicked() {
                return Some(false);
            }
            return None;
        }
        let a = self.actif.as_mut()?;
        let source = a.prise.document.origine.sha256.clone();
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.copie).clicked() {
                self.communes.insert(source.clone(), a.courant.clone());
            }
            if let Some(commune) = self.communes.get(&source)
                && ui.button(t.commun).clicked()
            {
                a.modifier(|i, _| *i = commune.clone());
            }
            if ui.button(t.variante).clicked() {
                let cibles: Vec<_> = illustration::cibles(&a.prise.document).collect();
                a.modifier(|i, _| {
                    for o in &mut i.objets {
                        if cibles.iter().any(|p| illustration::dans(o.cadre, *p)) {
                            o.conserve = true;
                        }
                    }
                });
            }
        });
        match a.afficher(ui, c, true) {
            Some(Decision::Annuler) => fin = Some(false),
            Some(Decision::Exclure) => {
                self.exclues.push(e.id.clone());
                self.suivant();
            }
            Some(Decision::Appliquer(i)) => {
                self.recette = Some(a.courant.style.clone());
                let mut p = a.prise.clone();
                p.document.illustration = i;
                self.terminees.insert(e.id.clone(), p);
                self.suivant();
            }
            None => {}
        }
        fin
    }
}
impl Dialogue {
    pub(super) fn illustrer(&mut self) {
        self.atelier.illustrations = Some(Lot::default());
    }
    pub(super) fn suivre_illustrations(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        let Some(mut lot) = self.atelier.illustrations.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let issue = egui::Modal::new(Id::unique("simplifier-serie"))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 60.).max(380.));
                ui.set_height((ctx.content_rect().height() - 60.).max(210.));
                lot.panneau(ui, c, &self.etapes)
            })
            .inner;
        match issue {
            Some(true) => {
                for e in &mut self.etapes {
                    if let Some(p) = lot.terminees.remove(&e.id) {
                        e.variante = Some(p);
                        e.suivi = None;
                    }
                }
                self.sauvegarder(ctx, c, false);
            }
            Some(false) => {}
            None => self.atelier.illustrations = Some(lot),
        }
        true
    }
}
