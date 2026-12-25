//! Le texte d'une image, par `Windows.Media.Ocr` — ADR 0039.
//!
//! Écrit et contrôlé en types sous Linux : ses essais tournent sur un PC, avec `--ignored`.
//!
//! Windows ne reconnaît que les langues dont la reconnaissance optique est installée, une à
//! une, avec la langue. Il ne détecte pas la langue d'un texte : sans langue choisie, il
//! prend la première des langues de l'utilisateur qu'il sait lire. Une langue choisie qu'il
//! ne lit pas, ou aucune langue de l'utilisateur, se dit avec celles qu'il lit (spécification,
//! § 5.5) : sans cela, il rendrait un texte vide, ou du charabia.
//!
//! `OcrLine` n'a pas de cadre : celui d'une ligne est l'union de ceux de ses mots, qu'elle
//! rend aussi un à un — ce que le masquage assisté masque (issue #62).

use ccraft_coeur::{ImageRvba, LigneLue, MotLu};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

use super::langue_de;
use crate::capture::geometrie::reduire;
use crate::langue::tr;

fn echec(e: windows::core::Error) -> String {
    (tr().lecture.moteur_en_echec)(&e.message())
}

/// Les langues que Windows sait lire, et leur étiquette : `fr-FR`, `en-US`.
fn langues_lues() -> Result<Vec<(Language, String)>, String> {
    let langues = OcrEngine::AvailableRecognizerLanguages().map_err(echec)?;
    let mut lues = Vec::new();
    for langue in &langues {
        let etiquette = langue.LanguageTag().map_err(echec)?.to_string();
        lues.push((langue, etiquette));
    }
    Ok(lues)
}

fn moteur(langue: Option<&str>) -> Result<OcrEngine, String> {
    let lues = langues_lues()?;
    let liste = || {
        let etiquettes: Vec<&str> = lues.iter().map(|(_, e)| e.as_str()).collect();
        if etiquettes.is_empty() {
            tr().lecture.aucune.to_owned()
        } else {
            etiquettes.join(", ")
        }
    };
    match langue {
        Some(code) => {
            let Some((choisie, _)) = lues.iter().find(|(_, e)| langue_de(e) == code) else {
                return Err((tr().lecture.langue_absente_windows)(code, &liste()));
            };
            OcrEngine::TryCreateFromLanguage(choisie)
                .map_err(|_| (tr().lecture.langue_absente_windows)(code, &liste()))
        }
        // Rendu nul quand aucune langue de l'utilisateur ne se lit : windows-rs en fait une
        // erreur.
        None => OcrEngine::TryCreateFromUserProfileLanguages()
            .map_err(|_| (tr().lecture.aucune_langue_du_profil)(&liste())),
    }
}

pub fn reconnaitre(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    let moteur = moteur(langue)?;
    // Le moteur refuse une image plus grande que sa limite : on la réduit, et les cadres
    // reviennent aux pixels de l'image d'origine.
    let limite = OcrEngine::MaxImageDimension().map_err(echec)?;
    let lue = reduire(image, limite);
    let echelle = f64::from(image.largeur()) / f64::from(lue.largeur().max(1));
    let mut bgra = lue.octets().to_vec();
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let ecrivain = DataWriter::new().map_err(echec)?;
    ecrivain.WriteBytes(&bgra).map_err(echec)?;
    let tampon = ecrivain.DetachBuffer().map_err(echec)?;
    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &tampon,
        BitmapPixelFormat::Bgra8,
        lue.largeur() as i32,
        lue.hauteur() as i32,
        BitmapAlphaMode::Ignore,
    )
    .map_err(echec)?;
    let resultat = moteur
        .RecognizeAsync(&bitmap)
        .map_err(echec)?
        .join()
        .map_err(echec)?;
    let mut lignes = Vec::new();
    for ligne in &resultat.Lines().map_err(echec)? {
        let texte = ligne.Text().map_err(echec)?.to_string();
        let en_pixels = |[x0, y0, x1, y1]: [f64; 4]| {
            [
                (x0 * echelle) as f32,
                (y0 * echelle) as f32,
                ((x1 - x0) * echelle) as f32,
                ((y1 - y0) * echelle) as f32,
            ]
        };
        let mut cadre: Option<[f64; 4]> = None;
        let mut mots = Vec::new();
        for mot in &ligne.Words().map_err(echec)? {
            let r = mot.BoundingRect().map_err(echec)?;
            let (x0, y0) = (f64::from(r.X), f64::from(r.Y));
            let (x1, y1) = (x0 + f64::from(r.Width), y0 + f64::from(r.Height));
            cadre = Some(match cadre {
                None => [x0, y0, x1, y1],
                Some(c) => [c[0].min(x0), c[1].min(y0), c[2].max(x1), c[3].max(y1)],
            });
            mots.push(MotLu {
                confiance: None,
                texte: mot.Text().map_err(echec)?.to_string(),
                cadre: en_pixels([x0, y0, x1, y1]),
            });
        }
        lignes.push(LigneLue {
            texte,
            cadre: en_pixels(cadre.unwrap_or_default()),
            mots,
        });
    }
    Ok(lignes)
}
