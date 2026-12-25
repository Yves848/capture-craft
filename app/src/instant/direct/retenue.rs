//! Ce qu'une fermeture perdrait sans un mot : les étapes qu'aucun brouillon ne porte, et une démo
//! enregistrée que personne n'a ouverte (critères 228.2 et 237.2).
//!
//! Fermer la bibliothèque, ou « Quitter », les retient et dit comment les garder.
//! « Fermer et effacer » pose la question. Le public, lui, n'attend pas la réponse : il est mis
//! en attente avant.
use super::*;
use crate::composants;

#[derive(Default)]
pub(super) struct Retenue {
    /// Les étapes, telles que le dernier brouillon les a écrites.
    ecrites: Vec<Scene>,
    /// Ce qui se perdait quand la fermeture a été retenue.
    dite: Option<[usize; 2]>,
    /// La question est à l'écran.
    posee: bool,
    /// C'est la fenêtre qu'on fermait.
    fenetre: bool,
}

impl Presentation {
    /// Les étapes hors de tout brouillon, et les prises d'une démo.
    fn a_perdre(&self) -> [usize; 2] {
        let garde = |e: &&Scene| !self.retenue.ecrites.iter().any(|g| g.pareille(e));
        let etapes = self.etapes.iter().filter(garde).count();
        [etapes, self.enregistrement.film.nombre()]
    }

    /// Le brouillon porte les étapes telles qu'elles sont : une correction recommence à compter.
    pub(super) fn noter_le_brouillon(&mut self) {
        self.retenue = Retenue {
            ecrites: self.etapes.clone(),
            ..Default::default()
        };
    }

    /// La bibliothèque va se fermer. Vrai, une fois pour ce qui est là, si elle perdrait un
    /// travail : l'atelier dit lequel. La diffusion s'arrête dans tous les cas.
    pub(crate) fn retenir(&mut self) -> bool {
        self.suspendre();
        let perdu = self.a_perdre();
        // La question encore à l'écran : cette redemande y répond. « Continuer » l'a refermée.
        let redemande = self.retenue.posee && self.retenue.dite == Some(perdu);
        if perdu == [0, 0] || redemande {
            return false;
        }
        self.retenue.dite = Some(perdu);
        self.retenue.posee = true;
        self.retenue.fenetre = true;
        true
    }

    /// « Fermer et effacer » : aussitôt s'il n'y a rien à perdre, sinon la question.
    pub(super) fn demander_la_fin(&mut self) {
        self.suspendre();
        self.quitter = self.a_perdre() == [0, 0];
        self.retenue.posee = !self.quitter;
        self.retenue.fenetre = false;
    }

    /// On a renoncé à ce travail alors que la fenêtre se fermait : elle se ferme.
    pub(crate) fn ferme_la_fenetre(&self) -> bool {
        self.quitter && self.retenue.fenetre
    }

    /// La fenêtre qu'on fermait attend la réponse.
    pub(crate) fn retient_la_fermeture(&self) -> bool {
        self.retenue.posee && self.retenue.fenetre
    }

    /// La question, en haut de l'atelier, tant qu'il reste quelque chose à perdre.
    pub(super) fn question(&mut self, ui: &mut egui::Ui) {
        let [etapes, prises] = self.a_perdre();
        self.retenue.posee &= etapes + prises > 0;
        if !self.retenue.posee {
            return;
        }
        let t = &tr().direct;
        let dit = (t.a_perdre)(etapes, prises > 0);
        if composants::question(ui, &mut self.retenue.posee, &dit, t.quitter, t.rester) {
            self.quitter = true;
        }
    }

    pub(super) fn question_posee(&self) -> bool {
        self.retenue.posee
    }
}

#[cfg(test)]
impl Presentation {
    /// Une présentation montrée au public, avec une étape gardée.
    pub(crate) fn montree_avec_une_etape(c: &Partage) -> Self {
        let mut p = Self::nouvelle(c);
        p.simuler().unwrap();
        p.garder().unwrap();
        p.verifie = true;
        p.montrer(c);
        assert!(p.direct);
        p
    }
    pub(crate) fn oublier_les_etapes(&mut self) {
        self.etapes.clear();
    }
    pub(crate) fn diffuse(&self) -> bool {
        self.direct
    }
}
