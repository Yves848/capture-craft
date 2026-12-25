use super::*;
use crate::{LigneLue, decouper};
mod bandes;
mod carte;
mod coupures;
mod raccords;
fn extrait(x: u32, y: u32, w: u32, h: u32, fixes: bool) -> ImageRvba {
    let mut pixels = vec![];
    let n = u32::from(fixes);
    for j in 0..h + n {
        for i in 0..w + n {
            let col = if i < n { 0 } else { x + i + 1 - n };
            let ligne = if j < n { 0 } else { y + j + 1 - n };
            pixels.extend_from_slice(&[col as u8, ligne as u8, (ligne / 256) as u8, 255]);
        }
    }
    ImageRvba::new(w + n, h + n, pixels)
        .unwrap()
        .avec_densite(Densite::depuis_ppp(192.))
}
#[test]
fn un_trou_reste_en_attente_et_se_repare_sans_inventer_1045() {
    let a = extrait(0, 1040, 24, 4, false);
    let b = extrait(0, 1045, 24, 4, false);
    let mut p = Planche::commencer(&a, Bandes::default(), BUDGET).unwrap();
    assert_eq!(p.ajouter(&a), Ok(Raccord::Immobile));
    assert_eq!(p.ajouter(&b), Err(Incident::AucunRepere));
    assert_eq!(p.rendu(true).unwrap(), a);
    let jonction = extrait(0, 1042, 24, 5, false);
    p.ajouter(&jonction).unwrap();
    p.ajouter(&b).unwrap();
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 1040, 24, 9, false));
    assert!(p.annuler());
    assert_eq!(p.ajouter(&a), Ok(Raccord::Retour));
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 1040, 24, 7, false));
    p.ajouter(&extrait(0, 1042, 24, 6, false)).unwrap();
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 1040, 24, 8, false));
}
#[test]
fn six_vues_en_serpent_couvrent_48_cellules_et_un_seul_entete() {
    let lire = |x, y| extrait(x, y, 4, 4, true);
    let mut p = Planche::commencer(
        &lire(0, 0),
        Bandes {
            haut: 1,
            gauche: 1,
            bas: 0,
        },
        BUDGET,
    )
    .unwrap();
    for (x, y) in [(2, 0), (2, 2), (0, 2), (0, 4), (2, 4)] {
        p.ajouter(&lire(x, y)).unwrap();
        if (x, y) == (2, 2) {
            assert_eq!(p.rendu(true), Err(Incident::Trou));
        }
    }
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 0, 6, 8, true));
    assert_eq!(p.rendu(false).unwrap(), extrait(0, 0, 6, 8, false));
    assert_eq!(p.ajouter(&lire(0, 4)), Ok(Raccord::Retour));
}
#[test]
fn changement_ambiguite_et_budget_preservent_les_tuiles() {
    let a = extrait(0, 0, 42, 18, false);
    let mut p = Planche::commencer(&a, Bandes::default(), COUT).unwrap();
    let mut pixels = extrait(0, 9, 42, 18, false).octets().to_vec();
    pixels[5] = 193;
    let nouvelle = ImageRvba::new(42, 18, pixels)
        .unwrap()
        .avec_densite(a.densite());
    assert_eq!(p.ajouter(&nouvelle), Err(Incident::Modifie));
    assert_eq!(p.rendu(true).unwrap(), a);
    assert!(matches!(
        Planche::commencer(&a, Bandes::default(), COUT - 1),
        Err(Incident::Budget)
    ));
    let lignes = |premiere: u8| {
        let mut v = vec![];
        for j in 0..8 {
            v.extend([0, (premiere + j) % 2, 0, 255].repeat(8))
        }
        ImageRvba::new(8, 8, v).unwrap()
    };
    let mut p = Planche::commencer(&lignes(0), Bandes::default(), BUDGET).unwrap();
    assert_eq!(p.ajouter(&lignes(1)), Err(Incident::Ambigu));
}
#[test]
fn des_pages_jointives_et_un_pdf_contenant_uniquement_les_pixels_visibles() {
    let image = extrait(0, 1040, 12, 8, true);
    let mut d = Decoupe::nouvelle([13, 9], [13, 5], 1, 1).unwrap();
    assert_eq!(d.nombre(), 2);
    let extraire = |z| decouper(&image, Some(z)).map_err(|_| Incident::Dimensions);
    assert_eq!(d.page(0, extraire).unwrap(), extrait(0, 1040, 12, 4, true));
    assert_eq!(d.page(1, extraire).unwrap(), extrait(0, 1044, 12, 4, true));
    assert!(d.deplacer(false, 0, 6));
    assert_eq!(d.page(1, extraire).unwrap(), extrait(0, 1045, 12, 3, true));
    assert!(!d.deplacer(false, 0, 9));
    let flux = pdf(d.nombre(), |i| d.page(i, extraire)).unwrap();
    let s = String::from_utf8_lossy(&flux);
    assert!(s.contains("/Count 2"));
    assert_eq!(s.matches("/Subtype /Image").count(), 2);
    for cle in [
        "/Font",
        "/Metadata",
        "/EmbeddedFile",
        "/JavaScript",
        "/Annots",
    ] {
        assert!(!s.contains(cle))
    }
}
#[test]
fn un_mot_au_raccord_et_deux_occurrences_a_deux_positions() {
    let l = |y| LigneLue {
        texte: "14,99".into(),
        cadre: [10., y, 44., 15.],
        mots: vec![],
    };
    let mut index = Index::default();
    let z = plages(800, 3900);
    index.remplacer(z[0], vec![l(1960.)]);
    index.remplacer(z[1], vec![l(104.), l(164.)]);
    assert_eq!(index.lignes().len(), 2);
    assert_eq!(index.lignes()[1].cadre[1], 2020.);
    index.remplacer(z[1], vec![]);
    assert_eq!(index.lignes().len(), 1);
}
#[test]
fn region_a_cheval_sur_les_tuiles_et_borne_sur_une_capture_haute() {
    let a = extrait(0, 0, 180, 254, false);
    let mut p = Planche::commencer(&a, Bandes::default(), 16 * 1024 * 1024).unwrap();
    for i in 1..36 {
        p.ajouter(&extrait(0, i * 170, 180, 254, false)).unwrap();
    }
    let zone = RectPx {
        x: 99,
        y: 490,
        largeur: 75,
        hauteur: 520,
    };
    assert_eq!(
        p.region(zone, true).unwrap(),
        extrait(99, 490, 75, 520, false)
    );
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 0, 180, 6204, false));
    assert!(p.octets() < 10 * 1024 * 1024);
    assert!(p.apercu(240, true).hauteur() <= 240);
}
