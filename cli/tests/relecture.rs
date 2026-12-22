use serde_json::Value;
use std::{fs, process::Command};

const PROJET: &str = "../essai/relecture.json";
const RETOUR: &str = "../essai/retour.json";
fn cli(a: &[&str], code: i32) -> Value {
    let r = Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .arg("relecture")
        .args(a)
        .output()
        .unwrap();
    let s = String::from_utf8(r.stdout).unwrap();
    assert_eq!(r.status.code(), Some(code), "{s}");
    for prive in ["Morgan", "Réserver", "relecture.json", "avis.html"] {
        assert!(!s.contains(prive))
    }
    serde_json::from_str(&s).unwrap()
}
#[test]
fn retour_exemple_et_visa_lie_aux_messages() {
    let chemin = std::env::temp_dir().join(format!("cc-avis-{}", std::process::id()));
    fs::create_dir(&chemin).unwrap();
    let json = chemin.join("prive.json");
    let f = json.to_str().unwrap();
    let html = chemin.join("avis.html");
    let h = html.to_str().unwrap();
    let md = chemin.join("rapport");
    let out = md.to_str().unwrap();
    let premiere = cli(&["verifier", PROJET], 0);
    let r = cli(&["importer", PROJET, RETOUR, RETOUR, "--sortie", f], 0);
    assert_eq!(r["ajouts"], 4);
    assert_eq!(r["ouverts"], 3);
    let seconde = cli(&["verifier", f], 0);
    let visa = seconde["confirmation"].as_str().unwrap();
    cli(
        &[
            "lecteur",
            f,
            "--confirmer",
            premiere["confirmation"].as_str().unwrap(),
            "--sortie",
            h,
        ],
        3,
    );
    assert!(!html.exists());
    cli(&["lecteur", f, "--confirmer", visa, "--sortie", h], 0);
    assert!(!fs::read_to_string(&html).unwrap().contains("Morgan"));
    cli(
        &[
            "lecteur",
            f,
            "--confirmer",
            visa,
            "--sortie",
            h,
            "--discussions",
        ],
        1,
    );
    cli(
        &[
            "rapport",
            f,
            "--confirmer",
            visa,
            "--sortie",
            out,
            "--anglais",
        ],
        0,
    );
    assert!(
        fs::read_to_string(md.join("README.md"))
            .unwrap()
            .contains("Open comments")
    );
    assert_eq!(fs::read_dir(md).unwrap().count(), 2);
    fs::remove_dir_all(chemin).unwrap();
}
#[test]
fn impossible_de_remplacer_un_projet_ou_de_joindre_une_source_privee() {
    cli(
        &["preparer", "../essai/capture.json", "--sortie", PROJET],
        1,
    );
    cli(&["importer", PROJET, RETOUR, "--sortie", PROJET], 1);
    cli(&["lecteur", PROJET, "--sortie", "avis.html"], 2);
    cli(&["verifier", PROJET, "--discussions"], 2);
}
