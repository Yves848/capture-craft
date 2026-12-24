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
/// Une bibliothèque d'une capture, un document qui l'emploie, et le lot créé par l'atelier.
fn revision(nom: &str, article: &str) -> (PathBuf, PathBuf, Partage, Box<Atelier>) {
    use crate::{bibliotheque::Bibliotheque, configuration::Tampon};
    let p = std::env::temp_dir().join(format!("diffusion-{nom}-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    let p = fs::canonicalize(p).unwrap();
    let (r, docs) = (p.join("captures"), p.join("docs"));
    fs::create_dir(&r).unwrap();
    fs::create_dir(&docs).unwrap();
    let image = |b: &[u8]| decoder_png(b).unwrap().image;
    let avant = include_bytes!("../../../essai/diffusion/billet.png");
    let apres = include_bytes!("../../../essai/diffusion/correction.png");
    let e = Bibliotheque::a(r.clone())
        .ranger(
            &image(apres),
            ccraft_coeur::Horodatage::new(2026, 11, 19, 14, 2, 11).unwrap(),
            ccraft_coeur::Provenance {
                date: "2026-11-19T14:02:11+01:00".into(),
                application: None,
                fenetre: None,
            },
            &Tampon::AUCUN,
        )
        .unwrap();
    fs::write(docs.join("billet.png"), avant).unwrap();
    fs::write(docs.join("article.md"), article).unwrap();
    let c = Partage::depuis(Ok(p.join("c.json")));
    let mut a = Atelier::bibliotheque(&c, &r, &[]);
    a.dossier = Some(docs.clone());
    a.source = Some(Image::ouvrir(&docs.join("billet.png")).unwrap());
    a.correction = Some(Image::ouvrir(&e.visible).unwrap());
    a.onglet = Onglet::Actualiser;
    let (i, j) = (a.source.as_ref().unwrap(), a.correction.as_ref().unwrap());
    let mut inv = disque::chercher(&docs, &i.pixels, &j.pixels, &a.prive).unwrap();
    inv.usages.iter_mut().for_each(|u| u.choisi = true);
    a.analyse = Some(Analyse {
        inv,
        mots: [vec![], vec![]],
    });
    (p, r, c, a)
}
#[test]
fn un_lot_retire_ne_reste_pas_lie_a_la_bibliotheque() {
    let (p, r, c, mut a) = revision("retrait", "![a](billet.png)\n");
    let liens = || -> usize {
        let reg = crate::catalogue::lire(&r).unwrap();
        reg.fiches.values().map(|s| s.usages.len()).sum()
    };
    a.preparer().unwrap();
    a.accord = true;
    a.appliquer(&c).unwrap();
    assert_eq!(liens(), 2);
    let id = a.historique[0].0.clone();
    let base = a.dossier.clone().unwrap();
    let visa = disque::annuler(&base, &a.prive, &id, None).unwrap();
    a.retirer(&c, &id, &visa).unwrap();
    assert!(!base.join("article-v2.md").exists());
    assert_eq!((liens(), a.connus.len()), (0, 0));
    assert_eq!(a.message, tr().diffusion.retire);
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn un_texte_alternatif_vide_montre_l_usage_a_completer() {
    let (p, _, _, mut a) = revision("muet", "![a](billet.png)\n\n![](billet.png)\n");
    assert_eq!(a.preparer(), Err(Refus::Texte));
    assert_eq!(a.rang, 1);
    a.analyse.as_mut().unwrap().inv.usages[1].alt = "CTA-3".into();
    a.preparer().unwrap();
    fs::remove_dir_all(p).unwrap();
}
