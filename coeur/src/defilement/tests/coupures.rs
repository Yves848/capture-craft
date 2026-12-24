//! Une coupure prévient quand elle tranche du contenu, en bas comme à droite. Les traits d'un
//! tableau traversent toujours une page : ils ne comptent pas.
use super::raccords::Page;
use super::*;

const CELLULE: [u32; 2] = [90, 28];
const TRAIT: Pixel = [214, 220, 232, 255];

/// Six colonnes de six lignes, un mot de 40 px dans chaque cellule, à 8 px de ses traits.
fn tableau() -> Page {
    let [l, h] = CELLULE;
    let mut p = Page::blanche(l * 6, h * 6);
    for r in 0..6 {
        for c in 0..6 {
            p.mot(c * l + 8, r * h + 10, 20 + r * 6 + c, 7);
        }
        p.plein([0, (r + 1) * h - 1, l * 6, 1], TRAIT);
    }
    for c in 0..6 {
        p.plein([(c + 1) * l - 1, 0, 1, h * 6], TRAIT);
    }
    p
}

fn tranches(d: &Decoupe, page: &Page) -> Vec<[bool; 2]> {
    let image = page.image();
    (0..d.nombre())
        .map(|i| {
            d.tranche(i, |z| {
                decouper(&image, Some(z)).map_err(|_| Incident::Dimensions)
            })
            .unwrap()
        })
        .collect()
}

/// Critère 135.2 : la colonne « Mars » tranchée au milieu de ses chiffres.
#[test]
fn une_coupure_a_travers_un_mot_se_signale_des_deux_cotes() {
    let page = tableau();
    let [l, h] = [page.image().largeur(), page.image().hauteur()];
    // En largeur, dans les mots de la troisième colonne.
    let d = Decoupe::nouvelle([l, h], [205, h], 0, 0).unwrap();
    assert_eq!(tranches(&d, &page)[0], [false, true]);
    // En hauteur, dans ceux de la troisième ligne.
    let d = Decoupe::nouvelle([l, h], [l, 70], 0, 0).unwrap();
    assert_eq!(tranches(&d, &page)[0], [true, false]);
    // La dernière page n'est suivie de rien.
    assert_eq!(*tranches(&d, &page).last().unwrap(), [false, false]);
}

#[test]
fn des_traits_ou_un_blanc_ne_declenchent_rien() {
    let page = tableau();
    let [l, h] = [page.image().largeur(), page.image().hauteur()];
    // Au milieu d'une marge de cellule : seuls des traits verticaux ou horizontaux passent.
    for taille in [
        [l, CELLULE[1] * 2 + 4],
        [l, CELLULE[1] * 2],
        [CELLULE[0] * 2 + 4, h],
    ] {
        let d = Decoupe::nouvelle([l, h], taille, 0, 0).unwrap();
        assert_eq!(tranches(&d, &page)[0], [false, false], "{taille:?}");
    }
}

/// « Chercher les espaces libres » vaut aussi pour un assemblage, qui se lit par morceaux.
#[test]
fn chercher_les_espaces_sort_les_coupures_des_mots() {
    let page = tableau();
    let image = page.image();
    let mut p = Planche::commencer(&page.vue(0, 0, 540, 100), Bandes::default(), BUDGET).unwrap();
    p.ajouter(&page.vue(0, 68, 540, 100)).unwrap();
    let mut d = Decoupe::nouvelle([540, 168], [205, 70], 0, 0).unwrap();
    let coupes = tranches(&d, &page).iter().flatten().filter(|t| **t).count();
    assert!(coupes > 0);
    d.ajuster(|z| p.region(z, true));
    assert_eq!(
        tranches(&d, &page),
        vec![[false, false]; d.nombre()],
        "{:?} {:?}",
        d.coupures(true),
        d.coupures(false)
    );
    // Les mêmes coupures que sur l'image entière.
    let mut e = Decoupe::nouvelle([540, 168], [205, 70], 0, 0).unwrap();
    e.ajuster(|z| decouper(&image, Some(z)).map_err(|_| Incident::Dimensions));
    assert_eq!(d.coupures(true), e.coupures(true));
    assert_eq!(d.coupures(false), e.coupures(false));
}
