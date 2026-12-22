//! Même frontière de fichiers pour l'éditeur et la commande. Tout fichier
//! de sortie est créé exclusivement et ne remplace jamais une source.
use crate::studio::disque;
use ccraft_coeur::relecture::*;
use std::{fs, io::Read, path::Path};

pub fn identifiant() -> String {
    use std::hash::{BuildHasher, RandomState};
    let seed = RandomState::new();
    format!("{:016x}", seed.hash_one(std::time::SystemTime::now()))
}
pub fn nouveau(titre: String) -> Dossier {
    Dossier::nouveau(identifiant(), titre)
}
fn lire(p: &Path, max: usize) -> Bilan<Vec<u8>> {
    let f = fs::File::open(p).map_err(|_| Refus::Format)?;
    let mut b = Vec::new();
    f.take(max as u64 + 1)
        .read_to_end(&mut b)
        .map_err(|_| Refus::Format)?;
    if b.len() > max {
        return Err(Refus::Limite);
    }
    Ok(b)
}
pub fn ouvrir(p: &Path) -> Bilan<Dossier> {
    Dossier::lire(&lire(p, MAX_PROJET)?)
}
pub fn importer(d: &mut Dossier, p: &Path) -> Bilan<usize> {
    d.importer(&lire(p, MAX_RETOUR)?)
}
pub fn ecrire(p: &Path, b: &[u8]) -> Bilan<()> {
    disque::ecrire(p, b).map_err(|_| Refus::Destination)
}
pub fn rapport(p: &Path, d: &Dossier, visa: &str, en: bool) -> Bilan<()> {
    let fichiers = d.rapport(visa, en)?;
    fs::create_dir(p).map_err(|_| Refus::Destination)?;
    for (i, (nom, b)) in fichiers.iter().enumerate() {
        if let Err(e) = ecrire(&p.join(nom), b) {
            for (f, _) in &fichiers[..i] {
                let _ = fs::remove_file(p.join(f));
            }
            let _ = fs::remove_dir(p);
            return Err(e);
        }
    }
    Ok(())
}
