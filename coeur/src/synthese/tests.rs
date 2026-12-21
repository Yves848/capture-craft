use super::*;
use crate::{LigneLue, encoder_png, extraction::Page};
fn pixels(w: u32, h: u32, mut f: impl FnMut(u32, u32) -> [u8; 4]) -> Prise {
    let mut octets = vec![];
    for y in 0..h {
        for x in 0..w {
            octets.extend(f(x, y))
        }
    }
    let i = ImageRvba::new(w, h, octets).unwrap();
    Prise::png(&encoder_png(&i).unwrap()).unwrap()
}
fn prise() -> Prise {
    pixels(16, 12, |x, y| [x as u8, y as u8, 17, 255])
}
fn y(debut: u32, fin: u32) -> Bande {
    Bande {
        axe: Axe::Lignes,
        debut,
        fin,
    }
}
fn x(debut: u32, fin: u32) -> Bande {
    Bande {
        axe: Axe::Colonnes,
        debut,
        fin,
    }
}
fn retirer(bandes: Vec<Bande>) -> Plan {
    Plan {
        bandes,
        ..Default::default()
    }
}
fn exemple() -> Prise {
    let d = Document::lire(include_str!("../../../essai/capture.json")).unwrap();
    let o =
        OrigineChargee::charger(&d.origine, include_bytes!("../../../essai/capture.png")).unwrap();
    Prise::document(&d, &o).unwrap()
}
#[test]
fn trier_fusionner_et_replacer_les_pixels_sans_interpolation() {
    let p = prise();
    let plan = retirer(vec![y(8, 10), y(1, 4), x(4, 8), y(3, 5), x(0, 2)]);
    let rendu = p.rendre(&plan).unwrap();
    assert_eq!((rendu.largeur(), rendu.hauteur()), (10, 6));
    for (j, sy) in [0, 5, 6, 7, 10, 11].into_iter().enumerate() {
        for (i, sx) in [2, 3, 8, 9, 10, 11, 12, 13, 14, 15].into_iter().enumerate() {
            assert_eq!(rendu.pixel(i as u32, j as u32), [sx, sy, 17, 255])
        }
    }
}
#[test]
fn conserver_en_ordre_et_proteger_un_entete_et_une_colonne() {
    let p = prise();
    let plan = Plan {
        garder: true,
        bandes: vec![y(8, 11), y(2, 5), x(9, 13)],
        protections: vec![x(2, 4), y(0, 1)],
        ..Default::default()
    };
    let b = p.bilan(&plan).unwrap();
    assert_eq!((b.largeur, b.hauteur), (6, 7));
    assert_eq!(
        b.coupes,
        vec![y(1, 2), y(5, 8), y(11, 12), x(0, 2), x(4, 9), x(13, 16)]
    );
    assert_eq!(p.rendre(&plan).unwrap().pixel(2, 4), [9, 8, 17, 255]);
}
#[test]
fn refuser_coupes_vides_hors_cadre_ou_totales() {
    let p = prise();
    for b in [x(12, 12), x(0, 16), y(3, 15), y(0, 12), y(8, 4)] {
        assert_eq!(p.rendre(&retirer(vec![b])), Err(Refus::Vide))
    }
    assert_eq!(
        p.exporter(Projet::nouveau(&p, "a".into()).etat.extrait()),
        Err(Refus::Vide)
    )
}
#[test]
fn tous_les_styles_suppriment_aussi_les_couleurs_transparentes() {
    let p = pixels(160, 94, |x, y| {
        if y == 5 || x == 31 {
            [213, 1, 7, 255]
        } else {
            [129, 88, 0, 0]
        }
    });
    for raccord in [
        Raccord::Invisible,
        Raccord::Droit,
        Raccord::Ondule,
        Raccord::Dechire,
        Raccord::Pointille,
        Raccord::Legende,
    ] {
        let plan = Plan {
            raccord,
            ..retirer(vec![y(5, 6), x(31, 32)])
        };
        let i = p.rendre(&plan).unwrap();
        assert_eq!(i.pixel(0, 0), [0; 4]);
        assert!(!i.octets().as_chunks::<4>().0.contains(&[213, 1, 7, 255]));
        assert_eq!(i.largeur(), 159 + raccord.epaisseur());
        assert_eq!(i.hauteur(), 93 + raccord.epaisseur());
    }
}
#[test]
fn preuve_impose_les_raccords_meme_aux_extremites() {
    let p = prise();
    let plan = Plan {
        mode: Mode::Preuve,
        ..retirer(vec![y(0, 2), y(10, 12)])
    };
    assert_eq!(plan.style(), Raccord::Legende);
    let i = p.rendre(&plan).unwrap();
    assert_eq!(i.hauteur(), 56);
    assert_eq!(i.pixel(2, 24), [2, 2, 17, 255]);
    assert_ne!(i.pixel(0, 1), i.pixel(0, 0));
    assert_ne!(i.pixel(0, 33), i.pixel(0, 32));
}
#[test]
fn bloquer_loupe_puis_retablir_sa_source_ou_la_retirer_et_preserver_les_masques() {
    let p = exemple();
    let mut plan = retirer(vec![y(225, 237), x(581, 590)]);
    let b = p.bilan(&plan).unwrap();
    assert!(b.loupes && b.annotations > 0 && b.masques > 0);
    assert_eq!(p.rendre(&plan), Err(Refus::Loupe));
    plan.sans_loupes = true;
    let i = p.rendre(&plan).unwrap();
    assert_eq!(i.pixel(548, 156), [0, 0, 0, 255]);
    assert_eq!(i.pixel(591, 156), [0, 0, 0, 255]);
    plan.sans_loupes = false;
    p.conserver_cibles(&mut plan).unwrap();
    assert_eq!(p.bilan(&plan).unwrap().coupes, [y(225, 226)]);
    let restauree = p.rendre(&plan).unwrap();
    assert_eq!(restauree.pixel(1040, 140), p.source.image.pixel(1040, 140));
    assert_eq!(restauree.pixel(840, 429), p.source.image.pixel(840, 430));
}
#[test]
fn reouvrir_les_variantes_et_annuler_apres_relecture() {
    let p = exemple();
    let mut s = Projet::lire(include_bytes!("../../../essai/extraits.json"), &p).unwrap();
    assert_eq!(s.etat.extraits.len(), 2);
    let avant = s.etat.clone();
    s.annuler();
    assert_eq!(s.etat.extraits.len(), 1);
    let json = serde_json::to_vec(&s).unwrap();
    assert!(matches!(Projet::lire(&json, &prise()), Err(Refus::Source)));
    let mut relu = Projet::lire(&json, &p).unwrap();
    relu.retablir();
    assert_eq!(relu.etat, avant);
    relu.etat.extraits[0].nom = "preuve".into();
    assert_eq!(relu.verifier(&p), Err(Refus::Format));
}
#[test]
fn une_validation_de_modele_ne_survit_pas_a_une_modification() {
    let p = prise();
    let mut s = Projet::nouveau(&p, "a".into());
    s.etat.ajouter("b".into(), retirer(vec![x(2, 6)]), true);
    assert_eq!(p.exporter(s.etat.extrait()), Err(Refus::Revoir));
    s.etat.courant().revoir = false;
    let avant = s.etat.clone();
    s.etat.courant().plan.bandes[0].fin = 8;
    s.memoriser(avant);
    assert!(s.etat.extrait().revoir);
    s.annuler();
    assert!(!s.etat.extrait().revoir);
}
#[test]
fn retrouver_une_coupe_decalee_et_refuser_deux_correspondances() {
    let image = |d, repete| {
        pixels(30, 120, |_, y| {
            [
                if repete {
                    (y % 48) as u8
                } else {
                    y.saturating_sub(d) as u8
                },
                0,
                50,
                255,
            ]
        })
    };
    let p = image(0, false);
    let m = Modele::creer(&p, &retirer(vec![y(20, 34)])).unwrap();
    assert_eq!(
        m.appliquer(&image(7, false)).unwrap().bandes,
        vec![y(27, 41)]
    );
    assert_eq!(m.appliquer(&image(0, true)), Err(Refus::Reperes));
    assert_eq!(m.appliquer(&prise()), Err(Refus::Reperes));
}
#[test]
fn suggerer_marges_blancs_et_blocs_sans_rien_appliquer() {
    let p = pixels(80, 110, |x, y| {
        if (25..55).contains(&y) {
            [x as u8, (y % 10) as u8, 33, 255]
        } else {
            [255; 4]
        }
    });
    let a = Analyse::lire(&p.source, None);
    assert!(a.propositions.iter().any(|s| s.nature == Nature::Marge));
    assert!(
        a.propositions
            .iter()
            .any(|s| s.nature == Nature::Repetition && s.bande == y(35, 55))
    );
    assert_eq!(a.ajuster(Axe::Lignes, 26, 4), 25);
    assert_eq!(a.ajuster(Axe::Lignes, 26, 0), 26);
}
#[test]
fn contexte_regroupe_alertes_et_preserve_les_reperes_du_tableau() {
    let p = pixels(120, 180, |_, _| [255; 4]);
    let lignes = [
        "Ref", "INFO", "WARN", "Erreur", "a", "b", "c", "ERROR", "Total",
    ];
    let page = Page::lire(
        &p.source,
        lignes
            .iter()
            .enumerate()
            .map(|(i, m)| LigneLue {
                texte: m.to_string(),
                cadre: [4., (4 + i * 20) as f32, 32., 12.],
                mots: vec![],
            })
            .collect(),
    );
    let v = journal(&page, 1);
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].bande, y(20, 100));
    assert_eq!(v[1].bande, y(120, 180));
    assert_eq!(journal(&page, 2).len(), 1);
    let rep = tableau(&page);
    assert_eq!(
        rep.iter().map(|s| s.nature).collect::<Vec<_>>(),
        [Nature::Entete, Nature::Total, Nature::Reference]
    );
    assert_eq!(
        Analyse::lire(&p.source, Some(&page)).ajuster(Axe::Lignes, 30, 7),
        24
    );
}
