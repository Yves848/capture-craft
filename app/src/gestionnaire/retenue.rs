//! Ce que la fenêtre perdrait en se fermant : elle retient le geste une fois, et dit comment
//! garder ce travail. « Quitter » passe par ici aussi.
use super::*;

impl Gestionnaire {
    /// Vrai, une seule fois, si se fermer perdrait un travail : la fenêtre dit lequel, et
    /// comment le garder.
    pub fn retient_la_fermeture(&mut self) -> bool {
        // Le public ne voit plus rien dès la demande, quel que soit le travail qui retient.
        if let Some(p) = &mut self.direct {
            p.suspendre();
        }
        // Ces deux ateliers couvrent les autres, le premier par-dessus le second : ce qui n'a
        // plus rien à dire s'efface devant ce qui retient, sinon la question ne se verrait pas.
        if self.instant.as_mut().is_some_and(|a| a.retenir()) {
            return true;
        }
        if self.direct.as_mut().is_some_and(|p| p.retenir()) {
            self.instant = None;
            return true;
        }
        let retient = self.saisie_retient_la_fermeture()
            || self.studio.as_mut().is_some_and(|a| a.retenir())
            || self.mode_operatoire.as_mut().is_some_and(|g| g.retenir());
        if retient {
            self.instant = None;
            self.direct = None;
        }
        retient
    }

    /// Un atelier que la fermeture avait retenu vient d'être abandonné : la fenêtre se ferme,
    /// si rien d'autre ne se perdrait.
    pub(super) fn reprendre_la_fermeture(&mut self) {
        self.fermer |= !self.retient_la_fermeture();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gestionnaire::{classement::essais::tests::Fenetre, tests::dossier};
    use crate::instant::{Atelier, direct::Presentation};

    fn en_direct(nom: &str) -> Fenetre {
        let mut f = Fenetre::sur(dossier(nom));
        let p = Presentation::montree_avec_une_etape(&f.g.configuration);
        f.g.direct = Some(Box::new(p));
        f.passe(vec![]);
        f
    }

    /// Critères 228.2 et 237.2 : fermer la bibliothèque effaçait les étapes sans un mot. Le
    /// public, lui, n'attend pas la réponse.
    #[test]
    fn fermer_retient_les_etapes_du_direct_et_coupe_la_diffusion() {
        let mut f = en_direct("etapes-retenues");
        assert!(!f.fermer(), "l'étape serait perdue");
        assert!(!f.g.direct.as_ref().unwrap().diffuse());
        f.passe(vec![]);
        assert!(
            f.montre((tr().direct.a_perdre)(1, false).as_str()),
            "{:?}",
            f.textes()
        );
        // Le bouton de la question ferme la fenêtre, comme on l'avait demandé.
        f.cliquer_le_dernier(tr().direct.quitter);
        assert!(f.g.direct.is_none() && f.g.fermer);
        f.finir();
        // La redemande aussi.
        let mut f = en_direct("etapes-abandonnees");
        assert!(!f.fermer() && f.fermer());
        f.finir();
    }

    /// Vu sous Hyprland : « Continuer », le direct repris, puis « Quitter » un peu plus tard. Les
    /// étapes partaient sans un mot, la question ayant déjà été posée une fois.
    #[test]
    fn continuer_repond_a_la_question_et_la_suivante_se_repose() {
        let mut f = en_direct("continuer");
        assert!(!f.fermer());
        f.passe(vec![]);
        f.cliquer_le_dernier(tr().direct.rester);
        assert!(!f.fermer(), "les étapes partent sans un mot");
        f.finir();
        let mut f = Fenetre::sur(dossier("continuer-serie"));
        f.g.instant = Some(Atelier::avec_des_prises(&f.g.configuration));
        f.passe(vec![]);
        assert!(!f.fermer());
        f.passe(vec![]);
        f.cliquer_le_dernier(tr().direct.rester);
        assert!(!f.fermer(), "la série part sans un mot");
        assert!(f.fermer());
        f.finir();
    }

    /// Une autre saisie retient la fenêtre : la question porte sur elle, et le public est quand
    /// même mis en attente.
    #[test]
    fn la_diffusion_s_arrete_meme_quand_c_est_un_autre_travail_qui_retient() {
        let mut f = Fenetre::sur(dossier("direct-et-note"));
        let mut p = Presentation::montree_avec_une_etape(&f.g.configuration);
        p.oublier_les_etapes();
        f.g.direct = Some(Box::new(p));
        f.g.taper_une_note();
        assert!(!f.fermer());
        // Rien ne se perdait dans la présentation : elle s'efface devant ce qui retient.
        assert!(f.g.direct.is_none());
        f.passe(vec![]);
        assert!(f.montre("Classer"), "{:?}", f.textes());
        f.finir();
    }

    /// Une série de Saisir l'instant se perdait de même ; ouverte depuis une présentation, elle
    /// passe d'abord, et les étapes ensuite.
    #[test]
    fn fermer_retient_une_serie_puis_les_etapes_qu_elle_couvre() {
        let mut f = en_direct("serie-et-etapes");
        f.g.instant = Some(Atelier::avec_des_prises(&f.g.configuration));
        f.passe(vec![]);
        assert!(!f.fermer(), "la série serait perdue");
        f.passe(vec![]);
        assert!(f.montre(tr().instant.a_perdre), "{:?}", f.textes());
        assert!(!f.fermer(), "les étapes seraient perdues");
        f.passe(vec![]);
        assert!(
            f.montre((tr().direct.a_perdre)(1, false).as_str()),
            "{:?}",
            f.textes()
        );
        assert!(f.fermer());
        f.finir();
    }
}
