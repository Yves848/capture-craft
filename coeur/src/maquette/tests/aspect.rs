//! Critère 125.3 : le fond d'un bouton change de couleur, et lui seul. La preuve : le même
//! bouton, dessiné d'emblée dans cette couleur.
use super::composants::{BLANC, ENCRE, GRIS, PAGE, Page, Teinte, fois};
use super::dessin::distance;
use super::*;

const ORANGE: Teinte = [241, 178, 58];
const BLEU: Teinte = [37, 99, 235];
const VERT: Teinte = [31, 111, 74];
const BOUTON: RectPx = zone(24, 20, 160, 40);

/// Un dessin de bouton, dont le fond est donné.
type Dessin = fn(&mut Page, Teinte);
fn arrondi(p: &mut Page, fond: Teinte) {
    p.plaque(BOUTON, 8., fond);
    p.texte("Modifier", 68., 30., 17., ENCRE);
}
fn carre(p: &mut Page, fond: Teinte) {
    p.plaque(BOUTON, 0., fond);
    p.texte("Modifier", 68., 30., 17., BLANC);
}
fn borde(p: &mut Page, fond: Teinte) {
    p.bouton(BOUTON, 8., (2., GRIS), fond);
    p.texte("Modifier", 68., 30., 17., ENCRE);
}
fn borde_fin_et_carre(p: &mut Page, fond: Teinte) {
    p.bouton(BOUTON, 0., (1., GRIS), fond);
    p.texte("Modifier", 68., 30., 17., ENCRE);
}
fn gelule(p: &mut Page, fond: Teinte) {
    p.plaque(BOUTON, 20., fond);
    p.texte("Modifier", 68., 30., 17., BLANC);
}
/// Une pastille blanche dont la coche laisse voir le fond du bouton.
fn a_icone(p: &mut Page, fond: Teinte) {
    p.plaque(BOUTON, 8., fond);
    p.disque(44., 40., 12., BLANC);
    p.plaque(zone(38, 38, 12, 4), 0., fond);
    p.texte("Modifier", 68., 30., 17., BLANC);
}
/// Du haut en bas, le fond s'assombrit ; repeint, il est uni.
fn en_degrade(p: &mut Page, fond: Teinte) {
    arrondi(p, fond);
    if fond != ORANGE {
        p.nuancer(BOUTON, |c, _, y| {
            let n = (y as f32 / 80. * 22.) as u8;
            if c == fond { c.map(|v| v - n) } else { c }
        });
    }
}

fn repeindre(etat: Etat, fond: bool) -> EtatPrive {
    let mut o = Operation::nouvelle(Action::Aspect, BOUTON);
    o.etat = etat;
    o.encre = Couleur::opaque(39, 112, 225);
    o.fond = fond.then(|| Couleur::opaque(ORANGE[0], ORANGE[1], ORANGE[2]));
    EtatPrive {
        operations: vec![o],
        ..Default::default()
    }
}
fn scene(k: u32, papier: Teinte, dessin: Dessin, fond: Teinte) -> Scene {
    let mut p = Page::nouvelle(210, 80, k, papier);
    dessin(&mut p, fond);
    p.scene(None)
}

#[test]
fn le_fond_uni_repeint_le_bouton_et_ni_la_page_ni_le_texte() {
    let mut ecarts = vec![];
    for (nom, papier, dessin, fond) in [
        ("arrondi", BLANC, arrondi as Dessin, [214, 226, 250]),
        ("carré", PAGE, carre, BLEU),
        ("bordé, presque la page", PAGE, borde, BLANC),
        ("bordé fin et carré", BLANC, borde_fin_et_carre, BLANC),
        ("gélule sombre", [28, 28, 32], gelule, [62, 64, 72]),
        ("à icône", PAGE, a_icone, VERT),
        ("dégradé", BLANC, en_degrade, [190, 210, 250]),
    ] {
        for k in [1, 2] {
            let s = scene(k, papier, dessin, fond);
            let voulue = scene(k, papier, dessin, ORANGE).observee().unwrap();
            let mut e = repeindre(Etat::Normal, true);
            let z = fois(BOUTON, k);
            (e.operations[0].source, e.operations[0].destination) = (z, z);
            let rendue = s.rendre(&e, false).unwrap();
            let (mut pire, mut faux) = ((0, 0, 0), 0);
            for y in 0..rendue.hauteur() {
                for x in 0..rendue.largeur() {
                    let d = distance(rendue.pixel(x, y), voulue.pixel(x, y));
                    pire = pire.max((d, x, y));
                    faux += u32::from(d > 90);
                }
            }
            // Un bord lissé se devine à peu près ; un aplat, un coin ou une lettre, non.
            if faux * 200 > z.largeur * z.hauteur || pire.0 > 260 {
                ecarts.push(format!("{nom} {k}× : {faux} pixels faux, pire {pire:?}"));
            }
        }
    }
    assert!(ecarts.is_empty(), "{}", ecarts.join("\n"));
}

/// Un état teinte ou grise le bouton : la page, dans ses coins arrondis, n'en est pas.
#[test]
fn un_etat_ne_deborde_pas_dans_les_coins() {
    for (nom, papier, dessin, fond) in [
        ("arrondi", [28, 28, 32], arrondi as Dessin, BLEU),
        ("bordé", PAGE, borde, BLANC),
        ("carré", PAGE, carre, BLEU),
    ] {
        let s = scene(1, papier, dessin, fond);
        let avant = s.observee().unwrap();
        for etat in [Etat::Actif, Etat::Desactive] {
            for repeint in [false, true] {
                let image = s.rendre(&repeindre(etat, repeint), false).unwrap();
                let z = BOUTON;
                let (droite, bas) = (z.x + z.largeur - 1, z.y + z.hauteur - 1);
                for (x, y) in [(z.x, z.y), (droite, z.y), (z.x, bas), (droite, bas)] {
                    let page = [papier[0], papier[1], papier[2], 255];
                    let coin = avant.pixel(x, y) == page;
                    assert_eq!(coin, nom != "carré");
                    assert_eq!(
                        image.pixel(x, y) == avant.pixel(x, y),
                        coin,
                        "{nom} {etat:?} {repeint}"
                    );
                }
                let milieu = (z.x + 8, z.y + z.hauteur / 2);
                assert_ne!(
                    image.pixel(milieu.0, milieu.1),
                    avant.pixel(milieu.0, milieu.1)
                );
            }
        }
    }
}
