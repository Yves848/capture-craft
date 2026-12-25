//! Ce que la bibliothèque montre d'une capture pendant qu'on travaille ailleurs : ses usages, ce
//! qu'on était en train d'en écrire, ce qui lui ressemble et ce qui la retient.
#[cfg(test)]
mod tests {
    use super::super::{essais::tests::*, *};
    use crate::gestionnaire::tests::{dossier, ranger};

    /// Un guide ou une composition s'enregistre pendant que la fenêtre est ouverte : ses liens se
    /// voient aussitôt, sans rien demander et sans rouvrir l'application.
    #[test]
    fn un_usage_enregistre_se_voit_aussitot() {
        let r = dossier("usage-aussitot");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        let mut f = Fenetre::sur(r.clone());
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Suivi);
        f.passe(vec![]);
        f.passe(vec![]);
        let t = &tr().classement;
        assert!(f.montre(t.aucune), "{:?}", f.textes());
        let lectures = f.g.lecture_montree;
        let guide = r.join("guide.json");
        std::fs::write(&guide, b"{}").unwrap();
        lier(&r, &v, guide);
        f.passe(vec![]);
        f.g.attendre_la_lecture();
        f.passe(vec![]);
        assert!(!f.montre(t.aucune), "{:?}", f.textes());
        assert!(f.montre("guide.json"), "{:?}", f.textes());
        // Une écriture, une relecture : la fenêtre ne tourne pas en rond.
        for _ in 0..3 {
            f.passe(vec![]);
            f.g.attendre_la_lecture();
        }
        assert_eq!(f.g.lecture_montree, lectures + 1);
        f.finir();
    }

    /// Tous les fichiers de la bibliothèque, sauf ses caches : ce qu'une recherche ne doit pas
    /// changer.
    fn captures_et_registre(r: &Path) -> Vec<PathBuf> {
        let mut a_lire = vec![r.to_owned()];
        let mut vus = vec![];
        while let Some(d) = a_lire.pop() {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    a_lire.push(p);
                } else if p.file_name().is_some_and(|n| n != "index.json") {
                    vus.push(p);
                }
            }
        }
        vus.sort();
        vus
    }

    /// Un PNG du disque sert de requête : la fenêtre le nomme, dit ce qui le rapproche de chaque
    /// capture et les compare, sans le ranger.
    #[test]
    fn un_png_local_se_nomme_se_rapproche_et_se_compare() {
        let r = dossier("requete-externe");
        let b = Bibliotheque::a(r.clone());
        let (meme, annotee) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        annoter(&r, &annotee);
        let ailleurs = r.with_extension("ailleurs");
        std::fs::create_dir_all(&ailleurs).unwrap();
        let requete = ailleurs.join("recherche-privee.png");
        let image = ccraft_coeur::ImageRvba::new(4, 3, [90u8, 120, 200, 255].repeat(12)).unwrap();
        std::fs::write(&requete, ccraft_coeur::encoder_png(&image).unwrap()).unwrap();
        let mut f = Fenetre::sur(r.clone());
        let avant = captures_et_registre(&r);
        f.g.classement.outil = Some(Outil::Similaires);
        let t = &tr().classement;
        f.cliquer(t.externe);
        crate::dialogues::essai::repondre(Some(&requete));
        for _ in 0..200 {
            f.passe(vec![]);
            f.g.attendre_la_lecture();
            if f.montre(t.octets) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(f.montre("recherche-privee.png"), "{:?}", f.textes());
        assert!(f.montre(t.octets), "{:?}", f.textes());
        f.cliquer(t.comparer);
        let comparaison = f.g.comparaison.take().expect("rien ne se compare");
        assert_eq!(comparaison.noms()[0], "recherche-privee.png");
        assert!(
            meme.ends_with(comparaison.noms()[1]),
            "{:?}",
            comparaison.noms()
        );
        assert_eq!(
            captures_et_registre(&r),
            avant,
            "la requête est restée dehors"
        );
        assert_eq!(f.g.inventaire.as_ref().unwrap().captures.len(), 2);
        // Le fichier change sur le disque : ce qu'on en disait ne vaut plus.
        std::fs::write(&requete, b"autre chose").unwrap();
        f.passe(vec![]);
        f.g.attendre_la_lecture();
        f.passe(vec![]);
        assert!(!f.montre(t.octets), "{:?}", f.textes());
        let _ = std::fs::remove_dir_all(ailleurs);
        f.finir();
    }

    /// Le bilan d'espace accorde ce qu'il compte.
    #[test]
    fn un_seul_fichier_se_compte_au_singulier() {
        let r = dossier("singulier");
        let seule = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        for p in Fichiers::de(&r, &seule).unwrap().chemins {
            if p != seule {
                let _ = std::fs::remove_file(p);
            }
        }
        let mut f = Fenetre::sur(r);
        f.g.classement.outil = Some(Outil::Nettoyer);
        f.g.mesurer_espace();
        for _ in 0..200 {
            f.passe(vec![]);
            if !f.g.classement.montants.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        f.passe(vec![]);
        let attendu = " · 1 fichier · 0 lien physique";
        assert!(f.montre(attendu), "{:?}", f.textes());
        f.finir();
    }

    /// Une note tapée survit à un clic sur une autre capture : elle attend, on y revient d'un
    /// geste, et une fois appliquée elle n'attend plus.
    #[test]
    fn une_note_tapee_attend_qu_on_y_revienne() {
        let r = dossier("note-en-attente");
        let b = Bibliotheque::a(r.clone());
        let (a, autre) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        let mut f = Fenetre::sur(r.clone());
        f.g.classement.outil = Some(Outil::Classer);
        f.choisir(&a);
        f.passe(vec![]);
        f.g.classement.modif.note = Some("À joindre au ticket".into());
        f.g.classement.ajouter = "Facture".into();
        f.passe(vec![]);
        assert!(f.montre("À joindre au ticket"));
        f.choisir(&autre);
        f.passe(vec![]);
        assert!(
            !f.montre("À joindre au ticket"),
            "la note n'est pas de celle-ci"
        );
        let t = &tr().classement;
        assert!(f.montre(t.en_attente), "{:?}", f.textes());
        f.cliquer(t.reprendre);
        assert_eq!(f.g.choisies, std::slice::from_ref(&a));
        f.passe(vec![]);
        assert!(f.montre("À joindre au ticket"), "{:?}", f.textes());
        assert!(f.montre("Facture") && !f.montre(t.en_attente));
        // Enregistrée, elle n'attend plus personne.
        f.cliquer(t.simuler);
        f.cliquer(t.sauver);
        let infos = |r: &Path| {
            let reg = catalogue::lire(r).unwrap();
            let s = reg.fiches.values().find(|s| !s.infos.note.is_empty());
            s.map(|s| (s.infos.note.clone(), s.infos.etiquettes.clone()))
        };
        let attendu = (
            "À joindre au ticket".to_owned(),
            BTreeSet::from(["Facture".to_owned()]),
        );
        assert_eq!(infos(&r), Some(attendu));
        f.choisir(&autre);
        f.passe(vec![]);
        assert!(!f.montre(t.en_attente), "{:?}", f.textes());
        f.finir();
    }

    /// Une capture change de projet pendant que sa saisie attend : la saisie la suit. Fermer la
    /// fenêtre la signale une fois, et ne la retient pas de force.
    #[test]
    fn une_saisie_en_attente_suit_sa_capture_et_se_signale_a_la_fermeture() {
        let r = dossier("saisie-suivie");
        let b = Bibliotheque::a(r.clone());
        let (a, autre) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        let mut f = Fenetre::sur(r.clone());
        f.g.classement.outil = Some(Outil::Classer);
        f.choisir(&a);
        f.g.classement.modif.note = Some("À joindre au ticket".into());
        f.choisir(&autre);
        let reg = catalogue::lire(&r).unwrap();
        let ailleurs = Modification {
            projet: Some("Support".into()),
            ..Default::default()
        };
        let plan = catalogue::plan(&r, &reg, &Fichiers::de(&r, &a).unwrap(), &ailleurs, true);
        let la = catalogue::appliquer(&r, &plan.unwrap()).unwrap();
        assert!(la.starts_with(r.join("Support")) && !a.exists());
        f.passe(vec![]);
        f.g.attendre_la_lecture();
        let t = &tr().classement;
        assert!(!f.fermer(), "la note serait perdue");
        f.passe(vec![]);
        assert!(f.montre(t.saisie_a_la_fermeture), "{:?}", f.textes());
        assert!(f.fermer());
        f.cliquer(t.reprendre);
        assert_eq!(f.g.choisies, [la]);
        f.passe(vec![]);
        assert!(f.montre("À joindre au ticket"), "{:?}", f.textes());
        f.finir();
    }

    /// Une épingle ne retient pas sa capture : elle en garde l'image. La mise à la corbeille le
    /// dit avant, au lieu de partir d'un coup, et ne le dit de personne d'autre.
    #[test]
    fn une_capture_epinglee_le_dit_avant_la_corbeille() {
        use crate::epingle::{AEpingler, Epingle, atelier};
        let r = dossier("epinglee");
        let b = Bibliotheque::a(r.clone());
        let (carte, coupe, libre) = (
            ranger(&b, 5, "Terminal"),
            ranger(&b, 6, "Mail"),
            ranger(&b, 7, "Notes"),
        );
        let mut f = Fenetre::sur(r);
        let c = f.g.configuration.clone();
        let entree = bibliotheque::entree_de_l_image(&carte);
        let e = Epingle::controlee(&f.ctx, AEpingler::Capture(&entree), &c, 1., None, None);
        atelier::poser_a_l_essai(&f.ctx, e.unwrap());
        let image = apercus::protegee(&coupe).unwrap();
        let p = atelier::poser(&f.ctx, &c, image, "Recette".into());
        crate::selection::verrou(&p).bureau.origine = Some(coupe.clone());
        let t = &tr().classement;
        for v in [&carte, &coupe] {
            f.choisir(v);
            f.g.faire(Geste::Jeter);
            f.passe(vec![]);
            f.passe(vec![]);
            assert!(v.is_file(), "partie sans rien dire");
            assert!(f.montre(t.epinglee), "{:?}", f.textes());
            f.cliquer(t.corbeille);
            assert!(!v.exists(), "{:?}", f.textes());
        }
        f.choisir(&libre);
        f.g.faire(Geste::Jeter);
        assert!(!libre.exists());
        f.passe(vec![]);
        assert!(!f.montre(t.epinglee), "{:?}", f.textes());
        f.finir();
    }

    /// Le type d'une annotation se lit et se choisit par le nom de son outil, pas par celui que
    /// porte le document.
    #[test]
    fn les_annotations_portent_le_nom_de_leur_outil() {
        let r = dossier("types-traduits");
        let b = Bibliotheque::a(r.clone());
        let (v, _) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        annoter(&r, &v);
        let mut f = Fenetre::sur(r);
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Suivi);
        f.passe(vec![]);
        f.passe(vec![]);
        assert!(f.montre(tr().outils.fleche), "{:?}", f.textes());
        assert!(!f.montre("fleche"), "{:?}", f.textes());
        f.g.classement.outil = Some(Outil::Rechercher);
        f.passe(vec![]);
        f.cliquer(tr().classement.tout_type);
        f.cliquer(tr().outils.fleche);
        for _ in 0..200 {
            f.passe(vec![]);
            if !f.g.classement.calcul_en_cours() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(f.g.classement.criteres.annotation, "fleche");
        assert_eq!(f.g.filtre.2.len(), 1);
        f.finir();
    }

    /// Une composition modifiée, ouverte de la bibliothèque, retient sa fenêtre une fois.
    #[test]
    fn une_composition_modifiee_retient_la_fenetre() {
        let r = dossier("studio-retient");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        let mut f = Fenetre::sur(r);
        let ouvrir = |f: &mut Fenetre| {
            f.g.fermer = false;
            f.choisir(&v);
            f.g.faire(Geste::Studio);
            f.passe(vec![]);
            f.g.studio.as_mut().unwrap().changer_pour_l_essai();
        };
        ouvrir(&mut f);
        assert!(!f.fermer(), "la composition serait perdue");
        assert!(f.montre(tr().studio.a_la_fermeture), "{:?}", f.textes());
        assert!(f.fermer(), "la redemander l'abandonne");
        // « Abandonner les modifications » reprend la fermeture.
        ouvrir(&mut f);
        assert!(!f.fermer());
        f.cliquer(tr().studio.fermer);
        assert!(f.g.studio.is_none() && f.g.fermer);
        f.finir();
    }
}
