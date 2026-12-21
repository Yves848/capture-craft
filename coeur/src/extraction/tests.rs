use super::*;
use crate::{ImageRvba, MotLu};

fn z(x: u32, y: u32, w: u32) -> RectPx {
    RectPx {
        x,
        y,
        largeur: w,
        hauteur: 12,
    }
}
fn page(lignes: &[(u32, u32, &str)]) -> Page {
    let s = Source {
        image: ImageRvba::new(700, 300, vec![255; 700 * 300 * 4]).unwrap(),
        masques: vec![],
        empreinte: String::new(),
    };
    Page::lire(
        &s,
        lignes
            .iter()
            .map(|&(x, y, v)| LigneLue {
                cadre: [x as f32, y as f32, v.chars().count() as f32 * 8., 12.],
                texte: v.into(),
                mots: vec![],
            })
            .collect(),
    )
}
fn montant() -> Champ {
    Champ {
        nom: "Total".into(),
        libelles: vec!["Total TTC".into(), "Total à payer".into()],
        nature: Type::Devise,
        obligatoire: true,
        ..Default::default()
    }
}
fn modele(c: Champ) -> Modele {
    Modele {
        champs: vec![c],
        ..Default::default()
    }
}
fn commandes() -> Page {
    page(&[
        (20, 50, "Sous-total"),
        (230, 50, "1"),
        (242, 50, "000,00"),
        (297, 50, "€"),
        (20, 80, "Total"),
        (72, 80, "TTC"),
        (230, 80, "1"),
        (242, 80, "210,00"),
        (297, 80, "€"),
    ])
}
#[test]
fn mots_du_rendu_seulement_et_cadres_invalides() {
    let s = Source {
        image: ImageRvba::new(300, 100, vec![255; 300 * 100 * 4]).unwrap(),
        masques: vec![z(40, 20, 90)],
        empreinte: String::new(),
    };
    let p = Page::lire(
        &s,
        vec![
            LigneLue {
                texte: "fuite de la ligne".into(),
                cadre: [0., 20., 155., 12.],
                mots: vec![
                    MotLu {
                        confiance: None,
                        texte: "OK".into(),
                        cadre: [0., 20., 20., 12.],
                    },
                    MotLu {
                        confiance: None,
                        texte: "non".into(),
                        cadre: [35., 20., 10., 12.],
                    },
                    MotLu {
                        confiance: None,
                        texte: "non".into(),
                        cadre: [f32::NAN, 0., 20., 12.],
                    },
                ],
            },
            LigneLue {
                texte: "non".into(),
                cadre: [0., 20., 80., 12.],
                mots: vec![],
            },
        ],
    );
    assert_eq!(p.texte(), "OK");
    assert_eq!(p.passage(0, 0), "OK");
}
#[test]
fn ordre_et_zones() {
    let p = page(&[(7, 50, "trois"), (52, 12, "deux"), (8, 10, "un")]);
    assert_eq!(p.texte(), "un deux\ntrois");
    assert_eq!(p.passage(2, 1), "deux\ntrois");
    assert_eq!(p.choisir(z(53, 12, 16)).texte(), "deux");
}
#[test]
fn fusion_et_colonne_absente() {
    let p = page(&[
        (5, 0, "Rapport mensuel consolidé"),
        (5, 30, "A"),
        (90, 30, "B"),
        (180, 30, "C"),
        (5, 60, "1"),
        (180, 60, "3"),
    ]);
    let mut g = p.tableau();
    assert_eq!(g.lignes[0][0].largeur, 3);
    assert_eq!(g.lignes[0][2].largeur, 0);
    assert_eq!(g.lignes[2][1].alerte, Some(Alerte::Colonne));
    assert_eq!(g.lignes[2][2].valeur, "3");
    assert!(g.separer(0, 0));
    assert!(g.colonne(2, true));
    assert!(g.colonne(2, false));
    assert!(g.fusionner(1, 1));
    assert_eq!(g.lignes[1][1].valeur, "B C");
}
#[test]
fn suggestion_sans_substitution() {
    let p = page(&[(10, 10, "48Z13"), (140, 10, "1"), (152, 10, "2O4,50")]);
    let g = p.tableau();
    assert_eq!(g.lignes[0][0].valeur, "48Z13");
    assert_eq!(g.lignes[0][0].suggestion.as_deref(), Some("48213"));
    assert_eq!(g.lignes[0][1].suggestion.as_deref(), Some("1 204,50"));
    assert_eq!(g.alertes().count(), 2);
}
#[test]
fn code_et_bloc_markdown() {
    let p = page(&[(8, 20, "fn main() {"), (40, 40, "go();"), (8, 60, "}")]);
    let s = p.lignes(true).texte();
    assert_eq!(s, "fn main() {\n    go();\n}");
    assert_eq!(langage(&s), "rust");
    let delim = '`'.to_string().repeat(3);
    assert!(bloc(&delim, "python").starts_with(&(delim + &'`'.to_string() + "python")));
}
#[test]
fn journaux_avec_suite() {
    let p = page(&[
        (12, 0, "2026-03-23T12:00:00Z ERROR trace_id=aa1 panne"),
        (22, 28, "at main.rs:23"),
        (12, 56, "12:00:01 INFO ok"),
    ]);
    let g = p.journaux();
    assert_eq!(g.lignes.len(), 2);
    assert_eq!(g.lignes[0][0].valeur, "2026-03-23T12:00:00Z");
    assert_eq!(g.lignes[0][2].valeur, "aa1");
    assert!(g.lignes[0][3].valeur.ends_with("\nat main.rs:23"));
}
#[test]
fn valeurs_et_ip_valides_uniquement() {
    let p = page(&[
        (0, 10, "https://exemple.net/1"),
        (0, 30, "127.0.0.1"),
        (0, 50, "2001:db8::1"),
        (0, 70, "999.9.9.9"),
        (0, 90, "ABC-238"),
        (0, 110, "#98a2bd"),
        (0, 130, "/usr/bin/test"),
        (0, 150, "92ba9850-50f2-4c66-8aaf-4b493112a968"),
        (0, 170, r"C:\Dossier\doc.txt"),
        (0, 190, "a@b.be"),
    ]);
    let g = p.donnees();
    assert_eq!(g.lignes.len(), 9, "{}", g.texte());
    assert!(!g.texte().contains("999."));
    assert_eq!(g.lignes[0][0].valeur, "URL");
}
#[test]
fn modele_sans_contenu_et_versionnement() {
    let m = modele(montant());
    let s = serde_json::to_string(&m).unwrap();
    assert_eq!(Modele::lire(&s), Some(m));
    assert!(!s.contains("210,00"));
    assert!(Modele::lire(&s.replace("\"version\":1", "\"version\":2")).is_none());
    assert!(Modele::lire(&s.replace("\"version\":1", "\"version\":1,\"pixels\":\"a\"")).is_none());
    let mut ch = montant();
    ch.motif = "[".into();
    assert!(!modele(ch).valide());
}
#[test]
fn le_bandeau_ne_fait_pas_prendre_le_sous_total() {
    let p = commandes();
    let m = modele(montant());
    let g = m.appliquer(&p);
    assert_eq!(g.lignes[0][0].valeur, "1210.00");
    assert_eq!(g.alertes().count(), 0);
    let mut c = montant();
    c.position = Position::Fixe;
    c.zone = Some(z(220, 50, 100));
    assert_eq!(
        modele(c.clone()).appliquer(&p).lignes[0][0].alerte,
        Some(Alerte::Decalage)
    );
    c.position = Position::Relative;
    c.zone = Some(relative(z(220, 80, 100), p.zone));
    assert_eq!(modele(c).appliquer(&p).lignes[0][0].valeur, "1210.00");
}
#[test]
fn aucune_reconstitution_d_un_montant_masque() {
    let mut p = commandes();
    p.masques.push(z(226, 80, 115));
    let mut g = modele(montant()).appliquer(&p);
    let c = &mut g.lignes[0][0];
    assert_eq!(c.alerte, Some(Alerte::Masque));
    assert!(c.valeur.is_empty());
    assert!(!c.corriger("secret".into()));
}
#[test]
fn repeter_et_signaler_les_libelles_ambigus() {
    let p = page(&[
        (0, 2, "Total"),
        (54, 2, "TTC"),
        (150, 2, "6,00"),
        (0, 45, "Total"),
        (55, 45, "à"),
        (75, 45, "payer"),
        (150, 45, "4,00"),
    ]);
    let mut m = modele(montant());
    assert_eq!(m.appliquer(&p).lignes[0][0].alerte, Some(Alerte::Multiple));
    m.champs[0].repeter = true;
    assert_eq!(m.appliquer(&p).texte(), "6.00\n4.00");
}
#[test]
fn controles_locaux() {
    assert_eq!(
        normaliser("1 210,00 €", Type::Devise, "fr").unwrap(),
        "1210.00"
    );
    assert_eq!(
        normaliser("$1,210.00", Type::Devise, "en").unwrap(),
        "1210.00"
    );
    assert_eq!(normaliser("0012", Type::Texte, "fr").unwrap(), "0012");
    assert_eq!(normaliser("10.00", Type::Nombre, "fr"), Err(Alerte::Type));
    assert_eq!(
        normaliser("04/05/2026", Type::Date, "en"),
        Err(Alerte::Date)
    );
    assert_eq!(
        normaliser("31/02/2025", Type::Date, "fr"),
        Err(Alerte::Type)
    );
    assert_eq!(
        normaliser("30/04/2025", Type::Date, "fr").unwrap(),
        "2025-04-30"
    );
    assert!(normaliser("javascript:secret", Type::Url, "en").is_err());
}
#[test]
fn total_et_regle_locale() {
    let mut m = modele(montant());
    m.champs[0].somme = vec!["HT".into()];
    m.champs.push(Champ {
        nom: "HT".into(),
        libelles: vec!["Sous-total".into()],
        ..montant()
    });
    let g = m.appliquer(&commandes());
    assert_eq!(g.lignes[0][0].alerte, Some(Alerte::Calcul));
    m.champs[1].motif = "^EUR".into();
    assert_eq!(
        m.appliquer(&commandes()).lignes[0][1].alerte,
        Some(Alerte::Type)
    );
}

#[test]
fn un_bandeau_qui_reutilise_le_nom_du_champ_ne_cree_pas_un_doublon() {
    let p = page(&[
        (0, 10, "Commande"),
        (145, 10, "48214"),
        (0, 40, "Votre"),
        (50, 40, "commande"),
    ]);
    let g = modele(Champ {
        nom: "id".into(),
        libelles: vec!["Commande".into()],
        obligatoire: true,
        ..Default::default()
    })
    .appliquer(&p);
    assert_eq!(g.texte(), "48214");
    assert_eq!(g.alertes().count(), 0);
}
#[test]
fn une_correction_recontrole_le_montant() {
    let mut m = modele(montant());
    m.champs[0].somme = vec!["HT".into()];
    m.champs.push(Champ {
        nom: "HT".into(),
        libelles: vec!["Sous-total".into()],
        ..montant()
    });
    let mut g = m.appliquer(&commandes());
    let r = &mut g.lignes[0];
    r[1].corriger("1210.00".into());
    m.controler_sommes(r, Some(1));
    assert_eq!(r[0].alerte, None);
    r[1].corriger("10.00".into());
    m.controler_sommes(r, Some(1));
    assert_eq!(r[0].alerte, Some(Alerte::Calcul));
}
#[test]
fn un_autre_libelle_ne_renseigne_pas_un_champ_facultatif_masque() {
    let mut p = page(&[
        (0, 2, "Total"),
        (54, 2, "TTC"),
        (150, 2, "6,00"),
        (0, 45, "Total"),
        (55, 45, "à"),
        (75, 45, "payer"),
    ]);
    p.masques.push(z(130, 45, 100));
    let mut c = montant();
    c.obligatoire = false;
    let g = modele(c).appliquer(&p);
    assert_eq!(g.texte(), "");
    assert_eq!(g.alertes().count(), 0);
}
#[test]
fn un_motif_reste_exige_apres_correction() {
    let c = Champ {
        nom: "Commande".into(),
        prefixe: "#".into(),
        motif: "^[0-9]{5}$".into(),
        obligatoire: true,
        ..Default::default()
    };
    assert_eq!(c.corriger("#00123", "fr"), Ok("00123".into()));
    assert_eq!(c.corriger("0012X", "fr"), Err(Alerte::Type));
    assert_eq!(c.corriger(" ", "fr"), Err(Alerte::Absent));
}

#[test]
fn nombre_plausible_a_faible_confiance() {
    let mut p = page(&[(0, 2, "Total"), (54, 2, "TTC"), (150, 2, "17410")]);
    let m = modele(montant());
    p.mots[0][2].confiance = Some(82);
    let g = m.appliquer(&p);
    assert_eq!(g.texte(), "17410");
    assert_eq!(g.lignes[0][0].alerte, Some(Alerte::Incertain));
    assert_eq!(p.tableau().lignes[0][1].alerte, Some(Alerte::Incertain));
    assert!(p.lignes(false).alertes().next().is_none());
    p.mots[0][2].confiance = Some(85);
    assert!(m.appliquer(&p).alertes().next().is_none());
    p.mots[0][2].confiance = None;
    assert!(m.appliquer(&p).alertes().next().is_none());
}
