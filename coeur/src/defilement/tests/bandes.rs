//! L'estimation des bandes fixes d'un tableau : colonne de 35 px, en-tête de 24 px, pas de
//! pied. Les cellules ont une marge vide, que les deux premières vues ont en commun.
use super::raccords::Page;
use super::*;

const COLONNE: u32 = 35;
const ENTETE: u32 = 24;
const CELLULE: [u32; 2] = [60, 26];
const TRAIT: Pixel = [214, 220, 232, 255];

/// La fenêtre de `l` × `h` pixels de contenu, défilée de `x`, `y` sous ses bandes fixes.
fn fenetre(x: u32, y: u32, [l, h]: [u32; 2], entete_colore: bool) -> ImageRvba {
    let mut contenu = Page::blanche(CELLULE[0] * 6, CELLULE[1] * 9);
    for r in 0..9 {
        for c in 0..6 {
            let (u, v) = (c * CELLULE[0], r * CELLULE[1]);
            contenu.mot(u + 8, v + 10, 40 + r * 6 + c, 5);
            contenu.plein([u + CELLULE[0] - 1, v, 1, CELLULE[1]], TRAIT);
        }
        contenu.plein([0, (r + 1) * CELLULE[1] - 1, 360, 1], TRAIT);
    }
    let mut colonne = Page::blanche(COLONNE, CELLULE[1] * 9);
    colonne.plein([0, 0, COLONNE, CELLULE[1] * 9], [238, 242, 250, 255]);
    for r in 0..9 {
        colonne.mot(6, r * CELLULE[1] + 10, 200 + r, 4);
    }
    let mut mois = Page::blanche(CELLULE[0] * 6, ENTETE);
    if entete_colore {
        mois.plein([0, 0, 360, ENTETE], [190, 200, 220, 255]);
    }
    for c in 0..6 {
        mois.mot(c * CELLULE[0] + 8, 9, 300 + c, 6);
    }
    let mut p = Page::blanche(COLONNE + l, ENTETE + h);
    let mut poser = |image: ImageRvba, x: u32, y: u32| {
        for v in 0..image.hauteur() {
            for u in 0..image.largeur() {
                p.plein([x + u, y + v, 1, 1], image.pixel(u, v));
            }
        }
    };
    poser(contenu.vue(x, y, l, h), COLONNE, ENTETE);
    poser(colonne.vue(0, y, COLONNE, h), 0, ENTETE);
    poser(mois.vue(x, 0, l, ENTETE), COLONNE, 0);
    p.image()
}

/// Critère 130.2 : un déplacement ne dit que ce qu'il laisse immobile. Une colonne figée
/// défile avec les lignes, un en-tête avec les colonnes.
#[test]
fn les_bandes_s_estiment_au_pixel_malgre_les_marges_des_cellules() {
    let taille = [180, 104];
    let depart = fenetre(0, 0, taille, true);
    let bandes = |gauche, haut| Bandes {
        gauche,
        haut,
        bas: 0,
    };
    for (x, attendu) in [(60, COLONNE), (90, COLONNE), (120, COLONNE)] {
        let e = Bandes::estimer(&depart, &fenetre(x, 0, taille, true)).unwrap();
        assert!(e.horizontal);
        assert_eq!(e.bandes, bandes(attendu, 0), "à droite de {x}");
    }
    for y in [26, 40, 52, 65] {
        let e = Bandes::estimer(&depart, &fenetre(0, y, taille, true)).unwrap();
        assert!(!e.horizontal);
        assert_eq!(e.bandes, bandes(0, ENTETE), "en bas de {y}");
        // En remontant, la même réponse.
        let e = Bandes::estimer(&fenetre(0, y, taille, true), &depart).unwrap();
        assert_eq!(e.bandes, bandes(0, ENTETE), "en haut de {y}");
    }
    // Un en-tête sur le fond du tableau : ses lettres au moins, jamais les cellules.
    let depart = fenetre(0, 0, taille, false);
    let e = Bandes::estimer(&depart, &fenetre(0, 40, taille, false)).unwrap();
    assert!((16..=ENTETE).contains(&e.bandes.haut), "{e:?}");
}

/// Sans bande fixe, il n'y en a pas ; sans déplacement reconnu, on ne propose rien.
#[test]
fn une_page_sans_bande_fixe_n_en_recoit_pas() {
    let page = {
        let mut p = Page::blanche(200, 300);
        for r in 0..18 {
            p.mot(30, 20 + r * 15, 70 + r, 12);
        }
        p
    };
    let vue = |y| page.vue(0, y, 200, 120);
    let e = Bandes::estimer(&vue(0), &vue(50)).unwrap();
    assert_eq!(e.bandes, Bandes::default());
    assert_eq!(Bandes::estimer(&vue(0), &vue(0)), None);
    assert_eq!(
        Bandes::estimer(&vue(0), &Page::blanche(200, 120).image()),
        None
    );
}

/// Critère 130.2, la suite : les limites trouvées laissent assembler tout le tableau.
#[test]
fn le_tableau_s_assemble_avec_les_bandes_estimees() {
    let taille = [180, 104];
    let vues: Vec<ImageRvba> = [
        (0, 0),
        (90, 0),
        (180, 0),
        (180, 60),
        (90, 60),
        (0, 60),
        (0, 130),
        (90, 130),
        (180, 130),
    ]
    .into_iter()
    .map(|(x, y)| fenetre(x, y, taille, true))
    .collect();
    let gauche = Bandes::estimer(&vues[0], &vues[1]).unwrap().bandes.gauche;
    let haut = Bandes::estimer(&vues[0], &vues[5]).unwrap().bandes.haut;
    let bandes = Bandes {
        gauche,
        haut,
        bas: 0,
    };
    let mut p = Planche::commencer(&vues[0], bandes, BUDGET).unwrap();
    for v in &vues[1..] {
        p.ajouter(v).unwrap();
    }
    assert_eq!(p.rendu(true).unwrap(), fenetre(0, 0, [360, 234], true));
}
