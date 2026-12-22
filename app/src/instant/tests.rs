use super::*;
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
        assert!(a.executer(&c, choix, &d.0).is_err());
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
