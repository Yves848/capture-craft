//! La langue de l'interface — issue #27, ADR 0025.
//!
//! Elle se décide une fois, au lancement : le choix des réglages, sinon la première langue du
//! système que l'application parle, sinon l'anglais. Elle ne change plus ensuite. macOS
//! traduit lui-même une part du chrome — le menu de la barre d'outils, celui des champs de
//! texte — d'après la langue que le processus a prise en démarrant : changer la nôtre en
//! cours de route laisserait une fenêtre en deux langues.
//!
//! Les textes vivent dans [`crate::textes`] : un catalogue par langue, que le compilateur
//! oblige à être complet.

use std::sync::OnceLock;

use crate::textes::{self, Textes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Langue {
    Francais,
    Anglais,
}

impl Langue {
    /// Les langues que parle l'application, dans l'ordre où les réglages les proposent.
    pub const TOUTES: [Langue; 2] = [Langue::Francais, Langue::Anglais];
    /// Quand aucune langue du système n'est parlée : la plus partagée.
    pub const PAR_DEFAUT: Langue = Langue::Anglais;

    /// Le code ISO 639 que la configuration retient.
    pub fn code(self) -> &'static str {
        match self {
            Langue::Francais => "fr",
            Langue::Anglais => "en",
        }
    }

    /// La langue d'une étiquette de langue — `fr`, `fr-CA`, `fr_FR.UTF-8`, `en-GB` : seule
    /// la langue compte, la région et le jeu de caractères non.
    pub fn de_l_etiquette(etiquette: &str) -> Option<Langue> {
        let langue = etiquette
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        Langue::TOUTES.into_iter().find(|l| l.code() == langue)
    }

    /// Son nom dans sa propre langue : c'est ainsi qu'on la cherche dans une liste.
    pub fn nom_propre(self) -> &'static str {
        match self {
            Langue::Francais => "Français",
            Langue::Anglais => "English",
        }
    }

    pub fn textes(self) -> &'static Textes {
        match self {
            Langue::Francais => &textes::fr::TEXTES,
            Langue::Anglais => &textes::en::TEXTES,
        }
    }
}

/// D'où vient la langue en vigueur : ce que les réglages en disent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origine {
    /// Choisie dans les réglages.
    Choisie,
    /// Celle du système.
    Systeme,
    /// Aucune langue du système n'est parlée : la langue par défaut.
    ParDefaut,
    /// La configuration en nomme une que cette version ne parle pas — venue d'une version
    /// plus récente : on suit le système, et les réglages le disent.
    Inconnue(String),
}

/// La langue de l'application et d'où elle vient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolue {
    pub langue: Langue,
    pub origine: Origine,
}

/// La langue que prend l'application : celle de la configuration si elle la parle, sinon la
/// première du système qu'elle parle — l'ordre de préférence de l'utilisateur —, sinon la
/// langue par défaut.
pub fn resoudre(choisie: Option<&str>, systeme: &[String]) -> Resolue {
    let du_systeme = systeme.iter().find_map(|e| Langue::de_l_etiquette(e));
    let suivre_le_systeme = |inconnue: Option<&str>| match du_systeme {
        Some(langue) => Resolue {
            langue,
            origine: inconnue.map_or(Origine::Systeme, |c| Origine::Inconnue(c.to_owned())),
        },
        None => Resolue {
            langue: Langue::PAR_DEFAUT,
            origine: inconnue.map_or(Origine::ParDefaut, |c| Origine::Inconnue(c.to_owned())),
        },
    };
    match choisie {
        None => suivre_le_systeme(None),
        Some(code) => match Langue::TOUTES.into_iter().find(|l| l.code() == code) {
            Some(langue) => Resolue {
                langue,
                origine: Origine::Choisie,
            },
            None => suivre_le_systeme(Some(code)),
        },
    }
}

static EN_VIGUEUR: OnceLock<Resolue> = OnceLock::new();
static SYSTEME: OnceLock<Vec<String>> = OnceLock::new();

/// Résout la langue d'après le choix de la configuration et les langues du système, et la
/// fixe pour toute la vie de l'application. À faire au lancement, avant le premier texte : un
/// texte demandé avant serait en français, et le resterait.
pub fn installer(choisie: Option<&str>, systeme: Vec<String>) -> Resolue {
    let resolue = resoudre(choisie, &systeme);
    let _ = SYSTEME.set(systeme);
    let _ = EN_VIGUEUR.set(resolue.clone());
    resolue
}

/// Les langues du système lues au lancement : ce que suivrait « la langue du système » au
/// prochain lancement, sauf si l'utilisateur les change d'ici là.
pub fn du_systeme_au_lancement() -> &'static [String] {
    SYSTEME.get().map_or(&[], Vec::as_slice)
}

/// La langue en vigueur. Le français tant qu'aucune n'est installée — dans les essais :
/// c'est la langue source, celle que leurs messages attendent.
pub fn courante() -> Langue {
    EN_VIGUEUR.get().map_or(Langue::Francais, |r| r.langue)
}

/// Les textes de l'interface, dans la langue en vigueur.
pub fn tr() -> &'static Textes {
    courante().textes()
}

// --- Les langues du système ---------------------------------------------------------------------

/// Les langues de l'utilisateur, dans son ordre de préférence : celles des Réglages Système
/// — et celle que macOS règle pour cette seule application, qui passe devant.
#[cfg(target_os = "macos")]
pub fn du_systeme() -> Vec<String> {
    objc2_foundation::NSLocale::preferredLanguages()
        .iter()
        .map(|l| l.to_string())
        .collect()
}

/// Les langues d'affichage de Windows, dans l'ordre des Paramètres.
#[cfg(target_os = "windows")]
pub fn du_systeme() -> Vec<String> {
    use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    use windows::core::PWSTR;
    let mut nombre = 0u32;
    let mut longueur = 0u32;
    // Une première fois pour la place à prévoir, une seconde pour la liste : des noms
    // séparés par des zéros, finie par deux.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut nombre, None, &mut longueur) }
        .is_err()
        || longueur == 0
    {
        return Vec::new();
    }
    let mut tampon = vec![0u16; longueur as usize];
    if unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut nombre,
            Some(PWSTR(tampon.as_mut_ptr())),
            &mut longueur,
        )
    }
    .is_err()
    {
        return Vec::new();
    }
    tampon
        .split(|&u| u == 0)
        .filter(|nom| !nom.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

/// Sous Linux, les variables de la langue, dans l'ordre où gettext les lit.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn du_systeme() -> Vec<String> {
    du_systeme_selon(|nom| std::env::var(nom).ok())
}

/// `LANGUAGE` est une liste de préférences, que gettext ne lit que si la langue des messages
/// n'est pas `C` ; celle-ci vient de `LC_ALL`, sinon `LC_MESSAGES`, sinon `LANG`.
#[cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]
fn du_systeme_selon(variable: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let lue = |nom: &str| variable(nom).filter(|v| !v.is_empty());
    let messages = lue("LC_ALL")
        .or_else(|| lue("LC_MESSAGES"))
        .or_else(|| lue("LANG"));
    let neutre = messages
        .as_deref()
        .is_none_or(|m| m == "C" || m == "POSIX" || m.starts_with("C."));
    let mut langues = Vec::new();
    if !neutre && let Some(liste) = lue("LANGUAGE") {
        langues.extend(
            liste
                .split(':')
                .filter(|l| !l.is_empty())
                .map(str::to_owned),
        );
    }
    langues.extend(messages);
    langues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn systeme(etiquettes: &[&str]) -> Vec<String> {
        etiquettes.iter().map(|e| (*e).to_owned()).collect()
    }

    #[test]
    fn une_etiquette_donne_sa_langue_quelle_que_soit_sa_forme() {
        for (etiquette, langue) in [
            ("fr", Some(Langue::Francais)),
            ("fr-FR", Some(Langue::Francais)),
            ("fr-CA", Some(Langue::Francais)),
            ("fr_BE.UTF-8", Some(Langue::Francais)),
            ("fr_FR@euro", Some(Langue::Francais)),
            ("FR-fr", Some(Langue::Francais)),
            ("en", Some(Langue::Anglais)),
            ("en-GB", Some(Langue::Anglais)),
            ("en_US.UTF-8", Some(Langue::Anglais)),
            ("de-DE", None),
            ("C", None),
            ("POSIX", None),
            ("", None),
            ("french", None),
        ] {
            assert_eq!(Langue::de_l_etiquette(etiquette), langue, "{etiquette:?}");
        }
    }

    #[test]
    fn le_choix_des_reglages_passe_devant_le_systeme() {
        let r = resoudre(Some("en"), &systeme(&["fr-FR"]));
        assert_eq!(r.langue, Langue::Anglais);
        assert_eq!(r.origine, Origine::Choisie);
    }

    /// Comme macOS le fait pour ses applications : la première langue de l'utilisateur que
    /// l'application parle, pas sa première langue tout court.
    #[test]
    fn sans_choix_la_premiere_langue_du_systeme_qu_elle_parle() {
        let r = resoudre(None, &systeme(&["de-DE", "fr-CH", "en-US"]));
        assert_eq!(r.langue, Langue::Francais);
        assert_eq!(r.origine, Origine::Systeme);
        let r = resoudre(None, &systeme(&["en-US", "fr-FR"]));
        assert_eq!(r.langue, Langue::Anglais);
    }

    /// Un Allemand, un Japonais, ou un système sans langue : l'anglais plutôt que le
    /// français, et les réglages disent pourquoi.
    #[test]
    fn sans_langue_parlee_l_anglais() {
        for etiquettes in [&["de-DE", "ja-JP"][..], &[], &["C"]] {
            let r = resoudre(None, &systeme(etiquettes));
            assert_eq!(r.langue, Langue::Anglais, "{etiquettes:?}");
            assert_eq!(r.origine, Origine::ParDefaut);
        }
    }

    /// Une langue que cette version ne parle pas — écrite par une version plus récente — ne
    /// bloque rien : on suit le système, et on sait qu'elle a été demandée.
    #[test]
    fn une_langue_inconnue_laisse_le_systeme_decider_et_se_dit() {
        let r = resoudre(Some("de"), &systeme(&["fr-FR"]));
        assert_eq!(r.langue, Langue::Francais);
        assert_eq!(r.origine, Origine::Inconnue("de".into()));
        let r = resoudre(Some("de"), &systeme(&["ja"]));
        assert_eq!(r.langue, Langue::PAR_DEFAUT);
        assert_eq!(r.origine, Origine::Inconnue("de".into()));
    }

    #[test]
    fn chaque_code_est_un_code_que_la_configuration_admet() {
        for langue in Langue::TOUTES {
            assert!(
                ccraft_coeur::est_un_code_de_langue(langue.code()),
                "{langue:?}"
            );
            assert_eq!(Langue::de_l_etiquette(langue.code()), Some(langue));
        }
    }

    #[test]
    fn sous_linux_langage_passe_devant_sauf_en_langue_c() {
        let lire = |paires: &'static [(&'static str, &'static str)]| {
            du_systeme_selon(move |nom| {
                paires
                    .iter()
                    .find(|(n, _)| *n == nom)
                    .map(|(_, v)| (*v).to_owned())
            })
        };
        assert_eq!(
            lire(&[("LANGUAGE", "en:fr"), ("LANG", "fr_FR.UTF-8")]),
            ["en", "fr", "fr_FR.UTF-8"]
        );
        assert_eq!(
            lire(&[("LC_ALL", "en_GB.UTF-8"), ("LANG", "fr_FR.UTF-8")]),
            ["en_GB.UTF-8"]
        );
        assert_eq!(
            lire(&[("LC_MESSAGES", "fr_CA.UTF-8"), ("LANG", "en_US.UTF-8")]),
            ["fr_CA.UTF-8"]
        );
        // En langue C, gettext ignore LANGUAGE.
        assert_eq!(
            lire(&[("LANGUAGE", "fr"), ("LANG", "C.UTF-8")]),
            ["C.UTF-8"]
        );
        assert!(lire(&[("LANGUAGE", "fr")]).is_empty());
        assert!(lire(&[("LANG", "")]).is_empty());
    }
}
