use super::*;
use ccraft_coeur::{ImageRvba, LigneLue};
fn atelier(n: usize) -> Atelier {
    let mut a = Atelier::nouveau(
        (0..n)
            .map(|i| Entree::Editeur {
                source: Arc::new(Source {
                    image: ImageRvba::new(100, 50, vec![255; 100 * 50 * 4]).unwrap(),
                    masques: vec![],
                    empreinte: i.to_string(),
                }),
                fichier: None,
                signature: None,
            })
            .collect(),
    );
    a.file.clear();
    for (i, f) in a.fiches.iter_mut().enumerate() {
        let s = f.entree.charger().unwrap();
        let p = Page::lire(
            &s,
            vec![LigneLue {
                texte: format!("48Z{i:02}"),
                cadre: [0., 0., 60., 20.],
                mots: vec![],
            }],
        );
        f.etat.grille = p.lignes(false);
        f.page = Some(p);
        f.cle = s.empreinte.clone();
    }
    a.premiere_case();
    a
}
#[test]
fn corriger_une_seule_valeur_annuler_et_revenir() {
    let mut a = atelier(2);
    assert!(a.consolider().is_err());
    a.changer_etat(|e| {
        e.grille.lignes[0][0].corriger("48200".into());
    });
    a.suivante();
    assert_eq!(a.actif, 1);
    assert_eq!(a.valeur, "48Z01");
    a.changer_etat(|e| e.ecartee = true);
    assert_eq!(a.consolider().unwrap().texte(), "48200");
    a.annuler();
    assert!(a.consolider().is_err());
    a.annuler();
    assert_eq!(a.valeur, "48Z00");
    a.changer_etat(|e| {
        e.grille.lignes[0][0].corriger("48200".into());
    });
    a.changer(Mode::Code);
    a.changer(Mode::Texte);
    assert_eq!(a.valeur, "48200");
}
#[test]
fn selection_entre_deux_images_et_invalidation() {
    let mut a = atelier(2);
    a.passage = Some((0, 0));
    assert_eq!(a.selection(), "48Z00");
    a.changer_etat(|e| e.ecartee = true);
    for source in 0..2 {
        a.choisir(source);
        let zone = a.fiches[source].page.as_ref().unwrap().zone;
        a.zone = Some(zone);
        a.extraits.push(Extrait {
            source,
            zone,
            texte: a.selection(),
        });
    }
    assert_eq!(a.extraits[1].texte, "48Z01");
    a.invalider(0);
    assert!(a.historique.is_empty());
    assert_eq!(a.extraits.len(), 1);
    assert!(a.fiches[0].page.is_none());
    assert!(a.consolider().is_err());
}
/// Trois passages de trois captures, l'un remonté, un autre retiré : la copie suit la liste.
#[test]
fn les_passages_se_copient_dans_l_ordre_choisi_sans_celui_qu_on_retire() {
    use crate::composants::banc::Fenetre;
    let t = &tr().extraction;
    let c = Partage::depuis(Ok(std::env::temp_dir().join("extraits/c.json")));
    let copie = |a: &Atelier| a.reunis().lines().map(str::to_owned).collect::<Vec<_>>();
    let mut a = atelier(3);
    let mut f = Fenetre::nouvelle();
    for source in 0..3 {
        a.choisir(source);
        a.zone = Some(a.fiches[source].page.as_ref().unwrap().zone);
        f.cliquer(t.extraire_zone, |ui| a.extraits(ui, &c));
    }
    assert_eq!(copie(&a), ["48Z00", "48Z01", "48Z02"]);
    // La dernière monte d'un rang, puis la première part.
    f.cliquer_le(2, t.monter, |ui| a.extraits(ui, &c));
    assert_eq!(copie(&a), ["48Z00", "48Z02", "48Z01"]);
    f.cliquer_le(0, t.retirer, |ui| a.extraits(ui, &c));
    assert_eq!(copie(&a), ["48Z02", "48Z01"]);
    f.cliquer_le(0, t.descendre, |ui| a.extraits(ui, &c));
    assert_eq!(copie(&a), ["48Z01", "48Z02"]);
}
#[test]
fn doublons_et_reprise_sans_nouvelle_lecture() {
    let mut a = atelier(50);
    a.changer(Mode::Code);
    a.fiches[15].entree = a.fiches[10].entree.clone();
    a.fiches[15].cle = a.fiches[10].cle.clone();
    a.doublons();
    assert_eq!(a.fiches[15].doublon, Some(10));
    assert!(a.consolider().is_err());
    a.choisir(15);
    a.changer_etat(|e| e.ecartee = true);
    assert_eq!(a.consolider().unwrap().lignes.len(), 49);
    a.recharger();
    a.pause = true;
    let ctx = egui::Context::default();
    let cfg = Partage::depuis(Ok(
        std::env::temp_dir().join("cc-extraction-essai-inexistant.json")
    ));
    a.suivre(&ctx, &cfg);
    assert!(a.lecture.is_none());
    assert_eq!(a.file.len(), 50);
    a.pause = false;
    // Un résultat inchangé n'efface ni la décision ni les coordonnées.
    let (envoi, recu) = mpsc::channel();
    envoi
        .send(Ok((a.fiches[15].entree.charger().unwrap(), None)))
        .unwrap();
    a.pause = true;
    a.lecture = Some(Lecture { index: 15, recu });
    a.choisir(0);
    // L'aperçu factice évite le chargement de textures hors d'une passe.
    a.apercu = Some(Apercu {
        index: 0,
        zone: a.fiches[0].page.as_ref().unwrap().zone,
        tuiles: vec![],
    });
    a.suivre(&ctx, &cfg);
    assert!(a.fiches[15].etat.ecartee);
}
#[test]
fn dossier_reel_protege_et_rapport_sans_texte_de_la_bibliotheque() {
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/commandes");
    let fichiers = disque::dossier(&f).unwrap();
    assert_eq!(fichiers.len(), 2);
    let s = disque::charger(&fichiers[0]).unwrap();
    assert_eq!(s.masques.len(), 1);
    let r = s.masques[0];
    assert_eq!(s.image.pixel(r.x, r.y), [19, 30, 50, 255]);
    assert!(disque::charger(&f.join("commande-1.png")).is_err());
}
#[test]
fn une_source_modifiee_ne_livre_pas_la_valeur_precedente() {
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/commandes/commande-1.json");
    let mut a = atelier(1);
    a.changer(Mode::Code);
    a.fiches[0].entree = Entree::Fichier(f);
    a.preparer(&egui::Context::default(), Sortie::Tsv, Destination::Copier);
    let r = a
        .livraison
        .take()
        .unwrap()
        .recu
        .recv_timeout(std::time::Duration::from_secs(30))
        .unwrap();
    assert_eq!(r, Err(Some(0)));
}

#[test]
fn un_masque_ajoute_avant_l_ouverture_de_l_atelier_est_detecte() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/commandes/commande-1.json");
    let o = crate::fichiers::ouvrir(&p).unwrap();
    let mut d = o.document.clone();
    d.annotations.clear();
    let edition = crate::modele::Edition::nouvelle(d);
    assert!(Atelier::editeur(&edition, &o.origine, Some(&p)).is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn vision_lit_les_commandes_sans_le_nom_du_client() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/commandes");
    for f in disque::dossier(&p).unwrap() {
        let s = disque::charger(&f).unwrap();
        let lignes = crate::lecture::lire_les_mots(&s.image, None).unwrap();
        let page = Page::lire(&s, lignes);
        assert!(page.texte().contains("4821"));
        assert!(!page.texte().to_lowercase().contains("mira"));
    }
}

#[test]
fn corriger_un_montant_francais_sans_changer_d_unite() {
    let mut a = atelier(1);
    a.mode = Mode::Modele;
    a.applique.champs.push(Champ {
        nom: "total".into(),
        nature: Type::Devise,
        libelles: vec!["total".into()],
        ..Default::default()
    });
    a.modele = a.applique.clone();
    let g = &mut a.fiches[0].etat.grille;
    g.types[0] = Type::Devise;
    g.lignes[0][0] = Cellule::nouvelle("605.00".into(), None);
    a.premiere_case();
    assert_eq!(a.valeur, "605,00");
    a.corriger("605,50".into(), false);
    assert_eq!(a.valeur, "605,50");
    assert_eq!(a.consolider().unwrap().texte(), "605.50");
    a.annuler();
    assert_eq!(a.valeur, "605,00");
    a.corriger("".into(), false);
    assert!(a.consolider().is_err());
}
