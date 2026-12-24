//! `ccraft bibliotheque` : ce que ses rapports doivent dire de vrai, sur de vrais fichiers.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ccraft_coeur::{ImageRvba, encoder_png};
use serde_json::{Value, json};

fn racine(nom: &str) -> PathBuf {
    let r = std::env::temp_dir().join(format!("ccraft-bibliotheque-{nom}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&r);
    r
}
fn poser(r: &Path, cle: &str, png: &[u8]) {
    let p = r.join(cle);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, png).unwrap();
}
fn commande(r: &Path, verbe: &str, suite: &[&str], code: i32) -> Value {
    let sortie = Command::new(env!("CARGO_BIN_EXE_ccraft"))
        .args(["bibliotheque", verbe])
        .arg(r)
        .args(suite)
        .output()
        .unwrap();
    assert_eq!(sortie.status.code(), Some(code), "{sortie:?}");
    serde_json::from_slice(&sortie.stdout).unwrap()
}
/// Les paires du rapport, chacune dans un ordre stable.
fn paires(r: &Path) -> Vec<(String, String, String)> {
    let v = commande(r, "doublons", &[], 0);
    let ids = commande(r, "inventaire", &["--chemins"], 0);
    let nom = |id: &Value| {
        let lignes = ids["resultats"].as_array().unwrap();
        let l = lignes.iter().find(|l| &l["id"] == id).unwrap();
        l["chemin"].as_str().unwrap().to_owned()
    };
    let mut p: Vec<_> = v["resultats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let (a, b) = (nom(&l["id"]), nom(&l["autre"]));
            let motif = l["motif"].as_str().unwrap().to_owned();
            (a.clone().min(b.clone()), a.max(b), motif)
        })
        .collect();
    p.sort();
    p
}
/// Le même contenu, encodé autrement : un morceau de texte de plus.
fn reencoder(png: &[u8]) -> Vec<u8> {
    let mut autre = png[..33].to_vec();
    let corps = b"tEXtComment\0autre";
    autre.extend(((corps.len() - 4) as u32).to_be_bytes());
    autre.extend(corps);
    let mut c = !0u32;
    for o in corps {
        c ^= u32::from(*o);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    autre.extend((!c).to_be_bytes());
    autre.extend(&png[33..]);
    autre
}

/// Deux fichiers identiques à l'octet sont toujours dits tels, même quand un troisième, plus
/// récent, montre les mêmes pixels sous un autre encodage, et même si l'un des membres est
/// exclu des rapprochements.
#[test]
fn deux_fichiers_identiques_ne_se_cachent_pas_derriere_une_copie_reencodee() {
    let r = racine("doublons");
    let image = ImageRvba::new(12, 9, [1, 2, 3, 255].repeat(12 * 9)).unwrap();
    let png = encoder_png(&image).unwrap();
    let copie = reencoder(&png);
    let noms = ["Un/2026-11/a.png", "Deux/2026-11/b.png", "2026-12/c.png"];
    poser(&r, noms[0], &png);
    poser(&r, noms[1], &png);
    let paire = |a: usize, b: usize, motif: &str| {
        let (a, b) = (noms[a].to_owned(), noms[b].to_owned());
        (a.clone().min(b.clone()), a.max(b), motif.to_owned())
    };
    assert_eq!(paires(&r), [paire(0, 1, "octets")]);
    poser(&r, noms[2], &copie);
    let trouvees = paires(&r);
    assert!(trouvees.contains(&paire(0, 1, "octets")), "{trouvees:?}");
    assert!(
        trouvees
            .iter()
            .any(|(a, b, m)| m == "pixels" && [a, b].contains(&&noms[2].to_owned())),
        "{trouvees:?}"
    );
    // Trois fichiers identiques, le plus récent exclu des deux autres : ils restent liés.
    poser(&r, noms[2], &png);
    let v = commande(&r, "inventaire", &["--chemins"], 0);
    let id = |n: usize| {
        let lignes = v["resultats"].as_array().unwrap();
        let l = lignes.iter().find(|l| l["chemin"] == noms[n]).unwrap();
        l["id"].as_str().unwrap().to_owned()
    };
    let exclure = |a: String, b: String| [a.clone().min(b.clone()), a.max(b)];
    let registre = json!({"format": "capture-craft/classement", "version": 1, "registre": {
        "fiches": {}, "collections": {}, "recentes": [], "historique": false, "regles": [],
        "piles": [], "exclusions": [exclure(id(2), id(0)), exclure(id(2), id(1))],
        "deplacements": {}
    }});
    fs::create_dir_all(r.join(".classement")).unwrap();
    fs::write(r.join(".classement/registre.json"), registre.to_string()).unwrap();
    assert_eq!(paires(&r), [paire(0, 1, "octets")]);
    fs::remove_dir_all(r).unwrap();
}

/// Deux règles qui se contredisent sont nommées, avec leur rang : sans quoi un « bloqué » ne
/// dit pas laquelle corriger.
#[test]
fn un_conflit_nomme_ses_regles() {
    let r = racine("conflit");
    let image = ImageRvba::new(12, 9, [9, 2, 3, 255].repeat(12 * 9)).unwrap();
    poser(&r, "2026-11/a.png", &encoder_png(&image).unwrap());
    let test = json!({});
    let regle = |nom: &str, projet: &str| {
        json!({"nom": nom, "test": test, "active": true,
        "faire": {"projet": projet}})
    };
    let registre = json!({"format": "capture-craft/classement", "version": 1, "registre": {
        "fiches": {}, "collections": {}, "recentes": [], "historique": false,
        "regles": [regle("Incidents", "Support"), regle("Clients", "Vente")],
        "piles": [], "exclusions": [], "deplacements": {}
    }});
    fs::create_dir_all(r.join(".classement")).unwrap();
    fs::write(r.join(".classement/registre.json"), registre.to_string()).unwrap();
    let id = commande(&r, "inventaire", &[], 0)["resultats"][0]["id"].clone();
    let v = commande(
        &r,
        "classer",
        &["--id", id.as_str().unwrap(), "--regles"],
        3,
    );
    let ligne = &v["resultats"][0];
    assert_eq!(ligne["bloque"], true);
    assert_eq!(
        ligne["conflit"],
        json!([{"rang": 1, "nom": "Incidents"}, {"rang": 2, "nom": "Clients"}])
    );
    fs::remove_dir_all(r).unwrap();
}

/// Les modèles du Studio vivent dans `.classement/modeles` (ADR 0082). La commande n'y voit ni
/// projet, ni capture, ni fichier inconnu : ses rapports restent les mêmes, code compris, et
/// un classement appliqué n'y touche pas.
#[test]
fn les_modeles_du_studio_ne_sont_pas_des_captures() {
    let r = racine("modeles");
    let image = ImageRvba::new(12, 9, [9, 2, 3, 255].repeat(12 * 9)).unwrap();
    poser(&r, "2026-11/a.png", &encoder_png(&image).unwrap());
    let rapports = || {
        let v = |verbe: &str| commande(&r, verbe, &[], 0);
        ["inventaire", "stockage", "doublons", "usages"].map(v)
    };
    let avant = rapports();
    let d = r.join(".classement/modeles/Acme/salons");
    fs::create_dir_all(&d).unwrap();
    let studio = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../essai/studio.json")).unwrap();
    fs::write(d.join("annonce.json"), &studio).unwrap();
    fs::write(r.join(".classement/modeles.ecriture"), "").unwrap();
    assert_eq!(rapports(), avant);
    let id = avant[0]["resultats"][0]["id"].as_str().unwrap().to_owned();
    let vers = r.join("vers.json");
    fs::write(&vers, json!({"projet": "Acme"}).to_string()).unwrap();
    let classer = ["--id", &id, "--modification", vers.to_str().unwrap()];
    let plan = commande(&r, "classer", &classer, 0);
    let mut suite = classer.to_vec();
    suite.extend(["--appliquer", plan["plan"].as_str().unwrap()]);
    commande(&r, "classer", &suite, 0);
    assert!(r.join("Acme/2026-11/a.png").is_file());
    assert!(fs::read(d.join("annonce.json")).unwrap() == studio);
    // Le dossier privé ne se lit pas comme une bibliothèque.
    let dedans = r.join(".classement/modeles/Acme");
    commande(&dedans, "inventaire", &[], 1);
    fs::remove_dir_all(r).unwrap();
}
