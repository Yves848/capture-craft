use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};
const SOURCE: &str = "../essai/capture.json";
const PROJET: &str = "../essai/extraits.json";
const MODELE: &str = "../essai/modele-extrait.json";
fn cli(args: &[&str], code: i32) -> Value {
    let r = Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .arg("raccourcir")
        .args(args)
        .output()
        .unwrap();
    let texte = String::from_utf8(r.stdout).unwrap();
    assert_eq!(r.status.code(), Some(code), "{texte}");
    for secret in [
        "Incident",
        "Preuve",
        "capture.json",
        "capture.png",
        "Mira",
        "essai/",
    ] {
        assert!(!texte.contains(secret), "{texte}")
    }
    serde_json::from_str(&texte).unwrap()
}
fn dossier(n: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("cc-raccourcir-{}-{n}", std::process::id()));
    fs::create_dir(&p).unwrap();
    p
}
#[test]
fn syntaxe_source_et_original_isole() {
    cli(&["verifier", SOURCE], 2);
    cli(&["exporter", SOURCE, "--projet", PROJET], 2);
    cli(
        &["verifier", SOURCE, "--projet", PROJET, "--modele", MODELE],
        2,
    );
    assert_eq!(
        cli(&["verifier", "../essai/capture.png", "--projet", PROJET], 1)["etat"],
        "source"
    );
    assert_eq!(
        cli(
            &[
                "verifier",
                "../essai/commandes/commande-1.json",
                "--projet",
                PROJET
            ],
            1
        )["etat"],
        "source"
    );
}
#[test]
fn un_seul_png_par_extrait_sans_donnees_de_travail() {
    let d = dossier("nom");
    let r = cli(
        &[
            "exporter",
            SOURCE,
            "--projet",
            PROJET,
            "--extrait",
            "Preuve",
            "--sortie",
            d.to_str().unwrap(),
        ],
        0,
    );
    assert_eq!(r["sources"][0]["omissions"], 3);
    let png = fs::read(d.join("extrait-001.png")).unwrap();
    let i = ccraft_coeur::decoder_png(&png).unwrap().image;
    assert_eq!((i.largeur(), i.hauteur()), (1280, 255));
    assert_eq!(png, ccraft_coeur::encoder_png(&i).unwrap());
    assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn modele_exige_la_relecture_du_lot_exact_et_refuse_les_collisions() {
    let d = dossier("lot");
    let src = "../essai/recette/reference.png";
    let i = ccraft_coeur::synthese::Prise::png(&fs::read(src).unwrap()).unwrap();
    use ccraft_coeur::synthese::*;
    let m = Modele::creer(
        &i,
        &Plan {
            bandes: vec![Bande {
                axe: Axe::Lignes,
                debut: 3,
                fin: 11,
            }],
            ..Default::default()
        },
    )
    .unwrap();
    let f = d.join("essai.json");
    fs::write(&f, serde_json::to_vec(&m).unwrap()).unwrap();
    let f = f.to_str().unwrap();
    let r = cli(&["verifier", src, src, "--modele", f], 0);
    let cle = r["confirmation"].as_str().unwrap();
    let sortie = d.to_str().unwrap();
    let export = [
        "exporter",
        src,
        src,
        "--modele",
        f,
        "--sortie",
        sortie,
        "--confirmer",
        cle,
    ];
    assert_eq!(cli(&export[..7], 1)["etat"], "a_revoir");
    assert_eq!(
        cli(
            &[
                "exporter",
                src,
                "--modele",
                f,
                "--sortie",
                sortie,
                "--confirmer",
                cle
            ],
            1
        )["etat"],
        "a_revoir"
    );
    assert!(!d.join("extrait-001.png").exists());
    fs::write(d.join("extrait-002.png"), b"intact").unwrap();
    assert_eq!(cli(&export, 1)["etat"], "destination");
    assert!(!d.join("extrait-001.png").exists());
    assert_eq!(fs::read(d.join("extrait-002.png")).unwrap(), b"intact");
    fs::remove_file(d.join("extrait-002.png")).unwrap();
    assert_eq!(cli(&export, 0)["etat"], "ecrit");
    assert_eq!(
        fs::read(d.join("extrait-001.png")).unwrap(),
        fs::read(d.join("extrait-002.png")).unwrap()
    );
    fs::remove_dir_all(d).unwrap();
}
