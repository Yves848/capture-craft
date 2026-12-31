//! La place qui reste sur le disque où s'écrit l'enregistrement.

use std::path::Path;

/// Les octets libres là où est `fichier`, si le système le dit.
#[cfg(unix)]
pub fn place_libre(fichier: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let chemin = std::ffi::CString::new(fichier.parent()?.as_os_str().as_bytes()).ok()?;
    let mut etat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `chemin` finit par un zéro, et `etat` n'est lu qu'une fois rempli.
    let etat = unsafe {
        if libc::statvfs(chemin.as_ptr(), etat.as_mut_ptr()) != 0 {
            return None;
        }
        etat.assume_init()
    };
    #[allow(clippy::unnecessary_cast)] // Leur largeur change d'un système à l'autre.
    Some((etat.f_bavail as u64).saturating_mul(etat.f_frsize as u64))
}

#[cfg(windows)]
pub fn place_libre(fichier: &Path) -> Option<u64> {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::HSTRING;
    let mut libre = 0;
    let dossier = HSTRING::from(fichier.parent()?.as_os_str());
    // SAFETY: les deux pointeurs vivent le temps de l'appel.
    unsafe { GetDiskFreeSpaceExW(&dossier, Some(&mut libre), None, None) }.ok()?;
    Some(libre)
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_disque_dit_sa_place() {
        let ici = std::env::temp_dir().join("absent.part");
        assert!(super::place_libre(&ici).is_some_and(|p| p > 0));
        let ailleurs = std::path::Path::new("/dossier/absent/du/disque");
        assert_eq!(super::place_libre(ailleurs), None);
    }
}
