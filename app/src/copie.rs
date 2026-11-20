//! Le fichier qu'une copie pose à côté de l'image (issue #32, ADR 0029).
//!
//! Certaines destinations ne prennent qu'un fichier : un champ de téléversement, le Finder,
//! l'Explorateur, certaines messageries. Copier pose donc l'image **et** un fichier qui la
//! porte. Ce fichier s'écrit pour chaque copie, dans un dossier à elle, avec les octets mêmes
//! du PNG posé : il ne peut pas montrer autre chose que l'image, et mettre la capture à la
//! corbeille ne l'efface pas.
//!
//! Une copie remplacée reste un jour, pour la destination qui lit son fichier en retard ; elle
//! s'efface à la copie suivante. Jamais au lancement : la dernière copie peut encore attendre
//! d'être collée, des jours plus tard.
//!
//! Sous Linux, la copie reste celle d'egui, sans fichier : ce module n'y sert qu'aux essais.
#![cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ccraft_coeur::ImageRvba;

use crate::langue::tr;

/// La variable qui déplace le dossier des copies.
pub const VARIABLE: &str = "CAPTURE_CRAFT_COPIES";

/// Combien de temps une copie remplacée reste lisible.
const DUREE_DE_VIE: Duration = Duration::from_secs(24 * 60 * 60);

/// Le nom donné à une copie qui n'en a pas.
const NOM_PAR_DEFAUT: &str = "Capture-Craft.png";

/// Le dossier des copies : `Capture-Craft/copies` dans les caches du système, ou ce que dit
/// la variable.
pub fn dossier_du_systeme() -> Result<PathBuf, String> {
    if let Some(dossier) = std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dossier));
    }
    let caches = dirs::cache_dir().ok_or(tr().systeme.dossier_des_copies_inconnu)?;
    Ok(caches.join("Capture-Craft").join("copies"))
}

/// Le nom du fichier d'une copie : le dernier élément de `nom`, terminé par `.png`. C'est
/// celui que montre la destination — le nom de la capture, de préférence.
pub fn nom_de_fichier(nom: &str) -> String {
    let nom = Path::new(nom)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(NOM_PAR_DEFAUT);
    if nom.to_lowercase().ends_with(".png") {
        nom.to_owned()
    } else {
        format!("{nom}.png")
    }
}

/// Écrit `png` sous `nom`, dans un dossier propre à cette copie, sous `dossier`, et rend le
/// chemin du fichier. Le dossier de la copie porte l'instant de `maintenant`, en
/// millisecondes : deux copies ne partagent jamais un fichier.
pub fn ecrire(
    dossier: &Path,
    nom: &str,
    png: &[u8],
    maintenant: SystemTime,
) -> Result<PathBuf, String> {
    let echec = |e: std::io::Error| (tr().systeme.fichier_de_la_copie)(&e.to_string());
    std::fs::create_dir_all(dossier).map_err(echec)?;
    let mut instant = millisecondes(maintenant);
    let propre = loop {
        let propre = dossier.join(instant.to_string());
        match std::fs::create_dir(&propre) {
            Ok(()) => break propre,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => instant += 1,
            Err(e) => return Err(echec(e)),
        }
    };
    let fichier = propre.join(nom_de_fichier(nom));
    std::fs::write(&fichier, png).map_err(echec)?;
    Ok(fichier)
}

/// Efface les copies de `dossier` écrites plus d'un jour avant `maintenant`, sauf celle qui
/// porte `gardee`. Ne touche qu'aux dossiers dont le nom est un instant : rien d'autre n'y
/// est à lui. Un échec laisse la copie en place, sans rien dire — elle s'effacera à la
/// suivante.
pub fn elaguer(dossier: &Path, gardee: &Path, maintenant: SystemTime) {
    let limite = millisecondes(maintenant).saturating_sub(DUREE_DE_VIE.as_millis() as u64);
    let Ok(entrees) = std::fs::read_dir(dossier) else {
        return;
    };
    for entree in entrees.flatten() {
        let instant = entree
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u64>().ok());
        let chemin = entree.path();
        if instant.is_some_and(|i| i < limite)
            && !gardee.starts_with(&chemin)
            && entree.file_type().is_ok_and(|t| t.is_dir())
        {
            let _ = std::fs::remove_dir_all(&chemin);
        }
    }
}

fn millisecondes(instant: SystemTime) -> u64 {
    instant
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// L'image au format `CF_DIBV5` du presse-papiers de Windows, pour les applications qui ne
/// lisent pas le PNG : un en-tête `BITMAPV5HEADER`, puis les pixels en BGRA, alpha non
/// prémultiplié, **de bas en haut** — Word refuse une image dont la hauteur est négative,
/// qui dirait l'inverse. La densité de l'image, quand elle en a une, va dans l'en-tête.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn dibv5(image: &ImageRvba) -> Vec<u8> {
    const TAILLE_DE_L_EN_TETE: u32 = 124;
    const BI_BITFIELDS: u32 = 3;
    const LCS_SRGB: u32 = 0x7352_4742;
    const LCS_GM_IMAGES: u32 = 4;
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let taille_des_pixels = 4 * largeur * hauteur;
    let par_metre = image.densite().map_or(0, |d| d.pixels_par_metre());

    let mut octets = Vec::with_capacity((TAILLE_DE_L_EN_TETE + taille_des_pixels) as usize);
    let u32_ = |valeur: u32, octets: &mut Vec<u8>| octets.extend_from_slice(&valeur.to_le_bytes());
    u32_(TAILLE_DE_L_EN_TETE, &mut octets); // bV5Size
    u32_(largeur, &mut octets); // bV5Width
    u32_(hauteur, &mut octets); // bV5Height, positive : de bas en haut
    octets.extend_from_slice(&1u16.to_le_bytes()); // bV5Planes
    octets.extend_from_slice(&32u16.to_le_bytes()); // bV5BitCount
    u32_(BI_BITFIELDS, &mut octets); // bV5Compression
    u32_(taille_des_pixels, &mut octets); // bV5SizeImage
    u32_(par_metre, &mut octets); // bV5XPelsPerMeter
    u32_(par_metre, &mut octets); // bV5YPelsPerMeter
    u32_(0, &mut octets); // bV5ClrUsed
    u32_(0, &mut octets); // bV5ClrImportant
    u32_(0x00ff_0000, &mut octets); // bV5RedMask
    u32_(0x0000_ff00, &mut octets); // bV5GreenMask
    u32_(0x0000_00ff, &mut octets); // bV5BlueMask
    u32_(0xff00_0000, &mut octets); // bV5AlphaMask
    u32_(LCS_SRGB, &mut octets); // bV5CSType
    octets.extend_from_slice(&[0; 36]); // bV5Endpoints
    u32_(0, &mut octets); // bV5GammaRed
    u32_(0, &mut octets); // bV5GammaGreen
    u32_(0, &mut octets); // bV5GammaBlue
    u32_(LCS_GM_IMAGES, &mut octets); // bV5Intent
    u32_(0, &mut octets); // bV5ProfileData
    u32_(0, &mut octets); // bV5ProfileSize
    u32_(0, &mut octets); // bV5Reserved
    debug_assert_eq!(octets.len(), TAILLE_DE_L_EN_TETE as usize);

    let ligne = 4 * largeur as usize;
    for y in (0..hauteur as usize).rev() {
        for pixel in image.octets()[y * ligne..(y + 1) * ligne]
            .as_chunks::<4>()
            .0
        {
            octets.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    octets
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::Densite;

    fn dossier(nom: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("capture-craft-copie-{}-{nom}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn a(secondes: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secondes)
    }

    const JOUR: u64 = 24 * 60 * 60;

    /// Le fichier porte les octets mêmes du PNG posé, sous le nom de la capture : il ne peut
    /// montrer que l'image.
    #[test]
    fn le_fichier_de_la_copie_est_le_png_pose_sous_le_nom_de_la_capture() {
        let d = dossier("octets");
        let png = b"\x89PNG des octets quelconques".to_vec();
        let fichier = ecrire(&d, "2026-11-19 14.02.11 Safari.png", &png, a(1_000)).unwrap();
        assert_eq!(std::fs::read(&fichier).unwrap(), png);
        assert_eq!(
            fichier.file_name().unwrap(),
            "2026-11-19 14.02.11 Safari.png"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Deux copies au même instant, de la même capture, ne partagent pas un fichier : la
    /// seconde ne change pas ce que la première a posé.
    #[test]
    fn deux_copies_ne_partagent_jamais_un_fichier() {
        let d = dossier("deux");
        let premiere = ecrire(&d, "capture.png", b"premiere", a(1_000)).unwrap();
        let seconde = ecrire(&d, "capture.png", b"seconde", a(1_000)).unwrap();
        assert_ne!(premiere, seconde);
        assert_eq!(std::fs::read(&premiere).unwrap(), b"premiere");
        assert_eq!(std::fs::read(&seconde).unwrap(), b"seconde");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn le_nom_garde_son_dernier_element_et_finit_par_png() {
        assert_eq!(nom_de_fichier("Safari.png"), "Safari.png");
        assert_eq!(nom_de_fichier("Safari.PNG"), "Safari.PNG");
        assert_eq!(nom_de_fichier("Capture annotée"), "Capture annotée.png");
        assert_eq!(nom_de_fichier("../../ailleurs.png"), "ailleurs.png");
        assert_eq!(nom_de_fichier(""), NOM_PAR_DEFAUT);
    }

    /// Une copie de plus d'un jour s'efface ; une plus récente, celle qu'on vient de poser,
    /// et ce que le dossier contient d'autre restent.
    #[test]
    fn seules_les_copies_de_plus_d_un_jour_s_effacent() {
        let d = dossier("elaguer");
        let vieille = ecrire(&d, "a.png", b"a", a(10)).unwrap();
        let recente = ecrire(&d, "b.png", b"b", a(10 + JOUR)).unwrap();
        let posee = ecrire(&d, "c.png", b"c", a(20 + JOUR)).unwrap();
        let etranger = d.join("notes");
        std::fs::create_dir_all(&etranger).unwrap();

        elaguer(&d, &posee, a(20 + JOUR));

        assert!(!vieille.exists(), "la copie de plus d'un jour est restée");
        assert!(
            recente.exists(),
            "une copie de moins d'un jour s'est effacée"
        );
        assert!(posee.exists(), "la copie posée s'est effacée");
        assert!(
            etranger.exists(),
            "un dossier qui n'est pas une copie s'est effacé"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    /// La copie posée reste, même vieille : on peut la coller des jours plus tard.
    #[test]
    fn la_copie_posee_ne_s_efface_jamais() {
        let d = dossier("posee");
        let posee = ecrire(&d, "a.png", b"a", a(10)).unwrap();
        elaguer(&d, &posee, a(10 + 3 * JOUR));
        assert!(posee.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Le `CF_DIBV5` : l'en-tête que lit Windows, les pixels en BGRA de bas en haut, et la
    /// densité de l'image.
    #[test]
    fn le_dibv5_est_en_bgra_de_bas_en_haut_et_dit_la_densite() {
        // 2 × 2 : en haut rouge puis vert, en bas bleu puis blanc à moitié transparent.
        let image = ImageRvba::new(
            2,
            2,
            vec![
                255, 0, 0, 255, 0, 255, 0, 255, //
                0, 0, 255, 255, 255, 255, 255, 128,
            ],
        )
        .unwrap()
        .avec_densite(Densite::depuis_ppp(144.0));
        let dib = dibv5(&image);
        let u32_a = |i: usize| u32::from_le_bytes(dib[i..i + 4].try_into().unwrap());
        let i32_a = |i: usize| i32::from_le_bytes(dib[i..i + 4].try_into().unwrap());

        assert_eq!(dib.len(), 124 + 16);
        assert_eq!(u32_a(0), 124, "bV5Size");
        assert_eq!((i32_a(4), i32_a(8)), (2, 2), "bV5Width, bV5Height");
        assert_eq!(&dib[12..16], &[1, 0, 32, 0], "bV5Planes, bV5BitCount");
        assert_eq!(u32_a(16), 3, "bV5Compression : BI_BITFIELDS");
        assert_eq!(
            (u32_a(24), u32_a(28)),
            (5669, 5669),
            "la densité, en pixels par mètre"
        );
        assert_eq!(
            [u32_a(40), u32_a(44), u32_a(48), u32_a(52)],
            [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000],
            "les masques"
        );
        assert_eq!(u32_a(56), 0x7352_4742, "bV5CSType : sRGB");
        assert_eq!(
            &dib[124..],
            &[
                255, 0, 0, 255, 255, 255, 255, 128, // la ligne du bas d'abord : bleu, blanc
                0, 0, 255, 255, 0, 255, 0, 255, // puis celle du haut : rouge, vert
            ]
        );
    }

    #[test]
    fn sans_densite_le_dibv5_n_en_dit_pas() {
        let image = ImageRvba::new(1, 1, vec![1, 2, 3, 4]).unwrap();
        let dib = dibv5(&image);
        assert_eq!(&dib[24..32], &[0; 8]);
    }
}
