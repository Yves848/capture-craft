use super::*;
fn image(n: u8) -> ImageRvba {
    ImageRvba::new(4, 2, [n, 0, 0, 255].repeat(8)).unwrap()
}
fn film(n: &[u8]) -> Film {
    let mut f = Film::default();
    for (i, &v) in n.iter().enumerate() {
        f.ajouter(i as u64 * 100, image(v), 5000).unwrap()
    }
    f
}
const GAUCHE: RectPx = RectPx {
    x: 0,
    y: 0,
    largeur: 2,
    hauteur: 2,
};
#[test]
fn expiration_au_milieu_d_un_groupe_et_borne_en_octets() {
    let mut f = film(&[1, 1, 1, 2]);
    f.inserer(400, Arc::new(image(2)), 250, 64).unwrap();
    assert_eq!((f.nombre(), f.octets(), f.duree()), (3, 64, 200));
    assert_eq!(f.vues()[0].debut(), 200);
    f.inserer(500, Arc::new(image(3)), 500, 64).unwrap();
    assert_eq!((f.nombre(), f.octets(), f.retirees()), (3, 64, 3));
    assert_eq!(f.index(100), None);
    assert_eq!(f.index(400), Some(0));
    assert_eq!(
        f.inserer(600, Arc::new(image(3)), 500, 4),
        Err(Refus::Limite)
    );
    assert_eq!(f.ajouter(500, image(3), 1000), Err(Refus::Ordre));
    assert_eq!(
        f.ajouter(600, ImageRvba::new(8, 1, vec![0; 32]).unwrap(), 1000),
        Err(Refus::Taille)
    );
    assert_eq!(f.octets(), 64);
}
#[test]
fn trois_durees_bornees_et_cadence_4k() {
    for horizon in [5000, 10000, 30000] {
        let mut f = Film::default();
        for t in (0..=60000).step_by(50) {
            f.ajouter(t, image(3), horizon).unwrap()
        }
        assert_eq!(f.duree(), horizon);
        assert_eq!(f.vues().len(), 1);
        assert_eq!(f.nombre(), horizon as usize / 50 + 1);
        assert_eq!(f.octets(), 32);
    }
    let mut f = Film::default();
    f.ajouter(
        0,
        ImageRvba::new(3840, 2160, vec![0; 3840 * 2160 * 4]).unwrap(),
        30000,
    )
    .unwrap();
    assert_eq!(f.pas_ms(30000, 200), 4286);
    assert_eq!(f.pas_ms(5000, 200), 715);
}
#[test]
fn absence_des_voisins_et_retour_a_la_meme_image() {
    let f = film(&[0, 0, 200, 0]);
    assert_eq!(f.sequence(0), [None, Some(0), Some(1)]);
    assert_eq!(f.sequence(1), [Some(0), Some(1), Some(2)]);
    assert_eq!(f.sequence(2), [Some(1), Some(2), None]);
    assert_eq!(f.sequence(3), [None; 3]);
    assert_eq!(
        f.rejouer(&Regle::default(), None, |_| panic!()).unwrap(),
        [1, 2]
    );
}
#[test]
fn apparitions_disparitions_et_maintien_des_doublons() {
    let f = film(&[0, 200, 0, 200, 200, 200, 0, 0, 0]);
    let mut r = Regle {
        critere: Critere::Temoin,
        maintien_ms: 200,
        ..Default::default()
    };
    assert_eq!(
        f.rejouer(&r, None, |_| panic!()),
        Err(Probleme::Refus(Refus::Temoin))
    );
    assert_eq!(f.rejouer(&r, Some(&image(200)), |_| panic!()).unwrap(), [3]);
    r.disparition = true;
    assert_eq!(f.rejouer(&r, Some(&image(200)), |_| panic!()).unwrap(), [4]);
    r.critere = Critere::Couleur;
    r.couleur = [201, 0, 0];
    assert_eq!(f.rejouer(&r, None, |_| panic!()).unwrap(), [4]);
    r.disparition = false;
    r.maintien_ms = 0;
    assert_eq!(f.rejouer(&r, None, |_| panic!()).unwrap(), [1, 3]);
}
#[test]
fn une_animation_ne_confirme_pas_un_changement_stable() {
    let f = film(&[0, 100, 200, 100, 0, 50, 51, 50, 50]);
    let r = Regle {
        maintien_ms: 200,
        ..Default::default()
    };
    assert_eq!(f.rejouer(&r, None, |_| panic!()).unwrap(), [5]);
}
#[test]
fn zone_exclue_masquee_recadree_et_lecture_locale() {
    let f = film(&[0, 0, 200, 200]);
    let mut r = Regle {
        critere: Critere::Texte,
        texte: "e42".into(),
        masques: vec![GAUCHE],
        ..Default::default()
    };
    let mut appels = 0;
    let resultat = f.rejouer(&r, None, |i| {
        appels += 1;
        assert_eq!(i.pixel(1, 1), [21, 26, 42, 255]);
        Ok(if i.pixel(2, 0)[0] > 0 {
            "E42".into()
        } else {
            "OK".into()
        })
    });
    assert_eq!(resultat.unwrap(), [1]);
    assert_eq!(appels, 2);
    assert_eq!(
        f.rejouer(&r, None, |_| Err("OCR".into())),
        Err(Probleme::Lecture("OCR".into()))
    );
    r.ignorees.push(RectPx {
        x: 2,
        largeur: 1,
        ..GAUCHE
    });
    let e = r.ecart(&image(0), &image(200)).unwrap();
    assert_eq!(e.total, 2);
    assert_eq!(
        e.boite,
        Some(RectPx {
            x: 3,
            largeur: 1,
            ..GAUCHE
        })
    );
    assert_eq!(
        r.pour_lecture(&image(2)).unwrap().pixel(2, 0),
        [21, 26, 42, 255]
    );
    assert_eq!(
        proteger(&image(2), &r.masques, None).unwrap().pixel(2, 0),
        [2, 0, 0, 255]
    );
    r.zone = Some(GAUCHE);
    assert_eq!(r.ecart(&image(1), &image(2)), Err(Refus::Zone));
    r.masques.clear();
    assert_eq!(taille(&r.pour_lecture(&image(2)).unwrap()), [2, 2]);
    r.zone = Some(RectPx {
        x: u32::MAX,
        ..GAUCHE
    });
    assert_eq!(r.pour_lecture(&image(2)), Err(Refus::Zone));
}
/// Un pourcentage, une barre et une alerte changent ; le titre qui les sépare, non.
#[test]
fn chaque_endroit_qui_change_a_son_cadre() {
    let (l, h) = (400u32, 300u32);
    let peindre = |zones: &[RectPx]| {
        let octets = (0..l * h).flat_map(|i| {
            let (x, y) = (i % l, i / l);
            let dedans = zones
                .iter()
                .any(|r| x >= r.x && x < r.x + r.largeur && y >= r.y && y < r.y + r.hauteur);
            if dedans { [200, 0, 0, 255] } else { [9; 4] }
        });
        ImageRvba::new(l, h, octets.collect()).unwrap()
    };
    let r = |x, y, largeur, hauteur| RectPx {
        x,
        y,
        largeur,
        hauteur,
    };
    let regle = Regle::default();
    let vide = peindre(&[]);
    let changes = [r(300, 10, 40, 12), r(20, 100, 350, 8), r(20, 220, 180, 50)];
    let (e, zones) = regle.localiser(&vide, &peindre(&changes)).unwrap();
    assert_eq!(zones, changes);
    assert_eq!(e, regle.ecart(&vide, &peindre(&changes)).unwrap());
    // Deux lettres voisines ne font pas deux endroits.
    let lettres = peindre(&[r(100, 50, 6, 10), r(110, 50, 6, 10), r(120, 50, 6, 10)]);
    assert_eq!(
        regle.localiser(&vide, &lettres).unwrap().1,
        [r(100, 50, 26, 10)]
    );
    assert_eq!(regle.localiser(&vide, &vide).unwrap().1, []);
    // Un changement ignoré ou masqué n'a pas de cadre.
    let sans = Regle {
        ignorees: vec![changes[0]],
        masques: vec![changes[1]],
        ..Default::default()
    };
    assert_eq!(
        sans.localiser(&vide, &peindre(&changes)).unwrap().1,
        [changes[2]]
    );
    // Des points partout : quelques cadres, et chaque point dans l'un d'eux.
    let points: Vec<_> = (0..70).map(|i| r(i % 10 * 40, i / 10 * 40, 1, 1)).collect();
    let (_, zones) = regle.localiser(&vide, &peindre(&points)).unwrap();
    assert!((1..=24).contains(&zones.len()), "{zones:?}");
    assert!(points.iter().all(|p| {
        zones
            .iter()
            .any(|z| z.x <= p.x && p.x < z.x + z.largeur && z.y <= p.y && p.y < z.y + z.hauteur)
    }));
}
#[test]
fn proportion_pixels_et_seuil_rgb() {
    let mut r = Regle {
        tolerance: 5,
        pour_mille: 126,
        ..Default::default()
    };
    let a = image(0);
    let mut b = a.octets().to_owned();
    b[0] = 6;
    b[4] = 5;
    let mut f = Film::default();
    f.ajouter(0, a, 5000).unwrap();
    f.ajouter(20, ImageRvba::new(4, 2, b).unwrap(), 5000)
        .unwrap();
    assert!(f.rejouer(&r, None, |_| panic!()).unwrap().is_empty());
    r.pour_mille = 125;
    assert_eq!(f.rejouer(&r, None, |_| panic!()).unwrap(), [1]);
}
