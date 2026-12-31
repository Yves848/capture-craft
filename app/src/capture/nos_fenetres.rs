//! Nos propres fenêtres devant la capture (issue #78, ADR 0056).
//!
//! L'éditeur, la bibliothèque et les réglages se capturent comme les fenêtres de n'importe
//! quelle application. L'accueil, les vignettes, les épingles et les fenêtres de sélection,
//! non : ce sont les outils de la capture, et la chaîne les cache avant de figer les écrans.
//!
//! Les unes se distinguent des autres par leur titre, le seul signe que les trois systèmes
//! donnent. On reconnaît celles qui n'entrent **pas** dans l'image, dont les titres
//! se composent ici, plutôt que les autres : sous macOS, l'éditeur porte le nom de son
//! document, que rien ne distingue — il aurait disparu des captures sans rien dire.

use std::fmt::Display;

/// Le titre de la fenêtre principale, l'accueil. Celui d'une capture ouverte dans l'éditeur
/// ne s'y confond pas : il garde l'extension de son fichier.
pub const ACCUEIL: &str = "Capture-Craft";

/// Une fenêtre qui sert à capturer, et n'entre dans aucune capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ephemere {
    Vignette,
    Epingle,
    Selection,
    /// Le menu d'une vignette ou d'une épingle, sous Linux (ADR 0057).
    Menu,
    /// Les commandes flottantes d'une épingle de l'atelier.
    Palette,
    /// Les commandes d'un enregistrement (issue #317).
    Panneau,
}

impl Ephemere {
    const TOUTES: [Ephemere; 6] = [
        Ephemere::Vignette,
        Ephemere::Epingle,
        Ephemere::Selection,
        Ephemere::Menu,
        Ephemere::Palette,
        Ephemere::Panneau,
    ];

    /// Le début de son titre, et des identifiants de son menu.
    pub const fn prefixe(self) -> &'static str {
        match self {
            Ephemere::Vignette => "capture-craft-vignette",
            Ephemere::Epingle => "capture-craft-epingle",
            Ephemere::Selection => "capture-craft-selection",
            Ephemere::Menu => "capture-craft-menu",
            Ephemere::Palette => "capture-craft-palette",
            Ephemere::Panneau => "capture-craft-enregistrement",
        }
    }

    /// Le titre de celle qui porte ce numéro.
    pub fn titre(self, numero: impl Display) -> String {
        format!("{}-{numero}", self.prefixe())
    }
}

/// Le titre d'une de nos fenêtres est-il celui d'une fenêtre qui n'entre dans aucune capture ?
///
/// Le titre entier, numéro compris : un document nommé `capture-craft-vignette-3.png`, ouvert
/// dans l'éditeur, n'en est pas une.
pub fn est_ephemere(titre: &str) -> bool {
    titre == ACCUEIL
        || Ephemere::TOUTES.iter().any(|e| {
            titre
                .strip_prefix(e.prefixe())
                .and_then(|reste| reste.strip_prefix('-'))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|o| o.is_ascii_digit()))
        })
}

/// Cette fenêtre se choisit-elle, et dit-elle la provenance d'une capture ? Celles des autres
/// applications, toujours ; les nôtres, si elles ont un titre et ne sont pas éphémères.
pub fn se_choisit(a_nous: bool, titre: Option<&str>) -> bool {
    !a_nous || titre.is_some_and(|t| !est_ephemere(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appli::Appli;
    use crate::gestionnaire::Gestionnaire;
    use crate::reglages::FenetreDesReglages;

    /// L'éditeur, la bibliothèque et les réglages se choisissent, par le titre même que leur
    /// donne leur constructeur.
    #[test]
    fn nos_fenetres_de_travail_se_choisissent() {
        for fenetre in [
            Appli::fenetre(),
            Gestionnaire::fenetre(),
            FenetreDesReglages::fenetre(),
        ] {
            let titre = fenetre.title.expect("une fenêtre de travail a un titre");
            assert!(
                se_choisit(true, Some(&titre)),
                "« {titre} » ne se choisit pas"
            );
        }
    }

    /// Sous macOS, l'éditeur porte le nom de son document, quel qu'il soit.
    #[test]
    fn l_editeur_se_choisit_sous_le_nom_de_son_document() {
        for nom in [
            "2026-12-18 14.30.12 Firefox.png",
            "Capture-Craft.png",
            "capture-craft-vignette-3.png",
            "capture-craft-selection-.png",
        ] {
            assert!(se_choisit(true, Some(nom)), "« {nom} » ne se choisit pas");
        }
    }

    #[test]
    fn ce_qui_sert_a_capturer_ne_se_choisit_pas() {
        let mut titres = vec![ACCUEIL.to_string()];
        titres.extend(
            Ephemere::TOUTES
                .iter()
                .flat_map(|e| [e.titre(0), e.titre(127)]),
        );
        for titre in titres {
            assert!(est_ephemere(&titre), "« {titre} » entrerait dans l'image");
            assert!(!se_choisit(true, Some(&titre)), "« {titre} » se choisit");
        }
        assert!(
            !se_choisit(true, None),
            "une fenêtre à nous sans titre se choisit"
        );
    }

    /// Une autre application nomme ses fenêtres comme elle veut.
    #[test]
    fn les_fenetres_des_autres_se_choisissent_toujours() {
        for titre in [None, Some(ACCUEIL), Some("capture-craft-vignette-1")] {
            assert!(se_choisit(false, titre));
        }
    }
}
