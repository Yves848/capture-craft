#![cfg(test)]
use super::*;
use ccraft_coeur::{Annotation, Point, RectPx};
use std::fs;

fn prise(c: u8) -> Prise {
    Prise::image(&ImageRvba::new(120, 80, [c, 10, 5, 255].repeat(9600)).unwrap()).unwrap()
}
fn configuration() -> Partage {
    Partage::depuis(Ok(
        std::env::temp_dir().join(format!("ccraft-vierge-{}.json", std::process::id()))
    ))
}
fn projet() -> Atelier {
    let mut a = Atelier::nouveau(Some(prise(200)), false);
    a.ajouter(Ok(vec![prise(100)]));
    a
}
fn dossier(nom: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ccraft-montage-{}-{}-{}",
        std::process::id(),
        nom,
        chrono::Local::now().timestamp_micros()
    ));
    fs::create_dir(&p).unwrap();
    p
}
#[test]
fn ajout_groupe_et_annulation_de_la_selection() {
    let mut a = projet();
    a.demande = true;
    assert_eq!(a.demande_de_prise(), Some(Default::default()));
    assert_eq!(a.demande_de_prise(), None);
    a.recevoir(None, &configuration(), &egui::Context::default());
    a.ajouter(Err("incomplet".into()));
    assert_eq!(a.projet.pieces.len(), 2);
    a.ajouter(Ok(vec![prise(30), prise(50)]));
    assert_eq!(a.projet.pieces.len(), 4);
    a.annuler(false);
    assert_eq!(a.projet.pieces.len(), 2);
    a.annuler(true);
    assert_eq!(a.projet.active, 3);
}

#[test]
fn la_legende_suit_la_piece_et_ses_versions_restent_independantes() {
    let mut a = projet();
    let voisine = a.projet.pieces[0].prise.clone();
    a.modifier(|e| {
        e.pieces[1].legende = "billet".into();
        e.deplacer(0);
    });
    a.tracer(Outil::Fleche, Point::new(10., 10.), Point::new(60., 40.));
    a.tracer(Outil::Rogner, Point::new(1., 1.), Point::new(91., 61.));
    let doc = &a.projet.pieces[0].prise.document;
    assert_eq!(doc.annotations.len(), 1);
    assert_eq!(
        doc.rognage,
        Some(RectPx {
            x: 1,
            y: 1,
            largeur: 90,
            hauteur: 60
        })
    );
    a.remplacer(prise(250));
    a.restaurer(0);
    assert_eq!(a.projet.pieces[0].legende, "billet");
    assert_eq!(a.projet.pieces[0].prise.document.zone_gardee().largeur, 90);
    assert!(Arc::ptr_eq(&voisine, &a.projet.pieces[1].prise));
    a.annuler(false);
    assert_eq!(a.projet.pieces[0].image().unwrap().pixel(0, 0)[0], 250);
}

#[test]
fn session_autonome_versions_masques_et_refus_des_fichiers_tronques() {
    let mut a = projet();
    a.tracer(Outil::Masque, Point::new(5., 5.), Point::new(66., 44.));
    a.modifier(|e| {
        e.nom = "dossier-prive".into();
        e.mode = Disposition::Libre;
        e.pieces[1].style.position = [160, 80];
        e.pieces[1].style.ombre = true;
        e.pieces[1].legende = "debit".into();
    });
    let rep = dossier("session");
    let f = rep.join("essai.ccmontage");
    let c = configuration();
    a.traiter(Fichier::Projet, &f, &c).unwrap();
    assert!(a.traiter(Fichier::Projet, &f, &c).is_err());
    let mut b = Atelier::nouveau(None, false);
    b.traiter(Fichier::Ouvrir, &f, &c).unwrap();
    assert_eq!(b.projet.nom, a.projet.nom);
    assert_eq!(b.projet.active, 1);
    let p = &b.projet.pieces[1];
    assert!(
        p.prise
            .document
            .annotations
            .iter()
            .any(Annotation::est_un_masque)
    );
    assert_eq!(p.versions.len(), 1);
    assert_eq!(p.style.position, [160, 80]);
    assert_eq!(b.projet.rendu().unwrap().1, a.projet.rendu().unwrap().1);
    assert!(!b.verifie);
    let octets = fs::read(&f).unwrap();
    for longueur in [0, 14, 18, octets.len() - 1] {
        fs::write(&f, &octets[..longueur]).unwrap();
        assert!(b.traiter(Fichier::Ouvrir, &f, &c).is_err());
        assert_eq!(b.projet.nom, a.projet.nom);
    }
    fs::remove_dir_all(rep).unwrap();
}

#[test]
fn une_prise_confidentielle_interdit_le_disque_meme_apres_annulation() {
    let mut a = projet();
    let c = configuration();
    let mut p = prise(21);
    p.prive = true;
    a.ajouter(Ok(vec![p]));
    a.annuler(false);
    a.sortie = true;
    a.verifie = true;
    a.generation = c.generation();
    let rep = dossier("prive");
    for f in [Fichier::Image, Fichier::Separes, Fichier::Projet] {
        assert!(a.traiter(f, &rep.join("interdit"), &c).is_err());
    }
    assert!(a.copier(&egui::Context::default(), &c).is_err());
    assert_eq!(fs::read_dir(&rep).unwrap().count(), 0);
    fs::remove_dir_all(rep).unwrap();
}

#[test]
fn controle_obligatoire_pour_chaque_sortie_et_lot_sans_ecrasement() {
    let mut a = projet();
    let c = configuration();
    let rep = dossier("export");
    a.tracer(Outil::Masque, Point::new(5., 5.), Point::new(60., 40.));
    a.sortie = true;
    a.generation = c.generation();
    assert!(a.traiter(Fichier::Separes, &rep, &c).is_err());
    assert!(a.copier(&egui::Context::default(), &c).is_err());
    a.verifie = true;
    let f = rep.join("montage-02.png");
    fs::write(&f, b"avant").unwrap();
    assert!(a.traiter(Fichier::Separes, &rep, &c).is_err());
    assert!(!rep.join("montage-01.png").exists());
    assert_eq!(fs::read(&f).unwrap(), b"avant");
    fs::remove_file(&f).unwrap();
    a.traiter(Fichier::Separes, &rep, &c).unwrap();
    let p = disque::fichier(&f).unwrap();
    assert!(p.document.annotations.is_empty());
    assert_ne!(
        p.origine().unwrap().image().pixel(40, 40),
        [100, 10, 5, 255]
    );
    a.traiter(Fichier::Image, &rep.join("total.png"), &c)
        .unwrap();
    a.reprise = Some(Actualisation::nouvelle(prise(44)));
    assert!(!a.livrable(&c));
    a.reprise = None;
    a.restaurer(0);
    assert!(!a.livrable(&c));
    a.annuler(false);
    assert!(!a.verifie);
    fs::remove_dir_all(rep).unwrap();
}

#[test]
fn la_modification_d_une_illustration_attend_la_relecture_et_peut_etre_annulee() {
    let p = disque::fichier(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/capture.json"),
    )
    .unwrap();
    let mut a = Atelier::nouveau(Some(p), false);
    let initiale = a.projet.pieces[0].prise.clone();
    a.tracer(Outil::Rogner, Point::new(1., 1.), Point::new(700., 300.));
    assert!(a.a_revoir.is_some());
    assert!(Arc::ptr_eq(&initiale, &a.projet.pieces[0].prise));
    a.demander_fermeture();
    assert!(a.a_revoir.is_none());
    assert!(Arc::ptr_eq(&initiale, &a.projet.pieces[0].prise));
}

#[test]
fn reprendre_garde_la_prise_tant_que_la_comparaison_n_est_pas_acceptee() {
    let mut a = projet();
    let avant = a.projet.pieces[1].prise.clone();
    a.reprise = Some(Actualisation::nouvelle((*avant).clone()));
    a.recevoir(
        Some(Ok(prise(80))),
        &configuration(),
        &egui::Context::default(),
    );
    assert!(!a.collecte());
    assert!(Arc::ptr_eq(&avant, &a.projet.pieces[1].prise));
    a.demander_fermeture();
    assert!(a.collecte());
    assert!(Arc::ptr_eq(&avant, &a.projet.pieces[1].prise));
    assert!(a.projet.pieces[1].versions.is_empty());
}

/// 96.5 : à 100 %, le montage se posait sur un demi-pixel une fenêtre sur deux.
#[test]
fn a_100_pour_cent_le_montage_est_net_quelle_que_soit_la_fenetre() {
    let (mut a, c) = (projet(), configuration());
    a.zoom = true;
    let mut f = crate::composants::banc::Fenetre::nouvelle();
    for plus in [0., 1.] {
        f.taille = egui::vec2(1280. + plus, 900. + plus);
        f.reposer(|ui| a.toile(ui, &c));
        let plan = &a.apercu.as_ref().unwrap().plan;
        let taille = egui::vec2(plan.largeur as f32, plan.hauteur as f32);
        assert!(f.montre_nette(taille), "fenêtre + {plus}");
    }
}
