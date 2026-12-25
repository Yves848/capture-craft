//! Les corrections d'un guide s'appliquent à une copie de travail. Le geste
//! s'exprime en pixels de l'original, même si le document est rogné.
use super::*;
use crate::{
    actualisation::Prise,
    appli::partage,
    modele::{self, Edition, Motif, Outil, Reglages},
};
use ccraft_coeur::Point;

pub(super) struct Correction {
    rang: usize,
    prise: Prise,
    edition: Edition,
    outil: Outil,
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    debut: Option<Pos2>,
}

impl Correction {
    /// Des annotations que l'étape n'a pas encore.
    pub(super) fn modifiee(&self) -> bool {
        self.edition.est_modifie()
    }
    fn afficher(&mut self, ui: &mut egui::Ui) -> Result<Option<bool>, String> {
        let mut reponse = None;
        let ed = &mut self.edition;
        ui.horizontal_wrapped(|ui| {
            for o in [
                Outil::Selection,
                Outil::Masque,
                Outil::Fleche,
                Outil::Numero,
                Outil::Rectangle,
                Outil::Surligneur,
            ] {
                ui.selectable_value(&mut self.outil, o, modele::nom_outil(o));
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(ed.peut_annuler(), egui::Button::new(tr().editeur.annuler))
                .clicked()
            {
                ed.annuler();
                self.tuiles.clear();
            }
            if ui
                .add_enabled(ed.peut_retablir(), egui::Button::new(tr().editeur.retablir))
                .clicked()
            {
                ed.retablir();
                self.tuiles.clear();
            }
            if ui
                .add_enabled(
                    !ed.selection().is_empty(),
                    egui::Button::new(tr().editeur.supprimer_l_annotation),
                )
                .clicked()
            {
                ed.supprimer_selection();
                self.tuiles.clear();
            }
            if let Some(mut n) = ed.numero_de_la_selection()
                && ui
                    .add(egui::DragValue::new(&mut n).range(1..=9999))
                    .changed()
            {
                ed.renumeroter_selection(n);
                self.tuiles.clear();
            }
            // « Annuler » est déjà pris, à deux boutons de là : il défait le dernier objet.
            if ui.button(tr().maquette.abandonner).clicked() {
                reponse = Some(false)
            }
            if ui
                .add_enabled(
                    ed.est_modifie(),
                    egui::Button::new(tr().mode_operatoire.sauver),
                )
                .clicked()
            {
                reponse = Some(true)
            }
        });
        let g = ed.document().zone_gardee();
        let taille = Vec2::new(g.largeur as f32, g.hauteur as f32);
        if self.tuiles.is_empty() {
            let mut d = ed.document().clone();
            d.cadre = None;
            let image = self
                .prise
                .origine()?
                .aplatir(&d)
                .map_err(|e| e.to_string())?;
            self.tuiles = partage::charger(ui.ctx(), &image);
        }
        let espace = Vec2::new(
            ui.available_width(),
            (ui.ctx().content_rect().height() - 190.).max(100.),
        );
        let k = (espace.x / taille.x).min(espace.y / taille.y).max(0.001);
        let (r, rep) = ui.allocate_exact_size(espace, Sense::click_and_drag());
        let zone = Rect::from_center_size(r.center(), taille * k);
        let p = ui.painter().with_clip_rect(zone);
        for (portion, texture) in &self.tuiles {
            p.image(
                texture.id(),
                Rect::from_min_size(zone.min + portion.min.to_vec2() * k, portion.size() * k),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let pos = |a: Pos2| {
            let a = (zone.clamp(a) - zone.min) / k;
            Point::new(a.x + g.x as f32, a.y + g.y as f32)
        };
        let reglages = Reglages {
            motif: Motif::Aplat,
            ..Default::default()
        };
        if rep.drag_started() || rep.clicked() {
            self.debut = ui
                .input(|i| i.pointer.press_origin())
                .or_else(|| rep.interact_pointer_pos())
                .filter(|a| zone.contains(*a));
            if let Some(a) = self.debut {
                ed.appuyer_avec(self.outil, pos(a), 5. / k, &reglages, false)
            }
        }
        if let Some(a) = self.debut {
            if let Some(b) = rep.interact_pointer_pos() {
                ed.glisser(pos(b));
                if self.outil == Outil::Masque {
                    p.rect_filled(Rect::from_two_pos(a, b), 0., Color32::BLACK);
                } else if self.outil == Outil::Rectangle {
                    p.rect_stroke(
                        Rect::from_two_pos(a, b),
                        0.,
                        Stroke::new(2., Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                } else if a.distance(b) > 2. {
                    p.arrow(a, b - a, Stroke::new(2., Color32::LIGHT_BLUE));
                }
            }
            if rep.clicked() || rep.drag_stopped() {
                ed.relacher(&reglages);
                self.debut = None;
                self.tuiles.clear();
                ui.ctx().request_repaint();
            }
        }
        Ok(reponse)
    }
}
#[cfg(test)]
impl Correction {
    pub(super) fn encadrer(&mut self) {
        let r = Reglages::default();
        let ed = &mut self.edition;
        ed.appuyer_avec(Outil::Rectangle, Point::new(5., 5.), 1., &r, false);
        ed.glisser(Point::new(40., 40.));
        ed.relacher(&r);
        assert!(ed.est_modifie());
    }
}
impl Dialogue {
    pub(super) fn corriger(&mut self, rang: usize) {
        match self.etapes[rang].prise_nommee(rang) {
            Err(e) => self.echec = Some(e),
            Ok(prise) => {
                self.atelier.correction = Some(Correction {
                    rang,
                    edition: Edition::nouvelle(prise.document.clone()),
                    prise,
                    outil: Outil::Selection,
                    tuiles: vec![],
                    debut: None,
                })
            }
        }
    }
    pub(super) fn suivre_correction(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        let Some(mut corr) = self.atelier.correction.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let fenetre = egui::Modal::new(Id::unique("annotations-du-guide")).show(ctx, |ui| {
            ui.set_width(ctx.content_rect().width() * 0.9);
            corr.afficher(ui)
        });
        composants::recentrer(ctx, &fenetre.response);
        match fenetre.inner {
            Ok(Some(true)) => {
                let e = &mut self.etapes[corr.rang];
                corr.prise.document = corr.edition.document().clone();
                e.variante = Some(corr.prise);
                e.suivi = None;
                self.sauvegarder(ctx, c, false);
            }
            Ok(Some(false)) => {}
            Ok(None) => self.atelier.correction = Some(corr),
            Err(e) => self.echec = Some(e),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deux « Annuler » côte à côte, dont l'un fermait tout, se confondaient.
    #[test]
    fn un_seul_bouton_dit_annuler() {
        use super::super::numeros::tests::etape;
        let mut d = Dialogue::new(vec![etape(1, &[1])]);
        d.corriger(0);
        let c = Partage::depuis(Err("vierge".into()));
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        for _ in 0..3 {
            f.passe(vec![], |ui| d.suivre_correction(ui.ctx(), &c));
        }
        let dits = |t: &str| f.textes.iter().filter(|x| x.texte == t).count();
        assert_eq!(dits(tr().editeur.annuler), 1);
        assert_eq!(dits(tr().maquette.abandonner), 1);
    }
}
