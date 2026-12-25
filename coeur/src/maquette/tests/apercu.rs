//! La vue de travail : une retouche refusée ne cache plus les autres, et ne sort pas pour
//! autant.
use super::composants::{ARCHIVER, BLANC, EXPORTER, MODIFIER, deplacer, ecran, etat};
use super::*;

fn egales(a: &ImageRvba, b: &ImageRvba, z: RectPx) -> bool {
    (z.y..z.y + z.hauteur).all(|y| (z.x..z.x + z.largeur).all(|x| a.pixel(x, y) == b.pixel(x, y)))
}

#[test]
fn une_retouche_refusee_laisse_voir_les_autres_et_rien_ne_sort() {
    let s = ecran(None);
    let avant = s.observee().unwrap();
    let valable = deplacer(EXPORTER, 300, 120);
    let mut vide = Operation::nouvelle(Action::Libelle, MODIFIER);
    vide.fond = Some(Couleur::opaque(214, 226, 250));
    let hors = deplacer(ARCHIVER, 450, 20);
    let mut dessus = deplacer(MODIFIER, 340, 130);
    dessus.action = Action::Dupliquer;
    for (fautive, refus) in [
        (vide, Refus::Libelle),
        (hors, Refus::Protection),
        (dessus, Refus::Collision),
    ] {
        let e = etat(vec![valable.clone(), fautive.clone()]);
        let (image, refuses) = s.apercu(&e).unwrap();
        assert_eq!(refuses, [(1, refus)]);
        // La retouche valable se voit : son départ est vide.
        for (x, y) in [(320, 215), (450, 235)] {
            assert_eq!(image.pixel(x, y), [BLANC[0], BLANC[1], BLANC[2], 255]);
        }
        // La fautive n'a rien effacé. Un chevauchement se montre où il est, le reste non.
        assert!(egales(&image, &avant, fautive.source));
        assert_eq!(
            image.pixel(350, 162) == avant.pixel(30, 52),
            refus == Refus::Collision
        );
        // Et rien de tout cela ne se rend, ne se valide, ni ne se produit.
        assert_eq!(s.rendre(&e, true).unwrap_err(), refus);
        let mut p = Projet::nouveau(s.document());
        p.variantes[0].modifier(e);
        assert_eq!(p.valider(0, &s), Err(refus));
        assert!(p.variantes[0].etat().accord.is_none());
        let id = p.variantes[0].id;
        let produit = p.produire(id, &s, Sortie::Rendu, None, &Default::default(), false);
        assert!(produit.is_err());
    }
    // Sans faute, la vue de travail est le rendu.
    let e = etat(vec![valable]);
    let (image, refuses) = s.apercu(&e).unwrap();
    assert_eq!(refuses, []);
    assert_eq!(image, s.rendre(&e, true).unwrap());
}

#[test]
fn la_vue_de_travail_ne_decouvre_ni_ne_recopie_un_masque() {
    let secret = zone(200, 38, 50, 20);
    let s = ecran(Some(secret));
    let avant = s.observee().unwrap();
    let copie = |source, x, y| Operation {
        action: Action::Dupliquer,
        ..deplacer(source, x, y)
    };
    let mut libelle = Operation::nouvelle(Action::Libelle, ARCHIVER);
    libelle.texte = "Archiver".into();
    libelle.fond = Some(Couleur::opaque(214, 226, 250));
    let mut aspect = Operation::nouvelle(Action::Aspect, ARCHIVER);
    aspect.fond = Some(Couleur::opaque(241, 178, 58));
    aspect.etat = Etat::Actif;
    let fautives = vec![
        deplacer(ARCHIVER, 320, 120),
        copie(ARCHIVER, 320, 120),
        copie(zone(245, 40, 30, 10), 320, 120),
        deplacer(MODIFIER, 180, 30),
        Operation::nouvelle(Action::Effacer, ARCHIVER),
        libelle,
        aspect,
    ];
    for o in &fautives {
        let mut o = o.clone();
        for superposer in [false, true] {
            o.superposer = superposer;
            let (image, refuses) = s.apercu(&etat(vec![o.clone()])).unwrap();
            assert_eq!(refuses, [(0, Refus::Protection)], "{o:?}");
            assert_eq!(image, avant, "{o:?}");
        }
    }
    let (image, refuses) = s.apercu(&etat(fautives.clone())).unwrap();
    assert_eq!((image, refuses.len()), (avant, fautives.len()));
}

/// Gêne de 123 : la copie arrive à côté de son modèle, pas dessus.
#[test]
fn la_copie_prend_la_premiere_place_libre() {
    let s = ecran(None);
    let vide = EtatPrive::default();
    let place = |e: &EtatPrive, b| {
        let copie = Operation::nouvelle(Action::Dupliquer, b);
        s.place_libre(e, &copie).map(|z| (z.x, z.y))
    };
    // À droite, avec un peu d'air.
    assert_eq!(place(&vide, ARCHIVER), Some((308, 30)));
    // La page s'arrête à droite : dessous.
    assert_eq!(place(&vide, EXPORTER), Some((300, 248)));
    // Ni un voisin ni une carte ne se recouvrent, et il n'y a plus d'endroit proche.
    assert_eq!(place(&vide, MODIFIER), None);
    // Une première copie occupe déjà la droite.
    let ici = zone(320, 120, 40, 20);
    assert_eq!(place(&vide, ici), Some((368, 120)));
    let mut deja = Operation::nouvelle(Action::Dupliquer, ici);
    deja.destination = zone(368, 120, 40, 20);
    assert_eq!(place(&etat(vec![deja]), ici), Some((320, 148)));
    // Un masque à droite.
    let s = ecran(Some(zone(380, 125, 20, 10)));
    let copie = Operation::nouvelle(Action::Dupliquer, ici);
    let z = s.place_libre(&vide, &copie).unwrap();
    assert_eq!((z.x, z.y), (320, 148));
}
