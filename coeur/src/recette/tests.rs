use super::*;
const BOUTON: RectPx = RectPx {
    x: 50,
    y: 80,
    largeur: 96,
    hauteur: 36,
};
fn scene(global: u32, local: u32, texte: u8) -> ImageRvba {
    let mut data = vec![255; 200 * 180 * 4];
    let mut cadre = |x: usize, y: usize, w: usize, h: usize, c: u8| {
        for j in y + global as usize..y + h + global as usize {
            for i in x..x + w {
                data[(j * 200 + i) * 4..][..3].fill(c)
            }
        }
    };
    cadre(10, 12, 23, 11, 45);
    cadre(166, 32, 14, 9, 151);
    cadre(50, 80 + local as usize, 96, 36, 33);
    cadre(70, 95 + local as usize, 30, 5, texte);
    ImageRvba::new(200, 180, data).unwrap()
}
fn plan(regle: Regle) -> Plan {
    Plan {
        zones: vec![Zone {
            cadre: BOUTON,
            regle,
            tolerance: 2,
        }],
        calage: Calage::Reperes([[10, 12], [166, 32]]),
        ..Default::default()
    }
}
#[test]
fn trente_six_pixels_apparents_dont_douze_locaux() {
    for mode in [
        Calage::Automatique,
        plan(Regle::Geometrie).calage,
        Calage::Manuel([0, 24]),
    ] {
        let r = verifier(
            &scene(0, 0, 180),
            &scene(24, 12, 180),
            &Plan {
                calage: mode,
                ..plan(Regle::Geometrie)
            },
        )
        .unwrap();
        assert_eq!(r.bilan.translation, [0, 24]);
        assert_eq!(r.bilan.mesures[0].observe.unwrap().y, 92);
        assert_eq!(r.bilan.etat, Etat::Ecart);
    }
}
#[test]
fn le_contenu_variable_et_les_bornes_inclusives() {
    for (regle, y, texte, attendu) in [
        (Regle::Dynamique, 0, 190, Etat::Tolere),
        (Regle::Mobile, 2, 180, Etat::Tolere),
        (Regle::Mobile, 2, 183, Etat::Ecart),
        (Regle::Mobile, 3, 180, Etat::Ecart),
        (Regle::Geometrie, 0, 190, Etat::Conforme),
        (Regle::Couleur, 0, 182, Etat::Tolere),
        (Regle::Couleur, 0, 183, Etat::Ecart),
        (Regle::Stricte, 0, 181, Etat::Ecart),
    ] {
        let mut p = plan(regle);
        p.calage = Calage::Manuel([0, 0]);
        let r = verifier(&scene(0, 0, 180), &scene(0, y, texte), &p).unwrap();
        assert_eq!(r.bilan.etat, attendu, "{regle:?} {y} {texte}");
    }
}
#[test]
fn jamais_de_calage_sur_le_bouton_ou_un_motif_perdu() {
    let a = scene(0, 0, 180);
    let mut p = plan(Regle::Mobile);
    p.calage = Calage::Reperes([[50, 80], [166, 32]]);
    assert!(matches!(verifier(&a, &a, &p), Err(Motif::Reperes)));
    let b = ImageRvba::new(200, 180, vec![255; 200 * 180 * 4]).unwrap();
    assert!(matches!(
        verifier(&a, &b, &plan(Regle::Mobile)),
        Err(Motif::Reperes)
    ));
    assert!(matches!(
        verifier(&b, &b, &Plan::default()),
        Err(Motif::Reperes)
    ));
}
#[test]
fn les_deux_preuves_et_le_trace_ne_contiennent_pas_le_secret() {
    let a = scene(0, 0, 180);
    let b = scene(0, 0, 210);
    let mut p = plan(Regle::Confidentielle);
    p.calage = Calage::Manuel([0, 0]);
    let r = verifier(&a, &b, &p).unwrap();
    for i in [&r.reference, &r.observation, &annoter(&r)] {
        assert_eq!(i.pixel(70, 95), APLAT);
        assert_eq!(contours(i, 4).pixel(70, 95), [0; 4])
    }
    assert_eq!(r.bilan.etat, Etat::Conforme);
    p.zones.push(plan(Regle::Stricte).zones[0]);
    assert!(matches!(verifier(&a, &b, &p), Err(Motif::Conflit)));
}
#[test]
fn echelle_double_et_controle_strict_incompatible() {
    let a = scene(0, 0, 180);
    let mut data = vec![];
    for y in 0..360 {
        for x in 0..400 {
            data.extend(a.pixel(x / 2, y / 2))
        }
    }
    let b = ImageRvba::new(400, 360, data).unwrap();
    for (z, e) in [
        (Regle::Geometrie, Etat::Conforme),
        (Regle::Stricte, Etat::NonVerifie),
    ] {
        let r = verifier(
            &a,
            &b,
            &Plan {
                echelles: [1., 2.],
                ..plan(z)
            },
        )
        .unwrap();
        assert_eq!(r.bilan.etat, e)
    }
}
#[test]
fn pas_de_verdict_sur_un_cadre_coupe_ou_masque() {
    let a = scene(0, 0, 180);
    let mut p = plan(Regle::Geometrie);
    p.calage = Calage::Manuel([0, 76]);
    assert!(matches!(verifier(&a, &a, &p), Err(Motif::HorsCadre)));
    p.calage = Calage::Manuel([0, 0]);
    let b = ImageRvba::new(200, 180, vec![255; 200 * 180 * 4]).unwrap();
    let r = verifier(&a, &b, &p).unwrap();
    assert_eq!(r.bilan.etat, Etat::NonVerifie);
    assert_eq!(r.bilan.mesures[0].motif, Some(Motif::Ambigu));
}
#[test]
fn ignorer_laisse_les_pixels_visibles_sans_les_compter() {
    let a = scene(0, 0, 180);
    let b = scene(0, 0, 210);
    let mut p = plan(Regle::Ignoree);
    p.calage = Calage::Manuel([0, 0]);
    let r = verifier(&a, &b, &p).unwrap();
    assert_eq!(r.bilan.etat, Etat::Conforme);
    assert_eq!(r.observation.pixel(70, 95), b.pixel(70, 95));
    p.zones.clear();
    let r = verifier(&a, &b, &p).unwrap();
    assert_eq!(r.bilan.etat, Etat::Ecart);
    assert_eq!(r.bilan.mesures.iter().map(|m| m.pixels).sum::<u64>(), 150);
}
