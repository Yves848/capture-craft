use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

struct Essai(PathBuf);
impl Essai {
    fn nouveau(id: &str) -> Self {
        let d = std::env::temp_dir().join(format!("diffusion-{id}-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        fs::create_dir(d.join("docs")).unwrap();
        for f in [
            "achat.md",
            "support.md",
            "ticket-84.md",
            "billet.png",
            "correction.png",
        ] {
            fs::copy(
                PathBuf::from("../essai/diffusion").join(f),
                d.join("docs").join(f),
            )
            .unwrap();
        }
        Self(d)
    }
    fn lancer(&self, arguments: &[&str], ok: bool) -> Value {
        let s = Command::new(env!("CARGO_BIN_EXE_ccraft"))
            .current_dir(&self.0)
            .env(
                "CAPTURE_CRAFT_CONFIGURATION",
                self.0.join("prive/configuration.json"),
            )
            .arg("diffusion")
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(s.status.success(), ok, "{arguments:?} {s:?}");
        serde_json::from_slice(&s.stdout).unwrap()
    }
    fn confirmer(&self, args: &[&str], r: &Value, ok: bool) -> Value {
        let mut a = args.to_vec();
        a.extend(["--confirmer", r["confirmation"].as_str().unwrap()]);
        self.lancer(&a, ok)
    }
    fn lire(&self, f: &str) -> String {
        fs::read_to_string(self.0.join("docs").join(f)).unwrap()
    }
}
impl Drop for Essai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
const EXAMEN: [&str; 4] = ["examiner", "docs/billet.png", "docs/correction.png", "docs"];
const LOT: [&str; 8] = [
    "actualiser",
    "docs/billet.png",
    "docs/correction.png",
    "docs",
    "--nom",
    "billet",
    "--choix",
    "1",
];
#[test]
fn usage_seul_preserve_les_autres_et_retrait_controle() {
    let e = Essai::nouveau("choix");
    let r = e.lancer(&EXAMEN, true);
    assert!(!r.to_string().contains("billet"));
    assert_eq!(r["usages"].as_array().unwrap().len(), 3);
    assert_eq!(r["usages"][2]["etat"], "figee");
    let mut args = LOT.to_vec();
    args.extend(["--ancien", "Réserver", "--nouveau", "Choisir ma place"]);
    let sim = e.lancer(&args, true);
    assert_eq!(sim["total"], 2);
    assert!(!e.0.join("prive").exists() && !e.0.join("docs/achat-v2.md").exists());
    let lot = e.confirmer(&args, &sim, true);
    assert!(
        e.lire("achat-v2.md")
            .contains("![Bouton Choisir ma place](billet-v2.png)")
    );
    assert!(e.lire("achat-v2.md").contains("« Choisir ma place »"));
    for f in ["achat.md", "support.md", "ticket-84.md"] {
        assert!(e.lire(f).contains("(billet.png)"))
    }
    assert!(!e.0.join("docs/support-v2.md").exists());
    let a = ["annuler", "docs", lot["lot"].as_str().unwrap()];
    let visa = e.lancer(&a, true);
    fs::write(e.0.join("docs/ailleurs.md"), "![utilisée](billet-v2.png)").unwrap();
    e.confirmer(&a, &visa, false);
    fs::remove_file(e.0.join("docs/ailleurs.md")).unwrap();
    e.confirmer(&a, &visa, true);
    assert!(!e.0.join("docs/achat-v2.md").exists() && !e.0.join("docs/billet-v2.png").exists());
    assert_eq!(
        e.lancer(&["historique", "docs"], true)["lots"][0]["annule"],
        true
    );
    e.lancer(&a, false);
}
#[test]
fn partage_et_preuve_intangible() {
    let e = Essai::nouveau("partage");
    let mut a = LOT;
    for s in ["3", "1,3", "1,1", "0", "4"] {
        a[7] = s;
        e.lancer(&a, false);
    }
    a[7] = "1,2";
    let sim = e.lancer(&a, true);
    assert_eq!(sim["total"], 3);
    let r = e.confirmer(&a, &sim, true);
    assert!(e.lire("support-v2.md").contains("(billet-v2.png)"));
    fs::write(e.0.join("docs/support-v2.md"), "note personnelle").unwrap();
    e.lancer(&["annuler", "docs", r["lot"].as_str().unwrap()], false);
    assert!(e.0.join("docs/achat-v2.md").exists());
    assert_eq!(e.lire("support-v2.md"), "note personnelle");
}
#[test]
fn les_changements_invalident_le_visa_sans_ecrasement() {
    let e = Essai::nouveau("conflit");
    let sim = e.lancer(&LOT, true);
    fs::write(
        e.0.join("docs/achat.md"),
        "Nouvelle légende\n\n![A](billet.png)",
    )
    .unwrap();
    e.confirmer(&LOT, &sim, false);
    let sim = e.lancer(&LOT, true);
    fs::write(e.0.join("docs/achat-v2.md"), "autre auteur").unwrap();
    e.confirmer(&LOT, &sim, false);
    assert_eq!(e.lire("achat-v2.md"), "autre auteur");
    let sim = e.lancer(&LOT, true);
    fs::copy(e.0.join("docs/billet.png"), e.0.join("docs/correction.png")).unwrap();
    e.confirmer(&LOT, &sim, false);
    assert!(!e.0.join("docs/billet-v2.png").exists());
}
#[test]
fn deplacement_ambiguite_et_liens_casses_requierent_un_accord() {
    let e = Essai::nouveau("lien");
    let d = e.0.join("docs");
    fs::copy(d.join("billet.png"), e.0.join("avant.png")).unwrap();
    fs::create_dir(d.join("nouveau")).unwrap();
    fs::rename(d.join("billet.png"), d.join("nouveau/billet.png")).unwrap();
    let mut exam = EXAMEN;
    exam[1] = "avant.png";
    let etat = || e.lancer(&exam, true)["usages"][0]["etat"].clone();
    assert_eq!(etat(), "deplacee");
    fs::copy(e.0.join("avant.png"), d.join("autre.png")).unwrap();
    assert_eq!(etat(), "ambigue");
    fs::remove_file(d.join("nouveau/billet.png")).unwrap();
    fs::remove_file(d.join("autre.png")).unwrap();
    assert_eq!(etat(), "absente");
    fs::write(d.join("z.md"), "![indépendante](billet-v2.png)").unwrap();
    let mut a = LOT.to_vec();
    a[1] = "avant.png";
    e.lancer(&a, false);
    a.extend(["--rattacher", "1"]);
    let sim = e.lancer(&a, true);
    e.confirmer(&a, &sim, true);
    assert!(e.lire("achat-v2.md").contains("(billet-v2-2.png)"));
    assert!(!d.join("billet-v2.png").exists());
}
#[test]
fn un_depot_reste_reconnu_apres_mise_en_forme_et_signale_une_modification() {
    let e = Essai::nouveau("depot");
    let a = [
        "deposer",
        "docs/billet.png",
        "docs/achat.md",
        "--style",
        "cadre",
        "--texte",
        "Entrée",
        "--nom",
        "billet été",
        "--details",
    ];
    let sim = e.lancer(&a, true);
    assert_eq!(sim["apercu"], "![Entrée](billet%20%C3%A9t%C3%A9.png)");
    e.confirmer(&a, &sim, true);
    assert!(!e.lire("achat.md").contains("Entrée"));
    fs::write(e.0.join("docs/a.md"), sim["apercu"].as_str().unwrap()).unwrap();
    assert_eq!(e.lancer(&EXAMEN, true)["usages"][0]["etat"], "a_revoir");
    fs::write(e.0.join("docs/billet été.png"), "modifié").unwrap();
    assert_eq!(e.lancer(&EXAMEN, true)["usages"][0]["etat"], "modifiee");
    e.lancer(&LOT, false);
}
#[test]
fn les_trois_cibles_et_leurs_complements_restent_locaux() {
    let e = Essai::nouveau("ticket");
    for cible in ["gitlab", "github", "jira"] {
        let mut a = vec![
            "ticket",
            "docs/billet.png",
            "docs",
            "--texte",
            "Acheter",
            "--cible",
            cible,
            "--nom",
            cible,
        ];
        let r = e.lancer(&a, true);
        assert!(!r.to_string().contains("Acheter"));
        e.confirmer(&a, &r, true);
        a.push("--complement");
        let s = e.lancer(&a, true);
        e.confirmer(&a, &s, true);
        let ext = if cible == "jira" { "txt" } else { "md" };
        assert!(
            e.lire(&format!("ticket-{cible}-{cible}.{ext}"))
                .contains("Preuve")
        );
        assert!(
            e.lire(&format!("complement-{cible}-{cible}.{ext}"))
                .contains("Complément")
        );
    }
    assert_eq!(
        e.lancer(&["historique", "docs"], true)["lots"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
}
#[cfg(unix)]
#[test]
fn ignore_liens_symboliques_et_sorties_de_racine() {
    let e = Essai::nouveau("hors");
    let d = e.0.join("docs");
    std::os::unix::fs::symlink(&e.0, d.join("sortie")).unwrap();
    fs::write(d.join("externe.md"),"![A](sortie/inconnu.png) ![B](%2e%2e/inconnu.png) ![C](https://exemple.org/p.png) ![D](.originaux/p.png)").unwrap();
    let r = e.lancer(&EXAMEN, true);
    assert_eq!(r["usages"].as_array().unwrap().len(), 3);
    assert!(r["ignores"].as_u64().unwrap() >= 4);
}
#[test]
fn une_image_sans_texte_alternatif_se_nomme_et_se_corrige() {
    let e = Essai::nouveau("muette");
    fs::write(e.0.join("docs/a.md"), "![](billet.png)\n").unwrap();
    let mut a = LOT.to_vec();
    a[7] = "1,2";
    let r = e.lancer(&a, false);
    assert_eq!(r["refus"], "Texte");
    assert_eq!(r["usages"], serde_json::json!([1]));
    a.extend(["--texte", "Bouton *Réserver*"]);
    // Le texte ne remplace jamais celui d'une image qui en a un.
    a[7] = "2";
    e.lancer(&a, false);
    a[7] = "1,2";
    let sim = e.lancer(&a, true);
    e.confirmer(&a, &sim, true);
    assert_eq!(
        e.lire("a-v2.md"),
        "![Bouton \\*Réserver\\*](billet-v2.png)\n"
    );
    assert!(e.lire("achat-v2.md").contains("![Bouton Réserver]"));
}
#[test]
fn une_image_dans_une_note_de_bas_de_page_est_un_usage() {
    let e = Essai::nouveau("note");
    fs::write(
        e.0.join("docs/a.md"),
        "texte[^1]\n\n[^1]: ![a](billet.png)\n",
    )
    .unwrap();
    let r = e.lancer(&EXAMEN, true);
    assert_eq!(r["usages"].as_array().unwrap().len(), 4);
    let sim = e.lancer(&LOT, true);
    e.confirmer(&LOT, &sim, true);
    assert_eq!(
        e.lire("a-v2.md"),
        "texte[^1]\n\n[^1]: ![a](billet-v2.png)\n"
    );
}
#[test]
fn un_lien_vers_un_fichier_cree_bloque_son_retrait() {
    let e = Essai::nouveau("repris");
    let d = e.0.join("docs");
    let sim = e.lancer(&LOT, true);
    let lot = e.confirmer(&LOT, &sim, true);
    let a = ["annuler", "docs", lot["lot"].as_str().unwrap()];
    let visa = e.lancer(&a, true);
    for repris in [
        "[la capture](billet-v2.png)",
        "[la page](achat-v2.md#suite)",
        "note[^1]\n\n[^1]: ![a](billet-v2.png)",
    ] {
        fs::write(d.join("ailleurs.md"), repris).unwrap();
        e.confirmer(&a, &visa, false);
        assert!(d.join("billet-v2.png").exists(), "{repris}");
    }
    fs::write(d.join("ailleurs.md"), "[autre](billet.png)").unwrap();
    e.confirmer(&a, &visa, true);
    assert!(!d.join("billet-v2.png").exists());
}
