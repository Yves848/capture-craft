//! D'où viennent les images et le son : chaque système a sa source.

#[cfg(any(test, not(any(target_os = "macos", windows))))]
mod factice;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_son;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_son;

#[cfg(not(target_os = "macos"))]
use super::depot::Depot;
use crate::capture::Ecran;
use ccraft_coeur::RectPx;

/// Ce qu'on enregistre : une région d'un écran.
#[derive(Clone, Debug)]
pub struct Cible {
    pub ecran: Ecran,
    /// Dans les pixels de l'image de l'écran.
    pub zone: RectPx,
    /// La taille de cette image.
    pub image: [u32; 2],
}

/// Ce que demande une source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demande {
    /// Images par seconde, au plus.
    pub cadence: u32,
    pub son: bool,
}

/// Pourquoi rien ne s'enregistre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refus {
    /// Le son demandé ne se capte pas ; l'image, elle, le peut : on le dit avant de commencer.
    Son(String),
    Image(String),
}

/// Une source ouverte : la lâcher l'arrête.
pub struct Flux(#[allow(dead_code)] Vec<Box<dyn std::any::Any + Send>>);

impl Flux {
    fn de(parts: impl IntoIterator<Item = Box<dyn std::any::Any + Send>>) -> Flux {
        Flux(parts.into_iter().collect())
    }

    /// Un essai nourrit le dépôt lui-même.
    #[cfg(test)]
    pub fn vide() -> Flux {
        Flux::de([])
    }
}

#[cfg(test)]
pub use factice::ouvrir as factice;

/// Ouvre la source de ce système. Le son d'abord : s'il ne se capte pas, rien n'a commencé.
#[cfg(target_os = "linux")]
pub fn ouvrir(cible: &Cible, demande: Demande, depot: &Depot) -> Result<Flux, Refus> {
    if !crate::linux::hyprland::present() {
        return factice::ouvrir(cible, demande, depot);
    }
    let mut parts: Vec<Box<dyn std::any::Any + Send>> = Vec::new();
    if demande.son {
        parts.push(Box::new(linux_son::ouvrir(depot).map_err(Refus::Son)?));
    }
    let ecran = linux::moniteur(cible).map_err(Refus::Image)?;
    parts.push(Box::new(
        linux::ouvrir(&ecran, cible, demande.cadence, depot).map_err(Refus::Image)?,
    ));
    Ok(Flux::de(parts))
}

#[cfg(target_os = "macos")]
pub use macos::ouvrir;

#[cfg(windows)]
pub fn ouvrir(cible: &Cible, demande: Demande, depot: &Depot) -> Result<Flux, Refus> {
    let mut parts: Vec<Box<dyn std::any::Any + Send>> = Vec::new();
    if demande.son {
        parts.push(Box::new(windows_son::ouvrir(depot).map_err(Refus::Son)?));
    }
    parts.push(Box::new(
        windows::ouvrir(cible, demande.cadence, depot).map_err(Refus::Image)?,
    ));
    Ok(Flux::de(parts))
}

/// Un fil qui s'arrête quand on le lâche.
#[cfg(any(test, not(target_os = "macos")))]
struct Fil {
    arret: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fil: Option<std::thread::JoinHandle<()>>,
}

#[cfg(any(test, not(target_os = "macos")))]
impl Fil {
    /// `corps` reçoit de quoi savoir s'il doit s'arrêter ; il le lit au moins dix fois par
    /// seconde.
    fn lancer(
        nom: &str,
        corps: impl FnOnce(&dyn Fn() -> bool) + Send + 'static,
    ) -> Result<Fil, String> {
        use std::sync::atomic::{AtomicBool, Ordering};
        let arret = std::sync::Arc::new(AtomicBool::new(false));
        let vu = std::sync::Arc::clone(&arret);
        let fil = std::thread::Builder::new()
            .name(nom.into())
            .spawn(move || corps(&|| vu.load(Ordering::Acquire)))
            .map_err(|e| e.to_string())?;
        Ok(Fil {
            arret,
            fil: Some(fil),
        })
    }
}

#[cfg(any(test, not(target_os = "macos")))]
impl Drop for Fil {
    fn drop(&mut self) {
        self.arret.store(true, std::sync::atomic::Ordering::Release);
        if let Some(fil) = self.fil.take() {
            let _ = fil.join();
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::super::{Format, Reglages, Session};
    use super::*;
    use crate::capture::Placement;
    use std::time::{Duration, Instant};

    pub fn cible(zone: [u32; 4], image: [u32; 2]) -> Cible {
        let [x, y, largeur, hauteur] = zone;
        Cible {
            ecran: Ecran {
                rang: 0,
                nom: "essai".into(),
                cadre: Some([0.0, 0.0, f64::from(image[0]), f64::from(image[1])]),
                zone_utile: None,
                unite_par_point: 1.0,
                placement: Placement::Geometrie {
                    origine: [0.0, 0.0],
                    taille: [image[0] as f32, image[1] as f32],
                },
            },
            zone: RectPx {
                x,
                y,
                largeur,
                hauteur,
            },
            image,
        }
    }

    /// Le banc : un vrai enregistrement, sans l'interface. Il lit dans son environnement
    /// `BANC` — écran, échelle, transformation, x, y, largeur, hauteur, largeur et hauteur de
    /// l'image, format, son, secondes, fichier —, et se lance par `--ignored`.
    #[test]
    #[ignore = "demande un vrai écran : voir docs/enregistrement.md"]
    fn banc() {
        let banc = std::env::var("BANC").unwrap();
        let m: Vec<&str> = banc.split(',').collect();
        let n = |i: usize| m[i].parse::<u32>().unwrap();
        let cible = cible([n(3), n(4), n(5), n(6)], [n(7), n(8)]);
        let ecran = crate::linux::hyprland::Moniteur {
            id: 0,
            nom: m[0].into(),
            cadre: [0.0; 4],
            zone_utile: [0.0; 4],
            actif: true,
            espace: String::new(),
            special: None,
            pointeur_dessine: false,
            sans_carte: false,
            echelle: m[1].parse().unwrap(),
            transformation: m[2].parse().unwrap(),
        };
        let reglages = Reglages {
            format: if m[9] == "gif" {
                Format::Gif
            } else {
                Format::Mp4
            },
            cadence: 30,
            largeur: None,
            son: m[10] == "son",
        };
        let depot = Depot::default();
        let mut parts: Vec<Box<dyn std::any::Any + Send>> = Vec::new();
        if reglages.son {
            parts.push(Box::new(linux_son::ouvrir(&depot).unwrap()));
        }
        parts.push(Box::new(
            linux::ouvrir(&ecran, &cible, reglages.cadence, &depot).unwrap(),
        ));
        let fichier = std::path::PathBuf::from(m[12]);
        let _ = std::fs::remove_file(&fichier);
        let arrivee = fichier.clone();
        let mut session = Session::lancer(
            reglages,
            depot,
            Flux::de(parts),
            fichier.with_extension("part"),
            Box::new(move |p| {
                std::fs::rename(p, &arrivee).map_err(|e| e.to_string())?;
                Ok(arrivee)
            }),
            || {},
        )
        .unwrap();
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_secs(n(11).into()) {
            std::thread::sleep(Duration::from_secs(1));
            let memoire = std::fs::read_to_string("/proc/self/status").unwrap();
            let memoire = memoire.lines().find(|l| l.starts_with("VmRSS")).unwrap();
            println!("{:?} {memoire}", session.avancement());
        }
        session.arreter();
        let fini = session.attendre().unwrap().unwrap();
        println!("{:?} {} octets {:?}", fini.duree, fini.octets, fini.a_dire);
    }
}
