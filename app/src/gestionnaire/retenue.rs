//! Ce que la fenêtre perdrait en se fermant : elle retient le geste, et dit comment garder ce
//! travail. Redemander pendant que la question est à l'écran l'abandonne. « Quitter » passe par
//! ici aussi.
use super::*;

impl Gestionnaire {
    /// Vrai si se fermer perdrait un travail : la fenêtre dit lequel, et comment le garder.
    ///
    /// Les ateliers se couvrent dans l'ordre où ils se demandent ici. Celui qui retient passe
    /// devant : ce qui le couvrait n'a plus rien à dire, et s'efface, sinon la question ne se
    /// verrait pas.
    pub fn retient_la_fermeture(&mut self) -> bool {
        // Le public ne voit plus rien dès la demande, quel que soit le travail qui retient.
        if let Some(p) = &mut self.direct {
            p.suspendre();
        }
        let redemande = std::mem::take(&mut self.atelier_retient);
        let rang = if let Some(a) = &mut self.relecture
            && a.a_perdre()
            && !(redemande && a.en_question())
        {
            a.demander_a_quitter();
            self.atelier_retient = true;
            0
        } else if self.instant.as_mut().is_some_and(|a| a.retenir()) {
            1
        } else if self.direct.as_mut().is_some_and(|p| p.retenir()) {
            2
        } else if let Some(a) = &mut self.synthese
            && a.a_perdre()
            && !(redemande && a.en_question())
        {
            a.demander_a_quitter();
            self.atelier_retient = true;
            3
        } else if let Some(a) = &mut self.extraction
            && a.a_perdre()
            && !(redemande && a.en_question())
        {
            a.demander_a_quitter();
            self.atelier_retient = true;
            4
        } else if self.studio.as_mut().is_some_and(|a| a.retenir()) {
            5
        } else if self.mode_operatoire.as_mut().is_some_and(|g| g.retenir())
            || self.saisie_retient_la_fermeture()
        {
            6
        } else {
            return false;
        };
        if rang > 0 {
            self.relecture = None;
            self.diffusion = None;
        }
        if rang > 1 {
            self.instant = None;
        }
        if rang > 2 {
            self.direct = None;
            self.recette = None;
        }
        if rang > 3 {
            self.synthese = None;
        }
        if rang > 4 {
            self.extraction = None;
        }
        if rang > 5 {
            self.studio = None;
            self.comparaison = None;
        }
        true
    }

    /// Un atelier que la fermeture avait retenu vient d'être abandonné : la fenêtre se ferme,
    /// si rien d'autre ne se perdrait.
    pub(super) fn reprendre_la_fermeture(&mut self) {
        self.fermer |= !self.retient_la_fermeture();
    }

    /// Ce que dit la relecture, la synthèse ou l'extraction ouverte : quitter y perdrait un
    /// travail, et sa question est à l'écran.
    fn atelier_ouvert(&self) -> (bool, bool) {
        if let Some(a) = &self.relecture {
            (a.a_perdre(), a.en_question())
        } else if let Some(a) = &self.synthese {
            (a.a_perdre(), a.en_question())
        } else if let Some(a) = &self.extraction {
            (a.a_perdre(), a.en_question())
        } else {
            (false, false)
        }
    }

    /// Après chaque passe : la question de l'atelier a disparu. Le travail est gardé ou
    /// abandonné, la fermeture reprend ; il est toujours là, on y a renoncé.
    pub(super) fn suivre_l_atelier(&mut self) {
        if !self.atelier_retient {
            return;
        }
        let (perdrait, posee) = self.atelier_ouvert();
        if posee {
            return;
        }
        self.atelier_retient = false;
        if !perdrait {
            self.reprendre_la_fermeture();
            self.ctx.request_repaint();
        }
    }

    /// Une question retient la fenêtre, ou une version s'écrit avant qu'elle se ferme.
    pub fn attend_une_reponse(&self) -> bool {
        self.atelier_retient
            || (self.instant.as_ref()).is_some_and(|a| a.retient_la_fermeture())
            || (self.direct.as_ref()).is_some_and(|p| p.retient_la_fermeture())
            || self.studio.as_ref().is_some_and(|a| a.retenu())
            || (self.mode_operatoire.as_ref()).is_some_and(|g| g.retient_la_fermeture())
            || self.classement.saisie_en_question()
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

    /// Une fermeture à laquelle on a renoncé n'attend plus : l'atelier qu'un réglage changé
    /// referme bien plus tard n'emporte pas la bibliothèque.
    #[test]
    fn apres_continuer_un_reglage_change_ne_ferme_pas_la_bibliotheque() {
        for confidentiel in [false, true] {
            let mut f = Fenetre::sur(dossier("continuer-puis-regler"));
            f.g.instant = Some(Atelier::avec_des_prises(&f.g.configuration));
            f.passe(vec![]);
            assert!(!f.fermer());
            f.passe(vec![]);
            f.cliquer_le_dernier(tr().direct.rester);
            let mut c = f.g.configuration.configuration();
            if confidentiel {
                c.profils.actif = ccraft_coeur::CONFIDENTIEL;
            }
            f.g.configuration.appliquer(c).unwrap();
            f.passe(vec![]);
            assert!(f.g.instant.is_none(), "un réglage changé referme la série");
            assert!(!f.g.fermer, "la bibliothèque se ferme toute seule");
            f.finir();
        }
    }

    /// La saisie de « Classer » ne retenait la fenêtre qu'une fois : ce qu'on tapait après avoir
    /// continué partait avec elle.
    #[test]
    fn une_saisie_de_classer_retient_encore_apres_continuer_ou_une_autre_frappe() {
        let mut f = Fenetre::sur(dossier("classer-repose"));
        assert!(f.fermer(), "rien n'est saisi");
        f.finir();
        let mut f = Fenetre::sur(dossier("classer-frappe"));
        f.g.taper_une_note();
        assert!(f.g.retient_la_fermeture());
        f.g.retaper_la_note("Une autre note");
        assert!(
            f.g.retient_la_fermeture(),
            "la nouvelle note part sans un mot"
        );
        assert!(!f.g.retient_la_fermeture(), "la redemande abandonne");
        f.passe(vec![]);
        f.cliquer_le_dernier(tr().direct.rester);
        assert!(!f.fermer(), "la note gardée part sans un mot");
        f.passe(vec![]);
        f.cliquer_le_dernier(tr().classement.fermer_sans_appliquer);
        assert!(f.g.fermer, "la fermeture demandée reprend");
        f.finir();
    }

    /// La relecture, la synthèse ou l'extraction, ouverte dans la bibliothèque.
    fn avec_un_atelier(rang: usize, nom: &str, change: bool) -> Fenetre {
        use crate::{extraction, relecture, synthese};
        let r = dossier(&format!("atelier-{rang}-{nom}"));
        let b = crate::bibliotheque::Bibliotheque::a(r.clone());
        let v = crate::gestionnaire::tests::ranger(&b, 5, "Terminal");
        let mut f = Fenetre::sur(r.clone());
        match rang {
            0 => {
                let c = crate::configuration::Partage::depuis(Ok(r.join("prive/c.json")));
                let vues = vec![("Vue".into(), std::fs::read(&v).unwrap())];
                f.g.relecture = Some(relecture::Atelier::variantes(&c, vues));
                for _ in 0..200 {
                    f.passe(vec![]);
                    if f.g.relecture.as_ref().unwrap().lu() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            1 => f.g.synthese = Some(synthese::Atelier::bibliotheque(&[v]).unwrap()),
            _ => f.g.extraction = Some(extraction::Atelier::bibliotheque(&[v]).unwrap()),
        }
        if change {
            let g = &mut f.g;
            (g.relecture.iter_mut()).for_each(|a| a.changer_pour_l_essai());
            (g.synthese.iter_mut()).for_each(|a| a.changer_pour_l_essai());
            (g.extraction.iter_mut()).for_each(|a| a.changer_pour_l_essai());
        }
        f.passe(vec![]);
        f
    }
    fn ouvert(f: &Fenetre) -> bool {
        f.g.relecture.is_some() || f.g.synthese.is_some() || f.g.extraction.is_some()
    }

    /// Une relecture, une synthèse ou une extraction entamée partait avec la bibliothèque.
    #[test]
    fn fermer_retient_la_relecture_la_synthese_et_l_extraction() {
        let retient = |rang| {
            let mut f = avec_un_atelier(rang, "perdu", true);
            let ferme = f.fermer();
            f.finir();
            !ferme
        };
        assert_eq!([0, 1, 2].map(retient), [true; 3], "partis sans un mot");
        let t = tr();
        for (rang, rester, partir) in [
            (0, t.relecture.rester, t.relecture.quitter),
            (1, t.synthese.continuer, t.synthese.abandon),
            (2, t.direct.rester, t.synthese.abandon),
        ] {
            // L'inverse : rien n'y est fait, rien ne retient.
            let mut f = avec_un_atelier(rang, "rien", false);
            assert!(f.fermer(), "{rang} : ouvert sans rien y faire");
            f.finir();
            // Abandonner reprend la fermeture.
            let mut f = avec_un_atelier(rang, "abandon", true);
            assert!(!f.fermer());
            f.cliquer_le_dernier(partir);
            assert!(!ouvert(&f) && f.g.fermer, "{rang} : la fermeture reprend");
            f.finir();
            // Continuer l'oublie, et la demande suivante repose la question.
            let mut f = avec_un_atelier(rang, "continuer", true);
            assert!(!f.fermer());
            f.cliquer_le_dernier(rester);
            assert!(ouvert(&f) && !f.g.fermer);
            assert!(!f.fermer(), "{rang} : perdu après « {rester} »");
            assert!(f.fermer(), "{rang} : la redemande abandonne");
            f.finir();
        }
    }

    /// Une fois la relecture abandonnée, la fermeture rencontre ce qu'elle couvrait.
    #[test]
    fn la_fermeture_reprise_rencontre_ce_que_l_atelier_couvrait() {
        let mut f = avec_un_atelier(0, "couvre", true);
        f.g.taper_une_note();
        assert!(!f.fermer());
        f.cliquer_le_dernier(tr().relecture.quitter);
        assert!(!f.g.fermer, "la note part sans un mot");
        assert!(f.montre(tr().classement.saisie_a_la_fermeture));
        f.cliquer_le_dernier(tr().classement.fermer_sans_appliquer);
        assert!(f.g.fermer);
        f.finir();
    }
}
