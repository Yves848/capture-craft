use super::*;
use crate::LigneLue;
use serde_json::json;
fn image(v: u8) -> ImageRvba {
    ImageRvba::new(100, 50, [v, 7, 9, 255].repeat(5000)).unwrap()
}
fn dossier() -> Dossier {
    let mut d = Dossier::nouveau("revue-20".into(), "Relecture".into());
    d.ajouter(&image(33), "Accès".into(), "".into()).unwrap();
    d
}
fn message(id: &str) -> Message {
    Message {
        id: id.into(),
        parent: None,
        vue: 0,
        zone: Some([10, 12, 25, 11]),
        auteur: "Léa".into(),
        texte: "Garder la lecture".into(),
        nature: Nature::Blocage,
    }
}
fn retour(d: &Dossier, messages: Vec<Message>) -> Vec<u8> {
    serde_json::to_vec(&Retour {
        format: "capture-craft/retour".into(),
        version: 1,
        revision: d.revision(),
        messages,
    })
    .unwrap()
}
fn commente() -> Dossier {
    let mut d = dossier();
    d.importer(&retour(&d, vec![message("message-1")])).unwrap();
    d
}
#[test]
fn import_atomique_meme_si_la_derniere_zone_est_hors_image() {
    let mut d = dossier();
    for z in [
        [100, 2, 1, 1],
        [0, 0, 0, 1],
        [1, 1, u32::MAX, 1],
        [91, 0, 10, 50],
        [2, 50, 1, 1],
    ] {
        let mut fin = message("message-2");
        fin.zone = Some(z);
        assert_eq!(
            d.importer(&retour(&d, vec![message("message-1"), fin])),
            Err(Refus::Cible)
        );
        assert!(d.fils.is_empty())
    }
}
#[test]
fn aucun_champ_de_decision_ou_de_fichier_dans_le_retour() {
    let mut d = dossier();
    let mut r: serde_json::Value =
        serde_json::from_slice(&retour(&d, vec![message("message-1")])).unwrap();
    r["messages"][0]["accord"] = json!(true);
    assert_eq!(
        d.importer(&serde_json::to_vec(&r).unwrap()),
        Err(Refus::Format)
    );
    assert_eq!(d.importer(&vec![0; MAX_RETOUR + 1]), Err(Refus::Limite));
}
#[test]
fn identifiant_different_meme_sur_la_meme_vue() {
    let mut d = commente();
    let r = retour(&d, vec![message("message-1")]);
    d.id = "autre-session".into();
    assert_eq!(d.importer(&r), Err(Refus::Revision));
    d.id = "revue-20".into();
    d.vues[0].legende = "Une correction".into();
    assert_eq!(d.importer(&r), Err(Refus::Revision));
}
#[test]
fn reimport_doublons_et_contradictions() {
    let mut d = commente();
    let mut b = message("message-2");
    b.auteur = "Max".into();
    b.texte = "Autoriser la modification".into();
    let r = retour(&d, vec![message("message-1"), b.clone()]);
    assert_eq!(d.importer(&r), Ok(1));
    assert_eq!(d.importer(&r), Ok(0));
    let avant = d.octets().unwrap();
    b.texte = "Remplacer l’avis".into();
    assert_eq!(
        d.importer(&retour(&d, vec![message("message-3"), b])),
        Err(Refus::Collision)
    );
    assert_eq!(avant, d.octets().unwrap());
}
#[test]
fn une_reponse_rouvre_sans_effacer_le_refus() {
    let mut d = commente();
    assert_eq!(
        d.decider(0, Choix::Refuser, None, "  ".into()),
        Err(Refus::Decision)
    );
    d.decider(0, Choix::Refuser, None, "Conforme".into())
        .unwrap();
    assert!(!d.fils[0].ouvert());
    d.repondre(0, "message-2".into(), "Max".into(), "Pourquoi ?".into())
        .unwrap();
    assert!(d.fils[0].ouvert());
    assert_eq!(d.fils[0].historique.len(), 2);
    let copie = Dossier::lire(&d.octets().unwrap()).unwrap();
    assert_eq!(copie.visa(), d.visa());
}
#[test]
fn aucune_validation_automatique_et_changement_de_version() {
    let mut d = commente();
    let r = retour(&d, vec![message("message-1")]);
    assert_eq!(
        d.decider(0, Choix::Valider, None, "".into()),
        Err(Refus::Cible)
    );
    d.remplacer(0, &image(40)).unwrap();
    assert_eq!(d.importer(&r), Err(Refus::Revision));
    assert_eq!(
        d.decider(0, Choix::Valider, None, "".into()),
        Err(Refus::Cible)
    );
    d.decider(0, Choix::Rattacher, Some([12, 40, 1, 1]), "".into())
        .unwrap();
    assert!(d.fils[0].ouvert());
    d.decider(0, Choix::Valider, None, "Relu".into()).unwrap();
    assert!(!d.fils[0].ouvert());
    d.remplacer(0, &image(41)).unwrap();
    assert_eq!(d.fils[0].dernier(), Some(Choix::Revoir));
    assert!(!d.fils[0].pret(&d.vues[0]));
    assert!(Dossier::lire(&d.octets().unwrap()).is_ok());
}
#[test]
fn vue_entiere_sans_rattachement() {
    let mut d = dossier();
    let mut m = message("message-1");
    m.zone = None;
    d.importer(&retour(&d, vec![m])).unwrap();
    d.remplacer(0, &image(11)).unwrap();
    d.decider(0, Choix::Valider, None, "".into()).unwrap();
    assert!(!d.fils[0].ouvert())
}
#[test]
fn page_autonome_exclut_historique_et_texte_prive() {
    let mut d = commente();
    let ancien = d.vues[0].actuelle().png.clone();
    d.titre = "</script><img src=x>".into();
    d.decider(0, Choix::Reporter, None, "MotifPrivé".into())
        .unwrap();
    d.remplacer(0, &image(59)).unwrap();
    let visa = d.visa().unwrap();
    let html = d.lecteur(&visa, true, false).unwrap();
    assert!(!html.contains("</script><img"));
    assert!(!html.contains("Garder la lecture"));
    assert!(!html.contains(&ancien));
    assert!(!html.contains("MotifPrivé"));
    d.decider(0, Choix::Rattacher, Some([2, 4, 8, 7]), "".into())
        .unwrap();
    d.decider(0, Choix::Preciser, None, "Cette zone ?".into())
        .unwrap();
    assert_eq!(d.lecteur(&visa, true, false), Err(Refus::Accord));
    let cle = d.visa().unwrap();
    assert!(
        !d.lecteur(&cle, false, false)
            .unwrap()
            .contains("Garder la lecture")
    );
    let page = d.lecteur(&cle, true, true).unwrap();
    assert!(page.contains("Cette zone ?"));
    assert!(page.contains("Garder la lecture"));
    assert!(!page.contains("MotifPrivé"));
}
#[test]
fn rapport_ne_republie_pas_les_anciennes_images() {
    let mut d = commente();
    d.fils[0].initial.texte = "![image](local)\n<script>".into();
    let visa = d.visa().unwrap();
    d.remplacer(0, &image(50)).unwrap();
    assert_eq!(d.rapport(&visa, false), Err(Refus::Accord));
    let f = d.rapport(&d.visa().unwrap(), false).unwrap();
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].0, "vue-001.png");
    assert_eq!(decoder_png(&f[0].1).unwrap().image, image(50));
    let md = String::from_utf8_lossy(&f[1].1);
    assert!(!md.contains("![image]"));
    assert!(!md.contains(" <script>"));
    assert!(md.contains("À revoir"));
}
/// Collé dans une issue, un avis ne prévient personne. L'adresse d'un tiers reste lisible.
#[test]
fn un_avis_dans_le_compte_rendu_ne_notifie_aucun_compte() {
    let mut d = commente();
    d.fils[0].initial.auteur = "@marie".into();
    d.fils[0].initial.texte = "@all (@root) voir é@equipe, jean@exemple.be".into();
    let f = d.rapport(&d.visa().unwrap(), false).unwrap();
    let md = String::from_utf8(f[1].1.clone()).unwrap();
    // Ce que la forge cherche, une fois le Markdown lu : une arobase, sans lettre devant.
    let mut lu = String::new();
    for ev in pulldown_cmark::Parser::new(&md) {
        if let pulldown_cmark::Event::Text(t) = ev {
            lu.push_str(&t)
        }
    }
    let mention = regex::Regex::new(r"(?:^|[^A-Za-z0-9_])@[A-Za-z0-9_]").unwrap();
    assert_eq!(mention.find(&lu), None);
    let sans = lu.replace('\u{200b}', "");
    assert!(sans.contains("@all (@root) voir é@equipe, jean@exemple.be"));
    assert!(lu.contains("jean@exemple.be"));
}
#[test]
fn transparence_et_taille_declares_sont_controles() {
    let i = ImageRvba::new(1, 1, vec![10, 25, 35, 0]).unwrap();
    let mut im = Image::nouvelle(&i).unwrap();
    assert_eq!(im.pixels().unwrap().pixel(0, 0), [255; 4]);
    im.largeur = 120;
    assert_eq!(im.pixels(), Err(Refus::Format));
}
#[test]
fn propositions_de_texte_distinctes_et_ambiguite() {
    let mot = |x| LigneLue {
        texte: "Alex".into(),
        cadre: [x, 10., 22., 10.],
        mots: vec![],
    };
    let z = [10, 10, 22, 10];
    let a = image(7);
    assert!(propositions(z, &a, &a, &[], &[]).is_empty());
    assert_eq!(
        propositions(z, &a, &a, &[mot(10.)], &[mot(20.), mot(60.)]),
        vec![[20, 10, 22, 10], [60, 10, 22, 10]]
    );
}
#[test]
fn suivi_visuel_du_bouton_deplace_sans_ocr() {
    let image = |b: &[u8]| decoder_png(b).unwrap().image;
    let avant = image(include_bytes!("../../../essai/recette/livraison.png"));
    let apres = image(include_bytes!("../../../essai/recette/correction.png"));
    let choix = propositions([220, 262, 151, 53], &avant, &apres, &[], &[]);
    assert!(choix.contains(&[220, 250, 151, 53]), "{choix:?}");
}
