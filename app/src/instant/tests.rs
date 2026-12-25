#![cfg(test)]
use super::*;
use crate::composants::banc::Fenetre;
use std::fs;
struct Essai(std::path::PathBuf);
impl Essai {
    fn de(nom: &str) -> (Self, Partage, Atelier) {
        let dir = std::env::temp_dir().join(format!("cc-instant-{}-{nom}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut a = Atelier::nouveau(&c);
        a.demonstration().unwrap();
        (Self(dir), c, a)
    }
}
impl Drop for Essai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn simulation_locale_sans_bureau_et_sans_ecriture() {
    let (d, _, mut a) = Essai::de("simulation");
    assert_eq!(a.film.nombre(), 26);
    assert_eq!(a.film.duree(), 5000);
    assert_eq!(a.film.vues().len(), 5);
    assert_eq!(a.film.rejouer(&a.regle, None, |_| panic!()).unwrap(), [3]);
    a.regle.maintien_ms = 2000;
    assert!(
        a.film
            .rejouer(&a.regle, None, |_| panic!())
            .unwrap()
            .is_empty()
    );
    a.regle.maintien_ms = 0;
    a.regle.disparition = true;
    assert_eq!(a.film.rejouer(&a.regle, None, |_| panic!()).unwrap(), [4]);
    assert!(a.demarrer().is_err());
    assert!(a.cible.is_none());
    assert!(fs::read_dir(&d.0).unwrap().next().is_none());
}
#[test]
fn un_masque_pour_trois_vues_et_aucune_donnee_ocr_dans_les_sorties() {
    let (d, c, mut a) = Essai::de("sorties");
    a.regle.texte = "secret-uniquement-local".into();
    a.regle.masques.push(RectPx {
        x: 0,
        y: 60,
        largeur: 450,
        hauteur: 80,
    });
    assert_eq!(a.triplet(), Some([2, 3, 4]));
    assert!(a.executer(&c, Sortie::Ticket, &d.0).is_err());
    a.valide = true;
    for (choix, nom, md) in [
        (Sortie::Ticket, "ticket-instant", "ticket.md"),
        (Sortie::Guide, "guide-instant", "README.md"),
    ] {
        a.executer(&c, choix, &d.0).unwrap();
        let refus = a.executer(&c, choix, &d.0).unwrap_err();
        assert_eq!(refus, tr().instant.destination);
        let repertoire = d.0.join(nom);
        let texte = fs::read_to_string(repertoire.join(md)).unwrap();
        assert!(!texte.contains("secret") && !texte.contains(tr().instant.archive));
        assert!(texte.contains("3000"));
        let mut images = 0;
        for f in fs::read_dir(repertoire).unwrap() {
            let p = f.unwrap().path();
            if p.extension().unwrap() == "png" {
                assert!(texte.contains(p.file_name().unwrap().to_str().unwrap()));
                let i = ccraft_coeur::decoder_png(&fs::read(&p).unwrap())
                    .unwrap()
                    .image;
                assert_eq!(i.pixel(72, 101), [21, 26, 42, 255]);
                images += 1;
            }
        }
        assert_eq!(images, 3);
    }
    a.sequence[2] = Some(1);
    assert!(a.triplet().is_none());
    a.invalider();
    assert!(!a.valide);
}
#[test]
fn modeles_sans_images_sans_autorisation_sans_levee_de_masque() {
    let (d, c, mut a) = Essai::de("modeles");
    a.temoin = Some(a.film.vues()[1].image.clone());
    a.regle.texte = "champ-obsolete".into();
    let f = d.0.join("regle.json");
    a.executer(&c, Sortie::Regle, &f).unwrap();
    let json = fs::read_to_string(&f).unwrap();
    assert!(!json.contains("champ-obsolete"));
    assert!(json.len() < 1500);
    a.regle.masques = vec![RectPx {
        x: 2,
        y: 3,
        largeur: 4,
        hauteur: 5,
    }];
    a.valide = true;
    a.executer(&c, Sortie::Ouvrir, &f).unwrap();
    assert!(!a.valide && a.temoin.is_none() && a.cible.is_none());
    assert_eq!(a.regle.masques.len(), 1);
    a.dimensions = Some([801, 278]);
    assert!(a.executer(&c, Sortie::Ouvrir, &f).is_err());
    a.dimensions = Some([800, 278]);
    fs::write(&f, json.replace("800", "0")).unwrap();
    assert!(a.executer(&c, Sortie::Ouvrir, &f).is_err());
    assert_eq!(a.regle.masques.len(), 1);
}
#[test]
fn confidentialite_et_perte_de_configuration_bloquent_toutes_les_sorties() {
    let (d, c, mut a) = Essai::de("prive");
    a.valide = true;
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    for mode in [
        Sortie::Ticket,
        Sortie::Png,
        Sortie::Regle,
        Sortie::Ouvrir,
        Sortie::Guide,
    ] {
        assert!(a.executer(&c, mode, &d.0.join("sortie")).is_err());
    }
    assert!(!d.0.join("sortie").exists());
    profils.actif = 0;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(
        a.executer(&c, Sortie::Png, &d.0.join("sortie.png"))
            .is_err()
    );
}

#[test]
fn la_regle_livree_detecte_l_alerte_et_protege_le_nom_sur_les_cinq_vues() {
    let (d, c, mut a) = Essai::de("essai");
    let regle = d.0.join("instant.json");
    fs::write(&regle, include_bytes!("../../../essai/instant.json")).unwrap();
    a.executer(&c, Sortie::Ouvrir, &regle).unwrap();
    assert_eq!(a.film.rejouer(&a.regle, None, |_| panic!()).unwrap(), [3]);
    for v in a.film.vues() {
        let rendu = proteger(&v.image, &a.regle.masques, None).unwrap();
        assert_eq!(rendu.pixel(54, 100), [21, 26, 42, 255]);
        assert_eq!(rendu.pixel(52, 151), v.image.pixel(52, 151));
    }
}

/// La première lettre efface le message affiché au-dessus. Le champ ne doit
/// pas y perdre la main, ni pour un texte ni pour une valeur.
#[test]
fn la_saisie_d_une_regle_survit_au_message_qui_s_efface() {
    let (_d, c, mut a) = Essai::de("saisie");
    let t = &tr().instant;
    let mut f = Fenetre::nouvelle();
    a.regle.critere = Critere::Texte;
    a.message = t.aucune.into();
    f.cliquer(t.lecture, |ui| a.afficher(ui, &c));
    assert_eq!(a.message, t.aucune, "le clic seul n'efface rien");
    f.taper("perdue", |ui| a.afficher(ui, &c));
    assert_eq!(a.regle.texte, "perdue");
    assert!(a.message.is_empty());

    a.regle = Regle {
        critere: Critere::Couleur,
        couleur: [11, 12, 13],
        tolerance: 14,
        pour_mille: 15,
        maintien_ms: 16,
        ..a.regle.clone()
    };
    for (affiche, lire) in [
        ("11", (|r| r.couleur[0].into()) as fn(&Regle) -> u64),
        ("14", |r| r.tolerance.into()),
        ("15", |r| r.pour_mille.into()),
        ("16", |r| r.maintien_ms),
    ] {
        a.message = t.aucune.into();
        f.cliquer(affiche, |ui| a.afficher(ui, &c));
        f.taper("123", |ui| a.afficher(ui, &c));
        assert_eq!(lire(&a.regle), 123, "{affiche}");
        assert!(a.message.is_empty());
    }
}
/// Sans autorisation, aucune fenêtre ne se liste : la raison du système passe avant
/// « indisponible ou modifiée », qui ferait chercher une fenêtre perdue.
#[test]
fn une_liste_vide_dit_pourquoi_quand_la_capture_est_refusee() {
    let detail = tr().capture.ecran_non_autorise;
    assert_eq!(Atelier::constat(&[], Some(detail.into())), detail);
    assert_eq!(Atelier::constat(&[], None), tr().instant.perdu);
    let fenetre = Cible {
        id: "1".into(),
        pid: 1,
        application: String::new(),
        titre: String::new(),
        cadre: [0., 0., 10., 10.],
    };
    assert_eq!(Atelier::constat(&[fenetre], None), "");
}

/// Fermer la bibliothèque perdait une série de prises sans un mot.
#[test]
fn fermer_retient_une_fois_une_serie_dont_rien_n_est_sorti() {
    let (d, c, mut a) = Essai::de("retenue");
    assert!(!a.retenir(), "la simulation n'est à personne");
    let mut a2 = Atelier::avec_des_prises(&c);
    assert!(a2.retenir());
    assert!(!a2.retenir(), "la redemande abandonne");
    // Une vue exportée : la série a servi.
    let mut a3 = Atelier::avec_des_prises(&c);
    a3.sortir(&c, Sortie::Png, &d.0.join("vue.png"));
    assert_eq!(a3.message, tr().instant.succes);
    assert!(!a3.retenir());
    // Une règle enregistrée ne garde aucune prise.
    let mut a4 = Atelier::avec_des_prises(&c);
    a4.regle.zone = Some(cadre(&a4.film.vues()[0].image));
    a4.sortir(&c, Sortie::Regle, &d.0.join("regle.json"));
    assert_eq!(a4.message, tr().instant.succes);
    assert!(a4.retenir());
    a = a4;
    // Une autre série n'a rien d'exporté.
    a.retenue.sortie = true;
    let film = a.film.clone();
    a.remplacer(film, 0);
    assert!(a.retenir());
}

/// Des prises en cours s'arrêtent, et se relisent, au lieu de disparaître.
#[test]
fn fermer_pendant_les_prises_les_arrete_et_les_garde() {
    let (_d, c, _) = Essai::de("prises-en-cours");
    let mut a = Atelier::avec_des_prises(&c);
    a.session = Some(Session::nouvelle(Programme::default()));
    assert!(a.retenir());
    assert!(
        a.session.is_none(),
        "les prises continuent derrière la question"
    );
    assert_eq!(a.film.nombre(), 2);
    assert!(a.onglet == Onglet::Film);
}

#[test]
fn fermer_et_effacer_une_serie_se_confirme() {
    let (_d, c, _) = Essai::de("effacer");
    let t = &tr().instant;
    let mut a = Atelier::avec_des_prises(&c);
    let mut f = Fenetre::nouvelle();
    let mut ouvert = true;
    f.cliquer(t.abandon, |ui| ouvert &= a.afficher(ui, &c));
    assert!(ouvert && f.affiche(t.a_perdre), "la série part sans un mot");
    f.cliquer(tr().direct.rester, |ui| ouvert &= a.afficher(ui, &c));
    assert!(ouvert && !f.affiche(t.a_perdre));
    f.cliquer(t.abandon, |ui| ouvert &= a.afficher(ui, &c));
    f.cliquer(t.abandon, |ui| ouvert &= a.afficher(ui, &c));
    assert!(!ouvert);
}

/// 237.2, le même défaut pour une série : la fenêtre a bougé entre le choix et le départ.
#[test]
fn une_serie_part_de_la_place_actuelle_de_la_fenetre() {
    let fenetre = |x| Cible {
        id: "4".into(),
        pid: 41,
        application: "suivi".into(),
        titre: "Colis".into(),
        cadre: [x, 0., 640., 400.],
    };
    let mut a = Atelier::nouveau(&Partage::depuis(Err(String::new())));
    a.cible = Some(fenetre(0.));
    a.retrouver(&[fenetre(700.)]);
    assert_eq!(a.cible, Some(fenetre(700.)));
    // Introuvable : la prise le dira.
    a.retrouver(&[]);
    assert_eq!(a.cible, Some(fenetre(700.)));
}

/// 96.5 : l'image de dimensions impaires se posait sur un demi-pixel.
#[test]
fn a_100_pour_cent_une_vue_est_nette_quelle_que_soit_la_fenetre() {
    let (_d, c, mut a) = Essai::de("nette");
    a.vue.zoom = 1.;
    let mut f = Fenetre::nouvelle();
    for plus in [0., 1.] {
        f.taille = Vec2::new(1280. + plus, 900. + plus);
        f.reposer(|ui| a.afficher(ui, &c));
        assert!(f.montre_nette(Vec2::new(800., 278.)), "fenêtre + {plus}");
    }
}
