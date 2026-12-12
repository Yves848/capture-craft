//! Les thèmes (issue #64, ADR 0046) : un style par outil de l'éditeur — sa couleur, sa taille,
//! ses variantes, son ombre —, nommé, dans la configuration. L'éditeur part du thème en cours
//! et n'y écrit que sur demande ; un manuel de vingt pages garde ainsi la même bulle, la même
//! flèche, le même voile.
//!
//! Le format nomme ce qu'on choisit dans la barre de l'éditeur — une taille fine, moyenne ou
//! grande, un style de texte —, pas ce qui se dessine : l'éditeur en tire l'épaisseur d'un
//! trait, en points, à la densité de chaque capture.
//!
//! Un champ absent prend la valeur du thème par défaut, [`Theme::capture_craft`], que l'outil
//! fournit et qui ne s'écrit pas ; seul `nom` est exigé. À l’écriture, le profil de flèche classique reste implicite.

use serde::{Deserialize, Serialize};

use crate::{
    Alignement, Couleur, FormeDeBulle, FormeEtape, Lien, ProfilDeFleche, Queue, Silhouette,
};

/// Le nombre de thèmes qu'une configuration admet.
pub const THEMES_MAX: usize = 20;
/// La longueur d'un nom de thème, en caractères : il se lit dans un menu.
pub const NOM_MAX_DE_THEME: usize = 40;
/// Le nom du thème par défaut, réservé : aucun thème de la configuration ne le porte.
pub const THEME_PAR_DEFAUT: &str = "Capture-Craft";

/// Le rouge et le jaune de la palette de l'éditeur : la couleur des outils du thème par défaut,
/// et celle du surligneur.
const ROUGE: Couleur = Couleur::opaque(0xe5, 0x48, 0x4d);
const JAUNE: Couleur = Couleur::opaque(0xff, 0xd6, 0x0a);

/// Une taille de la barre de l'éditeur : l'épaisseur d'un trait, la hauteur d'un texte, le
/// grain d'un masque, la densité d'un voile, le grossissement d'une loupe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Taille {
    Fine,
    #[default]
    Moyenne,
    Grande,
}

/// Le style d'un texte : un liseré autour des lettres, rien, un fond — ou un fond qui pointe,
/// la bulle, que l'outil texte sait poser aussi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StyleDeTexte {
    #[default]
    Contour,
    Simple,
    Encadre,
    Bulle,
}

/// L'effet d'un masque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotifDeMasque {
    #[default]
    Mosaique,
    Aplat,
    Pixelisation,
}

/// Le style de la ligne, du rectangle, de l'ellipse et du crayon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDeTrait {
    pub couleur: Couleur,
    pub taille: Taille,
    pub ombre: bool,
}

impl Default for StyleDeTrait {
    fn default() -> Self {
        StyleDeTrait {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            ombre: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDeFleche {
    pub couleur: Couleur,
    pub taille: Taille,
    pub courbe: bool,
    pub double: bool,
    #[serde(skip_serializing_if = "ProfilDeFleche::est_classique")]
    pub profil: ProfilDeFleche,
    pub ombre: bool,
}

impl Default for StyleDeFleche {
    fn default() -> Self {
        StyleDeFleche {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            courbe: false,
            double: false,
            profil: Default::default(),
            ombre: false,
        }
    }
}

/// Le surligneur n'a pas d'ombre : il multiplie, et l'ombre foncerait ce qu'il éclaire.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDeSurligneur {
    pub couleur: Couleur,
    pub taille: Taille,
}

impl Default for StyleDeSurligneur {
    fn default() -> Self {
        StyleDeSurligneur {
            couleur: JAUNE,
            taille: Taille::Moyenne,
        }
    }
}

/// Le style de l'outil texte. `forme` et `bord` habillent un texte qui a un fond, `queue` un
/// texte qui pointe ; `couleur` est celle des lettres, ou celle du fond.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDuTexte {
    pub couleur: Couleur,
    pub taille: Taille,
    pub style: StyleDeTexte,
    pub forme: FormeDeBulle,
    pub queue: Queue,
    pub bord: bool,
    pub alignement: Alignement,
    pub ombre: bool,
}

impl Default for StyleDuTexte {
    fn default() -> Self {
        StyleDuTexte {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            style: StyleDeTexte::Contour,
            forme: FormeDeBulle::Arrondie,
            queue: Queue::Pointe,
            bord: false,
            alignement: Alignement::Gauche,
            ombre: false,
        }
    }
}

/// Le style de l'outil bulle : `couleur` est celle de son fond.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDeBulle {
    pub couleur: Couleur,
    pub taille: Taille,
    pub forme: FormeDeBulle,
    pub queue: Queue,
    pub bord: bool,
    pub alignement: Alignement,
    pub ombre: bool,
}

impl Default for StyleDeBulle {
    fn default() -> Self {
        StyleDeBulle {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            forme: FormeDeBulle::Arrondie,
            queue: Queue::Pointe,
            bord: false,
            alignement: Alignement::Gauche,
            ombre: false,
        }
    }
}

/// Le style des masques à venir : un thème ne touche jamais aux masques posés (ADR 0046).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDuMasque {
    pub motif: MotifDeMasque,
    pub taille: Taille,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDEtape {
    pub couleur: Couleur,
    pub taille: Taille,
    pub forme: FormeEtape,
    pub ombre: bool,
}

impl Default for StyleDEtape {
    fn default() -> Self {
        StyleDEtape {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            forme: FormeEtape::Cercle,
            ombre: false,
        }
    }
}

/// Le projecteur : sa taille est la densité de son voile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDuProjecteur {
    pub taille: Taille,
    pub forme: Silhouette,
}

impl Default for StyleDuProjecteur {
    fn default() -> Self {
        StyleDuProjecteur {
            taille: Taille::Moyenne,
            forme: Silhouette::Rectangle,
        }
    }
}

/// La loupe : sa couleur est celle de son filet, sa taille son grossissement, et `lien` ce
/// qui la relie à son détail — `null`, rien.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDeLaLoupe {
    pub couleur: Couleur,
    pub taille: Taille,
    pub forme: Silhouette,
    pub lien: Option<Lien>,
}

impl Default for StyleDeLaLoupe {
    fn default() -> Self {
        StyleDeLaLoupe {
            couleur: ROUGE,
            taille: Taille::Moyenne,
            forme: Silhouette::Rectangle,
            lien: Some(Lien::Net),
        }
    }
}

/// Le tampon : son opacité, en pourcents, de 1 à 100. Ses couleurs sont celles de son dessin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDuTampon {
    pub opacite: u8,
    pub ombre: bool,
}

impl Default for StyleDuTampon {
    fn default() -> Self {
        StyleDuTampon {
            opacite: crate::OPACITE_PLEINE,
            ombre: false,
        }
    }
}

/// Un thème : un nom, et le style de chaque outil qui dessine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub nom: String,
    #[serde(default)]
    pub fleche: StyleDeFleche,
    #[serde(default)]
    pub ligne: StyleDeTrait,
    #[serde(default)]
    pub rectangle: StyleDeTrait,
    #[serde(default)]
    pub ellipse: StyleDeTrait,
    #[serde(default)]
    pub crayon: StyleDeTrait,
    #[serde(default)]
    pub surligneur: StyleDeSurligneur,
    #[serde(default)]
    pub texte: StyleDuTexte,
    #[serde(default)]
    pub bulle: StyleDeBulle,
    #[serde(default)]
    pub masque: StyleDuMasque,
    #[serde(default)]
    pub etape: StyleDEtape,
    #[serde(default)]
    pub projecteur: StyleDuProjecteur,
    #[serde(default)]
    pub loupe: StyleDeLaLoupe,
    #[serde(default)]
    pub tampon: StyleDuTampon,
}

impl Theme {
    /// Le thème par défaut, que l'outil fournit : les réglages de l'éditeur d'avant les thèmes
    /// — rouge, taille moyenne, sans ombre —, sauf le surligneur, jaune.
    pub fn capture_craft() -> Theme {
        Theme::nomme(THEME_PAR_DEFAUT)
    }

    /// Un thème de ce nom, aux styles du thème par défaut.
    pub fn nomme(nom: &str) -> Theme {
        Theme {
            nom: nom.into(),
            fleche: StyleDeFleche::default(),
            ligne: StyleDeTrait::default(),
            rectangle: StyleDeTrait::default(),
            ellipse: StyleDeTrait::default(),
            crayon: StyleDeTrait::default(),
            surligneur: StyleDeSurligneur::default(),
            texte: StyleDuTexte::default(),
            bulle: StyleDeBulle::default(),
            masque: StyleDuMasque::default(),
            etape: StyleDEtape::default(),
            projecteur: StyleDuProjecteur::default(),
            loupe: StyleDeLaLoupe::default(),
            tampon: StyleDuTampon::default(),
        }
    }

    /// Les mêmes styles sous un autre nom.
    pub fn renomme(&self, nom: &str) -> Theme {
        Theme {
            nom: nom.into(),
            ..self.clone()
        }
    }

    /// Les mêmes styles, noms à part.
    pub fn memes_styles(&self, autre: &Theme) -> bool {
        self.renomme(&autre.nom) == *autre
    }
}

/// Ce qui empêche `nom` de nommer un thème ; `None` s'il le peut. Ne dit pas s'il est pris.
pub fn nom_de_theme_refuse(nom: &str) -> Option<String> {
    if nom.trim().is_empty() {
        return Some("un thème a un nom".into());
    }
    if nom.trim() != nom {
        return Some(format!(
            "le nom du thème « {nom} » commence ou finit par une espace"
        ));
    }
    if nom.chars().count() > NOM_MAX_DE_THEME {
        return Some(format!(
            "le nom du thème « {nom} » dépasse {NOM_MAX_DE_THEME} caractères"
        ));
    }
    if nom.chars().any(char::is_control) {
        return Some(format!(
            "le nom du thème « {} » tient sur une ligne, sans caractère de contrôle",
            nom.escape_debug()
        ));
    }
    if meme_nom(nom, THEME_PAR_DEFAUT) {
        return Some(format!(
            "« {nom} » est le nom du thème par défaut, que l'outil fournit"
        ));
    }
    None
}

/// Deux noms de thème se confondent s'ils ne diffèrent que par la casse : un menu les
/// montrerait pareils.
pub fn meme_nom(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Vérifie ce que serde ne vérifie pas : le nombre de thèmes, leurs noms, l'opacité des
/// tampons, et que le thème en cours en soit un.
pub fn verifier(themes: &[Theme], en_cours: Option<&str>) -> Result<(), String> {
    if themes.len() > THEMES_MAX {
        return Err(format!(
            "{} thèmes : une configuration en admet {THEMES_MAX}",
            themes.len()
        ));
    }
    for (rang, theme) in themes.iter().enumerate() {
        if let Some(raison) = nom_de_theme_refuse(&theme.nom) {
            return Err(raison);
        }
        if themes[..rang].iter().any(|t| meme_nom(&t.nom, &theme.nom)) {
            return Err(format!("deux thèmes s'appellent « {} »", theme.nom));
        }
        let opacite = theme.tampon.opacite;
        if !(1..=crate::OPACITE_PLEINE).contains(&opacite) {
            return Err(format!(
                "thème « {} » : opacité de tampon {opacite}, de 1 à {} pourcents",
                theme.nom,
                crate::OPACITE_PLEINE
            ));
        }
    }
    if let Some(nom) = en_cours
        && !themes.iter().any(|t| t.nom == nom)
    {
        return Err(format!(
            "le thème en cours, « {nom} », n'est pas l'un des thèmes de la configuration"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lire(json: &str) -> Result<Theme, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// Un thème qui ne dit que son nom est le thème par défaut sous ce nom ; un outil qui ne
    /// dit qu'un champ garde les autres du thème par défaut.
    #[test]
    fn un_champ_absent_prend_la_valeur_du_theme_par_defaut() {
        assert_eq!(
            lire(r#"{ "nom": "Notice" }"#).unwrap(),
            Theme::nomme("Notice")
        );
        let theme = lire(r##"{ "nom": "Notice", "fleche": { "couleur": "#0090ff" } }"##).unwrap();
        assert_eq!(
            theme.fleche,
            StyleDeFleche {
                couleur: Couleur::opaque(0, 0x90, 0xff),
                ..StyleDeFleche::default()
            }
        );
        assert_eq!(theme.ligne, StyleDeTrait::default());
        assert_eq!(theme.surligneur.couleur, JAUNE);
        assert_eq!(theme.loupe.lien, Some(Lien::Net));
    }

    #[test]
    fn un_theme_complet_se_relit_tel_quel() {
        let mut theme = Theme::nomme("Charte");
        theme.bulle.ombre = true;
        theme.bulle.queue = Queue::Pensee;
        theme.texte.style = StyleDeTexte::Bulle;
        theme.texte.queue = Queue::Trait;
        theme.masque.motif = MotifDeMasque::Aplat;
        theme.loupe.lien = None;
        theme.tampon.opacite = 60;
        theme.etape.forme = FormeEtape::Carre;
        theme.projecteur.taille = Taille::Grande;
        let json = serde_json::to_string(&theme).unwrap();
        assert!(json.contains(r#""lien":null"#), "{json}");
        assert!(
            json.contains(r#""style":"bulle","forme":"arrondie","queue":"trait""#),
            "{json}"
        );
        assert_eq!(lire(&json).unwrap(), theme);
    }

    #[test]
    fn refuse_un_champ_inconnu_a_chaque_niveau() {
        for json in [
            r#"{ "nom": "A", "flou": 3 }"#,
            r#"{ "nom": "A", "fleche": { "pointe": "large" } }"#,
            r#"{ "nom": "A", "surligneur": { "ombre": true } }"#,
            r##"{ "nom": "A", "projecteur": { "couleur": "#000000" } }"##,
            r#"{ "nom": "A", "masque": { "ombre": true } }"#,
            r#"{ "nom": "A", "loupe": { "ombre": true } }"#,
            r#"{ "nom": "A", "texte": { "lien": "net" } }"#,
            r#"{ "nom": "A", "ligne": { "taille": "enorme" } }"#,
            r#"{ "fleche": {} }"#,
        ] {
            assert!(lire(json).is_err(), "accepté : {json}");
        }
    }

    #[test]
    fn refuse_un_nom_qui_ne_se_lit_pas_dans_un_menu() {
        let long = "x".repeat(NOM_MAX_DE_THEME + 1);
        for (nom, attendu) in [
            ("", "un thème a un nom"),
            ("  ", "un thème a un nom"),
            (" Notice", "espace"),
            ("Notice\nbis", "une ligne"),
            (long.as_str(), "dépasse"),
            ("capture-craft", "thème par défaut"),
        ] {
            let raison = nom_de_theme_refuse(nom).unwrap_or_default();
            assert!(raison.contains(attendu), "{nom:?} : {raison}");
        }
        assert_eq!(nom_de_theme_refuse("Notice — 2026"), None);
        assert_eq!(nom_de_theme_refuse(&"é".repeat(NOM_MAX_DE_THEME)), None);
    }

    #[test]
    fn verifie_le_nombre_les_noms_l_opacite_et_le_theme_en_cours() {
        let a = Theme::nomme("Notice");
        assert_eq!(verifier(&[a.clone()], Some("Notice")), Ok(()));
        assert_eq!(verifier(&[], None), Ok(()));
        let message = verifier(&[a.clone(), Theme::nomme("NOTICE")], None).unwrap_err();
        assert!(message.contains("deux thèmes"), "{message}");
        let trop: Vec<Theme> = (0..=THEMES_MAX)
            .map(|i| Theme::nomme(&format!("T{i}")))
            .collect();
        assert!(verifier(&trop, None).unwrap_err().contains("en admet"));
        assert!(verifier(&trop[..THEMES_MAX], None).is_ok());
        for opacite in [0, 101] {
            let mut t = a.clone();
            t.tampon.opacite = opacite;
            let message = verifier(&[t], None).unwrap_err();
            assert!(
                message.contains(&format!("opacité de tampon {opacite}")),
                "{message}"
            );
        }
        let message = verifier(&[a], Some("Autre")).unwrap_err();
        assert!(message.contains("« Autre »"), "{message}");
        // Le thème par défaut ne s'écrit pas : nommé en cours, il serait un thème inconnu.
        assert!(verifier(&[], Some(THEME_PAR_DEFAUT)).is_err());
    }
}
