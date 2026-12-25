//! Ce qu'une fermeture perdrait sans un mot : les prises d'une procédure que rien n'a encore
//! écrites, et la nouvelle prise d'une étape, reçue et pas encore acceptée (critère 108.3).
//!
//! Fermer la fenêtre, ou « Quitter », les retient une fois, et dit comment les garder. Un bouton
//! qui les abandonne pose la question.
use super::*;

/// Ce qu'on a demandé, et qui perdrait la nouvelle prise d'une série suspendue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Abandon {
    /// Fermer le guide.
    Guide,
    /// Arrêter la série.
    Serie,
    /// Actualiser une autre étape.
    Etape(usize),
}

impl Dialogue {
    /// Vrai, une seule fois, si fermer la fenêtre perdrait des prises : elle dit lesquelles.
    pub fn retenir(&mut self) -> bool {
        if let Some(s) = &mut self.atelier.procedure {
            return s.retenir();
        }
        if !self.atelier.serie.retenir() {
            return false;
        }
        self.echec = Some(tr().actualisation.a_la_fermeture.into());
        true
    }

    /// Fait ce qu'on demande, ou pose d'abord la question si une prise s'y perdrait.
    pub(super) fn abandonner(&mut self, quoi: Abandon) -> Option<Issue> {
        if self.atelier.serie.prise_recue() {
            self.atelier.abandon = Some(quoi);
            return None;
        }
        self.faire_l_abandon(quoi)
    }

    fn faire_l_abandon(&mut self, quoi: Abandon) -> Option<Issue> {
        self.atelier.abandon = None;
        self.atelier.serie.arreter();
        match quoi {
            Abandon::Guide => return Some(Issue::Annuler),
            Abandon::Serie => {}
            Abandon::Etape(rang) => self.actualiser(Some(rang)),
        }
        None
    }

    /// La question en suspens, au-dessus des boutons du dialogue.
    pub(super) fn question_d_abandon(&mut self, ui: &mut egui::Ui) -> Option<Issue> {
        let quoi = self.atelier.abandon?;
        let t = &tr().actualisation;
        ui.add_space(10.0);
        composants::echec(ui, t.abandonner_la_prise);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.reprendre).clicked() {
                self.atelier.abandon = None;
                self.atelier.serie.reprendre();
            }
            if ui.button(t.abandonner).clicked() {
                ui.ctx().request_repaint();
                return self.faire_l_abandon(quoi);
            }
            None
        })
        .inner
    }
}

#[cfg(test)]
impl Dialogue {
    /// Une procédure en cours, avec une prise.
    pub(crate) fn avec_une_procedure() -> Self {
        let mut d = Self::new(vec![]);
        d.atelier.procedure = Some(super::procedure::Session::avec_une_prise());
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actualisation::Prise;
    use ccraft_coeur::ImageRvba;

    /// Un guide de deux étapes, la série suspendue sur la première, sa nouvelle prise reçue.
    fn serie_suspendue(prise: bool) -> Dialogue {
        let image = ImageRvba::new(40, 30, [200; 40 * 30 * 4].to_vec()).unwrap();
        let etape = |id: &str| {
            let fiche = versions::representation(Path::new(""), id, true, None);
            let mut e = Etape::nouvelle(fiche, id.into());
            e.variante = Some(Prise::image(&image).unwrap());
            e
        };
        let mut d = Dialogue::new(vec![etape("a"), etape("b")]);
        d.actualiser(None);
        let c = Partage::depuis(Err("vierge".into()));
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            d.suivre_actualisation(ui.ctx(), &c);
        });
        sortie.textures_delta.clear();
        if prise {
            let a = d.actualisation().unwrap();
            a.recevoir(Prise::image(&image), &c, &ctx);
        }
        d.atelier.serie.suspendre();
        d
    }

    #[test]
    fn fermer_retient_une_fois_les_prises_d_une_procedure() {
        assert!(!Dialogue::new(vec![]).retenir(), "rien à perdre");
        let mut d = Dialogue::avec_une_procedure();
        assert!(d.retenir());
        assert!(d.atelier.procedure.is_some());
        assert!(!d.retenir(), "la redemande abandonne");
    }

    #[test]
    fn fermer_retient_une_fois_la_prise_d_une_serie() {
        assert!(!serie_suspendue(false).retenir(), "aucune prise reçue");
        let mut d = serie_suspendue(true);
        assert!(d.retenir());
        assert!(d.echec.is_some(), "la fenêtre dit pourquoi");
        assert!(!d.retenir());
        // Le dire n'empêche pas de l'accepter, seule façon de la garder.
        d.atelier.serie.reprendre();
        assert!(d.actualisation().unwrap().acceptable());
    }

    /// « Annuler » fermait le guide, et la prise avec lui ; « Arrêter la série » et « Actualiser »
    /// une autre étape la perdaient aussi.
    #[test]
    fn abandonner_la_prise_d_une_serie_suspendue_se_confirme() {
        for quoi in [Abandon::Guide, Abandon::Serie, Abandon::Etape(1)] {
            let mut d = serie_suspendue(true);
            assert_eq!(d.abandonner(quoi), None, "{quoi:?}");
            assert_eq!(d.atelier.abandon, Some(quoi));
            assert!(d.atelier.serie.prise_recue(), "{quoi:?}");
            let issue = d.faire_l_abandon(quoi);
            assert_eq!(issue.is_some(), quoi == Abandon::Guide);
            assert!(!d.atelier.serie.prise_recue());
        }
        // Rien à perdre : pas de question.
        let mut d = serie_suspendue(false);
        assert_eq!(d.abandonner(Abandon::Guide), Some(Issue::Annuler));
    }
}
