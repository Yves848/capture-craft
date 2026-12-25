//! L'atelier de maquette, sans fenêtre : une page faite de mots, un bouton, et sa livraison.
mod gestes;
use super::reprise::Place;
use super::*;
use ccraft_coeur::{Annotation, GenreMasque, ZoneMasque, encoder_png};

const L: u32 = 420;
const H: u32 = 300;
const BOUTON: RectPx = zone(40, 200, 64, 28);

const fn zone(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
    RectPx {
        x,
        y,
        largeur,
        hauteur,
    }
}

/// La page défilée de `defile` pixels, avec un bouton à chaque place demandée.
fn page(defile: u32, boutons: &[(u32, u32)]) -> ImageRvba {
    let mut pixels = [248u8, 250, 253, 255].repeat((L * H) as usize);
    let mut plein = |x: u32, y: u32, l: u32, h: u32, c: [u8; 3]| {
        for v in y..(y + h).min(H) {
            for u in x..(x + l).min(L) {
                let i = 4 * (v * L + u) as usize;
                pixels[i..i + 3].copy_from_slice(&c)
            }
        }
    };
    let mut mot = |x: u32, y: u32, graine: u32, n: u32, c: [u8; 3]| {
        for k in 0..n {
            let mut bits = (graine * 97 + k + 1).wrapping_mul(2_654_435_761);
            bits ^= bits >> 13;
            for i in 0..30 {
                if bits >> i & 1 == 1 {
                    plein(x + k * 7 + i % 5, y + i / 5, 1, 1, c)
                }
            }
        }
    };
    for r in 0..14 {
        let y = 20 + r * 24;
        if y >= defile {
            mot(130, y - defile, 50 + r, 9, [30, 41, 66]);
            mot(260, y - defile, 90 + r, 6, [30, 41, 66]);
        }
    }
    for &(x, y) in boutons {
        let i = |u: u32, v: u32| 4 * (v * L + u) as usize;
        for v in y..y + 28 {
            for u in x..x + 64 {
                pixels[i(u, v)..i(u, v) + 3].copy_from_slice(&[37, 99, 235]);
            }
        }
        // « OK », blanc.
        for (u, v) in [
            (0, 0),
            (1, 0),
            (0, 1),
            (2, 1),
            (1, 2),
            (4, 0),
            (4, 1),
            (5, 1),
            (4, 2),
            (6, 2),
        ] {
            for a in 0..4 {
                for b in 0..4 {
                    let k = i(x + 18 + u * 4 + a, y + 8 + v * 4 + b);
                    pixels[k..k + 3].copy_from_slice(&[255; 3]);
                }
            }
        }
    }
    ImageRvba::new(L, H, pixels).unwrap()
}
fn charger(image: &ImageRvba, masque: Option<RectPx>) -> (Document, OrigineChargee) {
    let png = encoder_png(image).unwrap();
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
    (d, o)
}
fn atelier(masque: Option<RectPx>) -> Atelier {
    let (d, o) = charger(&page(0, &[(40, 200)]), masque);
    Atelier::nouveau(&d, o, false).unwrap()
}
fn retirer() -> Vec<Operation> {
    vec![Operation::nouvelle(Action::Effacer, BOUTON)]
}
/// Un atelier dont la variante retire le bouton, validée, et une nouvelle capture.
fn suivi(nouvelle: &ImageRvba) -> Atelier {
    let mut a = atelier(None);
    a.modifier(EtatPrive {
        operations: retirer(),
        ..Default::default()
    });
    a.projet.valider(0, &a.scene).unwrap();
    let (d, o) = charger(nouvelle, None);
    a.nouvelle = Some(Arc::new(Scene::nouvelle(&d, o).unwrap()));
    a
}
fn partage() -> Partage {
    Partage::depuis(Err("configuration".into()))
}
/// Tout le texte peint en une passe.
fn textes(ctx: &egui::Context, f: impl FnMut(&mut egui::Ui)) -> Vec<String> {
    peints(ctx, f).into_iter().map(|(s, _)| s).collect()
}
/// Le texte peint, et le nombre de lignes que chacun prend.
fn peints(ctx: &egui::Context, mut f: impl FnMut(&mut egui::Ui)) -> Vec<(String, usize)> {
    fn lire(forme: &egui::Shape, vers: &mut Vec<(String, usize)>) {
        match forme {
            egui::Shape::Text(t) => vers.push((t.galley.text().into(), t.galley.rows.len())),
            egui::Shape::Vec(v) => v.iter().for_each(|f| lire(f, vers)),
            _ => {}
        }
    }
    let entree = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
        ..Default::default()
    };
    let mut sortie = ctx.run_ui(entree, |ui| f(ui));
    sortie.textures_delta.clear();
    let mut v = vec![];
    for s in &sortie.shapes {
        lire(&s.shape, &mut v)
    }
    v
}

/// Critère 128.2 : encore à faire, à choisir, introuvable ou déjà faite. La main reste à
/// l'auteur dans tous les cas.
#[test]
fn la_reprise_distingue_ses_quatre_cas_et_ne_retire_aucune_retouche() {
    let t = &tr().maquette;
    let cas = [
        (page(30, &[(40, 170)]), Place::Une, t.pertinente),
        (page(0, &[(40, 200)]), Place::Une, t.pertinente),
        (
            page(0, &[(40, 200), (40, 240)]),
            Place::Plusieurs,
            t.ambigue,
        ),
        (page(30, &[]), Place::Aucune, t.incertain),
        (page(0, &[]), Place::Faite, t.deja),
    ];
    for (i, (nouvelle, place, texte)) in cas.into_iter().enumerate() {
        let mut a = suivi(&nouvelle);
        a.preparer_reprise().unwrap();
        let choix = &a.reprise.as_ref().unwrap().choix;
        assert_eq!(choix.len(), 1);
        assert_eq!(choix[0].place(), place, "{i}");
        assert!(!choix[0].reprendre, "rien ne se reprend d'office");
        let possibles: Vec<_> = choix[0]
            .possibles
            .iter()
            .map(|z| (format!("{}, {}", z.x, z.y), 1))
            .collect();
        let peints = peints(&egui::Context::default(), |ui| a.reprendre(ui));
        for p in &possibles {
            assert!(peints.contains(p), "{i} {p:?} {peints:?}");
        }
        let vus: Vec<_> = peints.into_iter().map(|(s, _)| s).collect();
        assert!(vus.iter().any(|s| s == texte), "{i} {vus:?}");
        assert!(vus.iter().any(|s| s == t.garder), "{i} {vus:?}");
    }
}

/// Critère 125.5 : un masque ajouté ailleurs, et la maquette se rouvre, à revoir.
#[test]
fn une_maquette_se_rouvre_apres_l_ajout_d_un_masque() {
    let dossier = std::env::temp_dir().join(format!("maquette-rouverte-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).unwrap();
    let fichier = dossier.join("maquette.json");
    let a = suivi(&page(0, &[]));
    std::fs::write(&fichier, a.projet.ecrire().unwrap()).unwrap();
    let c = partage();
    let ouvrir = |masque| {
        let mut a = atelier(masque);
        let r = a.appliquer(&fichier, &c, Demarche::Ouvrir, c.generation());
        (r, a)
    };
    let t = &tr().maquette;
    // Le même document : l'accord tient, il n'y a rien à dire.
    let (r, a) = ouvrir(None);
    assert_eq!(r, Ok(()));
    assert!(a.etat().accord.is_some() && a.message.is_none() && !a.modifie);
    // Un masque loin du bouton.
    let (r, mut a) = ouvrir(Some(zone(260, 60, 60, 20)));
    assert_eq!(r, Ok(()));
    assert_eq!(a.etat().operations, retirer());
    assert!(a.etat().accord.is_none() && a.modifie);
    assert_eq!(a.message.as_deref(), Some(t.rattachee));
    let vus = textes(&egui::Context::default(), |ui| {
        a.afficher(ui, &c);
    });
    assert!(vus.iter().any(|s| s.contains(t.a_revoir)), "{vus:?}");
    a.projet.valider(0, &a.scene).unwrap();
    // Un masque sur le bouton : la retouche se signale.
    let (r, mut a) = ouvrir(Some(zone(50, 205, 9, 9)));
    assert_eq!(r, Ok(()));
    let message = a.message.clone().unwrap();
    assert!(message.contains(&(t.touchees)(1)), "{message}");
    let vus = textes(&egui::Context::default(), |ui| {
        a.afficher(ui, &c);
    });
    assert!(vus.iter().any(|s| s == t.conflit), "{vus:?}");
    // Et le refus du rendu ne cache pas pourquoi.
    assert!(vus.contains(&message), "{vus:?}");
    std::fs::remove_dir_all(&dossier).unwrap();
}

/// Critère 127.5 : le commentaire du contrôle se corrige, et c'est lui qui sort. Le contrôle
/// des données sensibles porte sur le texte entier.
#[test]
fn le_commentaire_corrige_est_celui_qui_sort() {
    let dossier = std::env::temp_dir().join(format!("commentaire-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).unwrap();
    let mut a = suivi(&page(0, &[]));
    // Une configuration lisible : sans elle, tout enregistrement est refusé d'avance.
    let c = Partage::depuis(Ok(dossier.join("configuration.toml")));
    let _ = textes(&egui::Context::default(), |ui| {
        a.preparer(ui, Sortie::Controle).unwrap()
    });
    let apercu = a.apercu.as_mut().unwrap();
    // Il vient rempli : c'est le constat, tel qu'il sortirait.
    let constat = apercu.dossier.controle.as_ref().unwrap();
    assert_eq!(apercu.texte, constat.commentaire(false));
    apercu.texte.insert_str(0, "relu\n");
    let attendu = apercu.texte.clone();
    let essayer = |a: &mut Atelier| a.appliquer(&dossier, &c, Demarche::Exporter, c.generation());
    assert_eq!(essayer(&mut a), Ok(()));
    let ecrit = std::fs::read_to_string(dossier.join("controle-1/commentaire.md")).unwrap();
    assert_eq!(ecrit, attendu);
    // Le même texte, une adresse en plus : rien ne sort.
    let _ = textes(&egui::Context::default(), |ui| {
        a.preparer(ui, Sortie::Controle).unwrap()
    });
    let apercu = a.apercu.as_mut().unwrap();
    apercu.texte.push_str("prenom@example.org\n");
    assert_eq!(essayer(&mut a), Err(Refus::Confidentiel));
    assert_eq!(std::fs::read_dir(&dossier).unwrap().count(), 1);
    std::fs::remove_dir_all(&dossier).unwrap();
}

/// Critère 126.3 : le titre vient avec la retouche, et reste à l'auteur dès qu'il l'écrit.
#[test]
fn le_titre_du_ticket_vient_avec_la_retouche() {
    let mut a = atelier(None);
    a.outil = Action::Effacer;
    a.ajouter(BOUTON, None);
    let propose = a.etat().titre_propose(false);
    assert!(!propose.is_empty());
    assert_eq!(a.etat().titre, propose);
    let mut e = a.etat().clone();
    e.titre = "doublon".into();
    a.modifier(e);
    let mut e = a.etat().clone();
    e.operations[0].action = Action::Dupliquer;
    e.operations[0].destination.x = 120;
    a.modifier(e);
    assert_eq!(a.etat().titre, "doublon");
}

/// Critère 125.2 : la sélection s'aligne sur un composant resté en place ; sans composant,
/// les retouches s'alignent sur la première.
#[test]
fn l_alignement_prend_un_composant_ou_la_premiere_retouche_pour_repere() {
    let deplacee = |x, y| {
        let mut o = Operation::nouvelle(Action::Deplacer, BOUTON);
        o.destination = zone(x, y, 64, 28);
        o
    };
    let places = |o: &[Operation]| -> Vec<(u32, u32)> {
        o.iter()
            .map(|o| (o.destination.x, o.destination.y))
            .collect()
    };
    let depart = [deplacee(200, 100), deplacee(300, 150), deplacee(10, 20)];
    let mut o = depart.clone();
    edition::aligner_la_rangee(&mut o, Some(1), Some(zone(40, 210, 90, 40)), true, 0);
    assert_eq!(places(&o), [(200, 100), (300, 210), (10, 20)]);
    edition::aligner_la_rangee(&mut o, Some(1), Some(zone(40, 210, 90, 40)), false, 2);
    assert_eq!(places(&o), [(200, 100), (66, 210), (10, 20)]);
    let mut o = depart.clone();
    o[2].active = false;
    edition::aligner_la_rangee(&mut o, Some(1), None, true, 2);
    assert_eq!(places(&o), [(200, 100), (300, 100), (10, 20)]);
}
