//! La carte d'un tableau parcouru en serpent, vue après vue.
use super::*;

/// Critère 130.4 : ce qui est acquis, ce qui manque, et de quel côté.
#[test]
fn la_carte_dit_ce_qui_manque_et_de_quel_cote() {
    let vue = |x, y| extrait(x, y, 40, 40, false);
    let mut p = Planche::commencer(&vue(0, 0), Bandes::default(), BUDGET).unwrap();
    assert_eq!((p.trous(), p.direction()), (vec![], None));
    p.ajouter(&vue(30, 0)).unwrap();
    assert_eq!(p.trous(), vec![]);
    p.ajouter(&vue(30, 30)).unwrap();
    // Il manque le coin en bas à gauche, sur la même bande que la dernière vue.
    let coin = Vue {
        x: 0,
        y: 40,
        largeur: 30,
        hauteur: 30,
    };
    assert_eq!(p.trous(), vec![coin]);
    assert_eq!(p.direction(), Some((-1, 0)));
    // Revenir en arrière n'ajoute rien, et change le chemin : il faut aussi descendre.
    assert_eq!(p.ajouter(&vue(30, 0)), Ok(Raccord::Retour));
    assert_eq!(p.acquises().len(), 3);
    assert_eq!(p.direction(), Some((-1, 1)));
    p.ajouter(&vue(0, 0)).unwrap();
    assert_eq!(p.direction(), Some((0, 1)));
    p.ajouter(&vue(0, 30)).unwrap();
    assert!(p.complete());
    assert_eq!((p.trous(), p.direction()), (vec![], None));
    assert_eq!(p.acquises().len(), 4);
}

/// Critère 131.2 : l'endroit d'un conflit se montre dans le rendu, avec ou sans bandes.
#[test]
fn une_zone_d_une_vue_se_place_dans_le_rendu() {
    let bandes = Bandes {
        gauche: 1,
        haut: 1,
        bas: 0,
    };
    let vue = |x, y| extrait(x, y, 40, 40, true);
    let mut p = Planche::commencer(&vue(0, 0), bandes, BUDGET).unwrap();
    p.ajouter(&vue(20, 0)).unwrap();
    let v = p.derniere();
    let zone = |x, y| RectPx {
        x,
        y,
        largeur: 10,
        hauteur: 6,
    };
    // Dans le contenu : décalé avec la vue. Le rendu y montre les mêmes pixels.
    let [x, y, l, h] = p.place(v, zone(12, 9), true);
    assert_eq!([x, y, l, h], [32, 9, 10, 6]);
    let r = RectPx {
        x: x as u32,
        y: y as u32,
        largeur: l as u32,
        hauteur: h as u32,
    };
    assert_eq!(
        p.region(r, true).unwrap(),
        decouper(&vue(20, 0), Some(zone(12, 9))).unwrap()
    );
    // Sans les bandes, tout se rapproche de l'origine ; dans la colonne, rien ne défile.
    assert_eq!(p.place(v, zone(12, 9), false), [31, 8, 10, 6]);
    assert_eq!(p.place(v, zone(0, 9), true)[0], 0);
}
