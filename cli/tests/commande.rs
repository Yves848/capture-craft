//! La commande `ccraft`, lancée comme un utilisateur la lance : un exécutable, des fichiers,
//! une sortie standard et un code de retour.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ccraft_coeur::{ImageRvba, decoder_png, empreinte_sha256, encoder_png};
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
        texte.replace("\"version\": 1", "\"version\": 2"),
    )
    .unwrap();
    let sortie = ccraft(&[
        "rendre",
        chemin(&d.join("capture.json")),
        "--sortie",
        chemin(&d.join("a.png")),
    ]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(erreur(&sortie).contains("version 2"), "{}", erreur(&sortie));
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
