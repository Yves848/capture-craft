//! Gêne de 124 : une icône lue comme un caractère n'entre pas dans le libellé.
use super::composants::{BLANC, ENCRE, GRIS, PAGE, Page};
use super::dessin::distance;
use super::*;
use crate::{LigneLue, MotLu};

fn ligne(mots: &[(&str, [f32; 4])]) -> LigneLue {
    let bornes = mots
        .iter()
        .map(|m| m.1)
        .fold([f32::MAX, f32::MAX, 0., 0.], |b, [x, y, l, h]| {
            [b[0].min(x), b[1].min(y), b[2].max(x + l), b[3].max(y + h)]
        });
    LigneLue {
        texte: mots.iter().map(|m| m.0).collect::<Vec<_>>().join(" "),
        cadre: [
            bornes[0],
            bornes[1],
            bornes[2] - bornes[0],
            bornes[3] - bornes[1],
        ],
        mots: mots
            .iter()
            .map(|(texte, cadre)| MotLu {
                confiance: Some(90),
                texte: (*texte).into(),
                cadre: *cadre,
            })
            .collect(),
    }
}
fn blanche() -> Scene {
    Page::nouvelle(500, 200, 1, [255; 3]).scene(None)
}

#[test]
fn l_icone_lue_comme_un_caractere_reste_hors_du_libelle() {
    let s = blanche();
    let lus = |mots: &[(&str, [f32; 4])]| s.libelles(&[ligne(mots)]);
    // La lecture d'un vrai bouton : une pastille cochée, puis trois mots.
    let bouton = [
        ("@", [72., 48., 25., 25.]),
        ("Exporter", [109., 53., 75., 18.]),
        ("la", [190., 52., 15., 15.]),
        ("liste", [211., 52., 34., 15.]),
    ];
    assert_eq!(
        lus(&bouton),
        [(zone(109, 52, 136, 19), "Exporter la liste".into())]
    );
    // Une loupe lue « Q », un chevron au bout.
    let recherche = [
        ("Q", [20., 50., 16., 16.]),
        ("Rechercher", [48., 51., 90., 15.]),
    ];
    assert_eq!(
        lus(&recherche),
        [(zone(48, 51, 90, 15), "Rechercher".into())]
    );
    let suite = [("Suite", [48., 51., 42., 15.]), (">", [104., 53., 8., 12.])];
    assert_eq!(lus(&suite), [(zone(48, 51, 42, 15), "Suite".into())]);
}

#[test]
fn un_caractere_ecrit_dans_le_texte_y_reste() {
    let s = blanche();
    for mots in [
        // L'espace d'une phrase, un mot d'une lettre, un signe au milieu, un nombre au bout.
        vec![
            ("À", [20., 48., 11., 17.]),
            ("vendre", [36., 52., 52., 13.]),
        ],
        vec![
            ("+", [20., 53., 10., 10.]),
            ("Ajouter", [35., 50., 56., 18.]),
        ],
        vec![
            ("Textes", [20., 50., 48., 15.]),
            ("&", [73., 50., 12., 15.]),
            ("images", [90., 50., 52., 19.]),
        ],
        vec![("Page", [20., 50., 36., 18.]), ("2", [61., 50., 8., 14.])],
        // Rien d'autre à garder.
        vec![("@", [20., 50., 25., 25.])],
        vec![("@", [20., 50., 25., 25.]), (">", [70., 50., 8., 12.])],
    ] {
        let l = ligne(&mots);
        let [x, y, w, h] = l.cadre.map(|n| n as u32);
        assert_eq!(
            s.libelles(std::slice::from_ref(&l)),
            [(zone(x, y, w, h), l.texte.clone())]
        );
    }
    // Un moteur qui ne rend pas les mots donne la ligne entière.
    let seule = LigneLue {
        mots: vec![],
        ..ligne(&[("@ Exporter", [20., 50., 100., 20.])])
    };
    assert_eq!(s.libelles(&[seule])[0].1, "@ Exporter");
    // Retirer l'icône ne lève aucune protection : la ligne se juge en entier.
    let secrete = ligne(&[
        ("@", [20., 50., 25., 25.]),
        ("prenom@example.org", [60., 50., 150., 18.]),
    ]);
    assert_eq!(s.libelles(&[secrete]), []);
}

/// Un clic sur le bouton entier : le libellé choisi est celui du texte, l'icône reste.
/// Un libellé réécrit dans `z` ne change ni le bord du bouton, ni ses coins, ni la page.
fn contour_intact(s: &Scene, z: RectPx, bouton: RectPx) {
    let mut o = s.estimer(z, Some("Exporter")).unwrap();
    o.texte = "Envoyer".into();
    let image = s.rendre(&composants::etat(vec![o]), false).unwrap();
    let avant = s.observee().unwrap();
    for y in bouton.y - 4..bouton.y + bouton.hauteur + 4 {
        for x in bouton.x - 4..bouton.x + bouton.largeur + 4 {
            let dedans = |v: u32, debut: u32, cote: u32| v >= debut + 9 && v + 9 < debut + cote;
            if !dedans(x, bouton.x, bouton.largeur) || !dedans(y, bouton.y, bouton.hauteur) {
                let ecart = distance(image.pixel(x, y), avant.pixel(x, y));
                assert!(ecart <= 48, "{z:?} {x}, {y} : {ecart}");
            }
        }
    }
}

#[test]
fn la_selection_d_un_bouton_laisse_son_icone_de_cote() {
    let bouton = zone(20, 20, 180, 40);
    let texte = zone(66, 30, 70, 20);
    let dessiner = |gauche: bool, droite: bool, bord: bool| {
        let mut p = Page::nouvelle(220, 80, 1, [255; 3]);
        let teinte = [205, 238, 218];
        if bord {
            p.bouton(bouton, 8., (2., [31, 111, 74]), teinte);
        } else {
            p.plaque(bouton, 8., teinte);
        }
        if gauche {
            p.disque(42., 40., 12., [31, 111, 74]);
        }
        if droite {
            p.disque(180., 40., 6., [31, 111, 74]);
        }
        p.texte("Exporter", 66., 30., 17., ENCRE);
        p.scene(None)
    };
    // Le moteur ne lit pas tous les boutons : un texte blanc sur du vert lui échappe.
    for (bord, lu) in [
        (false, Some(texte)),
        (true, Some(texte)),
        (false, None),
        (true, None),
    ] {
        // Sans icône, tout le bouton sert, sauf ses coins : le fond uni les remplirait.
        let s = dessiner(false, false, bord);
        let z = s.sans_icone(bouton, lu);
        assert!(contient(bouton, z) && z.x - 20 <= 10, "{z:?}");
        assert_eq!(z.x - 20, 200 - (z.x + z.largeur), "{z:?}");
        contour_intact(&s, z, bouton);
        let s = dessiner(true, false, bord);
        let z = s.sans_icone(bouton, lu);
        assert!((55..=64).contains(&z.x), "{z:?}");
        assert!((190..=200).contains(&(z.x + z.largeur)), "{z:?}");
        assert!(contient(bouton, z) && z.hauteur >= 34, "{z:?}");
        contour_intact(&s, z, bouton);
        let s = dessiner(true, true, bord);
        let z = s.sans_icone(bouton, lu);
        assert!((55..=64).contains(&z.x), "{z:?}");
        assert!((139..=173).contains(&(z.x + z.largeur)), "{z:?}");
        // Le libellé réécrit laisse l'icône telle quelle.
        let mut o = s.estimer(z, Some("Exporter")).unwrap();
        o.texte = "Envoyer".into();
        let image = s.rendre(&composants::etat(vec![o]), false).unwrap();
        let avant = s.observee().unwrap();
        for y in 24..56 {
            for x in 28..55 {
                assert_eq!(image.pixel(x, y), avant.pixel(x, y), "{x}, {y}");
            }
        }
    }
}

/// Un bouton blanc sur une page presque blanche n'a que son bord pour se détacher : ce bord
/// n'est pas du texte.
#[test]
fn le_bord_d_un_bouton_clair_ne_passe_pas_pour_du_texte() {
    let bouton = zone(21, 21, 131, 45);
    for (papier, epaisseur) in [(PAGE, 2.), (PAGE, 1.), (BLANC, 1.), (BLANC, 2.)] {
        let mut p = Page::nouvelle(180, 90, 1, papier);
        p.bouton(bouton, 6., (epaisseur, GRIS), BLANC);
        p.texte("Modifier", 51., 33., 17., ENCRE);
        let s = p.scene(None);
        for z in [bouton, zone(20, 20, 136, 48)] {
            let mut o = s.estimer(z, None).unwrap();
            let quoi = format!("{papier:?} {epaisseur} {z:?} {o:?}");
            assert!((15..=19).contains(&o.taille), "{quoi}");
            assert_eq!(o.alignement, Alignement::Centre, "{quoi}");
            assert!(contient(bouton, o.destination), "{quoi}");
            o.texte = "Changer".into();
            let image = s.rendre(&composants::etat(vec![o]), false).unwrap();
            let avant = s.observee().unwrap();
            // Le bord reste, avec l'arrondi de ses coins, et la page autour aussi.
            for y in 18..68 {
                for x in 18..155 {
                    let texte = (34..140).contains(&x) && (26..60).contains(&y);
                    if !texte {
                        let ecart = distance(image.pixel(x, y), avant.pixel(x, y));
                        assert!(ecart <= 48, "{quoi} {x}, {y}");
                    }
                }
            }
        }
    }
    // Une lettre ronde serrée de près reste une lettre.
    let mut p = Page::nouvelle(60, 60, 1, BLANC);
    p.texte("O", 20., 16., 24., ENCRE);
    let o = p.scene(None).estimer(zone(21, 20, 18, 19), None).unwrap();
    assert!((20..=28).contains(&o.taille), "{o:?}");
}

/// Sans texte lu, un mot d'une lettre ne se prend pas pour une icône.
#[test]
fn un_mot_court_n_est_pas_une_icone() {
    let bouton = zone(20, 20, 180, 40);
    for texte in ["À vendre", "Il y a", "OK 2", "A B C", "Exporter", "€ net"] {
        let mut p = Page::nouvelle(220, 80, 1, BLANC);
        p.plaque(bouton, 8., [205, 238, 218]);
        p.texte(texte, 50., 30., 17., ENCRE);
        let z = p.scene(None).sans_icone(bouton, None);
        assert!(z.x <= 30 && z.x + z.largeur >= 190, "{texte} {z:?}");
    }
}

/// Un bouton carré, pris au pixel près, ne montre pas la page dans ses coins : c'est pourtant
/// son fond qui remplit la place du texte, pas la page qui l'entoure.
#[test]
fn le_libelle_d_un_bouton_carre_garde_son_fond() {
    let bouton = zone(20, 20, 180, 40);
    for texte in [None, Some("Exporter")] {
        let mut p = Page::nouvelle(220, 80, 1, BLANC);
        p.plaque(bouton, 0., [205, 238, 218]);
        p.texte("Exporter", 66., 30., 17., ENCRE);
        let s = p.scene(None);
        let o = s.estimer(bouton, texte).unwrap();
        assert_eq!(o.fond, Some(Couleur::opaque(205, 238, 218)), "{o:?}");
        assert_eq!(o.source, bouton);
        contour_intact(&s, bouton, bouton);
        // Un texte pris seul se reconstitue toujours depuis ce qui l'entoure.
        let o = s.estimer(zone(60, 28, 90, 24), texte).unwrap();
        assert_eq!(o.fond, None, "{o:?}");
    }
}
