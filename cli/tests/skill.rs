//! Le skill de `skills/capture-craft` (ADR 0027), éprouvé contre le `ccraft` de ce dépôt.
//!
//! Un skill qui ment ne fait pas d'erreur : l'agent qui le suit écrit un document que
//! `ccraft` refuse, appelle une option qui n'existe plus, ou ne charge jamais le skill parce
//! que son en-tête ne se lit pas. Chacune de ces pannes est muette jusqu'à ce qu'un agent la
//! rencontre chez l'utilisateur. Ces tests la font tomber ici :
//!
//! - **l'en-tête** se lit : un nom, celui du dossier, et une description qu'un lecteur YAML
//!   accepte et que les agents ne tronquent pas ;
//! - **chaque exemple JSON** du skill se rend : posé sur une capture de 1920 × 1080, il
//!   passe `ccraft rendre` ;
//! - **chaque ligne de commande** que le skill fait taper s'appelle comme `ccraft` l'attend :
//!   la commande, ses options et leurs valeurs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ccraft_coeur::{ImageRvba, classement::Registre, encoder_png};
use serde_json::{Value, json};

fn dossier_du_skill() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/capture-craft")
}

/// Les fichiers Markdown du skill, `SKILL.md` et ses références.
fn pages() -> Vec<PathBuf> {
    fn parcourir(dossier: &Path, pages: &mut Vec<PathBuf>) {
        let mut entrees: Vec<_> = fs::read_dir(dossier)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entrees.sort();
        for chemin in entrees {
            if chemin.is_dir() {
                parcourir(&chemin, pages);
            } else if chemin.extension().is_some_and(|e| e == "md") {
                pages.push(chemin);
            }
        }
    }
    let mut pages = Vec::new();
    parcourir(&dossier_du_skill(), &mut pages);
    assert!(
        pages.iter().any(|p| p.ends_with("SKILL.md")),
        "{} n'a pas de SKILL.md",
        dossier_du_skill().display()
    );
    pages
}

/// Les blocs de code d'une page : leur langue, leur contenu, et la ligne où ils commencent.
fn blocs(texte: &str) -> Vec<(String, String, usize)> {
    let mut blocs = Vec::new();
    let mut ouvert: Option<(String, String, usize)> = None;
    for (n, ligne) in texte.lines().enumerate() {
        let nue = ligne.trim_start();
        if let Some(langue) = nue.strip_prefix("```") {
            match ouvert.take() {
                Some(bloc) => blocs.push(bloc),
                None => ouvert = Some((langue.trim().to_owned(), String::new(), n + 1)),
            }
        } else if let Some((_, contenu, _)) = ouvert.as_mut() {
            contenu.push_str(nue);
            contenu.push('\n');
        }
    }
    assert!(ouvert.is_none(), "un bloc de code n'est pas fermé");
    blocs
}

fn ccraft(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .args(arguments)
        .output()
        .unwrap()
}

/// Une valeur YAML sur une seule ligne, telle qu'un lecteur YAML la lit : entre guillemets
/// doubles, sans guillemet ni barre oblique inverse à l'intérieur ; ou nue, et alors sans
/// rien qui en fasse autre chose qu'un texte — `: ` y ouvrirait une table, ` #` un
/// commentaire. Une valeur que ce test ne sait pas lire est refusée : il ne laisse passer que
/// ce qu'il a lu.
fn valeur_yaml(cle: &str, brute: &str) -> String {
    if let Some(dedans) = brute.strip_prefix('"') {
        let dedans = dedans
            .strip_suffix('"')
            .unwrap_or_else(|| panic!("{cle} : guillemet ouvrant sans guillemet fermant"));
        assert!(
            !dedans.contains('"') && !dedans.contains('\\'),
            "{cle} : guillemet ou barre oblique inverse entre les guillemets"
        );
        return dedans.to_owned();
    }
    assert!(
        !brute.contains(": ") && !brute.contains(" #") && !brute.ends_with(':'),
        "{cle} : valeur nue qu'un lecteur YAML ne lit pas comme un texte — la mettre entre \
         guillemets doubles"
    );
    assert!(
        !brute.starts_with(|c: char| "'&*!|>%@`{[-?,".contains(c)),
        "{cle} : une valeur nue ne commence pas par « {} »",
        &brute[..1]
    );
    brute.to_owned()
}

/// L'en-tête d'un skill est ce que l'agent lit pour décider de s'en servir. Illisible, le
/// skill n'est jamais chargé, et rien ne le dit.
#[test]
fn l_en_tete_du_skill_se_lit() {
    let texte = fs::read_to_string(dossier_du_skill().join("SKILL.md")).unwrap();
    let reste = texte
        .strip_prefix("---\n")
        .expect("SKILL.md commence par « --- »");
    let (en_tete, corps) = reste
        .split_once("\n---\n")
        .expect("l'en-tête de SKILL.md se ferme par « --- »");
    assert!(!corps.trim().is_empty(), "SKILL.md n'a pas de corps");

    let mut champs = std::collections::BTreeMap::new();
    for ligne in en_tete.lines() {
        let (cle, brute) = ligne
            .split_once(": ")
            .unwrap_or_else(|| panic!("ligne d'en-tête illisible : {ligne}"));
        assert!(
            cle.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
            "clé d'en-tête : {cle}"
        );
        let valeur = valeur_yaml(cle, brute);
        assert!(
            champs.insert(cle.to_owned(), valeur).is_none(),
            "clé en double : {cle}"
        );
    }

    let nom = &champs["name"];
    assert_eq!(
        Some(nom.as_str()),
        dossier_du_skill().file_name().and_then(|n| n.to_str()),
        "le nom du skill est celui de son dossier"
    );
    assert!(
        nom.len() <= 64
            && nom
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "nom de skill : 64 caractères au plus, minuscules, chiffres et tirets"
    );
    let description = &champs["description"];
    let longueur = description.chars().count();
    assert!(
        (1..=1024).contains(&longueur),
        "la description fait {longueur} caractères : de 1 à 1024"
    );
    assert!(
        !description.contains('<') && !description.contains('>'),
        "pas de balise dans la description"
    );
}

/// Une capture factice de 1920 × 1080 : la taille pour laquelle les exemples sont écrits.
fn capture(dossier: &Path) -> PathBuf {
    let (largeur, hauteur) = (1920, 1080);
    let mut octets = Vec::with_capacity(largeur * hauteur * 4);
    for i in 0..largeur * hauteur {
        octets.extend_from_slice(&[(i % 251) as u8, (i / 1920 % 256) as u8, 90, 255]);
    }
    let image = ImageRvba::new(largeur as u32, hauteur as u32, octets).unwrap();
    let chemin = dossier.join("capture.png");
    fs::write(&chemin, encoder_png(&image).unwrap()).unwrap();
    chemin
}

/// Pose un exemple du skill sur le document : une annotation, une liste d'annotations, ou
/// des champs du document — `version`, `annotations`, `cadre`, `rognage`. Ce qui n'est rien de cela est
/// refusé : un exemple JSON que ce test ne sait pas rendre ne serait gardé par rien.
fn poser(document: &mut Value, exemple: &Value, ou: &str) {
    document["version"] = 2.into();
    match exemple {
        Value::Array(annotations) => document["annotations"] = annotations.clone().into(),
        Value::Object(champs) if champs.contains_key("type") => {
            document["annotations"] = json!([exemple]);
        }
        Value::Object(champs) => {
            for (cle, valeur) in champs {
                assert!(
                    ["version", "annotations", "cadre", "rognage"].contains(&cle.as_str()),
                    "{ou} : « {cle} » n'est pas un champ que ce test sait poser"
                );
                document[cle] = valeur.clone();
            }
        }
        _ => panic!("{ou} : ni une annotation, ni une liste, ni des champs du document"),
    }
}

/// Chaque exemple JSON du skill se rend : un exemple refusé apprendrait à l'agent un format
/// que `ccraft` ne lit pas.
#[test]
fn chaque_exemple_du_skill_se_rend() {
    let dossier = std::env::temp_dir().join(format!("ccraft-skill-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(&dossier).unwrap();
    let image = capture(&dossier);
    let document = dossier.join("capture.json");
    let cree = ccraft(&[
        "nouveau",
        image.to_str().unwrap(),
        "--sortie",
        document.to_str().unwrap(),
    ]);
    assert!(
        cree.status.success(),
        "{}",
        String::from_utf8_lossy(&cree.stderr)
    );
    let vierge: Value = serde_json::from_slice(&fs::read(&document).unwrap()).unwrap();

    let mut eprouves = 0;
    for page in pages() {
        let nom = page
            .strip_prefix(dossier_du_skill())
            .unwrap()
            .display()
            .to_string();
        for (langue, contenu, ligne) in blocs(&fs::read_to_string(&page).unwrap()) {
            if langue != "json" {
                continue;
            }
            let ou = format!("{nom}, ligne {ligne}");
            let exemple: Value = serde_json::from_str(&contenu)
                .unwrap_or_else(|e| panic!("{ou} : JSON illisible — {e}"));
            let mut essai = vierge.clone();
            poser(&mut essai, &exemple, &ou);
            fs::write(&document, serde_json::to_vec_pretty(&essai).unwrap()).unwrap();
            let rendu = ccraft(&[
                "rendre",
                document.to_str().unwrap(),
                "--sortie",
                dossier.join("aplatie.png").to_str().unwrap(),
                "--ecraser",
            ]);
            assert!(
                rendu.status.success(),
                "{ou} : ccraft refuse l'exemple — {}",
                String::from_utf8_lossy(&rendu.stderr)
            );
            eprouves += 1;
        }
    }
    let _ = fs::remove_dir_all(&dossier);
    assert!(eprouves > 0, "aucun exemple JSON trouvé dans le skill");
}

/// Les mots d'une ligne de commande, comme un shell les coupe : un texte entre guillemets n'en
/// fait qu'un, et `#` ouvre un commentaire.
fn mots(ligne: &str) -> Vec<String> {
    let (mut mots, mut mot) = (Vec::new(), None::<String>);
    let mut guillemets = false;
    for c in ligne.chars() {
        match c {
            '"' => {
                guillemets = !guillemets;
                mot.get_or_insert_default();
            }
            '#' if !guillemets && mot.is_none() => break,
            c if c.is_whitespace() && !guillemets => mots.extend(mot.take()),
            c => mot.get_or_insert_default().push(c),
        }
    }
    assert!(!guillemets, "un guillemet n'est pas fermé : {ligne}");
    mots.extend(mot);
    mots
}

/// Un dossier où les lignes du skill se jouent sans rien toucher d'autre. Il ne contient que
/// ce que `ccraft` ouvre en lisant ses arguments : sans ces fichiers, il s'arrêterait dessus
/// avant d'avoir lu les options qui suivent.
fn dossier_d_essai() -> PathBuf {
    let essai = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai");
    let dossier = std::env::temp_dir().join(format!("ccraft-commandes-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    for d in ["essai", "RACINE/.classement"] {
        fs::create_dir_all(dossier.join(d)).unwrap();
    }
    for (source, copie) in [
        ("classement.json", "action.json"),
        ("filtres-bibliotheque.json", "filtres.json"),
        ("extraction.json", "essai/extraction.json"),
    ] {
        fs::copy(essai.join(source), dossier.join(copie)).unwrap();
    }
    let mut registre = Registre::default();
    registre
        .collections
        .insert("Incidents".into(), Default::default());
    fs::write(
        dossier.join("RACINE/.classement/registre.json"),
        json!({"format":"capture-craft/classement","version":1,"registre":registre}).to_string(),
    )
    .unwrap();
    dossier
}

/// Chaque ligne `ccraft …` d'un bloc de commandes du skill s'appelle comme ce `ccraft`
/// l'attend. La ligne se joue en entier, dans un dossier où ses captures manquent : elle peut
/// échouer pour cela, jamais pour sa syntaxe, que toutes les commandes refusent du code 2.
/// Puis une option inventée s'ajoute au bout, et doit être refusée : une commande qui la
/// laisserait passer, ou qui s'arrêterait avant de la lire, ne serait gardée par rien.
#[test]
fn chaque_commande_du_skill_existe() {
    const SYNTAXE: Option<i32> = Some(2);
    let dossier = dossier_d_essai();
    let jouer = |mots: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ccraft"))
            .args(mots)
            .current_dir(&dossier)
            // Ni la configuration ni le journal de qui lance l'essai.
            .env("CAPTURE_CRAFT_CONFIGURATION", dossier.join("conf.json"))
            .output()
            .unwrap()
    };
    let mut eprouvees = 0;
    for page in pages() {
        let nom = page
            .strip_prefix(dossier_du_skill())
            .unwrap()
            .display()
            .to_string();
        for (langue, contenu, ligne) in blocs(&fs::read_to_string(&page).unwrap()) {
            if !["sh", "bash", "shell", "powershell"].contains(&langue.as_str()) {
                continue;
            }
            for commande in contenu.lines() {
                let mots = mots(commande);
                let Some(position) = mots
                    .iter()
                    .position(|m| m == "ccraft" || m.ends_with("/ccraft") || m == "ccraft.exe")
                else {
                    continue;
                };
                let mut mots: Vec<&str> = mots[position + 1..]
                    .iter()
                    // La bibliothèque vérifie la forme d'un identifiant en le lisant.
                    .map(|m| {
                        if m == "ID" {
                            "0123456789abcdef01234567"
                        } else {
                            m
                        }
                    })
                    .collect();
                let ou = format!("{nom}, bloc de la ligne {ligne} : {}", commande.trim());
                assert!(!mots.is_empty(), "{ou} : ccraft sans commande");
                let sortie = jouer(&mots);
                let erreur = String::from_utf8_lossy(&sortie.stderr).into_owned();
                assert_ne!(
                    sortie.status.code(),
                    SYNTAXE,
                    "{ou} : ccraft ne comprend pas cette ligne — {}",
                    erreur.lines().next().unwrap_or_default()
                );
                if mots[0] == "aide" || mots[0].starts_with('-') {
                    assert!(sortie.status.success(), "{ou}");
                }
                mots.extend(["--option-inventee", "1"]);
                assert_eq!(
                    jouer(&mots).status.code(),
                    SYNTAXE,
                    "{ou} : une option inventée au bout de la ligne n'est pas refusée"
                );
                eprouvees += 1;
            }
        }
    }
    let _ = fs::remove_dir_all(&dossier);
    assert!(
        eprouvees > 0,
        "aucune commande ccraft trouvée dans le skill"
    );
}

/// Une commande citée dans le texte se reconnaît à ses accents graves. Un autre signe à leur
/// place la laisse au milieu de la phrase, et rien d'autre ne le dirait.
#[test]
fn une_commande_citee_l_est_entre_accents_graves() {
    for page in pages() {
        for (n, ligne) in fs::read_to_string(&page).unwrap().lines().enumerate() {
            assert!(
                !ligne.contains('§'),
                "{}, ligne {} : {ligne}",
                page.display(),
                n + 1
            );
        }
    }
}

#[test]
fn la_comparaison_du_skill_est_rejouable_sans_ecran() {
    let aide = std::process::Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .arg("aide")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&aide.stdout).contains("ccraft comparer"));
    let image = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/capture.json");
    let resultat = std::process::Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .arg("comparer")
        .arg(&image)
        .arg(&image)
        .args(["--seuil", "0.50", "--strict", "0,0,10,10"])
        .output()
        .unwrap();
    assert!(resultat.status.success());
    let valeur: serde_json::Value = serde_json::from_slice(&resultat.stdout).unwrap();
    assert_eq!(valeur["verdict"], "identique");
    assert_eq!(valeur["nombre_regions"], 0);
}

#[test]
fn le_guide_du_skill_ne_sort_que_sur_accord_en_cours() {
    use ccraft_coeur::{
        Annotation, Couleur, Document, GenreMasque, ImageRvba, RectPx, ZoneMasque, aplatir,
        encoder_png,
        guide::{Capture, Etape, Etat, FORMAT, Guide, VERSION},
    };
    let d = std::env::temp_dir().join(format!(
        "ccraft-guide-skill-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(d.join("e1/.originaux")).unwrap();
    let png = encoder_png(&ImageRvba::new(8, 8, [32, 65, 123, 255].repeat(64)).unwrap()).unwrap();
    for nom in ["e1/.originaux/capture.png", "e1/rendu.png", "exemple.png"] {
        fs::write(d.join(nom), &png).unwrap();
    }
    let mut g = Guide {
        format: FORMAT.into(),
        version: VERSION,
        id: "notice".into(),
        revision: "r1".into(),
        parent: None,
        date: "2026-12-20".into(),
        titres: Default::default(),
        titre: "Essai".into(),
        terme: "Étape".into(),
        approbation: None,
        fusion: None,
        etapes: vec![Etape {
            id: "e1".into(),
            nom: "Application".into(),
            legende: "Une consigne confidentielle".into(),
            source: "exemple.png".into(),
            capture: Capture::nouvelle(None, &png, &png),
            etat: Etat::ARevoir,
            approbation: None,
            masque_verifie: None,
            conflit: false,
            parcours: Default::default(),
            ajout: None,
            zone: None,
        }],
    };
    let guide = d.join("guide.json");
    let sortie = d.join("lecture");
    let ecrire = |g: &Guide| fs::write(&guide, g.ecrire().unwrap()).unwrap();
    let appeler = |action: &str, options: &[&str]| {
        let mut args = vec!["guide", action, guide.to_str().unwrap()];
        args.extend_from_slice(options);
        let s = ccraft(&args);
        assert!(!String::from_utf8_lossy(&s.stdout).contains("confidentielle"));
        assert!(!String::from_utf8_lossy(&s.stderr).contains("exemple.png"));
        (
            s.status.code().unwrap(),
            serde_json::from_slice::<serde_json::Value>(&s.stdout).unwrap(),
        )
    };
    let exporter = || appeler("regenerer", &["--sortie", sortie.to_str().unwrap()]).0;
    ecrire(&g);
    assert_eq!(exporter(), 3);
    assert!(!sortie.exists());
    assert!(g.etapes[0].valider() && g.approuver());
    ecrire(&g);
    let approuve = fs::read(&guide).unwrap();
    assert_eq!(appeler("analyser", &[]).0, 0);
    assert_eq!(
        appeler(
            "analyser",
            &["--etape", "e1", d.join("exemple.png").to_str().unwrap()]
        )
        .0,
        0
    );
    assert_eq!(appeler("analyser", &["--etape", "inconnu", "x"]).0, 2);
    assert_eq!(appeler("analyser", &["--etape", "e1", "absent.png"]).0, 3);
    assert_eq!(exporter(), 0);
    assert_eq!(exporter(), 1);
    assert_eq!(fs::read_dir(&sortie).unwrap().count(), 2);
    assert_eq!(fs::read(sortie.join("01.png")).unwrap(), png);
    assert_eq!(fs::read(&guide).unwrap(), approuve);
    let mut langues = g.clone();
    for (code, phrase) in [
        ("fr", "Choisis une adresse"),
        ("en", "Choose an address"),
        ("de", "Wähle die gewünschte Lieferadresse aus"),
    ] {
        let mut t = ccraft_coeur::guide::langues::Traduction {
            application: "fr".into(),
            consigne: phrase.into(),
            legende: phrase.into(),
            description: "[Adresse](image)".into(),
            ..Default::default()
        };
        assert!(t.valider(code, &langues.etapes[0]));
        langues.etapes[0]
            .parcours
            .traductions
            .insert(code.into(), t);
    }
    assert!(langues.etapes[0].valider() && langues.approuver());
    ecrire(&langues);
    assert_eq!(exporter(), 3);
    for code in ["fr", "en", "de"] {
        let dossier = d.join(code);
        assert_eq!(
            appeler(
                "regenerer",
                &["--langue", code, "--sortie", dossier.to_str().unwrap()]
            )
            .0,
            0
        );
        assert_eq!(fs::read(dossier.join("01.png")).unwrap(), png);
        let texte = fs::read_to_string(dossier.join("README.md")).unwrap();
        assert!(!texte.contains("confidentielle"));
        assert!(!texte.contains("[Adresse](image)"));
        if code == "de" {
            assert!(texte.contains("Schritt 1") && texte.contains("Lieferadresse"));
        }
    }
    // Le titre : nommé tant qu'il manque, sorti traduit ensuite, sans rien fermer (#307).
    assert_eq!(
        appeler("analyser", &[]).1["titres_a_traduire"],
        serde_json::json!(["fr", "en", "de"])
    );
    let mut titre = ccraft_coeur::guide::langues::TitreTraduit {
        texte: "Versuch".into(),
        accord: None,
    };
    assert!(titre.valider("de", &langues.titre));
    langues.titres.insert("de".into(), titre);
    assert!(langues.approuver());
    ecrire(&langues);
    for (code, attendu) in [("de", "# Versuch\n"), ("en", "# Essai\n")] {
        let dossier = d.join(format!("{code}-titre"));
        let sortie = ["--langue", code, "--sortie", dossier.to_str().unwrap()];
        let (code_de_sortie, dit) = appeler("regenerer", &sortie);
        assert_eq!(code_de_sortie, 0);
        assert_eq!(dit["titres_a_traduire"], serde_json::json!(["fr", "en"]));
        let texte = fs::read_to_string(dossier.join("README.md")).unwrap();
        assert!(texte.starts_with(attendu), "{texte}");
    }
    // L'écran allemand : l'allemand seul le montre, et l'export le refuse s'il manque.
    let allemand =
        ccraft_coeur::encoder_png(&ccraft_coeur::ImageRvba::new(4, 3, vec![90; 48]).unwrap())
            .unwrap();
    let info = langues.etapes[0].clone();
    let t = langues.etapes[0]
        .parcours
        .traductions
        .get_mut("de")
        .unwrap();
    t.ecran = Some(ccraft_coeur::guide::langues::Ecran {
        nom: "Rechnungen".into(),
        capture: Capture::nouvelle(None, &allemand, &allemand),
        masque_verifie: None,
    });
    assert!(t.valider("de", &info));
    assert!(langues.etapes[0].valider() && langues.approuver());
    ecrire(&langues);
    assert_eq!(appeler("analyser", &[]).0, 3);
    let propre = d.join("e1/de/.originaux");
    fs::create_dir_all(&propre).unwrap();
    fs::write(propre.join("capture.png"), &allemand).unwrap();
    fs::write(d.join("e1/de/rendu.png"), &allemand).unwrap();
    assert_eq!(appeler("analyser", &[]).0, 0);
    for (code, attendue) in [("de", &allemand), ("en", &png)] {
        let dossier = d.join(format!("{code}-propre"));
        let sortie = ["--langue", code, "--sortie", dossier.to_str().unwrap()];
        assert_eq!(appeler("regenerer", &sortie).0, 0);
        assert_eq!(&fs::read(dossier.join("01.png")).unwrap(), attendue);
        assert_eq!(fs::read_dir(&dossier).unwrap().count(), 2);
    }
    langues.etapes[0]
        .parcours
        .traductions
        .get_mut("de")
        .unwrap()
        .legende
        .push('!');
    assert!(langues.lecture(Some("fr")).is_some());
    assert!(langues.lecture(Some("de")).is_none());
    langues.etapes[0].legende.push('!');
    assert!(langues.lecture(Some("fr")).is_none());
    langues.etapes[0]
        .parcours
        .traductions
        .get_mut("en")
        .unwrap()
        .description = "private@example.org".into();
    assert!(langues.ecrire().is_err());
    g.etapes[0].conflit = true;
    ecrire(&g);
    assert_eq!(
        appeler("analyser", &[]).1["etapes"][0]["motif"],
        "conflit_de_texte"
    );
    g.etapes[0].conflit = false;
    g.etapes[0].legende.push('!');
    ecrire(&g);
    assert_eq!(appeler("analyser", &[]).0, 3);
    // Un masque se contrôle avant tout accord : la commande le dit et n'écrit rien.
    let mut masque = g.clone();
    let (mut document, _) = Document::nouveau(".originaux/capture.png", &png).unwrap();
    document.annotations.push(Annotation::Masque {
        zone: ZoneMasque::Rectangle(RectPx {
            x: 1,
            y: 1,
            largeur: 4,
            hauteur: 4,
        }),
        motif: GenreMasque::Aplat {
            couleur: Couleur::opaque(0, 0, 0),
        },
    });
    let rendu = encoder_png(&aplatir(&document, &png).unwrap().image).unwrap();
    fs::write(d.join("e1/capture.json"), document.ecrire()).unwrap();
    fs::write(d.join("e1/rendu.png"), &rendu).unwrap();
    masque.etapes[0].capture = Capture::nouvelle(Some(&document), &png, &rendu);
    masque.etapes[0].source = "e1/capture.json".into();
    ecrire(&masque);
    let (code, bilan) = appeler("analyser", &[]);
    assert_eq!(
        (code, &bilan["etapes"][0]["motif"]),
        (3, &serde_json::json!("masque_a_controler"))
    );
    let refusee = d.join("refusee");
    let refus = appeler("regenerer", &["--sortie", refusee.to_str().unwrap()]);
    assert_eq!(refus.0, 3);
    assert!(!refusee.exists());
    masque.etapes[0].verifier_masques();
    assert!(masque.etapes[0].valider() && masque.approuver());
    ecrire(&masque);
    assert_eq!(appeler("analyser", &[]).0, 0);
    fs::remove_file(d.join("e1/capture.json")).unwrap();
    fs::write(d.join("e1/rendu.png"), &png).unwrap();
    fs::write(&guide, approuve).unwrap();
    fs::write(d.join("exemple.png"), b"modifie").unwrap();
    assert_eq!(
        appeler("analyser", &[]).1["etapes"][0]["motif"],
        "source_modifiee"
    );
    fs::remove_file(d.join("exemple.png")).unwrap();
    assert_eq!(
        appeler("analyser", &[]).1["etapes"][0]["motif"],
        "source_absente"
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn le_lot_d_illustrations_du_skill_est_atomique_et_ne_nomme_pas_les_sources() {
    use ccraft_coeur::{
        Document, ImageRvba, RectPx, encoder_png,
        illustration::{Forme, Illustration, Objet},
    };
    let dir = std::env::temp_dir().join(format!(
        "ccraft-skill-formes-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let png = encoder_png(&ImageRvba::new(80, 48, [245, 245, 245, 255].repeat(80 * 48)).unwrap())
        .unwrap();
    fs::write(dir.join("client-prive.png"), &png).unwrap();
    let (mut d, _) = Document::nouveau("client-prive.png", &png).unwrap();
    let mut i = Illustration {
        autonome: true,
        ..Default::default()
    };
    i.objets.push(Objet::nouveau(
        1,
        RectPx {
            x: 5,
            y: 5,
            largeur: 30,
            hauteur: 12,
        },
        Forme::Barre,
        1,
    ));
    let doc = dir.join("client-prive.json");
    let sortie = dir.join("lecture");
    let appel = |format: &str| {
        let s = ccraft(&[
            "illustration",
            doc.to_str().unwrap(),
            doc.to_str().unwrap(),
            "--format",
            format,
            "--sortie",
            sortie.to_str().unwrap(),
        ]);
        assert!(!String::from_utf8_lossy(&s.stdout).contains("client-prive"));
        assert!(!String::from_utf8_lossy(&s.stderr).contains("client-prive"));
        s.status.code().unwrap()
    };
    d.illustration = Some(i.clone());
    fs::write(&doc, d.ecrire()).unwrap();
    assert_eq!(appel("svg"), 3);
    assert!(!sortie.exists());
    i.valider(&d).unwrap();
    d.illustration = Some(i);
    fs::write(&doc, d.ecrire()).unwrap();
    assert_eq!(appel("svg"), 0);
    assert_eq!(appel("svg"), 1);
    let svg = fs::read_to_string(sortie.join("01.svg")).unwrap();
    assert!(!svg.contains("client") && !svg.contains("image") && svg.contains("<rect "));
    fs::rename(&sortie, dir.join("svg")).unwrap();
    assert_eq!(appel("png"), 0);
    assert_eq!(
        fs::read(sortie.join("01.png")).unwrap(),
        fs::read(sortie.join("02.png")).unwrap()
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn maquette_affiche_les_roles_et_ne_transmet_que_les_sorties_relues() {
    use ccraft_coeur::{
        Document, OrigineChargee,
        comparaison::Regles,
        maquette::{Projet, Scene, Sortie},
    };
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai");
    let temp = std::env::temp_dir().join(format!(
        "ccraft-maquettes-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&temp).unwrap();
    let fichier = temp.join("entreprise-privee.json");
    let source = dossier.join("capture.json");
    let d = Document::lire(&fs::read_to_string(&source).unwrap()).unwrap();
    let s = Scene::nouvelle(
        &d,
        OrigineChargee::charger(&d.origine, &fs::read(dossier.join("capture.png")).unwrap())
            .unwrap(),
    )
    .unwrap();
    let mut m = Projet::lire(&fs::read_to_string(dossier.join("maquette.json")).unwrap()).unwrap();
    fs::write(&fichier, m.ecrire().unwrap()).unwrap();
    let appel = |action: &str, id: &str, nom: &str, plus: &[&str]| {
        let sortie = temp.join(nom);
        let mut args = vec![
            "maquette",
            action,
            fichier.to_str().unwrap(),
            source.to_str().unwrap(),
            "--variante",
            id,
            "--sortie",
            sortie.to_str().unwrap(),
        ];
        args.extend_from_slice(plus);
        let r = ccraft(&args);
        assert!(!String::from_utf8_lossy(&r.stdout).contains("entreprise-privee"));
        assert!(!String::from_utf8_lossy(&r.stdout).contains("emplacements"));
        (
            r.status.code().unwrap(),
            serde_json::from_slice::<Value>(&r.stdout).unwrap(),
        )
    };
    assert_eq!(appel("ticket", "1", "ticket", &[]).0, 0);
    let reference = m
        .produire(1, &s, Sortie::Ticket, None, &Regles::default(), false)
        .unwrap();
    for f in &reference.fichiers {
        assert_eq!(fs::read(temp.join("ticket").join(f.nom)).unwrap(), f.octets);
    }
    assert_eq!(appel("ticket", "1", "ticket", &[]).0, 1);
    assert_eq!(appel("rendu", "2", "rendu", &[]).0, 0);
    let (code, bilan) = appel(
        "controle",
        "1",
        "constat",
        &["--nouvelle", source.to_str().unwrap()],
    );
    assert_eq!(code, 3);
    assert_eq!(bilan["controle"]["criteres"][0]["verdict"], "ecart");
    assert_eq!(bilan["ecrit"], true);
    let mut e = m.variantes[0].etat().clone();
    e.description.push('!');
    m.variantes[0].modifier(e);
    fs::write(&fichier, m.ecrire().unwrap()).unwrap();
    assert_eq!(appel("ticket", "1", "refus", &[]).0, 3);
    assert!(!temp.join("refus").exists());
    fs::remove_dir_all(&temp).unwrap();
}

/// Critère 127.3 : une page vide ressemble à un bouton retiré. Sans rien qui prouve que c'est
/// la même page, le contrôle ne dit pas « conforme ».
#[test]
fn maquette_ne_declare_pas_conforme_une_page_vide() {
    use ccraft_coeur::{
        Document, OrigineChargee, RectPx,
        maquette::{Action, Operation, Projet, Scene},
    };
    const L: usize = 400;
    let temp = std::env::temp_dir().join(format!("ccraft-page-vide-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    // Un bouton et une ligne de texte ; puis la même page, sans rien.
    let vide = [248, 250, 253, 255].repeat(L * 240);
    let mut page = vide.clone();
    for (x, y, l, h, c) in [(40, 120, 64, 28, [37, 99, 235])]
        .into_iter()
        .chain((0..9).map(|k| (150 + 9 * k, 40, 2 + k % 4, 8, [30, 41, 66])))
    {
        for v in y..y + h {
            for u in x..x + l {
                page[4 * (v * L + u)..][..3].copy_from_slice(&c);
            }
        }
    }
    let ecrire = |nom: &str, pixels| {
        let png = encoder_png(&ImageRvba::new(L as u32, 240, pixels).unwrap()).unwrap();
        let (d, _) = Document::nouveau(&format!("{nom}.png"), &png).unwrap();
        fs::write(temp.join(format!("{nom}.png")), &png).unwrap();
        let fichier = temp.join(format!("{nom}.json"));
        fs::write(&fichier, d.ecrire()).unwrap();
        (
            Scene::nouvelle(&d, OrigineChargee::charger(&d.origine, &png).unwrap()).unwrap(),
            fichier,
        )
    };
    let (s, source) = ecrire("page", page.clone());
    let mut m = Projet::nouveau(s.document());
    let mut e = m.variantes[0].etat().clone();
    e.titre = "Retirer le bouton".into();
    e.operations = vec![Operation::nouvelle(
        Action::Effacer,
        RectPx {
            x: 40,
            y: 120,
            largeur: 64,
            hauteur: 28,
        },
    )];
    let livree = s.rendre(&e, false).unwrap().octets().to_vec();
    m.variantes[0].modifier(e);
    m.valider(0, &s).unwrap();
    let projet = temp.join("projet.json");
    fs::write(&projet, m.ecrire().unwrap()).unwrap();
    let controler = |nom: &str, pixels| {
        let (_, nouvelle) = ecrire(nom, pixels);
        let r = ccraft(&[
            "maquette",
            "controle",
            projet.to_str().unwrap(),
            source.to_str().unwrap(),
            "--variante",
            "1",
            "--nouvelle",
            nouvelle.to_str().unwrap(),
            "--sortie",
            temp.join(format!("constat-{nom}")).to_str().unwrap(),
        ]);
        let bilan: Value = serde_json::from_slice(&r.stdout).unwrap();
        assert_eq!(bilan["ecrit"], true, "{bilan}");
        let verdict = bilan["controle"]["criteres"][0]["verdict"].clone();
        (verdict, bilan["verdict"].clone(), r.status.code())
    };
    assert_eq!(
        controler("livree", livree),
        (json!("conforme"), json!("pret"), Some(0))
    );
    assert_eq!(
        controler("vide", vide),
        (json!("non_verifie"), json!("a_revoir"), Some(3))
    );
    fs::remove_dir_all(&temp).unwrap();
}

#[test]
fn inspection_meme_mesure_chaque_systeme_et_aucun_original() {
    use ccraft_coeur::Document;
    let essai = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai");
    let f = essai.join("regles.json");
    let doc = essai.join("capture.json");
    let (f, doc) = (f.to_str().unwrap(), doc.to_str().unwrap());
    let lot = ccraft(&[
        "inspecter",
        f,
        "--vue",
        "macos",
        "2",
        doc,
        "--vue",
        "windows",
        "1.5",
        doc,
        "--vue",
        "linux",
        "1",
        doc,
    ]);
    assert!(
        lot.status.success(),
        "{}",
        String::from_utf8_lossy(&lot.stdout)
    );
    let j: Value = serde_json::from_slice(&lot.stdout).unwrap();
    assert_eq!(j["vues"].as_array().unwrap().len(), 3);
    let temp = std::env::temp_dir().join(format!(
        "ccraft-graphisme-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&temp).unwrap();
    let mut regles: Value = serde_json::from_slice(&fs::read(f).unwrap()).unwrap();
    let cible = &mut regles["regles"][0];
    cible["propriete"] = json!("largeur");
    cible["teinte"] = Value::Null;
    cible["a"] = json!([10, 8]);
    cible["b"] = json!([22, 8]);
    cible["unite"] = json!("logique");
    cible["attendu"] = json!(12);
    cible["tolerance"] = json!(1);
    let chemin = temp.join("secret-projet.json");
    let p = chemin.to_str().unwrap();
    fs::write(p, regles.to_string()).unwrap();
    let mut pixels = [255, 255, 255, 255].repeat(70 * 32);
    for y in 0..32 {
        for x in 15..36 {
            pixels[(70 * y + x) * 4..(70 * y + x) * 4 + 3].fill(0)
        }
    }
    let png = encoder_png(&ImageRvba::new(70, 32, pixels).unwrap()).unwrap();
    let (mut d, _) = Document::nouveau("prive.png", &png).unwrap();
    fs::write(temp.join("prive.png"), png).unwrap();
    let entree = temp.join("prive.json");
    let s = entree.to_str().unwrap();
    fs::write(s, d.ecrire()).unwrap();
    d.rognage = Some(ccraft_coeur::RectPx {
        x: 0,
        y: 0,
        largeur: 20,
        hauteur: 30,
    });
    let coupe = temp.join("coupe.json");
    let coupe = coupe.to_str().unwrap();
    fs::write(coupe, d.ecrire()).unwrap();
    let sortie = temp.join("schemas");
    let controle = |args: &[&str], code: i32| {
        let o = ccraft(&[&["inspecter", p, "--vue", "windows", "1.5", s][..], args].concat());
        assert_eq!(
            o.status.code(),
            Some(code),
            "{}",
            String::from_utf8_lossy(&o.stdout)
        );
        for v in [&o.stdout, &o.stderr] {
            let t = String::from_utf8_lossy(v);
            assert!(!t.contains("prive") && !t.contains("secret-projet") && !t.contains("absente"));
        }
        serde_json::from_slice::<Value>(&o.stdout).unwrap()
    };
    let bilan = controle(&["--rapport", sortie.to_str().unwrap()], 3);
    assert_eq!(bilan["vues"][0]["resultats"][0]["mesure"], 14.);
    assert!(sortie.join("vue-01-001.png").exists());
    let b = controle(
        &[
            "--vue",
            "linux",
            "1",
            coupe,
            "--vue",
            "macos",
            "2",
            "absente.json",
        ],
        1,
    );
    assert_eq!(b["vues"][0]["resultats"][0]["verdict"], "ecart");
    assert_eq!(b["vues"][1]["resultats"][0]["motif"], "hors_champ");
    assert_eq!(b["vues"][2]["resultats"][0]["motif"], "source");
    controle(
        &[
            "--vue",
            "macos",
            "1",
            temp.join("prive.png").to_str().unwrap(),
        ],
        1,
    );
    controle(&["--vue", "windows", "NaN", doc], 2);
    controle(&["--inconnu"], 2);
    regles["regles"][0]["tolerance"] = json!(2);
    fs::write(p, regles.to_string()).unwrap();
    assert_eq!(
        controle(&[], 0)["vues"][0]["resultats"][0]["verdict"],
        "tolere"
    );
    fs::remove_dir_all(&temp).unwrap();
}

#[test]
fn studio_reprend_un_lot_sans_remplacer_une_image_etrangere() {
    use ccraft_coeur::studio::{Projet, Source};
    let d = std::env::temp_dir().join(format!(
        "ccraft-studio-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    let essai = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai");
    let mut p = Projet::lire(&fs::read_to_string(essai.join("studio.json")).unwrap()).unwrap();
    let doc = d.join("atelier-prive.json");
    let sortie = d.join("visuels");
    let dossier = sortie.to_str().unwrap();
    let mut images = std::collections::BTreeMap::new();
    for r in &p.actuel.ressources {
        let octets = fs::read(essai.join(&r.chemin)).unwrap();
        fs::write(d.join(&r.chemin), &octets).unwrap();
        images.insert(r.id, std::sync::Arc::new(Source::png(&octets).unwrap()));
    }
    let s = &mut p.actuel;
    s.formats.truncate(1);
    s.formats[0].largeur = 480;
    s.formats[0].hauteur = 300;
    s.charte.marge = 12;
    s.charte.titre = 18;
    s.charte.ecart = 8;
    s.charte.ombre = 0;
    let cles = s.cles();
    s.approuver(&cles[0], &images, false).unwrap();
    let attendu = encoder_png(&s.rendre(&cles[0], &images).unwrap().image).unwrap();
    fs::write(&doc, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let commande = |mode: &str, options: &[&str], code: i32| {
        let out = ccraft(&[&["studio", mode, doc.to_str().unwrap()][..], options].concat());
        assert_eq!(
            out.status.code(),
            Some(code),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        for v in [&out.stdout, &out.stderr] {
            let t = String::from_utf8_lossy(v);
            assert!(
                !t.contains("atelier-prive")
                    && !t.contains("Then send")
                    && !t.contains("studio-en.png")
            )
        }
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    commande("verifier", &[], 3);
    commande("exporter", &["--sortie", dossier], 3);
    assert!(!sortie.exists());
    let a = commande("exporter", &["--sortie", dossier, "--partiel"], 3);
    let nom = a["visuels"][0]["fichier"].as_str().unwrap();
    let f = sortie.join(nom);
    assert_eq!(fs::read(&f).unwrap(), attendu);
    let args = &[
        "--sortie", dossier, "--langue", "fr", "--format", "paysage", "--page", "1",
    ];
    assert_eq!(
        commande("exporter", args, 0)["visuels"][0]["etat"],
        "inchange"
    );
    fs::write(&f, b"autre contenu").unwrap();
    commande("exporter", args, 1);
    assert_eq!(fs::read(&f).unwrap(), b"autre contenu");
    commande("verifier", &["--format", "absent"], 2);
    commande("verifier", &["--partiel"], 2);
    fs::remove_file(d.join("studio-en.png")).unwrap();
    commande("verifier", &["--langue", "en"], 1);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn bibliotheque_sans_ecran_ni_divulgation_plan_revocable_et_reclassement() {
    let racine = std::env::temp_dir().join(format!("ccraft-cli-classement-{}", std::process::id()));
    let _ = fs::remove_dir_all(&racine);
    let dossier = racine.join("2026-11");
    let prives = racine.join(".originaux/2026-11");
    fs::create_dir_all(&dossier).unwrap();
    fs::create_dir_all(&prives).unwrap();
    let png = encoder_png(&ImageRvba::new(12, 9, [1, 2, 3, 255].repeat(12 * 9)).unwrap()).unwrap();
    let secret = "CLE_SECRETE_701";
    for nom in ["a", "b"] {
        let f = format!("{nom}.png");
        let (mut d, _) = ccraft_coeur::Document::nouveau(&f, &png).unwrap();
        d.provenance = Some(ccraft_coeur::Provenance {
            application: Some("Terminal".into()),
            fenetre: Some(secret.into()),
            date: "2026-11-07T18:12:53+01:00".into(),
        });
        d.annotations.push(ccraft_coeur::Annotation::Masque {
            zone: ccraft_coeur::ZoneMasque::Rectangle(ccraft_coeur::RectPx {
                x: 0,
                y: 0,
                largeur: 11,
                hauteur: 8,
            }),
            motif: ccraft_coeur::GenreMasque::Aplat {
                couleur: ccraft_coeur::Couleur::opaque(0, 0, 0),
            },
        });
        let o = ccraft_coeur::OrigineChargee::charger(&d.origine, &png).unwrap();
        fs::write(
            dossier.join(&f),
            encoder_png(&o.aplatir(&d).unwrap()).unwrap(),
        )
        .unwrap();
        fs::write(prives.join(&f), &png).unwrap();
        fs::write(prives.join(format!("{nom}.json")), d.ecrire()).unwrap();
        fs::write(
            prives.join(format!("{nom}.txt")),
            format!(
                "capture-craft/texte 1 sha256={}\nCommande Été {secret}\n",
                d.origine.sha256
            ),
        )
        .unwrap();
    }
    let commande = |verbe: &str, suite: &[&str], code: i32| {
        let mut args = vec!["bibliotheque", verbe, racine.to_str().unwrap()];
        args.extend_from_slice(suite);
        let sortie = ccraft(&args);
        assert_eq!(sortie.status.code(), Some(code), "{sortie:?}");
        for octets in [&sortie.stdout, &sortie.stderr] {
            let s = String::from_utf8_lossy(octets);
            assert!(
                !s.contains(secret) && !s.contains(".originaux") && !s.contains("Commande Été"),
                "{s}"
            );
        }
        serde_json::from_slice::<Value>(&sortie.stdout).unwrap()
    };
    let v = commande(
        "rechercher",
        &["--texte", "commande ete", "--limite", "1"],
        0,
    );
    assert_eq!(v["total"], 2);
    assert_eq!(v["resultats"].as_array().unwrap().len(), 1);
    let id = v["resultats"][0]["id"].as_str().unwrap();
    assert_eq!(
        commande("doublons", &[], 0)["resultats"][0]["motif"],
        "octets"
    );
    assert_eq!(
        commande("stockage", &[], 0)["resultats"][0]["volume"]["fichiers"],
        4
    );
    let modif = racine.join("lot.json");
    fs::write(
        &modif,
        json!({"favori":true,"ajouter":["Été"],"note":secret,"projet":"Support"}).to_string(),
    )
    .unwrap();
    let mut args = vec!["--id", id, "--modification", modif.to_str().unwrap()];
    let avant = commande("classer", &args, 0);
    assert!(!racine.join(".classement").exists());
    assert!(!racine.join("Support").exists());
    args.extend(["--appliquer", avant["plan"].as_str().unwrap()]);
    let chemin = dossier.join("b.png");
    let initial = fs::read(&chemin).unwrap();
    fs::write(&chemin, &png).unwrap();
    commande("classer", &args, 1);
    assert!(chemin.exists());
    fs::write(&chemin, initial).unwrap();
    assert_eq!(
        commande("classer", &args, 0)["resultats"][0]["applique"],
        true
    );
    assert!(racine.join("Support/2026-11/b.png").is_file());
    assert!(!chemin.exists());
    let classee = commande(
        "rechercher",
        &["--projet", "Support", "--texte", "été", "--chemins"],
        0,
    );
    assert_eq!(classee["resultats"][0]["id"], id);
    assert_eq!(classee["resultats"][0]["favori"], true);
    assert_eq!(classee["resultats"][0]["chemin"], "Support/2026-11/b.png");
    assert_eq!(
        commande("usages", &["--id", id], 0)["resultats"][0]["utilisations_connues"],
        0
    );
    assert_eq!(
        commande("inventaire", &["--projet", "Absent"], 0)["total"],
        0
    );
    fs::remove_file(prives.join("a.png")).unwrap();
    assert_eq!(commande("inventaire", &[], 3)["complet"], false);
    commande("inventaire", &["--limite", "0"], 2);
    fs::remove_dir_all(&racine).unwrap();
}

#[test]
fn les_objets_caches_disparaissent_du_png_et_jamais_les_masques() {
    use ccraft_coeur::{Document, ObjetAnnotation, aplatir};
    let dossier = std::env::temp_dir().join(format!("ccraft-objets-{}", std::process::id()));
    fs::create_dir_all(&dossier).unwrap();
    let modele = Document::lire(include_str!("../../essai/capture.json")).unwrap();
    let png = include_bytes!("../../essai/capture.png");
    let (mut d, _) = Document::nouveau("capture.png", png).unwrap();
    fs::write(dossier.join("capture.png"), png).unwrap();
    d.annotations = [0, 4, 6, 16, 11]
        .map(|i| modele.annotations[i].clone())
        .into();
    let mut attendue = d.clone();
    attendue.annotations = [2, 4].map(|i| d.annotations[i].clone()).into();
    for i in [0, 1, 3] {
        d.objets.insert(
            i,
            ObjetAnnotation {
                nom: format!("Nom privé {i}"),
                cache: true,
                groupe: Some(5),
                ..Default::default()
            },
        );
    }
    d.objets.entry(4).or_default().verrouille = true;
    assert_eq!(d.version(), 11);
    assert_eq!(Document::lire(&d.ecrire()).unwrap(), d);
    let doc = dossier.join("objets.json");
    let sortie = dossier.join("visible.png");
    let rendre = |d: &Document| {
        fs::write(&doc, d.ecrire()).unwrap();
        ccraft(&[
            "rendre",
            doc.to_str().unwrap(),
            "--sortie",
            sortie.to_str().unwrap(),
        ])
    };
    let r = rendre(&d);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        fs::read(&sortie).unwrap(),
        encoder_png(&aplatir(&attendue, png).unwrap().image).unwrap()
    );
    assert!(!String::from_utf8_lossy(&r.stdout).contains("Nom privé"));
    fs::remove_file(&sortie).unwrap();
    for i in [2, 28] {
        let mut fautif = d.clone();
        fautif.objets.entry(i).or_default().cache = true;
        assert!(!rendre(&fautif).status.success());
        assert!(!sortie.exists());
    }
    let mut json: Value = serde_json::from_str(&d.ecrire()).unwrap();
    json["version"] = 10.into();
    assert!(Document::lire(&json.to_string()).is_err());
    json["version"] = 11.into();
    json["objets"]["1"]["cache"] = false.into();
    assert!(Document::lire(&json.to_string()).is_err());
    json["objets"]["1"]["groupe"] = 6.into();
    assert!(Document::lire(&json.to_string()).is_err());
    fs::remove_dir_all(dossier).unwrap();
}
