//! Un écran HDR sous Windows : de la lumière linéaire en demi-flottants à l'image sRGB.
//!
//! Quand le HDR est actif, Windows compose l'écran en scRGB — linéaire, où 1,0 vaut
//! 80 nits — et place le blanc des fenêtres ordinaires plus haut, au « niveau du blanc
//! SDR » que l'utilisateur règle (200 nits, soit 2,5, par exemple). Demander à Windows
//! Graphics Capture des pixels de 8 bits laisse le système les ramener lui-même en sRGB,
//! et il le fait sans tenir compte de ce niveau : l'image sort délavée, sans erreur. On
//! demande donc les demi-flottants, et on ramène le blanc SDR à 255 ici.
//!
//! Les couleurs plus lumineuses que ce blanc — une vidéo HDR — sont écrêtées : une image
//! PNG en sRGB ne les porte pas.

// Seul Windows s'en sert ; ailleurs, les tests.
#![cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]

use ccraft_coeur::ImageRvba;

use crate::langue::tr;

/// Un demi-flottant IEEE 754 (binaire 16 bits) en flottant.
pub fn demi(h: u16) -> f32 {
    let signe = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exposant = i32::from((h >> 10) & 0x1f);
    let mantisse = f32::from(h & 0x3ff);
    signe
        * match exposant {
            0 => mantisse * 2f32.powi(-24),
            0x1f if mantisse == 0.0 => f32::INFINITY,
            0x1f => f32::NAN,
            e => (1.0 + mantisse / 1024.0) * 2f32.powi(e - 15),
        }
}

/// Une composante linéaire, de 0 à 1, en valeur sRGB de 8 bits.
fn vers_srgb(lineaire: f32) -> u8 {
    let c = if lineaire.is_nan() {
        0.0
    } else {
        lineaire.clamp(0.0, 1.0)
    };
    let s = if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Convertit des pixels scRGB — quatre demi-flottants par pixel, rouge, vert, bleu, alpha,
/// petit-boutistes, lignes contiguës — en image sRGB opaque. `blanc_sdr` est la valeur
/// scRGB du blanc des fenêtres ordinaires : `niveau du blanc SDR en nits / 80`.
pub fn scrgb_vers_srgb(
    octets: &[u8],
    largeur: u32,
    hauteur: u32,
    blanc_sdr: f32,
) -> Result<ImageRvba, String> {
    let attendu = largeur as usize * hauteur as usize * 8;
    if octets.len() != attendu {
        return Err((tr().capture.demi_flottants)(
            octets.len(),
            largeur,
            hauteur,
            attendu,
        ));
    }
    if !blanc_sdr.is_finite() || blanc_sdr <= 0.0 {
        return Err((tr().capture.blanc_sdr_invalide)(blanc_sdr));
    }

    let mut sortie = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
    for pixel in octets.as_chunks::<8>().0 {
        let composante = |i: usize| demi(u16::from_le_bytes([pixel[i], pixel[i + 1]]));
        sortie.extend_from_slice(&[
            vers_srgb(composante(0) / blanc_sdr),
            vers_srgb(composante(2) / blanc_sdr),
            vers_srgb(composante(4) / blanc_sdr),
            255,
        ]);
    }
    ImageRvba::new(largeur, hauteur, sortie).map_err(|e| e.to_string())
}

/// L'octet sRGB de chaque demi-flottant, pour ce blanc : un enregistrement convertit trente
/// images par seconde, et n'a pas le temps d'une puissance par couleur.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
pub fn table_vers_srgb(blanc_sdr: f32) -> Vec<u8> {
    (0..=u16::MAX)
        .map(|d| vers_srgb(demi(d) / blanc_sdr))
        .collect()
}

/// La valeur scRGB du blanc SDR, d'après ce que rend `DisplayConfigGetDeviceInfo` : un
/// niveau où 1000 vaut 80 nits.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
pub fn blanc_sdr_du_niveau(niveau: u32) -> f32 {
    niveau as f32 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_demi_flottants_se_lisent() {
        assert_eq!(demi(0x0000), 0.0);
        assert_eq!(demi(0x3c00), 1.0);
        assert_eq!(demi(0x3800), 0.5);
        assert_eq!(demi(0x4000), 2.0);
        assert_eq!(demi(0x4100), 2.5);
        assert_eq!(demi(0xc000), -2.0);
        assert_eq!(demi(0x7bff), 65504.0);
        assert_eq!(demi(0x0400), 2f32.powi(-14));
        assert_eq!(demi(0x0001), 2f32.powi(-24));
        assert_eq!(demi(0x7c00), f32::INFINITY);
        assert!(demi(0x7e00).is_nan());
    }

    #[test]
    fn la_table_dit_la_meme_chose_que_la_conversion() {
        let table = table_vers_srgb(2.5);
        for d in (0..=u16::MAX).step_by(7) {
            let [a, b] = d.to_le_bytes();
            let image = scrgb_vers_srgb(&[a, b, a, b, a, b, 0, 0x3c], 1, 1, 2.5).unwrap();
            assert_eq!(image.octets()[0], table[usize::from(d)], "{d:#x}");
        }
    }

    fn pixel(r: f32, v: f32, b: f32) -> Vec<u8> {
        // Les valeurs choisies s'écrivent exactement en demi-flottants, à l'arrondi près.
        let en_demi = |x: f32| -> [u8; 2] {
            let bits = x.to_bits();
            let signe = ((bits >> 16) & 0x8000) as u16;
            let exposant = ((bits >> 23) & 0xff) as i32 - 127 + 15;
            let mantisse = ((bits >> 13) & 0x3ff) as u16;
            let h = if x == 0.0 {
                0
            } else {
                signe | ((exposant as u16) << 10) | mantisse
            };
            h.to_le_bytes()
        };
        [r, v, b, 1.0].iter().flat_map(|&x| en_demi(x)).collect()
    }

    /// La garde des couleurs délavées. Sur un écran HDR réglé à 200 nits, le blanc d'une
    /// fenêtre vaut 2,5 et son gris moyen 0,54 : ils doivent sortir à 255 et à 128. Sans le
    /// niveau du blanc, le gris sortirait vers 193 — l'image entière pâlie.
    #[test]
    fn le_blanc_sdr_d_un_ecran_hdr_redevient_le_blanc_de_l_image() {
        let blanc = blanc_sdr_du_niveau(2500);
        let mut octets = pixel(2.5, 2.5, 2.5);
        octets.extend(pixel(0.5396, 0.5396, 0.5396));
        octets.extend(pixel(0.0, 0.0, 0.0));
        octets.extend(pixel(8.0, 0.0, -0.25));
        let image = scrgb_vers_srgb(&octets, 4, 1, blanc).unwrap();
        assert_eq!(image.pixel(0, 0), [255, 255, 255, 255]);
        assert_eq!(image.pixel(1, 0), [128, 128, 128, 255]);
        assert_eq!(image.pixel(2, 0), [0, 0, 0, 255]);
        // Plus lumineux que le blanc : écrêté ; hors de la gamme sRGB : ramené à 0.
        assert_eq!(image.pixel(3, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn un_ecran_sdr_garde_ses_valeurs() {
        let image = scrgb_vers_srgb(&pixel(1.0, 0.2158, 0.0), 1, 1, 1.0).unwrap();
        assert_eq!(image.pixel(0, 0), [255, 128, 0, 255]);
    }

    #[test]
    fn un_tampon_de_la_mauvaise_taille_est_refuse() {
        assert!(scrgb_vers_srgb(&[0; 15], 2, 1, 1.0).is_err());
        assert!(scrgb_vers_srgb(&[0; 8], 1, 1, 0.0).is_err());
    }
}
