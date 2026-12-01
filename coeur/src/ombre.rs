//! L'ombre des annotations (issue #64, ADR 0046) : une ombre douce et noire, tirée de ce que
//! l'annotation dessine, estompée et tombée vers le bas à proportion de son trait ou de sa
//! taille. Elle se pose juste sous l'annotation, à sa place dans la liste : ce qui est dessiné
//! avant elle s'assombrit, ce qui vient après la recouvre.
//!
//! L'ombre d'une bulle — un texte qui a un fond — est celle de la version 5, sous le fond et
//! sa queue (module `rendu`, `phylactere`) ; celle-ci sert à tout le reste. Ses proportions
//! sont figées par la version 7 du format : les changer changerait l'image de documents déjà
//! écrits.

use tiny_skia::Pixmap;

use crate::{Annotation, Point, Rect, cadre, loupe};

/// L'opacité de l'ombre, sur 255, là où ce qui la porte est opaque et large. Plus forte que
/// celle d'une bulle (0x40) : l'estompe dilue l'ombre d'un trait fin, qu'on ne verrait plus.
const OPACITE: u8 = 0x70;

/// L'estompe la plus courte et la plus longue, en pixels : en deçà, l'ombre n'est qu'un
/// liseré sale ; au-delà, elle ne se rattache plus à ce qui la porte.
const FLOU_MIN: f32 = 2.0;
const FLOU_MAX: f32 = 40.0;

/// L'ombre d'une annotation qui en porte une, hors bulle : son estompe et sa chute, en
/// pixels. `None` sans ombre, ou sous le fond d'une bulle, qui a la sienne.
pub(crate) fn geometrie(annotation: &Annotation) -> Option<(u32, u32)> {
    if !annotation.ombre() {
        return None;
    }
    // La mesure de ce qui porte l'ombre : l'épaisseur d'un trait, une part de la taille de
    // ce qui est plein.
    let petit_cote = |r: &Rect| r.largeur.abs().min(r.hauteur.abs());
    let mesure = match annotation {
        Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. } => trace.epaisseur,
        Annotation::Rectangle { zone, trace, .. } | Annotation::Ellipse { zone, trace, .. } => {
            trace.map_or(petit_cote(zone) * 0.06, |t| t.epaisseur)
        }
        Annotation::Texte { fond: Some(_), .. } => return None,
        // Des lettres : une estompe courte, qui les laisse lisibles.
        Annotation::Texte { taille, .. } => taille * 0.12,
        // Une pastille pleine, petite : l'ombre d'une bulle.
        Annotation::Etape { taille, .. } => taille * 0.25,
        Annotation::Tampon { zone, .. } => petit_cote(zone) * 0.06,
        Annotation::Surligneur { .. }
        | Annotation::Masque { .. }
        | Annotation::Projecteur { .. }
        | Annotation::Loupe { .. } => return None,
    };
    // L'estompe vaut la mesure ; la chute, sa moitié : l'ombre se détache vers le bas.
    let flou = mesure.clamp(FLOU_MIN, FLOU_MAX);
    let flou = if flou.is_finite() {
        flou.round()
    } else {
        FLOU_MIN
    };
    let flou = flou as u32;
    Some((flou, flou.div_ceil(2)))
}

/// Pose l'ombre de `annotation` sur la toile : `dessiner` la dessine, sans son ombre, sur un
/// calque à la mesure de `boite` — sa boîte, que l'ombre déborde de son estompe et de sa
/// chute —, dont la couverture, estompée et décalée de la chute, assombrit la toile.
pub(crate) fn poser(
    toile: &mut Pixmap,
    annotation: &Annotation,
    boite: Rect,
    (flou, chute): (u32, u32),
    dessiner: impl FnOnce(&mut Pixmap, &Annotation) -> Result<(), String>,
) -> Result<(), String> {
    let (largeur, hauteur) = (toile.width() as f32, toile.height() as f32);
    // Le calque : la boîte et ce que l'estompe y ajoute, réduit à ce qui peut encore toucher
    // la toile — ce qui la déborde de plus que l'estompe et la chute n'y projette rien.
    let marge = (flou + chute) as f32 + 1.0;
    let x0 = (boite.x - marge).floor().max(-marge);
    let y0 = (boite.y - marge).floor().max(-marge);
    let x1 = (boite.x + boite.largeur + marge)
        .ceil()
        .min(largeur + marge);
    let y1 = (boite.y + boite.hauteur + marge)
        .ceil()
        .min(hauteur + marge);
    if !(x0.is_finite() && y0.is_finite() && x1 > x0 && y1 > y0) {
        return Ok(());
    }
    let (l, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let Some(mut calque) = Pixmap::new(l, h) else {
        return Ok(());
    };
    let mut seule = translatee(annotation, -x0, -y0);
    seule.ombrer(false);
    dessiner(&mut calque, &seule)?;
    let couverture: Vec<u8> = calque.pixels().iter().map(|p| p.alpha()).collect();
    let couverture = cadre::flouter(couverture, l, h, flou);
    let (lt, ht) = (toile.width() as i64, toile.height() as i64);
    let (dx, dy) = (x0 as i64, y0 as i64 + i64::from(chute));
    let donnees = toile.data_mut();
    let noir = [0, 0, 0, OPACITE];
    for (i, k) in couverture.into_iter().enumerate() {
        if k == 0 {
            continue;
        }
        let (x, y) = (dx + (i as u32 % l) as i64, dy + (i as u32 / l) as i64);
        if (0..lt).contains(&x) && (0..ht).contains(&y) {
            let p = ((y * lt + x) * 4) as usize;
            loupe::poser_sur(&mut donnees[p..p + 4], noir, k);
        }
    }
    Ok(())
}

/// L'annotation déplacée de (`dx`, `dy`) pixels, entiers : elle se dessine alors sur le
/// calque comme elle se dessinerait sur la toile, au pixel près.
fn translatee(annotation: &Annotation, dx: f32, dy: f32) -> Annotation {
    let decale = |p: &mut Point| *p = Point::new(p.x + dx, p.y + dy);
    let mut a = annotation.clone();
    match &mut a {
        Annotation::Ligne { de, vers, .. } => {
            decale(de);
            decale(vers);
        }
        Annotation::Fleche {
            de, vers, milieu, ..
        } => {
            decale(de);
            decale(vers);
            if let Some(m) = milieu {
                decale(m);
            }
        }
        Annotation::Rectangle { zone, .. }
        | Annotation::Ellipse { zone, .. }
        | Annotation::Projecteur { zone, .. }
        | Annotation::Tampon { zone, .. } => {
            zone.x += dx;
            zone.y += dy;
        }
        Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => {
            points.iter_mut().for_each(decale);
        }
        Annotation::Texte {
            position, pointe, ..
        } => {
            decale(position);
            if let Some(p) = pointe {
                decale(p);
            }
        }
        Annotation::Etape { centre, .. } => decale(centre),
        // Ni l'un ni l'autre ne porte d'ombre : ils ne passent jamais ici.
        Annotation::Masque { .. } | Annotation::Loupe { .. } => {}
    }
    a
}
