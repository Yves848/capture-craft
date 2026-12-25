//! Critère 125.2 : s'aligner sur un voisin resté en place, et lire ce qui en sépare.
use super::*;

#[test]
fn un_composant_s_aligne_sur_les_six_bords_d_un_voisin() {
    let (z, voisin) = (zone(300, 90, 40, 20), zone(100, 200, 120, 44));
    let x = |part| aligner(z, voisin, false, part);
    let y = |part| aligner(z, voisin, true, part);
    assert_eq!([x(0).x, x(1).x, x(2).x], [100, 140, 180]);
    assert_eq!([y(0).y, y(1).y, y(2).y], [200, 212, 224]);
    // L'autre axe et la taille ne bougent pas.
    assert_eq!(x(2), zone(180, 90, 40, 20));
    assert_eq!(y(2), zone(300, 224, 40, 20));
    // Plus grand que son repère, près du bord : la place reste dans l'image.
    assert_eq!(
        aligner(zone(0, 0, 90, 9), zone(10, 0, 20, 9), false, 1).x,
        0
    );
}

#[test]
fn les_ecarts_se_prennent_aux_voisins_en_face() {
    let z = zone(100, 100, 40, 20);
    let rangee = [zone(152, 104, 30, 10), zone(20, 90, 60, 40)];
    let dessous = zone(90, 130, 200, 5);
    // En biais : ni à côté, ni dessous.
    let biais = zone(141, 121, 5, 5);
    assert_eq!(ecarts(z, rangee), [Some(12), None]);
    assert_eq!(
        ecarts(z, rangee.into_iter().chain([dessous])),
        [Some(12), Some(10)]
    );
    assert_eq!(ecarts(z, [biais]), [None, None]);
    // Ce qui le touche est à zéro ; ce qui le recouvre n'est pas un voisin.
    assert_eq!(ecarts(z, [zone(140, 100, 5, 5)]), [Some(0), None]);
    assert_eq!(ecarts(z, [zone(110, 105, 5, 5)]), [None, None]);
}
