use super::*;
fn scene() -> (Projet, Images) {
    let mut p = Projet::default();
    let s = &mut p.actuel;
    let mut pixels = [40, 86, 142, 255].repeat(220 * 120);
    for y in 40..86 {
        for x in 44..101 {
            pixels[4 * (y * 220 + x)] = 235
        }
    }
    let png = crate::encoder_png(&ImageRvba::new(220, 120, pixels).unwrap()).unwrap();
    let source = Source::png(&png).unwrap();
    s.ressources.push(Ressource {
        id: 2,
        chemin: "vue.png".into(),
        langue: None,
        usage: Usage::Capture,
        empreinte: source.empreinte.clone(),
    });
    s.formats = vec![
        Format::nouveau("paysage", 640, 360),
        Format::nouveau("carre", 360, 360),
        Format::nouveau("portrait", 360, 450),
    ];
    s.langues.push("en".into());
    s.charte.marge = 20;
    s.charte.ecart = 12;
    s.charte.titre = 23;
    s.charte.legende = 16;
    s.charte.ombre = 6;
    s.ajouter(
        0,
        Nature::Capture,
        Some(Contenu {
            ressource: Some(2),
            confirme: true,
            ..Default::default()
        }),
    );
    s.ajouter(
        0,
        Nature::Titre,
        Some(Contenu {
            langue: "fr".into(),
            texte: "Réessayer".into(),
            confirme: true,
            ..Default::default()
        }),
    );
    s.pages[0].blocs[1].associer(Contenu {
        langue: "en".into(),
        texte: "Then send it again".into(),
        confirme: true,
        ..Default::default()
    });
    (p, Images::from([(2, Arc::new(source))]))
}
fn valider(s: &mut Composition, i: &Images) {
    for k in s.cles() {
        s.approuver(&k, i, true).unwrap();
    }
}
#[test]
fn six_sorties_et_seul_le_portrait_anglais_demande_une_correction() {
    let (mut p, i) = scene();
    let mut s = p.actuel.clone();
    let cles = s.cles();
    let portrait = &cles[5];
    let titre = s.pages[0].blocs[1].id;
    let correction = s.corriger(portrait, titre);
    correction.cadre = Some(RectPx {
        x: 20,
        y: 20,
        largeur: 168,
        hauteur: 70,
    });
    for k in &cles[..5] {
        s.approuver(k, &i, false).unwrap();
    }
    assert_eq!(s.approuver(portrait, &i, false), Err(Incident::Debordement));
    let lot = preparer_lot(&s, &i, &cles, |_, _| Ok(false));
    assert_eq!(lot.iter().filter(|r| r.etat == Etat::Pret).count(), 5);
    assert_eq!(code(&lot), 3);
    p.modifier(s.clone());
    s.corriger(portrait, titre).corps = Some(15);
    assert!(!s.rendre(portrait, &i).unwrap().valide);
    s.approuver(portrait, &i, false).unwrap();
    p.modifier(s);
    p.annuler();
    assert_eq!(p.actuel.sortie(portrait, &i).0.etat, Etat::ARevoir);
    p.retablir();
    let mut copie = Projet::lire(&serde_json::to_string(&p).unwrap()).unwrap();
    let lot = preparer_lot(&copie.actuel, &i, &cles, |_, _| Ok(true));
    assert_eq!(lot.iter().filter(|r| r.etat == Etat::Inchange).count(), 6);
    copie.actuel.pages[0].blocs[1].contenus[1].texte = "Another title".into();
    for k in &cles {
        assert_eq!(copie.actuel.rendre(k, &i).unwrap().valide, k.langue == "fr");
    }
}
#[test]
fn le_modele_part_sans_capture_et_sans_historique_ni_texte_prive() {
    let (mut p, i) = scene();
    valider(&mut p.actuel, &i);
    p.actuel.pages[0].blocs[0].adresse = "adresse-privee.test".into();
    p.actuel.ressources[0].chemin = "/dossier/prive/source.png".into();
    p.actuel.charte.fond = Fond::Image(2);
    let modele = p.actuel.modele();
    let json = serde_json::to_string(&modele).unwrap();
    for secret in [
        "Then send",
        "Réessayer",
        "adresse-privee",
        "dossier/prive",
        &p.actuel.ressources[0].empreinte,
    ] {
        assert!(!json.contains(secret))
    }
    assert!(modele.actuel.ressources.is_empty());
    assert!(modele.passe.is_empty());
    assert!(Projet::lire(&json).is_some());
}
#[test]
fn un_masque_revu_invalide_les_agrandissements_et_les_anciens_pixels() {
    let (mut p, mut i) = scene();
    let s = &mut p.actuel;
    let id = s.pages[0].blocs[0].id;
    let detail = s.ajouter(
        0,
        Nature::Detail(id),
        Some(Contenu {
            cible: Some(RectPx {
                x: 30,
                y: 20,
                largeur: 64,
                hauteur: 60,
            }),
            confirme: true,
            ..Default::default()
        }),
    );
    let k = &s.cles()[0];
    s.approuver(k, &i, true).unwrap();
    let image = Arc::get_mut(i.get_mut(&2).unwrap()).unwrap();
    image.empreinte = "a".repeat(64);
    image.masques = vec![RectPx {
        x: 36,
        y: 10,
        largeur: 5,
        hauteur: 30,
    }];
    assert_eq!(s.sortie(k, &i).0.etat, Etat::Echec);
    let mut r = s.ressources[0].clone();
    r.empreinte = "a".repeat(64);
    s.remplacer(2, r);
    for b in &mut s.pages[0].blocs {
        for c in &mut b.contenus {
            c.confirme = true;
        }
    }
    let nouveau = s.rendre(k, &i).unwrap();
    assert!(!nouveau.valide);
    assert!(nouveau.alertes.contains(&(detail, Incident::Cible)));
    assert!(s.approuver(k, &i, true).is_err());
}
#[test]
fn les_habillages_fonds_carrousels_et_ressources_restent_independants() {
    let (mut p, i) = scene();
    let s = &mut p.actuel;
    let k = s.cles().remove(0);
    for d in [
        Decor::Aucun,
        Decor::Macos,
        Decor::Windows,
        Decor::Linux,
        Decor::Navigateur,
        Decor::Ordinateur,
        Decor::Tablette,
        Decor::Telephone,
    ] {
        s.pages[0].blocs[0].decor = d;
        let r = s.rendre(&k, &i).unwrap();
        assert!(r.alertes.is_empty(), "{d:?} {:?}", r.alertes);
    }
    for f in [Fond::Transparent, Fond::Degrade, Fond::Uni, Fond::Texture] {
        s.charte.fond = f;
        let r = s.rendre(&k, &i).unwrap();
        assert_eq!(r.image.pixel(0, 0)[3] == 0, f == Fond::Transparent)
    }
    s.dupliquer_page(0);
    assert_ne!(s.pages[0].id, s.pages[1].id);
    s.charte.police = "introuvable".into();
    assert_eq!(s.approuver(&k, &i, true), Err(Incident::Police));
    s.charte.police = "Inter".into();
    s.charte.fond = Fond::Image(44);
    assert_eq!(s.sortie(&k, &i).0.etat, Etat::Echec);
    s.formats[0].largeur = u32::MAX;
    assert!(!s.valide());
}
/// Un fichier d'avant ne porte qu'un verrou et un cadre, sans place retenue : il se rend comme
/// avant, l'élément à son cadre et les autres rangés sans lui.
#[test]
fn un_verrou_d_avant_garde_son_cadre() {
    let (mut p, _) = scene();
    let s = &mut p.actuel;
    let k = s.cles().remove(0);
    let seul = {
        let mut s = s.clone();
        s.pages[0].blocs.pop();
        s.places(&k).unwrap()[0].1
    };
    let titre = &mut s.pages[0].blocs[1];
    titre.verrou = true;
    titre.cadre = RectPx {
        x: 5000,
        y: 0,
        largeur: 2500,
        hauteur: 1000,
    };
    let places: Vec<_> = s.places(&k).unwrap().iter().map(|e| e.1).collect();
    let attendu = RectPx {
        x: 320,
        y: 0,
        largeur: 160,
        hauteur: 36,
    };
    assert_eq!(places, [seul, attendu]);
}

/// Deux projets de la bibliothèque ne partagent jamais leurs modèles, quel que soit leur nom,
/// et aucun ne se confond avec l'absence de projet. Le nom reste celui que le Studio et les
/// fichiers déjà enregistrés connaissent quand il convient.
#[test]
fn chaque_projet_de_la_bibliotheque_a_son_nom_dans_le_studio() {
    for connu in ["Acme", "Site-2", "refonte_web"] {
        assert_eq!(projet_du_studio(connu), connu);
    }
    let noms = [
        "Client A", "Client-A", "Client B", "Été", "Ete", "2024", "客户", "顧客", "local", "Fin. ",
        "con", "../..",
    ];
    let long = "Refonte du site ".repeat(9);
    let mut vus = BTreeSet::from(["local".to_owned()]);
    for nom in noms.into_iter().chain([long.as_str()]) {
        let n = projet_du_studio(nom);
        assert!(nom_rangeable(&n), "{nom} → {n}");
        assert!(vus.insert(n.to_lowercase()), "{nom} → {n}");
    }
    assert!(projet_du_studio("Client A").starts_with("Client-A-"));
    assert!(projet_du_studio("Client Été").starts_with("Client-Ete-"));
    // macOS et Windows ne font qu'un dossier de ces deux-là.
    let meme = ["Client Été", "CLIENT ÉTÉ"].map(|n| projet_du_studio(n).to_lowercase());
    assert_eq!(meme[0], meme[1]);
}
/// L'empreinte ne passe pour aucune donnée privée : **Mesurer** refuserait le projet.
#[test]
fn aucun_nom_de_projet_ne_passe_pour_une_donnee_privee() {
    for n in 0..3000 {
        let nom = projet_du_studio(&format!("Client été {n}"));
        assert!(!crate::maquette::Operation::texte_sensible(&nom), "{nom}");
    }
}
/// Le nom d'un modèle devient un nom de fichier sur les trois systèmes.
#[test]
fn un_nom_de_modele_ne_sort_pas_de_son_dossier() {
    for bon in ["annonce", "Annonce-2", "x", &"a".repeat(56)] {
        assert!(nom_rangeable(bon), "{bon}");
    }
    for refuse in [
        "",
        " ",
        ".",
        "..",
        "../x",
        "a/b",
        "a\\b",
        "C:",
        "a.json",
        ".cache",
        "été",
        "1er",
        "CON",
        "nul",
        "Com1",
        "lpt9",
        "a\n",
        &"a".repeat(57),
    ] {
        assert!(!nom_rangeable(refuse), "{refuse}");
    }
}
/// La vignette se dessine de la mise en page seule : rien de la capture ni du texte n'y entre,
/// même quand la composition les porte encore, et deux chartes s'y distinguent.
#[test]
fn la_vignette_d_un_modele_ne_montre_que_sa_mise_en_page() {
    let (p, i) = scene();
    let s = &p.actuel;
    let k = &s.cles()[0];
    let capture = [40, 86, 142, 255];
    let porte = |image: &ImageRvba, c: [u8; 4]| image.octets().chunks(4).any(|p| p == c);
    assert!(porte(&s.rendre(k, &i).unwrap().image, capture));
    let v = s.vignette([104, 78]).unwrap();
    assert!(v.largeur() <= 104 && v.hauteur() <= 78, "{}", v.largeur());
    assert!(!porte(&v, capture));
    let vide = s.modele().actuel;
    assert_eq!(vide.vignette([104, 78]).unwrap().octets(), v.octets());
    let [_, _, encre, surface, accent] = s.charte.couleurs.map(|c| [c.r, c.v, c.b, c.a]);
    for (quoi, c) in [("titre", encre), ("capture", surface), ("liseré", accent)] {
        assert!(porte(&v, c), "{quoi}");
    }
    let mut autre = vide.clone();
    autre.charte.couleurs[2] = Couleur::opaque(200, 20, 20);
    assert!(porte(
        &autre.vignette([104, 78]).unwrap(),
        [200, 20, 20, 255]
    ));
    // Un emplacement au ras du bord reste dans la vignette, dans les formats extrêmes aussi.
    for (l, h) in [
        (1920, 1080),
        (1080, 1350),
        (8192, 64),
        (64, 8192),
        (1001, 777),
    ] {
        let mut s = Projet::default().actuel;
        s.formats = vec![Format::nouveau("f", l, h)];
        s.ajouter(0, Nature::Forme, None);
        s.pages[0].blocs[0].cadre = RectPx {
            x: 3750,
            y: 3750,
            largeur: 6250,
            hauteur: 6250,
        };
        let v = s.vignette([104, 78]).unwrap();
        let fin = v.pixel(v.largeur() - 3, v.hauteur() / 2 + 8);
        assert_eq!(fin, accent, "{l} × {h}");
    }
}
/// Une composition tirée d'un modèle en garde la charte, le nom et la révision, et rien de ce
/// que l'exemple contenait. Le modèle reste tel quel.
#[test]
fn une_composition_neuve_retient_son_modele_et_sa_revision() {
    let (mut p, i) = scene();
    valider(&mut p.actuel, &i);
    p.actuel.modele = "annonce".into();
    p.actuel.revision_modele = 4;
    let avant = p.actuel.clone();
    let n = p.actuel.depuis_le_modele("Acme");
    let s = &n.actuel;
    assert_eq!((s.projet.as_str(), s.nom.as_str()), ("Acme", "visuel"));
    assert_eq!((s.modele.as_str(), s.revision_modele), ("annonce", 4));
    assert_eq!(s.charte, avant.charte);
    assert!(n.passe.is_empty() && s.ressources.is_empty() && s.variantes.is_empty());
    assert!(s.pages[0].blocs.iter().all(|b| b.contenus.is_empty()));
    assert_eq!(p.actuel, avant);
}
