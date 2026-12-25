//! Le modèle ne sait sérialiser que des rectangles et leurs réglages. Les PNG,
//! eux, sont des extraits de la sélection courante sans accès à son historique.
use super::{Montage, Source, refus};
use crate::{configuration::Tampon, langue::tr, textes::deux_points};
use ccraft_coeur::{encoder_png, multizone::MAX_ZONES, nom_de_projet};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Modele {
    version: u8,
    tailles: Vec<[u32; 2]>,
    montage: Montage,
}

fn verifier(nom: &str) -> Result<(), String> {
    if nom_de_projet(nom).as_deref() != Some(nom) || nom.chars().count() > 60 {
        return Err(tr().multizone.nom_invalide.into());
    }
    Ok(())
}

pub(super) fn dossier() -> Result<PathBuf, String> {
    Ok(crate::configuration::fichier_du_systeme()?.with_file_name("multizone"))
}

pub(super) fn liste(base: &Path) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(base) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(deux_points(base.display(), e)),
    };
    let mut noms = Vec::new();
    for e in entries {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|s| s == "json")
            && let Some(nom) = p.file_stem().and_then(|n| n.to_str())
            && verifier(nom).is_ok()
            && !p.is_symlink()
            && p.is_file()
        {
            noms.push(nom.to_string());
        }
    }
    noms.sort();
    Ok(noms)
}

fn ecrire(p: &Path, octets: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut fichier = options.open(p).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            deux_points(p.display(), tr().multizone.existe)
        } else {
            deux_points(p.display(), e)
        }
    })?;
    fichier
        .write_all(octets)
        .and_then(|()| crate::disque::forcer(&fichier))
        .map_err(|e| deux_points(p.display(), e))
}

pub(super) fn sauver(
    base: &Path,
    nom: &str,
    montage: &Montage,
    sources: &[Source],
) -> Result<(), String> {
    verifier(nom)?;
    montage.plan(&super::ecrans(sources)).map_err(refus)?;
    let modele = Modele {
        version: 1,
        tailles: sources.iter().map(Source::taille).collect(),
        montage: montage.clone(),
    };
    let octets = serde_json::to_vec_pretty(&modele).map_err(|e| e.to_string())?;
    fs::create_dir_all(base).map_err(|e| deux_points(base.display(), e))?;
    ecrire(&base.join(format!("{nom}.json")), &octets)
}

pub(super) fn charger(base: &Path, nom: &str, sources: &[Source]) -> Result<Montage, String> {
    verifier(nom)?;
    let p = base.join(format!("{nom}.json"));
    let t = &tr().multizone;
    if p.is_symlink() || !p.is_file() {
        return Err(t.invalide.into());
    }
    let mut contenu = Vec::new();
    fs::File::open(&p)
        .and_then(|f| f.take(65537).read_to_end(&mut contenu))
        .map_err(|e| deux_points(p.display(), e))?;
    if contenu.len() > 65536 {
        return Err(t.invalide.into());
    }
    let Modele {
        version,
        tailles,
        mut montage,
    } = serde_json::from_slice(&contenu).map_err(|_| t.invalide)?;
    if version != 1 || !(1..=MAX_ZONES).contains(&montage.zones.len()) {
        return Err(t.invalide.into());
    }
    for zone in &mut montage.zones {
        let [w, h] = *tailles.get(zone.ecran).ok_or(t.invalide)?;
        let [l, b] = sources.get(zone.ecran).ok_or(t.introuvable)?.taille();
        let r = &mut zone.rect;
        let axe = |p: u32, n: u32, ancien: u32, actuel: u32| {
            if n == 0 || p.checked_add(n).is_none_or(|fin| fin > ancien) {
                return Err(t.invalide);
            }
            let facteur = actuel as f64 / ancien as f64;
            let debut = ((p as f64 * facteur).round() as u32).min(actuel - 1);
            let fin = (((p + n) as f64 * facteur).round() as u32).clamp(debut + 1, actuel);
            Ok((debut, fin - debut))
        };
        (r.x, r.largeur) = axe(r.x, r.largeur, w, l)?;
        (r.y, r.hauteur) = axe(r.y, r.hauteur, h, b)?;
    }
    montage.plan(&super::ecrans(sources)).map_err(refus)?;
    Ok(montage)
}

pub(super) fn exporter(
    base: &Path,
    nom: &str,
    m: &Montage,
    sources: &[Source],
    tampon: &Tampon,
) -> Result<(), String> {
    let t = &tr().multizone;
    verifier(nom)?;
    if !base.is_absolute() || !base.is_dir() {
        return Err(t.chemin.into());
    }
    if tampon.alerte() {
        return Err(tampon
            .note()
            .unwrap_or_else(|| tr().partage.impossible.into()));
    }
    if !(1..=MAX_ZONES).contains(&m.zones.len()) {
        return Err(t.erreur.into());
    }
    let ecrans = super::ecrans(sources);
    let mut lot = Vec::new();
    for (i, z) in m.zones.iter().enumerate() {
        let chemin = base.join(format!("{nom}-{:02}.png", i + 1));
        if chemin.symlink_metadata().is_ok() {
            return Err(deux_points(chemin.display(), t.existe));
        }
        let piece = Montage {
            zones: vec![*z],
            ..Default::default()
        };
        piece.plan(&ecrans).map_err(refus)?;
        lot.push((chemin, piece));
    }
    // Vérification complète d'abord, puis une seule image à la fois en mémoire.
    // create_new protège aussi du fichier apparu entre la vérification et l'écriture.
    for (chemin, piece) in lot {
        let image = piece
            .plan(&ecrans)
            .and_then(|p| p.rendre(None))
            .map_err(refus)?;
        let octets = encoder_png(&tampon.poser(&image)?).map_err(|e| e.to_string())?;
        ecrire(&chemin, &octets)?;
    }
    Ok(())
}
