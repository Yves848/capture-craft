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
fn couleurs(i: &ImageRvba, r: RectPx) -> Option<([u8; 4], Couleur)> {
    let fond = i.pixel(r.x, r.y);
    let mut encre = fond;
    let (mut n, mut vide) = (0, 0);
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
        }
    }
    if vide * 2 < n || ecart(fond, encre) < 180 {
        return None;
    }
    Some((fond, Couleur::opaque(encre[0], encre[1], encre[2])))
}

/// La force des traits : leur épaisseur et la part d'encre des lignes, rapportées au corps
/// du texte. Une proportion du contraste mesuré, pas une valeur : ni un texte gris, ni la
/// marge de la zone, ni un soulignement ne la changent. Avec elle, la hauteur écrite.
fn force(i: &ImageRvba, r: RectPx, fond: [u8; 4]) -> Option<(f32, f32)> {
    let (w, h) = (r.largeur as usize, r.hauteur as usize);
    let mut encre: Vec<f32> = (0..w * h)
        .map(|k| {
            f32::from(ecart(
                fond,
                i.pixel(r.x + (k % w) as u32, r.y + (k / w) as u32),
            ))
        })
        .collect();
    let max = encre.iter().copied().fold(1., f32::max);
    encre.iter_mut().for_each(|c| *c /= max);
    let en = |x: usize, y: usize| if x < w && y < h { encre[y * w + x] } else { 0. };
    // Deux fois la surface sur le contour : l'épaisseur, même lissée au bord.
    let (mut surface, mut contour) = (0., 0.);
    for y in 0..h {
        for x in 0..w {
            let c = en(x, y);
            surface += c;
            contour += (en(x + 1, y) - c).hypot(en(x, y + 1) - c);
        }
    }
    let ecrite = |y: &usize| (0..w).any(|x| en(x, *y) > 0.5);
    let haut = (0..h).find(ecrite)?;
    let bas = (0..h).rfind(ecrite)?;
    // Les blancs entre les mots ne disent rien de la graisse.
    let mut colonnes: Vec<usize> = vec![];
    for x in (0..w).filter(|&x| (0..h).any(|y| en(x, y) > 0.25)) {
        let avant = colonnes.last().map_or(x, |d| d + 1);
        if (x - avant) * 4 <= bas - haut {
            colonnes.extend(avant..x);
        }
        colonnes.push(x);
    }
    let mut lignes: Vec<f32> = (haut..=bas)
        .map(|y| colonnes.iter().map(|&x| en(x, y)).sum::<f32>() / colonnes.len() as f32)
        .collect();
    lignes.sort_by(f32::total_cmp);
    let dense = lignes[lignes.len() * 3 / 4] * 0.5;
    let corps = lignes.iter().filter(|&&l| l > dense).count();
    let trait_moyen = 2. * surface / contour;
    let force = (trait_moyen / corps as f32 * lignes[lignes.len() / 2]).sqrt();
    (corps > 0 && contour > 0.).then_some((force, (bas - haut + 1) as f32))
}

/// Où passe le partage entre les deux graisses. Le gras de la police embarquée est un peu plus
/// fort que celui des interfaces. Mesuré sur 6 700 textes de 12 à 48 pixels, onze polices de
/// système, nets ou agrandis : 3 % des normaux et 2 % des gras se trompent de côté.
const PARTAGE: f32 = 0.4;

/// La graisse de la police embarquée la plus proche du texte lu. Elle se juge sur ce même
/// texte, dessiné dans les deux graisses : « LILI » et « moore » n'ont pas la même encre.
fn graisse(i: &ImageRvba, r: RectPx, fond: [u8; 4], lu: &str) -> Graisse {
    let dessiner = |taille: f32, g| {
        let b = texte(0., 0., lu, taille, BLANC, g).boite()?;
        let place = RectPx {
            x: 0,
            y: 0,
            largeur: (b.largeur.ceil() as u32).checked_add(4)?,
            hauteur: (b.hauteur.ceil() as u32).checked_add(4)?,
        };
        let pixels = FOND.repeat(place.largeur as usize * place.hauteur as usize);
        let vide = ImageRvba::new(place.largeur, place.hauteur, pixels).ok()?;
        let a = texte(2. - b.x, 2. - b.y, lu, taille, BLANC, g);
        force(&annoter_direct(&vide, &[a]).ok()?, place, FOND)
    };
    // À la hauteur écrite du texte lu : à 13 pixels, un pixel de plus change déjà la mesure.
    let estimer = || {
        if lu.trim().is_empty() || lu.chars().count() > 128 || lu.chars().any(char::is_control) {
            return None;
        }
        let (f, hauteur) = force(i, r, fond)?;
        let modele = |g| {
            let taille = 48. * hauteur / dessiner(48., g)?.1;
            Some(dessiner(taille.clamp(6., 200.), g)?.0)
        };
        Some((f, modele(Graisse::Normale)?, modele(Graisse::Grasse)?))
    };
    match estimer() {
        Some((f, normale, grasse)) if f > normale * (grasse / normale).powf(PARTAGE) => {
            Graisse::Grasse
        }
        _ => Graisse::Normale,
    }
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

/// Une zone à couvrir. Sans libellé, elle reste opaque.
pub struct Remplacement<'a> {
    pub rect: RectPx,
    /// Ce qui a été lu dans la zone : la graisse se juge dessus.
    pub lu: &'a str,
    pub libelle: String,
    /// Un rôle s'écrit sur une pastille : il n'imite pas le texte couvert.
    pub role: bool,
}
/// Une seule base aplatie, sans document ni canal caché. Si la chaîne ne tient
/// pas ou si le fond est complexe, la protection opaque est conservée.
pub fn composer(i: &ImageRvba, zones: &[Remplacement], marque: &str) -> Result<ImageRvba, Refus> {
    let rects: Vec<_> = zones.iter().map(|z| z.rect).collect();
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
    for z in zones {
        if z.libelle.is_empty() {
            continue;
        }
        let r = z.rect;
        let styl = if z.role {
            Some((FOND, BLANC, Graisse::Grasse))
        } else {
            couleurs(i, r).map(|(fond, c)| (fond, c, graisse(i, r, fond, z.lu)))
        };
        let Some((fond, c, g)) = styl else { continue };
        if let Some(a) = ajuster(r, &z.libelle, c, g) {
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
