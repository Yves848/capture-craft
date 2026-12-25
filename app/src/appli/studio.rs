//! Le Studio ouvert depuis l'éditeur : le fichier que sa composition lie, la capture qu'il fait
//! enregistrer quand elle n'en a pas, et une composition qui ne part pas sans qu'on l'ait dit.
use super::*;

/// Le fichier que porte la capture telle qu'elle est ouverte : son document, ou le PNG dont elle
/// vient tant qu'elle n'en a pas. `None` si elle n'existe ainsi qu'en mémoire.
fn fichier_de(c: &Capture) -> Option<&Path> {
    if c.edition.est_modifie() {
        return None;
    }
    let document = c.ouvert.chemin.as_deref().filter(|p| p.is_file());
    document.or(c.depuis.as_deref())
}

impl Appli {
    pub(super) fn ouvrir_le_studio(&mut self) {
        let Some(c) = &self.capture else {
            return;
        };
        match crate::studio::Atelier::editeur(
            c.edition.document(),
            &c.ouvert.origine,
            fichier_de(c),
            &self.configuration,
            self.confidentielle(),
        ) {
            Ok(s) => self.studio = Some(s),
            Err(e) => self.signaler(crate::studio::incident(e).to_owned()),
        }
    }

    /// Une composition modifiée, dont la fermeture n'a pas encore été dite.
    pub(super) fn studio_retient(&self) -> bool {
        let studio = self.studio.as_ref();
        studio.is_some_and(|a| a.modifie() && !a.retenu())
    }

    /// Le Studio à la place de l'éditeur. Rend faux s'il n'est pas ouvert.
    pub(super) fn montrer_le_studio(&mut self, ui: &mut egui::Ui) -> bool {
        if self.en_attente.is_some() {
            return false;
        }
        let Some(a) = &mut self.studio else {
            return false;
        };
        let ctx = ui.ctx().clone();
        let retenu = a.retenu();
        let ouvert = egui::CentralPanel::default()
            .show(ui, |ui| a.afficher(ui, &self.configuration))
            .inner;
        let garde = ouvert && a.modifie();
        if !ouvert {
            self.studio = None;
            ctx.request_repaint();
        }
        // Enregistrée ou abandonnée, la composition ne retient plus la fermeture demandée.
        if retenu && !garde {
            self.demander_la_fermeture();
        }
        self.enregistrer_pour_le_studio(&ctx);
        true
    }

    /// Enregistre la capture que le Studio attend, par le chemin de l'éditeur, puis la lui lie.
    fn enregistrer_pour_le_studio(&mut self, ctx: &egui::Context) {
        let studio = self.studio.as_ref();
        if !studio.is_some_and(crate::studio::Atelier::attend_sa_source) {
            return;
        }
        if !self.dialogue_ouvert() {
            self.enregistrer();
        }
        self.suivre_le_dialogue(ctx);
        if self.dialogue_ouvert() {
            return;
        }
        let fichier = self.capture.as_ref().and_then(fichier_de);
        if let Some(a) = &mut self.studio {
            a.lier_la_source(fichier);
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{annoter, collee, dossier, ranger, sans_configuration};
    use super::*;

    fn passe(appli: &mut Appli, ctx: &egui::Context) {
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            appli.afficher(ui);
        });
        sortie.textures_delta.clear();
    }
    fn studio(appli: &mut Appli) -> &mut crate::studio::Atelier {
        appli.studio.as_mut().expect("le Studio est fermé")
    }

    /// Un PNG du disque, sans document et sans modification, a un fichier : la composition le
    /// lie et s'enregistre, au lieu de le dire en mémoire. Annoté, il l'est pour de bon.
    #[test]
    fn un_png_du_disque_a_un_fichier() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let dir = dossier("studio-png");
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("prise.png");
        let image = ImageRvba::new(40, 30, vec![200; 40 * 30 * 4]).unwrap();
        std::fs::write(&png, ccraft_coeur::encoder_png(&image).unwrap()).unwrap();
        let mut appli = Appli::new(
            &ctx,
            Some(png.clone()),
            Ok(dir.clone()),
            sans_configuration(),
        );
        appli.ouvrir_le_studio();
        assert!(!studio(&mut appli).en_memoire(), "il est sur le disque");
        assert_eq!(studio(&mut appli).relire_pour_l_essai(), Ok(()));
        annoter(&mut appli);
        appli.ouvrir_le_studio();
        assert!(studio(&mut appli).en_memoire());
        // Le Studio fait enregistrer la capture, sans qu'on perde la composition.
        studio(&mut appli).demander_sa_source();
        passe(&mut appli, &ctx);
        assert!(dir.join("prise.json").is_file());
        assert!(!studio(&mut appli).en_memoire());
        assert_eq!(studio(&mut appli).relire_pour_l_essai(), Ok(()));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une image collée demande où s'enregistrer. Annulé, le Studio garde tout ; choisi, elle est
    /// écrite et liée.
    #[test]
    fn une_image_collee_s_enregistre_depuis_le_studio() {
        let ctx = egui::Context::default();
        let (mut appli, dir) = collee(&ctx, "studio-collee");
        appli.ouvrir_le_studio();
        for choisi in [None, Some(dir.join("collee.png"))] {
            studio(&mut appli).demander_sa_source();
            passe(&mut appli, &ctx);
            assert!(studio(&mut appli).attend_sa_source());
            dialogues::essai::repondre(choisi.as_deref());
            passe(&mut appli, &ctx);
            let a = studio(&mut appli);
            assert!(!a.attend_sa_source());
            assert_eq!(a.en_memoire(), choisi.is_none());
        }
        assert!(dir.join("collee.json").is_file());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une découpe épinglée depuis « Épingles et recette graphique » nomme sa capture : la
    /// bibliothèque le dit avant de la jeter.
    #[test]
    fn une_epingle_de_la_recette_sait_d_ou_elle_vient() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let dir = dossier("recette-epingle");
        let (safari, teams) = (
            ranger(&dir, 2, "Safari"),
            ranger(&dir, 3, "Microsoft Teams"),
        );
        let c = sans_configuration();
        let mut appli = Appli::new(&ctx, Some(safari.clone()), Ok(dir.clone()), c.clone());
        appli.appliquer_un(
            &ctx,
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 13,
            },
        );
        let recette = appli.recette.as_mut().expect("l'atelier est fermé");
        recette.epingler_a_l_essai(&ctx, &c);
        let epinglee = |v: &Path| crate::epingle::atelier::epinglee(&ctx, v);
        assert!(epinglee(&safari), "l'épingle ne dit pas sa capture");
        assert!(!epinglee(&teams));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une composition modifiée retient la fermeture et la capture suivante. Elle se perdait
    /// sans un mot.
    #[test]
    fn une_composition_modifiee_ne_part_pas_en_silence() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let dir = dossier("studio-retenu");
        let (safari, teams) = (
            ranger(&dir, 2, "Safari"),
            ranger(&dir, 3, "Microsoft Teams"),
        );
        let ouvrir = || {
            let c = sans_configuration();
            let mut a = Appli::new(&ctx, Some(safari.clone()), Ok(dir.clone()), c);
            a.ouvrir_le_studio();
            passe(&mut a, &ctx);
            a
        };
        let ouverte = |a: &Appli| a.visible_ouverte();
        // Rien à perdre : rien ne retient.
        let mut appli = ouvrir();
        appli.demander_la_fermeture();
        assert!(appli.fermer);
        // La fermeture attend, « Quitter » aussi. Abandonner la reprend.
        let mut appli = ouvrir();
        studio(&mut appli).changer_pour_l_essai();
        appli.demander_la_fermeture();
        passe(&mut appli, &ctx);
        assert!(!appli.fermer && appli.attend_une_reponse());
        assert!(studio(&mut appli).modifie());
        appli.demander_la_fermeture();
        assert!(appli.fermer, "la fermer encore l'abandonne");
        // Une autre capture attend que le Studio se ferme, et s'ouvre alors.
        let mut appli = ouvrir();
        studio(&mut appli).changer_pour_l_essai();
        appli.ouvrir_fichier(&teams);
        passe(&mut appli, &ctx);
        assert!(studio(&mut appli).modifie(), "la composition est perdue");
        assert_eq!(ouverte(&appli), Some(safari.clone()));
        assert!(!appli.attend_une_reponse(), "rien ne se ferme");
        appli.studio = None;
        passe(&mut appli, &ctx);
        assert_eq!(ouverte(&appli), Some(teams.clone()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
