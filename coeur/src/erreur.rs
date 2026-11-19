//! Les refus du cœur. Chacun nomme ce qui a été refusé : un échec se voit (spécification,
//! § 5.5), et un message qui ne dit pas quoi corriger ne se voit qu'à moitié.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Erreur {
    /// Le texte n'est pas du JSON, ou pas la description d'un document.
    Lecture(String),
    /// Le document vient d'une version du format que ce code ne connaît pas.
    VersionInconnue(u32),
    /// Le document se lit mais ce qu'il décrit ne se rend pas.
    DocumentInvalide(String),
    /// L'image fournie n'est pas l'image d'origine que le document désigne.
    OrigineDifferente(String),
    /// L'image ne se décode pas, ne s'encode pas, ou n'a pas de pixels.
    Image(String),
    /// Le filigrane décrit ne se dessine pas.
    Filigrane(String),
    /// Le fichier de configuration ne se lit pas, ou décrit ce que ce code ne connaît pas.
    Configuration(String),
}

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erreur::Lecture(m) => write!(f, "document illisible : {m}"),
            Erreur::VersionInconnue(v) => write!(
                f,
                "document en version {v} du format, inconnue de cet outil (il lit les versions 1 \
                 à {}) : il n'est pas rendu, plutôt que rendu sans ce que cette version y a \
                 ajouté",
                crate::VERSION
            ),
            Erreur::DocumentInvalide(m) => write!(f, "document invalide : {m}"),
            Erreur::OrigineDifferente(m) => write!(f, "image d'origine refusée : {m}"),
            Erreur::Image(m) => write!(f, "image : {m}"),
            Erreur::Filigrane(m) => write!(f, "filigrane : {m}"),
            Erreur::Configuration(m) => write!(f, "configuration illisible : {m}"),
        }
    }
}

impl std::error::Error for Erreur {}
