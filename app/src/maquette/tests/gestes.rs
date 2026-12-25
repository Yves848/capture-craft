//! L'atelier manié comme à l'écran : des clics, des touches, et ce qui se peint ensuite.
use super::*;
use egui::{Event, Key, Modifiers, PointerButton};

const AMBRE: Color32 = Color32::from_rgb(255, 169, 61);
const FOND: [u8; 4] = [248, 250, 253, 255];
const BLEU: [u8; 4] = [37, 99, 235, 255];

struct Fenetre {
    ctx: egui::Context,
    a: Atelier,
    c: Partage,
    temps: f64,
    textes: Vec<(String, Rect)>,
    traits: Vec<Color32>,
    /// Où la capture se dessine, et ses pixels.
    cadre: Rect,
    image: Option<Arc<egui::ColorImage>>,
}
impl Fenetre {
    fn nouvelle(a: Atelier) -> Self {
        let mut f = Self {
            ctx: egui::Context::default(),
            a,
            c: partage(),
            temps: 0.,
            textes: vec![],
            traits: vec![],
            cadre: Rect::NOTHING,
            image: None,
        };
        f.passe(vec![]);
        f.passe(vec![]);
        f
    }
    fn passe(&mut self, events: Vec<Event>) {
        self.temps += 0.1;
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
            time: Some(self.temps),
            events,
            ..Default::default()
        };
        let (a, c) = (&mut self.a, &self.c);
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            a.afficher(ui, c);
        });
        for d in sortie.textures_delta.set.values().flatten() {
            let egui::ImageData::Color(image) = &d.image;
            if d.pos.is_none() && image.size == [L as usize, H as usize] {
                self.image = Some(image.clone())
            }
        }
        sortie.textures_delta.clear();
        (self.textes, self.traits) = (vec![], vec![]);
        let mut images = vec![];
        for s in &sortie.shapes {
            self.lire(&s.shape, &mut images)
        }
        if let Some(r) = images
            .into_iter()
            .max_by(|a, b| a.area().total_cmp(&b.area()))
        {
            self.cadre = r
        }
    }
    fn lire(&mut self, forme: &egui::Shape, images: &mut Vec<Rect>) {
        match forme {
            egui::Shape::Text(t) => self
                .textes
                .push((t.galley.text().into(), t.visual_bounding_rect())),
            egui::Shape::Rect(r) => {
                if r.stroke.width > 0. {
                    self.traits.push(r.stroke.color)
                }
                if r.brush.is_some() {
                    images.push(r.rect)
                }
            }
            egui::Shape::Mesh(m) => images.push(m.calc_bounds()),
            egui::Shape::Vec(v) => v.iter().for_each(|f| self.lire(f, images)),
            _ => {}
        }
    }
    fn voit(&self, texte: &str) -> bool {
        self.textes.iter().any(|(s, _)| s == texte)
    }
    /// Où se trouve à l'écran un point de la capture.
    fn point(&self, x: u32, y: u32) -> Pos2 {
        self.cadre.min + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * self.cadre.width() / L as f32
    }
    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        self.image.as_ref().unwrap()[(x as usize, y as usize)].to_array()
    }
    fn bouton(&mut self, pos: Pos2, pressed: bool) {
        self.passe(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ])
    }
    fn cliquer_ici(&mut self, pos: Pos2) {
        self.passe(vec![Event::PointerMoved(pos)]);
        self.bouton(pos, true);
        self.bouton(pos, false);
        // Loin du double-clic suivant.
        self.temps += 1.;
        self.passe(vec![]);
    }
    /// Le `n`e texte de ce nom, dans l'ordre où il se peint.
    fn cliquer(&mut self, texte: &str, n: usize) {
        let lieu = self.textes.iter().filter(|(s, _)| s == texte).nth(n);
        let lieu = lieu.unwrap_or_else(|| panic!("{texte} ? {:?}", self.textes));
        self.cliquer_ici(lieu.1.center())
    }
    fn touche(&mut self, key: Key, modifiers: Modifiers) {
        self.passe(vec![Event::ModifiersChanged(modifiers)]);
        for pressed in [true, false] {
            self.passe(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }])
        }
        self.passe(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    }
    fn annuler(&mut self) {
        self.touche(Key::Z, Modifiers::COMMAND)
    }
    fn glisser(&mut self, a: Pos2, b: Pos2) {
        self.passe(vec![Event::PointerMoved(a)]);
        self.bouton(a, true);
        for i in 1..=4 {
            self.passe(vec![Event::PointerMoved(a.lerp(b, i as f32 / 4.))])
        }
    }
}
/// Le bouton repéré, un outil en main.
fn repere(outil: Action) -> Fenetre {
    let mut a = atelier(None);
    a.candidats = vec![Candidat {
        zone: BOUTON,
        texte: None,
    }];
    a.outil = outil;
    Fenetre::nouvelle(a)
}
fn operations(f: &Fenetre) -> &[Operation] {
    &f.a.etat().operations
}

/// Critère 123.3 : « Suppr le retire de la proposition », qu'il ait bougé ou non.
#[test]
fn suppr_retire_le_composant_choisi_et_annuler_le_rend() {
    let milieu = |f: &Fenetre| f.point(50, 204);
    for outil in [Action::Deplacer, Action::Aspect] {
        let mut f = repere(outil);
        assert_eq!(f.pixel(44, 204), BLEU);
        f.cliquer_ici(milieu(&f));
        assert_eq!(f.a.selection, Some(0));
        let avant = operations(&f).to_vec();
        f.touche(Key::Delete, Modifiers::NONE);
        assert_eq!(f.pixel(44, 204), FOND, "{outil:?}");
        assert_eq!(operations(&f), retirer());
        assert_eq!(f.a.scene.apercu(f.a.etat()).unwrap().1, []);
        // Une touche qui se répète ne le ramène pas.
        f.touche(Key::Delete, Modifiers::NONE);
        assert_eq!(f.pixel(44, 204), FOND);
        f.annuler();
        assert_eq!(operations(&f), avant);
        assert_eq!(f.pixel(44, 204), BLEU);
    }
    // Déplacé, il disparaît de là où il est, et ne revient pas à son départ.
    let mut f = repere(Action::Deplacer);
    f.cliquer_ici(milieu(&f));
    for _ in 0..3 {
        f.touche(Key::ArrowUp, Modifiers::SHIFT);
    }
    assert_eq!(f.pixel(44, 174), BLEU);
    f.touche(Key::Backspace, Modifiers::NONE);
    assert_eq!((f.pixel(44, 174), f.pixel(44, 204)), (FOND, FOND));
    // Une copie s'en va, son modèle reste. Une gomme retirée rend ce qu'elle effaçait.
    for outil in [Action::Dupliquer, Action::Effacer] {
        let mut f = repere(outil);
        f.cliquer_ici(milieu(&f));
        assert_eq!(operations(&f).len(), 1);
        f.touche(Key::Delete, Modifiers::NONE);
        assert_eq!(operations(&f), [], "{outil:?}");
        assert_eq!((f.pixel(44, 204), f.pixel(120, 204)), (BLEU, FOND));
    }
}

#[test]
fn suppr_dans_un_champ_n_y_efface_que_du_texte() {
    let mut f = repere(Action::Deplacer);
    f.cliquer_ici(f.point(50, 204));
    let avant = operations(&f).to_vec();
    let nom = f.a.variante().nom.clone();
    // Le nom de la variante, dans le panneau.
    f.cliquer(&nom, 0);
    assert!(f.ctx.egui_wants_keyboard_input());
    f.touche(Key::End, Modifiers::NONE);
    f.touche(Key::Backspace, Modifiers::NONE);
    assert_eq!(f.a.variante().nom, "");
    assert_eq!(operations(&f), avant);
    assert_eq!(f.pixel(44, 204), BLEU);
}

/// Critères 123.4 et 124.3 : posé sur un élément resté en place, il se signale pendant le
/// geste et après, comme deux retouches qui se chevauchent.
#[test]
fn une_retouche_sur_un_element_reste_en_place_se_signale() {
    let t = &tr().maquette;
    let mut f = repere(Action::Deplacer);
    f.cliquer_ici(f.point(50, 204));
    f.a.candidats.clear();
    // Sur les mots de la page.
    let (a, b) = (f.point(50, 204), f.point(160, 170));
    f.glisser(a, b);
    assert!(f.traits.contains(&AMBRE));
    f.bouton(b, false);
    f.passe(vec![Event::PointerGone]);
    f.a.selection = None;
    f.passe(vec![]);
    assert!(f.traits.contains(&AMBRE));
    f.cliquer(t.valider, 0);
    assert!(f.a.etat().accord.is_none());
    // L'accepter est la décision de l'auteur.
    f.a.selection = Some(0);
    f.passe(vec![]);
    f.cliquer(t.accepter, 0);
    f.cliquer(t.valider, 0);
    assert!(f.a.etat().accord.is_some());
    // Choisie, elle montre son départ en ambre ; il ne reste que cela.
    f.a.selection = None;
    f.passe(vec![]);
    assert!(!f.traits.contains(&AMBRE));
    // À une place libre, rien ne se signale.
    let mut f = repere(Action::Deplacer);
    f.cliquer_ici(f.point(50, 204));
    f.a.candidats.clear();
    let (a, b) = (f.point(50, 204), f.point(50, 120));
    f.glisser(a, b);
    assert!(!f.traits.contains(&AMBRE));
    f.bouton(b, false);
    f.passe(vec![]);
    f.cliquer(t.valider, 0);
    assert!(f.a.etat().accord.is_some());
}

/// Gêne de 123 : une retouche refusée ne cache plus les autres, et dit laquelle elle est.
#[test]
fn une_retouche_refusee_laisse_les_autres_a_l_ecran() {
    let t = &tr().maquette;
    let mut a = atelier(None);
    let mut e = EtatPrive {
        operations: retirer(),
        ..Default::default()
    };
    // Un libellé encore vide, à côté.
    e.operations
        .push(Operation::nouvelle(Action::Libelle, zone(40, 100, 60, 20)));
    a.modifier(e);
    let mut f = Fenetre::nouvelle(a);
    assert_eq!(f.pixel(44, 204), FOND);
    // Son motif est sous elle, dans la liste, et au bas de la fenêtre.
    let lieux: Vec<_> = f.textes.iter().filter(|(s, _)| s == t.deborde).collect();
    let rang = |s: &str| f.textes.iter().find(|(t, _)| t == s).unwrap().1.top();
    assert_eq!(lieux.len(), 2, "{:?}", f.textes);
    assert!(lieux[0].1.top() > rang(&format!("2 · {}", t.libelle)));
    // Elle ne se valide pas pour autant.
    f.cliquer(t.valider, 0);
    assert!(f.a.etat().accord.is_none());
}

/// Gêne de 123 : la copie arrive à côté de son modèle.
#[test]
fn la_copie_se_pose_a_cote_du_modele() {
    let mut f = repere(Action::Deplacer);
    f.cliquer_ici(f.point(50, 204));
    f.touche(Key::D, Modifiers::COMMAND);
    // Les mots de la page commencent à 130 : à droite, il n'y a pas la place.
    assert_eq!(operations(&f)[1].destination, zone(40, 236, 64, 28));
    assert_eq!(f.a.scene.gene(f.a.etat(), 1), None);
    // L'outil fait de même.
    let mut f = repere(Action::Dupliquer);
    f.cliquer_ici(f.point(50, 204));
    assert_eq!(operations(&f)[0].destination, zone(40, 236, 64, 28));
}

/// Gêne de 124 : le libellé d'un bouton entier laisse l'icône de côté.
#[test]
fn le_libelle_d_un_bouton_laisse_son_icone() {
    let image = page(0, &[(40, 200)]);
    let mut octets = image.octets().to_vec();
    for y in 209..219 {
        for x in 41..50 {
            let i = 4 * (y * L + x) as usize;
            octets[i..i + 3].copy_from_slice(&[255; 3])
        }
    }
    let (d, o) = charger(&ImageRvba::new(L, H, octets).unwrap(), None);
    let mut a = Atelier::nouveau(&d, o, false).unwrap();
    a.candidats = vec![Candidat {
        zone: BOUTON,
        texte: None,
    }];
    a.outil = Action::Libelle;
    // Tracée à la main, la zone est celle qu'on a voulue.
    a.ajouter(BOUTON, None);
    assert_eq!(a.etat().operations[0].source, BOUTON);
    a.annuler();
    // Que le moteur ait lu le texte ou non, un clic sur le bouton laisse son icône.
    let mut f = Fenetre::nouvelle(a);
    for lu in [true, false] {
        if lu {
            f.a.candidats.push(Candidat {
                zone: zone(58, 208, 28, 12),
                texte: Some("OK".into()),
            })
        }
        f.cliquer_ici(f.point(95, 204));
        let z = operations(&f)[0].source;
        assert!((51..58).contains(&z.x), "{lu} {z:?}");
        if lu {
            f.annuler();
            f.a.candidats.pop();
        }
    }
    let mut e = f.a.etat().clone();
    e.operations[0].texte = "oui".into();
    f.a.modifier(e);
    f.passe(vec![]);
    assert_eq!((f.pixel(45, 212), f.pixel(49, 217)), ([255; 4], [255; 4]));
}

/// Gêne de 128 : le bouton dit où il mène.
#[test]
fn le_retour_dit_quelle_maquette_il_ouvre() {
    let t = &tr().maquette;
    let a = suivi(&page(0, &[]));
    let ancienne = a.projet.origine.clone();
    let mut f = Fenetre::nouvelle(a);
    f.cliquer(t.reprendre, 0);
    f.cliquer(t.masques, 0);
    // Le titre de la page, puis le bouton.
    f.cliquer(t.suite, 1);
    let nouvelle = f.a.projet.origine.clone();
    assert_ne!(nouvelle, ancienne);
    let noms = [t.original, t.vers_la_suite];
    assert!(f.voit(noms[0]) && !f.voit(noms[1]), "{:?}", f.textes);
    f.cliquer(noms[0], 0);
    assert_eq!(f.a.projet.origine, ancienne);
    assert!(f.voit(noms[1]) && !f.voit(noms[0]), "{:?}", f.textes);
    f.cliquer(noms[1], 0);
    assert_eq!(f.a.projet.origine, nouvelle);
    assert!(f.voit(noms[0]));
}

/// Gêne de 125 : une variante retirée par mégarde revient par Annuler.
#[test]
fn annuler_rend_la_variante_retiree() {
    let t = &tr().maquette;
    let mut a = atelier(None);
    a.modifier(EtatPrive {
        operations: retirer(),
        ..Default::default()
    });
    a.active = a.projet.dupliquer(0).unwrap();
    a.projet.variantes[1].nom = "allege".into();
    let avant = a.projet.clone();
    let mut f = Fenetre::nouvelle(a);
    f.cliquer(t.supprimer, 0);
    assert_eq!(f.a.projet.variantes.len(), 1);
    // Ce qui vient d'être fait se défait d'abord, puis le retrait.
    let mut e = f.a.etat().clone();
    e.titre = "autre".into();
    f.a.modifier(e);
    f.passe(vec![]);
    f.annuler();
    assert_eq!(f.a.projet.variantes.len(), 1);
    assert_ne!(f.a.etat().titre, "autre");
    f.annuler();
    let noms = |p: &Projet| -> Vec<_> { p.variantes.iter().map(|v| v.nom.clone()).collect() };
    assert_eq!(noms(&f.a.projet), noms(&avant));
    assert_eq!(f.a.projet.variantes[1], avant.variantes[1]);
    assert_eq!(f.a.active, 1);
    // Une fois : la retouche de la première reste là.
    f.a.active = 0;
    assert_eq!(operations(&f), retirer());
    // Le bouton la rend aussi, quand la variante restante n'a rien à défaire.
    f.a.active = 0;
    f.a.projet.variantes.truncate(2);
    f.a.projet.variantes[1].historique.truncate(1);
    f.a.projet.variantes[1].position = 0;
    f.passe(vec![]);
    f.cliquer(t.supprimer, 0);
    assert_eq!(f.a.projet.variantes.len(), 1);
    f.cliquer(t.avant, 0);
    assert_eq!(f.a.projet.variantes.len(), 2);
}

/// Gêne de 123 : le repérage lancé depuis « Observé » se montre.
#[test]
fn reperer_depuis_l_observation_passe_a_la_proposition() {
    let t = &tr().maquette;
    let mut f = Fenetre::nouvelle(atelier(None));
    f.cliquer(t.observer, 0);
    assert!(f.a.vue == Vue::Observee);
    f.cliquer(t.detecter, 0);
    assert!(f.a.vue == Vue::Proposee);
}

/// Gêne de 127 : le seuil du contrôle a un nom.
#[test]
fn le_seuil_du_controle_a_un_nom() {
    let f = Fenetre::nouvelle(suivi(&page(0, &[])));
    let seuil = f.textes.iter().find(|(s, _)| s == tr().comparaison.seuil);
    let valeur = f.textes.iter().find(|(s, _)| s.ends_with(" %")).unwrap();
    let seuil = seuil.unwrap_or_else(|| panic!("{:?}", f.textes));
    assert!((seuil.1.center().y - valeur.1.center().y).abs() < 6.);
}

/// Gêne de 125 : deux variantes diffèrent, elles ne régressent pas, et chacune a son nom.
#[test]
fn deux_variantes_se_comparent_par_leur_nom_sans_regression() {
    let t = &tr().maquette;
    let c = &tr().comparaison;
    let mut a = atelier(None);
    a.projet.variantes[0].nom = "actuelle".into();
    a.active = a.projet.dupliquer(0).unwrap();
    a.projet.variantes[1].nom = "allege".into();
    a.modifier(EtatPrive {
        operations: retirer(),
        ..Default::default()
    });
    for (n, noms) in [
        (
            0,
            [
                t.observer.to_owned(),
                format!("{} {} · {}", t.variante, 2, "allege"),
            ],
        ),
        (
            1,
            [
                format!("{} {} · {}", t.variante, 1, "actuelle"),
                format!("{} {} · {}", t.variante, 2, "allege"),
            ],
        ),
    ] {
        let mut b = atelier(None);
        b.projet = a.projet.clone();
        b.active = 1;
        let mut f = Fenetre::nouvelle(b);
        f.cliquer(t.comparer, n);
        for _ in 0..200 {
            if !f.voit(c.attente) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            f.passe(vec![]);
        }
        assert!(!f.voit(c.verdicts[2]), "{:?}", f.textes);
        assert!(f.voit(c.differences), "{:?}", f.textes);
        assert!(!f.voit(c.avant) && !f.voit(c.apres) && !f.voit(t.proposer));
        for nom in noms {
            assert!(f.voit(&nom), "{nom} {:?}", f.textes);
        }
    }
}

/// Gêne de 127 : le refus d'une image dit pourquoi, et quel fichier ouvrir.
#[test]
fn une_image_qui_a_son_document_renvoie_a_lui() {
    let dossier = std::env::temp_dir().join(format!("livraison-{}", std::process::id()));
    let originaux = dossier.join(".originaux");
    std::fs::create_dir_all(&originaux).unwrap();
    let c = partage();
    let png = encoder_png(&page(0, &[])).unwrap();
    for d in [&dossier, &originaux] {
        let (doc, _) = Document::nouveau("livree.png", &png).unwrap();
        std::fs::write(d.join("livree.png"), &png).unwrap();
        std::fs::write(d.join("livree.json"), doc.ecrire()).unwrap();
    }
    std::fs::write(dossier.join("seule.png"), &png).unwrap();
    let ouvrir = |chemin: std::path::PathBuf| {
        let mut a = atelier(None);
        let r = a.appliquer(&chemin, &c, Demarche::Candidate, c.generation());
        a.essayer(r);
        (a.nouvelle.is_some(), a.message)
    };
    let (ouverte, message) = ouvrir(dossier.join("livree.png"));
    let message = message.unwrap();
    assert!(!ouverte && message.contains("livree.json"), "{message}");
    // Le geste indiqué marche.
    assert_eq!(ouvrir(dossier.join("livree.json")), (true, None));
    assert_eq!(ouvrir(dossier.join("seule.png")), (true, None));
    // Le dossier des originaux reste fermé, document compris.
    for nom in ["livree.png", "livree.json"] {
        let (ouverte, message) = ouvrir(originaux.join(nom));
        let message = message.unwrap();
        assert!(!ouverte && message != tr().maquette.conflit, "{message}");
        assert!(!message.contains("livree.json"), "{message}");
    }
    std::fs::remove_dir_all(&dossier).unwrap();
}

/// Un accord qui ne correspond plus au rendu se redonne : sans quoi rien ne sort, et le
/// bouton « Valider » reste éteint.
#[test]
fn un_accord_perime_se_redonne() {
    let t = &tr().maquette;
    let mut a = suivi(&page(0, &[]));
    let v = &mut a.projet.variantes[0];
    v.historique[v.position].accord = Some("ancien".into());
    let mut f = Fenetre::nouvelle(a);
    f.cliquer(t.apercu, 0);
    assert!(f.a.apercu.is_none() && f.voit(t.alerte));
    f.cliquer(t.valider, 0);
    f.cliquer(t.apercu, 0);
    assert!(f.a.apercu.is_some());
}
