//! L'image telle que le cœur la manipule, et son passage par le PNG.

use std::io::Cursor;

use image::codecs::png::{PngDecoder, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder};

use crate::Erreur;

/// Une image en rouge, vert, bleu, opacité : 8 bits par composante, non prémultipliés,
/// lignes contiguës de haut en bas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRvba {
    largeur: u32,
    hauteur: u32,
    octets: Vec<u8>,
}

impl ImageRvba {
    /// Refuse une image sans pixel, et un tampon qui n'a pas la taille annoncée : lu de
    /// travers, il donnerait une image aux lignes décalées, plausible et fausse.
    pub fn new(largeur: u32, hauteur: u32, octets: Vec<u8>) -> Result<Self, Erreur> {
        if largeur == 0 || hauteur == 0 {
            return Err(Erreur::Image(format!("image vide ({largeur} × {hauteur})")));
        }
        let attendu = largeur as usize * hauteur as usize * 4;
        if octets.len() != attendu {
            return Err(Erreur::Image(format!(
                "{} octets pour une image de {largeur} × {hauteur}, il en faut {attendu}",
                octets.len()
            )));
        }
        Ok(ImageRvba {
            largeur,
            hauteur,
            octets,
        })
    }

    pub fn largeur(&self) -> u32 {
        self.largeur
    }

    pub fn hauteur(&self) -> u32 {
        self.hauteur
    }

    pub fn octets(&self) -> &[u8] {
        &self.octets
    }

    /// Le pixel `(x, y)`. Panique hors de l'image.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        assert!(
            x < self.largeur && y < self.hauteur,
            "pixel ({x}, {y}) hors de l'image"
        );
        let i = (y as usize * self.largeur as usize + x as usize) * 4;
        [
            self.octets[i],
            self.octets[i + 1],
            self.octets[i + 2],
            self.octets[i + 3],
        ]
    }
}

/// Ce que la lecture d'un PNG a laissé de côté. Le cœur ne sait pas l'écrire sur un écran :
/// il le rend à qui l'appelle, pour que ce soit dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Avertissement {
    /// Le fichier porte un profil de couleur, que l'image aplatie ne portera pas : ouverte
    /// ailleurs, ses couleurs peuvent paraître décalées.
    ProfilDeCouleurIgnore,
    /// Le fichier a plus de 8 bits par composante ; ils ont été ramenés à 8.
    ProfondeurReduite,
}

impl std::fmt::Display for Avertissement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Avertissement::ProfilDeCouleurIgnore => {
                "l'image d'origine porte un profil de couleur, absent de l'image aplatie : \
                 ses couleurs peuvent paraître décalées une fois ouverte ailleurs"
            }
            Avertissement::ProfondeurReduite => {
                "l'image d'origine a plus de 8 bits par composante : elle a été ramenée à 8"
            }
        })
    }
}

/// Une image lue, et ce que sa lecture a laissé de côté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLue {
    pub image: ImageRvba,
    pub avertissements: Vec<Avertissement>,
}

/// Décode un fichier PNG.
pub fn decoder_png(octets: &[u8]) -> Result<ImageLue, Erreur> {
    let illisible = |e: image::ImageError| Erreur::Image(format!("PNG illisible : {e}"));
    let mut decodeur = PngDecoder::new(Cursor::new(octets)).map_err(illisible)?;
    let mut avertissements = Vec::new();
    if decodeur.icc_profile().map_err(illisible)?.is_some() {
        avertissements.push(Avertissement::ProfilDeCouleurIgnore);
    }
    let couleur = decodeur.original_color_type();
    if couleur.bits_per_pixel() / u16::from(couleur.channel_count()) > 8 {
        avertissements.push(Avertissement::ProfondeurReduite);
    }
    let rvba = DynamicImage::from_decoder(decodeur)
        .map_err(illisible)?
        .into_rgba8();
    let (largeur, hauteur) = rvba.dimensions();
    Ok(ImageLue {
        image: ImageRvba::new(largeur, hauteur, rvba.into_raw())?,
        avertissements,
    })
}

/// Encode une image en PNG. Le fichier ne porte que ses pixels : aucune métadonnée, aucun
/// reste de l'image dont elle vient.
pub fn encoder_png(image: &ImageRvba) -> Result<Vec<u8>, Erreur> {
    let mut sortie = Vec::new();
    PngEncoder::new(&mut sortie)
        .write_image(
            &image.octets,
            image.largeur,
            image.hauteur,
            ExtendedColorType::Rgba8,
        )
        .map_err(|e| Erreur::Image(format!("encodage PNG : {e}")))?;
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn damier() -> ImageRvba {
        // Toutes les opacités, y compris nulle sur une couleur non nulle : ce qu'un
        // aller-retour par des pixels prémultipliés perdrait.
        let mut octets = Vec::new();
        for i in 0..12u32 {
            octets.extend_from_slice(&[(i * 20) as u8, 255 - (i * 20) as u8, 7, (i * 23) as u8]);
        }
        ImageRvba::new(4, 3, octets).unwrap()
    }

    #[test]
    fn refuse_une_image_vide_et_un_tampon_de_mauvaise_taille() {
        assert!(matches!(
            ImageRvba::new(0, 3, vec![]),
            Err(Erreur::Image(_))
        ));
        assert!(matches!(
            ImageRvba::new(3, 0, vec![]),
            Err(Erreur::Image(_))
        ));
        assert!(matches!(
            ImageRvba::new(2, 2, vec![0; 15]),
            Err(Erreur::Image(_))
        ));
        assert!(ImageRvba::new(2, 2, vec![0; 16]).is_ok());
    }

    #[test]
    fn le_pixel_est_lu_a_sa_ligne_et_a_sa_colonne() {
        let image = damier();
        assert_eq!(image.pixel(0, 0), [0, 255, 7, 0]);
        assert_eq!(image.pixel(3, 0), [60, 195, 7, 69]);
        assert_eq!(image.pixel(1, 2), [180, 75, 7, 207]);
    }

    #[test]
    fn un_aller_retour_par_le_png_rend_les_memes_octets() {
        let image = damier();
        let lue = decoder_png(&encoder_png(&image).unwrap()).unwrap();
        assert_eq!(lue.image, image);
        assert_eq!(lue.avertissements, vec![]);
    }

    #[test]
    fn refuse_ce_qui_n_est_pas_un_png() {
        assert!(matches!(
            decoder_png(b"pas une image"),
            Err(Erreur::Image(_))
        ));
        let mut tronque = encoder_png(&damier()).unwrap();
        tronque.truncate(tronque.len() - 20);
        assert!(matches!(decoder_png(&tronque), Err(Erreur::Image(_))));
    }

    /// Un PNG de 1 × 1 écrit à la main, pour y glisser ce que l'encodeur du cœur n'écrit
    /// jamais : 16 bits par composante, ou un profil de couleur.
    fn png_1x1(profondeur: u8, avec_profil: bool) -> Vec<u8> {
        use image::codecs::png::{CompressionType, FilterType};
        let pixel: Vec<u8> = if profondeur == 16 {
            vec![0x12; 8]
        } else {
            vec![0x12; 4]
        };
        let couleur = if profondeur == 16 {
            ExtendedColorType::Rgba16
        } else {
            ExtendedColorType::Rgba8
        };
        let mut sortie = Vec::new();
        let mut encodeur = PngEncoder::new_with_quality(
            &mut sortie,
            CompressionType::Default,
            FilterType::NoFilter,
        );
        if avec_profil {
            encodeur.set_icc_profile(vec![0u8; 132]).unwrap();
        }
        encodeur.write_image(&pixel, 1, 1, couleur).unwrap();
        sortie
    }

    #[test]
    fn signale_le_profil_de_couleur_qu_il_laisse_de_cote() {
        assert_eq!(
            decoder_png(&png_1x1(8, false)).unwrap().avertissements,
            vec![]
        );
        assert_eq!(
            decoder_png(&png_1x1(8, true)).unwrap().avertissements,
            vec![Avertissement::ProfilDeCouleurIgnore]
        );
    }

    #[test]
    fn signale_la_profondeur_qu_il_reduit() {
        let lue = decoder_png(&png_1x1(16, false)).unwrap();
        assert_eq!(lue.avertissements, vec![Avertissement::ProfondeurReduite]);
        assert_eq!(lue.image.pixel(0, 0), [0x12, 0x12, 0x12, 0x12]);
    }
}
