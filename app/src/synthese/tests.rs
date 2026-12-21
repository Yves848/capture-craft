use super::*;
use std::fs;
struct Essai(PathBuf);
impl Essai {
    fn de(nom: &str) -> Self {
        let d = std::env::temp_dir().join(format!("cc-extraits-{}-{nom}", std::process::id()));
        fs::create_dir(&d).unwrap();
        Self(d)
    }
    fn configuration(&self) -> Partage {
        Partage::depuis(Ok(self.0.join("configuration.json")))
    }
    fn image(&self, nom: &str, retard: u32) -> PathBuf {
        let f = self.0.join(nom);
        let mut pixels = vec![];
        for j in 0..96u32 {
            pixels.extend([j.saturating_sub(retard) as u8, 16, 24, 255].repeat(128))
        }
        fs::write(
            &f,
            encoder_png(&ImageRvba::new(128, 96, pixels).unwrap()).unwrap(),
        )
        .unwrap();
        f
    }
}
impl Drop for Essai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn coupe() -> Plan {
    Plan {
        bandes: vec![Bande {
            axe: Axe::Lignes,
            debut: 20,
            fin: 45,
        }],
        ..Default::default()
    }
}
#[test]
fn ouvrir_un_projet_enregistrer_copier_et_livrer_au_studio_et_au_guide() {
    let d = Essai::de("guide");
    let c = d.configuration();
    let f = d.image("original.png", 0);
    let mut a = Atelier::bibliotheque(&[f]).unwrap();
    a.serie.projet.etat.courant().plan = coupe();
    a.serie.projet.etat.ajouter(
        "nom-prive".into(),
        Plan {
            mode: Mode::Preuve,
            ..coupe()
        },
        false,
    );
    let j = d.0.join("projet.json");
    a.fichier(Fichier::Sauver, &j, &c).unwrap();
    a.serie.projet.etat.extraits.clear();
    a.fichier(Fichier::Ouvrir, &j, &c).unwrap();
    assert_eq!(a.serie.projet.etat.extraits.len(), 2);
    a.copier(&egui::Context::default(), &c).unwrap();
    let operation = a.fichier(Fichier::Guide, &d.0, &c).unwrap().unwrap();
    a.lancer(&egui::Context::default(), &c, operation);
    a.travail
        .take()
        .unwrap()
        .reception
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap()
        .1
        .unwrap();
    let g = d.0.join("guide-extraits");
    let texte = fs::read_to_string(g.join(ccraft_coeur::TEXTE_DU_MODE_OPERATOIRE)).unwrap();
    assert!(!texte.contains("nom-prive"));
    assert!(texte.contains("01.png") && texte.contains("02.png"));
    let png = d.0.join("studio.png");
    a.fichier(Fichier::Studio, &png, &c).unwrap();
    assert!(a.studio.is_some());
    assert_eq!(fs::read(g.join("02.png")).unwrap(), fs::read(png).unwrap());
}
#[test]
fn revoir_toutes_les_captures_decalees_et_bloquer_un_original_modifie() {
    let d = Essai::de("lot");
    let c = d.configuration();
    let f = d.image("premiere.png", 0);
    let g = d.image("suivante.png", 4);
    let mut a = Atelier::bibliotheque(&[f, g]).unwrap();
    let m = Modele::creer(&a.serie.prise, &coupe()).unwrap();
    a.serie.appliquer(&m).unwrap();
    assert!(a.serie.projet.etat.extrait().revoir);
    a.serie.projet.etat.courant().revoir = false;
    assert!(a.serie.livrer(false, &d.0, &c).is_err());
    assert!(!d.0.join("extrait-001.png").exists());
    a.changer(1).unwrap();
    assert_eq!(a.serie.projet.etat.extrait().plan.bandes[0].debut, 24);
    a.serie.projet.etat.courant().revoir = false;
    a.serie.livrer(false, &d.0, &c).unwrap();
    assert!(d.0.join("extrait-002.png").exists());
    d.image("suivante.png", 8);
    assert!(
        a.fichier(Fichier::Png, &d.0.join("sortie.png"), &c)
            .is_err()
    );
    assert!(!d.0.join("sortie.png").exists());
}
#[test]
fn un_profil_confidentiel_coupe_les_sorties_et_le_presse_papiers() {
    let d = Essai::de("prive");
    let c = d.configuration();
    let mut a = Atelier::bibliotheque(&[d.image("prive.png", 0)]).unwrap();
    a.serie.projet.etat.courant().plan = coupe();
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(a.copier(&egui::Context::default(), &c).is_err());
    for f in [
        Fichier::Png,
        Fichier::Sauver,
        Fichier::Modele,
        Fichier::Guide,
        Fichier::Studio,
    ] {
        assert!(a.fichier(f, &d.0.join("sortie"), &c).is_err());
    }
}
#[test]
fn poignees_proches_et_axe_actif() {
    let p = coupe();
    assert_eq!(
        super::toile::proche(&p, Axe::Lignes, 19, 1.),
        Some((0, true))
    );
    assert_eq!(
        super::toile::proche(&p, Axe::Lignes, 47, 1.),
        Some((0, false))
    );
    assert_eq!(super::toile::proche(&p, Axe::Lignes, 30, 1.), None);
    assert_eq!(super::toile::proche(&p, Axe::Colonnes, 20, 1.), None);
}
