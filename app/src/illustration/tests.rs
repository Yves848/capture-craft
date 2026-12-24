use super::*;
use ccraft_coeur::{Annotation, ImageRvba};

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
    assert_eq!(a.message, Some(tr().illustration.sans_forme));
}
