#![cfg(test)]
use super::*;
use crate::composants::banc::Fenetre;
use std::fs;

struct Dossier(std::path::PathBuf);
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn essai(nom: &str) -> (Dossier, Partage, Presentation) {
    let dir = std::env::temp_dir().join(format!("cc-direct-{}-{nom}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let c = Partage::depuis(Ok(dir.join("configuration.json")));
    let mut p = Presentation::nouvelle(&c);
    p.simuler().unwrap();
    (Dossier(dir), c, p)
}
fn fond(teinte: u8) -> Image {
    Arc::new(ImageRvba::new(240, 150, [teinte, 50, 80, 255].repeat(240 * 150)).unwrap())
}
fn tracer(s: &mut Scene, stylet: &mut Stylet, mode: Mode) {
    stylet.choisir(mode);
    stylet.texte = "E42".into();
    stylet.points = vec![Point::new(10., 10.), Point::new(105., 73.)];
    stylet.terminer(s, 100, false).unwrap();
}
#[test]
fn sept_outils_reeditables_et_rendu_identique_a_l_editeur() {
    let mut stylet = Stylet::default();
    let mut s = Scene::nouvelle(fond(18));
    for mode in [
        Mode::Crayon,
        Mode::Surligneur,
        Mode::Fleche,
        Mode::Rectangle,
        Mode::Ellipse,
        Mode::Texte,
        Mode::Numero,
    ] {
        tracer(&mut s, &mut stylet, mode);
        assert!(stylet.mode == Mode::Main);
        let (p, _) = s.prise().unwrap();
        let image = p.origine().unwrap().aplatir(&p.document).unwrap();
        assert_eq!(stylet.composer(&s, 101).unwrap().octets(), image.octets());
    }
    assert_eq!(s.dessins.len(), 7);
    stylet.verrou = true;
    tracer(&mut s, &mut stylet, Mode::Numero);
    assert!(matches!(
        s.dessins.last().unwrap().objet,
        Annotation::Etape { numero: 2, .. }
    ));
    assert!(stylet.mode == Mode::Numero);
    stylet.choisir(Mode::Deplacer);
    stylet.points = vec![Point::new(105., 73.), Point::new(116., 73.)];
    stylet.terminer(&mut s, 200, false).unwrap();
    assert!(
        matches!(s.dessins.last().unwrap().objet,Annotation::Etape{centre,..} if centre.x==116.)
    );
    s.dessins.clear();
    assert_eq!(stylet.composer(&s, 210).unwrap().octets(), s.base.octets());
}
#[test]
fn expiration_au_bon_instant_et_copie_independante() {
    let mut stylet = Stylet::default();
    for duree in [0, 2000, 5000, 10000] {
        let mut s = Scene::nouvelle(fond(0));
        stylet.duree = duree;
        tracer(&mut s, &mut stylet, Mode::Fleche);
        let mut copie = s.garder();
        assert!(!s.expirer(99 + duree));
        assert_eq!(s.expirer(100 + duree), duree != 0);
        assert!(!copie.expirer(60000));
        assert_eq!(copie.dessins.len(), 1);
    }
}
#[test]
fn laser_trainee_et_impulsion_finissent_sans_modifier_la_base() {
    let s = Scene::nouvelle(fond(9));
    let mut stylet = Stylet::default();
    stylet.choisir(Mode::Laser);
    stylet.pointer(0, Some(Point::new(100., 50.)), true);
    let halo = stylet.composer(&s, 0).unwrap();
    stylet.halo = false;
    assert_ne!(halo.octets(), stylet.composer(&s, 0).unwrap().octets());
    stylet.pointer(10, None, false);
    stylet.animer(350);
    assert_ne!(s.base.octets(), stylet.composer(&s, 350).unwrap().octets());
    stylet.animer(480);
    assert_eq!(s.base.octets(), stylet.composer(&s, 480).unwrap().octets());
    assert!(s.dessins.is_empty());
}
#[test]
fn un_secret_different_donne_les_memes_pixels_apres_loupe_zoom_et_projecteur() {
    let mut stylet = Stylet::default();
    stylet.points = vec![Point::new(239.4, 149.5), Point::new(0.1, 0.2)];
    let z = stylet.masque().unwrap();
    let scene = |n| Scene::nouvelle(Arc::new(proteger(&fond(n), &[z], None).unwrap()));
    for mode in [Mode::Loupe, Mode::Zoom, Mode::Projecteur] {
        stylet.choisir(mode);
        stylet.pointer(100, Some(Point::new(50., 50.)), false);
        let a = stylet.composer(&scene(44), 100).unwrap();
        let b = stylet.composer(&scene(200), 100).unwrap();
        assert_eq!(a.octets(), b.octets());
        assert_eq!(taille(&a), [240, 150]);
        stylet.choisir(Mode::Main);
        assert_eq!(
            stylet.composer(&scene(44), 110).unwrap().octets(),
            scene(44).base.octets()
        );
    }
}
#[test]
fn la_confirmation_est_requise_et_la_perte_invalide_les_travaux_en_vol() {
    let (d, c, mut p) = essai("perte");
    p.montrer(&c);
    assert!(!p.direct);
    p.verifie = true;
    p.occultation().unwrap();
    assert!(!p.verifie);
    p.verifie = true;
    p.montrer(&c);
    assert!(p.direct && p.prive.is_none());
    let (tx, reception) = mpsc::channel();
    p.controle = Some(Controle {
        reception,
        depuis: Instant::now(),
    });
    p.enregistrement.debut = Some(0);
    let refus = p.entrer(fond(3)).unwrap_err();
    p.perdre(refus);
    assert!(tx.send(Ok((fond(20), fond(21)))).is_err());
    assert!(p.public.is_none() && p.source.is_none() && p.montree.is_none());
    assert!(!p.direct && !p.verifie && p.enregistrement.debut.is_none());
    assert_eq!(fs::read_dir(d.0.clone()).unwrap().count(), 0);
}
#[test]
fn gel_reprise_tableau_independant_et_retour_au_gel() {
    let (_d, c, mut p) = essai("gel");
    p.verifie = true;
    p.montrer(&c);
    p.stylet.duree = 2000;
    tracer(p.source.as_mut().unwrap(), &mut p.stylet, Mode::Fleche);
    p.figer();
    let avant = p.scene().unwrap().base.clone();
    p.echec = false;
    p.actualiser_exemple();
    p.avancer(5000).unwrap();
    assert_eq!(p.scene().unwrap().dessins.len(), 1);
    p.tableau(Some(Fond::Blanc)).unwrap();
    tracer(p.tableau.as_mut().unwrap(), &mut p.stylet, Mode::Ellipse);
    for f in [Fond::Noir, Fond::Grille, Fond::Blanc] {
        p.tableau(Some(f)).unwrap();
        assert!(matches!(
            p.scene().unwrap().dessins[0].objet,
            Annotation::Ellipse { .. }
        ));
        assert_ne!(p.scene().unwrap().base.octets(), avant.octets());
    }
    p.tableau(None).unwrap();
    assert!(p.gel);
    assert_eq!(p.scene().unwrap().base.octets(), avant.octets());
    p.figer();
    assert_ne!(p.scene().unwrap().base.octets(), avant.octets());
}
#[test]
fn brouillon_prive_legende_objets_et_pixels_irrecuperables() {
    let (d, c, mut p) = essai("guide");
    p.garder().unwrap();
    tracer(&mut p.etapes[0], &mut p.stylet, Mode::Numero);
    p.etapes[0].legende = tr().direct.relancer.into();
    assert!(p.source.as_ref().unwrap().dessins.is_empty());
    p.guide(&c).unwrap();
    fn trouver(d: &Path, nom: &str) -> Option<std::path::PathBuf> {
        fs::read_dir(d).unwrap().flatten().find_map(|e| {
            if e.path().is_dir() {
                trouver(&e.path(), nom)
            } else {
                (e.file_name() == nom).then(|| e.path())
            }
        })
    }
    let dir = d.0.join("guides");
    let chemin = trouver(&dir, "capture.json").unwrap();
    let ouvert = crate::fichiers::ouvrir(&chemin).unwrap();
    assert!(matches!(
        ouvert.document.annotations[0],
        Annotation::Etape { numero: 1, .. }
    ));
    assert_eq!(ouvert.origine.image().octets(), p.etapes[0].base.octets());
    assert_ne!(ouvert.origine.image().octets(), p.prive.unwrap().octets());
    let json = fs::read_to_string(trouver(&dir, ccraft_coeur::guide::MANIFESTE).unwrap()).unwrap();
    assert!(json.contains(tr().direct.relancer));
}
#[test]
fn confidentiel_et_changement_de_profil_refusent_toutes_les_sorties() {
    let (_d, c, mut p) = essai("profil");
    p.garder().unwrap();
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    p.verifie = true;
    p.montrer(&c);
    assert!(!p.direct);
    assert!(Presentation::verifier(&c, fond(4)).is_err());
    assert!(p.guide(&c).is_err());
    profils.actif = 0;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(!p.autorise(&c));
}
#[test]
fn rien_avant_enregistrer_et_transfert_horodate_des_vues_annotees() {
    let (_d, c, mut p) = essai("film");
    let e = &mut p.enregistrement;
    let s = p.source.as_mut().unwrap();
    e.ajouter(80, s.base.clone()).unwrap();
    assert_eq!(e.film.nombre(), 0);
    e.debut = Some(100);
    e.ajouter(100, s.base.clone()).unwrap();
    tracer(s, &mut p.stylet, Mode::Fleche);
    let annotee = p.stylet.composer(s, 400).unwrap();
    e.ajouter(400, annotee.clone()).unwrap();
    e.ajouter(600, s.base.clone()).unwrap();
    e.arreter(700);
    e.ajouter(900, annotee.clone()).unwrap();
    let a = e.ouvrir(&c).unwrap();
    assert!(a.onglet == Onglet::Demo);
    assert_eq!(a.fin_demo, Some(600));
    assert_eq!(a.film.vues().len(), 3);
    assert_eq!(a.film.vues()[1].debut(), 300);
    assert_eq!(a.film.vues()[1].image.octets(), annotee.octets());
    assert_eq!(a.sequence, [Some(0), Some(1), Some(2)]);
    assert_eq!(e.film.nombre(), 0);
}

#[test]
fn retour_a_la_fenetre_attend_une_nouvelle_prise_meme_si_les_pixels_sont_identiques() {
    let (_d, c, mut p) = essai("retour");
    p.exemple = None;
    p.cible = Some(Cible {
        id: "1".into(),
        pid: 1,
        application: String::new(),
        titre: String::new(),
        cadre: [0., 0., 800., 278.],
    });
    let source = p.prive.clone().unwrap();
    p.verifie = true;
    p.montrer(&c);
    assert!(p.attendre_source);
    p.entrer(source.clone()).unwrap();
    assert!(!p.attendre_source);
    p.figer();
    p.figer();
    assert!(p.attendre_source);
    p.a_recalculer = false;
    p.entrer(source).unwrap();
    assert!(p.a_recalculer && !p.attendre_source);
    p.tableau(Some(Fond::Noir)).unwrap();
    assert!(!p.attendre_source);
    p.tableau(None).unwrap();
    assert!(p.attendre_source);
}
#[test]
fn la_limite_du_film_ne_depasse_jamais_trente_secondes() {
    let mut e = Enregistrement {
        debut: Some(1000),
        ..Default::default()
    };
    let image = fond(66);
    for t in (1000..41000).step_by(100) {
        e.ajouter(t, image.clone()).unwrap();
    }
    assert!(e.debut.is_none());
    assert_eq!(e.fin, DUREE);
    assert_eq!(e.film.duree(), DUREE);
    assert_eq!(e.film.vues().len(), 1);
    assert_eq!(e.film.retirees(), 0);
}
/// Un choix actif s'écrit sur l'accent : en couleur d'accent, il ne se lirait pas.
#[test]
fn les_choix_actifs_se_lisent() {
    let (_d, c, mut p) = essai("contraste");
    let t = &tr().direct;
    let lisible = crate::apparence::jetons().sur_accent;
    let mut f = Fenetre::nouvelle();
    p.choisir(Mode::Ellipse);
    f.passe(vec![], |ui| p.afficher(ui, &c));
    assert_eq!(f.texte(t.permanent).couleur, lisible);
    p.garder().unwrap();
    p.revue = Some(0);
    f.passe(vec![], |ui| p.afficher(ui, &c));
    assert_eq!(f.texte("1").couleur, lisible);
}

/// Critères 228.2 et 237.2 : la croix de la palette effaçait la présentation et ses étapes.
#[test]
fn la_croix_de_la_palette_ne_ferme_que_la_palette() {
    let (_d, c, mut p) = essai("croix");
    p.garder().unwrap();
    p.palette = true;
    let mut f = Fenetre::nouvelle();
    f.reposer(|ui| p.afficher(ui, &c));
    // La croix suit « Rattacher », le dernier peint : la palette passe au-dessus.
    let voisin = f.textes.iter().rfind(|t| t.texte == tr().direct.ancrer);
    let croix = voisin.unwrap().place.right_center() + egui::vec2(28., 0.);
    f.cliquer_a(croix, |ui| {
        assert!(
            matches!(p.afficher(ui, &c), Suite::Attendre),
            "la session se ferme"
        );
    });
    assert!(!p.palette, "la croix a été manquée");
    assert_eq!(p.etapes.len(), 1);
}

/// Fermer retient une fois les étapes qu'aucun brouillon ne porte, et une démo pas encore
/// ouverte ; la diffusion s'arrête à chaque demande.
#[test]
fn fermer_retient_une_fois_ce_que_rien_ne_garde() {
    let (_d, c, mut p) = essai("retenue");
    assert!(!p.retenir(), "rien à perdre");
    p.garder().unwrap();
    let diffuser = |p: &mut Presentation| {
        p.revue = None;
        p.apercu();
        p.verifie = true;
        p.montrer(&c);
        assert!(p.direct);
    };
    diffuser(&mut p);
    assert!(p.retenir(), "une étape se perdrait");
    assert!(!p.direct, "le public voit encore la source");
    diffuser(&mut p);
    assert!(!p.retenir(), "la redemande abandonne");
    assert!(!p.direct);
    // Écrites, elles ne retiennent plus ; corrigées ou suivies d'une autre, elles recommencent.
    p.guide(&c).unwrap();
    assert!(!p.retenir());
    p.etapes[0].legende = "Relance l’envoi".into();
    assert!(p.retenir());
    p.guide(&c).unwrap();
    tracer(&mut p.etapes[0], &mut p.stylet, Mode::Fleche);
    assert!(p.retenir());
    p.guide(&c).unwrap();
    p.enregistrement.debut = Some(0);
    let image = p.source.as_ref().unwrap().base.clone();
    p.enregistrement.ajouter(100, image).unwrap();
    assert!(p.retenir(), "la démo se perdrait");
    assert!(p.enregistrement.debut.is_none());
}

#[test]
fn fermer_et_effacer_se_confirme_s_il_y_a_de_quoi_perdre() {
    let (_d, c, mut p) = essai("effacer");
    let t = &tr().direct;
    let mut f = Fenetre::nouvelle();
    p.garder().unwrap();
    p.verifie = true;
    p.montrer(&c);
    p.fenetre_public = false;
    let mut fini = false;
    let mut passe = |ui: &mut egui::Ui, p: &mut Presentation| {
        fini |= matches!(p.afficher(ui, &c), Suite::Fermer);
        fini
    };
    // La première image montrée change l'en-tête, et la place du bouton.
    for _ in 0..3 {
        f.passe(vec![], |ui| passe(ui, &mut p));
    }
    f.cliquer(t.quitter, |ui| passe(ui, &mut p));
    assert!(!p.direct, "le public attend, quelle que soit la réponse");
    assert!(f.affiche(&(t.a_perdre)(1, false)));
    f.cliquer(t.rester, |ui| passe(ui, &mut p));
    assert!(!f.affiche(&(t.a_perdre)(1, false)) && p.etapes.len() == 1);
    f.cliquer(t.quitter, |ui| passe(ui, &mut p));
    f.passe(vec![], |ui| {
        assert!(!passe(ui, &mut p), "sans réponse, rien ne se ferme")
    });
    f.cliquer_le(1, t.quitter, |ui| passe(ui, &mut p));
    assert!(fini);
}

/// 228.2 : Hyprland range une fenêtre qu'il ne reconnaît pas au nom de l'application : celle du
/// public prenait la moitié de l'écran, et la source se redimensionnait.
#[test]
fn la_fenetre_du_public_se_reconnait() {
    let f = interface::fenetre_du_public();
    assert_eq!(f.title.as_deref(), Some(tr().direct.public));
    assert_eq!(f.app_id.as_deref(), Some(crate::plateforme::APPLICATION));
}

fn fenetre_a(titre: &str, x: f64) -> Cible {
    Cible {
        id: "4".into(),
        pid: 41,
        application: "suivi".into(),
        titre: titre.into(),
        cadre: [x, 0., 640., 400.],
    }
}

/// 237.2 : la source déplacée se choisissait de nouveau dans l'ancienne liste, à son ancienne
/// place : le même refus revenait tant qu'on n'avait pas cliqué sur « Actualiser ».
#[test]
fn choisir_une_fenetre_deplacee_la_prend_ou_elle_est() {
    let c = Partage::depuis(Err(String::new()));
    let mut p = Presentation::nouvelle(&c);
    p.fenetres = vec![fenetre_a("Colis", 0.)];
    let ici = vec![fenetre_a("Colis", 700.)];
    p.prendre_pour_source(&fenetre_a("Colis", 0.), ici.clone());
    assert_eq!(p.cible, Some(ici[0].clone()));
    assert_eq!(p.fenetres, ici);
}

/// 237.2 : la fenêtre n'est plus la même : la liste montre ce qui est ouvert maintenant, et le
/// message y renvoie.
#[test]
fn choisir_une_fenetre_partie_montre_celles_qui_restent() {
    let c = Partage::depuis(Err(String::new()));
    let mut p = Presentation::nouvelle(&c);
    let ici = vec![fenetre_a("Boutique", 0.)];
    p.prendre_pour_source(&fenetre_a("Colis", 0.), ici.clone());
    assert_eq!((&p.cible, p.prise.is_none()), (&None, true));
    assert_eq!(p.fenetres, ici);
    assert_eq!(p.message, tr().instant.perdu);
}
