use super::*;
use crate::composants::banc::Fenetre;
use std::fs;
struct Essai(std::path::PathBuf);
impl Drop for Essai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn essai(nom: &str) -> (Essai, Partage, Atelier) {
    let d = std::env::temp_dir().join(format!("ccraft-demo-{}-{nom}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let c = Partage::depuis(Ok(d.join("c.json")));
    let mut a = Atelier::nouveau(&c);
    a.exemple_demo().unwrap();
    a.demo.options.incident = 3;
    a.demo.options.largeur = 240;
    a.demo.options.pas = 1000;
    a.demo.controle =
        Some(Controle::examiner(&a.film, &a.regle, 3, &AtomicBool::new(false)).unwrap());
    (Essai(d), c, a)
}
fn projet(a: &Atelier) -> rendu::Projet {
    rendu::Projet {
        film: a.film.clone(),
        controle: a.demo.controle.clone().unwrap(),
        options: a.demo.options.clone(),
        plan: a.demo.plan(a).unwrap(),
        sequence: a.triplet(),
    }
}
#[test]
fn refus_tant_que_le_deplacement_n_est_pas_confirme() {
    let (d, c, mut a) = essai("prive");
    let b = a.demo.controle.as_ref().unwrap();
    assert_eq!(b.a_revoir, vec![4]);
    assert_eq!(b.masques[4].len(), 2);
    assert_eq!(b.masques[4][1].x, 350);
    assert!(!b.pret());
    let p = projet(&a);
    assert_eq!(p.plan.observee, 400);
    assert_eq!(p.plan.duree, 5000);
    assert!(
        p.produire(&c, a.generation, &AtomicBool::new(false))
            .is_err()
    );
    assert!(a.executer(&c, Sortie::DossierDemo, &d.0).is_err());
    assert!(fs::read_dir(d.0.clone()).unwrap().next().is_none());
    a.demo.controle.as_mut().unwrap().confirmes.push(4);
    assert!(!a.demo.autorise());
    a.demo.valide = true;
    assert!(a.demo.autorise());
    a.demo.modifier();
    assert!(!a.demo.autorise());
}
#[test]
fn deux_formats_proteges_dossier_complet_et_refus_ecrasement() {
    let (d, c, mut a) = essai("formats");
    a.demo.controle.as_mut().unwrap().confirmes.push(4);
    a.demo.valide = true;
    for format in [Format::Gif, Format::Mp4] {
        a.demo.options.format = format;
        let p = projet(&a);
        let stop = AtomicBool::new(true);
        assert!(p.produire(&c, a.generation, &stop).is_err());
        stop.store(false, Ordering::Release);
        let l = p.produire(&c, a.generation, &stop).unwrap();
        assert_eq!(l.animation.temps.last(), Some(&5000));
        let n = l.animation.temps.iter().position(|&n| n == 2400).unwrap();
        assert_eq!(l.animation.temps[n + 1], 2800);
        for frame in &l.animation.images {
            assert!(frame.pixel(25, 32)[0] < 70);
        }
        assert!(l.animation.images[n + 1].pixel(130, 32)[0] < 70);
        let octets = l.animation.octets.clone();
        let ext = format.extension();
        let parent = d.0.join(ext);
        fs::create_dir(&parent).unwrap();
        a.demo.livraison = Some(l);
        let f = parent.join(format!("export.{ext}"));
        a.executer(&c, Sortie::Animation, &f).unwrap();
        assert!(a.executer(&c, Sortie::Animation, &f).is_err());
        assert_eq!(fs::read(&f).unwrap(), octets);
        a.executer(&c, Sortie::DossierDemo, &parent).unwrap();
        let refus = a.executer(&c, Sortie::DossierDemo, &parent).unwrap_err();
        assert_eq!(refus, tr().instant.destination);
        let dossier = parent.join("demo-courte");
        assert_eq!(
            fs::read(dossier.join(format!("demo.{ext}"))).unwrap(),
            octets
        );
        for nom in ["README.md", "ticket.md"] {
            let markdown = fs::read_to_string(dossier.join(nom)).unwrap();
            assert!(markdown.contains(&format!("demo.{ext}")));
            assert!(!markdown.contains(tr().instant.archive));
        }
        assert_eq!(fs::read_dir(dossier).unwrap().count(), 6);
        a.demo.livraison = None;
    }
}
#[test]
fn lecture_guidee_zoom_marqueur_et_annulation() {
    let (_d, _c, mut a) = essai("geste");
    a.demo.options.guide = true;
    a.demo.options.grossissement = 150;
    a.demo.options.reperes.push(Geste {
        ms: 2400,
        manuel: true,
        point: [398, 195],
        clic: true,
    });
    let p = projet(&a);
    assert_eq!(p.plan.duree, 6600);
    let n = p.plan.vues.iter().position(|v| v.indice == 3).unwrap();
    assert_eq!(p.plan.vues[n].duree, 2000);
    let image = rendu::composer(&p.film, &p.controle, &p.options, &p.plan, n).unwrap();
    assert_eq!(taille(&image), [240, 118]);
    assert!(p.plan.vues[n].geste.unwrap().manuel);
    a.demo.valide = true;
    a.invalider();
    assert!(a.demo.controle.is_none() && !a.demo.autorise());
}

#[test]
fn changement_de_sequence_invalide_la_livraison() {
    let (_d, c, mut a) = essai("retour");
    let ctx = egui::Context::default();
    a.demo.sequence = Some(a.sequence);
    a.demo.controle.as_mut().unwrap().confirmes.push(4);
    a.demo.valide = true;
    a.demo.livraison = Some(
        projet(&a)
            .produire(&c, a.generation, &AtomicBool::new(false))
            .unwrap(),
    );
    a.choisir(1);
    a.sequence = a.film.sequence(1);
    let mut demo = std::mem::take(&mut a.demo);
    demo.suivre(&ctx, &a).unwrap();
    assert!(!demo.autorise() && demo.livraison.is_none());
    assert_eq!(demo.options.incident, 1);
}

#[test]
fn la_demo_protegee_marque_aussi_le_recadrage() {
    let (_d, _c, mut a) = essai("exemples");
    a.demo.options.exemples = true;
    a.demo.options.grossissement = 150;
    let mut p = projet(&a);
    p.controle.cible = Some([400, 100]);
    let n = p
        .plan
        .vues
        .iter()
        .position(|v| v.indice == p.options.incident)
        .unwrap();
    let vue = rendu::composer(&p.film, &p.controle, &p.options, &p.plan, n).unwrap();
    let h = rendu::dimensions(&p.film.vues()[0].image, p.options.largeur)[1];
    assert_eq!(vue.hauteur(), h + rendu::HAUTEUR_BANDEAU);
    assert!(
        vue.octets()[(h * vue.largeur() * 4) as usize..]
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[0] > 180)
    );
}
#[test]
fn la_largeur_se_tape_sous_un_message_qui_s_efface() {
    for protege in [false, true] {
        let (_d, c, mut a) = essai(if protege { "largeur-p" } else { "largeur" });
        a.onglet = Onglet::Demo;
        a.protege = protege;
        a.demo.panneau = Panneau::Export;
        a.message = tr().instant.succes.into();
        let mut f = Fenetre::nouvelle();
        // L'examen des masques se fait sur un autre fil.
        for _ in 0..3000 {
            f.passe(vec![], |ui| a.afficher(ui, &c));
            if f.affiche("240") {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        f.cliquer("240", |ui| a.afficher(ui, &c));
        assert_eq!(a.message, tr().instant.succes);
        f.taper("1280", |ui| a.afficher(ui, &c));
        assert_eq!(a.demo.options.largeur, 1280);
        assert!(a.message.is_empty());
    }
}
#[test]
fn le_poids_s_ecrit_avec_la_virgule_et_deux_decimales() {
    let (_d, c, mut a) = essai("poids");
    a.demo.controle.as_mut().unwrap().confirmes.push(4);
    a.demo.valide = true;
    let mut l = projet(&a)
        .produire(&c, a.generation, &AtomicBool::new(false))
        .unwrap();
    l.animation.octets = vec![0; 31_000];
    a.demo.livraison = Some(l);
    a.demo.sequence = Some(a.sequence);
    a.demo.evenements.clone_from(&a.evenements);
    a.onglet = Onglet::Demo;
    let mut f = Fenetre::nouvelle();
    f.passe(vec![], |ui| a.afficher(ui, &c));
    let poids = format!(" · 0,03 {}", tr().instant.unite);
    assert!(f.textes.iter().any(|t| t.texte.ends_with(&poids)));
}
