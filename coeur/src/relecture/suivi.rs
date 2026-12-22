use super::Zone;
use crate::{ImageRvba, LigneLue, Point, actualisation};

/// Le texte et la texture sont deux indices séparés, même si leurs cibles
/// divergent. Une absence de résultat exige un geste explicite.
pub fn propositions(
    zone: Zone,
    avant: &ImageRvba,
    apres: &ImageRvba,
    anciens: &[LigneLue],
    nouveaux: &[LigneLue],
) -> Vec<Zone> {
    let [x, y, w, h] = zone;
    let p = Point::new(x as f32 + (w / 2) as f32, y as f32 + (h / 2) as f32);
    let ratio = apres.largeur() as f32 / avant.largeur() as f32;
    let k = if (apres.hauteur() as f32 / avant.hauteur() as f32 - ratio).abs() < 0.02 {
        ratio
    } else {
        1.
    };
    let largeur = ((w as f32 * k).round() as u32).max(1);
    let hauteur = ((h as f32 * k).round() as u32).max(1);
    let mut resultats = vec![];
    let texte = actualisation::par_texte(p, anciens, nouveaux, k)
        .map(|(_, r)| r)
        .unwrap_or_default();
    for a in texte
        .into_iter()
        .filter(|a| !a.renomme)
        .chain(actualisation::par_voisinage(p, avant, apres, k))
    {
        let x = (a.point.x - (largeur / 2) as f32).round();
        let y = (a.point.y - (hauteur / 2) as f32).round();
        if x < 0.
            || y < 0.
            || x + largeur as f32 > apres.largeur() as f32
            || y + hauteur as f32 > apres.hauteur() as f32
        {
            continue;
        }
        let z = [x as u32, y as u32, largeur, hauteur];
        if !resultats.contains(&z) {
            resultats.push(z)
        }
    }
    // Deux motifs voisins sur un même bouton ne sont pas deux cibles.
    // Les occurrences distinctes restent proposées, même à texte égal.
    let mut distincts: Vec<Zone> = Vec::new();
    for z in resultats {
        if !distincts
            .iter()
            .any(|a| a[0].abs_diff(z[0]) <= largeur / 3 && a[1].abs_diff(z[1]) <= hauteur / 3)
        {
            distincts.push(z)
        }
    }
    distincts
}
