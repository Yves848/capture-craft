//! Écrire jusqu'au disque, et renommer malgré Windows — A-24. Commun à l'application et à
//! `ccraft` : ce que l'une sait écrire sur un NAS, l'autre aussi (issue #81).
//!
//! Les pannes gardées ici :
//!
//! - **le fichier vide sous le bon nom** : renommer un fichier que le système n'a pas encore
//!   écrit sur le disque, puis perdre le courant, laisse parfois un fichier vide ou faux à la
//!   place du bon, sans que rien ne l'ait dit. Le contenu est donc forcé avant le renommage ;
//! - **le volume qui ne sait pas forcer** : sous macOS, `File::sync_all` demande
//!   `F_FULLFSYNC`, qu'un volume réseau peut refuser. Le prendre pour un échec interdirait
//!   tout enregistrement dans une bibliothèque rangée sur un NAS : on se contente alors de ce
//!   que le volume sait faire. Un disque plein ou en panne, lui, reste un échec ;
//! - **le fichier tenu** : sous Windows, un antivirus, l'indexeur ou OneDrive ouvre un instant
//!   le fichier qu'on vient d'écrire, et le renommage est refusé. Il se retente, un court
//!   moment.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

/// Ce qu'on attend entre deux essais d'un renommage refusé : moins d'une seconde en tout,
/// l'interface attend avec nous.
const ATTENTES: [Duration; 5] = [
    Duration::from_millis(20),
    Duration::from_millis(50),
    Duration::from_millis(100),
    Duration::from_millis(200),
    Duration::from_millis(400),
];

/// Écrit `octets` dans `provisoire`, jusqu'au disque, puis lui donne le nom `chemin`. Un échec
/// laisse `chemin` tel qu'il était, et efface `provisoire`.
pub fn poser(provisoire: &Path, chemin: &Path, octets: &[u8]) -> io::Result<()> {
    poser_par(provisoire, chemin, octets, &forcer)
}

fn poser_par(
    provisoire: &Path,
    chemin: &Path,
    octets: &[u8],
    forcer: &dyn Fn(&File) -> io::Result<()>,
) -> io::Result<()> {
    ecrire_par(provisoire, octets, forcer)
        .and_then(|()| renommer(provisoire, chemin))
        .inspect_err(|_| {
            let _ = fs::remove_file(provisoire);
        })
}

/// Écrit un fichier neuf jusqu'au disque, sous son nom : pour un dossier qu'on renomme une
/// fois complet.
pub fn ecrire(fichier: &Path, octets: &[u8]) -> io::Result<()> {
    ecrire_par(fichier, octets, &forcer)
}

fn ecrire_par(
    fichier: &Path,
    octets: &[u8],
    forcer: &dyn Fn(&File) -> io::Result<()>,
) -> io::Result<()> {
    let mut fichier = File::create(fichier)?;
    fichier.write_all(octets)?;
    forcer(&fichier)
}

/// Renomme, en retentant un court moment quand Windows dit le fichier tenu.
pub fn renommer(de: &Path, vers: &Path) -> io::Result<()> {
    patienter(|| fs::rename(de, vers), tenu, &std::thread::sleep)
}

/// Force jusqu'au disque ce qui vient d'être écrit dans `fichier`, autant que son volume le sait
/// faire. À employer partout à la place de `File::sync_all`, qui prend ce refus pour un échec.
pub fn forcer(fichier: &File) -> io::Result<()> {
    forcer_par(|| fichier.sync_all(), || simplement(fichier))
}

fn forcer_par(
    entierement: impl Fn() -> io::Result<()>,
    simplement: impl Fn() -> io::Result<()>,
) -> io::Result<()> {
    match entierement() {
        Err(e) if pas_pour_ce_volume(&e) => match simplement() {
            Err(e) if pas_pour_ce_volume(&e) => Ok(()),
            autre => autre,
        },
        autre => autre,
    }
}

/// Ce que tout système de fichiers d'Unix connaît : `fsync`, sans vider le cache du disque.
#[cfg(unix)]
fn simplement(fichier: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    // SAFETY: le descripteur est celui d'un fichier ouvert, que `fichier` garde ouvert.
    match unsafe { libc::fsync(fichier.as_raw_fd()) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(not(unix))]
fn simplement(fichier: &File) -> io::Result<()> {
    fichier.sync_all()
}

/// Le volume ne sait pas faire ce qu'on lui demande — ce n'est pas un échec d'écriture.
fn pas_pour_ce_volume(erreur: &io::Error) -> bool {
    // `ENOTSUP` et `EOPNOTSUPP` ne font qu'un sous Linux, mais deux sous macOS, dont la
    // bibliothèque standard ne reconnaît que le second.
    #[cfg(unix)]
    let codes = [
        libc::ENOTSUP,
        libc::EOPNOTSUPP,
        libc::EINVAL,
        libc::ENOTTY,
        libc::ENOSYS,
    ];
    // ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED.
    #[cfg(not(unix))]
    let codes = [1, 50];
    erreur.raw_os_error().is_some_and(|c| codes.contains(&c))
}

/// Windows refuse parce qu'un autre programme tient le fichier : accès refusé, violation de
/// partage, violation de verrou. Ailleurs, un fichier ouvert se renomme.
fn tenu(erreur: &io::Error) -> bool {
    cfg!(windows) && matches!(erreur.raw_os_error(), Some(5 | 32 | 33))
}

/// Refait `geste` tant que `tenu` reconnaît son échec, en attendant de plus en plus. Rend le
/// dernier échec.
fn patienter(
    mut geste: impl FnMut() -> io::Result<()>,
    tenu: impl Fn(&io::Error) -> bool,
    attendre: &dyn Fn(Duration),
) -> io::Result<()> {
    for attente in ATTENTES {
        match geste() {
            Err(e) if tenu(&e) => attendre(attente),
            autre => return autre,
        }
    }
    geste()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;

    fn dossier(nom: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("capture-craft-disque-{}-{nom}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Le contenu est entier, et forcé, avant que le fichier prenne son nom : l'inverse
    /// laisserait, après une coupure, un fichier vide à la place du bon.
    #[test]
    fn le_contenu_est_force_avant_de_prendre_le_nom() {
        let d = dossier("ordre");
        let (provisoire, chemin) = (d.join("provisoire"), d.join("document"));
        fs::write(&chemin, "ancien").unwrap();
        let vu = RefCell::new(None);
        poser_par(&provisoire, &chemin, b"nouveau", &|_| {
            *vu.borrow_mut() = Some((
                fs::read_to_string(&provisoire).unwrap(),
                fs::read_to_string(&chemin).unwrap(),
            ));
            Ok(())
        })
        .unwrap();
        assert_eq!(
            vu.into_inner(),
            Some(("nouveau".into(), "ancien".into())),
            "forcé une fois écrit, et avant le renommage"
        );
        assert_eq!(fs::read_to_string(&chemin).unwrap(), "nouveau");
        assert!(!provisoire.exists());
        let _ = fs::remove_dir_all(&d);
    }

    /// Un disque qui échoue à l'instant d'écrire pour de bon : l'ancien reste, et l'échec se
    /// dit.
    #[test]
    fn un_disque_en_panne_laisse_l_ancien_fichier() {
        let d = dossier("panne");
        let (provisoire, chemin) = (d.join("provisoire"), d.join("document"));
        fs::write(&chemin, "ancien").unwrap();
        let erreur = poser_par(&provisoire, &chemin, b"nouveau", &|_| {
            Err(io::Error::other("disque en panne"))
        });
        assert!(erreur.is_err());
        assert_eq!(fs::read_to_string(&chemin).unwrap(), "ancien");
        assert!(!provisoire.exists());
        let _ = fs::remove_dir_all(&d);
    }

    /// Un volume réseau refuse `F_FULLFSYNC` : l'enregistrement se fait quand même, par
    /// `fsync`, ou sans lui si le volume l'ignore aussi. Une vraie panne reste un échec, dans
    /// les deux cas.
    #[test]
    fn un_volume_qui_ne_sait_pas_forcer_n_empeche_pas_d_enregistrer() {
        #[cfg(unix)]
        let (refus, panne) = (libc::ENOTSUP, libc::EIO);
        #[cfg(not(unix))]
        let (refus, panne) = (50, 1117);
        let erreur = |code| move || Err(io::Error::from_raw_os_error(code));
        let simples = Cell::new(0);
        let simple = || {
            simples.set(simples.get() + 1);
            Ok(())
        };
        assert!(forcer_par(|| Ok(()), simple).is_ok());
        assert_eq!(simples.get(), 0, "forcé entièrement, rien de plus");
        assert!(forcer_par(erreur(refus), simple).is_ok());
        assert_eq!(simples.get(), 1);
        assert!(forcer_par(erreur(refus), erreur(refus)).is_ok());
        assert!(forcer_par(erreur(refus), erreur(panne)).is_err());
        assert!(forcer_par(erreur(panne), simple).is_err());
        assert_eq!(simples.get(), 1, "une panne ne se retente pas autrement");
    }

    /// Tenu un instant, le geste se refait ; tenu toujours, il échoue, en moins d'une seconde.
    /// Un autre échec ne se retente pas.
    #[test]
    fn un_fichier_tenu_un_instant_se_retente() {
        let derouler = |echecs: usize, tenu: bool| {
            let (essais, attendu) = (Cell::new(0), Cell::new(Duration::ZERO));
            let resultat = patienter(
                || {
                    essais.set(essais.get() + 1);
                    if essais.get() <= echecs {
                        Err(io::Error::other("refusé"))
                    } else {
                        Ok(())
                    }
                },
                |_| tenu,
                &|duree| attendu.set(attendu.get() + duree),
            );
            (resultat.is_ok(), essais.get(), attendu.get())
        };
        assert_eq!(derouler(0, true), (true, 1, Duration::ZERO));
        assert_eq!(derouler(2, true), (true, 3, Duration::from_millis(70)));
        assert_eq!(derouler(2, false), (false, 1, Duration::ZERO));
        let (reussi, essais, attendu) = derouler(usize::MAX, true);
        assert!(!reussi);
        assert_eq!(essais, ATTENTES.len() + 1);
        assert!(attendu < Duration::from_secs(1), "{attendu:?}");
    }

    /// Le vrai cas de Windows : un autre programme a ouvert le fichier sans permettre qu'on le
    /// déplace, et le lâche un instant après.
    #[cfg(windows)]
    #[test]
    fn sous_windows_un_fichier_lache_a_temps_se_renomme() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        let d = dossier("tenu");
        let (de, vers) = (d.join("provisoire"), d.join("document"));
        for cible_tenue in [false, true] {
            fs::write(&de, "nouveau").unwrap();
            fs::write(&vers, "ancien").unwrap();
            let tenu = fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(if cible_tenue { &vers } else { &de })
                .unwrap();
            assert!(fs::rename(&de, &vers).is_err(), "le fichier est bien tenu");
            let lacher = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(120));
                drop(tenu);
            });
            renommer(&de, &vers).unwrap();
            lacher.join().unwrap();
            assert_eq!(fs::read_to_string(&vers).unwrap(), "nouveau");
        }
        let _ = fs::remove_dir_all(&d);
    }
}
