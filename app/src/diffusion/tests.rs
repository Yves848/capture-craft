use super::*;
use std::fs;
fn session(nom: &str) -> (PathBuf, Partage, Box<Atelier>) {
    let p = std::env::temp_dir().join(format!("diffusion-{nom}-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    let c = Partage::depuis(Ok(p.join("c.json")));
    let mut a = Atelier::bibliotheque(&c, &p, &[]);
    let article = p.join("document.md");
    fs::write(&article, "v1").unwrap();
    a.choisir(Ouvrir::Document, article, &c).unwrap();
    a.onglet = Onglet::Depot;
    a.description = "CTA-3".into();
    (p, c, a)
}
#[test]
fn favoris_sans_description_et_retrait_sans_perte() {
    let (p, c, mut a) = session("favoris");
    a.destination.style = Style::Compact;
    a.favori(None).unwrap();
    let mut b = Atelier::creer(&c);
    assert_eq!(b.favoris[0].1, a.destination);
    assert!(
        !fs::read_to_string(b.prive.join("favoris.json"))
            .unwrap()
            .contains(&a.description)
    );
    b.favori(Some(0)).unwrap();
    assert!(Atelier::creer(&c).favoris.is_empty());
    assert!(p.join("document.md").exists());
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn aucun_depot_sans_accord_et_un_changement_de_profil_perime_le_lot() {
    let (p, c, mut a) = session("profil");
    a.preparer().unwrap();
    assert_eq!(a.appliquer(&c), Err(Refus::Accord));
    a.accord = true;
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    assert_eq!(a.appliquer(&c), Err(Refus::Protege));
    profils.actif = 0;
    c.enregistrer_les_profils(&profils).unwrap();
    assert_eq!(a.appliquer(&c), Err(Refus::Protege));
    assert!(!p.join("capture.png").exists());
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn le_document_est_relu_meme_apres_avoir_coche_l_accord() {
    let (p, c, mut a) = session("article");
    a.preparer().unwrap();
    a.accord = true;
    fs::write(p.join("document.md"), "v2").unwrap();
    assert_eq!(a.appliquer(&c), Err(Refus::Conflit));
    assert!(!p.join("capture.png").exists());
    a.preparer().unwrap();
    assert!(!a.accord);
    a.accord = true;
    a.appliquer(&c).unwrap();
    assert_eq!(a.copie, "![CTA-3](capture.png)");
    assert!(p.join("capture.png").exists());
    assert_eq!(fs::read_to_string(p.join("document.md")).unwrap(), "v2");
    assert_eq!(a.historique.len(), 1);
    fs::remove_dir_all(p).unwrap();
}
