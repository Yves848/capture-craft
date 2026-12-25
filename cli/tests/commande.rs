//! La commande `ccraft`, lancée comme un utilisateur la lance : un exécutable, des fichiers,
//! une sortie standard et un code de retour.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ccraft_coeur::{
    Annotation, Dessin, Document, ImageRvba, decoder_png, empreinte_sha256, encoder_png,
};
use serde_json::Value;

/// Un dossier propre à un essai, vidé à sa création et retiré à la fin de l'essai.
struct Dossier(PathBuf);

impl std::ops::Deref for Dossier {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Dossier {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dossier(nom: &str) -> Dossier {
    let dossier = std::env::temp_dir().join(format!("ccraft-essai-{}-{nom}", std::process::id()));
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(&dossier).unwrap();
    Dossier(dossier)
}

fn ccraft(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .args(arguments)
        .output()
        .unwrap()
}

fn chemin(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn json(sortie: &Output) -> Value {
    assert!(
        sortie.status.success(),
        "code {:?}, erreur : {}",
        sortie.status.code(),
        String::from_utf8_lossy(&sortie.stderr)
    );
    serde_json::from_slice(&sortie.stdout).unwrap()
}

fn erreur(sortie: &Output) -> String {
    String::from_utf8_lossy(&sortie.stderr).into_owned()
}

/// Une image dont chaque pixel diffère de ses voisins.
fn image(largeur: u32, hauteur: u32, sel: u8) -> ImageRvba {
    let mut octets = Vec::new();
    for i in 0..largeur * hauteur {
        octets.extend_from_slice(&[(i % 251) as u8 ^ sel, (i / 7) as u8, sel, 255]);
    }
    ImageRvba::new(largeur, hauteur, octets).unwrap()
}

fn poser_image(chemin: &Path, image: &ImageRvba) {
    fs::write(chemin, encoder_png(image).unwrap()).unwrap();
}

fn lire_image(chemin: &Path) -> ImageRvba {
    decoder_png(&fs::read(chemin).unwrap()).unwrap().image
}

/// Ajoute des annotations, écrites en JSON, à un document existant.
fn annoter(document: &Path, annotations: &str) {
    let mut contenu: Value = serde_json::from_slice(&fs::read(document).unwrap()).unwrap();
    contenu["annotations"] = serde_json::from_str(annotations).unwrap();
    fs::write(document, serde_json::to_vec_pretty(&contenu).unwrap()).unwrap();
}

const UN_MASQUE: &str = r##"[{"type":"masque","zone":{"x":2,"y":3,"largeur":5,"hauteur":4},"motif":{"genre":"aplat","couleur":"#000000"}}]"##;

#[test]
fn nouveau_puis_rendre_sans_annotation_rend_l_image() {
    let d = dossier("sans-annotation");
    let origine = image(30, 20, 1);
    poser_image(&d.join("capture.png"), &origine);

    let cree = json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    assert_eq!(cree["commande"], "nouveau");
    assert_eq!(
        cree["fichier"],
        chemin(&fs::canonicalize(&d).unwrap().join("capture.json"))
    );
    assert_eq!(cree["origine"]["fichier"], "capture.png");
    assert_eq!(cree["origine"]["largeur"], 30);
    assert_eq!(cree["avertissements"], serde_json::json!([]));

    let rendu = json(&ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]));
    assert_eq!(rendu["commande"], "rendre");
    assert_eq!(
        (rendu["largeur"].as_u64(), rendu["hauteur"].as_u64()),
        (Some(30), Some(20))
    );
    assert_eq!(
        (rendu["annotations"].as_u64(), rendu["masques"].as_u64()),
        (Some(0), Some(0))
    );
    let produit = PathBuf::from(rendu["fichier"].as_str().unwrap());
    assert_eq!(
        rendu["sha256"],
        empreinte_sha256(&fs::read(&produit).unwrap())
    );
    assert_eq!(lire_image(&produit), origine);
}

#[test]
fn rendre_aplatit_les_masques() {
    let d = dossier("masque");
    let origine = image(30, 20, 2);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    annoter(&d.join("capture.json"), UN_MASQUE);

    let rendu = json(&ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]));
    assert_eq!(
        (rendu["annotations"].as_u64(), rendu["masques"].as_u64()),
        (Some(1), Some(1))
    );
    let aplatie = lire_image(&d.join("aplatie.png"));
    assert_eq!(aplatie.pixel(2, 3), [0, 0, 0, 255]);
    assert_eq!(aplatie.pixel(6, 6), [0, 0, 0, 255]);
    assert_eq!(aplatie.pixel(7, 6), origine.pixel(7, 6));
    // L'image d'origine, elle, n'a pas bougé : c'est elle que le document annote.
    assert_eq!(lire_image(&d.join("capture.png")), origine);
}

#[test]
fn le_document_retrouve_son_image_depuis_un_autre_dossier() {
    let d = dossier("autre-dossier");
    fs::create_dir_all(d.join("originaux")).unwrap();
    fs::create_dir_all(d.join("documents")).unwrap();
    poser_image(&d.join("originaux/capture.png"), &image(12, 8, 3));
    let cree = json(&ccraft(&[
        "nouveau",
        chemin(&d.join("originaux/capture.png")),
        "--sortie",
        chemin(&d.join("documents/capture.json")),
    ]));
    assert_eq!(cree["origine"]["fichier"], "../originaux/capture.png");
    json(&ccraft(&[
        "rendre",
        chemin(&d.join("documents/capture.json")),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]));
}

/// La panne que l'empreinte ferme : une autre image, de même taille, au même nom.
#[test]
fn rendre_refuse_une_image_d_origine_remplacee() {
    let d = dossier("origine-remplacee");
    poser_image(&d.join("capture.png"), &image(30, 20, 4));
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    annoter(&d.join("capture.json"), UN_MASQUE);
    poser_image(&d.join("capture.png"), &image(30, 20, 5));

    let sortie = ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(sortie.stdout.is_empty());
    assert!(
        erreur(&sortie).contains("n'est pas l'image que ce document annote"),
        "{}",
        erreur(&sortie)
    );
    assert!(!d.join("aplatie.png").exists());
}

#[test]
fn rendre_ne_remplace_jamais_l_image_d_origine_ni_le_document() {
    let d = dossier("remplacer-origine");
    let origine = image(30, 20, 6);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    annoter(&d.join("capture.json"), UN_MASQUE);
    let document = fs::read(d.join("capture.json")).unwrap();

    // Écrit autrement, le même fichier : le refus porte sur le fichier, pas sur le texte.
    let detour = d.join("x/../capture.png");
    fs::create_dir_all(d.join("x")).unwrap();
    for cible in [chemin(&detour), chemin(&d.join("capture.json"))] {
        let sortie = ccraft(&[
            "rendre",
            chemin(&d.join("capture.json")),
            "--sortie",
            cible,
            "--ecraser",
        ]);
        assert_eq!(sortie.status.code(), Some(1), "{cible}");
        assert!(
            erreur(&sortie).contains("remplacerait"),
            "{}",
            erreur(&sortie)
        );
    }
    assert_eq!(lire_image(&d.join("capture.png")), origine);
    assert_eq!(fs::read(d.join("capture.json")).unwrap(), document);
}

/// Fait de `alias` un autre nom de `original`, et vérifie qu'il l'est.
///
/// Sur un système de fichiers qui ne distingue pas la casse — APFS, celui des Mac —,
/// `Capture.PNG` désigne déjà `capture.png` : c'est le cas même que le test veut éprouver, et
/// le lier échouerait (A-18). Ailleurs, un lien physique en fait un autre nom du même fichier.
#[cfg(unix)]
fn autre_nom(original: &Path, alias: &Path) {
    use std::os::unix::fs::MetadataExt;
    if !alias.exists() {
        fs::hard_link(original, alias).unwrap();
    }
    let identite = |p: &Path| {
        let m = fs::metadata(p).unwrap();
        (m.dev(), m.ino())
    };
    assert_eq!(
        identite(alias),
        identite(original),
        "{} existe déjà, et c'est un autre fichier que {}",
        alias.display(),
        original.display()
    );
}

/// Sous macOS et Windows, `Capture.PNG` et `capture.png` sont le même fichier. Sur un système
/// de fichiers qui distingue la casse, un lien physique est un autre nom du même fichier, et
/// il éprouve la même garde : l'identité, pas le chemin.
#[cfg(unix)]
#[test]
fn rendre_reconnait_l_image_d_origine_sous_un_autre_nom() {
    let d = dossier("autre-nom");
    let origine = image(30, 20, 10);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    annoter(&d.join("capture.json"), UN_MASQUE);
    autre_nom(&d.join("capture.png"), &d.join("Capture.PNG"));
    autre_nom(&d.join("capture.json"), &d.join("Capture.JSON"));

    for cible in ["Capture.PNG", "Capture.JSON"] {
        let sortie = ccraft(&[
            "rendre",
            chemin(&d.join("capture.json")),
            "--sortie",
            chemin(&d.join(cible)),
            "--ecraser",
        ]);
        assert_eq!(sortie.status.code(), Some(1), "{cible}");
        assert!(
            erreur(&sortie).contains("remplacerait"),
            "{}",
            erreur(&sortie)
        );
    }
    let nouveau = ccraft(&[
        "nouveau",
        chemin(&d.join("capture.png")),
        "--sortie",
        chemin(&d.join("Capture.PNG")),
        "--ecraser",
    ]);
    assert_eq!(nouveau.status.code(), Some(1));
    assert!(
        erreur(&nouveau).contains("remplacerait"),
        "{}",
        erreur(&nouveau)
    );
    assert_eq!(lire_image(&d.join("capture.png")), origine);
}

#[test]
fn rien_ne_s_ecrase_sans_le_demander() {
    let d = dossier("ecraser");
    poser_image(&d.join("capture.png"), &image(10, 10, 7));
    fs::write(d.join("capture.json"), "déjà là").unwrap();
    let sortie = ccraft(&["nouveau", chemin(&d.join("capture.png"))]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(erreur(&sortie).contains("--ecraser"), "{}", erreur(&sortie));
    assert_eq!(
        fs::read_to_string(d.join("capture.json")).unwrap(),
        "déjà là"
    );

    json(&ccraft(&[
        "nouveau",
        chemin(&d.join("capture.png")),
        "--ecraser",
    ]));
    fs::write(d.join("aplatie.png"), "déjà là").unwrap();
    let (document, aplatie) = (d.join("capture.json"), d.join("aplatie.png"));
    let rendre = |ecraser: bool| {
        let mut arguments = vec!["rendre", chemin(&document), "--sortie", chemin(&aplatie)];
        if ecraser {
            arguments.push("--ecraser");
        }
        ccraft(&arguments)
    };
    assert_eq!(rendre(false).status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(d.join("aplatie.png")).unwrap(),
        "déjà là"
    );
    json(&rendre(true));
    assert_eq!(lire_image(&d.join("aplatie.png")), image(10, 10, 7));
    // Aucun fichier provisoire ne traîne.
    let restes: Vec<_> = fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|nom| nom.starts_with('.'))
        .collect();
    assert_eq!(restes, Vec::<String>::new());
}

#[test]
fn rendre_refuse_un_document_trop_recent_en_le_disant() {
    let d = dossier("version");
    poser_image(&d.join("capture.png"), &image(10, 10, 8));
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let texte = fs::read_to_string(d.join("capture.json")).unwrap();
    fs::write(
        d.join("capture.json"),
        texte.replace(
            "\"version\": 1",
            &format!("\"version\": {}", ccraft_coeur::VERSION + 1),
        ),
    )
    .unwrap();
    let sortie = ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("a.png")),
    ]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(
        erreur(&sortie).contains(&format!("version {}", ccraft_coeur::VERSION + 1)),
        "{}",
        erreur(&sortie)
    );
    assert!(!d.join("a.png").exists());
}

#[test]
fn un_profil_de_couleur_perdu_se_dit() {
    use image::ImageEncoder;
    use image::codecs::png::PngEncoder;
    let d = dossier("profil");
    let origine = image(10, 10, 9);
    let mut png = Vec::new();
    let mut encodeur = PngEncoder::new(&mut png);
    encodeur.set_icc_profile(vec![0u8; 132]).unwrap();
    encodeur
        .write_image(origine.octets(), 10, 10, image::ExtendedColorType::Rgba8)
        .unwrap();
    fs::write(d.join("capture.png"), png).unwrap();

    let cree = ccraft(&["nouveau", chemin(&d.join("capture.png"))]);
    assert!(erreur(&cree).contains("avertissement"), "{}", erreur(&cree));
    assert_eq!(json(&cree)["avertissements"].as_array().unwrap().len(), 1);
    let rendu = ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("a.png")),
    ]);
    assert!(
        erreur(&rendu).contains("profil de couleur"),
        "{}",
        erreur(&rendu)
    );
    assert_eq!(json(&rendu)["avertissements"].as_array().unwrap().len(), 1);
    // L'image aplatie ne porte pas le profil : elle ne porte que ses pixels.
    let aplatie = fs::read(d.join("a.png")).unwrap();
    assert!(!aplatie.windows(4).any(|w| w == b"iCCP"));
    assert_eq!(lire_image(&d.join("a.png")), origine);
}

#[test]
fn un_mauvais_appel_rend_2_et_l_aide() {
    for arguments in [
        vec![],
        vec!["capturer"],
        vec!["rendre"],
        vec!["rendre", "doc.json"],
        vec!["rendre", "doc.json", "--sortie"],
        vec!["rendre", "a.json", "b.json", "--sortie", "x.png"],
        vec!["nouveau", "a.png", "--force"],
        vec!["nouveau", "a.png", "--filigrane", "c.json"],
        vec!["rendre", "doc.json", "--sortie", "x.png", "--filigrane"],
        vec![
            "rendre", "doc.json", "--sortie", "x.png", "--zone", "0,0,1,1",
        ],
        vec!["reperer", "a.png"],
        vec!["reperer", "a.png", "--sortie", "x.png", "--zone"],
        vec!["reperer", "a.png", "--sortie", "x.png", "--zone", "1,2,3"],
        vec!["reperer", "a.png", "--sortie", "x.png", "--zone", "1,2,0,4"],
        vec![
            "reperer", "a.png", "--sortie", "x.png", "--zone", "-1,2,3,4",
        ],
        vec![
            "reperer",
            "a.png",
            "--sortie",
            "x.png",
            "--filigrane",
            "c.json",
        ],
        vec!["accoler", "a.json"],
        vec!["accoler", "a.json", "--sortie", "x.json", "--cote", "bas"],
        vec![
            "accoler", "a.json", "--piece", "b.png", "--sortie", "x.json",
        ],
        vec![
            "accoler", "a.json", "--piece", "b.png", "--sortie", "x.json", "--cote", "dessous",
        ],
        vec![
            "accoler", "a.json", "--piece", "b.png", "--sortie", "x.png", "--cote", "bas",
        ],
        vec![
            "accoler", "a.json", "--piece", "b.png", "--sortie", "x.json", "--cote", "bas",
            "--zone", "1,2,3,4",
        ],
        vec![
            "rendre", "doc.json", "--sortie", "x.png", "--piece", "b.png",
        ],
        vec!["tampons", "coche"],
        vec!["tamponner", "doc.json"],
        vec!["tamponner", "doc.json", "--zone", "1,2,3"],
        vec!["tamponner", "doc.json", "--tampon", "coche"],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "licorne",
            "--zone",
            "1,2,3",
        ],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "coche",
            "--zone",
            "1,2",
        ],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "coche",
            "--zone",
            "1,2,0",
        ],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "coche",
            "--zone",
            "1,2,3",
            "--opacite",
            "0",
        ],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "coche",
            "--zone",
            "1,2,3",
            "--rotation",
            "un",
        ],
        vec![
            "tamponner",
            "doc.json",
            "--tampon",
            "coche",
            "--zone",
            "1,2,3",
            "--partout",
        ],
        vec!["detourer", "a.png"],
        vec![
            "detourer",
            "a.png",
            "--sortie",
            "x.png",
            "--tolerance",
            "101",
        ],
        vec!["detourer", "a.png", "--sortie", "x.png", "--zone", "1,2,3"],
        vec!["detourer", "a.png", "--sortie", "x.png", "--opacite", "50"],
        vec!["aide", "inconnu"],
        vec!["aide", "document", "configuration"],
        vec!["mode-operatoire"],
        vec!["mode-operatoire", "--sortie", "x"],
        vec!["mode-operatoire", "--etape", "a.png"],
        vec!["mode-operatoire", "--sortie", "x", "--etape"],
        vec!["mode-operatoire", "--sortie", "x", "a.png"],
        vec![
            "mode-operatoire",
            "--sortie",
            "x",
            "--legende",
            "t",
            "--etape",
            "a.png",
        ],
        vec![
            "mode-operatoire",
            "--sortie",
            "x",
            "--etape",
            "a.png",
            "--legende",
            "t",
            "--legende",
            "u",
        ],
        vec![
            "mode-operatoire",
            "--sortie",
            "x",
            "--sortie",
            "y",
            "--etape",
            "a.png",
        ],
        vec![
            "mode-operatoire",
            "--sortie",
            "x",
            "--etape",
            "a.png",
            "--ecraser",
        ],
    ] {
        let sortie = ccraft(&arguments);
        assert_eq!(sortie.status.code(), Some(2), "{arguments:?}");
        assert!(erreur(&sortie).contains("USAGE"), "{arguments:?}");
        assert!(sortie.stdout.is_empty(), "{arguments:?}");
    }
    let aide = ccraft(&["--aide"]);
    assert!(aide.status.success());
    assert!(String::from_utf8_lossy(&aide.stdout).contains("ccraft rendre"));
}

#[test]
fn un_fichier_absent_rend_1() {
    let d = dossier("absent");
    let sortie = ccraft(&[
        "rendre",
        chemin(&d.join("rien.json")),
        "--sortie",
        chemin(&d.join("a.png")),
    ]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(erreur(&sortie).contains("rien.json"), "{}", erreur(&sortie));
}

/// Une configuration de Capture-Craft dont le filigrane porte ce texte — demandé nulle part :
/// `--filigrane` suffit à le poser.
fn configuration(chemin: &Path, texte: &str) {
    let json = serde_json::json!({
        "format": "capture-craft/configuration",
        "version": 1,
        "filigrane": {
            "a_la_copie": false,
            "a_l_enregistrement": false,
            "dessin": {
                "texte": texte,
                "graisse": "grasse",
                "couleur": "#ffffff",
                "lisere": "#000000",
                "opacite": 100,
                "hauteur": { "type": "fixe", "pixels": 12 },
                "angle": 0,
                "disposition": { "type": "ancre", "ancre": "bas_droite", "marge": 0 }
            }
        }
    });
    fs::write(chemin, serde_json::to_vec_pretty(&json).unwrap()).unwrap();
}

#[test]
fn rendre_pose_le_filigrane_d_une_configuration() {
    let d = dossier("filigrane");
    let origine = image(120, 40, 3);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    annoter(&d.join("capture.json"), UN_MASQUE);
    configuration(&d.join("configuration.json"), "YG");

    let sans = json(&ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("sans.png")),
    ]));
    assert_eq!(sans["filigrane"], Value::Null);
    let avec = json(&ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("avec.png")),
        "--filigrane",
        chemin(&d.join("configuration.json")),
    ]));
    assert_eq!(
        avec["filigrane"],
        chemin(&fs::canonicalize(d.join("configuration.json")).unwrap())
    );
    assert_ne!(avec["sha256"], sans["sha256"]);
    let (sans, avec) = (
        lire_image(&d.join("sans.png")),
        lire_image(&d.join("avec.png")),
    );
    // Le masque est sous le filigrane, et le haut gauche de l'image n'a pas bougé.
    assert_eq!(avec.pixel(2, 3), [0, 0, 0, 255]);
    for (x, y) in [(0, 0), (10, 10), (59, 19)] {
        assert_eq!(avec.pixel(x, y), sans.pixel(x, y), "({x}, {y})");
    }
    // Le filigrane est en bas à droite.
    let touche = (28..40).any(|y| (60..120).any(|x| avec.pixel(x, y) != sans.pixel(x, y)));
    assert!(touche);
    // L'image d'origine, elle, ne le porte pas.
    assert_eq!(lire_image(&d.join("capture.png")), origine);
}

/// Un filigrane qui ne se dessine pas refuse le rendu, avant d'écrire quoi que ce soit : une
/// image sortie sans lui serait plausible et fausse.
#[test]
fn un_filigrane_qui_ne_se_dessine_pas_refuse_le_rendu() {
    let d = dossier("filigrane-refuse");
    poser_image(&d.join("capture.png"), &image(30, 20, 4));
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    for (texte, motif) in [("中", "中"), ("", "rien à poser")] {
        configuration(&d.join("configuration.json"), texte);
        let sortie = ccraft(&[
            "rendre",
            chemin(&d.join("capture.json")),
            "--sortie",
            chemin(&d.join("aplatie.png")),
            "--filigrane",
            chemin(&d.join("configuration.json")),
        ]);
        assert_eq!(sortie.status.code(), Some(1), "{texte:?}");
        assert!(erreur(&sortie).contains(motif), "{}", erreur(&sortie));
        assert!(!d.join("aplatie.png").exists());
    }
}

/// Un agent lit le format dans le `ccraft` qu'il a sous la main (ADR 0027) : l'aide rend la
/// documentation du dépôt telle quelle, précédée de la version qui la lit.
#[test]
fn l_aide_rend_le_format_que_lit_cette_version() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
    for (sujet, fichier) in [
        ("document", "format-document.md"),
        ("configuration", "format-configuration.md"),
        ("bibliotheque", "bibliotheque.md"),
        ("comparer", "comparaison.md"),
        ("diffusion", "diffusion.md"),
        ("extraire", "extraction.md"),
        ("extraction", "extraction.md"),
        ("guide", "guides.md"),
        ("inspecter", "mesures.md"),
        ("maquette", "maquettes.md"),
        ("raccourcir", "raccourcir.md"),
        ("relecture", "relecture.md"),
        ("studio", "studio.md"),
    ] {
        let sortie = ccraft(&["aide", sujet]);
        assert!(sortie.status.success(), "{sujet}");
        let texte = String::from_utf8(sortie.stdout).unwrap();
        let attendu = fs::read_to_string(docs.join(fichier)).unwrap();
        assert!(texte.ends_with(&attendu), "aide {sujet} : pas {fichier}");
        assert!(
            texte.starts_with(&format!(
                "<!-- ccraft {} : docs/{fichier}",
                env!("CARGO_PKG_VERSION")
            )),
            "{sujet}"
        );
    }
    let aide = String::from_utf8(ccraft(&["aide"]).stdout).unwrap();
    assert!(aide.contains("ccraft reperer"));
    assert!(aide.contains("ccraft aide [document | configuration]"));
    let refus = ccraft(&["aide", "inconnu"]);
    assert_eq!(refus.status.code(), Some(2));
    assert!(String::from_utf8(refus.stderr).unwrap().contains("maquette"));
}

/// Ce que `reperer` écrit, lu de sa sortie en JSON : l'agrandissement, le pas de la grille
/// en largeur, et où tombe le coin de la zone dans l'image de travail.
fn planche(sortie: &Value) -> (u32, u32, u32, u32) {
    let n = |v: &Value| u32::try_from(v.as_u64().unwrap()).unwrap();
    (
        n(&sortie["echelle"]),
        n(&sortie["pas"]["x"]),
        n(&sortie["decalage"][0]),
        n(&sortie["decalage"][1]),
    )
}

/// Un pixel de l'image, au milieu de son agrandissement dans l'image de travail : loin des
/// traits de la grille, qui tombent sur la frontière des pixels.
fn agrandi(travail: &ImageRvba, sortie: &Value, zone: (u32, u32), x: u32, y: u32) -> [u8; 4] {
    let (echelle, _, gauche, haut) = planche(sortie);
    travail.pixel(
        gauche + (x - zone.0) * echelle + echelle / 2,
        haut + (y - zone.1) * echelle + echelle / 2,
    )
}

#[test]
fn reperer_montre_la_zone_pixel_pour_pixel_sous_sa_grille() {
    let d = dossier("reperer-zone");
    let origine = image(300, 200, 5);
    poser_image(&d.join("capture.png"), &origine);
    let sortie = json(&ccraft(&[
        "reperer",
        chemin(&d.join("capture.png")),
        "--zone",
        "40,30,50,20",
        "--sortie",
        chemin(&d.join("reperes.png")),
    ]));
    assert_eq!(sortie["commande"], "reperer");
    assert_eq!(
        sortie["zone"],
        serde_json::json!({ "x": 40, "y": 30, "largeur": 50, "hauteur": 20 })
    );
    assert_eq!(
        sortie["image"],
        serde_json::json!({ "largeur": 300, "hauteur": 200 })
    );
    let (echelle, pas, gauche, haut) = planche(&sortie);
    assert!(echelle > 1, "une zone de 50 pixels s'agrandit");
    let travail = lire_image(&d.join("reperes.png"));
    assert_eq!(
        (travail.largeur(), travail.hauteur()),
        (gauche + 50 * echelle, haut + 20 * echelle)
    );
    assert_eq!(sortie["largeur"], travail.largeur());

    // Chaque pixel de la zone est là, à sa place, tel quel : ni lissé, ni décalé.
    for y in 30..50 {
        for x in 40..90 {
            assert_eq!(
                agrandi(&travail, &sortie, (40, 30), x, y),
                origine.pixel(x, y),
                "({x}, {y})"
            );
        }
    }
    // La grille passe sur les multiples du pas, à la frontière des pixels.
    let ligne = 40u32.div_ceil(pas) * pas;
    assert!(ligne < 90, "une ligne au moins traverse la zone");
    let xs = gauche + (ligne - 40) * echelle;
    let ys = haut + 5 * echelle + echelle / 2;
    assert_ne!(travail.pixel(xs, ys), origine.pixel(ligne, 35));
    // Les bandeaux sont blancs, hors des chiffres.
    assert_eq!(
        travail.pixel(0, travail.hauteur() - 1),
        [255, 255, 255, 255]
    );
    assert_eq!(
        travail.pixel(travail.largeur() - 1, 0),
        [255, 255, 255, 255]
    );
}

/// Un document se repère rendu : ses masques posés, mais pas son cadre, pour que les
/// coordonnées de la grille soient celles qu'on écrit dans le document.
#[test]
fn reperer_un_document_montre_ses_masques_sans_son_cadre() {
    let d = dossier("reperer-document");
    let origine = image(60, 40, 6);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let document = d.join("capture.json");
    let mut contenu: Value = serde_json::from_slice(&fs::read(&document).unwrap()).unwrap();
    contenu["version"] = 2.into();
    contenu["annotations"] = serde_json::from_str(UN_MASQUE).unwrap();
    contenu["cadre"] = serde_json::json!({ "marge": 10, "fond": "#ff0000" });
    fs::write(&document, serde_json::to_vec_pretty(&contenu).unwrap()).unwrap();

    let sortie = json(&ccraft(&[
        "reperer",
        chemin(&document),
        "--sortie",
        chemin(&d.join("reperes.png")),
    ]));
    assert_eq!(
        sortie["zone"],
        serde_json::json!({ "x": 0, "y": 0, "largeur": 60, "hauteur": 40 })
    );
    let (echelle, _, gauche, haut) = planche(&sortie);
    let travail = lire_image(&d.join("reperes.png"));
    assert_eq!(
        (travail.largeur(), travail.hauteur()),
        (gauche + 60 * echelle, haut + 40 * echelle),
        "le cadre et sa marge n'y sont pas"
    );
    // Le masque couvre x 2..7, y 3..7.
    for (x, y) in [(2, 3), (6, 6), (4, 5)] {
        assert_eq!(agrandi(&travail, &sortie, (0, 0), x, y), [0, 0, 0, 255]);
    }
    for (x, y) in [(7, 6), (1, 3), (30, 20)] {
        assert_eq!(
            agrandi(&travail, &sortie, (0, 0), x, y),
            origine.pixel(x, y)
        );
    }
}

/// Garde de `document` la zone `[x, y, largeur, hauteur]` : un rognage (ADR 0059).
fn recadrer(document: &Path, [x, y, largeur, hauteur]: [u32; 4]) {
    let mut contenu: Value = serde_json::from_slice(&fs::read(document).unwrap()).unwrap();
    contenu["version"] = 10.into();
    contenu["rognage"] =
        serde_json::json!({ "x": x, "y": y, "largeur": largeur, "hauteur": hauteur });
    fs::write(document, serde_json::to_vec_pretty(&contenu).unwrap()).unwrap();
}

/// Un document recadré se repère dans ce qui en reste, gradué en pixels de l'image d'origine :
/// lues sur l'image rognée, les coordonnées d'un masque le poseraient à côté de ce qu'il doit
/// couvrir.
#[test]
fn reperer_un_document_recadre_garde_les_coordonnees_de_l_origine() {
    let d = dossier("reperer-recadre");
    let origine = image(60, 40, 6);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let document = d.join("capture.json");
    recadrer(&document, [20, 10, 24, 16]);
    let reperer = |zone: &[&str]| {
        let sortie = d.join("reperes.png");
        let mut arguments = vec!["reperer", chemin(&document), "--sortie", chemin(&sortie)];
        arguments.push("--ecraser");
        arguments.extend(zone);
        json(&ccraft(&arguments))
    };
    let sortie = reperer(&[]);
    assert_eq!(
        sortie["zone"],
        serde_json::json!({ "x": 20, "y": 10, "largeur": 24, "hauteur": 16 })
    );
    assert_eq!(
        sortie["image"],
        serde_json::json!({ "largeur": 60, "hauteur": 40 })
    );
    let travail = lire_image(&d.join("reperes.png"));
    for (x, y) in [(21, 11), (33, 17), (42, 24)] {
        assert_eq!(
            agrandi(&travail, &sortie, (20, 10), x, y),
            origine.pixel(x, y),
            "({x}, {y})"
        );
    }
    // Ce qui est coupé se regarde encore, en le demandant.
    let sortie = reperer(&["--zone", "0,0,10,10"]);
    let travail = lire_image(&d.join("reperes.png"));
    assert_eq!(
        agrandi(&travail, &sortie, (0, 0), 3, 3),
        origine.pixel(3, 3)
    );
}

#[test]
fn reperer_ramene_une_zone_qui_deborde_et_refuse_une_zone_dehors() {
    let d = dossier("reperer-limites");
    poser_image(&d.join("capture.png"), &image(300, 200, 7));
    let deborde = ccraft(&[
        "reperer",
        chemin(&d.join("capture.png")),
        "--zone",
        "290,190,50,50",
        "--sortie",
        chemin(&d.join("bord.png")),
    ]);
    assert!(erreur(&deborde).contains("dépasse"), "{}", erreur(&deborde));
    let deborde = json(&deborde);
    assert_eq!(
        deborde["zone"],
        serde_json::json!({ "x": 290, "y": 190, "largeur": 10, "hauteur": 10 })
    );
    assert_eq!(deborde["avertissements"].as_array().unwrap().len(), 1);

    let dehors = ccraft(&[
        "reperer",
        chemin(&d.join("capture.png")),
        "--zone",
        "300,0,10,10",
        "--sortie",
        chemin(&d.join("dehors.png")),
    ]);
    assert_eq!(dehors.status.code(), Some(1));
    assert!(
        erreur(&dehors).contains("hors de l'image"),
        "{}",
        erreur(&dehors)
    );
    assert!(!d.join("dehors.png").exists());
}

/// L'image de travail ne remplace jamais ce qu'elle montre : ni l'image, ni le document, ni
/// son image d'origine — même avec --ecraser.
#[test]
fn reperer_ne_remplace_ni_l_image_ni_le_document() {
    let d = dossier("reperer-garde");
    let origine = image(30, 20, 8);
    poser_image(&d.join("capture.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let document = fs::read(d.join("capture.json")).unwrap();
    for (source, sortie) in [
        ("capture.png", "capture.png"),
        ("capture.json", "capture.png"),
        ("capture.json", "capture.json"),
    ] {
        let refus = ccraft(&[
            "reperer",
            chemin(&d.join(source)),
            "--sortie",
            chemin(&d.join(sortie)),
            "--ecraser",
        ]);
        assert_eq!(refus.status.code(), Some(1), "{source} → {sortie}");
    }
    assert_eq!(lire_image(&d.join("capture.png")), origine);
    assert_eq!(fs::read(d.join("capture.json")).unwrap(), document);

    let reperes = d.join("reperes.png");
    fs::write(&reperes, b"autre chose").unwrap();
    let refus = ccraft(&[
        "reperer",
        chemin(&d.join("capture.png")),
        "--sortie",
        chemin(&reperes),
    ]);
    assert_eq!(refus.status.code(), Some(1));
    assert_eq!(fs::read(&reperes).unwrap(), b"autre chose");
}

/// Une bande large et basse — une ligne de texte — a des lignes dans sa hauteur aussi : avec
/// le pas de son grand côté, elle n'en aurait aucune, et rien n'y situerait un bord haut ou
/// bas. Constaté par un agent qui suivait le skill, sur une zone de 800 × 60.
#[test]
fn reperer_quadrille_aussi_une_bande_etroite() {
    let d = dossier("reperer-bande");
    let origine = image(300, 200, 9);
    poser_image(&d.join("capture.png"), &origine);
    let sortie = json(&ccraft(&[
        "reperer",
        chemin(&d.join("capture.png")),
        "--zone",
        "0,30,300,24",
        "--sortie",
        chemin(&d.join("bande.png")),
    ]));
    let pas_y = u32::try_from(sortie["pas"]["y"].as_u64().unwrap()).unwrap();
    assert!(
        pas_y * 2 <= 24,
        "deux lignes au moins dans 24 pixels de haut — pas de {pas_y}"
    );
    // La ligne d'ordonnée 30 + pas_y est tracée, au milieu de la bande.
    let (echelle, _, gauche, haut) = planche(&sortie);
    let travail = lire_image(&d.join("bande.png"));
    let (x, y) = (gauche + 150 * echelle + echelle / 2, haut + pas_y * echelle);
    assert_ne!(travail.pixel(x, y), origine.pixel(150, 30 + pas_y));
}

// --- accoler (issue #37, ADR 0035) ----------------------------------------------------------

/// Deux captures et leurs documents : `01.png`, 30 × 20, et `02.png`, 20 × 10, masquée.
fn deux_captures(d: &Path) -> (ImageRvba, ImageRvba) {
    let (a, b) = (image(30, 20, 1), image(20, 10, 2));
    poser_image(&d.join("01.png"), &a);
    poser_image(&d.join("02.png"), &b);
    json(&ccraft(&["nouveau", chemin(&d.join("01.png"))]));
    json(&ccraft(&["nouveau", chemin(&d.join("02.png"))]));
    annoter(&d.join("02.json"), UN_MASQUE);
    (a, b)
}

#[test]
fn accoler_pose_la_piece_et_ses_masques_contre_le_cote_nomme() {
    let d = dossier("accoler");
    let (a, b) = deux_captures(&d);
    let document_avant = fs::read(d.join("02.json")).unwrap();
    let sortie = json(&ccraft(&[
        "accoler",
        chemin(&d.join("01.json")),
        "--piece",
        chemin(&d.join("02.json")),
        "--cote",
        "bas",
        "--sortie",
        chemin(&d.join("assemblage.json")),
    ]));
    let reel = fs::canonicalize(&*d).unwrap();
    assert_eq!(sortie["commande"], "accoler");
    assert_eq!(sortie["cote"], "bas");
    assert_eq!(sortie["fichier"], chemin(&reel.join("assemblage.json")));
    assert_eq!(sortie["image"], chemin(&reel.join("assemblage.png")));
    assert_eq!(sortie["capture"], serde_json::json!([0, 0]));
    assert_eq!(sortie["piece"], serde_json::json!([5, 20]));
    assert_eq!(
        (sortie["annotations"].as_u64(), sortie["masques"].as_u64()),
        (Some(1), Some(1))
    );
    assert_eq!(sortie["origine"]["fichier"], "assemblage.png");
    assert_eq!(
        (
            sortie["origine"]["largeur"].as_u64(),
            sortie["origine"]["hauteur"].as_u64()
        ),
        (Some(30), Some(30))
    );
    assert_eq!(
        sortie["origine"]["sha256"],
        empreinte_sha256(&fs::read(d.join("assemblage.png")).unwrap())
    );
    assert_eq!(sortie["avertissements"], serde_json::json!([]));

    // L'image d'origine assemblée porte les deux images, sans masque : c'est l'original.
    let origine = lire_image(&d.join("assemblage.png"));
    assert_eq!(origine.pixel(7, 5), a.pixel(7, 5));
    assert_eq!(origine.pixel(7, 23), b.pixel(2, 3));
    assert_eq!(
        origine.pixel(0, 25),
        [0, 0, 0, 0],
        "à côté de la pièce, rien"
    );

    // Rendue, le masque de la pièce est tombé avec elle.
    json(&ccraft(&[
        "rendre",
        chemin(&d.join("assemblage.json")),
        "--sortie",
        chemin(&d.join("rendu.png")),
    ]));
    let rendu = lire_image(&d.join("rendu.png"));
    assert_eq!(rendu.pixel(7, 5), a.pixel(7, 5));
    for (x, y) in [(7, 23), (11, 26)] {
        assert_eq!(rendu.pixel(x, y), [0, 0, 0, 255], "({x}, {y}) masqué");
    }
    assert_eq!(
        rendu.pixel(12, 23),
        b.pixel(7, 3),
        "hors du masque, la pièce"
    );
    assert_eq!(rendu.pixel(29, 25), [0, 0, 0, 0]);

    // Les fichiers donnés n'ont pas bougé.
    assert_eq!(lire_image(&d.join("01.png")), a);
    assert_eq!(lire_image(&d.join("02.png")), b);
    assert_eq!(fs::read(d.join("02.json")).unwrap(), document_avant);
}

#[test]
fn accoler_prend_aussi_une_image_telle_quelle() {
    let d = dossier("accoler-image");
    let (a, b) = deux_captures(&d);
    let sortie = json(&ccraft(&[
        "accoler",
        chemin(&d.join("01.png")),
        "--piece",
        chemin(&d.join("02.png")),
        "--cote",
        "gauche",
        "--sortie",
        chemin(&d.join("assemblage.json")),
    ]));
    assert_eq!(sortie["capture"], serde_json::json!([20, 0]));
    assert_eq!(sortie["piece"], serde_json::json!([0, 5]));
    assert_eq!(
        sortie["annotations"].as_u64(),
        Some(0),
        "une image, sans son document"
    );
    let origine = lire_image(&d.join("assemblage.png"));
    assert_eq!((origine.largeur(), origine.hauteur()), (50, 20));
    assert_eq!(origine.pixel(20, 0), a.pixel(0, 0));
    assert_eq!(origine.pixel(2, 8), b.pixel(2, 3));
}

#[test]
fn accoler_ne_remplace_aucun_fichier_donne() {
    let d = dossier("accoler-protege");
    deux_captures(&d);
    let avant: Vec<_> = ["01.png", "01.json", "02.png", "02.json"]
        .iter()
        .map(|f| fs::read(d.join(f)).unwrap())
        .collect();
    // Le document de la capture, son image d'origine, la pièce : même avec --ecraser.
    for (sortie, piece) in [
        ("01.json", "02.png"),
        ("02.json", "02.png"),
        ("02.json", "02.json"),
    ] {
        let resultat = ccraft(&[
            "accoler",
            chemin(&d.join("01.json")),
            "--piece",
            chemin(&d.join(piece)),
            "--cote",
            "droite",
            "--sortie",
            chemin(&d.join(sortie)),
            "--ecraser",
        ]);
        assert_eq!(resultat.status.code(), Some(1), "{sortie}");
        assert!(
            erreur(&resultat).contains("l'un des fichiers donnés"),
            "{}",
            erreur(&resultat)
        );
    }
    let apres: Vec<_> = ["01.png", "01.json", "02.png", "02.json"]
        .iter()
        .map(|f| fs::read(d.join(f)).unwrap())
        .collect();
    assert_eq!(apres, avant);

    // Un document assemblé qui existe déjà : refusé sans --ecraser, et son image n'est pas
    // écrite pour autant — elle ne serait désignée par rien.
    fs::write(d.join("x.json"), "à garder").unwrap();
    let resultat = ccraft(&[
        "accoler",
        chemin(&d.join("01.json")),
        "--piece",
        chemin(&d.join("02.png")),
        "--cote",
        "haut",
        "--sortie",
        chemin(&d.join("x.json")),
    ]);
    assert_eq!(resultat.status.code(), Some(1));
    assert!(
        erreur(&resultat).contains("existe déjà"),
        "{}",
        erreur(&resultat)
    );
    assert!(!d.join("x.png").exists());
    assert_eq!(fs::read_to_string(d.join("x.json")).unwrap(), "à garder");
}

#[test]
fn accoler_dit_le_cadre_ecarte_et_une_autre_densite() {
    let d = dossier("accoler-avertit");
    deux_captures(&d);
    let mut piece: Value = serde_json::from_slice(&fs::read(d.join("02.json")).unwrap()).unwrap();
    piece["version"] = 2.into();
    piece["cadre"] = serde_json::json!({ "marge": 4 });
    fs::write(
        d.join("02.json"),
        serde_json::to_vec_pretty(&piece).unwrap(),
    )
    .unwrap();
    let sortie = json(&ccraft(&[
        "accoler",
        chemin(&d.join("01.json")),
        "--piece",
        chemin(&d.join("02.json")),
        "--cote",
        "bas",
        "--sortie",
        chemin(&d.join("cadre.json")),
    ]));
    let avertissements = sortie["avertissements"].to_string();
    assert!(avertissements.contains("cadre"), "{avertissements}");
    assert!(!avertissements.contains("densité"), "{avertissements}");

    let retina = image(8, 8, 3).avec_densite(ccraft_coeur::Densite::depuis_ppp(144.0));
    poser_image(&d.join("retina.png"), &retina);
    let resultat = ccraft(&[
        "accoler",
        chemin(&d.join("01.png")),
        "--piece",
        chemin(&d.join("retina.png")),
        "--cote",
        "droite",
        "--sortie",
        chemin(&d.join("densite.json")),
    ]);
    let sortie = json(&resultat);
    let avertissements = sortie["avertissements"].to_string();
    assert!(avertissements.contains("densité"), "{avertissements}");
    assert!(
        erreur(&resultat).contains("densité"),
        "dit aussi sur l'erreur standard"
    );
}

/// Une annotation qui dépasse de ce qui reste d'une capture recadrée entre dans l'image : elle
/// ne se modifiera plus, et il faut le dire.
#[test]
fn accoler_dit_les_annotations_entrees_dans_l_image() {
    let d = dossier("accoler-recadree");
    deux_captures(&d);
    let accoler = |nom: &str| {
        json(&ccraft(&[
            "accoler",
            chemin(&d.join("01.json")),
            "--piece",
            chemin(&d.join("02.json")),
            "--cote",
            "bas",
            "--sortie",
            chemin(&d.join(nom)),
        ]))
    };
    let entiere = accoler("entiere.json");
    assert!(!entiere["avertissements"].to_string().contains("recadrée"));
    let document = Document::lire(&fs::read_to_string(d.join("02.json")).unwrap()).unwrap();
    let o = &document.origine;
    recadrer(&d.join("02.json"), [3, 4, o.largeur - 3, o.hauteur - 4]);
    let sortie = accoler("recadree.json");
    let avertissements = sortie["avertissements"].to_string();
    assert!(avertissements.contains("recadrée"), "{avertissements}");
    assert_eq!(
        sortie["annotations"].as_u64().unwrap() + document.annotations.len() as u64,
        entiere["annotations"].as_u64().unwrap()
    );
}

// --- Les tampons (issue #53) -----------------------------------------------------------

/// Une image blanche de `largeur` × `hauteur`, un carré rouge dedans.
fn carre_rouge(largeur: u32, hauteur: u32, carre: (u32, u32, u32, u32)) -> ImageRvba {
    let (cx, cy, cl, ch) = carre;
    let mut octets = Vec::new();
    for y in 0..hauteur {
        for x in 0..largeur {
            let dedans = (cx..cx + cl).contains(&x) && (cy..cy + ch).contains(&y);
            octets.extend_from_slice(if dedans {
                &[229, 72, 77, 255]
            } else {
                &[255, 255, 255, 255]
            });
        }
    }
    ImageRvba::new(largeur, hauteur, octets).unwrap()
}

#[test]
fn tampons_liste_la_bibliotheque_standard() {
    let liste = json(&ccraft(&["tampons"]));
    assert_eq!(liste["commande"], "tampons");
    let tampons = liste["tampons"].as_array().unwrap();
    let proportions = |nom: &str| {
        tampons
            .iter()
            .find(|t| t["nom"] == nom)
            .unwrap_or_else(|| panic!("{nom} absent"))["proportions"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(proportions("coche"), 1.0);
    assert!(proportions("confidentiel") > 3.0);
}

#[test]
fn tamponner_pose_un_tampon_standard_que_rendre_dessine() {
    let d = dossier("tamponner");
    let origine = carre_rouge(80, 40, (0, 0, 0, 0));
    poser_image(&d.join("capture.png"), &origine);
    let document = d.join("capture.json");
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));

    let pose = json(&ccraft(&[
        "tamponner",
        chemin(&document),
        "--tampon",
        "coche",
        "--zone",
        "10,5,30",
    ]));
    assert_eq!(pose["commande"], "tamponner");
    assert_eq!(pose["tampon"], "coche");
    assert_eq!(
        pose["zone"]["hauteur"], 30.0,
        "la coche garde ses proportions"
    );
    assert_eq!(
        (pose["version"].as_u64(), pose["annotations"].as_u64()),
        (Some(6), Some(1))
    );
    assert_eq!(
        pose["fichier"],
        chemin(&fs::canonicalize(&document).unwrap())
    );
    let ecrit: Value = serde_json::from_slice(&fs::read(&document).unwrap()).unwrap();
    assert_eq!(ecrit["version"], 6);
    assert!(ecrit["annotations"][0]["dessin"]["vecteur"].is_object());
    // L'image d'origine ne bouge pas.
    assert_eq!(lire_image(&d.join("capture.png")), origine);

    json(&ccraft(&[
        "tamponner",
        chemin(&document),
        "--tampon",
        "approuve",
        "--zone",
        "45,10,30,12",
        "--opacite",
        "60",
        "--rotation",
        "-10",
    ]));
    let rendu = json(&ccraft(&[
        "rendre",
        chemin(&document),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]));
    assert_eq!(rendu["annotations"], 2);
    let aplatie = lire_image(&d.join("aplatie.png"));
    // Le cœur du disque vert de la coche, et le blanc autour de la zone.
    let [r, v, b, _] = aplatie.pixel(25, 12);
    assert!(v > r + 40 && v > b, "{:?}", aplatie.pixel(25, 12));
    assert_eq!(aplatie.pixel(5, 35), [255, 255, 255, 255]);
}

/// La somme de contrôle d'un bloc PNG.
fn crc32(octets: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &o in octets {
        crc ^= u32::from(o);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[test]
fn tamponner_une_image_n_en_garde_que_les_pixels() {
    let d = dossier("tamponner-image");
    poser_image(&d.join("capture.png"), &carre_rouge(40, 30, (0, 0, 0, 0)));
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    // Une image de 4 × 2, et un commentaire glissé dans son fichier.
    let mut png = encoder_png(&carre_rouge(4, 2, (0, 0, 2, 2))).unwrap();
    let mut bloc = b"tEXtComment\0chez Yves, bureau 12".to_vec();
    let longueur = (bloc.len() - 4) as u32;
    bloc.extend_from_slice(&crc32(&bloc).to_be_bytes());
    let mut glisse = longueur.to_be_bytes().to_vec();
    glisse.extend_from_slice(&bloc);
    png.splice(33..33, glisse);
    assert!(decoder_png(&png).is_ok(), "le PNG commenté se lit");
    fs::write(d.join("logo.png"), &png).unwrap();

    let pose = json(&ccraft(&[
        "tamponner",
        chemin(&d.join("capture.json")),
        "--tampon",
        chemin(&d.join("logo.png")),
        "--zone",
        "4,4,20",
    ]));
    assert_eq!(pose["zone"]["hauteur"], 10.0);
    let ecrit = fs::read_to_string(d.join("capture.json")).unwrap();
    let document: Value = serde_json::from_str(&ecrit).unwrap();
    let donnee = document["annotations"][0]["dessin"]["image"]
        .as_str()
        .unwrap();
    assert!(donnee.starts_with("data:image/png;base64,"));
    // Le document contient l'image : il se rend sans le fichier.
    fs::remove_file(d.join("logo.png")).unwrap();
    json(&ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("aplatie.png")),
    ]));
    // Le carré rouge à gauche du tampon, le blanc à droite : agrandie cinq fois, l'image
    // garde ses couleurs, au lissage près.
    let aplatie = lire_image(&d.join("aplatie.png"));
    let proche = |p: [u8; 4], q: [u8; 4]| p.iter().zip(q).all(|(a, b)| a.abs_diff(b) <= 8);
    assert!(
        proche(aplatie.pixel(7, 8), [229, 72, 77, 255]),
        "{:?}",
        aplatie.pixel(7, 8)
    );
    assert!(
        proche(aplatie.pixel(20, 8), [255, 255, 255, 255]),
        "{:?}",
        aplatie.pixel(20, 8)
    );
    // Le commentaire n'a pas suivi : le PNG embarqué est réécrit, ses pixels gardés.
    let relu = Document::lire(&ecrit).unwrap();
    let Annotation::Tampon {
        dessin: Dessin::Image(embarquee),
        ..
    } = &relu.annotations[0]
    else {
        panic!("un tampon bitmap");
    };
    assert!(
        !embarquee.png().windows(4).any(|b| b == b"tEXt"),
        "le commentaire du fichier est passé dans le document"
    );
    assert_eq!(
        decoder_png(embarquee.png()).unwrap().image,
        decoder_png(&png).unwrap().image
    );
}

#[test]
fn tamponner_ne_remplace_ni_l_image_ni_un_fichier_sans_le_dire() {
    let d = dossier("tamponner-refus");
    poser_image(&d.join("capture.png"), &image(40, 30, 3));
    let document = d.join("capture.json");
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let avant = fs::read(&document).unwrap();
    let tamponner = |suite: &[&str]| {
        let mut arguments = vec![
            "tamponner",
            chemin(&document),
            "--tampon",
            "croix",
            "--zone",
            "1,1,10",
        ];
        arguments.extend_from_slice(suite);
        ccraft(&arguments)
    };
    let sur_l_image = tamponner(&["--sortie", chemin(&d.join("capture.png"))]);
    assert_eq!(sur_l_image.status.code(), Some(1));
    assert!(
        erreur(&sur_l_image).contains("image d'origine"),
        "{}",
        erreur(&sur_l_image)
    );
    fs::write(d.join("autre.json"), "{}").unwrap();
    let existe = tamponner(&["--sortie", chemin(&d.join("autre.json"))]);
    assert_eq!(existe.status.code(), Some(1));
    assert!(erreur(&existe).contains("--ecraser"), "{}", erreur(&existe));
    fs::create_dir(d.join("ailleurs")).unwrap();
    let ailleurs = tamponner(&["--sortie", chemin(&d.join("ailleurs/capture.json"))]);
    assert_eq!(ailleurs.status.code(), Some(1));
    assert!(erreur(&ailleurs).contains("dans le dossier du document"));
    // Un tampon que le format refuse ne s'écrit pas : le document reste tel quel.
    let tourne = tamponner(&["--rotation", "400"]);
    assert_eq!(tourne.status.code(), Some(1), "{}", erreur(&tourne));
    assert!(
        erreur(&tourne).contains("rotation 400"),
        "{}",
        erreur(&tourne)
    );
    assert_eq!(fs::read(&document).unwrap(), avant);
    // Avec --sortie, à côté : le document donné ne bouge pas.
    json(&tamponner(&["--sortie", chemin(&d.join("tamponne.json"))]));
    assert_eq!(fs::read(&document).unwrap(), avant);

    // Un tampon qui sort de l'image se pose, mais se dit : sa partie dehors ne se verra pas.
    let dehors = ccraft(&[
        "tamponner",
        chemin(&document),
        "--tampon",
        "croix",
        "--zone",
        "35,5,10",
    ]);
    let pose = json(&dehors);
    assert!(
        pose["avertissements"][0]
            .as_str()
            .is_some_and(|a| a.contains("dépasse de l'image")),
        "{pose}"
    );
    assert!(erreur(&dehors).contains("avertissement"));
    let loin = json(&ccraft(&[
        "tamponner",
        chemin(&document),
        "--tampon",
        "croix",
        "--zone",
        "500,500,10",
    ]));
    assert!(
        loin["avertissements"][0]
            .as_str()
            .is_some_and(|a| a.contains("hors de l'image")),
        "{loin}"
    );
}

#[test]
fn detourer_fait_un_tampon_d_une_capture() {
    let d = dossier("detourer");
    poser_image(&d.join("capture.png"), &carre_rouge(60, 40, (40, 10, 8, 6)));
    let sortie = json(&ccraft(&[
        "detourer",
        chemin(&d.join("capture.png")),
        "--sortie",
        chemin(&d.join("tampon.png")),
    ]));
    assert_eq!(sortie["commande"], "detourer");
    assert_eq!(
        (sortie["largeur"].as_u64(), sortie["hauteur"].as_u64()),
        (Some(8), Some(6))
    );
    assert_eq!(sortie["tolerance"], 12);
    let tampon = lire_image(&d.join("tampon.png"));
    assert!(
        tampon
            .octets()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [229, 72, 77, 255])
    );
    // Une zone hors du carré : rien ne se détache, refusé.
    let rien = ccraft(&[
        "detourer",
        chemin(&d.join("capture.png")),
        "--sortie",
        chemin(&d.join("rien.png")),
        "--zone",
        "0,0,20,20",
    ]);
    assert_eq!(rien.status.code(), Some(1));
    assert!(
        erreur(&rien).contains("rien ne se détache"),
        "{}",
        erreur(&rien)
    );
    assert!(!d.join("rien.png").exists());
    // Le tampon ne remplace pas l'image.
    let dessus = ccraft(&[
        "detourer",
        chemin(&d.join("capture.png")),
        "--sortie",
        chemin(&d.join("capture.png")),
        "--ecraser",
    ]);
    assert_eq!(dessus.status.code(), Some(1));

    // Et il se pose sur une autre capture.
    poser_image(&d.join("autre.png"), &carre_rouge(50, 50, (0, 0, 0, 0)));
    json(&ccraft(&["nouveau", chemin(&d.join("autre.png"))]));
    let pose = json(&ccraft(&[
        "tamponner",
        chemin(&d.join("autre.json")),
        "--tampon",
        chemin(&d.join("tampon.png")),
        "--zone",
        "10,10,16",
    ]));
    assert_eq!(pose["zone"]["hauteur"], 12.0);
}

/// Les fichiers d'un dossier, par ordre de nom, cachés compris.
fn contenu(dossier: &Path) -> Vec<String> {
    let mut noms: Vec<String> = fs::read_dir(dossier)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    noms.sort();
    noms
}

/// Issue #67 : un mode opératoire est un dossier neuf, son texte et une image par étape, dans
/// l'ordre des `--etape` — pas dans celui des fichiers. Un document y sort aplati, masques
/// compris ; une image, telle quelle ; chaque légende va à son étape.
#[test]
fn mode_operatoire_ecrit_les_etapes_dans_l_ordre_donne() {
    let d = dossier("mode-operatoire");
    let (premiere, seconde) = (image(30, 20, 6), image(24, 16, 7));
    poser_image(&d.join("a.png"), &premiere);
    json(&ccraft(&["nouveau", chemin(&d.join("a.png"))]));
    annoter(&d.join("a.json"), UN_MASQUE);
    poser_image(&d.join("b.png"), &seconde);

    let sortie = json(&ccraft(&[
        "mode-operatoire",
        "--sortie",
        chemin(&d.join("guide")),
        "--titre",
        "Créer un jeton",
        "--etape",
        chemin(&d.join("b.png")),
        "--legende",
        "Ouvre les réglages",
        "--etape",
        chemin(&d.join("a.json")),
        "--legende",
        "Valide",
    ]));
    let guide = fs::canonicalize(d.join("guide")).unwrap();
    assert_eq!(sortie["commande"], "mode-operatoire");
    assert_eq!(sortie["dossier"], chemin(&guide));
    assert_eq!(sortie["texte"], chemin(&guide.join("README.md")));
    // Rien d'autre : ni fichier provisoire, ni dossier provisoire à côté.
    assert_eq!(contenu(&guide), ["01.png", "02.png", "README.md"]);
    assert_eq!(contenu(&d), ["a.json", "a.png", "b.png", "guide"]);

    // La première étape est l'image donnée en premier, telle quelle ; la seconde, le
    // document aplati.
    assert_eq!(lire_image(&guide.join("01.png")), seconde);
    let aplatie = lire_image(&guide.join("02.png"));
    assert_eq!(aplatie.pixel(2, 3), [0, 0, 0, 255]);
    assert_eq!(aplatie.pixel(7, 6), premiere.pixel(7, 6));
    assert_eq!(sortie["etapes"][1]["masques"], 1);
    for (n, nom) in ["01.png", "02.png"].iter().enumerate() {
        assert_eq!(sortie["etapes"][n]["image"], chemin(&guide.join(nom)));
        assert_eq!(
            sortie["etapes"][n]["sha256"],
            empreinte_sha256(&fs::read(guide.join(nom)).unwrap())
        );
    }

    // Chaque légende sous l'intitulé de son étape, avant son image.
    let texte = fs::read_to_string(guide.join("README.md")).unwrap();
    let place = |motif: &str| {
        texte
            .find(motif)
            .unwrap_or_else(|| panic!("« {motif} » absent de :\n{texte}"))
    };
    assert!(texte.starts_with("# Créer un jeton\n"), "{texte}");
    let ordre = [
        place("## Étape 1"),
        place("Ouvre les réglages"),
        place("](01.png)"),
        place("## Étape 2"),
        place("Valide"),
        place("](02.png)"),
    ];
    assert!(ordre.is_sorted(), "{texte}");
}

/// L'image d'origine d'un document montre ce que ses masques cachent : donnée pour une
/// étape, elle est refusée, et rien n'est écrit. `ccraft nouveau` pose le document à côté
/// d'elle, la bibliothèque aussi.
#[test]
fn mode_operatoire_refuse_l_image_d_origine_d_un_document() {
    let d = dossier("mode-operatoire-origine");
    poser_image(&d.join("a.png"), &image(30, 20, 8));
    poser_image(&d.join("b.png"), &image(30, 20, 9));
    json(&ccraft(&["nouveau", chemin(&d.join("a.png"))]));
    annoter(&d.join("a.json"), UN_MASQUE);

    let refus = ccraft(&[
        "mode-operatoire",
        "--sortie",
        chemin(&d.join("guide")),
        "--etape",
        chemin(&d.join("b.png")),
        "--etape",
        chemin(&d.join("a.png")),
    ]);
    assert_eq!(refus.status.code(), Some(1));
    assert!(
        erreur(&refus).contains("image d'origine") && erreur(&refus).contains("a.json"),
        "{}",
        erreur(&refus)
    );
    // Une étape refusée, même la dernière, ne laisse rien : ni le dossier, ni son brouillon.
    assert_eq!(contenu(&d), ["a.json", "a.png", "b.png"]);
}

/// Un mode opératoire s'écrit dans un dossier neuf : un dossier qui existe, vide ou non, n'est
/// ni remplacé ni complété.
#[test]
fn mode_operatoire_ne_remplace_aucun_dossier() {
    let d = dossier("mode-operatoire-existe");
    poser_image(&d.join("b.png"), &image(30, 20, 10));
    fs::create_dir(d.join("vide")).unwrap();
    fs::create_dir(d.join("plein")).unwrap();
    fs::write(d.join("plein/README.md"), "le mien").unwrap();
    for existant in ["vide", "plein"] {
        let refus = ccraft(&[
            "mode-operatoire",
            "--sortie",
            chemin(&d.join(existant)),
            "--etape",
            chemin(&d.join("b.png")),
        ]);
        assert_eq!(refus.status.code(), Some(1), "{existant}");
        assert!(erreur(&refus).contains("existe déjà"), "{}", erreur(&refus));
    }
    assert!(contenu(&d.join("vide")).is_empty());
    assert_eq!(contenu(&d.join("plein")), ["README.md"]);
    assert_eq!(
        fs::read_to_string(d.join("plein/README.md")).unwrap(),
        "le mien"
    );
    assert_eq!(contenu(&d), ["b.png", "plein", "vide"]);
}

/// `--filigrane` le pose sur chaque étape, document ou image.
#[test]
fn mode_operatoire_pose_le_filigrane_sur_chaque_etape() {
    let d = dossier("mode-operatoire-filigrane");
    let origine = image(120, 40, 11);
    poser_image(&d.join("a.png"), &origine);
    json(&ccraft(&["nouveau", chemin(&d.join("a.png"))]));
    poser_image(&d.join("b.png"), &origine);
    configuration(&d.join("configuration.json"), "YG");

    let sortie = json(&ccraft(&[
        "mode-operatoire",
        "--sortie",
        chemin(&d.join("guide")),
        "--etape",
        chemin(&d.join("a.json")),
        "--etape",
        chemin(&d.join("b.png")),
        "--filigrane",
        chemin(&d.join("configuration.json")),
    ]));
    assert_eq!(
        sortie["filigrane"],
        chemin(&fs::canonicalize(d.join("configuration.json")).unwrap())
    );
    for nom in ["01.png", "02.png"] {
        let marquee = lire_image(&d.join("guide").join(nom));
        assert_eq!(marquee.pixel(0, 0), origine.pixel(0, 0), "{nom}");
        let touche =
            (28..40).any(|y| (60..120).any(|x| marquee.pixel(x, y) != origine.pixel(x, y)));
        assert!(touche, "{nom} : pas de filigrane");
    }
}

/// Posé dans ce qui est coupé, un tampon ne se verra pas plus que hors de l'image.
#[test]
fn tamponner_dit_un_tampon_pose_hors_de_ce_qui_reste() {
    let d = dossier("tamponner-recadre");
    poser_image(&d.join("capture.png"), &image(200, 120, 4));
    json(&ccraft(&["nouveau", chemin(&d.join("capture.png"))]));
    let document = d.join("capture.json");
    recadrer(&document, [100, 0, 100, 120]);
    let tamponner = |zone: &str| {
        let sortie = json(&ccraft(&[
            "tamponner",
            chemin(&document),
            "--tampon",
            "coche",
            "--zone",
            zone,
        ]));
        sortie["avertissements"].to_string()
    };
    assert!(tamponner("20,20,32").contains("ne se verra pas"));
    assert!(tamponner("90,20,32").contains("sa partie dehors"));
    assert_eq!(tamponner("140,20,32"), "[]");
}

#[test]
fn comparer_seuil_zones_rapport_et_codes_de_retour() {
    let d = dossier("comparer");
    let (a, b, rapport) = (
        d.join("avant.png"),
        d.join("apres.png"),
        d.join("ecarts.png"),
    );
    let avant = image(20, 10, 0);
    poser_image(&a, &avant);
    let mut octets = avant.octets().to_vec();
    octets[4] ^= 1;
    poser_image(&b, &ImageRvba::new(20, 10, octets).unwrap());
    let appeler = |opts: &[&str]| {
        let mut args = vec!["comparer", chemin(&a), chemin(&b)];
        args.extend_from_slice(opts);
        let s = ccraft(&args);
        (
            s.status.code().unwrap(),
            serde_json::from_slice::<Value>(&s.stdout).unwrap(),
        )
    };
    let egal = json(&ccraft(&["comparer", chemin(&a), chemin(&a)]));
    assert_eq!(egal["verdict"], "identique");
    let (code, bilan) = appeler(&["--seuil", "0,50"]);
    assert_eq!(code, 0);
    assert_eq!(bilan["verdict"], "accepte_avec_ecarts");
    let (code, bilan) = appeler(&[
        "--seuil",
        "100",
        "--strict",
        "1,0,1,1",
        "--rapport",
        chemin(&rapport),
    ]);
    assert_eq!(code, 3);
    assert_eq!(bilan["verdict"], "regression");
    assert_eq!(bilan["nombre_regions"], 1);
    assert_eq!(bilan["differents"], 1);
    assert!(bilan["regions"][0]["strict"].as_bool().unwrap());
    assert!(decoder_png(&fs::read(&rapport).unwrap()).is_ok());
    let (code, bilan) = appeler(&["--ignorer", "1,0,1,1"]);
    assert_eq!(code, 0);
    assert_eq!(bilan["compares"], 199);
    assert_eq!(appeler(&["--rapport", chemin(&a)]).0, 1);
    assert_eq!(decoder_png(&fs::read(&a).unwrap()).unwrap().image, avant);
    assert_eq!(appeler(&["--ignorer", "0,0,20,10"]).0, 1);
    assert_eq!(appeler(&["--seuil", "NaN"]).0, 2);
    assert_eq!(appeler(&["--ecraser"]).0, 2);
    let reference = d.join("essai.json");
    let config =
        ccraft_coeur::comparaison::Reference::nouvelle("Commande", &avant, Default::default())
            .unwrap();
    let regles = serde_json::to_string(&config).unwrap();
    fs::write(&reference, &regles).unwrap();
    assert_eq!(appeler(&["--reference", chemin(&reference)]).0, 3);
    assert_eq!(fs::read_to_string(reference).unwrap(), regles);
    poser_image(&b, &image(20, 11, 0));
    let (code, bilan) = appeler(&[]);
    assert_eq!(code, 1);
    assert_eq!(bilan["motif"], "dimensions");
    fs::remove_file(&b).unwrap();
    assert_eq!(appeler(&[]).0, 1);
}

#[test]
fn comparer_refuse_l_original_a_gauche_comme_a_droite() {
    let d = dossier("comparer-originaux");
    let a = d.join("secret.png");
    let doc = d.join("secret.json");
    poser_image(&a, &image(22, 12, 7));
    json(&ccraft(&["nouveau", chemin(&a)]));
    for paire in [[&a, &doc], [&doc, &a]] {
        let r = ccraft(&["comparer", chemin(paire[0]), chemin(paire[1])]);
        assert_eq!(r.status.code(), Some(1));
        assert_eq!(
            serde_json::from_slice::<Value>(&r.stdout).unwrap()["verdict"],
            "impossible"
        );
    }
    let sortie = json(&ccraft(&["comparer", chemin(&doc), chemin(&doc)]));
    assert_eq!(sortie["differents"], 0);
}
