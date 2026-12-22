use super::*;
const BLANC: Couleur = Couleur::opaque(255, 255, 255);
const NOIR: Couleur = Couleur::opaque(0, 0, 0);
fn photo(w: u32, h: u32, mut f: impl FnMut(u32, u32) -> Couleur) -> (Document, OrigineChargee) {
    let mut p = vec![];
    for y in 0..h {
        for x in 0..w {
            let c = f(x, y);
            p.extend([c.r, c.v, c.b, c.a]);
        }
    }
    let png = crate::encoder_png(&ImageRvba::new(w, h, p).unwrap()).unwrap();
    let (d, _) = Document::nouveau("essai.png", &png).unwrap();
    let o = OrigineChargee::charger(&d.origine, &png).unwrap();
    (d, o)
}
fn cote() -> Cote {
    Cote {
        a: [20, 40],
        b: [44, 40],
        c: [20, 70],
        libelle: "Marge".into(),
        echelle: Some(2.),
        axe: Axe::Horizontal,
    }
}
fn masquer(d: &mut Document, r: RectPx) {
    d.annotations.push(Annotation::Masque {
        zone: crate::ZoneMasque::Rectangle(r),
        motif: crate::GenreMasque::Aplat { couleur: NOIR },
    })
}
#[test]
fn angles_distances_et_densites_independantes_de_la_vue() {
    let mut c = cote();
    assert_eq!(c.valeur(), Some(12.));
    c.echelle = Some(1.5);
    assert_eq!(c.valeur(), Some(16.));
    c.axe = Axe::Angle;
    assert_eq!(c.valeur(), Some(90.));
    c.axe = Axe::Libre;
    c.echelle = None;
    c.b = [23, 44];
    assert_eq!(c.valeur(), Some(5.));
    for (s, base) in [
        (Systeme::Macos, 72.),
        (Systeme::Windows, 96.),
        (Systeme::Linux, 96.),
    ] {
        for k in [1., 1.5, 2.] {
            assert_eq!(
                s.facteur(crate::Densite::depuis_ppp(k * base).unwrap()),
                Some(k)
            );
        }
    }
    let (mut d, o) = photo(220, 100, |_, _| BLANC);
    let initial = o.aplatir(&d).unwrap();
    d.cotes.push(cote());
    assert_eq!(Document::lire(&d.ecrire()).unwrap(), d);
    assert_ne!(o.aplatir(&d).unwrap().octets(), initial.octets());
    assert_eq!(
        Observation::nouvelle(&d, &o).unwrap().image().octets(),
        initial.octets()
    );
    d.cotes[0].a = [400, 2];
    assert!(d.valider().is_err());
}
#[test]
fn la_pipette_exclut_le_secret_les_bords_et_les_pixels_invisibles() {
    let (mut d, o) = photo(24, 16, |x, _| {
        if x == 5 {
            Couleur::opaque(255, 0, 0)
        } else if x == 7 {
            Couleur { a: 0, ..NOIR }
        } else {
            BLANC
        }
    });
    d.rognage = Some(rectangle([2, 2], [20, 12]));
    masquer(&mut d, rectangle([5, 2], [6, 12]));
    let v = Observation::nouvelle(&d, &o).unwrap();
    let e = v.prelever(rectangle([0, 2], [10, 3])).unwrap();
    assert_eq!(e.n, 6);
    assert_eq!(e.moyenne, BLANC);
    assert_eq!(e.palette, vec![BLANC]);
    assert!(v.prelever(rectangle([5, 3], [6, 6])).is_none());
    assert!(v.guides([4, 3], 0, 6).is_empty());
    assert!(v.degrade(v.zone()).is_none());
    let p = Nuance {
        nom: "test".into(),
        couleur: Couleur { a: 128, ..BLANC },
    };
    let (css, json) = exporter(std::slice::from_ref(&p)).unwrap();
    assert!(css.contains("--test: #ffffff80;"));
    assert!(json.contains("0.5020"));
    assert!(exporter(&[p.clone(), p]).is_none());
}
#[test]
fn seuils_avant_arrondi_correction_et_vision() {
    assert_eq!(contraste(NOIR, BLANC), Some(21.));
    assert!(contraste(Couleur { a: 20, ..NOIR }, BLANC).is_none());
    for (usage, aaa, v) in [
        (Usage::Texte, false, 4.5),
        (Usage::Texte, true, 7.),
        (Usage::Grand, false, 3.),
        (Usage::Grand, true, 4.5),
        (Usage::Objet, false, 3.),
    ] {
        assert_eq!(usage.satisfait(v, aaa), Some(true));
        assert_eq!(usage.satisfait(v - 0.00001, aaa), Some(false));
    }
    assert_eq!(Usage::Objet.seuil(true), None);
    let (nouvelle, r) = corriger(Couleur::opaque(168, 168, 168), BLANC, 4.5).unwrap();
    assert_eq!(nouvelle, Couleur::opaque(118, 118, 118));
    assert!((4.5..7.).contains(&r));
    for v in [Vision::Protanopie, Vision::Deuteranopie, Vision::Tritanopie] {
        assert_eq!(v.simuler(BLANC), BLANC);
        assert_ne!(
            v.simuler(Couleur::opaque(255, 0, 0)),
            Couleur::opaque(255, 0, 0)
        );
    }
}
#[test]
fn gradient_et_texture() {
    for texture in [false, true] {
        let (d, o) = photo(65, 21, |x, y| {
            let v = if texture && (x + y) % 3 == 1 {
                250
            } else {
                x as u8 * 3
            };
            Couleur::opaque(v, v, v)
        });
        let v = Observation::nouvelle(&d, &o).unwrap();
        let g = v.degrade(v.zone()).unwrap();
        if texture {
            assert!(g.erreur > 24)
        } else {
            assert_eq!(g.angle, 90.);
            assert_eq!(g.erreur, 0)
        }
    }
}
fn projet() -> Projet {
    let mut p = Projet::nouveau("interface".into());
    p.regles.push(Regle {
        id: "marge".into(),
        composant: "bouton".into(),
        active: true,
        propriete: Propriete::Largeur,
        a: [10, 8],
        b: [22, 8],
        echelle: Some(1.),
        unite: Unite::Logique,
        attendu: 12.,
        tolerance: 1.,
        origine: "mesure".into(),
        reference: None,
        exceptions: vec![],
        teinte: None,
    });
    p
}
fn essai(p: &Projet, s: Systeme, k: f64, largeur: u32, couper: bool) -> Revue {
    let x = (10. * k) as u32;
    let (mut d, o) = photo(70, 36, |i, _| {
        if i >= x && i < x + largeur {
            NOIR
        } else {
            BLANC
        }
    });
    if couper {
        d.rognage = Some(rectangle([0, 0], [x + 5, 35]))
    }
    let v = Observation::nouvelle(&d, &o).unwrap();
    p.verifier(
        1,
        Some(&v),
        Contexte {
            systeme: Some(s),
            echelle: Some(k),
            ..Default::default()
        },
    )
    .unwrap()
}
#[test]
fn trois_systemes_deux_revisions_et_une_exception_en_conflit() {
    let mut p = projet();
    let mac = essai(&p, Systeme::Macos, 2., 24, false);
    assert_eq!(mac.code(), 0);
    let pc = essai(&p, Systeme::Windows, 1.5, 21, false);
    assert_eq!(pc.code(), 3);
    assert_eq!(pc.resultats[0].mesure, Some(14.));
    let linux = essai(&p, Systeme::Linux, 1., 12, true);
    assert_eq!(linux.code(), 1);
    for r in [
        mac,
        essai(&p, Systeme::Windows, 1.5, 18, false),
        essai(&p, Systeme::Linux, 1., 12, false),
    ] {
        assert_eq!(r.resultats[0].mesure, Some(12.));
        assert_eq!(r.code(), 0);
        assert!(r.resultats[0].schema(r.contexte.systeme).is_some());
    }
    p.regles[0].tolerance = 2.;
    p.revision += 1;
    let autre = essai(&p, Systeme::Windows, 1.5, 21, false);
    assert_eq!(autre.resultats[0].verdict, Verdict::Tolere);
    assert_eq!(autre.resultats[0].mesure, Some(14.));
    assert_ne!(autre.empreinte, pc.empreinte);
    assert_eq!(pc.code(), 3);
    let e = Exception {
        systeme: Some(Systeme::Windows),
        theme: None,
        etat: None,
        attendu: 14.,
        tolerance: 0.,
    };
    p.regles[0].exceptions = vec![e.clone(), e];
    assert_eq!(
        essai(&p, Systeme::Windows, 1.5, 21, false).resultats[0].motif,
        Motif::Conflit
    );
    assert_eq!(essai(&p, Systeme::Macos, 2., 24, false).code(), 0);
    p.regles[0].propriete = Propriete::Contraste {
        usage: Usage::Texte,
        aaa: false,
    };
    p.regles[0].unite = Unite::Rapport;
    assert!(!p.valide());
}
#[test]
fn aucun_succes_sur_un_bord_masque_ou_ambigu_et_sans_densite() {
    let p = projet();
    let (mut d, o) = photo(80, 40, |i, _| {
        if (10..22).contains(&i) || i == 24 {
            NOIR
        } else {
            BLANC
        }
    });
    let essai = |d: &Document, k| {
        p.verifier(
            1,
            Some(&Observation::nouvelle(d, &o).unwrap()),
            Contexte {
                systeme: Some(Systeme::Linux),
                echelle: k,
                ..Default::default()
            },
        )
        .unwrap()
        .resultats[0]
            .motif
    };
    assert_eq!(essai(&d, None), Motif::Densite);
    assert_eq!(essai(&d, Some(1.)), Motif::Ambigu);
    masquer(&mut d, rectangle([20, 1], [25, 16]));
    assert_eq!(essai(&d, Some(1.)), Motif::Masque);
}
#[test]
fn les_suggestions_ne_creent_pas_de_regle() {
    assert_eq!(frequent([16, 16, 12]), Some(16));
    assert_eq!(frequent([16, 16, 12, 12]), None);
    let (d, o) = photo(60, 40, |x, y| {
        if (4..46).contains(&x) && x % 6 < 2 && ((4..13).contains(&y) || (20..29).contains(&y)) {
            BLANC
        } else {
            NOIR
        }
    });
    let v = Observation::nouvelle(&d, &o).unwrap();
    let t = v.typographie(v.zone()).unwrap();
    assert_eq!(t.lignes.len(), 2);
    assert_eq!(t.interligne, Some(16.));
    assert_eq!(t.taille, 12.);
    assert!(v.typographie(rectangle([6, 3], [33, 20])).is_none());
}
