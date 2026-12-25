//! Les deux interfaces appliquent les mêmes refus aux fichiers de travail.
//! Aucun chemin n'entre dans un bilan. Le cœur ne lit pas le disque.
use ccraft_coeur::{Document, ImageRvba, OrigineChargee, encoder_png, studio::*};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
pub fn charger(f: &Path) -> Result<Source, Incident> {
    let f = fs::canonicalize(crate::catalogue::resoudre(f)).map_err(|_| Incident::Source)?;
    let lire = |p: &Path| fs::read(p).map_err(|_| Incident::Source);
    if f.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        let d = Document::lire(&fs::read_to_string(&f).map_err(|_| Incident::Source)?)
            .map_err(|_| Incident::Source)?;
        let png = lire(&f.parent().ok_or(Incident::Source)?.join(&d.origine.fichier))?;
        let o = OrigineChargee::charger(&d.origine, &png).map_err(|_| Incident::Changement)?;
        return Source::document(&d, &o);
    }
    if !f.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))
        || f.components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
    {
        return Err(Incident::Protection);
    }
    if let Ok(texte) = fs::read_to_string(f.with_extension("json")) {
        let d = Document::lire(&texte).map_err(|_| Incident::Protection)?;
        if fs::canonicalize(f.parent().ok_or(Incident::Source)?.join(d.origine.fichier))
            .is_ok_and(|p| p == f)
        {
            return Err(Incident::Protection);
        }
    }
    Source::png(&lire(&f)?)
}
pub fn charger_tout(c: &Composition, racine: &Path) -> Images {
    c.ressources
        .iter()
        .filter_map(|r| {
            if r.chemin.as_os_str().is_empty() {
                return None;
            }
            let f = racine.join(&r.chemin);
            let image = charger(&f).or_else(|e| match e {
                // Un PNG annoté depuis qu'on l'a lié est l'origine de son document. Il est là,
                // mais il a changé : le rendu protégé du document le dit par son empreinte.
                Incident::Protection => charger(&f.with_extension("json")),
                e => Err(e),
            });
            Some((r.id, Arc::new(image.ok()?)))
        })
        .collect()
}
fn occupe(f: &Path, png: &[u8]) -> Result<bool, Incident> {
    match fs::symlink_metadata(f) {
        Ok(m)
            if m.is_file()
                && m.len() == png.len() as u64
                && fs::read(f).is_ok_and(|s| s == png) =>
        {
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(Incident::Destination),
    }
}
pub fn ecrire(f: &Path, octets: &[u8]) -> Result<(), Incident> {
    let mut op = fs::OpenOptions::new();
    op.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        op.mode(0o600);
    }
    let mut flux = op.open(f).map_err(|_| Incident::Destination)?;
    if flux
        .write_all(octets)
        .and_then(|_| crate::disque::forcer(&flux))
        .is_err()
    {
        drop(flux);
        let _ = fs::remove_file(f);
        return Err(Incident::Destination);
    }
    Ok(())
}
fn deposer(f: &Path, png: &[u8]) -> Result<(), Incident> {
    if occupe(f, png)? {
        return Ok(());
    }
    let temporaire = f.with_extension(format!(
        "part-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_nanos())
    ));
    ecrire(&temporaire, png)?;
    // Un lien neuf échoue même si une autre application a pris le
    // nom pendant l'encodage. Aucun renommage ne remplace un livrable.
    let resultat = fs::hard_link(&temporaire, f).map_err(|_| Incident::Destination);
    let _ = fs::remove_file(temporaire);
    resultat
}
pub fn ouvrir(f: &Path) -> Result<(Projet, PathBuf), Incident> {
    let f = fs::canonicalize(f).map_err(|_| Incident::Source)?;
    let p = Projet::lire(&fs::read_to_string(&f).map_err(|_| Incident::Source)?)
        .ok_or(Incident::Format)?;
    Ok((p, f.parent().ok_or(Incident::Source)?.to_owned()))
}
pub fn executer(
    s: &Composition,
    images: &Images,
    cles: &[Cle],
    sortie: Option<&Path>,
    partiel: bool,
    mut autoriser: impl FnMut(&ImageRvba) -> Result<(), Incident>,
) -> Vec<Sortie> {
    let mut lot = preparer_lot(s, images, cles, |nom, png| match sortie {
        Some(d) => {
            let fichier = d.join(nom);
            match fs::symlink_metadata(&fichier) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
                Ok(m)
                    if m.is_file()
                        && m.len() <= 128 * 1024 * 1024
                        && fs::read(&fichier)
                            .is_ok_and(|v| ccraft_coeur::empreinte_sha256(&v) == png) =>
                {
                    Ok(true)
                }
                _ => Err(Incident::Destination),
            }
        }
        None => Ok(false),
    });
    let Some(d) = sortie else { return lot };
    if code(&lot) != 0 && !partiel {
        return lot;
    }
    if !lot.iter().any(|e| e.etat == Etat::Pret) {
        return lot;
    }
    if (!d.exists() && fs::create_dir(d).is_err())
        || !fs::symlink_metadata(d).is_ok_and(|m| m.is_dir())
    {
        for e in lot.iter_mut().filter(|e| e.etat == Etat::Pret) {
            e.etat = Etat::Echec;
            e.motifs.push(Incident::Destination);
            e.fichier = None;
        }
        return lot;
    }
    for e in lot.iter_mut().filter(|e| e.etat == Etat::Pret) {
        let mut deposer_un = || {
            let nom = e.fichier.as_ref().ok_or(Incident::Format)?;
            let (_, image) = s.sortie(&e.cle, images);
            let image = image.ok_or(Incident::Changement)?;
            autoriser(&image)?;
            deposer(
                &d.join(nom),
                &encoder_png(&image).map_err(|_| Incident::Format)?,
            )
        };
        match deposer_un() {
            Ok(()) => e.etat = Etat::Ecrit,
            Err(echec) => {
                e.motifs.push(echec);
                e.etat = Etat::Echec;
                e.fichier = None;
                if !partiel || echec == Incident::Interrompu {
                    break;
                }
            }
        }
    }
    lot
}
