//! Une image affichée en plusieurs textures, bord à bord.
//!
//! Une carte graphique borne le côté d'une texture : 8 192 pixels souvent, 2 048 parfois. Une
//! page défilante est plus haute que cela, et reste une image ordinaire : elle se découpe en
//! dalles. Tant qu'une image tient dans une texture, rien ne change pour elle.
//!
//! La mémoire de la carte a sa borne aussi : au-delà de [`PIXELS_AFFICHES`], l'image
//! s'affiche réduite, et l'éditeur le dit. Elle s'annote et s'enregistre toujours entière.

use ccraft_coeur::ImageRvba;
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

/// Ce qu'on affiche pixel pour pixel : 8 192 × 8 192, soit 256 Mio de textures.
const PIXELS_AFFICHES: usize = 8192 * 8192;

/// Une image découpée pour l'écran, avant ses textures. Se prépare hors du fil de l'interface.
pub struct Decoupee {
    /// Un pixel affiché en vaut `pas` × `pas` de l'image.
    pub pas: usize,
    /// La taille de l'image, avant toute réduction.
    pub taille: [usize; 2],
    /// La place de chaque dalle, en fractions de l'image, et ses pixels.
    dalles: Vec<(Rect, egui::ColorImage)>,
}

impl Decoupee {
    /// `cote_max` : le plus grand côté d'une texture sur cet écran.
    pub fn de(image: &ImageRvba, cote_max: usize) -> Self {
        Self::bornee(image, cote_max, PIXELS_AFFICHES)
    }

    fn bornee(image: &ImageRvba, cote_max: usize, pixels_max: usize) -> Self {
        let taille = [image.largeur() as usize, image.hauteur() as usize];
        let mut pas = 1;
        while taille[0].div_ceil(pas) * taille[1].div_ceil(pas) > pixels_max.max(1) {
            pas += 1;
        }
        let reduite;
        let (octets, [l, h]) = if pas == 1 {
            (image.octets(), taille)
        } else {
            reduite = reduire(image, pas);
            (&reduite[..], taille.map(|n| n.div_ceil(pas)))
        };
        let cote = cote_max.max(1);
        let mut dalles = vec![];
        for y in (0..h).step_by(cote) {
            for x in (0..l).step_by(cote) {
                let (largeur, hauteur) = (cote.min(l - x), cote.min(h - y));
                let bord = |i: usize, axe: usize| (i * pas).min(taille[axe]) as f32;
                // La même division pour deux dalles voisines : leur bord commun est le même
                // au bit près, et l'écran n'y laisse ni jour ni recouvrement.
                let coin =
                    |x, y| Pos2::new(bord(x, 0) / taille[0] as f32, bord(y, 1) / taille[1] as f32);
                let place = Rect::from_min_max(coin(x, y), coin(x + largeur, y + hauteur));
                let pixels = if largeur == l {
                    let debut = y * l * 4;
                    egui::ColorImage::from_rgba_unmultiplied(
                        [largeur, hauteur],
                        &octets[debut..debut + hauteur * l * 4],
                    )
                } else {
                    let mut bande = Vec::with_capacity(largeur * hauteur * 4);
                    for ligne in y..y + hauteur {
                        let debut = (ligne * l + x) * 4;
                        bande.extend_from_slice(&octets[debut..debut + largeur * 4]);
                    }
                    egui::ColorImage::from_rgba_unmultiplied([largeur, hauteur], &bande)
                };
                dalles.push((place, pixels));
            }
        }
        Self {
            pas,
            taille,
            dalles,
        }
    }

    /// L'image d'un essai, qui tient dans une dalle.
    #[cfg(test)]
    pub fn entiere(self) -> egui::ColorImage {
        let [(_, image)] = <[_; 1]>::try_from(self.dalles).expect("une seule dalle");
        image
    }
}

/// La moyenne de chaque carré de `pas` pixels, chacun pesé par son opacité : un trait fin
/// pâlit, il ne disparaît pas.
fn reduire(image: &ImageRvba, pas: usize) -> Vec<u8> {
    let (l, h) = (image.largeur() as usize, image.hauteur() as usize);
    let octets = image.octets();
    let mut reduite = Vec::with_capacity(l.div_ceil(pas) * h.div_ceil(pas) * 4);
    for y in (0..h).step_by(pas) {
        for x in (0..l).step_by(pas) {
            let (mut somme, mut opacite, mut nombre) = ([0u64; 3], 0u64, 0u64);
            for v in y..(y + pas).min(h) {
                for u in x..(x + pas).min(l) {
                    let p = &octets[(v * l + u) * 4..][..4];
                    for (s, c) in somme.iter_mut().zip(p) {
                        *s += u64::from(*c) * u64::from(p[3]);
                    }
                    opacite += u64::from(p[3]);
                    nombre += 1;
                }
            }
            reduite.extend(somme.map(|s| s.checked_div(opacite).unwrap_or(0) as u8));
            reduite.push((opacite / nombre) as u8);
        }
    }
    reduite
}

/// Les textures d'une image, chacune à sa place.
pub struct Dalles {
    pub pas: usize,
    dalles: Vec<(Rect, egui::TextureHandle)>,
}

impl Dalles {
    /// Envoie `image` à la carte graphique, dans les textures d'`avant` quand il y en a.
    pub fn charger(
        ctx: &egui::Context,
        nom: &str,
        image: Decoupee,
        options: egui::TextureOptions,
        avant: Option<Self>,
    ) -> Self {
        let mut anciennes = avant.map(|d| d.dalles).unwrap_or_default().into_iter();
        let dalles = image.dalles.into_iter().map(|(place, pixels)| {
            let texture = match anciennes.next() {
                Some((_, mut texture)) => {
                    texture.set(pixels, options);
                    texture
                }
                None => ctx.load_texture(nom, pixels, options),
            };
            (place, texture)
        });
        Self {
            pas: image.pas,
            dalles: dalles.collect(),
        }
    }

    /// Peint l'image entière dans `cadre` ; ce que `peintre` ne montre pas ne se peint pas.
    pub fn peindre(&self, peintre: &egui::Painter, cadre: Rect) {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        if let [(_, texture)] = &self.dalles[..] {
            peintre.image(texture.id(), cadre, tout, Color32::WHITE);
            return;
        }
        let poser = |p: Pos2| cadre.min + Vec2::new(p.x * cadre.width(), p.y * cadre.height());
        for (place, texture) in &self.dalles {
            let ou = Rect::from_min_max(poser(place.min), poser(place.max));
            if !ou.intersects(peintre.clip_rect()) {
                continue;
            }
            // Un maillage, et non une image : egui arrondit les bords d'une image aux pixels
            // de l'écran et les adoucit, ce qui dessinerait chaque couture.
            let mut dalle = egui::Mesh::with_texture(texture.id());
            dalle.add_rect_with_uv(ou, tout, Color32::WHITE);
            peintre.add(dalle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image dont chaque pixel dit sa place.
    fn image(l: u32, h: u32) -> ImageRvba {
        let octets = (0..h).flat_map(|y| (0..l).flat_map(move |x| [x as u8, y as u8, 7, 255]));
        ImageRvba::new(l, h, octets.collect()).unwrap()
    }

    /// Chaque pixel est dans une dalle et une seule, à sa place ; aucune dalle ne dépasse la
    /// plus grande texture.
    #[test]
    fn les_dalles_rendent_l_image_pixel_pour_pixel() {
        for (l, h, cote, nombre) in [(50, 40, 64, 1), (50, 200, 64, 4), (130, 70, 64, 6)] {
            let d = Decoupee::de(&image(l, h), cote);
            assert_eq!((d.pas, d.dalles.len()), (1, nombre), "{l} × {h}");
            let mut vus = 0;
            for (place, dalle) in &d.dalles {
                assert!(dalle.size.iter().all(|n| *n <= cote));
                let x0 = (place.min.x * l as f32).round() as usize;
                let y0 = (place.min.y * h as f32).round() as usize;
                for (i, p) in dalle.pixels.iter().enumerate() {
                    let (x, y) = (x0 + i % dalle.size[0], y0 + i / dalle.size[0]);
                    assert_eq!(p.to_array(), [x as u8, y as u8, 7, 255]);
                    vus += 1;
                }
            }
            assert_eq!(vus, (l * h) as usize);
        }
    }

    /// La mémoire est bornée : une image trop lourde s'affiche réduite, au lieu de ne jamais
    /// s'afficher, et couvre toujours sa place entière.
    #[test]
    fn une_image_trop_lourde_s_affiche_reduite() {
        let d = Decoupee::bornee(&image(100, 301), 64, 100 * 300);
        assert_eq!((d.pas, d.taille), (2, [100, 301]));
        let pixels: usize = d.dalles.iter().map(|(_, i)| i.pixels.len()).sum();
        assert_eq!(pixels, 50 * 151);
        let tout = d.dalles.iter().map(|(r, _)| *r).reduce(|a, b| a.union(b));
        assert_eq!(
            tout,
            Some(Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)))
        );
        // La moyenne de deux colonnes et de deux lignes, sans que le transparent la tire.
        let mut octets = vec![0; 16];
        octets[..4].copy_from_slice(&[200, 100, 40, 255]);
        let trait_fin = ImageRvba::new(2, 2, octets).unwrap();
        assert_eq!(reduire(&trait_fin, 2), [200, 100, 40, 63]);
    }
}
