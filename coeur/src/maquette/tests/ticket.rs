//! Le ticket et le commentaire : proposés d'après les retouches actives, modifiables, et dans
//! la langue demandée.
use super::*;

fn libelle(texte: &str) -> Operation {
    let mut o = Operation::nouvelle(Action::Libelle, zone(20, 10, 56, 36));
    o.destination = zone(20, 10, 130, 36);
    o.texte = texte.into();
    o.taille = 10;
    o
}
fn avec(operations: Vec<Operation>) -> EtatPrive {
    EtatPrive {
        operations,
        ..Default::default()
    }
}
fn textes(d: &Dossier) -> String {
    let md = d.fichiers.iter().find(|f| f.nom.ends_with(".md")).unwrap();
    String::from_utf8(md.octets.clone()).unwrap()
}
fn approuve(s: &Scene, e: EtatPrive) -> Projet {
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(e);
    p.valider(0, s).unwrap();
    p
}

/// Critère 126.3 : le titre et le descriptif viennent des retouches actives, avec le nouveau
/// libellé.
#[test]
fn le_ticket_se_propose_d_apres_les_retouches() {
    let mut e = avec(vec![libelle("Copier le lien\ndu dossier")]);
    assert_eq!(
        e.titre_propose(false),
        "Changer un libellé en « Copier le lien du dossier »"
    );
    assert_eq!(
        e.titre_propose(true),
        "Change a label to “Copier le lien du dossier”"
    );
    let ligne = "Modification du libellé en « Copier le lien du dossier » · (20, 10) · 56 × 36 px \
                 → (20, 10) · 130 × 36 px";
    assert_eq!(e.resume(false), ligne);
    let md = e.markdown(false).unwrap();
    assert!(
        md.starts_with("# Changer un libellé en « Copier le lien du dossier »\n"),
        "{md}"
    );
    assert!(md.contains(&format!("\n- {ligne}\n")), "{md}");
    // Le libellé passe en tête ; un essai désactivé ne compte pas.
    let mut gomme = Operation::nouvelle(Action::Effacer, zone(90, 50, 9, 9));
    e.operations.insert(0, gomme.clone());
    assert_eq!(
        e.titre_propose(false),
        "Changer un libellé en « Copier le lien du dossier », et une autre retouche"
    );
    gomme.active = false;
    e.operations[0] = gomme;
    e.operations[1].active = false;
    assert_eq!(
        (e.titre_propose(false), e.resume(false)),
        Default::default()
    );
}

/// Critère 126.3 : la proposition suit les retouches tant que l'auteur ne l'a pas réécrite.
#[test]
fn le_titre_propose_suit_les_retouches_jusqu_a_la_main_de_l_auteur() {
    let changer = |avant: &EtatPrive, f: &dyn Fn(&mut EtatPrive)| {
        let mut e = avant.clone();
        f(&mut e);
        e.suivre(avant, false);
        e
    };
    let vide = EtatPrive::default();
    let e = changer(&vide, &|e| e.operations = vec![libelle("Copier")]);
    assert_eq!(e.titre, "Changer un libellé en « Copier »");
    let e = changer(&e, &|e| e.operations[0].texte = "Partager".into());
    assert_eq!(e.titre, "Changer un libellé en « Partager »");
    let ecrit = changer(&e, &|e| e.titre = "Bouton peu clair".into());
    let e = changer(&ecrit, &|e| e.operations[0].texte = "Envoyer".into());
    assert_eq!(e.titre, "Bouton peu clair");
    // Un titre effacé le reste : la sortie, elle, garde la proposition.
    let efface = changer(&e, &|e| e.titre.clear());
    let e = changer(&efface, &|e| e.operations[0].texte = "Copier".into());
    assert_eq!(e.titre, "");
    assert!(
        e.markdown(false)
            .unwrap()
            .starts_with("# Changer un libellé en « Copier »\n")
    );
}

/// Critère 126.3 : le descriptif réécrit remplace la liste ; ce qu'il contient reste du texte.
#[test]
fn le_descriptif_reecrit_remplace_la_liste_et_se_verifie() {
    let s = scene(None);
    let mut e = avec(vec![libelle("Copier le lien")]);
    e.descriptif = Some("Le bouton dit *ce qu’il copie*\n\nIl s’élargit".into());
    let md = e.markdown(false).unwrap();
    assert!(
        md.contains("\n- Le bouton dit \\*ce qu’il copie\\*\n- Il s’élargit\n"),
        "{md}"
    );
    assert!(!md.contains("56 × 36"), "{md}");
    e.descriptif = Some("prenom@example.org".into());
    assert_eq!(e.markdown(false), Err(Refus::Confidentiel));
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(e);
    assert_eq!(p.valider(0, &s), Err(Refus::Confidentiel));
    assert_eq!(p.ecrire(), Err(Refus::Confidentiel));
    // Un projet d'avant ce champ garde sa forme, donc son accord.
    let json = serde_json::to_string(&avec(vec![])).unwrap();
    assert!(!json.contains("descriptif"), "{json}");
}

/// Critère 27.2 : l'application en anglais écrit un ticket en anglais, images comprises.
#[test]
fn le_ticket_et_ses_images_suivent_la_langue() {
    let s = scene(None);
    let e = avec(vec![libelle("Copy link")]);
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(e);
    p.valider(0, &s).unwrap();
    let produire = |mode, en| {
        p.produire(1, &s, mode, Some(&s), &Regles::default(), en)
            .unwrap()
    };
    let (fr, en) = (
        produire(Sortie::Ticket, false),
        produire(Sortie::Ticket, true),
    );
    let md = textes(&en);
    for attendu in [
        "# Change a label to “Copy link”",
        "## Observed",
        "## Proposed",
        "- Label changed to “Copy link” · (20, 10) · 56 × 36 px",
        "Source not verified. Functional behaviour still needs testing.",
    ] {
        assert!(md.contains(attendu), "{attendu} : {md}");
    }
    for i in [0, 1] {
        assert_eq!(fr.fichiers[i].nom, en.fichiers[i].nom);
        assert_ne!(fr.fichiers[i].octets, en.fichiers[i].octets, "{i}");
    }
    let (fr, en) = (
        produire(Sortie::Controle, false),
        produire(Sortie::Controle, true),
    );
    assert_ne!(fr.fichiers[2].octets, en.fichiers[2].octets);
    let (fr, en) = (textes(&fr), textes(&en));
    assert!(
        fr.contains("- Écart · 1 (20, 10) · différent de la proposition\n"),
        "{fr}"
    );
    assert!(
        en.contains("- Difference · 1 (20, 10) · different from the proposal\n"),
        "{en}"
    );
    assert!(en.contains("![New screenshot](nouvelle.png)"), "{en}");
    for mot in ["Écart", "Observé", "Contrôle", "fonctionnel"] {
        assert!(!en.contains(mot), "{mot} : {en}");
    }
}

/// Critère 127.5 : le commentaire dit chaque motif en toutes lettres, et le contrôle des
/// données sensibles passe sur son texte entier sans l'arrêter à tort.
#[test]
fn le_commentaire_se_lit_et_se_controle_en_entier() {
    let motifs = [
        "calage_incertain",
        "hors_champ",
        "zone_ignoree",
        "zone_protegee",
        "contexte_different",
        "sans_repere",
        "aucun_changement_visible",
        "rendu_attendu",
        "pixels_differents",
    ];
    let c = Controle {
        criteres: motifs
            .iter()
            .enumerate()
            .map(|(i, motif)| Constat {
                operation: i + 1,
                zone: zone(1040, 420, 96, 44),
                verdict: Verdict::NonVerifie,
                motif,
            })
            .collect(),
    };
    for en in [false, true] {
        let s = c.commentaire(en);
        assert!(!Operation::texte_sensible(&s), "{s}");
        for m in motifs {
            assert!(
                !s.contains(m) && !s.contains(&m.replace('_', " ")) || m == "rendu_attendu",
                "{m} : {s}"
            );
        }
        assert!(Operation::texte_sensible(&format!(
            "{s}\nÉcrire à prenom@example.org"
        )));
    }
}

/// Critère 125.5 : un masque ajouté ailleurs n'enferme pas le travail. Les variantes
/// s'ouvrent, à revoir, et l'opération qui touche une zone protégée se signale.
#[test]
fn un_projet_se_rattache_au_document_dont_la_protection_a_change() {
    let s = scene(None);
    let mut p = approuve(&s, gomme());
    let autre = p.dupliquer(0).unwrap();
    let mut e = gomme();
    e.operations[0].action = Action::Deplacer;
    e.operations[0].destination.x = 92;
    p.variantes[autre].modifier(e);
    p.valider(autre, &s).unwrap();
    // Rien n'a changé : rien à revoir.
    assert_eq!(p.rattacher(&s), Ok(None));
    assert!(p.variantes.iter().all(|v| v.etat().accord.is_some()));

    // Le masque couvre la destination de la seconde variante.
    let protegee = scene(Some(zone(100, 20, 8, 8)));
    assert_eq!(p.verifier(protegee.document()), Err(Refus::Protection));
    assert_eq!(p.rattacher(&protegee), Ok(Some(vec![1, 2])));
    assert_eq!(p.verifier(protegee.document()), Ok(()));
    for v in &p.variantes {
        assert!(v.historique.iter().all(|e| e.accord.is_none()));
        let r = p.produire(
            v.id,
            &protegee,
            Sortie::Ticket,
            None,
            &Regles::default(),
            false,
        );
        assert!(r.is_err());
    }
    assert!(protegee.permet(&p.variantes[0].etat().operations[0]));
    assert!(!protegee.permet(&p.variantes[1].etat().operations[0]));
    assert_eq!(p.valider(0, &protegee), Ok(()));
    assert_eq!(p.valider(1, &protegee), Err(Refus::Protection));

    // Une autre image reste une autre image.
    let etrangere = charger(
        ImageRvba::new(160, 80, vec![255; 160 * 80 * 4]).unwrap(),
        None,
    );
    assert_eq!(p.rattacher(&etrangere), Err(Refus::Source));
}

/// Un numéro que la 1.0.2 ne relevait pas fermait tout le projet, le jour où on l'a relevé, même
/// dans un pas d'annulation. Le projet s'ouvre ; ni le ticket ni le fichier ne portent le numéro.
#[test]
fn un_projet_s_ouvre_meme_si_un_texte_se_releve_depuis() {
    let s = scene(None);
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(avec(vec![libelle("02/123.45.67")]));
    let brut = |p: &Projet| serde_json::to_string(p).unwrap();
    let mut lu = Projet::lire(&brut(&p)).unwrap();
    assert_eq!(s.rendre(lu.variantes[0].etat(), false), Err(Refus::Libelle));
    assert_eq!(lu.ecrire(), Err(Refus::Confidentiel));
    lu.variantes[0].modifier(avec(vec![libelle("Appeler")]));
    let ecrit = lu.ecrire().unwrap();
    assert!(!ecrit.contains("123.45.67"), "{ecrit}");
    // Le pas retiré ne décale pas l'état courant.
    let mut relu = Projet::lire(&ecrit).unwrap();
    assert_eq!(relu.variantes[0].etat().operations[0].texte, "Appeler");
    relu.variantes[0].annuler();
    assert!(relu.variantes[0].etat().operations.is_empty());
    let nommer = |nom: &str| {
        let mut p = Projet::nouveau(s.document());
        p.variantes[0].nom = nom.into();
        Projet::lire(&brut(&p)).unwrap().ecrire().map(drop)
    };
    assert_eq!(nommer("02/123.45.67"), Err(Refus::Confidentiel));
    assert_eq!(nommer("Appeler"), Ok(()));
}

/// La 1.0.2 a publié la version 1, sans descriptif : un fichier qui en porte un le dit.
#[test]
fn seul_un_projet_avec_descriptif_change_de_version() {
    let s = scene(None);
    let mut p = Projet::nouveau(s.document());
    let version = |p: &Projet| {
        let texte = p.ecrire().unwrap();
        let v: serde_json::Value = serde_json::from_str(&texte).unwrap();
        assert!(Projet::lire(&texte).is_ok());
        v["version"].as_u64().unwrap()
    };
    p.variantes[0].modifier(gomme());
    p.valider(0, &s).unwrap();
    assert_eq!(version(&p), 1);
    let mut e = gomme();
    e.descriptif = Some("Le bouton disparaît".into());
    p.variantes[0].modifier(e);
    assert_eq!(version(&p), 2);
    // L'accord d'une variante sans descriptif reste celui de la 1.0.2.
    p.valider(0, &s).unwrap();
    let relu = Projet::lire(&p.ecrire().unwrap()).unwrap();
    assert!(relu.variantes[0].etat().accord.is_some());
}
