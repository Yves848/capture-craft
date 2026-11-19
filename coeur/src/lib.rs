//! Le cœur de Capture-Craft : ce qui ne dépend d'aucun système d'exploitation.
//!
//! Un [`Document`] décrit une capture annotée — l'image d'origine, désignée et non
//! contenue, et la liste ordonnée de ses annotations. [`aplatir`] en tire l'image aplatie,
//! la seule forme sous laquelle une capture sort de l'outil (spécification, § 5.2).
//!
//! Trois propriétés tiennent ce code, et chacune a ses tests :
//!
//! - **un seul rendu** — l'éditeur affichera et l'export écrira ce que rend [`aplatir`],
//!   il n'existe pas d'autre dessin des annotations (ADR 0004) ;
//! - **un masque ne lit pas l'image qu'il couvre** — aucun octet de l'image d'origine situé
//!   sous un masque n'influence l'image aplatie (module `masque`) ;
//! - **rien ne se rend à moitié** — une annotation inconnue, une version plus récente, une
//!   image d'origine qui n'est pas celle du document : le rendu est refusé, jamais approché
//!   (ADR 0005).
//!
//! Le cœur ne touche ni aux fichiers ni à l'écran : il travaille sur des octets et des
//! chaînes. Lire et écrire les fichiers revient à qui l'appelle.

mod alea;
mod bibliotheque;
mod boite;
mod cadre;
mod couleur;
mod document;
mod erreur;
mod etape;
mod geometrie;
mod image;
mod masque;
mod rendu;
mod texte;

pub use bibliotheque::{DOSSIER_DES_ORIGINAUX, Emplacement, Horodatage, nom_d_application};
pub use cadre::{Bord, Bordure, Cadre, Cote, Emprise, MESURE_MAX_CADRE, Ombre, Relief};
pub use couleur::Couleur;
pub use document::{
    Annotation, Document, FORMAT, GenreMasque, Origine, Provenance, TAILLE_MAX_TEXTE, Trace,
    VERSION, empreinte_sha256,
};
pub use erreur::Erreur;
pub use etape::FormeEtape;
pub use geometrie::{Point, Rect, RectPx};
pub use image::{Avertissement, ImageLue, ImageRvba, decoder_png, encoder_png};
pub use rendu::{Aplatie, OrigineChargee, aplatir};
pub use texte::{Graisse, INTER_BOLD, INTER_REGULAR};
