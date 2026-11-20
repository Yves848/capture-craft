//! L'image telle que le cœur la manipule, et son passage par le PNG.

use std::io::Cursor;

use image::codecs::png::{PngDecoder, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder};

use crate::Erreur;

/// La densité d'une image : combien de ses pixels tiennent dans un mètre, en largeur comme
/// en hauteur. C'est ce que dit le bloc `pHYs` d'un PNG, et ce qu'une application lit pour
/// afficher l'image à sa taille : une capture d'un écran Rétina, à 144 ppp, s'affiche deux
/// fois moins grande que ses pixels (ADR 0028).
///
/// Gardée telle que le fichier l'écrit, en pixels par mètre, pour qu'un aller-retour par le
/// PNG la rende à l'octet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Densite {
    pixels_par_metre: u32,
}

impl Densite {
    /// `None` pour zéro : un fichier qui l'écrit ne dit rien.
    pub fn par_metre(pixels_par_metre: u32) -> Option<Densite> {
        (pixels_par_metre > 0).then_some(Densite { pixels_par_metre })
    }

    /// La densité de `ppp` pixels par pouce ; `None` si elle ne s'écrit pas dans un PNG.
    pub fn depuis_ppp(ppp: f64) -> Option<Densite> {
        let par_metre = (ppp / 0.0254).round();
        if par_metre.is_finite() && par_metre >= 1.0 && par_metre <= f64::from(u32::MAX) {
            Densite::par_metre(par_metre as u32)
        } else {
            None
        }
    }

    pub fn pixels_par_metre(self) -> u32 {
        self.pixels_par_metre
    }

    /// En pixels par pouce : 144 pour un écran Rétina vu par macOS.
    pub fn ppp(self) -> f64 {
        f64::from(self.pixels_par_metre) * 0.0254
    }
}

/// Une image en rouge, vert, bleu, opacité : 8 bits par composante, non prémultipliés,
/// lignes contiguës de haut en bas — et sa densité, quand on la connaît.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRvba {
    largeur: u32,
    hauteur: u32,
    octets: Vec<u8>,
    densite: Option<Densite>,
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
            densite: None,
        })
    }

    /// La même image, qui dit maintenant `densite`.
    pub fn avec_densite(mut self, densite: Option<Densite>) -> ImageRvba {
        self.densite = densite;
        self
    }

    /// Sa densité, si elle la dit : une image tirée d'une autre la reprend — un rognage, un
    /// rendu, un cadre, un filigrane —, sans quoi elle se perdrait en route.
    pub fn densite(&self) -> Option<Densite> {
        self.densite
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
        image: ImageRvba::new(largeur, hauteur, rvba.into_raw())?
            .avec_densite(lire_densite(octets)),
        avertissements,
    })
}

/// Encode une image en PNG. Le fichier porte ses pixels et sa densité, rien d'autre : ni
/// date, ni logiciel, ni profil, aucun reste de l'image dont elle vient. La densité ne dit
/// rien de la provenance ; elle dit à quelle taille afficher l'image (ADR 0028).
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
    match image.densite {
        Some(densite) => poser_densite(sortie, densite),
        None => Ok(sortie),
    }
}

/// La signature d'un PNG, puis son premier bloc, `IHDR` : longueur, type, 13 octets, CRC.
const FIN_DE_L_ENTETE: usize = 8 + 4 + 4 + 13 + 4;

/// Glisse un bloc `pHYs` juste après l'en-tête d'un PNG que vient d'écrire l'encodeur : le
/// reste du fichier, pixels compris, garde ses octets. Une image sans densité s'écrit donc
/// exactement comme avant que la densité existe.
fn poser_densite(mut png: Vec<u8>, densite: Densite) -> Result<Vec<u8>, Erreur> {
    if png.get(12..16) != Some(b"IHDR".as_slice()) || png.len() < FIN_DE_L_ENTETE {
        return Err(Erreur::Image(
            "encodage PNG : l'en-tête n'est pas là où il doit être".into(),
        ));
    }
    let par_metre = densite.pixels_par_metre.to_be_bytes();
    let mut bloc = Vec::with_capacity(21);
    bloc.extend_from_slice(&9u32.to_be_bytes());
    bloc.extend_from_slice(b"pHYs");
    bloc.extend_from_slice(&par_metre);
    bloc.extend_from_slice(&par_metre);
    // L'unité : le mètre.
    bloc.push(1);
    let crc = crc32fast::hash(&bloc[4..]);
    bloc.extend_from_slice(&crc.to_be_bytes());
    png.splice(FIN_DE_L_ENTETE..FIN_DE_L_ENTETE, bloc);
    Ok(png)
}

/// La densité qu'écrit le bloc `pHYs` d'un PNG déjà décodé sans erreur, s'il en a un. Un
/// bloc sans unité ne donne qu'un rapport d'aspect, et des pixels qui ne sont pas carrés
/// n'ont pas une densité : ni l'un ni l'autre n'en donne une.
fn lire_densite(png: &[u8]) -> Option<Densite> {
    let mut debut = 8usize;
    loop {
        let longueur = u32::from_be_bytes(png.get(debut..debut + 4)?.try_into().ok()?) as usize;
        let genre = png.get(debut + 4..debut + 8)?;
        let donnees = png.get(debut + 8..(debut + 8).checked_add(longueur)?)?;
        match genre {
            b"pHYs" if longueur == 9 => {
                let x = u32::from_be_bytes(donnees[0..4].try_into().ok()?);
                let y = u32::from_be_bytes(donnees[4..8].try_into().ok()?);
                return if donnees[8] == 1 && x == y {
                    Densite::par_metre(x)
                } else {
                    None
                };
            }
            // Le bloc `pHYs` vient avant les pixels, ou n'est pas.
            b"IDAT" | b"IEND" => return None,
            _ => debut = debut.checked_add(12 + longueur)?,
        }
    }
}

/// Ramène une image à la densité `ppp_de_base` — 72 ppp sous macOS, 96 sous Windows : la
/// taille qu'elle a à l'écran (ADR 0028). Elle garde ainsi sa taille d'affichage, avec
/// moins de pixels, partout où la densité ne compte pas : une page web, une issue, une
/// messagerie.
///
/// Chaque pixel rendu est la moyenne exacte des pixels qu'il recouvre, pondérés par la
/// part couverte, opacité comprise : à 2×, un bloc de 2 × 2. L'image rendue ne dit plus de
/// densité — celle de l'écran, que chaque application suppose.
///
/// Une image sans densité, ou pas plus dense que la base, est rendue telle quelle : rien ne
/// s'agrandit.
pub fn ramener_a_1x(image: &ImageRvba, ppp_de_base: f64) -> ImageRvba {
    let Some(densite) = image.densite else {
        return image.clone();
    };
    let facteur = densite.ppp() / ppp_de_base;
    // 72 ppp s'écrit 2835 pixels par mètre, soit 72,009 : ce n'est pas plus dense.
    if !(facteur > 1.01) {
        return image.clone();
    }
    let vers = |cote: u32| ((f64::from(cote) / facteur).round() as u32).max(1);
    let (largeur, hauteur) = (vers(image.largeur), vers(image.hauteur));
    let colonnes = couvertures(image.largeur, largeur);
    let rangees = couvertures(image.hauteur, hauteur);

    // En lignes d'abord, sur des composantes prémultipliées : un pixel transparent ne
    // déteint pas sur ses voisins.
    let l = image.largeur as usize;
    let mut demi = vec![0f32; largeur as usize * image.hauteur as usize * 4];
    for (y, ligne) in image.octets.chunks_exact(l * 4).enumerate() {
        for (x, (premier, poids)) in colonnes.iter().enumerate() {
            let mut somme = [0f32; 4];
            for (k, p) in poids.iter().enumerate() {
                let pixel = &ligne[(premier + k) * 4..(premier + k) * 4 + 4];
                let a = f32::from(pixel[3]) / 255.0;
                for c in 0..3 {
                    somme[c] += p * f32::from(pixel[c]) * a;
                }
                somme[3] += p * f32::from(pixel[3]);
            }
            let i = (y * largeur as usize + x) * 4;
            demi[i..i + 4].copy_from_slice(&somme);
        }
    }
    let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
    for (premier, poids) in &rangees {
        for x in 0..largeur as usize {
            let mut somme = [0f32; 4];
            for (k, p) in poids.iter().enumerate() {
                let i = ((premier + k) * largeur as usize + x) * 4;
                for c in 0..4 {
                    somme[c] += p * demi[i + c];
                }
            }
            let alpha = somme[3];
            let octet = |v: f32| v.round().clamp(0.0, 255.0) as u8;
            if alpha <= 0.0 {
                octets.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let a = alpha / 255.0;
                octets.extend_from_slice(&[
                    octet(somme[0] / a),
                    octet(somme[1] / a),
                    octet(somme[2] / a),
                    octet(alpha),
                ]);
            }
        }
    }
    ImageRvba::new(largeur, hauteur, octets).expect("la réduction a la taille qu'elle calcule")
}

/// Pour chaque pixel d'un côté de `vers` pixels, ceux d'un côté de `de` pixels qu'il
/// recouvre : le premier, et la part de chacun, qui font 1 à eux tous.
fn couvertures(de: u32, vers: u32) -> Vec<(usize, Vec<f32>)> {
    let pas = f64::from(de) / f64::from(vers);
    (0..vers)
        .map(|i| {
            let debut = f64::from(i) * pas;
            let fin = (f64::from(i + 1) * pas).min(f64::from(de));
            let premier = debut.floor() as usize;
            let dernier = (fin.ceil() as usize).min(de as usize).max(premier + 1);
            let poids = (premier..dernier)
                .map(|s| {
                    let couvert = fin.min(s as f64 + 1.0) - debut.max(s as f64);
                    (couvert.max(0.0) / (fin - debut)) as f32
                })
                .collect();
            (premier, poids)
        })
        .collect()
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

    /// 144 ppp : la densité d'une capture d'un écran Rétina, telle que l'écrit macOS.
    fn retina() -> Option<Densite> {
        Densite::depuis_ppp(144.0)
    }

    /// Le bloc `pHYs` d'un PNG, tel qu'il est écrit.
    fn bloc_phys(png: &[u8]) -> Option<&[u8]> {
        png.windows(4)
            .position(|w| w == b"pHYs")
            .map(|i| &png[i..i + 4 + 9])
    }

    #[test]
    fn la_densite_d_un_ecran_retina_est_celle_qu_ecrit_macos() {
        assert_eq!(retina().unwrap().pixels_par_metre(), 5669);
        assert!((retina().unwrap().ppp() - 144.0).abs() < 0.01);
        assert_eq!(Densite::par_metre(0), None);
        assert_eq!(Densite::depuis_ppp(0.0), None);
        assert_eq!(Densite::depuis_ppp(f64::NAN), None);
    }

    #[test]
    fn la_densite_fait_l_aller_retour_par_le_png() {
        let image = damier().avec_densite(retina());
        let png = encoder_png(&image).unwrap();
        assert_eq!(
            bloc_phys(&png),
            Some(
                [b"pHYs".as_slice(), &[0, 0, 0x16, 0x25, 0, 0, 0x16, 0x25, 1]]
                    .concat()
                    .as_slice()
            )
        );
        let lue = decoder_png(&png).unwrap();
        assert_eq!(lue.image, image);
        assert_eq!(lue.image.densite(), retina());
        assert_eq!(lue.avertissements, vec![]);
    }

    /// Une image sans densité s'écrit à l'octet comme avant la densité : sans cela, chaque
    /// image visible de la bibliothèque serait réécrite à sa prochaine sortie, et
    /// l'empreinte de l'essai changerait sans que l'image change.
    #[test]
    fn sans_densite_le_png_n_a_pas_un_octet_de_plus() {
        let image = damier();
        let mut attendu = Vec::new();
        PngEncoder::new(&mut attendu)
            .write_image(image.octets(), 4, 3, ExtendedColorType::Rgba8)
            .unwrap();
        let png = encoder_png(&image).unwrap();
        assert_eq!(png, attendu);
        assert_eq!(bloc_phys(&png), None);
        assert_eq!(decoder_png(&png).unwrap().image.densite(), None);
    }

    /// Un bloc `pHYs` écrit à la main, glissé après l'en-tête d'un PNG sans densité.
    fn avec_phys(x: u32, y: u32, unite: u8) -> Vec<u8> {
        let mut bloc = 9u32.to_be_bytes().to_vec();
        bloc.extend_from_slice(b"pHYs");
        bloc.extend_from_slice(&x.to_be_bytes());
        bloc.extend_from_slice(&y.to_be_bytes());
        bloc.push(unite);
        let crc = crc32fast::hash(&bloc[4..]);
        bloc.extend_from_slice(&crc.to_be_bytes());
        let mut png = encoder_png(&damier()).unwrap();
        png.splice(FIN_DE_L_ENTETE..FIN_DE_L_ENTETE, bloc);
        png
    }

    #[test]
    fn ne_lit_une_densite_que_d_un_bloc_en_metres_aux_pixels_carres() {
        let lire = |png: Vec<u8>| decoder_png(&png).unwrap().image.densite();
        assert_eq!(lire(avec_phys(5669, 5669, 1)), retina());
        // Sans unité : un rapport d'aspect, pas une densité.
        assert_eq!(lire(avec_phys(5669, 5669, 0)), None);
        // Des pixels qui ne sont pas carrés.
        assert_eq!(lire(avec_phys(5669, 2835, 1)), None);
        assert_eq!(lire(avec_phys(0, 0, 1)), None);
    }

    /// Une image opaque de `largeur` × `hauteur` dont la composante rouge vaut `rouge(x, y)`.
    fn rouges(largeur: u32, hauteur: u32, rouge: impl Fn(u32, u32) -> u8) -> ImageRvba {
        let mut octets = Vec::new();
        for y in 0..hauteur {
            for x in 0..largeur {
                octets.extend_from_slice(&[rouge(x, y), 10, 20, 255]);
            }
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    #[test]
    fn a_2x_chaque_pixel_est_la_moyenne_de_son_bloc_de_2_sur_2() {
        let image = rouges(4, 2, |x, y| {
            [[0, 100, 200, 250], [40, 60, 0, 6]][y as usize][x as usize]
        })
        .avec_densite(retina());
        let reduite = ramener_a_1x(&image, 72.0);
        assert_eq!((reduite.largeur(), reduite.hauteur()), (2, 1));
        // (0 + 100 + 40 + 60) / 4 = 50 ; (200 + 250 + 0 + 6) / 4 = 114.
        assert_eq!(reduite.pixel(0, 0), [50, 10, 20, 255]);
        assert_eq!(reduite.pixel(1, 0), [114, 10, 20, 255]);
        assert_eq!(reduite.densite(), None);
    }

    #[test]
    fn un_pixel_transparent_ne_deteint_pas_sur_son_voisin() {
        let image = ImageRvba::new(2, 1, vec![255, 0, 0, 0, 0, 0, 255, 255])
            .unwrap()
            .avec_densite(retina());
        let reduite = ramener_a_1x(&image, 72.0);
        assert_eq!((reduite.largeur(), reduite.hauteur()), (1, 1));
        // Du bleu à demi opaque, sans rien du rouge invisible.
        assert_eq!(reduite.pixel(0, 0), [0, 0, 255, 128]);
    }

    #[test]
    fn a_150_pour_cent_sous_windows_les_tailles_s_arrondissent() {
        // 144 ppp sur une base de 96 : un facteur de 1,5.
        let image = rouges(30, 7, |x, _| (x * 8) as u8).avec_densite(retina());
        let reduite = ramener_a_1x(&image, 96.0);
        assert_eq!((reduite.largeur(), reduite.hauteur()), (20, 5));
        // Une rampe reste une rampe : la moyenne ne déplace rien.
        let premiere = reduite.pixel(0, 2)[0];
        let derniere = reduite.pixel(19, 2)[0];
        assert!(premiere < 10 && derniere > 225, "{premiere} … {derniere}");
    }

    #[test]
    fn rien_ne_s_agrandit_ni_ne_change_sans_densite_plus_forte_que_la_base() {
        let sans = rouges(4, 2, |x, _| x as u8);
        assert_eq!(ramener_a_1x(&sans, 72.0), sans);
        let a_72 = sans.clone().avec_densite(Densite::depuis_ppp(72.0));
        assert_eq!(ramener_a_1x(&a_72, 72.0), a_72);
        let a_144 = sans.clone().avec_densite(retina());
        assert_eq!(ramener_a_1x(&a_144, 144.0), a_144);
        assert_eq!(ramener_a_1x(&a_72, 96.0), a_72);
    }

    #[test]
    fn signale_la_profondeur_qu_il_reduit() {
        let lue = decoder_png(&png_1x1(16, false)).unwrap();
        assert_eq!(lue.avertissements, vec![Avertissement::ProfondeurReduite]);
        assert_eq!(lue.image.pixel(0, 0), [0x12, 0x12, 0x12, 0x12]);
    }
}
