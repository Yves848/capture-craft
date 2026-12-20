//! Les préréglages de capture (issue #34, ADR 0035) : ce qui suit une capture — la vignette,
//! la copie, l'éditeur —, et des raccourcis qui font d'un geste « zone puis action ».
//!
//! Le raccourci d'un préréglage s'écrit pour tous les systèmes à la fois : `commande` est ⌘
//! sous macOS et Ctrl ailleurs, `option` ⌥ ou Alt, `maj` ⇧. La touche se nomme par sa place,
//! et seules entrent celles qui ont la même étiquette en AZERTY et en QWERTY : macOS
//! enregistre un raccourci par la place de sa touche, Windows et Linux par son étiquette, et
//! les deux ne s'accordent que sur celles-là (spécification, § 6).
//!
//! La panne silencieuse gardée ici : **un raccourci qui vise une autre touche que celle qu'on
//! croit**. Une lettre qui change de place, une combinaison qui fait AltGr sous Windows, ⇧⌘4
//! déjà pris : rien de cela ne se lit, ne s'écrit, ni ne se construit.

use std::fmt;

use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

/// Les lettres à la même place en AZERTY et en QWERTY : toutes sauf A, M, Q, W et Z.
pub const LETTRES_STABLES: &str = "BCDEFGHIJKLNOPRSTUVXY";
/// La plus haute touche de fonction admise.
pub const FONCTION_MAX: u8 = 12;
/// Le nombre de préréglages qu'une configuration admet.
pub const PREREGLAGES_MAX: usize = 20;
/// La longueur d'un nom de préréglage, en caractères.
pub const NOM_MAX: usize = 60;

/// Le modificateur qui accompagne ⇧ : ⌘ (Ctrl hors de macOS) ou ⌥ (Alt).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Modificateur {
    Commande,
    Option,
}

impl Modificateur {
    pub const TOUS: [Modificateur; 2] = [Modificateur::Commande, Modificateur::Option];

    fn nom(self) -> &'static str {
        match self {
            Modificateur::Commande => "commande",
            Modificateur::Option => "option",
        }
    }
}

/// Une touche, nommée par sa place sur le clavier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Touche {
    /// Une lettre de [`LETTRES_STABLES`], en majuscule.
    Lettre(char),
    /// Un chiffre de la rangée du haut, de 0 à 9.
    Chiffre(u8),
    /// Une touche de fonction, de F1 à F12.
    Fonction(u8),
}

impl Touche {
    /// Toutes les touches admises : les lettres, les chiffres de 1 à 0, les touches de
    /// fonction — l'ordre d'un clavier.
    pub fn toutes() -> Vec<Touche> {
        LETTRES_STABLES
            .chars()
            .map(Touche::Lettre)
            .chain((1..=9).chain([0]).map(Touche::Chiffre))
            .chain((1..=FONCTION_MAX).map(Touche::Fonction))
            .collect()
    }

    /// Son nom, dans le fichier comme à l'écran : `C`, `4`, `F5`.
    pub fn nom(self) -> String {
        match self {
            Touche::Lettre(c) => c.to_string(),
            Touche::Chiffre(n) => n.to_string(),
            Touche::Fonction(n) => format!("F{n}"),
        }
    }

    fn lire(nom: &str) -> Result<Touche, String> {
        let mut caracteres = nom.chars();
        if let (Some(c), None) = (caracteres.next(), caracteres.next()) {
            if LETTRES_STABLES.contains(c) {
                return Ok(Touche::Lettre(c));
            }
            if "AMQWZ".contains(c) {
                return Err(format!(
                    "la lettre « {c} » n'est pas à la même place en AZERTY et en QWERTY : un \
                     raccourci ne la prend pas, il viserait une autre touche sur le Mac et sur \
                     le PC"
                ));
            }
            if let Some(n) = c.to_digit(10) {
                return Ok(Touche::Chiffre(n as u8));
            }
        }
        if let Some(n) = nom.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
            && (1..=FONCTION_MAX).contains(&n)
            && nom == format!("F{n}")
        {
            return Ok(Touche::Fonction(n));
        }
        Err(format!(
            "« {nom} » n'est pas une touche de raccourci : une lettre majuscule à la même place en \
             AZERTY et en QWERTY, un chiffre de 0 à 9, ou F1 à F{FONCTION_MAX}"
        ))
    }
}

/// Le raccourci d'un préréglage : ⇧, avec ⌘ ou ⌥, et une touche. Il ne se construit que par
/// [`Accord::nouveau`] ou [`Accord::lire`], qui refusent ce que les règles écartent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Accord {
    avec: Modificateur,
    touche: Touche,
}

impl Accord {
    /// ⇧⌘4 : le raccourci de la capture sous macOS. Un préréglage ne le prend pas, sur aucun
    /// système — la configuration se copie d'une machine à l'autre.
    pub const RESERVE: Accord = Accord {
        avec: Modificateur::Commande,
        touche: Touche::Chiffre(4),
    };

    pub fn nouveau(avec: Modificateur, touche: Touche) -> Result<Accord, String> {
        let valide = match touche {
            Touche::Lettre(c) => LETTRES_STABLES.contains(c),
            Touche::Chiffre(n) => n <= 9,
            Touche::Fonction(n) => (1..=FONCTION_MAX).contains(&n),
        };
        if !valide {
            return Err(format!("{touche:?} n'est pas une touche de raccourci"));
        }
        let accord = Accord { avec, touche };
        if accord == Accord::RESERVE {
            return Err(
                "« commande+maj+4 » est ⇧⌘4, le raccourci de la capture sous macOS : un \
                 préréglage ne le prend pas"
                    .into(),
            );
        }
        Ok(accord)
    }

    pub fn avec(self) -> Modificateur {
        self.avec
    }

    pub fn touche(self) -> Touche {
        self.touche
    }

    /// Lit un raccourci écrit `commande+maj+C` : les modificateurs, dans n'importe quel ordre,
    /// puis la touche.
    pub fn lire(texte: &str) -> Result<Accord, String> {
        let refus = |raison: String| format!("raccourci « {texte} » : {raison}");
        let mut parties: Vec<&str> = texte.split('+').collect();
        let touche = parties.pop().unwrap_or_default();
        let (mut commande, mut option, mut maj) = (false, false, false);
        for partie in parties {
            let deja = match partie {
                "commande" => std::mem::replace(&mut commande, true),
                "option" => std::mem::replace(&mut option, true),
                "maj" => std::mem::replace(&mut maj, true),
                autre => {
                    return Err(refus(format!(
                        "« {autre} » n'est pas un modificateur — « commande », « option » ou \
                         « maj »"
                    )));
                }
            };
            if deja {
                return Err(refus(format!("« {partie} » est écrit deux fois")));
            }
        }
        let touche = Touche::lire(touche).map_err(refus)?;
        let avec = match (commande, option, maj) {
            (_, _, false) => {
                return Err(refus(
                    "il lui faut « maj » : sans ⇧, un raccourci prendrait les commandes des \
                     applications, ou taperait un caractère"
                        .into(),
                ));
            }
            (true, true, true) => {
                return Err(refus(
                    "« commande » et « option » ensemble font Ctrl+Alt sous Windows, c'est-à-dire \
                     AltGr sur un clavier français"
                        .into(),
                ));
            }
            (true, false, true) => Modificateur::Commande,
            (false, true, true) => Modificateur::Option,
            (false, false, true) => {
                return Err(refus(
                    "« maj » seule taperait une majuscule : il lui faut « commande » ou \
                     « option »"
                        .into(),
                ));
            }
        };
        Accord::nouveau(avec, touche).map_err(refus)
    }
}

impl fmt::Display for Accord {
    /// Comme il s'écrit dans le fichier : `commande+maj+C`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}+maj+{}", self.avec.nom(), self.touche.nom())
    }
}

impl Serialize for Accord {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Accord {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Accord, D::Error> {
        let texte = String::deserialize(d)?;
        Accord::lire(&texte).map_err(de::Error::custom)
    }
}

/// Ce qui suit une capture, rangée dans la bibliothèque dans tous les cas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Actions {
    /// La zone prise s'annote sur l'écran figé, avant de se ranger (issue #83, ADR 0060) ;
    /// les autres actions suivent.
    pub sur_l_ecran: bool,
    /// La vignette paraît dans le coin de l'écran.
    pub vignette: bool,
    /// L'image est copiée, comme par le bouton *Copier* de la vignette.
    pub copier: bool,
    /// La capture s'ouvre dans l'éditeur.
    pub annoter: bool,
}

impl Default for Actions {
    /// L'annotation sur l'écran figé, seule (ADR 0060). Jusqu'à la 0.15.1, c'était la
    /// vignette seule.
    fn default() -> Actions {
        Actions {
            sur_l_ecran: true,
            ..Actions::AUCUNE
        }
    }
}

impl Actions {
    /// Aucune : la capture est rangée sans rien montrer.
    pub const AUCUNE: Actions = Actions {
        sur_l_ecran: false,
        vignette: false,
        copier: false,
        annoter: false,
    };

    pub fn est_par_defaut(&self) -> bool {
        *self == Actions::default()
    }

    pub fn aucune(&self) -> bool {
        *self == Actions::AUCUNE
    }

    /// Les noms des actions choisies, dans l'ordre où elles s'écrivent.
    fn noms(&self) -> impl Iterator<Item = &'static str> {
        [
            (self.sur_l_ecran, "sur_l_ecran"),
            (self.vignette, "vignette"),
            (self.copier, "copier"),
            (self.annoter, "annoter"),
        ]
        .into_iter()
        .filter_map(|(oui, nom)| oui.then_some(nom))
    }
}

impl Serialize for Actions {
    /// Une liste de noms : `["vignette", "copier"]`.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let noms: Vec<_> = self.noms().collect();
        let mut liste = s.serialize_seq(Some(noms.len()))?;
        for nom in noms {
            liste.serialize_element(nom)?;
        }
        liste.end()
    }
}

impl<'de> Deserialize<'de> for Actions {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Actions, D::Error> {
        struct Liste;
        impl<'de> Visitor<'de> for Liste {
            type Value = Actions;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "une liste d'actions : « sur_l_ecran », « vignette », « copier », « annoter »",
                )
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut liste: A) -> Result<Actions, A::Error> {
                let mut actions = Actions::AUCUNE;
                while let Some(nom) = liste.next_element::<String>()? {
                    let case = match nom.as_str() {
                        "sur_l_ecran" => &mut actions.sur_l_ecran,
                        "vignette" => &mut actions.vignette,
                        "copier" => &mut actions.copier,
                        "annoter" => &mut actions.annoter,
                        autre => {
                            return Err(de::Error::custom(format!(
                                "« {autre} » n'est pas une action — « sur_l_ecran », \
                                 « vignette », « copier » ou « annoter »"
                            )));
                        }
                    };
                    if std::mem::replace(case, true) {
                        return Err(de::Error::custom(format!(
                            "l'action « {nom} » est écrite deux fois"
                        )));
                    }
                }
                Ok(actions)
            }
        }
        d.deserialize_seq(Liste)
    }
}

/// Le mode où s'ouvre la sélection d'un préréglage ; ses lettres changent de mode comme
/// d'habitude.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeDeCapture {
    #[default]
    Zone,
    Fenetre,
}

impl ModeDeCapture {
    pub const TOUS: [ModeDeCapture; 2] = [ModeDeCapture::Zone, ModeDeCapture::Fenetre];

    fn est_par_defaut(&self) -> bool {
        *self == ModeDeCapture::default()
    }
}

/// Un préréglage : un nom, un raccourci, le mode de la sélection, et ce qui suit la capture —
/// à la place de ce qui suit chaque capture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prereglage {
    /// Rang du profil d’annotation à activer après la sélection (version 12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profil: Option<usize>,
    pub nom: String,
    /// Absent, le préréglage n'a pas encore de raccourci.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raccourci: Option<Accord>,
    #[serde(default, skip_serializing_if = "ModeDeCapture::est_par_defaut")]
    pub mode: ModeDeCapture,
    /// Exigées, même vides : un préréglage qui ne dit pas ce qu'il fait ne se devine pas.
    pub actions: Actions,
}

/// Vérifie ce que serde ne vérifie pas : les noms, le nombre, les raccourcis en double.
pub fn verifier(prereglages: &[Prereglage]) -> Result<(), String> {
    if prereglages.len() > PREREGLAGES_MAX {
        return Err(format!(
            "{} préréglages, pour {PREREGLAGES_MAX} au plus",
            prereglages.len()
        ));
    }
    for (rang, p) in prereglages.iter().enumerate() {
        if p.nom.trim().is_empty() {
            return Err(format!("le préréglage {} n'a pas de nom", rang + 1));
        }
        if p.nom.chars().count() > NOM_MAX {
            return Err(format!(
                "le nom du préréglage « {} » dépasse {NOM_MAX} caractères",
                p.nom
            ));
        }
        if p.nom.chars().any(char::is_control) {
            return Err(format!(
                "le nom du préréglage {} tient sur une ligne, sans caractère de contrôle",
                rang + 1
            ));
        }
        if let Some(accord) = p.raccourci
            && let Some(autre) = prereglages[..rang]
                .iter()
                .find(|q| q.raccourci == Some(accord))
        {
            return Err(format!(
                "« {} » et « {} » ont le même raccourci, « {accord} »",
                autre.nom, p.nom
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lu(texte: &str) -> Result<Accord, String> {
        Accord::lire(texte)
    }

    #[test]
    fn un_raccourci_s_ecrit_et_se_relit() {
        for texte in [
            "commande+maj+C",
            "option+maj+F5",
            "commande+maj+3",
            "option+maj+4",
            "commande+maj+F12",
        ] {
            let accord = lu(texte).unwrap();
            assert_eq!(accord.to_string(), texte);
        }
        // L'ordre des modificateurs ne compte pas ; il s'écrit toujours de même.
        assert_eq!(lu("maj+commande+B").unwrap().to_string(), "commande+maj+B");
    }

    /// La garde des règles du § 6 : chaque raccourci qu'elles écartent est refusé, avec sa
    /// raison.
    #[test]
    fn les_regles_du_paragraphe_6_se_tiennent() {
        for (texte, raison) in [
            // Une lettre qui change de place viserait une autre touche sur le Mac et le PC.
            ("commande+maj+A", "même place"),
            ("commande+maj+Q", "même place"),
            ("option+maj+Z", "même place"),
            ("option+maj+W", "même place"),
            ("commande+maj+M", "même place"),
            // Ctrl+Alt, c'est AltGr.
            ("commande+option+maj+C", "AltGr"),
            // Sans ⇧ : les commandes des applications, ou un chiffre sans ⇧ sur AZERTY.
            ("commande+C", "maj"),
            ("option+4", "maj"),
            ("maj+C", "majuscule"),
            // ⇧⌘4 reste à la capture.
            ("commande+maj+4", "⇧⌘4"),
            // Ni symbole, ni touche inconnue, ni minuscule.
            ("commande+maj+/", "pas une touche"),
            ("commande+maj+c", "pas une touche"),
            ("commande+maj+F13", "pas une touche"),
            ("commande+maj+F0", "pas une touche"),
            ("commande+maj+F05", "pas une touche"),
            ("commande+maj+", "pas une touche"),
            ("controle+maj+C", "modificateur"),
            ("commande+commande+maj+C", "deux fois"),
        ] {
            let erreur = lu(texte).unwrap_err();
            assert!(erreur.contains(raison), "{texte} : {erreur}");
        }
    }

    #[test]
    fn les_touches_admises_se_construisent_toutes() {
        let toutes = Touche::toutes();
        assert_eq!(toutes.len(), 21 + 10 + 12);
        for touche in toutes {
            for avec in Modificateur::TOUS {
                let accord = Accord::nouveau(avec, touche);
                if (avec, touche) == (Modificateur::Commande, Touche::Chiffre(4)) {
                    assert!(accord.is_err());
                } else {
                    let accord = accord.unwrap();
                    assert_eq!(lu(&accord.to_string()), Ok(accord));
                }
            }
        }
        assert!(Accord::nouveau(Modificateur::Option, Touche::Lettre('A')).is_err());
        assert!(Accord::nouveau(Modificateur::Option, Touche::Chiffre(10)).is_err());
        assert!(Accord::nouveau(Modificateur::Option, Touche::Fonction(13)).is_err());
    }

    fn actions(json: &str) -> Result<Actions, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    #[test]
    fn les_actions_s_ecrivent_en_liste() {
        let toutes = Actions {
            sur_l_ecran: true,
            vignette: true,
            copier: true,
            annoter: true,
        };
        assert_eq!(
            serde_json::to_string(&toutes).unwrap(),
            r#"["sur_l_ecran","vignette","copier","annoter"]"#
        );
        assert_eq!(
            actions(r#"["annoter","vignette","sur_l_ecran","copier"]"#),
            Ok(toutes)
        );
        assert_eq!(actions("[]"), Ok(Actions::AUCUNE));
        assert_eq!(serde_json::to_string(&Actions::AUCUNE).unwrap(), "[]");
        assert!(actions(r#"["epingler"]"#).unwrap_err().contains("epingler"));
        assert!(
            actions(r#"["copier","copier"]"#)
                .unwrap_err()
                .contains("deux fois")
        );
    }

    fn prereglage(nom: &str, raccourci: Option<&str>) -> Prereglage {
        Prereglage {
            profil: None,
            nom: nom.into(),
            raccourci: raccourci.map(|r| lu(r).unwrap()),
            mode: ModeDeCapture::Zone,
            actions: Actions::AUCUNE,
        }
    }

    #[test]
    fn deux_prereglages_n_ont_pas_le_meme_raccourci() {
        let a = prereglage("Copier", Some("commande+maj+C"));
        let b = prereglage("Annoter", Some("option+maj+C"));
        let sans = prereglage("Sans raccourci", None);
        assert!(verifier(&[a.clone(), b.clone(), sans.clone(), sans.clone()]).is_ok());
        let double = prereglage("Encore", Some("maj+commande+C"));
        let erreur = verifier(&[a, b, double]).unwrap_err();
        assert!(
            erreur.contains("« Copier » et « Encore »") && erreur.contains("commande+maj+C"),
            "{erreur}"
        );
    }

    #[test]
    fn un_nom_tient_sur_une_ligne() {
        for (nom, raison) in [
            ("", "pas de nom"),
            ("   ", "pas de nom"),
            ("deux\nlignes", "une ligne"),
            (&"x".repeat(NOM_MAX + 1), "dépasse"),
        ] {
            let erreur = verifier(&[prereglage(nom, None)]).unwrap_err();
            assert!(erreur.contains(raison), "{nom:?} : {erreur}");
        }
        assert!(verifier(&[prereglage(&"é".repeat(NOM_MAX), None)]).is_ok());
        let trop: Vec<_> = (0..=PREREGLAGES_MAX)
            .map(|n| prereglage(&n.to_string(), None))
            .collect();
        assert!(verifier(&trop).unwrap_err().contains("au plus"));
    }
}
