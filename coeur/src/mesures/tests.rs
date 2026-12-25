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
        assert!(r.resultats[0].schema(r.contexte.systeme, false).is_some());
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
    // Des signes tous de la même hauteur : capitales ou minuscules, rien ne le dit.
    assert_eq!((t.tailles.len(), t.taille()), (2, None));
    assert!(v.typographie(rectangle([6, 3], [33, 20])).is_none());
}
/// De vrais textes, dessinés ligne par ligne par la police embarquée. Rend la capture et la
/// première rangée sous chaque ligne, lue sur un « H » posé à la même place.
fn ecrit(
    lignes: &[&str],
    graisse: crate::Graisse,
    corps: f32,
    interligne: f32,
) -> (Document, OrigineChargee, Vec<f32>) {
    // Un corps multiple de huit s'écrit en clair sur fond sombre.
    let sombre = corps % 8. == 0.;
    use tiny_skia::{FillRule, Paint, Pixmap, Transform};
    let marge = corps.round();
    let mises: Vec<_> = lignes
        .iter()
        .map(|l| crate::texte::mettre_en_page(l, graisse).unwrap())
        .collect();
    let large = mises
        .iter()
        .map(|m| m.dimensions(corps).0)
        .fold(0., f32::max);
    let (w, h) = (
        (large + 2. * marge) as u32,
        (interligne * lignes.len() as f32 + 2. * marge) as u32,
    );
    let mut toile = Pixmap::new(w, h).unwrap();
    let mut bases = vec![];
    for (i, m) in mises.iter().enumerate() {
        let coin = Point::new(marge, marge + i as f32 * interligne);
        let encre = m.chemin(coin, corps).unwrap().unwrap();
        toile.fill_path(
            &encre,
            &Paint::default(),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
        let h = crate::texte::mettre_en_page("H", graisse).unwrap();
        bases.push(h.chemin(coin, corps).unwrap().unwrap().bounds().bottom());
    }
    let (d, o) = photo(w, h, |x, y| {
        let encre = toile.pixel(x, y).unwrap().alpha();
        let c = if sombre {
            20 + (f32::from(encre) * 0.85) as u8
        } else {
            255 - encre
        };
        Couleur::opaque(c, c, c)
    });
    (d, o, bases)
}
/// #139 : ni un accent, ni un jambage, ni une seconde ligne ne changent ce qui est lu.
#[test]
fn la_typographie_ne_depend_ni_des_accents_ni_des_jambages() {
    use crate::Graisse::{Grasse, Normale};
    let textes: [&[&str]; 14] = [
        &["Billet"],
        &["Réglages"],
        &["Élément"],
        &["École générale"],
        &["Copier le lien"],
        &["Glisse, puis dépose."],
        &["Le menu", "principal"],
        &["État élevé", "École générale"],
        &["Une seule ligne", "sans rien de plus"],
        &["Le menu du haut", "État élevé"],
        &["Élégant jambage", "Âge moyen", "dernier"],
        &["PARTAGER"],
        &["ÉTÉ PASSÉ"],
        &["annexe annexe"],
    ];
    let mut faux = vec![];
    for graisse in [Normale, Grasse] {
        // 12, 16 et 20 unités à 1×, 1,5× et 2×.
        for corps in [12f32, 16., 18., 20., 24., 30., 32., 40.] {
            for lignes in textes {
                let interligne = (corps * 1.5).round();
                let (d, o, bases) = ecrit(lignes, graisse, corps, interligne);
                let v = Observation::nouvelle(&d, &o).unwrap();
                let Some(t) = v.typographie(v.zone()) else {
                    faux.push(format!("{lignes:?} {graisse:?} {corps} : rien"));
                    continue;
                };
                let ecart = t
                    .tailles
                    .iter()
                    .map(|t| (t - f64::from(corps)).abs())
                    .fold(f64::MAX, f64::min);
                // Une rangée de plus sur une lettre vaut deux pixels de corps.
                let admis = (f64::from(corps) * 0.12).max(2.5);
                let suivante = (lignes.len() > 1).then_some(f64::from(interligne));
                if ecart > admis
                    || (f64::from(t.base) - f64::from(bases[0])).abs() > 1.
                    || t.interligne.is_some() != suivante.is_some()
                    || t.interligne
                        .zip(suivante)
                        .is_some_and(|(a, b)| (a - b).abs() > 1.)
                    || t.grasse.is_some_and(|g| g != (graisse == Grasse))
                {
                    faux.push(format!(
                        "{lignes:?} {graisse:?} {corps} : tailles {:.1?}, interligne {:?} pour {suivante:?}, base {} pour {:.1}, grasse {:?}",
                        t.tailles, t.interligne, t.base, bases[0], t.grasse
                    ));
                }
            }
        }
    }
    assert!(faux.is_empty(), "{} faux\n{}", faux.len(), faux.join("\n"));
}
#[test]
fn une_typographie_ambigue_ne_se_tranche_pas() {
    use crate::Graisse::Normale;
    let lire = |lignes: &[&str], corps, interligne| {
        let (d, o, _) = ecrit(lignes, Normale, corps, interligne);
        let v = Observation::nouvelle(&d, &o).unwrap();
        v.typographie(v.zone()).unwrap()
    };
    // Rien ne distingue des capitales de minuscules sans hampe ni jambage.
    for texte in ["PARTAGER", "annexe annexe"] {
        let t = lire(&[texte], 16., 24.);
        assert_eq!((t.tailles.len(), t.taille()), (2, None), "{texte}");
    }
    assert!(lire(&["groupe"], 16., 24.).taille().is_some());
    // Un paragraphe sauté n'est pas un interligne.
    let (d, o) = photo(60, 80, |x, y| {
        let rangee = [4, 20, 52].iter().any(|h| (*h..h + 9).contains(&y));
        if (4..46).contains(&x) && x % 6 < 2 && rangee {
            BLANC
        } else {
            NOIR
        }
    });
    let v = Observation::nouvelle(&d, &o).unwrap();
    let t = v.typographie(v.zone()).unwrap();
    assert_eq!((t.lignes.len(), t.interligne), (3, None));
    // Un titre et sa légende n'ont pas le même corps.
    let (d, o) = photo(80, 60, |x, y| {
        let titre = (4..24).contains(&y) && x % 12 < 4;
        let legende = (34..42).contains(&y) && x % 6 < 2;
        if (4..70).contains(&x) && (titre || legende) {
            BLANC
        } else {
            NOIR
        }
    });
    let v = Observation::nouvelle(&d, &o).unwrap();
    let t = v.typographie(v.zone()).unwrap();
    assert_eq!((t.lignes.len(), t.tailles.len(), t.grasse), (2, 0, None));
}
/// Le coin d'un bouton arrondi est lissé : le fond est la couleur du contour, pas du coin.
#[test]
fn le_coin_lisse_d_un_bouton_ne_change_pas_la_graisse() {
    let (d, o, _) = ecrit(&["Partager"], crate::Graisse::Normale, 16., 24.);
    let v = Observation::nouvelle(&d, &o).unwrap();
    let nette = v.typographie(v.zone()).unwrap();
    assert_eq!(nette.grasse, Some(false));
    let (d, o) = photo(v.zone().largeur, v.zone().hauteur, |x, y| match [x, y] {
        [0, 0] => Couleur::opaque(50, 50, 50),
        p => v.pixel(p).unwrap(),
    });
    let v = Observation::nouvelle(&d, &o).unwrap();
    let lissee = v.typographie(v.zone()).unwrap();
    assert_eq!(
        (lissee.grasse, lissee.tailles),
        (nette.grasse, nette.tailles)
    );
}
/// #141 : le schéma dit pourquoi rien n'a été mesuré, jamais un nom du code.
#[test]
fn un_controle_incomplet_dit_sa_raison() {
    let motifs = [
        Motif::Conforme,
        Motif::DansTolerance,
        Motif::HorsTolerance,
        Motif::Source,
        Motif::Contexte,
        Motif::Densite,
        Motif::Masque,
        Motif::HorsChamp,
        Motif::Ambigu,
        Motif::Absent,
        Motif::Conflit,
        Motif::Indetermine,
    ];
    let mut textes = std::collections::BTreeSet::new();
    for (m, en) in motifs.into_iter().flat_map(|m| [(m, false), (m, true)]) {
        let texte = m.incomplet(en);
        let nom = format!("{m:?}");
        assert!(!texte.contains(&nom), "{texte}");
        // Le schéma fait 700 px de large, et le texte part à 24 px.
        let mise = crate::texte::mettre_en_page(&texte, crate::Graisse::Normale).unwrap();
        assert!(mise.dimensions(19.).0 < 652., "{texte} déborde");
        textes.insert(texte);
    }
    // Les verdicts mesurés n'arrivent pas ici : ils gardent la phrase nue.
    assert_eq!(textes.len(), 2 * 10, "{textes:#?}");
}
