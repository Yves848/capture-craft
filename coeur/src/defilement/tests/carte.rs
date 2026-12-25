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

/// Critère 131.5 : le plus grand rectangle sans trou se garde seul, bandes comprises, et
/// l'enveloppe entière revient telle quelle.
#[test]
fn une_prise_trouee_se_termine_sur_sa_plus_grande_portion_complete() {
    let bandes = Bandes {
        gauche: 1,
        haut: 1,
        bas: 0,
    };
    let vue = |x, y| extrait(x, y, 40, 40, true);
    let mut p = Planche::commencer(&vue(0, 0), bandes, BUDGET).unwrap();
    assert_eq!(p.portion_complete(), None);
    // Un tour incomplet : en bas à gauche, il manque 30 × 60.
    for (x, y) in [(30, 0), (60, 0), (60, 30), (60, 60), (30, 60)] {
        p.ajouter(&vue(x, y)).unwrap();
    }
    assert_eq!(p.dimensions(true), [101, 101]);
    // 100 × 40 en haut, 40 × 100 à droite, 70 × 40 en bas : le premier trouvé l'emporte.
    let v = p.portion_complete().unwrap();
    assert_eq!((v.x, v.y, v.largeur, v.hauteur), (0, 0, 100, 40));
    let version = p.version();
    assert!(p.limiter(true) && !p.limiter(true));
    assert!(p.complete() && p.limitee() && p.trous().is_empty());
    assert_ne!(p.version(), version);
    assert_eq!(p.rendu(true).unwrap(), extrait(0, 0, 100, 40, true));
    assert_eq!(p.rendu(false).unwrap(), extrait(0, 0, 100, 40, false));
    assert!(p.limiter(false) && !p.limiter(false));
    assert_eq!(p.rendu(true), Err(Incident::Trou));
    // Une bande de plus en bas : la portion ne commence plus à l'origine.
    for (x, y) in [(60, 90), (60, 120), (60, 150)] {
        p.ajouter(&vue(x, y)).unwrap();
    }
    assert!(p.limiter(true));
    assert_eq!(p.rendu(true).unwrap(), extrait(60, 0, 40, 190, true));
    // Une prise de plus rouvre l'assemblage.
    p.ajouter(&vue(60, 180)).unwrap();
    assert!(!p.limitee() && !p.complete());
}

/// Critère 133.1 : l'aperçu d'une prise très haute garde de quoi la reconnaître en largeur.
#[test]
fn l_apercu_de_la_carte_garde_sa_largeur() {
    let vue = |y| extrait(0, y, 200, 120, false);
    let mut p = Planche::commencer(&vue(0), Bandes::default(), BUDGET).unwrap();
    let a = p.apercu_de_la_carte(true);
    assert_eq!((a.largeur(), a.hauteur()), (200, 120));
    for i in 1..40 {
        p.ajouter(&vue(i * 60)).unwrap();
    }
    assert_eq!(p.dimensions(true), [200, 2460]);
    assert!(p.apercu(480, true).largeur() < 40);
    assert_eq!(p.apercu_de_la_carte(true).largeur(), 200);
}
