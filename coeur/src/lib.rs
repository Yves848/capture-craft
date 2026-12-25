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
//! - **un aplat ou une mosaïque ne lit pas l'image qu'il couvre** — aucun octet de l'image
//!   d'origine situé sous l'un d'eux n'influence l'image aplatie, pas même à travers une
//!   pixelisation posée avant ou après lui ; la pixelisation, seule, lit ce qu'elle couvre
//!   (module `masque`, ADR 0022) ;
//! - **rien ne se rend à moitié** — une annotation inconnue, une version plus récente, une
//!   image d'origine qui n'est pas celle du document : le rendu est refusé, jamais approché
//!   (ADR 0005).
//!
//! Un tampon ([`Annotation::Tampon`]) contient son dessin — vectoriel, ou une image PNG —, et
//! le document reste le seul à décrire ce qui se dessine (ADR 0042). [`detourer`] tire d'une
//! capture l'image d'un tampon, son fond rendu transparent.
//!
//! Le filigrane ([`Filigrane`]) se pose sur l'image aplatie, à sa sortie, et n'entre jamais
//! dans le document (ADR 0020) ; il se règle dans la [`Configuration`] (ADR 0019), comme les
//! thèmes de l'éditeur ([`Theme`], ADR 0046).
//!
//! Le cœur ne touche ni aux fichiers ni à l'écran : il travaille sur des octets et des
//! chaînes. Lire et écrire les fichiers revient à qui l'appelle.

pub mod actualisation;
mod alea;
mod assemblage;
mod base64;
mod bibliotheque;
mod boite;
mod bulle;
mod cadre;
mod chemin;
pub mod classement;
pub mod comparaison;
mod configuration;
mod couleur;
pub mod defilement;
mod detachement;
mod detourage;
pub mod diffusion;
mod document;
pub mod echelle;
mod erreur;
mod etape;
pub mod extraction;
mod filigrane;
mod fleche;
mod geometrie;
pub mod guide;
pub mod illustration;
mod image;
pub mod instant;
mod lecture;
mod lien;
mod loupe;
pub mod maquette;
mod masquage_assiste;
pub mod relecture;
pub use masquage_assiste::exemples;
mod masque;
pub mod mesures;
mod mode_operatoire;
mod modeles;
pub mod montage;
pub mod multizone;
mod ombre;
mod prereglage;
mod profils;
mod projecteur;
pub mod recette;
mod rendu;
pub mod studio;
pub mod synthese;
mod tampon;
mod texte;
mod theme;

pub use assemblage::{Accolement, Assemblage, Piece, Placement, accoler, placement};
pub use bibliotheque::{
    DOSSIER_DES_ORIGINAUX, Emplacement, Horodatage, TexteDeCapture, est_un_mois, est_un_projet,
    nom_d_application, nom_de_projet,
};
pub use cadre::{
    Bord, Bordure, COULEURS_MAX_DEGRADE, COULEURS_MIN_DEGRADE, Cadre, Cote, Degrade, Emprise,
    MESURE_MAX_CADRE, Ombre, Relief, Sens,
};
pub use configuration::{
    CadreDOffice, Configuration, CoteDeLaVignette, DELAI_DU_PRESSE_PAPIERS,
    DELAIS_DU_PRESSE_PAPIERS, FORMAT_CONFIGURATION, ModeDeMiseAJour, ReglageDeLaVignette,
    ReglageDuFiligrane, ReglageDuTexteReconnu, SortieDeLImage, StyleDuCadre, TailleDuCadre,
    VERSION_CONFIGURATION, est_un_code_de_langue,
};
pub use couleur::Couleur;
pub use detachement::Detachee;
pub use detourage::{Detourage, TOLERANCE_PAR_DEFAUT, decouper, detourer};
pub use document::{
    Alignement, Annotation, Document, FORMAT, FormeDeBulle, GRAIN_MIN_PIXELISATION,
    GROSSISSEMENT_MAX, GROSSISSEMENT_MIN, GenreMasque, Lien, ObjetAnnotation, Objets, Origine,
    Provenance, Queue, REPERES_MAX, ROTATION_MAX, Reperes, Silhouette, TAILLE_MAX_TEXTE, Trace,
    VERSION, ZoneMasque, empreinte_sha256,
};
pub use erreur::Erreur;
pub use etape::FormeEtape;
pub use filigrane::{
    ANGLE, Ancre, CARACTERES_MAX, COTE_MAX_LOGO, Disposition, ECART, Filigrane, FiligranePret,
    Hauteur, LIGNES_MAX, Logo, MARGE, OCTETS_MAX_LOGO, OPACITE, PIXELS, POURCENT,
};
pub use fleche::{ProfilDeFleche, trace_de_fleche};
pub use geometrie::{Point, PointPx, Rect, RectPx};
pub use image::{
    Avertissement, Densite, ImageLue, ImageRvba, decoder_png, encoder_png, ramener_a_1x,
};
pub use lecture::{LigneLue, MotLu, TexteReconnu, cadre_du_texte, lire_les_codes_qr};
pub use loupe::lentille;
pub use masquage_assiste::{Genre as GenreDeSecret, Proposition, deja_masquee, proposer};
pub use mode_operatoire::{
    ModeOperatoire, TEXTE_DU_MODE_OPERATOIRE, mode_operatoire, nom_du_dossier,
};
pub use modeles::{ENCREURS, Encreur, Tampon, encreur, icones, standards};
pub use prereglage::{
    Accord, Actions, FONCTION_MAX, LETTRES_STABLES, ModeDeCapture, Modificateur, NOM_MAX,
    PREREGLAGES_MAX, Prereglage, Touche, verifier as verifier_les_prereglages,
};
pub use profils::{
    CONFIDENTIEL, Outil, OuvertureApercu, PROFILS_MAX, Profil, Profils, ReglesPartage,
};
pub use rendu::{Aplatie, OrigineChargee, aplatir, aplatir_avec};
pub use tampon::{
    COTE_MAX_IMAGE, COTE_MAX_VECTEUR, Dessin, FormeDeTampon, ImageDeTampon, OCTETS_MAX_IMAGE,
    OPACITE_PLEINE, Vecteur, vignette,
};
pub use texte::{Graisse, INTER_BOLD, INTER_REGULAR};
pub use theme::{
    MotifDeMasque, NOM_MAX_DE_THEME, StyleDEtape, StyleDeBulle, StyleDeFleche, StyleDeLaLoupe,
    StyleDeSurligneur, StyleDeTexte, StyleDeTrait, StyleDuMasque, StyleDuProjecteur, StyleDuTampon,
    StyleDuTexte, THEME_PAR_DEFAUT, THEMES_MAX, Taille, Theme, meme_nom, nom_de_theme_refuse,
    verifier as verifier_les_themes,
};
