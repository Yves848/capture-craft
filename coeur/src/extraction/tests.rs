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
    page_masquee(lignes, vec![])
}
fn page_masquee(lignes: &[(u32, u32, &str)], masques: Vec<RectPx>) -> Page {
    let s = Source {
        image: ImageRvba::new(700, 300, vec![255; 700 * 300 * 4]).unwrap(),
        masques,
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
/// S, B et G ne se confondent avec 5, 8 et 6 qu'au milieu d'un nombre : au
/// bord, ce sont des unités et des références courantes.
#[test]
fn confusions_de_lettres_et_de_chiffres() {
    let propositions = [
        ("48S13", "48513"),
        ("48B13", "48813"),
        ("48G13", "48613"),
        ("1 2S4,50 €", "1 254,50 €"),
        ("1.204,S0", "1.204,50"),
        ("4SB13", "45813"),
        ("48Z13", "48213"),
    ];
    for (lu, propose) in propositions {
        let c = Cellule::nouvelle(lu.into(), None);
        assert_eq!(c.suggestion.as_deref(), Some(propose), "{lu}");
        assert_eq!((c.valeur.as_str(), c.alerte), (lu, Some(Alerte::Ambigu)));
    }
    for sans in [
        "16GB",
        "16Go",
        "32G",
        "100B",
        "5G",
        "16GB/32GB",
        "1.5G",
        "B12",
        "S24",
        "G20",
        "90S",
        "B4821",
        "4821S",
        "BE68",
        "10B/s",
        "48b13",
        "SB",
        "TS12S3",
        "48213",
        "12:30",
    ] {
        let c = Cellule::nouvelle(sans.into(), None);
        assert_eq!((c.suggestion, c.alerte), (None, None), "{sans}");
    }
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
/// Des journaux tels qu'on les capture : pour chaque ligne, le niveau de
/// l'événement qu'elle ouvre, ou rien si elle prolonge le précédent.
#[test]
fn journaux_de_consoles_reelles() {
    type Journal<'a> = &'a [(&'a str, Option<&'a str>)];
    let cas: &[(&str, Journal)] = &[
        (
            "node",
            &[
                (
                    "2026-12-24 10:00:01 ERROR trace_id=ab12 Paiement refusé",
                    Some("ERROR"),
                ),
                ("Error: délai dépassé", None),
                ("at Logger.error (/app/logger.js:12:5)", None),
                ("at OrderService.info (/app/order.js:40:9)", None),
                ("2026-12-24 10:00:02 INFO Reprise", Some("INFO")),
            ],
        ),
        (
            "java",
            &[
                (
                    "10:00:01 [main] ERROR com.exemple.Api - Échec",
                    Some("ERROR"),
                ),
                ("java.lang.Error: boom", None),
                ("at com.exemple.debug.Trace.run(Trace.java:12)", None),
                (
                    "Caused by: java.sql.SQLException: FATAL: connexion refusée",
                    None,
                ),
                ("... 12 more", None),
                ("10:00:02 [main] WARN com.exemple.Api - Lent", Some("WARN")),
            ],
        ),
        (
            "python",
            &[
                ("ERROR:root:Import impossible", Some("ERROR")),
                ("Traceback (most recent call last):", None),
                ("File \"/app/error.py\", line 3, in info", None),
                ("raise Error('boom')", None),
                ("ValueError: boom", None),
                ("WARNING:root:Nouvel essai", Some("WARNING")),
            ],
        ),
        (
            "sans heure",
            &[
                ("[INFO] Démarrage", Some("INFO")),
                ("[main] ERROR Disque plein", Some("ERROR")),
                ("web-1  | WARN Mémoire basse", Some("WARN")),
                ("api[812]: ERROR Port occupé", Some("ERROR")),
                ("2026-12-24 ERROR Disque plein", Some("ERROR")),
                ("npm ERR! code E404", Some("ERR")),
                ("level=warn msg=\"lent\"", Some("warn")),
                ("{\"level\":\"error\",\"msg\":\"refus\"}", Some("error")),
                ("{\"msg\":\"error rate\",\"level\":\"info\"}", Some("info")),
                ("<error> refus", Some("error")),
            ],
        ),
        (
            "compilateur",
            &[
                ("warning: variable inutilisée", Some("warning")),
                ("--> src/error.rs:12:5", None),
                ("error[E0425]: valeur introuvable", Some("error")),
                ("--> src/main.rs:23:9", None),
                ("Error: arrêt", Some("Error")),
            ],
        ),
        (
            "chemins",
            &[
                ("10:00:01 INFO GET /api/error 200", Some("INFO")),
                ("10:00:02 GET /trace/12 200", Some("")),
                ("10:00:03 production.ERROR: refus", Some("ERROR")),
                ("voir le journal error.log pour le détail", None),
                ("la valeur error est ignorée", None),
            ],
        ),
    ];
    let mut erreurs = vec![];
    for (nom, lignes) in cas {
        let p = page(
            &lignes
                .iter()
                .enumerate()
                .map(|(i, (s, _))| (4, 20 * i as u32, *s))
                .collect::<Vec<_>>(),
        );
        let g = p.journaux();
        // Chaque événement garde ses lignes : la première dit où il commence.
        let mut lu = vec![];
        for r in &g.lignes {
            for (i, l) in r[3].valeur.lines().enumerate() {
                lu.push((l.to_owned(), (i == 0).then(|| r[1].valeur.clone())));
            }
        }
        assert_eq!(lu.len(), lignes.len(), "{nom}");
        for ((l, lu), (_, attendu)) in lu.iter().zip(*lignes) {
            if lu.as_deref() != *attendu {
                erreurs.push(format!("{nom} : {l}\n    {lu:?} au lieu de {attendu:?}"));
            }
        }
    }
    let n: usize = cas.iter().map(|c| c.1.len()).sum();
    assert!(
        erreurs.is_empty(),
        "{} lignes mal rattachées sur {n} :\n{}",
        erreurs.len(),
        erreurs.join("\n")
    );
}
/// Des mots tels qu'une capture les montre : ce qui doit en sortir, et rien
/// d'autre. Un chemin ne commence pas au milieu d'un mot ; « #303 » est un
/// ticket, « #333 » un gris.
#[test]
fn donnees_de_textes_reels() {
    let cas: &[(&str, &[(&str, &str)])] = &[
        // Dates, unités et alternatives : aucune barre n'y ouvre un chemin.
        ("Livré le 24/12/2026 à 10:00", &[]),
        ("12 €/mois et/ou 45 km/h ou 3 m²/h, soit 1/2", &[]),
        ("TCP/IP, N/A, 24/7, +/- 3, HT/TTC", &[]),
        ("type text/html ou application/json", &[]),
        ("<br /> puis </div> // fin", &[]),
        // Chemins, entiers ou rien.
        ("(/app/pay.js:40:9)", &[("Path", "/app/pay.js:40:9")]),
        ("chemin=/var/log/syslog", &[("Path", "/var/log/syslog")]),
        (
            "~/.config/app.toml ../lib ./a",
            &[
                ("Path", "~/.config/app.toml"),
                ("Path", "../lib"),
                ("Path", "./a"),
            ],
        ),
        ("--> src/main.rs:12:5", &[("Path", "src/main.rs:12:5")]),
        ("coeur/src/lib.rs", &[("Path", "coeur/src/lib.rs")]),
        (
            r"\\nas\photos\a.png C:\Dossier\doc.txt",
            &[
                ("Path", r"\\nas\photos\a.png"),
                ("Path", r"C:\Dossier\doc.txt"),
            ],
        ),
        ("hote:/srv/data", &[("Path", "/srv/data")]),
        ("ssh://exemple.net/a", &[]),
        // Tickets et couleurs.
        (
            "Corrige #303, #12 et #12345",
            &[("Ticket", "#303"), ("Ticket", "#12"), ("Ticket", "#12345")],
        ),
        (
            "Commande #482134 et #1284",
            &[("Ticket", "#482134"), ("Ticket", "#1284")],
        ),
        ("PROJ-128 fermé", &[("Ticket", "PROJ-128")]),
        (
            "#333 #000000 #336699 #303030 #98a2bd #fff",
            &[
                ("HEX", "#333"),
                ("HEX", "#000000"),
                ("HEX", "#336699"),
                ("HEX", "#303030"),
                ("HEX", "#98a2bd"),
                ("HEX", "#fff"),
            ],
        ),
        (
            "background-color: #101418; border: 1px solid #202428",
            &[("HEX", "#101418"), ("HEX", "#202428")],
        ),
        ("fill=\"#101418\"", &[("HEX", "#101418")]),
        ("La couleur du bouton, ticket #303", &[("Ticket", "#303")]),
        // Adresses.
        (
            "10.0.0.1:8080 fe80::1 std::fs 10:00:01",
            &[("IP", "10.0.0.1"), ("IP", "fe80::1")],
        ),
        (
            "https://exemple.net/a?b=1 contact@exemple.be",
            &[
                ("URL", "https://exemple.net/a?b=1"),
                ("Email", "contact@exemple.be"),
            ],
        ),
    ];
    let mut erreurs = vec![];
    for (texte, attendu) in cas {
        // Un moteur donne des mots, un autre la ligne entière.
        let mut x = 0;
        let mots: Vec<_> = texte
            .split(' ')
            .map(|m| {
                let c = (x, 10, m);
                x += m.chars().count() as u32 * 8 + 8;
                c
            })
            .collect();
        for p in [page(&mots), page(&[(0, 10, texte)])] {
            let g = p.donnees();
            let lu: Vec<_> = g
                .lignes
                .iter()
                .map(|r| (r[0].valeur.as_str(), r[1].valeur.as_str()))
                .collect();
            if lu != *attendu {
                erreurs.push(format!("{texte}\n    {lu:?}"));
            }
        }
    }
    assert!(
        erreurs.is_empty(),
        "{} lectures fausses sur {} :\n{}",
        erreurs.len(),
        cas.len() * 2,
        erreurs.join("\n")
    );
}
/// « 192.168.1.20 » dont un masque cache le zéro reste une IP valable, mais fausse.
#[test]
fn une_donnee_coupee_par_un_masque_n_est_jamais_complete() {
    let lignes = [(0, 10, "192.168.1.2"), (0, 40, "PROJ-1284")];
    // Le premier masque coupe l'adresse ; un blanc sépare le second du ticket.
    let p = page_masquee(&lignes, vec![z(89, 10, 60), z(78, 40, 60)]);
    let g = p.donnees();
    assert_eq!(g.lignes[0][1].alerte, Some(Alerte::Masque), "{}", g.texte());
    assert_eq!(g.lignes[1][1].valeur, "PROJ-1284");
    assert_eq!(g.alertes().count(), 1);
}
/// Un masque qui laisse moins qu'une espace coupe le mot. L'espace est celle de la page : large
/// en chasse fixe, étroite dans une police ordinaire.
#[test]
fn le_blanc_devant_un_masque_se_compare_aux_espaces_de_la_page() {
    for (espace, blanc, coupee) in [(12, 8, true), (12, 11, false), (4, 2, true), (4, 4, false)] {
        let debut = 32 + espace;
        let fin = debut + 8 * 8;
        let lignes = [(0, 10, "Hote"), (debut, 10, "10.0.0.1")];
        let p = page_masquee(&lignes, vec![z(fin + blanc, 10, 60)]);
        let g = p.donnees();
        let alerte = coupee.then_some(Alerte::Masque);
        assert_eq!(g.lignes[0][1].alerte, alerte, "{blanc} sur {espace}");
    }
}
/// Le moteur ne lit pas la lettre qu'un masque entame, ni parfois sa voisine : leur encre dit
/// encore que la valeur continuait. Après une espace, c'est un autre mot.
#[test]
fn le_reste_d_une_lettre_masquee_prolonge_le_masque() {
    // « /etc/hosts.secret » : le moteur s'arrête à « hos ».
    let valeur = |x: u32| LigneLue {
        cadre: [x as f32, 10., 64., 12.],
        texte: "/etc/hos".into(),
        mots: vec![],
    };
    for (encre, masque, coupee) in [
        // À droite : deux restes serrés contre la valeur, puis les mêmes après une espace.
        ([(166, 172), (174, 178)], z(178, 10, 60), true),
        ([(170, 176), (178, 182)], z(182, 10, 60), false),
        // À gauche.
        ([(82, 86), (88, 98)], z(20, 10, 62), true),
        ([(74, 80), (82, 94)], z(20, 10, 54), false),
    ] {
        let mut octets = vec![255; 700 * 300 * 4];
        for (debut, fin) in encre {
            for (x, y) in (debut..fin).flat_map(|x| (12..20).map(move |y| (x, y))) {
                octets[(y * 700 + x) * 4..][..3].fill(20);
            }
        }
        let s = Source {
            image: ImageRvba::new(700, 300, octets).unwrap(),
            masques: vec![masque],
            empreinte: String::new(),
        };
        let g = Page::lire(&s, vec![valeur(100)]).donnees();
        let alerte = coupee.then_some(Alerte::Masque);
        assert_eq!(g.lignes[0][1].alerte, alerte, "{encre:?}");
    }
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
/// « 12 480,00 € » dont un masque cache une partie ne vaut pas « 12 ».
#[test]
fn un_montant_en_partie_masque_n_est_jamais_complet() {
    let lignes = [
        (20, 80, "Total"),
        (72, 80, "TTC"),
        (230, 80, "12"),
        (254, 80, "480,00"),
        (306, 80, "€"),
    ];
    // La fin entière ; puis un masque qui n'entame que les centimes.
    for masque in [z(252, 80, 70), z(290, 80, 32)] {
        let p = page_masquee(&lignes, vec![masque]);
        let g = modele(montant()).appliquer(&p);
        assert_eq!(g.lignes[0][0].alerte, Some(Alerte::Masque), "{}", g.texte());
        assert!(g.texte().is_empty());
        // Une zone fixe qui s'arrête avant le masque lit les mêmes mots.
        let mut c = montant();
        c.position = Position::Fixe;
        c.zone = Some(z(226, 80, 60));
        let g = modele(c).appliquer(&p);
        assert_eq!(g.lignes[0][0].alerte, Some(Alerte::Masque), "{}", g.texte());
    }
}
#[test]
fn un_masque_voisin_ne_cache_pas_une_valeur_complete() {
    let lignes = [
        (20, 50, "Commande"),
        (230, 50, "48213"),
        (20, 80, "Total"),
        (72, 80, "TTC"),
        (230, 80, "12"),
        (254, 80, "480,00"),
        (306, 80, "€"),
        (400, 80, "IBAN"),
    ];
    // La rangée du dessus, et une autre information plus loin sur la rangée.
    let p = page_masquee(&lignes, vec![z(226, 48, 60), z(440, 80, 120)]);
    let g = modele(montant()).appliquer(&p);
    assert_eq!(g.texte(), "12480.00");
    assert_eq!(g.alertes().count(), 0);
}
#[test]
fn une_cellule_en_partie_masquee_n_est_jamais_complete() {
    let lignes = [
        (5, 30, "Produit"),
        (120, 30, "Prix"),
        (260, 30, "Solde"),
        (5, 60, "Vis"),
        (120, 60, "12"),
        (144, 60, "480,00"),
        (260, 60, "40"),
    ];
    // La fin, le début, puis les centimes seuls.
    for masque in [z(142, 60, 54), z(118, 60, 20), z(180, 60, 14)] {
        let g = page_masquee(&lignes, vec![masque]).tableau();
        assert_eq!(g.lignes[1][1].alerte, Some(Alerte::Masque), "{}", g.texte());
        assert!(g.lignes[1][1].valeur.is_empty());
        assert_eq!(g.lignes[1][0].valeur, "Vis");
        assert_eq!(g.lignes[1][2].valeur, "40");
        assert_eq!(g.alertes().count(), 1);
    }
}
#[test]
fn une_colonne_masquee_ne_cache_pas_sa_voisine() {
    let lignes = [
        (5, 30, "Produit"),
        (100, 30, "Prix"),
        (150, 30, "Solde"),
        (5, 60, "Vis"),
        (100, 60, "12,5"),
        (150, 60, "40"),
        (5, 90, "Clou"),
        (100, 90, "3,10"),
        (150, 90, "52"),
    ];
    // Le masque déborde de six pixels sur le blanc qui sépare les colonnes.
    let g = page_masquee(&lignes, vec![z(144, 60, 40)]).tableau();
    assert_eq!(g.lignes[1][1].valeur, "12,5");
    assert_eq!(
        g.alertes().collect::<Vec<_>>(),
        [(1, 2, Alerte::Masque)],
        "{}",
        g.texte()
    );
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
