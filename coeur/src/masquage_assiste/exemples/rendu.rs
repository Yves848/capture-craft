use crate::{
    Alignement, Annotation, Couleur, Graisse, ImageRvba, Point, RectPx,
    instant::{Refus, annoter_direct, proteger},
};

pub fn texte(
    x: f32,
    y: f32,
    s: &str,
    taille: f32,
    couleur: Couleur,
    graisse: Graisse,
) -> Annotation {
    Annotation::Texte {
        position: Point::new(x, y),
        texte: s.into(),
        taille,
        couleur,
        graisse,
        contour: None,
        fond: None,
        pointe: None,
        alignement: Alignement::Gauche,
        forme: None,
        queue: None,
        bord: None,
        ombre: false,
        rotation: 0.,
    }
}
const FOND: [u8; 4] = [21, 26, 42, 255];
const BLANC: Couleur = Couleur::opaque(255, 255, 255);
fn ecart(a: [u8; 4], b: [u8; 4]) -> u16 {
    (0..3).map(|k| u16::from(a[k].abs_diff(b[k]))).sum()
}

/// Un fond uni et une couleur d'encre, jamais une texture prélevée sur la source.
/// Le contraste et la densité de traits choisissent la graisse de la police embarquée.
fn style(i: &ImageRvba, r: RectPx) -> Option<([u8; 4], Couleur, Graisse)> {
    let fond = i.pixel(r.x, r.y);
    let mut encre = fond;
    let (mut n, mut traits, mut vide) = (0, 0, 0);
    for y in (r.y..r.y + r.hauteur).step_by((r.hauteur / 80).max(1) as usize) {
        for x in (r.x..r.x + r.largeur).step_by((r.largeur / 400).max(1) as usize) {
            let p = i.pixel(x, y);
            if p[3] != 255 {
                return None;
            }
            let d = ecart(fond, p);
            if d > ecart(fond, encre) {
                encre = p
            }
            n += 1;
            if d < 30 {
                vide += 1
            }
            if d > 240 {
                traits += 1
            }
        }
    }
    if vide * 2 < n || ecart(fond, encre) < 180 {
        return None;
    }
    let g = if traits * 9 > n {
        Graisse::Grasse
    } else {
        Graisse::Normale
    };
    Some((fond, Couleur::opaque(encre[0], encre[1], encre[2]), g))
}
fn ajuster(r: RectPx, s: &str, c: Couleur, g: Graisse) -> Option<Annotation> {
    if s.trim().is_empty() || s.chars().count() > 128 || s.chars().any(char::is_control) {
        return None;
    }
    let mut t = (r.hauteur as f32 * 0.8).min(96.);
    for _ in 0..4 {
        if t < 8. {
            return None;
        }
        let b = texte(0., 0., s, t, c, g).boite()?;
        let k = ((r.largeur as f32 - 2.) / b.largeur).min((r.hauteur as f32 - 1.) / b.hauteur);
        if k >= 1. {
            return Some(texte(
                r.x as f32 + 1. - b.x,
                r.y as f32 + (r.hauteur as f32 - b.hauteur) * 0.5 - b.y,
                s,
                t,
                c,
                g,
            ));
        }
        t *= k * 0.98;
    }
    None
}

/// Une seule base aplatie, sans document ni canal caché. Si la chaîne ne tient
/// pas ou si le fond est complexe, la protection opaque est conservée.
pub fn composer(
    i: &ImageRvba,
    zones: &[(RectPx, String, bool)],
    marque: &str,
) -> Result<ImageRvba, Refus> {
    let rects: Vec<_> = zones.iter().map(|z| z.0).collect();
    let base = proteger(i, &rects, None)?;
    let w = i.largeur().max(220);
    let h = i.hauteur();
    let mut pixels = FOND.repeat(w as usize * (h as usize + 32));
    for (y, l) in base
        .octets()
        .chunks_exact(i.largeur() as usize * 4)
        .enumerate()
    {
        let a = y * w as usize * 4;
        pixels[a..a + l.len()].copy_from_slice(l);
    }
    let mut annotations = vec![];
    for (r, s, role) in zones {
        if s.is_empty() {
            continue;
        }
        let styl = if *role {
            Some((FOND, BLANC, Graisse::Grasse))
        } else {
            style(i, *r)
        };
        let Some((fond, c, g)) = styl else { continue };
        if let Some(a) = ajuster(*r, s, c, g) {
            for y in r.y..r.y + r.hauteur {
                let b = (y as usize * w as usize + r.x as usize) * 4;
                for p in pixels[b..b + r.largeur as usize * 4].as_chunks_mut::<4>().0 {
                    *p = fond;
                }
            }
            annotations.push(a);
        }
    }
    annotations.push(texte(
        12.,
        h as f32 + 5.,
        marque,
        16.,
        BLANC,
        Graisse::Grasse,
    ));
    let image = ImageRvba::new(w, h + 32, pixels)
        .map_err(|_| Refus::Taille)?
        .avec_densite(i.densite());
    let rendu = annoter_direct(&image, &annotations).map_err(|_| Refus::Zone)?;
    // Une copie réimportée peut déjà porter ce bandeau. N'enlever le doublon
    // que si les deux bandes sont strictement identiques, pixel pour pixel.
    let ligne = w as usize * 4;
    let fin = h as usize * ligne;
    let pixels = rendu.octets();
    if h >= 32 && pixels[fin - 32 * ligne..fin] == pixels[fin..] {
        return ImageRvba::new(w, h, pixels[..fin].to_vec())
            .map(|im| im.avec_densite(i.densite()))
            .map_err(|_| Refus::Taille);
    }
    Ok(rendu)
}
