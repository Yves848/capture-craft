use super::*;
use crate::{Annotation, GenreMasque, ZoneMasque, comparaison::Regles, encoder_png};
mod apercu;
mod aspect;
mod composants;
mod controle;
mod estimation;
mod libelles;
mod placement;
mod ticket;
const fn zone(x: u32, y: u32, w: u32, h: u32) -> RectPx {
    RectPx {
        x,
        y,
        largeur: w,
        hauteur: h,
    }
}
fn charger(image: ImageRvba, masque: Option<RectPx>) -> Scene {
    let png = encoder_png(&image).unwrap();
    let (mut d, _) = Document::nouveau("interne.png", &png).unwrap();
    if let Some(z) = masque {
        d.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(z),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        })
    }
    let o = OrigineChargee::charger(&d.origine, &png).unwrap();
    Scene::nouvelle(&d, o).unwrap()
}
fn fond(x: u32, y: u32) -> [u8; 4] {
    // Un libellé au bas de la page : sans lui, rien ne situe une retouche dans la suivante.
    let lettre = |i: u32| i.wrapping_mul(2_654_435_761) >> 30 == 0;
    if y == 28 || (60..68).contains(&y) && (90..130).contains(&x) && lettre(x * 8 + y) {
        [60, 65, 84, 255]
    } else {
        [x as u8, 172, 212, 255]
    }
}
fn scene(m: Option<RectPx>) -> Scene {
    let mut buf = vec![];
    for y in 0..80 {
        for x in 0..160 {
            buf.extend_from_slice(&if (20..76).contains(&x) && (10..46).contains(&y) {
                [230, 58, 77, 255]
            } else {
                fond(x, y)
            });
        }
    }
    charger(ImageRvba::new(160, 80, buf).unwrap(), m)
}
fn gomme() -> EtatPrive {
    EtatPrive {
        operations: vec![Operation::nouvelle(Action::Effacer, zone(20, 10, 56, 36))],
        ..Default::default()
    }
}
#[test]
fn la_gomme_prolonge_un_degrade_et_un_separateur_et_respecte_le_reste() {
    let s = scene(None);
    let mut e = gomme();
    let image = s.rendre(&e, false).unwrap();
    for y in 0..80 {
        for x in 0..160 {
            assert_eq!(image.pixel(x, y), fond(x, y), "{x} {y}")
        }
    }
    e.operations[0].active = false;
    assert_eq!(s.observee().unwrap(), s.rendre(&e, false).unwrap());
    assert_eq!(s.observee().unwrap().pixel(38, 33), [230, 58, 77, 255]);
}
#[test]
fn ni_lecture_ni_copie_ni_sortie_apres_modification_des_masques() {
    let s = scene(None);
    let secret = zone(34, 30, 5, 8);
    let autre = scene(Some(secret));
    for action in [
        Action::Dupliquer,
        Action::Deplacer,
        Action::Libelle,
        Action::Effacer,
        Action::Aspect,
    ] {
        let mut e = gomme();
        e.operations[0].action = action;
        e.operations[0].destination.x = 90;
        assert_eq!(autre.rendre(&e, false), Err(Refus::Protection));
    }
    let mut projet = Projet::nouveau(s.document());
    projet.variantes[0].modifier(gomme());
    projet.valider(0, &s).unwrap();
    assert_eq!(projet.verifier(autre.document()), Err(Refus::Protection));
    let voisin = scene(Some(zone(19, 9, 1, 39)));
    let image = voisin.rendre(&gomme(), false).unwrap();
    assert_eq!(image.pixel(19, 28), [0, 0, 0, 255]);
    assert_ne!(image.pixel(20, 28), [0, 0, 0, 255]);
}
#[test]
fn le_projet_reouvert_conserve_ses_etats_et_les_variantes_sont_independantes() {
    let s = scene(None);
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(gomme());
    p.valider(0, &s).unwrap();
    let i = p.dupliquer(0).unwrap();
    let mut e = gomme();
    e.operations[0].action = Action::Dupliquer;
    e.operations[0].destination.x = 92;
    p.variantes[i].modifier(e.clone());
    let image = s.rendre(&e, false).unwrap();
    assert_eq!(image.pixel(108, 20), image.pixel(35, 20));
    e.operations[0].action = Action::Deplacer;
    p.variantes[i].modifier(e.clone());
    p.valider(i, &s).unwrap();
    let mut p = Projet::lire(&p.ecrire().unwrap()).unwrap();
    p.variantes[i].annuler();
    assert_eq!(s.rendre(p.variantes[i].etat(), false).unwrap(), image);
    p.variantes[i].retablir();
    assert_ne!(s.rendre(p.variantes[i].etat(), false).unwrap(), image);
    assert!(p.variantes[0].etat().accord.is_some());
    let ticket = p
        .produire(2, &s, Sortie::Ticket, None, &Regles::default(), false)
        .unwrap();
    assert_eq!(ticket.fichiers.len(), 3);
    assert!(ticket.fichiers.iter().all(|f| !f.nom.ends_with("json")));
    let n = charger(s.rendre(&e, false).unwrap(), None);
    let r = s.controler(&e, &n, &Regles::default()).unwrap();
    assert_eq!(r.criteres.len(), 2);
    assert!(r.criteres.iter().all(|c| c.verdict == Verdict::Conforme));
    let n = charger(s.rendre(&e, false).unwrap(), Some(zone(96, 15, 12, 16)));
    let r = s.controler(&e, &n, &Regles::default()).unwrap();
    assert_eq!(r.criteres[1].verdict, Verdict::NonVerifie);
    let r = s.controler(&e, &s, &Regles::default()).unwrap();
    assert!(r.criteres.iter().all(|c| c.verdict == Verdict::Ecart));
}
#[test]
fn aucun_texte_tronque_ni_recopie_d_un_secret() {
    let s = scene(None);
    let mut e = gomme();
    let mut o = s.estimer(zone(20, 10, 56, 36), None).unwrap();
    o.texte = "Éditer la facture\net la transmettre".into();
    e.operations[0] = o;
    assert_eq!(s.rendre(&e, false), Err(Refus::Libelle));
    e.operations[0].taille = 10;
    e.operations[0].destination.largeur = 126;
    assert!(s.rendre(&e, false).is_ok());
    e.operations[0].texte = "prenom@example.org".into();
    assert_eq!(s.rendre(&e, false), Err(Refus::Libelle));
    e.description = "prenom@example.org".into();
    assert_eq!(e.markdown(false), Err(Refus::Confidentiel))
}
