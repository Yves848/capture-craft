//! L'enregistrement d'une région de l'écran, en GIF ou en vidéo — issue #317, ADR 0086.
//!
//! ```text
//! source (par système) ── images, son ──▶ dépôt ──▶ fil d'encodage ──▶ fichier provisoire
//!                                                                          │ complet
//!                                                                          ▼
//!                                                                    bibliothèque
//! ```
//!
//! Un seul encodeur pour les trois systèmes : ce que l'un écrit, les autres l'écrivent aussi, et
//! les essais le relisent partout.

pub mod commandes;
mod contour;
mod depot;
mod disque;
mod gif;
mod images;
mod mp4;
mod rayon;
mod session;
mod son;
pub mod source;

pub use gif::Lecteur;
#[cfg(test)]
pub use rayon::essai;
pub use rayon::{
    Range, apercu, balayer, copier, format_de, jeter, legende, lister, relire, verifier,
};
pub use session::{Avancement, Fini, Session};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Format {
    #[default]
    Gif,
    Mp4,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Gif => "gif",
            Format::Mp4 => "mp4",
        }
    }
}

/// Les cadences qu'on propose pour un GIF, en images par seconde.
pub const CADENCES_DU_GIF: [u32; 5] = [5, 10, 15, 20, 25];
/// Les largeurs qu'on lui propose, en pixels ; aucune ne l'agrandit.
pub const LARGEURS_DU_GIF: [u32; 4] = [480, 640, 960, 1280];
/// Une vidéo suit l'écran à trente images par seconde au plus.
const CADENCE_DE_LA_VIDEO: u32 = 30;

/// Ce qu'on choisit avant d'enregistrer. Gardé d'un enregistrement à l'autre tant que
/// l'application tourne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reglages {
    pub format: Format,
    /// Images par seconde, au plus : rien ne s'écrit quand rien ne bouge.
    pub cadence: u32,
    /// La plus grande largeur, en pixels ; `None` : celle de la région.
    pub largeur: Option<u32>,
    /// Le son du bureau, pour une vidéo.
    pub son: bool,
}

/// Les réglages des deux formats, tels qu'on les a laissés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub cadence_du_gif: u32,
    pub largeur_du_gif: Option<u32>,
    pub son: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            cadence_du_gif: 15,
            largeur_du_gif: Some(1280),
            son: false,
        }
    }
}

impl Preferences {
    pub fn pour(&self, format: Format) -> Reglages {
        match format {
            Format::Gif => Reglages {
                format,
                cadence: self.cadence_du_gif,
                largeur: self.largeur_du_gif,
                son: false,
            },
            Format::Mp4 => Reglages {
                format,
                cadence: CADENCE_DE_LA_VIDEO,
                largeur: None,
                son: self.son,
            },
        }
    }
}
