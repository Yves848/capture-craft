use super::*;
use crate::composants::banc::Fenetre;
use std::fs;
#[test]
fn le_numero_laisse_le_detail_lisible_et_reste_sur_la_vue() {
    let vue = Rect::from_min_size(Pos2::ZERO, Vec2::new(600., 364.));
    let prix = Pos2::new(487., 187.);
    for origine in [prix, vue.min, vue.max, vue.left_bottom(), vue.right_top()] {
        let pos = toile::position_numero(vue, origine, true);
        assert!(vue.shrink(12.).contains(pos));
        assert!(pos.distance(origine) >= 30.);
    }
    assert_eq!(toile::position_numero(vue, prix, false), prix);
}

fn dossier() -> Dossier {
    let mut d = Dossier::lire(include_bytes!("../../../essai/relecture.json")).unwrap();
    d.importer(include_bytes!("../../../essai/retour.json"))
        .unwrap();
    d
}
#[test]
fn filtre_tient_compte_des_reponses_et_des_decisions() {
    let mut d = dossier();
    let mut t = Tableau {
        auteur: d.fils[0].reponses[0].auteur.to_uppercase(),
        ..Default::default()
    };
    assert_eq!(t.indices(&d), vec![0, 1]);
    t.priorite = Nature::Probleme as usize + 1;
    assert_eq!(t.indices(&d), vec![0]);
    d.decider(0, Choix::Refuser, None, "conforme".into())
        .unwrap();
    t.etat = 1;
    assert!(t.indices(&d).is_empty());
    t.etat = 2;
    t.decision = 3;
    assert_eq!(t.indices(&d), vec![0]);
    t.choisir(Some(0));
    t.recherche.choisie = Some([0, 1, 1, 1]);
    t.choisir(Some(1));
    assert!(t.recherche.choisie.is_none());
}
#[test]
fn les_deux_sorties_exigent_un_controle_et_le_bon_profil() {
    let p = std::env::temp_dir().join(disque::identifiant());
    fs::create_dir(&p).unwrap();
    let c = Partage::depuis(Ok(p.join("c.json")));
    let mut d = dossier();
    let mut etat = Interface::default();
    let g = c.generation();
    let f = p.join("avis.html");
    etat.modifier(&d);
    assert!(!etat.verifiees[0]);
    assert!(etat.fichier(&mut d, Action::Lecteur, &f, &c, g).is_err());
    assert!(etat.fichier(&mut d, Action::Rapport, &p, &c, g).is_err());
    etat.verifiees.fill(true);
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    for a in [Action::Lecteur, Action::Rapport, Action::Sauver] {
        assert!(etat.fichier(&mut d, a, &f, &c, c.generation()).is_err())
    }
    profils.actif = 0;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(etat.fichier(&mut d, Action::Lecteur, &f, &c, g).is_err());
    assert!(!f.exists());
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn la_zone_se_place_dans_les_pixels_meme_au_zoom() {
    let d = dossier();
    let im = d.vues[0].actuelle();
    let r = Rect::from_min_size(Pos2::new(10., 10.), Vec2::new(300., 182.));
    assert_eq!(
        toile::pixels(im, r, Pos2::new(20., 15.), Pos2::new(10., 10.)),
        [0, 0, 21, 11]
    );
    assert_eq!(toile::pixels(im, r, r.max, r.max), [599, 363, 1, 1]);
}
#[test]
fn le_titre_se_tape_sous_un_message_qui_s_efface() {
    let dir = std::env::temp_dir().join(disque::identifiant());
    let c = Partage::depuis(Ok(dir.join("c.json")));
    let d = dossier();
    let mut a = Atelier {
        generation: c.generation(),
        ouverture: None,
        etat: Interface {
            verifiees: vec![false; d.vues.len()],
            message: tr().relecture.conflit.into(),
            ..Default::default()
        },
        dossier: Some(d),
    };
    a.dossier.as_mut().unwrap().titre = "court".into();
    let mut f = Fenetre::nouvelle();
    f.cliquer("court", |ui| a.afficher(ui, &c));
    f.touche(egui::Key::End, |ui| a.afficher(ui, &c));
    f.taper("-abc", |ui| a.afficher(ui, &c));
    assert_eq!(a.dossier.as_ref().unwrap().titre, "court-abc");
    assert!(a.etat.message.is_empty());
}
