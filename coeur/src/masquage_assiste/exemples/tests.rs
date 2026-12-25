use super::*;
use crate::{Couleur, Graisse, instant::annoter_direct};
#[test]
fn un_libelle_ne_doit_pas_emporter_le_prenom_et_laisser_le_nom() {
    let essais = [
        ("Compte de Camille Roy", "Camille Roy"),
        ("Contacter Noe Vidal", "Noe Vidal"),
        ("Contact noé vidal.", "noé vidal"),
        ("Client Camille Roy", "Camille Roy"),
    ];
    let emails = relever("noe.vidal@example.org · camille.roy@example.org");
    for (s, nom) in essais {
        let m = relever(s);
        let d = Connus::de(m.iter().chain(&emails).map(|m| &m.donnee));
        let x = d.mentions(s);
        assert_eq!(x.len(), 1, "{x:?}");
        assert_eq!(x[0].donnee.valeur, nom);
        assert_eq!(x[0].donnee.nature, Nature::Nom);
    }
    assert_eq!(
        relever("Contacter Noe Vidal")[0].donnee.valeur,
        "Contacter Noe Vidal"
    )
}
#[test]
fn six_familles_et_secrets_dans_le_texte() {
    for (nature, s) in [
        (Nature::Nom, "Léa Martin"),
        (Nature::Courriel, "lea.martin@example.org"),
        (Nature::Telephone, "+33 6 22 33 44 55"),
        (Nature::Adresse, "14 rue des Lilas"),
        (Nature::Adresse, "25 Plum Street"),
        (Nature::Reference, "FAC-1234"),
        (Nature::Identifiant, "@lucas"),
        (Nature::Identifiant, "ID:lucas"),
        (Nature::Secret, "192.168.10.17"),
    ] {
        let m = relever(s);
        assert_eq!(m.len(), 1, "{s} {m:?}");
        assert_eq!(m[0].donnee.nature, nature, "{s}");
        assert_eq!(m[0].donnee.valeur, s)
    }
}
#[test]
fn meme_identite_et_initiales_ambigues() {
    let m = relever(
        "Léa Martin · lea.martin@example.org · Louis Martin · louis.martin@example.org · L. Martin",
    );
    let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
    assert_eq!(d.entites().len(), 2, "{m:?}");
    assert_eq!(d.automatique(&m[0].donnee), Some(0));
    assert_eq!(d.automatique(&m[1].donnee), Some(0));
    assert_eq!(d.automatique(&m[2].donnee), Some(1));
    assert_eq!(d.candidats(&m[4].donnee), vec![0, 1]);
    assert_eq!(d.automatique(&m[4].donnee), None);
    assert_eq!(d.exemple(0, Nature::Nom, 0), "Camille Roy");
    assert_eq!(d.exemple(0, Nature::Courriel, 0), "camille.roy@example.org");
    assert_ne!(d.exemple(1, Nature::Nom, 0), d.exemple(1, Nature::Nom, 1));
}
#[test]
fn une_identite_presente_dans_la_source_est_exclue_meme_avec_un_suffixe() {
    let m = relever("Camille Roy · camille.roy@example.org · Noé Vidal · noe.vidal@example.org");
    let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
    for graine in 0..300 {
        let nom = d.exemple(0, Nature::Nom, graine);
        let mail = d.exemple(0, Nature::Courriel, graine);
        assert!(!d.contient_une_valeur(&nom), "{nom}");
        assert!(!d.contient_une_valeur(&mail), "{mail}");
        assert_eq!(cle(&nom), cle(mail.split('@').next().unwrap()));
        assert_ne!(nom, d.exemple(1, Nature::Nom, graine));
    }
}
#[test]
fn un_homonyme_ne_choisit_pas_le_premier_courriel() {
    let m = relever("Camille Roy · camille.roy@example.org · camille.roy@example.com");
    let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
    assert_eq!(d.candidats(&m[0].donnee).len(), 2);
    assert_ne!(d.exemple(0, Nature::Nom, 0), "Camille Roy");
    assert_ne!(d.exemple(0, Nature::Courriel, 0), "camille.roy@example.org");
}
#[test]
fn couverture_par_mots_et_doute_du_moteur() {
    use crate::MotLu;
    let i = ImageRvba::new(280, 40, [240; 4].repeat(280 * 40)).unwrap();
    let ligne = LigneLue {
        texte: String::new(),
        cadre: [0., 0., 270., 36.],
        mots: ["pour", "Léa", "Martin"]
            .into_iter()
            .enumerate()
            .map(|(i, s)| MotLu {
                texte: s.into(),
                confiance: Some(if i == 1 { 43 } else { 99 }),
                cadre: [10. + 80. * i as f32, 6., 66., 24.],
            })
            .collect(),
    };
    let z = reperer(&i, &[ligne]);
    assert_eq!(z.len(), 1);
    assert!(z[0].doute);
    assert!(z[0].rect.x > 70 && z[0].rect.x <= 90 && z[0].rect.x + z[0].rect.largeur >= 236);
}
#[test]
fn le_fond_uni_recoit_le_libelle_et_le_fond_complexe_reste_opaque() {
    let r = RectPx {
        x: 4,
        y: 4,
        largeur: 143,
        hauteur: 32,
    };
    let fabriquer = |simple: bool| {
        let mut pixels = [236, 244, 251, 255].repeat(300 * 60);
        for y in 8..32 {
            for x in 12..145 {
                let a = (y * 300 + x) * 4;
                if !simple || x % 6 == 0 {
                    pixels[a..a + 4].copy_from_slice(&[21, 50, 80, 255]);
                }
            }
        }
        let i = ImageRvba::new(300, 60, pixels).unwrap();
        couvrir(&i, r, "", "Camille", false)
    };
    let a = fabriquer(true);
    assert_eq!(a.pixel(132, 17), [236, 244, 251, 255]);
    assert!((4..36).any(|y| (4..108).any(|x| a.pixel(x, y)[0] < 80)));
    let b = fabriquer(false);
    assert_eq!(b.pixel(132, 17), [21, 26, 42, 255]);
}
fn couvrir(i: &ImageRvba, rect: RectPx, lu: &str, libelle: &str, role: bool) -> ImageRvba {
    let zone = Remplacement {
        rect,
        lu,
        libelle: libelle.into(),
        role,
    };
    composer(i, &[zone], "Données d’exemple").unwrap()
}
/// « Jean Martin » écrit en normal ou en gras, remplacé par un même libellé : la graisse du
/// libellé se lit à son encre, comparée à celle du libellé dessiné dans l'autre graisse.
#[test]
fn le_libelle_reprend_la_graisse_du_texte_couvert() {
    let encre = |i: &ImageRvba, r: RectPx| -> f32 {
        let fond = i.pixel(r.x, r.y);
        let v: Vec<f32> = (r.y..r.y + r.hauteur)
            .flat_map(|y| (r.x..r.x + r.largeur).map(move |x| (x, y)))
            .map(|(x, y)| {
                (0..3)
                    .map(|k| f32::from(i.pixel(x, y)[k].abs_diff(fond[k])))
                    .sum()
            })
            .collect();
        v.iter().sum::<f32>() / v.iter().copied().fold(1., f32::max)
    };
    for lu in ["Jean Martin", "LILI MILL", "anna moore", "0475 12 34 56"] {
        for (fond, c) in [
            ([255, 255, 255, 255], Couleur::opaque(20, 20, 20)),
            ([255, 255, 255, 255], Couleur::opaque(110, 110, 110)),
            ([24, 24, 27, 255], Couleur::opaque(235, 235, 235)),
            ([37, 99, 235, 255], Couleur::opaque(255, 255, 255)),
        ] {
            for taille in [13., 16., 20., 24., 32.] {
                let [normal, gras] = [Graisse::Normale, Graisse::Grasse].map(|g| {
                    let a = texte(20., 15., lu, taille, c, g);
                    let b = a.boite().unwrap();
                    let r = RectPx {
                        x: b.x as u32 - 3,
                        y: b.y as u32 - 2,
                        largeur: 330,
                        hauteur: b.hauteur as u32 + 5,
                    };
                    let i = ImageRvba::new(400, 70, fond.repeat(400 * 70)).unwrap();
                    let i = annoter_direct(&i, &[a]).unwrap();
                    encre(&couvrir(&i, r, lu, "Camille Roy", false), r)
                });
                assert!(
                    normal * 1.15 < gras,
                    "{lu} {taille} px sur {fond:?} : {normal} {gras}"
                );
            }
        }
    }
}
#[test]
fn une_zone_opaque_detruit_aussi_les_canaux_invisibles() {
    let r = RectPx {
        x: 4,
        y: 4,
        largeur: 18,
        hauteur: 12,
    };
    let resultat = |couleur| {
        let mut i = [242, 240, 255, 255].repeat(400 * 80);
        for y in 4..16 {
            for x in 4..22 {
                let k = (y * 400 + x) * 4;
                i[k..k + 4].copy_from_slice(couleur)
            }
        }
        let i = ImageRvba::new(400, 80, i).unwrap();
        couvrir(&i, r, "", "un libellé qui ne tient pas", true)
    };
    let a = resultat(&[102, 35, 90, 0]);
    let b = resultat(&[230, 15, 20, 255]);
    assert_eq!(a.octets(), b.octets());
    assert_eq!(a.pixel(7, 7), [21, 26, 42, 255]);
    assert_eq!(a.hauteur(), 112);
    let reprise = composer(&a, &[], "Données d’exemple").unwrap();
    assert_eq!(a.hauteur(), reprise.hauteur());
    assert_eq!(a.octets(), reprise.octets());
    assert!(a.octets()[400 * 80 * 4..].contains(&255))
}

/// Une série comme l'atelier la lit : tout relever, puis tout relire avec ce qui est connu.
fn serie(textes: &[&str]) -> (Dictionnaire, Vec<Vec<Mention>>) {
    let brut: Vec<_> = textes.iter().flat_map(|t| relever(t)).collect();
    let connus = Connus::de(brut.iter().map(|m| &m.donnee));
    let mentions: Vec<_> = textes.iter().map(|t| connus.mentions(t)).collect();
    let d = Dictionnaire::nouveau(mentions.iter().flatten().map(|m| &m.donnee));
    (d, mentions)
}
/// Le dernier texte de la série, une fois corrigé. `[?]` : à choisir, rien n'est deviné.
fn corrige(textes: &[&str]) -> String {
    let (d, mentions) = serie(textes);
    let mut s = textes.last().unwrap().to_string();
    for m in mentions.last().unwrap().iter().rev() {
        let v = d
            .automatique(&m.donnee)
            .map(|i| d.exemple(i, m.donnee.nature, 0));
        s.replace_range(m.plage.clone(), v.as_deref().unwrap_or("[?]"));
    }
    s
}
const JEAN: &str = "Jean Martin · jean.martin@acme.be";
const JEANNE: &str = "Jeanne Martin · jeanne.martin@acme.be";

#[test]
fn une_personne_connue_se_retrouve_sous_son_identifiant() {
    for (texte, attendu) in [
        ("voir jean.martin", "voir camille.roy"),
        ("Compte jean_martin bloqué", "Compte camille.roy bloqué"),
        (
            "https://acme.be/u/jean.martin",
            "https://acme.be/u/camille.roy",
        ),
        ("/home/jean.martin/x", "/home/camille.roy/x"),
        (
            r"C:\Users\jean.martin\Bureau",
            r"C:\Users\camille.roy\Bureau",
        ),
        ("photo_jean_martin.png", "photo_camille.roy.png"),
        ("login jeanmartin", "login camille.roy"),
        ("@jean.martin a répondu", "@camille.roy a répondu"),
        ("Session JMARTIN", "Session camille.roy"),
        ("jean.martin2 est pris", "[?] est pris"),
        // Un courriel en fin de phrase reste un courriel.
        (
            "Écrire à jean.martin@acme.be.",
            "Écrire à camille.roy@example.org.",
        ),
    ] {
        assert_eq!(corrige(&[JEAN, texte]), attendu);
    }
}
#[test]
fn le_nom_en_premier_designe_la_meme_personne() {
    for texte in [
        "Martin, Jean",
        "Martin Jean",
        "MARTIN Jean",
        "MARTIN, JEAN",
        "martin.jean",
    ] {
        let (d, mentions) = serie(&[JEAN, texte]);
        assert_eq!(d.entites().len(), 1, "{texte} {:?}", d.entites());
        assert_eq!(mentions[1].len(), 1, "{texte}");
        assert_eq!(mentions[1][0].donnee.valeur, texte);
        assert_eq!(d.automatique(&mentions[1][0].donnee), Some(0), "{texte}");
    }
    // Sans courriel non plus, et avec un nom de plusieurs mots.
    assert_eq!(
        corrige(&["Luc De Smet a payé", "De Smet, Luc"]),
        corrige(&["Luc De Smet a payé", "Luc De Smet"]),
    );
}
/// Le cas de l'audit : cette légende passait dans le guide privé avec `jean.martin`.
#[test]
fn une_legende_corrigee_ne_garde_aucune_ecriture_d_une_personne_connue() {
    let legende =
        "Jeanne Martin relance J. Martin, voir jean.martin@acme.be ou jean.martin. Martin, Jean ?";
    assert_eq!(
        corrige(&[JEAN, JEANNE, legende]),
        "Noé Vidal relance [?], voir camille.roy@example.org ou camille.roy. Camille Roy ?"
    );
}
#[test]
fn un_morceau_de_nom_se_signale_sans_choisir_la_personne() {
    for (texte, attendu) in [
        ("Martin conteste", "[?] conteste"),
        ("Le dossier de Jean", "Le dossier de [?]"),
        ("Jean, Martin et Paul", "[?], [?] et Paul"),
        ("Bonjour Jean", "Bonjour [?]"),
        ("Validé par J.M.", "Validé par [?]"),
        ("PC-MARTIN", "PC-[?]"),
        ("/home/martin/x", "/home/[?]/x"),
        ("Jean M. a relancé", "Camille Roy a relancé"),
        ("jmartin", "camille.roy"),
    ] {
        assert_eq!(corrige(&[JEAN, texte]), attendu, "{texte}");
    }
    // Deux personnes possibles : l'abrégé ne choisit plus.
    for texte in ["J Martin", "jmartin", "Martin J."] {
        let (d, m) = serie(&[JEAN, JEANNE, texte]);
        assert_eq!(d.candidats(&m[2][0].donnee), [0, 1], "{texte}");
        assert_eq!(d.automatique(&m[2][0].donnee), None, "{texte}");
    }
}
/// Le morceau connu ne doit pas faire apparaître ce qui l'entoure.
#[test]
fn un_morceau_connu_ne_decouvre_pas_le_prenom_d_un_autre() {
    let (_, m) = serie(&[JEAN, "Paul Martin et Jean-Luc Peeters"]);
    let lus: Vec<_> = m[1].iter().map(|m| m.donnee.valeur.as_str()).collect();
    assert_eq!(lus, ["Paul Martin", "Jean-Luc Peeters"]);
    let (_, m) = serie(&[JEAN, "Jean-Luc et la rue Saint-Martin"]);
    assert!(m[1].is_empty(), "{:?}", m[1]);
    let (_, m) = serie(&["An Peeters", "Nguyễn Văn An", "An Peeters"]);
    assert_eq!(m[1][0].donnee.valeur, "Nguyễn Văn An");
    assert_eq!(m[2][0].donnee.valeur, "An Peeters");
}
#[test]
fn un_accent_ne_separe_pas_un_nom_de_son_courriel() {
    for nom in ["José Muñoz", "Jose Munoz", "Jose\u{301} Mun\u{303}oz"] {
        let (d, m) = serie(&["jose.munoz@acme.be", nom]);
        assert_eq!(m[1][0].donnee.valeur, nom);
        assert_eq!(d.automatique(&m[1][0].donnee), Some(0), "{nom:?}");
    }
}
#[test]
fn une_civilite_n_est_pas_l_initiale_d_un_prenom() {
    for texte in [
        "M. Dupont conteste",
        "M Dupont conteste",
        "Mme Dupont conteste",
        "Monsieur Dupont conteste",
        "Dr. Dupont conteste",
    ] {
        let (d, m) = serie(&["Marie Dupont a payé", texte]);
        assert_eq!(d.entites().len(), 1, "{texte} {:?}", d.entites());
        let v = &m[1][0].donnee;
        assert_eq!(d.candidats(v), [0], "{texte}");
        assert_eq!(d.automatique(v), None, "{texte}");
    }
    // Sans autre Dupont, les deux civilités font deux personnes, sous une seule écriture.
    let (d, m) = serie(&[
        "Mme Peeters",
        "Monsieur Peeters",
        "Madame Peeters",
        "Mevr. Maes",
    ]);
    let choix: Vec<_> = m.iter().map(|m| d.automatique(&m[0].donnee)).collect();
    assert_eq!(choix, [Some(0), Some(1), Some(0), Some(2)]);
    // Une civilité devant un nom entier ne crée pas une personne de plus.
    let (d, _) = serie(&["Léa Martin", "Mme Léa Martin", "Contacter Mme Léa Martin"]);
    assert_eq!(d.entites().len(), 1, "{:?}", d.entites());
    // Une vraie initiale garde son choix quand une seule personne répond.
    let (d, m) = serie(&["Léa Martin", "L. Martin"]);
    assert_eq!(d.automatique(&m[1][0].donnee), Some(0));
}
/// Donner « Camille Roy » à Paul Roy laisserait son nom lisible.
#[test]
fn un_nom_d_exemple_ne_reprend_ni_le_nom_ni_le_prenom_d_une_personne_reelle() {
    let (d, _) = serie(&["Paul Roy · Camille Dupont · Mme Vidal"]);
    for i in 0..3 {
        for graine in 0..200 {
            let nom = d.exemple(i, Nature::Nom, graine);
            for connu in ["Roy", "Camille", "Vidal"] {
                assert!(!nom.contains(connu), "{nom}");
            }
        }
    }
}
/// Vingt-six textes, dont dix sans donnée personnelle : la détection plus large se mesure
/// aussi à ce qu'elle laisse tranquille.
#[test]
fn formes_belges_courantes_et_textes_sans_donnee() {
    use Nature::*;
    let essais: [(&str, &[(Nature, &str)]); 26] = [
        (
            "Rue de la Loi 16, 1000 Bruxelles",
            &[(Adresse, "Rue de la Loi 16, 1000 Bruxelles")],
        ),
        (
            "Adresse : Avenue Louise 231 bte 4, 1050 Ixelles",
            &[(Adresse, "Avenue Louise 231 bte 4, 1050 Ixelles")],
        ),
        (
            "Livraison Chaussée de Wavre 12A, 7100 La Louvière",
            &[(Adresse, "Chaussée de Wavre 12A, 7100 La Louvière")],
        ),
        (
            "rue de l’Église 5 à Namur",
            &[(Adresse, "rue de l’Église 5")],
        ),
        (
            "Kerkstraat 12, 9000 Gent",
            &[(Adresse, "Kerkstraat 12, 9000 Gent")],
        ),
        (
            "Grote Markt 1, B-2000 Antwerpen",
            &[(Adresse, "Grote Markt 1, B-2000 Antwerpen")],
        ),
        (
            "Jean Dupont Rue Haute 3",
            &[(Nom, "Jean Dupont"), (Adresse, "Rue Haute 3")],
        ),
        (
            "16 rue de la Loi, 1000 Bruxelles",
            &[(Adresse, "16 rue de la Loi, 1000 Bruxelles")],
        ),
        ("GSM 0475/12.34.56", &[(Telephone, "0475/12.34.56")]),
        (
            "Tél. 02/123.45.67 ou 010/12 34 56",
            &[(Telephone, "02/123.45.67"), (Telephone, "010/12 34 56")],
        ),
        ("+32 475/12.34.56", &[(Telephone, "+32 475/12.34.56")]),
        ("Karel van der Meer relance", &[(Nom, "Karel van der Meer")]),
        (
            "Anne-Sophie Van den Bossche",
            &[(Nom, "Anne-Sophie Van den Bossche")],
        ),
        ("Client Luc De Smet", &[(Nom, "Client Luc De Smet")]),
        (
            "Ana dos Santos et João da Silva",
            &[(Nom, "Ana dos Santos"), (Nom, "João da Silva")],
        ),
        ("Le compte d’Els ten Berge", &[(Nom, "Els ten Berge")]),
        // Rien de personnel.
        ("Total 1 250,00 € le 01/12/2026 à 14h30", &[]),
        ("03/2026 125 dossiers, 02/2026 1250 envois", &[]),
        ("Page 03/12, étape 2 sur 5, version 2.14.1", &[]),
        ("Place disponible 12, cours du jour 5", &[]),
        ("À temps plein 38 heures, route 66", &[]),
        ("La place de marché compte 1200 vendeurs", &[]),
        ("Voir le Guide, puis cocher la case", &[]),
        ("24 places, 3 avenues possibles", &[]),
        ("0475/2026/12 n’est pas un numéro", &[]),
        ("01/12/2026 14 000 200", &[]),
    ];
    for (texte, attendus) in essais {
        let lus = relever(texte);
        let lus: Vec<_> = lus
            .iter()
            .map(|m| (m.donnee.nature, m.donnee.valeur.as_str()))
            .collect();
        assert_eq!(lus, attendus, "{texte}");
    }
}
/// Des libellés d'interface à capitales se lisent comme des noms : c'était déjà le cas. Leurs
/// mots isolés ne doivent pas, en plus, bloquer la série.
#[test]
fn les_libelles_d_une_interface_ne_deviennent_pas_des_doutes() {
    let textes = [
        "Order History",
        "History",
        "Total Amount",
        "Amount due",
        "Dark Mode",
        "Mode",
        "Log In",
        "Login",
        "Release Notes",
        "Notes",
        "Tableau de Bord",
        "Bord",
        "Rapport Annuel",
        "Rapport",
        "Service Clients",
        "Clients",
        "Set Up",
        "setup",
    ];
    let (d, m) = serie(&textes);
    for v in m.iter().flatten() {
        assert!(d.automatique(&v.donnee).is_some(), "{:?}", v.donnee);
    }
    assert_eq!(m.iter().flatten().count(), 9);
}
