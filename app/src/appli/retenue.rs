//! Un atelier ouvert depuis l'éditeur ne part pas avec un travail sans un mot : fermer, quitter,
//! ou ouvrir une autre capture attend la réponse à la question qu'il pose déjà sur son propre
//! bouton de sortie. « Fermer sans enregistrer » reprend ensuite ce qu'on avait demandé.
use super::*;

impl Appli {
    /// Ce que dit l'atelier ouvert : quitter y perdrait un travail, et sa question est à
    /// l'écran. Un seul est ouvert à la fois ; le Studio et le montage suivent les leurs.
    pub(super) fn atelier_ouvert(&self) -> Option<(bool, bool)> {
        let mesures = self.mesures.as_ref();
        let extraction = self.extraction.as_ref();
        let synthese = self.synthese.as_ref();
        let maquette = self.maquette.as_ref();
        let relecture = self.relecture.as_ref();
        let illustration = self.illustration.as_ref();
        mesures
            .map(|a| (a.a_perdre(), a.en_question()))
            .or_else(|| extraction.map(|a| (a.a_perdre(), a.en_question())))
            .or_else(|| synthese.map(|a| (a.a_perdre(), a.en_question())))
            .or_else(|| maquette.map(|a| (a.a_perdre(), a.en_question())))
            .or_else(|| relecture.map(|a| (a.a_perdre(), a.en_question())))
            .or_else(|| illustration.map(|a| (a.commence(), a.en_question())))
    }

    /// Vrai si l'atelier ouvert perdrait un travail : il pose sa question.
    pub(super) fn atelier_retient(&mut self) -> bool {
        if !self.atelier_ouvert().is_some_and(|(perdrait, _)| perdrait) {
            return false;
        }
        if let Some(a) = &mut self.mesures {
            a.demander_a_quitter();
        } else if let Some(a) = &mut self.extraction {
            a.demander_a_quitter();
        } else if let Some(a) = &mut self.synthese {
            a.demander_a_quitter();
        } else if let Some(a) = &mut self.maquette {
            a.demander_a_quitter();
        } else if let Some(a) = &mut self.relecture {
            a.demander_a_quitter();
        } else if let Some(a) = &mut self.illustration {
            a.demander_a_quitter();
        }
        self.contexte.request_repaint();
        true
    }

    /// La fermeture attend la réponse d'un atelier.
    pub(super) fn atelier_retient_la_fermeture(&self) -> bool {
        matches!(self.apres_l_atelier, Some(EnAttente::Fermer))
    }

    /// Refaire la demande pendant que la question est à l'écran y répond : on abandonne.
    pub(super) fn abandonne_l_atelier(&self) -> bool {
        self.atelier_retient_la_fermeture() && self.atelier_ouvert().is_some_and(|(_, posee)| posee)
    }

    /// Après chaque passe : la question a disparu. Le travail est gardé ou abandonné, ce qu'on
    /// avait demandé reprend ; il est toujours là, on y a renoncé.
    pub(super) fn suivre_l_atelier(&mut self) {
        if self.apres_l_atelier.is_none() {
            return;
        }
        let (perdrait, posee) = self.atelier_ouvert().unwrap_or_default();
        if posee {
            return;
        }
        let demande = self.apres_l_atelier.take();
        if perdrait {
            // Une prise qui n'existe qu'en mémoire s'ouvrira une fois l'atelier fermé.
            self.remettre(demande);
            return;
        }
        match demande {
            Some(EnAttente::Fermer) => self.demander_la_fermeture(),
            Some(EnAttente::Ouvrir(source)) => self.ouvrir(source),
            None => {}
        }
        self.contexte.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{dossier, ranger};
    use super::*;
    use crate::composants::banc::Fenetre;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Lequel {
        Mesurer,
        Extraire,
        Synthese,
        Maquette,
        Relecture,
        Illustration,
    }
    use Lequel::*;
    const TOUS: [Lequel; 6] = [
        Mesurer,
        Extraire,
        Synthese,
        Maquette,
        Relecture,
        Illustration,
    ];

    struct Banc {
        f: Fenetre,
        a: Appli,
        dir: PathBuf,
        autre: PathBuf,
    }
    impl Banc {
        /// L'éditeur, une capture ouverte, et cet atelier par-dessus.
        fn avec(lequel: Lequel, nom: &str) -> Self {
            let f = Fenetre::nouvelle();
            let ctx = f.contexte().clone();
            let dir = dossier(&format!("atelier-{nom}-{lequel:?}"));
            let premiere = ranger(&dir, 2, "Safari");
            let autre = ranger(&dir, 3, "Microsoft Teams");
            let c = Partage::depuis(Ok(dir.join("prive/configuration.json")));
            let a = Appli::new(&ctx, Some(premiere), Ok(dir.clone()), c);
            let mut b = Self { f, a, dir, autre };
            let index = match lequel {
                Illustration => 7,
                Maquette => 8,
                Mesurer => 10,
                Extraire => 12,
                Synthese => 14,
                Relecture => 15,
            };
            let cle = AUTRES_SORTIES;
            (b.a).appliquer_un(&ctx, Evenement::Clic { cle, index });
            for _ in 0..200 {
                b.passe();
                if b.a.relecture.as_ref().is_none_or(|r| r.lu()) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert!(b.ouvert(), "{lequel:?} ne s'ouvre pas");
            b
        }
        fn change(lequel: Lequel, nom: &str) -> Self {
            let mut b = Self::avec(lequel, nom);
            b.changer();
            b.passe();
            b
        }
        fn passe(&mut self) {
            let a = &mut self.a;
            self.f.passe(vec![], |ui| {
                a.afficher(ui);
            });
        }
        fn cliquer(&mut self, bouton: &str) {
            for _ in 0..3 {
                self.passe();
            }
            let a = &mut self.a;
            self.f.cliquer(bouton, |ui| {
                a.afficher(ui);
            });
        }
        fn changer(&mut self) {
            let a = &mut self.a;
            a.mesures.iter_mut().for_each(|a| a.changer_pour_l_essai());
            a.extraction
                .iter_mut()
                .for_each(|a| a.changer_pour_l_essai());
            a.synthese.iter_mut().for_each(|a| a.changer_pour_l_essai());
            a.maquette.iter_mut().for_each(|a| a.changer_pour_l_essai());
            a.relecture
                .iter_mut()
                .for_each(|a| a.changer_pour_l_essai());
            a.illustration
                .iter_mut()
                .for_each(|a| a.changer_pour_l_essai());
        }
        fn ouvert(&self) -> bool {
            let a = &self.a;
            a.mesures.is_some()
                || a.extraction.is_some()
                || a.synthese.is_some()
                || a.maquette.is_some()
                || a.relecture.is_some()
                || a.illustration.is_some()
        }
        fn montree(&self) -> Option<PathBuf> {
            self.a.visible_ouverte()
        }
    }
    impl Drop for Banc {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
    fn ceux(garde: impl Fn(Lequel) -> bool) -> Vec<Lequel> {
        TOUS.into_iter().filter(|l| garde(*l)).collect()
    }

    /// Fermer l'éditeur, ou « Quitter », jetait des cotes, une maquette, une relecture…
    #[test]
    fn fermer_retient_l_atelier_ouvert() {
        let perdus = ceux(|l| {
            let mut b = Banc::change(l, "fermer");
            b.a.demander_la_fermeture();
            b.passe();
            b.a.fermer || !b.ouvert() || !b.a.attend_une_reponse()
        });
        assert_eq!(perdus, [] as [Lequel; 0], "perdus sans un mot");
    }

    /// Une autre capture ouverte pendant ce temps les remettait tous à zéro.
    #[test]
    fn ouvrir_une_autre_capture_attend_l_atelier() {
        let perdus = ceux(|l| {
            let mut b = Banc::change(l, "ouvrir");
            let (avant, autre) = (b.montree(), b.autre.clone());
            b.a.ouvrir_fichier(&autre);
            b.passe();
            b.montree() != avant || !b.ouvert()
        });
        assert_eq!(perdus, [] as [Lequel; 0], "perdus sans un mot");
    }

    /// La relecture ouverte depuis la maquette, le Studio ouvert depuis la synthèse : leur
    /// travail se perdait avec l'atelier d'où ils viennent.
    #[test]
    fn un_atelier_ouvert_depuis_un_autre_repond_d_abord() {
        for (l, change) in [
            (Maquette, false),
            (Maquette, true),
            (Synthese, false),
            (Synthese, true),
        ] {
            let mut b = Banc::avec(l, &format!("imbrique-{change}"));
            if change {
                b.changer();
            }
            let partir = if l == Maquette {
                let mut r = Banc::change(Relecture, &format!("imbriquee-{change}"));
                let r = r.a.relecture.take().unwrap();
                b.a.maquette.as_mut().unwrap().relire_pour_l_essai(r);
                (tr().relecture.quitter, tr().maquette.abandonner)
            } else {
                let c = Partage::depuis(Ok(b.dir.join("prive/configuration.json")));
                let autre = std::slice::from_ref(&b.autre);
                let mut s = crate::studio::Atelier::bibliotheque(autre, &c)
                    .ok()
                    .unwrap();
                s.changer_pour_l_essai();
                b.a.synthese.as_mut().unwrap().composer_pour_l_essai(s);
                (tr().studio.fermer, tr().synthese.abandon)
            };
            b.a.demander_la_fermeture();
            b.passe();
            assert!(
                !b.a.fermer && b.a.attend_une_reponse(),
                "{l:?} : perdu sans un mot"
            );
            b.cliquer(partir.0);
            b.passe();
            assert_eq!(b.a.fermer, !change, "{l:?} : son propre travail attend");
            if change {
                assert!(b.a.attend_une_reponse());
                b.cliquer(partir.1);
                b.passe();
                assert!(b.a.fermer, "{l:?} : la fermeture reprend");
            }
        }
    }

    /// « Fermer sans enregistrer » reprend ce qu'on avait demandé, « Continuer » l'oublie.
    #[test]
    fn la_reponse_reprend_ou_oublie_la_demande() {
        let question = |l| match l {
            Mesurer => (None, tr().mesures.confirmation),
            Extraire => (Some(tr().direct.rester), tr().synthese.abandon),
            Synthese => (Some(tr().synthese.continuer), tr().synthese.abandon),
            Maquette => (Some(tr().maquette.annuler), tr().maquette.abandonner),
            Relecture => (Some(tr().relecture.rester), tr().relecture.quitter),
            Illustration => (
                Some(tr().illustration.quitter_non),
                tr().illustration.quitter_oui,
            ),
        };
        for l in TOUS {
            let (rester, partir) = question(l);
            // Fermer, puis abandonner.
            let mut b = Banc::change(l, "abandonner");
            b.a.demander_la_fermeture();
            b.cliquer(partir);
            b.passe();
            assert!(b.a.fermer, "{l:?} : la fermeture reprend");
            // Ouvrir une autre capture, puis abandonner.
            let mut b = Banc::change(l, "abandonner-ouvrir");
            let autre = b.autre.clone();
            b.a.ouvrir_fichier(&autre);
            assert!(!b.a.attend_une_reponse(), "{l:?} : rien ne se ferme");
            b.cliquer(partir);
            b.passe();
            assert_eq!(b.montree(), Some(autre.clone()), "{l:?}");
            assert!(!b.a.fermer && !b.ouvert());
            // Demander l'autre capture deux fois n'abandonne rien.
            let mut b = Banc::change(l, "deux-captures");
            for _ in 0..2 {
                b.a.ouvrir_fichier(&autre);
                b.passe();
            }
            assert!(b.ouvert(), "{l:?} : une capture de plus l'emporte");
            // Fermer encore, la question à l'écran, abandonne.
            let mut b = Banc::change(l, "redemander");
            b.a.demander_la_fermeture();
            b.passe();
            b.a.demander_la_fermeture();
            assert!(b.a.fermer, "{l:?} : la redemande abandonne");
            // Continuer oublie la demande, et la suivante repose la question.
            let Some(rester) = rester else { continue };
            let mut b = Banc::change(l, "continuer");
            b.a.demander_la_fermeture();
            b.cliquer(rester);
            b.passe();
            assert!(!b.a.fermer && b.ouvert() && !b.a.attend_une_reponse());
            b.a.demander_la_fermeture();
            b.passe();
            assert!(!b.a.fermer, "{l:?} : perdu après « {rester} »");
            // Un changement de plus la fait reposer aussi.
            if l != Relecture {
                b.changer();
                b.passe();
                b.a.demander_la_fermeture();
                assert!(!b.a.fermer, "{l:?} : le dernier changement est perdu");
            }
        }
    }

    /// Une image collée, ou la capture défilante qu'on vient d'ouvrir, n'existe nulle part
    /// ailleurs : « Continuer » ne la jette pas, elle s'ouvre une fois l'atelier fermé.
    #[test]
    fn une_prise_en_memoire_attend_encore_apres_continuer() {
        let mut b = Banc::change(Maquette, "en-memoire");
        let image = ImageRvba::new(8, 6, vec![200; 8 * 6 * 4]).unwrap();
        b.a.ouvrir(Source::Image(image));
        b.cliquer(tr().maquette.annuler);
        b.passe();
        assert!(b.ouvert() && b.montree().is_some());
        b.a.maquette = None;
        b.passe();
        b.passe();
        assert_eq!(b.montree(), None, "la prise en mémoire est perdue");
    }

    /// La question de l'éditeur se voit même quand un atelier où rien n'est fait le couvrait.
    #[test]
    fn la_question_du_document_passe_devant_l_atelier() {
        for l in TOUS {
            let mut b = Banc::avec(l, "document");
            super::super::tests::annoter(&mut b.a);
            b.a.demander_la_fermeture();
            b.passe();
            b.passe();
            assert!(b.a.attend_une_reponse());
            let titre = tr().editeur.enregistrer_avant_de_fermer;
            assert!(b.f.affiche(titre), "{l:?}");
        }
    }

    /// Vu sous Hyprland : la question parlait des annotations d'une capture en défilant qui
    /// n'en avait aucune, et taisait que la capture entière se perdait.
    #[test]
    fn la_question_dit_que_la_capture_n_est_enregistree_nulle_part() {
        let mut b = Banc::change(Maquette, "nulle-part");
        b.a.maquette = None;
        let nom = |b: &Banc| b.a.capture.as_ref().unwrap().ouvert.nom().to_owned();
        let e = &tr().editeur;
        super::super::tests::annoter(&mut b.a);
        b.a.demander_la_fermeture();
        b.passe();
        b.passe();
        assert!(b.f.affiche(&(e.annotations_non_enregistrees)(&nom(&b))));
        b.a.capture.as_mut().unwrap().nouvelle_revision = true;
        b.a.capture.as_mut().unwrap().ouvert.chemin = None;
        b.passe();
        assert!(b.f.affiche(&(e.capture_non_enregistree)(&nom(&b))));
    }

    /// L'inverse : un atelier où l'on n'a rien fait ne retient ni l'un ni l'autre.
    #[test]
    fn un_atelier_ou_rien_n_est_fait_ne_retient_pas() {
        let retenus = ceux(|l| {
            let mut b = Banc::avec(l, "rien-fermer");
            b.a.demander_la_fermeture();
            let ferme = b.a.fermer;
            let mut b = Banc::avec(l, "rien-ouvrir");
            let autre = b.autre.clone();
            b.a.ouvrir_fichier(&autre);
            b.passe();
            !ferme || b.montree() != Some(autre)
        });
        assert_eq!(retenus, [] as [Lequel; 0]);
    }
}
