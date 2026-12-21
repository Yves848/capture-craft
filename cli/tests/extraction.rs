//! Les refus précèdent l'OCR. Le parcours avec moteur reste rejouable
//! sur un poste possédant les données françaises de Tesseract.
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};
fn cli(args: &[&str], code: i32) -> Value {
    let r = Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .args(["extraire"])
        .args(args)
        .output()
        .unwrap();
    let texte = String::from_utf8(r.stdout).unwrap();
    assert_eq!(r.status.code(), Some(code), "{texte}");
    for secret in ["Mira", "commande-1.png", "48213", "essai/", "1210.00"] {
        assert!(!texte.contains(secret), "{texte}")
    }
    serde_json::from_str(&texte).unwrap()
}
fn dossier(n: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("cc-extrait-{}-{n}", std::process::id()));
    fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn syntaxe_et_refus_des_originaux() {
    cli(&["verifier", "--sortie", "x"], 2);
    cli(&["exporter", "x"], 2);
    cli(&["verifier", "x", "--mode", "code", "--mode", "texte"], 2);
    cli(&["verifier", "x", "--modele", "../essai/capture.json"], 1);
    let r = cli(&["verifier", "../essai/commandes/commande-1.png"], 1);
    assert_eq!(r["sources"][0]["etat"], "source");
}
#[test]
fn un_original_modifie_bloque_tout() {
    let p = dossier("change");
    let fichier = p.join("c.json");
    fs::copy("../essai/commandes/commande-1.json", &fichier).unwrap();
    fs::copy(
        "../essai/commandes/commande-2.png",
        p.join("commande-1.png"),
    )
    .unwrap();
    let sortie = p.join("donnees.json");
    let r = cli(
        &[
            "exporter",
            fichier.to_str().unwrap(),
            "--sortie",
            sortie.to_str().unwrap(),
        ],
        1,
    );
    assert_eq!(r["sources"][0]["etat"], "source");
    assert!(!sortie.exists());
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn moteur_absent_explicite_et_aucune_sortie() {
    let p = dossier("absent");
    let r = Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .env("PATH", &p)
        .args(["extraire", "verifier", "../essai/commandes/commande-1.json"])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(1));
    let rapport: Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(rapport["sources"][0]["etat"], "tesseract_absent");
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn essai_avec_tesseract_francais() {
    let Ok(l) = Command::new("tesseract").arg("--list-langs").output() else {
        return;
    };
    if !String::from_utf8_lossy(&l.stdout)
        .lines()
        .any(|l| l == "fra")
    {
        return;
    }
    let p = dossier("lot");
    let mut args = vec![
        "verifier",
        "../essai/commandes",
        "--modele",
        "../essai/extraction.json",
        "--langue",
        "fr",
        "--format",
        "csv",
    ];
    let r = cli(&args, 0);
    assert_eq!(r["sources"].as_array().unwrap().len(), 2);
    assert_eq!(fs::read_dir(&p).unwrap().count(), 0);
    let sortie = p.join("resultat.csv");
    args[0] = "exporter";
    args.extend(["--sortie", sortie.to_str().unwrap()]);
    cli(&args, 0);
    let recu = fs::read_to_string(&sortie).unwrap();
    assert!(
        recu.contains("1210.00") && recu.contains("605.00"),
        "{recu}"
    );
    assert!(!recu.contains("Mira"));
    assert_eq!(cli(&args, 1)["etat"], "destination");
    assert_eq!(recu, fs::read_to_string(&sortie).unwrap());
    let f = "../essai/commandes/commande-1.json";
    let r = cli(&["verifier", f, f, "--langue", "fr"], 1);
    assert_eq!(r["sources"][1]["etat"], "doublon");
    fs::remove_dir_all(p).unwrap();
}
#[test]
fn un_document_renomme_interdit_la_lecture_directe_du_png() {
    let p = dossier("voisin");
    let png = p.join("commande-1.png");
    fs::copy("../essai/commandes/commande-1.png", &png).unwrap();
    fs::copy("../essai/commandes/commande-1.json", p.join("masques.json")).unwrap();
    let r = cli(&["verifier", png.to_str().unwrap()], 1);
    assert_eq!(r["sources"][0]["etat"], "source");
    fs::remove_dir_all(p).unwrap();
}
