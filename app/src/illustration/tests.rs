use super::*;
use crate::composants::banc::Fenetre;
use ccraft_coeur::{Annotation, ImageRvba, illustration::Style};
use eframe::egui::{Event, Modifiers, PointerButton};

fn atelier(formes: &[RectPx], annotations: &[serde_json::Value]) -> Atelier {
    let image = ImageRvba::new(300, 200, [250, 250, 252, 255].repeat(300 * 200)).unwrap();
    let mut prise = Prise::image(&image).unwrap();
    prise.document.annotations = annotations
        .iter()
        .map(|a| serde_json::from_value::<Annotation>(a.clone()).unwrap())
        .collect();
    prise.document.illustration = Some(Illustration {
        objets: formes
            .iter()
            .enumerate()
            .map(|(i, r)| Objet::nouveau(i as u64 + 1, *r, Forme::Barre, 2))
            .collect(),
        ..Default::default()
    });
    Atelier::nouveau(prise, &Partage::depuis(Err("vierge".into())))
}
fn z(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
    RectPx {
        x,
        y,
        largeur,
        hauteur,
    }
}
fn fleche(x: f32, y: f32) -> serde_json::Value {
    serde_json::json!({ "type": "fleche", "de": [10.0, 190.0], "vers": [x, y],
        "trace": { "couleur": "#e5484d", "epaisseur": 6.0 } })
}
fn gardees(a: &Atelier) -> Vec<bool> {
    a.courant.objets.iter().map(|o| o.conserve).collect()
}

/// Une flèche s'arrête à quatre pixels de son bouton, un encadrement en réunit deux : l'étape
/// garde les trois. Celle qui ne montre rien se dit, sans quoi le bouton paraît sans effet.
#[test]
fn l_etape_garde_ce_que_ses_annotations_montrent() {
    let formes = [
        z(100, 40, 80, 24),
        z(40, 100, 60, 16),
        z(120, 100, 60, 16),
        z(200, 100, 60, 16),
    ];
    let cadre = serde_json::json!({ "type": "rectangle",
        "zone": { "x": 34.0, "y": 92.0, "largeur": 152.0, "hauteur": 32.0 },
        "trace": { "couleur": "#e5484d", "epaisseur": 4.0 } });
    let mut a = atelier(&formes, &[fleche(96., 52.), cadre]);
    a.garder_les_cibles();
    assert_eq!(gardees(&a), [true, true, true, false]);
    assert_eq!(a.message, None);

    let mut a = atelier(&formes, &[fleche(150., 180.)]);
    a.garder_les_cibles();
    assert_eq!(gardees(&a), [false; 4]);
    assert_eq!(a.message.as_deref(), Some(tr().illustration.sans_forme));
}

fn vierge() -> Partage {
    Partage::depuis(Err("vierge".into()))
}
/// Une configuration dans un dossier à part, avec un préréglage.
fn avec_prereglage(essai: &str, nom: &str, style: &Style) -> (Partage, std::path::PathBuf) {
    let dossier = std::env::temp_dir().join(format!("ccraft-{essai}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    let c = Partage::depuis(Ok(dossier.join("configuration.json")));
    let recettes = serde_json::json!({ "version": 1, "styles": { nom: style }, "profils": {} });
    std::fs::write(dossier.join("simplifications.json"), recettes.to_string()).unwrap();
    (c, dossier)
}
/// Tire de `de` à `vers` en `pas` images, comme le fait une souris.
fn tirer(f: &mut Fenetre, a: &mut Atelier, c: &Partage, de: Pos2, vers: Pos2, pas: u32) {
    let bouton = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let mut jouer = |e: Event| f.passe(vec![e], |ui| a.afficher(ui, c, false));
    jouer(Event::PointerMoved(de));
    jouer(bouton(de, true));
    for i in 1..=pas {
        jouer(Event::PointerMoved(
            de + (vers - de) * (i as f32 / pas as f32),
        ));
    }
    jouer(bouton(vers, false));
    f.passe(vec![], |ui| a.afficher(ui, c, false));
}

/// Une couleur se cherche en tirant : chaque nuance traversée n'est pas un choix. Les pas
/// qu'elle prendrait chasseraient de l'historique les formes tracées avant elle.
#[test]
fn un_reglage_tire_ne_fait_qu_un_pas() {
    let c = vierge();
    let mut f = Fenetre::nouvelle();
    let mut a = atelier(&[z(100, 40, 80, 24)], &[]);
    let depart = a.courant.clone();
    f.cliquer(tr().illustration.categories, |ui| a.afficher(ui, &c, false));
    for _ in 0..8 {
        f.passe(vec![], |ui| a.afficher(ui, &c, false));
    }
    // La glissière précède son nom.
    let detail = f.texte(tr().illustration.detail).place.left_center();
    let (de, vers) = (detail - Vec2::new(138., 0.), detail - Vec2::new(50., 0.));
    tirer(&mut f, &mut a, &c, de, vers, 12);
    assert_eq!(a.courant.style.detail, 3);
    assert_eq!(a.passe.len(), 1);
    a.annuler(false);
    assert_eq!(a.courant, depart);

    // La case de couleur est au-dessus de son numéro ; son nuancier s'ouvre dessous.
    let pastille = f.texte("1").place.center() - Vec2::new(0., 30.);
    tirer(&mut f, &mut a, &c, pastille, pastille, 1);
    for (y, tours) in [(90., 1), (130., 2)] {
        let de = pastille + Vec2::new(-60., y);
        tirer(&mut f, &mut a, &c, de, de + Vec2::new(90., 40.), 30);
        assert_ne!(a.courant.style.palette, depart.style.palette, "{y}");
        assert_eq!(a.passe.len(), tours, "{y}");
    }
}

/// Un préréglage appliqué change les formes déjà posées, sauf celles que l'auteur a corrigées.
#[test]
fn un_prereglage_applique_change_les_formes_deja_posees() {
    let style = Style {
        garder_entetes: false,
        forme_texte: Forme::Aplat,
        ..Default::default()
    };
    let (c, dossier) = avec_prereglage("applique", "sobre", &style);
    let mut a = atelier(
        &[z(10, 10, 80, 24), z(10, 50, 60, 16), z(10, 90, 60, 16)],
        &[],
    );
    a.styles = styles::Catalogue::ouvrir(&c, false);
    let o = &mut a.courant.objets;
    (o[0].role, o[0].conserve) = (Role::Entete, true);
    o[1].role = Role::Texte;
    // Corrigée à la main : elle ne suivait déjà plus son style.
    (o[2].role, o[2].forme) = (Role::Texte, Forme::Disque);
    let t = &tr().illustration;
    let mut f = Fenetre::nouvelle();
    f.cliquer(t.styles, |ui| a.afficher(ui, &c, false));
    for _ in 0..8 {
        f.passe(vec![], |ui| a.afficher(ui, &c, false));
    }
    f.cliquer_le(1, t.styles, |ui| a.afficher(ui, &c, false));
    f.cliquer("sobre", |ui| a.afficher(ui, &c, false));
    let etats: Vec<_> = (a.courant.objets.iter())
        .map(|o| (o.forme, o.conserve))
        .collect();
    assert_eq!(
        etats,
        [
            (Forme::Aplat, false),
            (Forme::Aplat, false),
            (Forme::Disque, false)
        ]
    );
    // Les réglages du moment sont ceux du préréglage choisi : rien à enregistrer par-dessus.
    assert_eq!(a.courant.style, style);
    f.cliquer(t.style_remplacer, |ui| a.afficher(ui, &c, false));
    assert_ne!(a.message.as_deref(), Some(t.style_enregistre));
    std::fs::remove_dir_all(dossier).unwrap();
}

/// Les boutons d'un préréglage parlent de lui, et sa suppression se confirme : pendant la
/// série d'un guide, « Retirer du mode opératoire » passait pour le retrait de l'étape.
#[test]
fn supprimer_un_prereglage_se_dit_et_se_confirme() {
    let (c, dossier) = avec_prereglage("supprime", "sobre", &Style::default());
    let mut a = atelier(&[z(10, 10, 80, 24)], &[]);
    a.styles = styles::Catalogue::ouvrir(&c, false);
    let t = &tr().illustration;
    let mut f = Fenetre::nouvelle();
    f.cliquer(t.styles, |ui| a.afficher(ui, &c, false));
    for _ in 0..8 {
        f.passe(vec![], |ui| a.afficher(ui, &c, false));
    }
    f.cliquer_le(1, t.styles, |ui| a.afficher(ui, &c, false));
    f.cliquer("sobre", |ui| a.afficher(ui, &c, false));
    let m = &tr().mode_operatoire;
    assert!(!f.affiche(m.dupliquer), "{}", m.dupliquer);
    assert!(!f.affiche(m.retirer), "{}", m.retirer);
    let garde = || {
        let texte = std::fs::read_to_string(dossier.join("simplifications.json")).unwrap();
        texte.contains("sobre")
    };
    // Un double-clic pose la question, et n'y répond pas.
    for bouton in [t.style_supprimer, t.style_supprimer, t.style_non] {
        f.cliquer(bouton, |ui| a.afficher(ui, &c, false));
        assert!(garde(), "{bouton}");
    }
    f.cliquer(t.style_supprimer, |ui| a.afficher(ui, &c, false));
    f.cliquer(t.style_oui, |ui| a.afficher(ui, &c, false));
    assert!(!garde());
    std::fs::remove_dir_all(dossier).unwrap();
}

/// Le détail et les catégories ne servent qu'à la détection. Passer à une version qui ne change
/// qu'eux retire l'accord sans rien changer à l'image : cela se dit.
#[test]
fn une_nouvelle_version_sans_effet_sur_les_formes_le_dit() {
    let (c, dossier) = avec_prereglage("sans-effet", "sobre", &Style::default());
    let mut a = atelier(&[z(10, 10, 80, 24)], &[]);
    a.styles = styles::Catalogue::ouvrir(&c, false);
    let suite = Style {
        detail: 3,
        ..Default::default()
    };
    a.styles.poser(&c, "sobre".into(), &suite).unwrap();
    let d = a.document();
    a.courant.valider(&d).unwrap();
    let t = &tr().illustration;
    let mut f = Fenetre::nouvelle();
    f.cliquer(t.style_actuel, |ui| a.afficher(ui, &c, false));
    assert_eq!(a.courant.style, suite);
    assert_eq!(a.message.as_deref(), Some(t.style_sans_effet));
    std::fs::remove_dir_all(dossier).unwrap();
}

/// La cible d'une annotation retirée ou déplacée rejoint les formes simplifiées. L'en-tête que
/// le style garde n'en est pas une.
#[test]
fn adapter_aux_cibles_libere_celles_que_rien_ne_montre_plus() {
    let formes = [z(100, 10, 80, 12), z(100, 40, 80, 24), z(40, 100, 60, 16)];
    let mut a = atelier(&formes, &[fleche(60., 104.)]);
    (a.courant.objets[0].role, a.courant.objets[0].conserve) = (Role::Entete, true);
    a.courant.objets[1].conserve = true;
    a.garder_les_cibles();
    assert_eq!(gardees(&a), [true, false, true]);
    let dit = (tr().illustration.cibles_liberees)(1);
    assert_eq!(a.message.as_ref(), Some(&dit));
    a.annuler(false);
    assert_eq!(gardees(&a), [true, true, false]);

    // Un repère que l'illustration commune garde n'est pas une ancienne cible.
    a.commune = Some(a.courant.clone());
    a.garder_les_cibles();
    assert_eq!(gardees(&a), [true, true, true]);
    assert_eq!(a.message, None);
}

/// L'illustration commune ne reprend pas ce que montre la seule étape qui la donne.
#[test]
fn les_formes_copiees_laissent_la_cible_a_son_etape() {
    let formes = [z(100, 10, 80, 12), z(100, 40, 80, 24), z(40, 100, 60, 16)];
    let mut a = atelier(&formes, &[fleche(60., 104.)]);
    (a.courant.objets[0].role, a.courant.objets[0].conserve) = (Role::Entete, true);
    // Restauré à la main, et visé par rien : un repère que l'auteur veut partout.
    a.courant.objets[1].conserve = true;
    a.courant.objets[2].conserve = true;
    let commune = a.partager();
    let gardes: Vec<_> = commune.objets.iter().map(|o| o.conserve).collect();
    assert_eq!(gardes, [true, true, false]);
    assert_eq!(gardees(&a), [true, true, true]);
}

/// Un travail commencé ne se jette pas d'un clic, ni d'un double-clic.
#[test]
fn quitter_un_travail_commence_se_confirme() {
    let c = vierge();
    let t = &tr().illustration;
    let mut f = Fenetre::nouvelle();
    let mut a = atelier(&[z(100, 10, 80, 12)], &[]);
    let mut issue = false;
    f.cliquer(t.quitter, |ui| {
        issue |= a.afficher(ui, &c, false).is_some();
    });
    assert!(issue, "rien à perdre");

    a.modifier(|i, _| i.objets[0].forme = Forme::Aplat);
    for (bouton, quitte) in [
        (t.quitter, false),
        (t.quitter, false),
        (t.quitter_non, false),
        (t.quitter, false),
        (t.quitter_oui, true),
    ] {
        let mut issue = false;
        f.cliquer(bouton, |ui| {
            issue |= a.afficher(ui, &c, false).is_some();
        });
        assert_eq!(issue, quitte, "{bouton}");
    }
}

/// Le refus du SVG nomme ce qui gêne, et ne parle pas d'annotations quand c'est le profil.
#[test]
fn le_refus_du_svg_nomme_ce_qui_gene() {
    let (c, dossier) = avec_prereglage("svg", "sobre", &Style::default());
    let t = &tr().illustration;
    let mut a = atelier(
        &[z(100, 10, 80, 12)],
        &[fleche(60., 104.), fleche(80., 104.)],
    );
    a.courant.autonome = true;
    a.prise.document.cotes = vec![
        serde_json::from_value(serde_json::json!({ "axe": "horizontal",
            "a": [10, 10], "b": [60, 10], "c": [0, 0], "libelle": "", "echelle": null }))
        .unwrap(),
    ];
    let d = a.document();
    a.courant.valider(&d).unwrap();
    let mut f = Fenetre::nouvelle();
    f.cliquer(t.svg, |ui| a.afficher(ui, &c, false));
    let message = a.message.clone().unwrap();
    let fleche = tr().outils.fleche.to_lowercase();
    assert_eq!(
        message,
        (t.svg_elements)(&format!("{}, {fleche}", t.svg_cote))
    );

    let session = |a: &Atelier| match a.refus_du_svg(&c, &a.document()) {
        Some(Refus::Session(dit)) => dit,
        _ => panic!("rien ne tient à la session"),
    };
    a.prise.document.cotes.clear();
    a.prise.document.annotations.clear();
    assert_eq!(session(&a), t.svg_a_valider);
    a.courant.autonome = false;
    assert_eq!(session(&a), t.svg_papier);
    a.prise.prive = true;
    assert_eq!(session(&a), t.svg_prive);
    std::fs::remove_dir_all(dossier).unwrap();
}
