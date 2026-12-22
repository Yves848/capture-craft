//! Le chemin est résolu comme pour l'extraction OCR. Un original de
//! bibliothèque est toujours remplacé par le document qui le protège.
use super::resoudre_source;
use ccraft_coeur::{Document, OrigineChargee, synthese::*};
use std::{fs, path::Path};
pub fn charger(f: &Path) -> Result<Prise, Refus> {
    let f = resoudre_source(f).map_err(|_| Refus::Source)?;
    let lire = |p: &Path| fs::read(p).map_err(|_| Refus::Source);
    if f.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        let d = Document::lire(&fs::read_to_string(&f).map_err(|_| Refus::Source)?)
            .map_err(|_| Refus::Source)?;
        let png = lire(&f.parent().ok_or(Refus::Source)?.join(&d.origine.fichier))?;
        let o = OrigineChargee::charger(&d.origine, &png).map_err(|_| Refus::Source)?;
        Prise::document(&d, &o)
    } else if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        Prise::png(&lire(&f)?)
    } else {
        Err(Refus::Source)
    }
}
pub fn lire(f: &Path) -> Result<Vec<u8>, Refus> {
    if fs::metadata(f).map_err(|_| Refus::Format)?.len() > 16 * 1024 * 1024 {
        return Err(Refus::Limite);
    }
    fs::read(f).map_err(|_| Refus::Format)
}
pub fn lot(dossier: &Path, images: &[Vec<u8>]) -> Result<(), Refus> {
    let mut crees = vec![];
    for (i, png) in images.iter().enumerate() {
        let f = dossier.join(format!("extrait-{:03}.png", i + 1));
        if crate::studio::disque::ecrire(&f, png).is_err() {
            for p in crees {
                let _ = fs::remove_file(p);
            }
            return Err(Refus::Destination);
        }
        crees.push(f);
    }
    Ok(())
}
