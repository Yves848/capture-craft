//! Le panneau de suivi et ses pages, maniés dans leur fenêtre : ce qui s'y lit, ce qui s'y
//! clique, et ce que cela fait. Les textes se cherchent tels qu'ils sont peints.
#![cfg(test)]
use super::tests::{page, prendre, session, vue};
use super::*;
use ccraft_coeur::{Document, LigneLue};
use eframe::egui::{Event, Pos2};

/// La taille que l'application demande pour le panneau, et celle que Hyprland lui donne.
const PANNEAU: Vec2 = Vec2::new(475., 560.);
const PANNEAU_BAS: Vec2 = Vec2::new(520., 392.);

/// Un texte peint : où, sur combien de lignes, et ce qu'on en voit.
#[derive(Clone, Debug)]
struct Peint {
    texte: String,
    cadre: Rect,
    visible: Rect,
    lignes: usize,
}

struct Banc {
    ctx: egui::Context,
    c: Partage,
    s: Session,
    fenetre: Vec2,
    peints: Vec<Peint>,
    /// Les images peintes, réduites à ce qui s'en voit.
    images: Vec<Rect>,
    formes: Vec<egui::epaint::ClippedShape>,
    reponse: Reponse,
    /// La passe en demande-t-elle une autre tout de suite ?
    suite: bool,
}
impl Banc {
    fn nouveau(fenetre: Vec2) -> Self {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        Self {
            ctx,
            // Un fichier à venir : sans configuration, tout export se refuse.
            c: Partage::depuis(Ok(
                std::env::temp_dir().join("ccraft-sans-configuration.json")
            )),
            s: session(),
            fenetre,
            peints: vec![],
            images: vec![],
            formes: vec![],
            reponse: None,
            suite: false,
        }
    }
    /// Prend ces vues de `page`, à ces hauteurs, puis met en pause.
    fn avec(fenetre: Vec2, page: &ImageRvba, hauteurs: impl IntoIterator<Item = u32>) -> Self {
        let mut b = Self::nouveau(fenetre);
        for y in hauteurs {
            let ctx = b.ctx.clone();
            prendre(&mut b.s, &ctx, &vue(page, y));
        }
        b.s.suspendre();
        b.passe(vec![]);
        b.passe(vec![]);
        b
    }
    fn passe(&mut self, events: Vec<Event>) {
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.fenetre)),
            events,
            ..Default::default()
        };
        let (s, c) = (&mut self.s, &self.c);
        let mut reponse = None;
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            if let Some(r) = s.afficher(ui, c) {
                reponse = Some(r);
            }
        });
        sortie.textures_delta.clear();
        self.reponse = reponse;
        self.suite = sortie.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero();
        self.peints.clear();
        self.images.clear();
        for f in &sortie.shapes {
            relever(&f.shape, f.clip_rect, &mut self.peints, &mut self.images);
        }
        self.formes = sortie.shapes;
    }
    fn dit(&self, morceau: &str) -> bool {
        self.peints.iter().any(|p| p.texte.contains(morceau))
    }
    fn textes(&self) -> Vec<&str> {
        self.peints.iter().map(|p| p.texte.as_str()).collect()
    }
    /// Le texte qui commence par `debut`, s'il se voit.
    fn voir(&self, debut: &str) -> &Peint {
        self.peints
            .iter()
            .find(|p| p.texte.starts_with(debut) && p.visible.is_positive())
            .unwrap_or_else(|| panic!("« {debut} » n'est pas à l'écran : {:?}", self.textes()))
    }
    /// Le champ d'une coupure en hauteur : sa valeur suit la lettre de son axe.
    fn coupure(&self, valeur: &str) -> Pos2 {
        let i = self
            .peints
            .windows(2)
            .position(|p| p[0].texte == "y " && p[1].texte == valeur);
        let i = i.unwrap_or_else(|| panic!("aucune coupure à {valeur} : {:?}", self.textes()));
        self.peints[i + 1].visible.center()
    }
    fn bouton(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }
    fn cliquer(&mut self, debut: &str) {
        self.appuyer(self.voir(debut).visible.center());
    }
    fn appuyer(&mut self, pos: Pos2) {
        self.passe(vec![Event::PointerMoved(pos)]);
        self.passe(vec![Self::bouton(pos, true)]);
        self.passe(vec![Self::bouton(pos, false)]);
        let reponse = self.reponse.take();
        self.passe(vec![]);
        self.reponse = reponse.or(self.reponse.take());
    }
    fn touche(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            self.passe(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }
    fn pages(&mut self) -> &mut Pagination {
        self.s.pages.as_mut().expect("les pages sont ouvertes")
    }
    fn lire_jusqu_au_bout(&mut self) {
        for _ in 0..2000 {
            self.passe(vec![]);
            if !self.pages().lecture.en_cours() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("la lecture ne finit pas");
    }
    fn ouvrir_les_pages(&mut self) {
        self.cliquer("Découper et paginer");
        self.passe(vec![]);
        self.passe(vec![]);
        self.pages();
    }
}
fn relever(forme: &egui::Shape, vu: Rect, peints: &mut Vec<Peint>, images: &mut Vec<Rect>) {
    match forme {
        egui::Shape::Vec(v) => v.iter().for_each(|f| relever(f, vu, peints, images)),
        egui::Shape::Text(t) => {
            let cadre = t.visual_bounding_rect();
            peints.push(Peint {
                texte: t.galley.text().to_owned(),
                cadre,
                visible: cadre.intersect(vu),
                lignes: t.galley.rows.len(),
            });
        }
        egui::Shape::Rect(r) if r.brush.is_some() => images.push(r.rect.intersect(vu)),
        egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => {
            images.push(m.calc_bounds().intersect(vu))
        }
        _ => {}
    }
}

/// Une vue de 240 × 160 d'une page large, prise à cet endroit.
fn vue_large(x: u32, y: u32) -> ImageRvba {
    vue_de([240, 160], [x, y])
}
fn vue_de([largeur, hauteur]: [u32; 2], [x, y]: [u32; 2]) -> ImageRvba {
    let mut pixels = vec![];
    for j in y..y + hauteur {
        for i in x..x + largeur {
            let n = (i / 6).wrapping_mul(0x2c1b_3c6d) ^ (j / 5).wrapping_mul(0x297a_2d39);
            let n = (n ^ n >> 13).wrapping_mul(0x9e37_79b1) >> 24;
            let gris = if n % 3 == 0 { 40 } else { 250 };
            pixels.extend([gris, gris, n as u8 / 8, 255]);
        }
    }
    ImageRvba::new(largeur, hauteur, pixels).unwrap()
}

/// Critère 131.5 : un trou n'oblige pas à défaire les vues une à une.
#[test]
fn un_trou_propose_de_finir_sur_la_partie_complete() {
    let mut b = Banc::nouveau(Vec2::new(475., 900.));
    let ctx = b.ctx.clone();
    for (x, y) in [(0, 0), (120, 0), (120, 60)] {
        prendre(&mut b.s, &ctx, &vue_large(x, y));
        assert_eq!(b.s.incident, None, "{x}, {y}");
    }
    b.s.suspendre();
    b.passe(vec![]);
    b.passe(vec![]);
    assert!(b.dit("Zone manquante"));
    // Le plus grand rectangle sans trou : les deux premières vues.
    b.cliquer("Garder la partie complète");
    b.cliquer("Ouvrir dans l’éditeur");
    let prise = b.reponse.take().expect("la prise se termine");
    let origine = prise.unwrap().document.origine;
    assert_eq!((origine.largeur, origine.hauteur), (360, 160));
}

/// Critère 133.1 : la carte d'une page très haute garde une largeur, et ses numéros ne se
/// couvrent pas ; la dernière vue est dans la partie qu'on voit.
#[test]
fn la_carte_d_une_prise_tres_haute_reste_lisible() {
    let page = page(6200);
    let b = Banc::avec(Vec2::new(475., 700.), &page, (0..=6000).step_by(100));
    let sous = b.voir("Carte des prises").cadre.bottom();
    let carte = b
        .images
        .iter()
        .copied()
        .filter(|r| r.is_positive() && r.top() >= sous)
        .reduce(|a, b| a.union(b))
        .expect("la carte est peinte");
    assert!(carte.width() >= 90., "la carte fait {carte:?}");
    let numeros: Vec<&Peint> = b
        .peints
        .iter()
        .filter(|p| p.texte.starts_with("✓ ") && !p.texte.contains("vue"))
        .filter(|p| p.visible.height() > p.cadre.height() * 0.6)
        .collect();
    assert!(numeros.iter().any(|p| p.texte == "✓ 61"), "{numeros:?}");
    assert!(numeros.len() > 3, "{numeros:?}");
    for (i, a) in numeros.iter().enumerate() {
        assert!(a.cadre.width() < carte.width() / 2., "{a:?} sur {carte:?}");
        for b in &numeros[i + 1..] {
            assert!(!a.cadre.intersects(b.cadre), "{a:?} couvre {b:?}");
        }
    }
}

/// Critère 133.3 : pendant qu'une vue se raccorde, la carte et les dimensions restent.
#[test]
fn la_carte_reste_pendant_un_raccord() {
    let page = page(600);
    let mut b = Banc::avec(PANNEAU, &page, [0, 60]);
    assert!(b.dit("Carte des prises") && b.dit("240 × 220 px"));
    // Un raccord qui dure : le fil de calcul tient l'assemblage.
    let (tenu, recu) = mpsc::channel();
    b.s.calcul = Some(recu);
    let _planche = b.s.planche.take();
    b.passe(vec![]);
    assert!(b.dit("Carte des prises"), "{:?}", b.textes());
    assert!(b.dit("240 × 220 px"), "{:?}", b.textes());
    drop(tenu);
}

/// Un dossier vide, à cet essai seul.
fn dossier(nom: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ccraft-pages-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Critère 133.3 et export interrompu : l'aperçu reste pendant l'export, l'avancement compte
/// les pages, et l'arrêt se dit pour ce qu'il est.
#[test]
fn un_export_garde_l_apercu_compte_les_pages_et_dit_son_interruption() {
    let page = page(3000);
    let mut b = Banc::avec(Vec2::new(900., 700.), &page, (0..=2800).step_by(100));
    b.ouvrir_les_pages();
    b.pages().taille = [240, 4];
    b.pages().recalculer();
    b.passe(vec![]);
    let total = b.pages().decoupe.as_ref().unwrap().nombre();
    assert!(total > 700);
    let d = dossier("interrompu");
    let (c, ctx) = (b.c.clone(), b.ctx.clone());
    b.pages().destination(d.clone(), &c, &ctx);
    b.passe(vec![]);
    assert!(b.dit("Images numérotées"), "{:?}", b.textes());
    assert!(
        b.dit(&format!("/ {total} pages écrites")),
        "{:?}",
        b.textes()
    );
    assert!(!b.images.is_empty(), "l'aperçu a disparu");
    b.cliquer("Interrompre");
    for _ in 0..2000 {
        b.passe(vec![]);
        if b.pages().ecriture.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(b.dit("Export interrompu"), "{:?}", b.textes());
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
    std::fs::remove_dir_all(&d).unwrap();
}

/// Un moteur d'essai : il lit « Facture 1043 » dans chaque zone, et compte ses appels.
fn faux_moteur(b: &mut Banc) -> Arc<std::sync::atomic::AtomicUsize> {
    let appels = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let compte = appels.clone();
    b.pages().lecture.moteur = Arc::new(move |_, _| {
        compte.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(vec![LigneLue {
            texte: "Facture 1043".into(),
            cadre: [20., 30., 80., 12.],
            mots: vec![],
        }])
    });
    appels
}

/// Un dossier déjà là et un emplacement protégé ne se confondent plus.
#[test]
#[cfg(unix)]
fn un_dossier_present_et_un_emplacement_protege_ont_chacun_leur_message() {
    use std::os::unix::fs::PermissionsExt;
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), [0, 60]);
    b.ouvrir_les_pages();
    let exporter = |b: &mut Banc, d: &std::path::Path| {
        let (c, ctx) = (b.c.clone(), b.ctx.clone());
        b.pages().destination(d.to_owned(), &c, &ctx);
        while b.pages().ecriture.is_some() {
            b.passe(vec![]);
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let d = dossier("pannes");
    exporter(&mut b, &d);
    assert!(b.dit("Export terminé"), "{:?}", b.textes());
    exporter(&mut b, &d);
    assert!(b.dit("capture-pages » est déjà là"), "{:?}", b.textes());
    std::fs::remove_dir_all(d.join("capture-pages")).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
    // Un administrateur écrit partout : l'essai n'a alors rien à voir.
    if std::fs::create_dir(d.join("sonde")).is_err() {
        exporter(&mut b, &d);
        assert!(b.dit("protégé en écriture"), "{:?}", b.textes());
    }
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::remove_dir_all(&d).unwrap();
}

/// Critère 134.4 : la lecture faite est encore là quand on rouvre les pages, sans repasser par
/// le moteur. Après une reprise, seules les zones touchées se relisent.
#[test]
fn rouvrir_les_pages_ne_relit_que_ce_qui_a_change() {
    use std::sync::atomic::Ordering::SeqCst;
    let page = page(6200);
    let mut b = Banc::avec(Vec2::new(900., 700.), &page, (0..=5000).step_by(100));
    b.ouvrir_les_pages();
    let appels = faux_moteur(&mut b);
    b.cliquer("Lire les zones");
    b.lire_jusqu_au_bout();
    // 5 160 px de haut : trois zones de 2 048 px, qui se recouvrent.
    assert_eq!(appels.load(SeqCst), 3);
    assert!(b.dit("Facture 1043"));

    b.cliquer("Fermer");
    assert!(b.s.pages.is_none());
    b.ouvrir_les_pages();
    assert!(b.dit("Lecture terminée"), "{:?}", b.textes());
    assert!(b.dit("Facture 1043"), "{:?}", b.textes());
    assert_eq!(appels.load(SeqCst), 3);

    // La prise reprend et ajoute 400 px : la dernière zone change, les deux autres non.
    b.cliquer("Fermer");
    b.s.actif = true;
    for y in (5100..=5400).step_by(100) {
        let ctx = b.ctx.clone();
        prendre(&mut b.s, &ctx, &vue(&page, y));
    }
    b.s.suspendre();
    b.passe(vec![]);
    b.ouvrir_les_pages();
    b.lire_jusqu_au_bout();
    assert!(b.dit("Lecture terminée"), "{:?}", b.textes());
    assert_eq!(appels.load(SeqCst), 4);
}

/// Critère 135.1 : ouvertes depuis une prise, les pages tiennent dans la petite fenêtre du
/// panneau : les trois sorties d'une seule ligne, les dimensions, l'aperçu et l'export.
#[test]
fn les_pages_se_lisent_dans_la_fenetre_du_panneau() {
    let page = page(3000);
    for fenetre in [PANNEAU, PANNEAU_BAS] {
        let mut b = Banc::avec(fenetre, &page, (0..=2800).step_by(100));
        b.ouvrir_les_pages();
        for nom in [
            "PNG entier",
            "Images numérotées",
            "PDF paginé",
            "240 × 2960 px",
        ] {
            let p = b.voir(nom);
            assert_eq!(p.lignes, 1, "{fenetre:?} : {p:?}");
            assert!(
                p.visible.width() > p.cadre.width() * 0.98,
                "{fenetre:?} : {p:?}"
            );
        }
        assert!(b.voir("Exporter dans").visible.is_positive());
        let apercu = b.images.iter().copied().fold(Rect::NOTHING, Rect::union);
        assert!(apercu.height() >= 120., "{fenetre:?} : aperçu {apercu:?}");
    }
}

/// Critère 135.4 : un « PNG entier » refusé dit la limite, et ce qui reste possible.
#[test]
fn un_png_entier_refuse_dit_la_limite_et_les_autres_sorties() {
    let mut b = Banc::nouveau(Vec2::new(900., 700.));
    let petite = ccraft_coeur::encoder_png(&page(40)).unwrap();
    let (doc, _) = Document::nouveau("essai.png", &petite).unwrap();
    let image = ImageRvba::new(8000, 4100, vec![200; 8000 * 4100 * 4]).unwrap();
    let c = b.c.clone();
    b.s.pages = Some(Pagination::de(
        pages::Source::Rendu {
            image,
            doc: Box::new(doc),
        },
        &c,
        false,
    ));
    b.passe(vec![]);
    b.passe(vec![]);
    let limite = b
        .peints
        .iter()
        .find(|p| p.texte.contains("32 Mpx"))
        .unwrap_or_else(|| panic!("la limite ne se lit nulle part : {:?}", b.textes()));
    assert!(limite.texte.contains("Images numérotées") && limite.texte.contains("PDF"));
}

/// Critère 133.2 : la limite de l'image se dit avant d'être atteinte, puis nomme la vraie cause
/// et la sortie possible. La mémoire a la sienne.
#[test]
fn les_limites_se_disent_avant_d_etre_atteintes() {
    let mut b = Banc::avec(Vec2::new(475., 900.), &page(600), [0, 60]);
    // Ce qu'on a et ce qui reste : toujours à l'écran.
    assert!(b.dit("Image 0,1 / 32 Mpx · Mémoire"), "{:?}", b.textes());
    assert!(!b.dit("Bientôt") && !b.dit("bientôt") && !b.dit("Plus de"));
    let relever = |b: &mut Banc, taille, octets| {
        let c = b.s.carte.as_mut().unwrap();
        (c.taille, c.octets) = (taille, octets);
        b.passe(vec![]);
    };
    relever(&mut b, [2000, 12_900], BUDGET * 9 / 10);
    assert!(b.dit("Bientôt 32 Mpx") && b.dit("découpe en pages"));
    assert!(!b.dit("bientôt pleine"));
    assert_eq!(b.s.refus(), None);
    relever(&mut b, [2000, 16_001], BUDGET * 9 / 10);
    assert!(b.dit("Plus de 32 Mpx") && b.dit("Découpe en pages"));
    assert_eq!(b.s.refus(), Some(tr().defilement.image_pleine));
    // Des vues éparses : c'est la mémoire qui se remplit la première.
    relever(&mut b, [2000, 8000], BUDGET * 9 / 10);
    assert!(b.dit("bientôt pleine") && !b.dit("Bientôt 32 Mpx"));
}

/// Les mêmes phrases, avec de vraies prises de 8 Mpx, jusqu'à celle qui n'entre plus.
#[test]
#[ignore = "plus d'une minute sans optimisation"]
fn les_limites_se_disent_sur_de_vraies_prises() {
    let mut b = Banc::nouveau(Vec2::new(475., 900.));
    let prendre_a = |b: &mut Banc, y: u32| {
        let ctx = b.ctx.clone();
        b.s.actif = true;
        prendre(&mut b.s, &ctx, &vue_de([4096, 2000], [0, y]));
        b.s.suspendre();
        b.passe(vec![]);
        b.passe(vec![]);
    };
    prendre_a(&mut b, 0);
    // Ce qu'on a et ce qui reste : toujours à l'écran.
    assert!(b.dit("Image 8,2 / 32 Mpx"), "{:?}", b.textes());
    assert!(!b.dit("Bientôt 32 Mpx") && !b.dit("Plus de 32 Mpx"));
    for y in [1500, 3000, 4500] {
        prendre_a(&mut b, y);
    }
    assert!(b.dit("Image 26,6 / 32 Mpx"), "{:?}", b.textes());
    assert!(b.dit("Bientôt 32 Mpx") && b.dit("découpe en pages"));
    assert_eq!(b.s.refus(), None);
    // 32,4 Mpx : trop pour l'éditeur, et la mémoire n'y est pour rien.
    prendre_a(&mut b, 5900);
    assert!(b.dit("Plus de 32 Mpx"), "{:?}", b.textes());
    assert!(b.dit("Découpe en pages"));
    assert!(!b.dit("mémoire"), "{:?}", b.textes());
    assert_eq!(b.s.refus(), Some(tr().defilement.image_pleine));
    // La vue suivante n'entre plus : cette fois, c'est la mémoire.
    prendre_a(&mut b, 7400);
    assert_eq!(b.s.incident, Some(Incident::Budget));
    assert!(b.dit("La mémoire des vues est pleine") && b.dit("Garder la partie vérifiée"));
}

/// Le panneau et ses pages ont un fond : la fenêtre, elle, est transparente sous Linux.
#[test]
fn le_panneau_et_ses_pages_ont_un_fond_opaque() {
    let mut b = Banc::avec(PANNEAU, &page(600), [0, 60]);
    let fond = |b: &Banc| {
        b.formes.iter().any(|f| {
            matches!(&f.shape, egui::Shape::Rect(r)
                if r.fill.is_opaque() && r.rect.contains_rect(
                    Rect::from_min_size(Pos2::ZERO, b.fenetre).shrink(1.)))
        })
    };
    assert!(fond(&b), "rien n'est peint derrière le panneau");
    b.ouvrir_les_pages();
    assert!(fond(&b), "rien n'est peint derrière les pages");
}

/// Une position de coupure s'écrit au clavier, et vaut à la validation.
#[test]
fn une_coupure_se_tape_au_clavier() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), (0..=440).step_by(80));
    b.ouvrir_les_pages();
    b.pages().taille = [240, 200];
    b.pages().recalculer();
    b.passe(vec![]);
    assert_eq!(
        b.pages().decoupe.as_ref().unwrap().coupures(false),
        [200, 400]
    );
    b.appuyer(b.coupure("200"));
    b.passe(vec![Event::Text("1".into())]);
    b.passe(vec![Event::Text("4".into())]);
    b.passe(vec![Event::Text("4".into())]);
    b.touche(egui::Key::Enter);
    assert_eq!(
        b.pages().decoupe.as_ref().unwrap().coupures(false),
        [144, 400]
    );
}

/// Le glissement d'une coupure dure tant que le bouton est tenu, que l'avertissement
/// paraisse ou non en chemin.
#[test]
fn le_glissement_d_une_coupure_survit_a_l_avertissement() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), (0..=440).step_by(80));
    b.ouvrir_les_pages();
    b.pages().taille = [240, 200];
    b.pages().recalculer();
    b.passe(vec![]);
    let depart = b.coupure("200");
    b.passe(vec![Event::PointerMoved(depart)]);
    b.passe(vec![Banc::bouton(depart, true)]);
    let mut avertis = std::collections::BTreeSet::new();
    let mut avant = 200;
    for pas in 1..=24 {
        b.passe(vec![Event::PointerMoved(
            depart + Vec2::new(pas as f32 * 2., 0.),
        )]);
        b.passe(vec![]);
        avertis.insert(b.dit("traverse du contenu"));
        let y = b.pages().decoupe.as_ref().unwrap().coupures(false)[0];
        assert!(
            pas < 4 || y > avant || pas % 3 != 0,
            "arrêté à {y} px, au pas {pas}"
        );
        if pas % 3 == 0 {
            avant = y;
        }
    }
    assert_eq!(avertis.len(), 2, "l'avertissement n'a pas changé en chemin");
    b.passe(vec![Banc::bouton(depart + Vec2::new(48., 0.), false)]);
}

/// Déplacer une coupure ne grise jamais « Exporter… », fût-ce une passe : elle pouvait être la
/// dernière peinte avant le prochain mouvement de souris.
#[test]
fn deplacer_une_coupure_ne_grise_pas_l_export() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), (0..=440).step_by(80));
    b.ouvrir_les_pages();
    b.pages().taille = [240, 200];
    b.pages().recalculer();
    b.passe(vec![]);
    let depart = b.coupure("200");
    b.passe(vec![Event::PointerMoved(depart)]);
    b.passe(vec![Banc::bouton(depart, true)]);
    let fin = depart + Vec2::new(12., 0.);
    b.passe(vec![Event::PointerMoved(fin)]);
    b.passe(vec![Banc::bouton(fin, false)]);
    assert_ne!(b.pages().decoupe.as_ref().unwrap().coupures(false)[0], 200);
    // egui juge un clic sur la passe d'avant : le bouton y était actif, ou ne l'était pas.
    let exporter = b.voir("Exporter dans").visible.center();
    b.passe(vec![
        Event::PointerMoved(exporter),
        Banc::bouton(exporter, true),
    ]);
    b.passe(vec![Banc::bouton(exporter, false)]);
    assert!(b.pages().dialogue.is_some(), "« Exporter… » était grisé");
}

/// Changer de sortie entre images et PDF garde les coupures déplacées.
#[test]
fn passer_des_images_au_pdf_garde_les_coupures() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), (0..=440).step_by(80));
    b.ouvrir_les_pages();
    b.pages().taille = [240, 200];
    b.pages().recalculer();
    assert!(b.pages().decoupe.as_mut().unwrap().deplacer(false, 0, 183));
    for sortie in ["PDF paginé", "PNG entier", "Images numérotées"] {
        b.cliquer(sortie);
    }
    assert_eq!(
        b.pages().decoupe.as_ref().unwrap().coupures(false),
        [183, 400]
    );
}

/// Après un saut, une seule reprise suffit : les vues intermédiaires s'ajoutent, et la vue mise
/// de côté se raccorde quand elle touche enfin l'assemblage.
#[test]
fn apres_un_saut_les_vues_intermediaires_ne_suspendent_plus() {
    let ctx = egui::Context::default();
    let page = page(900);
    let mut s = session();
    prendre(&mut s, &ctx, &vue(&page, 0));
    prendre(&mut s, &ctx, &vue(&page, 600));
    assert!(!s.actif, "le saut se dit d'abord");
    assert_eq!(s.incident, Some(Incident::AucunRepere));
    s.actif = true;
    // Le retour passe par des vues qui ne touchent encore rien.
    for y in [400, 200, 80, 160, 240, 320, 400, 480] {
        prendre(&mut s, &ctx, &vue(&page, y));
        assert!(s.actif, "suspendu à {y} px : {}", s.message);
    }
    assert!(s.attente.is_none() && s.incident.is_none());
    let tout = s.planche.as_ref().unwrap().rendu(true).unwrap();
    let voulu = RectPx {
        x: 0,
        y: 0,
        largeur: 240,
        hauteur: 760,
    };
    assert_eq!(tout, ccraft_coeur::decouper(&page, Some(voulu)).unwrap());
}

/// Une vue restée de côté se dit tant qu'elle attend : « Rien ne manque » le ferait oublier.
#[test]
fn une_vue_restee_de_cote_se_dit_tant_qu_elle_attend() {
    let page = page(900);
    let mut b = Banc::avec(Vec2::new(475., 900.), &page, [0]);
    let ctx = b.ctx.clone();
    for y in [600, 400, 80, 80, 160, 240, 320, 400, 480] {
        b.s.actif = true;
        prendre(&mut b.s, &ctx, &vue(&page, y));
        b.s.suspendre();
        b.passe(vec![]);
        b.passe(vec![]);
        // La dernière touche la vue mise de côté, qui se raccorde alors d'elle-même.
        let attend = y != 480;
        assert_eq!(
            b.dit("Une vue attend de côté"),
            attend,
            "à {y} px : {:?}",
            b.textes()
        );
        assert_eq!(b.dit("Rien ne manque"), !attend, "à {y} px");
    }
}

/// Un contenu qui a changé : le panneau nomme les deux gestes qui en sortent, et le premier
/// est là, même quand une seule vue est prise.
#[test]
fn un_contenu_change_dit_comment_en_sortir() {
    let page = page(600);
    let mut b = Banc::avec(Vec2::new(475., 900.), &page, [0]);
    let mut pixels = vue(&page, 60).octets().to_vec();
    pixels[(46 * 240 + 100) * 4..][..120].fill(90);
    let changee = ImageRvba::new(240, 160, pixels).unwrap();
    b.s.actif = true;
    let ctx = b.ctx.clone();
    prendre(&mut b.s, &ctx, &changee);
    assert_eq!(b.s.incident, Some(Incident::Modifie));
    b.passe(vec![]);
    b.passe(vec![]);
    assert!(
        b.s.message.contains("« Annuler la dernière prise »")
            && b.s.message.contains("« Reprendre »"),
        "{}",
        b.s.message
    );
    b.cliquer("Annuler la dernière prise");
    assert!(b.s.incident.is_none() && b.s.attente.is_none());
}

/// Une recherche sans résultat le dit.
#[test]
fn une_recherche_vaine_le_dit() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), [0, 60]);
    b.ouvrir_les_pages();
    faux_moteur(&mut b);
    b.cliquer("Lire les zones");
    b.lire_jusqu_au_bout();
    assert!(b.dit("Facture 1043") && !b.dit("Rien trouvé"));
    b.pages().lecture.requete = "1099".into();
    b.passe(vec![]);
    assert!(!b.dit("Facture 1043"));
    assert!(b.dit("Rien trouvé pour « 1099 »"), "{:?}", b.textes());
}

/// Une prise confidentielle ne s'exporte pas en pages : le message ne renvoie pas à l'éditeur
/// d'où elle peut venir.
#[test]
fn une_prise_confidentielle_dit_pourquoi_l_export_est_ferme() {
    let mut b = Banc::avec(Vec2::new(900., 700.), &page(600), [0, 60]);
    b.s.prive = true;
    b.ouvrir_les_pages();
    assert!(b.dit("confidentielle"), "{:?}", b.textes());
    assert!(
        !b.dit("Ouvre la capture dans l’éditeur"),
        "{:?}",
        b.textes()
    );
}

/// 129.4 : une vue est en cours plus de la moitié du temps, et un clic tombé là se perdait. Il
/// arrête la prise, attend la fin de la vue, puis ouvre l'éditeur.
#[test]
fn ouvrir_pendant_une_vue_ou_un_raccord_s_ouvre_ensuite() {
    let page = page(600);
    let ouvrir = tr().defilement.terminer;
    let en_prise = || {
        let mut b = Banc::avec(PANNEAU, &page, [0, 60]);
        b.s.actif = true;
        b.s.prochain = Instant::now() + Duration::from_secs(600);
        b
    };
    let ouvert = |b: &mut Banc| {
        for _ in 0..200 {
            if let Some(r) = b.reponse.take() {
                return r.is_some();
            }
            std::thread::sleep(Duration::from_millis(5));
            b.passe(vec![]);
        }
        false
    };

    let mut b = en_prise();
    let (tx, rx) = mpsc::channel();
    b.s.capture = Some(rx);
    b.passe(vec![]);
    b.cliquer(ouvrir);
    assert!(b.reponse.is_none(), "la vue n'est pas arrivée");
    tx.send(Ok(vue(&page, 120))).unwrap();
    assert!(ouvert(&mut b), "le clic pendant une vue est perdu");

    let mut b = en_prise();
    let ctx = b.ctx.clone();
    b.s.joindre(&ctx, Arc::new(vue(&page, 120)), false);
    b.passe(vec![]);
    b.cliquer(ouvrir);
    assert!(ouvert(&mut b), "le clic pendant un raccord est perdu");
}

/// 129.4 : la même promesse pour la reprise, juste après une pause.
#[test]
fn reprendre_pendant_une_vue_reprend_ensuite() {
    let mut b = Banc::avec(PANNEAU, &page(600), [0, 60]);
    let (tx, rx) = mpsc::channel();
    b.s.capture = Some(rx);
    b.passe(vec![]);
    b.cliquer(tr().defilement.reprendre);
    tx.send(Err(String::new())).unwrap();
    b.passe(vec![]);
    b.passe(vec![]);
    assert!(b.s.actif, "la reprise demandée est perdue");
}

/// 129.4 : le message demandait de choisir de nouveau la fenêtre, et rien ne le permettait.
/// **Reprendre** la retrouve où elle est, si c'est encore elle.
#[test]
fn reprendre_suit_la_fenetre_deplacee_et_elle_seule() {
    let ici = |f: fn(&mut Cible)| {
        let mut s = session();
        s.zone = [10., 20., 100., 80.];
        let mut c = s.cible.clone();
        f(&mut c);
        (s.retrouver(&[c.clone()]), s.cible == c, s.zone)
    };
    let deplacee = ici(|c| c.cadre = [300., -40., 240., 160.]);
    assert_eq!(deplacee, (true, true, [310., -20., 100., 80.]));
    let intacte = [10., 20., 100., 80.];
    let agrandie = ici(|c| c.cadre = [300., -40., 250., 160.]);
    assert_eq!(agrandie, (false, false, intacte));
    let autre = ici(|c| c.titre = "autre".into());
    assert_eq!(autre, (false, false, intacte));
}

/// Critère W1 : la croix du panneau, l'accueil, « Quitter » jetaient l'assemblage sans un mot.
#[test]
fn fermer_retient_les_vues_assemblees() {
    let t = &tr().defilement;
    let p = page(600);
    for vers in [Sortie::Repos, Sortie::Accueil, Sortie::Quitter] {
        // L'inverse : aucune vue, aucune question.
        let mut b = Banc::nouveau(PANNEAU);
        b.passe(vec![]);
        assert!(!b.s.retenir(vers), "rien n'est assemblé");
        assert!(!b.dit(t.a_perdre));
        // Une vue suffit : la prise se suspend, et la question se pose.
        let mut b = Banc::avec(PANNEAU, &p, [0, 60]);
        b.s.actif = true;
        assert!(b.s.retenir(vers), "l'assemblage part sans un mot");
        assert!(!b.s.actif, "la prise se suspend");
        b.passe(vec![]);
        b.passe(vec![]);
        assert!(b.dit(t.a_perdre), "{:?}", b.textes());
        // Une autre demande ne répond pas à sa place, la même si.
        let autre = [Sortie::Repos, Sortie::Quitter][usize::from(vers == Sortie::Repos)];
        assert!(b.s.retenir(autre) && b.s.retenir(vers));
        assert!(!b.s.retenir(vers), "la redemande abandonne");
        // Continuer referme la question ; la demande suivante la repose.
        b.cliquer(tr().direct.rester);
        assert!(b.reponse.is_none() && b.s.vers().is_none());
        assert!(!b.dit(t.a_perdre) && b.s.carte.is_some());
        assert!(b.s.retenir(vers), "perdu après « Continuer »");
        // Une vue de moins : ce n'est plus la même question.
        b.passe(vec![]);
        b.cliquer(t.annuler);
        assert!(
            b.s.retenir(vers),
            "la question se repose après un changement"
        );
        // Abandonner ferme, et dit ce qu'on demandait.
        b.passe(vec![]);
        b.passe(vec![]);
        b.cliquer(tr().synthese.abandon);
        assert!(matches!(b.reponse, Some(None)));
        assert_eq!(b.s.vers(), Some(vers));
    }
}

/// Un échec d'« Ouvrir dans l'éditeur » passait à l'accueil, et l'assemblage avec.
#[test]
fn un_echec_a_l_ouverture_garde_la_prise() {
    let mut b = Banc::avec(PANNEAU, &page(600), [0, 60]);
    let planche = b.s.planche.take();
    b.cliquer(tr().defilement.terminer);
    b.passe(vec![]);
    assert!(b.reponse.is_none(), "la prise se ferme");
    assert!(b.dit(tr().defilement.manque), "{:?}", b.textes());
    b.s.planche = planche;
    b.cliquer(tr().defilement.terminer);
    assert!(matches!(b.reponse, Some(Some(_))), "elle s'ouvre ensuite");
}

/// Les pages couvrent le panneau : la question se voit par-dessus.
#[test]
fn la_question_se_voit_au_dessus_des_pages() {
    let mut b = Banc::avec(Vec2::new(1000., 900.), &page(600), [0, 60]);
    b.ouvrir_les_pages();
    assert!(b.s.retenir(Sortie::Repos), "les pages partent sans un mot");
    b.passe(vec![]);
    b.passe(vec![]);
    assert!(b.dit(tr().defilement.a_perdre), "{:?}", b.textes());
}

/// Un message de l'accueil fermait la prise pour se montrer : il se lit dans le panneau.
#[test]
fn un_message_de_l_accueil_se_lit_dans_le_panneau() {
    let mut b = Banc::nouveau(PANNEAU);
    assert!(!b.s.relayer("Presse-papiers vide.".into()), "rien à perdre");
    let mut b = Banc::avec(PANNEAU, &page(600), [0, 60]);
    assert!(
        b.s.relayer("Presse-papiers vide.".into()),
        "l'accueil prend la place"
    );
    b.passe(vec![]);
    assert!(b.dit("Presse-papiers vide."));
    assert!(
        !b.dit(tr().defilement.a_perdre),
        "un message ne demande rien"
    );
}
