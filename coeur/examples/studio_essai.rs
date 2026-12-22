use ccraft_coeur::studio::*;
use std::sync::Arc;
fn main() {
    let mut p = Projet::default();
    let s = &mut p.actuel;
    let mut images = Images::new();
    s.langues.push("en".into());
    s.nom = "relance".into();
    s.charte.titre = 56;
    s.charte.marge = 64;
    s.charte.fond = Fond::Texture;
    s.charte.bord = 7;
    let mut capture = Bloc::nouveau(4, Nature::Capture);
    capture.decor = Decor::Navigateur;
    capture.adresse = "exemple.test".into();
    let mut titre = Bloc::nouveau(5, Nature::Titre);
    for (id, langue, texte) in [(2, "fr", "Réessayer"), (3, "en", "Then send it again")] {
        let nom = format!("studio-{langue}.png");
        let source = Source::png(&std::fs::read(format!("essai/{nom}")).unwrap()).unwrap();
        s.ressources.push(Ressource {
            id,
            chemin: nom.into(),
            usage: Usage::Capture,
            empreinte: source.empreinte.clone(),
            langue: Some(langue.into()),
        });
        images.insert(id, Arc::new(source));
        capture.associer(Contenu {
            ressource: Some(id),
            langue: langue.into(),
            confirme: true,
            ..Default::default()
        });
        titre.associer(Contenu {
            texte: texte.into(),
            langue: langue.into(),
            confirme: true,
            ..Default::default()
        });
    }
    s.pages[0].blocs = vec![capture, titre];
    let k = s.cles().pop().unwrap();
    let corr = s.corriger(&k, 5);
    corr.cadre = Some(ccraft_coeur::RectPx {
        x: 64,
        y: 64,
        largeur: 418,
        hauteur: 204,
    });
    corr.corps = Some(42);
    for k in s.cles() {
        s.approuver(&k, &images, false)
            .unwrap_or_else(|e| panic!("{k:?} {e:?}"))
    }
    std::fs::write(
        "essai/studio.json",
        serde_json::to_string_pretty(&p).unwrap(),
    )
    .unwrap();
}
