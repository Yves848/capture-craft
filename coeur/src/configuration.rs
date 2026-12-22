//! La configuration de l'outil : ce que l'utilisateur règle une fois, et qui vaut pour toutes
//! ses captures — le filigrane (issue #21), leur réduction à 1× (issue #31), leur vignette
//! (issue #33), les fenêtres détourées (issue #41), le cadre posé d'office (issue #42), ce qui
//! suit chacune et les préréglages (issue #34), la langue du texte qu'on y reconnaît
//! (issue #35), les thèmes de l'éditeur (issue #64), le projet où elles se rangent (issue
//! #68), le temps que reste la carte d'une capture faite pour le presse-papiers (issue #73) —
//! ou pour toute l'application — sa langue (issue #27), la façon dont elle se met à
//! jour (issue #28).
//!
//! Elle s'écrit dans un seul fichier JSON, qui contient tout ce qu'il règle, logo compris, et
//! se copie tel quel d'une machine à l'autre (ADR 0019). Comme le document (ADR 0005), elle
//! refuse ce qu'elle ne connaît pas : un réglage ignoré en silence pourrait être celui qui
//! pose le filigrane. Et comme lui (ADR 0017), elle s'écrit dans la plus ancienne version qui
//! la contient : qui ne choisit pas de langue garde un fichier que la version d'avant lit, et
//! qui garde les mises à jour automatiques, un fichier que lit celle d'avant encore.

use serde::{Deserialize, Serialize};

use crate::Profils;
use crate::prereglage::{self, Actions, Prereglage};
use crate::theme::{self, Theme};
use crate::{Cote, Couleur, Erreur, Filigrane, FiligranePret, ProfilDeFleche};

/// Ce que porte le champ `format` de toute configuration.
pub const FORMAT_CONFIGURATION: &str = "capture-craft/configuration";
/// La plus récente version du format de la configuration : ce code lit les versions 1 à
/// celle-ci.
pub const VERSION_CONFIGURATION: u32 = 12;
const VERSION_DES_PROFILS: u32 = 12;
/// Ce qui suit une capture nomme l'annotation sur l'écran figé (issue #83, ADR 0060).
const VERSION_DE_L_ANNOTATION_SUR_L_ECRAN: u32 = 11;
/// Un thème emploie un profil de flèche effilé ou ouvert (issue #74).
const VERSION_DES_PROFILS_DE_FLECHE: u32 = 9;
/// Un thème emploie un profil de flèche élégant ou chevron (issue #75, ADR 0055).
const VERSION_DES_STYLES_DE_CLEANSHOT: u32 = 10;

/// La version qui a ajouté la langue (issue #27, ADR 0025).
const VERSION_DE_LA_LANGUE: u32 = 2;
/// La version qui a ajouté le mode des mises à jour (issue #28, ADR 0026).
const VERSION_DE_LA_MISE_A_JOUR: u32 = 3;
/// La version qui a ajouté la réduction des captures à 1× (issue #31, ADR 0028).
const VERSION_DE_LA_REDUCTION: u32 = 4;
/// La version qui a ajouté les réglages de la vignette (issue #33).
const VERSION_DE_LA_VIGNETTE: u32 = 4;
/// La version qui a ajouté le choix de ne pas détourer les fenêtres capturées (issue #41).
const VERSION_DES_FENETRES: u32 = 5;
/// La version qui a ajouté le cadre posé d'office sur chaque capture (issue #42).
const VERSION_DU_CADRE: u32 = 5;
/// La version qui a ajouté ce qui suit chaque capture et les préréglages (issue #34).
const VERSION_DES_PREREGLAGES: u32 = 6;
/// La version qui a ajouté la langue du texte reconnu (issue #35, ADR 0039).
const VERSION_DU_TEXTE_RECONNU: u32 = 6;
/// La version qui a ajouté les thèmes de l'éditeur et le thème en cours (issue #64, ADR 0046).
const VERSION_DES_THEMES: u32 = 7;
/// La version qui a ajouté le projet des nouvelles captures (issue #68, ADR 0045).
const VERSION_DU_PROJET: u32 = 7;
/// La version qui a ajouté le délai de la carte d'une capture faite pour le presse-papiers
/// (issue #73, ADR 0053).
const VERSION_DU_PRESSE_PAPIERS: u32 = 8;

/// Les secondes que reste, par défaut, la carte d'une capture faite pour le presse-papiers
/// seulement (issue #73) : celles que demande l'issue.
pub const DELAI_DU_PRESSE_PAPIERS: u8 = 5;
/// Les bornes de ce délai, en secondes : assez pour viser *Annoter*, jamais une carte qui
/// reste au point d'en devenir une vignette ordinaire.
pub const DELAIS_DU_PRESSE_PAPIERS: (u8, u8) = (1, 60);

/// Elle ne se lit que par [`Configuration::lire`], qui contrôle sa version.
#[derive(Clone, Debug, PartialEq)]
pub struct Configuration {
    pub format: String,
    pub filigrane: ReglageDuFiligrane,
    /// La langue de l'interface, choisie dans les réglages : un code de langue ISO 639 —
    /// `fr`, `en`. Absente, l'application suit celle du système.
    ///
    /// Le cœur vérifie que c'est un code de langue, pas qu'une version de l'application la
    /// parle : celle qui ne la connaît pas suit le système et le dit dans ses réglages
    /// (ADR 0025). Refuser le fichier entier pour une langue venue d'une version plus
    /// récente ôterait le filigrane, en silence, à toutes les images qui sortent.
    pub langue: Option<String>,
    /// Comment l'application se met à jour (ADR 0026). Le mode par défaut, `automatique`,
    /// ne s'écrit pas : le fichier reste dans la plus ancienne version qui le contient.
    pub mise_a_jour: ModeDeMiseAJour,
    /// Ramener à 1× l'image qui sort d'une capture plus dense que son écran — un écran
    /// Rétina, un écran Windows à 150 % : copie, glisser-déposer, image visible de la
    /// bibliothèque, export. L'original garde tous ses pixels (ADR 0028). Désactivée, elle
    /// ne s'écrit pas.
    pub reduire_a_1x: bool,
    /// Où paraît la vignette, et si elle se ferme après un glisser-déposer. Par défaut, elle
    /// ne s'écrit pas.
    pub vignette: ReglageDeLaVignette,
    /// Une fenêtre capturée reçoit d'office un cadre : les coins arrondis des fenêtres du
    /// système, un fond transparent, une ombre portée (issue #41). Activé par défaut, et
    /// alors pas écrit : seul le refus s'écrit, et demande la version 5.
    pub fenetres_detourees: bool,
    /// Le cadre posé d'office sur chaque capture, dans son document (issue #42). Absent, rien
    /// n'est posé, et il ne s'écrit pas.
    pub cadre: Option<CadreDOffice>,
    /// Ce qui suit chaque capture — celle du raccourci principal, du menu, de l'accueil
    /// (issue #34, ADR 0035). La vignette seule par défaut, qui ne s'écrit pas.
    pub apres_capture: Actions,
    /// Les préréglages, dont les actions remplacent celles de chaque capture. Aucun par
    /// défaut, et alors pas écrits.
    pub prereglages: Vec<Prereglage>,
    /// La lecture du texte d'une zone (issue #35, ADR 0039). Par défaut, elle ne s'écrit pas.
    pub texte_reconnu: ReglageDuTexteReconnu,
    /// Les thèmes de l'éditeur (issue #64, ADR 0046), vingt au plus, aux noms distincts. Le
    /// thème par défaut n'en est pas : l'outil le fournit. Aucun par défaut, et alors pas
    /// écrits.
    pub themes: Vec<Theme>,
    /// Le nom du thème où s'ouvre l'éditeur, l'un de `themes`. Absent, le thème par défaut, et
    /// alors pas écrit.
    pub theme: Option<String>,
    /// Le projet en cours, où se rangent les nouvelles captures : un dossier de la
    /// bibliothèque (issue #68, ADR 0045). Absent, sans projet, et alors pas écrit.
    ///
    /// Un nom que [`crate::nom_de_projet`] rend tel quel : la configuration se copie d'une
    /// machine à l'autre (ADR 0019), et un nom qu'un des trois systèmes refuserait pour un
    /// dossier y ferait échouer chaque capture.
    pub projet: Option<String>,
    pub profils: Profils,
}

/// Le texte reconnu dans une zone de l'écran (issue #35, ADR 0039).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReglageDuTexteReconnu {
    /// La langue du texte à reconnaître : un code de langue ISO 639 — `fr`, `en`. Absente, le
    /// moteur la cherche : Vision la détecte, Windows prend les langues de l'utilisateur.
    ///
    /// Comme la langue de l'interface, le cœur vérifie que c'est un code de langue, pas que
    /// le moteur du système la lise : celui qui ne la lit pas le dit à chaque lecture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub langue: Option<String>,
}

impl ReglageDuTexteReconnu {
    fn est_par_defaut(&self) -> bool {
        *self == ReglageDuTexteReconnu::default()
    }
}

/// Le cadre posé d'office sur chaque capture (issue #42) : un style de cadre de l'éditeur et
/// ses réglages, tels que l'éditeur les montre. Le format nomme le style sans dire à quoi il
/// ressemble : l'application le dessine, en points, à la densité de chaque capture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CadreDOffice {
    pub style: StyleDuCadre,
    #[serde(default)]
    pub taille: TailleDuCadre,
    /// Absente, celle du style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub couleur: Option<Couleur>,
    /// Les coins arrondis, pour les styles qui en ont.
    #[serde(default = "vrai")]
    pub coins: bool,
    /// Un fond blanc sous la marge, plutôt que transparent, pour les styles qui en ont.
    #[serde(default)]
    pub fond_blanc: bool,
    /// Un relief en creux plutôt que saillant.
    #[serde(default)]
    pub creux: bool,
    /// Les côtés déchirés ; aucun, le bas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cotes: Vec<Cote>,
}

fn vrai() -> bool {
    true
}

/// Les styles de cadre de l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StyleDuCadre {
    Filet,
    Ombre,
    Dechire,
    Relief,
    PassePartout,
}

/// Les trois tailles de chaque style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TailleDuCadre {
    Fine,
    #[default]
    Moyenne,
    Grande,
}

/// La vignette qui paraît après une capture (issue #33).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReglageDeLaVignette {
    /// Le coin bas de l'écran où elle paraît : à droite par défaut.
    #[serde(default, skip_serializing_if = "CoteDeLaVignette::est_par_defaut")]
    pub cote: CoteDeLaVignette,
    /// Elle se ferme une fois la capture déposée ailleurs par un glisser — pas quand le
    /// glisser est abandonné : la capture serait perdue de vue sans être partie nulle part.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fermer_apres_glisser: bool,
    /// Les secondes que reste la carte d'une capture faite pour le presse-papiers seulement
    /// — ⌃ ou Ctrl tenue en la prenant (issue #73, ADR 0053) —, avant de se fermer d'elle-même.
    /// Absent, [`DELAI_DU_PRESSE_PAPIERS`] : lu tel quel, sa seule présence demande la
    /// version 8, même s'il vaut le défaut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delai_du_presse_papiers: Option<u8>,
}

impl ReglageDeLaVignette {
    fn est_par_defaut(&self) -> bool {
        *self == ReglageDeLaVignette::default()
    }

    /// Les secondes que reste la carte d'une capture faite pour le presse-papiers.
    pub fn secondes_du_presse_papiers(&self) -> u8 {
        self.delai_du_presse_papiers
            .unwrap_or(DELAI_DU_PRESSE_PAPIERS)
    }
}

/// Le côté de l'écran où paraît la vignette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoteDeLaVignette {
    Gauche,
    #[default]
    Droite,
}

impl CoteDeLaVignette {
    fn est_par_defaut(&self) -> bool {
        *self == CoteDeLaVignette::default()
    }
}

/// Comment l'application apprend qu'une version est sortie, et la prend (ADR 0026).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeDeMiseAJour {
    /// Elle cherche au lancement puis chaque jour, et installe ce qu'elle trouve ; la
    /// nouvelle version prend au relancement.
    #[default]
    Automatique,
    /// Elle cherche de même, et demande avant d'installer.
    Proposee,
    /// Elle ne contacte aucun serveur d'elle-même : on cherche depuis les réglages.
    Manuelle,
}

impl ModeDeMiseAJour {
    pub const TOUS: [ModeDeMiseAJour; 3] = [
        ModeDeMiseAJour::Automatique,
        ModeDeMiseAJour::Proposee,
        ModeDeMiseAJour::Manuelle,
    ];

    /// Cherche-t-elle d'elle-même ?
    pub fn cherche_seule(self) -> bool {
        self != ModeDeMiseAJour::Manuelle
    }

    fn est_par_defaut(&self) -> bool {
        *self == ModeDeMiseAJour::default()
    }
}

/// La configuration telle qu'elle s'écrit : sa version est celle qu'elle demande.
#[derive(Serialize)]
struct Ecrite<'a> {
    format: &'a str,
    version: u32,
    filigrane: &'a ReglageDuFiligrane,
    #[serde(skip_serializing_if = "Option::is_none")]
    langue: &'a Option<String>,
    #[serde(skip_serializing_if = "ModeDeMiseAJour::est_par_defaut")]
    mise_a_jour: &'a ModeDeMiseAJour,
    #[serde(skip_serializing_if = "est_faux")]
    reduire_a_1x: &'a bool,
    #[serde(skip_serializing_if = "ReglageDeLaVignette::est_par_defaut")]
    vignette: &'a ReglageDeLaVignette,
    #[serde(skip_serializing_if = "est_vrai")]
    fenetres_detourees: &'a bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    cadre: &'a Option<CadreDOffice>,
    #[serde(skip_serializing_if = "par_defaut")]
    apres_capture: &'a Actions,
    #[serde(skip_serializing_if = "aucun")]
    prereglages: &'a Vec<Prereglage>,
    #[serde(skip_serializing_if = "ReglageDuTexteReconnu::est_par_defaut")]
    texte_reconnu: &'a ReglageDuTexteReconnu,
    #[serde(skip_serializing_if = "sans_theme")]
    themes: &'a Vec<Theme>,
    #[serde(skip_serializing_if = "Option::is_none")]
    theme: &'a Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    projet: &'a Option<String>,
    #[serde(skip_serializing_if = "Profils::par_defaut")]
    profils: &'a Profils,
}

fn sans_theme(themes: &&Vec<Theme>) -> bool {
    themes.is_empty()
}

fn par_defaut(actions: &&Actions) -> bool {
    actions.est_par_defaut()
}

fn aucun(prereglages: &&Vec<Prereglage>) -> bool {
    prereglages.is_empty()
}

fn est_faux(valeur: &&bool) -> bool {
    !**valeur
}

fn est_vrai(valeur: &&bool) -> bool {
    **valeur
}

impl Serialize for Configuration {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Ecrite {
            format: &self.format,
            version: self.version(),
            filigrane: &self.filigrane,
            langue: &self.langue,
            mise_a_jour: &self.mise_a_jour,
            reduire_a_1x: &self.reduire_a_1x,
            vignette: &self.vignette,
            fenetres_detourees: &self.fenetres_detourees,
            cadre: &self.cadre,
            apres_capture: &self.apres_capture,
            prereglages: &self.prereglages,
            texte_reconnu: &self.texte_reconnu,
            themes: &self.themes,
            theme: &self.theme,
            projet: &self.projet,
            profils: &self.profils,
        }
        .serialize(s)
    }
}

/// Le filigrane, et les sorties de l'image qui le portent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReglageDuFiligrane {
    /// Sur l'image copiée dans le presse-papiers : depuis la vignette, la bibliothèque,
    /// l'éditeur.
    pub a_la_copie: bool,
    /// Sur l'image enregistrée : l'image visible de la bibliothèque — celle que le
    /// glisser-déposer emporte — et l'image exportée.
    pub a_l_enregistrement: bool,
    pub dessin: Filigrane,
}

/// Une sortie de l'image hors de l'outil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortieDeLImage {
    Copie,
    Enregistrement,
}

impl Default for Configuration {
    /// Aucun filigrane posé nulle part, la langue du système, les mises à jour automatiques,
    /// les captures telles qu'elles sont prises, la vignette à droite, ouverte après un
    /// glisser, les fenêtres détourées, aucun cadre posé d'office, la vignette seule après
    /// chaque capture, aucun préréglage, la langue du texte reconnu cherchée par le moteur,
    /// aucun thème que celui que l'outil fournit, les captures rangées sans projet.
    fn default() -> Self {
        Configuration {
            format: FORMAT_CONFIGURATION.into(),
            filigrane: ReglageDuFiligrane::default(),
            langue: None,
            mise_a_jour: ModeDeMiseAJour::default(),
            reduire_a_1x: false,
            vignette: ReglageDeLaVignette::default(),
            fenetres_detourees: true,
            cadre: None,
            apres_capture: Actions::default(),
            prereglages: Vec::new(),
            texte_reconnu: ReglageDuTexteReconnu::default(),
            themes: Vec::new(),
            theme: None,
            projet: None,
            profils: Profils::default(),
        }
    }
}

/// Ce qu'il faut pour lire `format` et `version` avant le reste : une configuration d'une
/// version plus récente se dit telle, plutôt que « champ inconnu ».
#[derive(Deserialize)]
struct Entete {
    format: String,
    version: u32,
}

/// La configuration telle qu'elle se lit : avec sa version, que la lecture contrôle.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lue {
    #[serde(rename = "format")]
    _format: String,
    version: u32,
    filigrane: ReglageDuFiligrane,
    #[serde(default)]
    langue: Option<String>,
    /// Lu tel quel : sa seule présence demande la version 3, même s'il vaut le défaut.
    #[serde(default)]
    mise_a_jour: Option<ModeDeMiseAJour>,
    /// De même : sa présence demande la version 4.
    #[serde(default)]
    reduire_a_1x: Option<bool>,
    /// De même, la version 4.
    #[serde(default)]
    vignette: Option<ReglageDeLaVignette>,
    /// De même, la version 5.
    #[serde(default)]
    fenetres_detourees: Option<bool>,
    /// De même, la version 5.
    #[serde(default)]
    cadre: Option<CadreDOffice>,
    /// De même, la version 6.
    #[serde(default)]
    apres_capture: Option<Actions>,
    /// De même, la version 6.
    #[serde(default)]
    prereglages: Option<Vec<Prereglage>>,
    /// De même, la version 6.
    #[serde(default)]
    texte_reconnu: Option<ReglageDuTexteReconnu>,
    /// De même, la version 7.
    #[serde(default)]
    themes: Option<Vec<Theme>>,
    /// De même, la version 7.
    #[serde(default)]
    theme: Option<String>,
    /// De même, la version 7.
    #[serde(default)]
    projet: Option<String>,
    #[serde(default)]
    profils: Option<Profils>,
}

/// Un code de langue ISO 639 : deux ou trois lettres minuscules — `fr`, `en`, `de`. Ni région
/// ni écriture : la configuration choisit une langue, pas une variante.
pub fn est_un_code_de_langue(code: &str) -> bool {
    (2..=3).contains(&code.len()) && code.bytes().all(|o| o.is_ascii_lowercase())
}

/// La version qu'exige le plus récent des profils de flèche des thèmes ; `None` s'ils sont
/// tous classiques.
fn version_des_profils_de_fleche(themes: &[Theme]) -> Option<u32> {
    themes
        .iter()
        .filter_map(|t| match t.fleche.profil {
            ProfilDeFleche::Classique => None,
            ProfilDeFleche::Effile | ProfilDeFleche::Ouvert => Some(VERSION_DES_PROFILS_DE_FLECHE),
            ProfilDeFleche::Elegant | ProfilDeFleche::Chevron => {
                Some(VERSION_DES_STYLES_DE_CLEANSHOT)
            }
        })
        .max()
}

/// Une liste d'actions nomme-t-elle l'annotation sur l'écran figé ?
fn nomme_l_annotation<'a>(listes: impl IntoIterator<Item = &'a Actions>) -> bool {
    listes.into_iter().any(|a| a.sur_l_ecran)
}

/// La vignette et la copie, sans rien d'autre : ce qu'écrivait, avant l'annotation sur l'écran,
/// qui avait seulement ajouté la copie au défaut d'alors (ADR 0061).
const LA_VIGNETTE_ET_LA_COPIE: Actions = Actions {
    vignette: true,
    copier: true,
    ..Actions::AUCUNE
};

/// Ce qui suit chaque capture, tel qu'une configuration de cette version l'entendait.
fn apres_capture_lue(ecrite: Option<Actions>, version: u32) -> Actions {
    match ecrite {
        Some(LA_VIGNETTE_ET_LA_COPIE) if version < VERSION_DE_L_ANNOTATION_SUR_L_ECRAN => Actions {
            copier: true,
            ..Actions::default()
        },
        Some(actions) => actions,
        None => Actions::default(),
    }
}

impl Configuration {
    /// Ce qui s'écrit nomme-t-il l'annotation sur l'écran figé ? Pas le défaut de chaque
    /// capture : il ne s'écrit pas.
    fn nomme_l_annotation_sur_l_ecran(&self) -> bool {
        let chaque = (!self.apres_capture.est_par_defaut()).then_some(&self.apres_capture);
        nomme_l_annotation(
            chaque
                .into_iter()
                .chain(self.prereglages.iter().map(|p| &p.actions)),
        )
    }

    /// La version dans laquelle cette configuration s'écrit : la plus ancienne qui contient
    /// tout ce qu'elle règle.
    pub fn version(&self) -> u32 {
        if !self.profils.par_defaut() || self.prereglages.iter().any(|p| p.profil.is_some()) {
            VERSION_DES_PROFILS
        } else if self.nomme_l_annotation_sur_l_ecran()
            || self.apres_capture == LA_VIGNETTE_ET_LA_COPIE
        {
            VERSION_DE_L_ANNOTATION_SUR_L_ECRAN
        } else if let Some(version) = version_des_profils_de_fleche(&self.themes) {
            version
        } else if self.vignette.delai_du_presse_papiers.is_some() {
            VERSION_DU_PRESSE_PAPIERS
        } else if !self.themes.is_empty() || self.theme.is_some() {
            VERSION_DES_THEMES
        } else if self.projet.is_some() {
            VERSION_DU_PROJET
        } else if !self.apres_capture.est_par_defaut() || !self.prereglages.is_empty() {
            VERSION_DES_PREREGLAGES
        } else if !self.texte_reconnu.est_par_defaut() {
            VERSION_DU_TEXTE_RECONNU
        } else if self.cadre.is_some() {
            VERSION_DU_CADRE
        } else if !self.fenetres_detourees {
            VERSION_DES_FENETRES
        } else if !self.vignette.est_par_defaut() {
            VERSION_DE_LA_VIGNETTE
        } else if self.reduire_a_1x {
            VERSION_DE_LA_REDUCTION
        } else if !self.mise_a_jour.est_par_defaut() {
            VERSION_DE_LA_MISE_A_JOUR
        } else if self.langue.is_some() {
            VERSION_DE_LA_LANGUE
        } else {
            1
        }
    }

    /// Lit une configuration, et vérifie que tout ce qu'elle règle se fait.
    pub fn lire(json: &str) -> Result<Configuration, Erreur> {
        let illisible = |m: String| Erreur::Configuration(m);
        let entete: Entete = serde_json::from_str(json).map_err(|e| illisible(e.to_string()))?;
        if entete.format != FORMAT_CONFIGURATION {
            return Err(illisible(format!(
                "le champ « format » vaut « {} », attendu « {FORMAT_CONFIGURATION} »",
                entete.format
            )));
        }
        if !(1..=VERSION_CONFIGURATION).contains(&entete.version) {
            return Err(illisible(format!(
                "version {} du format, inconnue de cet outil (il lit les versions 1 à \
                 {VERSION_CONFIGURATION}) : elle n'est pas appliquée, plutôt qu'appliquée \
                 sans ce que cette version y a ajouté",
                entete.version
            )));
        }
        let lue: Lue = serde_json::from_str(json).map_err(|e| illisible(e.to_string()))?;
        if let Some(langue) = &lue.langue {
            // La version 1 de l'outil refuserait ce champ : le lire ici ferait d'un même
            // fichier une configuration dans un outil et un refus dans l'autre.
            if lue.version < VERSION_DE_LA_LANGUE {
                return Err(illisible(format!(
                    "le champ « langue » est de la version {VERSION_DE_LA_LANGUE} du format, et \
                     la configuration se déclare en version {}",
                    lue.version
                )));
            }
            if !est_un_code_de_langue(langue) {
                return Err(illisible(format!(
                    "« {langue} » n'est pas un code de langue : deux ou trois lettres \
                     minuscules, comme « fr » ou « en »"
                )));
            }
        }
        // Comme la langue : la version 2 de l'outil refuserait ce champ.
        if lue.mise_a_jour.is_some() && lue.version < VERSION_DE_LA_MISE_A_JOUR {
            return Err(illisible(format!(
                "le champ « mise_a_jour » est de la version {VERSION_DE_LA_MISE_A_JOUR} du format, \
                 et la configuration se déclare en version {}",
                lue.version
            )));
        }
        // Comme les mises à jour : la version 3 de l'outil refuserait ce champ.
        if lue.reduire_a_1x.is_some() && lue.version < VERSION_DE_LA_REDUCTION {
            return Err(illisible(format!(
                "le champ « reduire_a_1x » est de la version {VERSION_DE_LA_REDUCTION} du format, \
                 et la configuration se déclare en version {}",
                lue.version
            )));
        }
        // De même pour la vignette.
        if lue.vignette.is_some() && lue.version < VERSION_DE_LA_VIGNETTE {
            return Err(illisible(format!(
                "le champ « vignette » est de la version {VERSION_DE_LA_VIGNETTE} du format, et \
                 la configuration se déclare en version {}",
                lue.version
            )));
        }
        // Et pour le délai de sa carte du presse-papiers : la 0.11.0, en version 7, refuserait
        // le champ. Hors de ses bornes, il n'est pas ramené dedans en silence.
        if let Some(delai) = lue.vignette.and_then(|v| v.delai_du_presse_papiers) {
            if lue.version < VERSION_DU_PRESSE_PAPIERS {
                return Err(illisible(format!(
                    "le champ « vignette.delai_du_presse_papiers » est de la version \
                     {VERSION_DU_PRESSE_PAPIERS} du format, et la configuration se déclare en \
                     version {}",
                    lue.version
                )));
            }
            let (min, max) = DELAIS_DU_PRESSE_PAPIERS;
            if !(min..=max).contains(&delai) {
                return Err(illisible(format!(
                    "« vignette.delai_du_presse_papiers » vaut {delai} : de {min} à {max} secondes"
                )));
            }
        }
        // De même pour les fenêtres détourées : la 0.5.0, en version 4, refuserait le champ.
        if lue.fenetres_detourees.is_some() && lue.version < VERSION_DES_FENETRES {
            return Err(illisible(format!(
                "le champ « fenetres_detourees » est de la version {VERSION_DES_FENETRES} du \
                 format, et la configuration se déclare en version {}",
                lue.version
            )));
        }
        // Et pour le cadre posé d'office.
        if lue.cadre.is_some() && lue.version < VERSION_DU_CADRE {
            return Err(illisible(format!(
                "le champ « cadre » est de la version {VERSION_DU_CADRE} du format, et la \
                 configuration se déclare en version {}",
                lue.version
            )));
        }
        // Et pour ce qui suit chaque capture, et les préréglages : la 0.6.0, en version 5,
        // refuserait l'un comme l'autre.
        for (champ, present) in [
            ("apres_capture", lue.apres_capture.is_some()),
            ("prereglages", lue.prereglages.is_some()),
        ] {
            if present && lue.version < VERSION_DES_PREREGLAGES {
                return Err(illisible(format!(
                    "le champ « {champ} » est de la version {VERSION_DES_PREREGLAGES} du format, \
                     et la configuration se déclare en version {}",
                    lue.version
                )));
            }
        }
        let prereglages = lue.prereglages.unwrap_or_default();
        // Et pour l'annotation sur l'écran : la 0.15.1, en version 10, refuserait son nom.
        let listes = lue.apres_capture.iter();
        if lue.version < VERSION_DE_L_ANNOTATION_SUR_L_ECRAN
            && nomme_l_annotation(listes.chain(prereglages.iter().map(|p| &p.actions)))
        {
            return Err(illisible(format!(
                "l'action « sur_l_ecran » est de la version \
                 {VERSION_DE_L_ANNOTATION_SUR_L_ECRAN} du format, et la configuration se déclare \
                 en version {}",
                lue.version
            )));
        }
        prereglage::verifier(&prereglages).map_err(illisible)?;
        if lue.version < VERSION_DES_PROFILS
            && (lue.profils.is_some() || prereglages.iter().any(|p| p.profil.is_some()))
        {
            return Err(illisible(format!(
                "les profils demandent la version {VERSION_DES_PROFILS} du format"
            )));
        }
        let profils = lue.profils.unwrap_or_default();
        profils.verifier(&prereglages).map_err(illisible)?;
        // Et pour le texte reconnu : la 0.6.0, en version 5, refuserait le champ.
        if let Some(texte_reconnu) = &lue.texte_reconnu {
            if lue.version < VERSION_DU_TEXTE_RECONNU {
                return Err(illisible(format!(
                    "le champ « texte_reconnu » est de la version {VERSION_DU_TEXTE_RECONNU} du \
                     format, et la configuration se déclare en version {}",
                    lue.version
                )));
            }
            if let Some(langue) = &texte_reconnu.langue
                && !est_un_code_de_langue(langue)
            {
                return Err(illisible(format!(
                    "« {langue} », langue du texte reconnu, n'est pas un code de langue : deux \
                     ou trois lettres minuscules, comme « fr » ou « en »"
                )));
            }
        }
        // Et pour les thèmes : la 0.10.0, en version 6, refuserait l'un comme l'autre champ.
        for (champ, present) in [
            ("themes", lue.themes.is_some()),
            ("theme", lue.theme.is_some()),
        ] {
            if present && lue.version < VERSION_DES_THEMES {
                return Err(illisible(format!(
                    "le champ « {champ} » est de la version {VERSION_DES_THEMES} du format, et \
                     la configuration se déclare en version {}",
                    lue.version
                )));
            }
        }
        let themes = lue.themes.unwrap_or_default();
        if let Some(requise) = version_des_profils_de_fleche(&themes)
            && lue.version < requise
        {
            return Err(illisible(format!(
                "le profil de flèche du thème demande la version {requise}, et la configuration se déclare en version {}",
                lue.version
            )));
        }
        theme::verifier(&themes, lue.theme.as_deref()).map_err(illisible)?;
        // Et pour le projet : la 0.10.0, en version 6, refuserait le champ.
        if let Some(projet) = &lue.projet {
            if lue.version < VERSION_DU_PROJET {
                return Err(illisible(format!(
                    "le champ « projet » est de la version {VERSION_DU_PROJET} du format, et la \
                     configuration se déclare en version {}",
                    lue.version
                )));
            }
            if crate::nom_de_projet(projet).as_deref() != Some(projet.as_str()) {
                return Err(illisible(format!(
                    "« {projet} » ne peut pas nommer un projet : un nom de dossier sans \
                     / \\ : * ? \" < > |, ni espace ou point aux bouts, d'au plus soixante \
                     caractères, qui n'a pas la forme d'un mois et que Windows ne réserve pas"
                )));
            }
        }
        let configuration = Configuration {
            format: FORMAT_CONFIGURATION.into(),
            filigrane: lue.filigrane,
            langue: lue.langue,
            mise_a_jour: lue.mise_a_jour.unwrap_or_default(),
            reduire_a_1x: lue.reduire_a_1x.unwrap_or_default(),
            vignette: lue.vignette.unwrap_or_default(),
            fenetres_detourees: lue.fenetres_detourees.unwrap_or(true),
            cadre: lue.cadre,
            apres_capture: apres_capture_lue(lue.apres_capture, lue.version),
            prereglages,
            texte_reconnu: lue.texte_reconnu.unwrap_or_default(),
            themes,
            theme: lue.theme,
            projet: lue.projet,
            profils,
        };
        configuration.filigrane.dessin.preparer()?;
        Ok(configuration)
    }

    /// Écrite indentée : elle doit se lire et se comparer sans l'outil.
    pub fn ecrire(&self) -> String {
        let mut json =
            serde_json::to_string_pretty(self).expect("une configuration s'écrit toujours");
        json.push('\n');
        json
    }

    /// Le filigrane que porte cette sortie, prêt à poser ; `None` si elle n'en porte pas —
    /// pas demandé, ou sans rien à poser.
    pub fn filigrane_pour(&self, sortie: SortieDeLImage) -> Result<Option<FiligranePret>, Erreur> {
        let reglage = &self.filigrane;
        let demande = match sortie {
            SortieDeLImage::Copie => reglage.a_la_copie,
            SortieDeLImage::Enregistrement => reglage.a_l_enregistrement,
        };
        if !demande || reglage.dessin.est_vide() {
            return Ok(None);
        }
        reglage.dessin.preparer().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prereglage::{Accord, ModeDeCapture};

    fn avec_texte(texte: &str) -> Configuration {
        let mut configuration = Configuration::default();
        configuration.filigrane.dessin.texte = texte.into();
        configuration
    }

    #[test]
    fn s_ecrit_et_se_relit() {
        let mut configuration = avec_texte("© YG DevWorks");
        configuration.filigrane.a_la_copie = true;
        let relue = Configuration::lire(&configuration.ecrire()).unwrap();
        assert_eq!(relue, configuration);
    }

    #[test]
    fn par_defaut_aucune_sortie_ne_porte_de_filigrane() {
        let configuration = avec_texte("texte réglé mais pas demandé");
        for sortie in [SortieDeLImage::Copie, SortieDeLImage::Enregistrement] {
            assert!(configuration.filigrane_pour(sortie).unwrap().is_none());
        }
    }

    #[test]
    fn chaque_sortie_suit_son_reglage() {
        let mut configuration = avec_texte("Confidentiel");
        configuration.filigrane.a_l_enregistrement = true;
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Copie)
                .unwrap()
                .is_none()
        );
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Enregistrement)
                .unwrap()
                .is_some()
        );
        // Demandé, mais rien à poser : aucune sortie ne le porte, sans refus.
        configuration.filigrane.dessin.texte.clear();
        assert!(
            configuration
                .filigrane_pour(SortieDeLImage::Enregistrement)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn refuse_l_inconnu_en_le_disant() {
        let json = Configuration::default().ecrire();
        let suivante = VERSION_CONFIGURATION + 1;
        let plus_recente = json.replace("\"version\": 1", &format!("\"version\": {suivante}"));
        let erreur = Configuration::lire(&plus_recente).unwrap_err().to_string();
        assert!(erreur.contains(&format!("version {suivante}")), "{erreur}");

        let mut valeur: serde_json::Value = serde_json::from_str(&json).unwrap();
        valeur["raccourci"] = "⇧⌘4".into();
        let erreur = Configuration::lire(&valeur.to_string())
            .unwrap_err()
            .to_string();
        assert!(erreur.contains("raccourci"), "{erreur}");

        let erreur = Configuration::lire(&json.replace("configuration\"", "document\""))
            .unwrap_err()
            .to_string();
        assert!(erreur.contains("format"), "{erreur}");
    }

    /// Un filigrane qui ne se dessine pas rend la configuration illisible dès sa lecture :
    /// il ne manquera pas, plus tard, à une image copiée sans que rien ne le dise.
    #[test]
    fn refuse_un_filigrane_qui_ne_se_dessine_pas() {
        let erreur = Configuration::lire(&avec_texte("中文").ecrire()).unwrap_err();
        assert!(matches!(erreur, Erreur::Filigrane(_)), "{erreur:?}");
    }

    fn avec_langue(langue: &str) -> Configuration {
        Configuration {
            langue: Some(langue.into()),
            ..avec_texte("Confidentiel")
        }
    }

    fn version_ecrite(configuration: &Configuration) -> u64 {
        let valeur: serde_json::Value = serde_json::from_str(&configuration.ecrire()).unwrap();
        valeur["version"].as_u64().unwrap()
    }

    /// Qui ne choisit pas de langue garde un fichier de la version 1, que la 0.2.0 lit
    /// encore : choisir la langue du système ne lui ôte pas son filigrane.
    #[test]
    fn s_ecrit_dans_la_plus_ancienne_version_qui_la_contient() {
        let sans = avec_texte("Confidentiel");
        assert_eq!(version_ecrite(&sans), 1);
        assert!(!sans.ecrire().contains("langue"), "{}", sans.ecrire());

        let avec = avec_langue("en");
        assert_eq!(version_ecrite(&avec), 2);
        assert_eq!(Configuration::lire(&avec.ecrire()).unwrap(), avec);

        // Revenue à la langue du système, elle redescend en version 1.
        let revenue = Configuration {
            langue: None,
            ..avec.clone()
        };
        assert_eq!(version_ecrite(&revenue), 1);
    }

    /// La version 1 ne connaît pas la langue : un fichier qui s'y déclare et la porte serait
    /// refusé par l'outil de la version 1 ; il l'est ici aussi.
    #[test]
    fn refuse_la_langue_dans_une_configuration_de_version_1() {
        let json = avec_langue("en")
            .ecrire()
            .replace("\"version\": 2", "\"version\": 1");
        let erreur = Configuration::lire(&json).unwrap_err().to_string();
        assert!(
            erreur.contains("langue") && erreur.contains("version 2"),
            "{erreur}"
        );
    }

    /// Un code mal formé est une erreur du fichier ; un code bien formé que cet outil ne
    /// parle pas vient peut-être d'une version plus récente : il se lit, et l'application
    /// suit alors le système (ADR 0025).
    #[test]
    fn la_langue_est_un_code_de_langue() {
        for refuse in ["", "f", "FR", "fr-FR", "fr_FR", "français", "Fr", "abcd"] {
            let json = avec_langue("fr")
                .ecrire()
                .replace("\"fr\"", &format!("{refuse:?}"));
            let erreur = Configuration::lire(&json).unwrap_err().to_string();
            assert!(erreur.contains("code de langue"), "{refuse:?} : {erreur}");
        }
        for admis in ["fr", "en", "de", "zh", "ast"] {
            let lue = Configuration::lire(&avec_langue(admis).ecrire()).unwrap();
            assert_eq!(lue.langue.as_deref(), Some(admis));
        }
    }

    fn avec_mode(mode: ModeDeMiseAJour) -> Configuration {
        Configuration {
            mise_a_jour: mode,
            ..avec_texte("Confidentiel")
        }
    }

    /// Qui garde les mises à jour automatiques garde le fichier de la version d'avant :
    /// la 0.3.0 le lit encore, filigrane compris. Choisir un autre mode le fait passer en
    /// version 3, et y revenir le fait redescendre.
    #[test]
    fn le_mode_par_defaut_ne_s_ecrit_pas() {
        let defaut = avec_texte("Confidentiel");
        assert_eq!(defaut.mise_a_jour, ModeDeMiseAJour::Automatique);
        assert!(
            !defaut.ecrire().contains("mise_a_jour"),
            "{}",
            defaut.ecrire()
        );
        assert_eq!(version_ecrite(&defaut), 1);
        let avec_langue = Configuration {
            langue: Some("en".into()),
            ..defaut.clone()
        };
        assert_eq!(version_ecrite(&avec_langue), 2);

        for mode in [ModeDeMiseAJour::Proposee, ModeDeMiseAJour::Manuelle] {
            let choisi = avec_mode(mode);
            assert_eq!(version_ecrite(&choisi), 3, "{mode:?}");
            assert_eq!(Configuration::lire(&choisi.ecrire()).unwrap(), choisi);
        }
        assert!(
            avec_mode(ModeDeMiseAJour::Manuelle)
                .ecrire()
                .contains("\"manuelle\"")
        );
        assert!(
            avec_mode(ModeDeMiseAJour::Proposee)
                .ecrire()
                .contains("\"proposee\"")
        );
    }

    /// Écrit à la main, `automatique` se lit — c'est le défaut —, mais demande la version 3
    /// comme les autres : la 0.3.0 refuserait le champ.
    #[test]
    fn le_mode_demande_la_version_3() {
        let json = avec_mode(ModeDeMiseAJour::Manuelle).ecrire();
        for ancienne in [1, 2] {
            let declare = json.replace("\"version\": 3", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("mise_a_jour") && erreur.contains("version 3"),
                "{ancienne} : {erreur}"
            );
        }
        let explicite = json.replace("\"manuelle\"", "\"automatique\"");
        let lue = Configuration::lire(&explicite).unwrap();
        assert_eq!(lue.mise_a_jour, ModeDeMiseAJour::Automatique);
        assert_eq!(version_ecrite(&lue), 1, "réécrite, elle redescend");

        let inconnu = json.replace("\"manuelle\"", "\"hebdomadaire\"");
        let erreur = Configuration::lire(&inconnu).unwrap_err().to_string();
        assert!(erreur.contains("hebdomadaire"), "{erreur}");
    }

    fn reduite(langue: Option<&str>, mode: ModeDeMiseAJour) -> Configuration {
        Configuration {
            reduire_a_1x: true,
            langue: langue.map(Into::into),
            mise_a_jour: mode,
            ..avec_texte("Confidentiel")
        }
    }

    /// Qui garde ses captures telles qu'elles sont prises garde le fichier de la version
    /// d'avant : la 0.4.0 le lit encore, filigrane compris. Demander la réduction le fait
    /// passer en version 4, quoi qu'il règle d'autre, et y renoncer le fait redescendre.
    #[test]
    fn la_reduction_demande_la_version_4_et_seulement_elle() {
        let sans = avec_mode(ModeDeMiseAJour::Proposee);
        assert!(!sans.reduire_a_1x);
        assert!(!sans.ecrire().contains("reduire_a_1x"), "{}", sans.ecrire());
        assert_eq!(version_ecrite(&sans), 3);

        for (langue, mode) in [
            (None, ModeDeMiseAJour::Automatique),
            (Some("en"), ModeDeMiseAJour::Automatique),
            (None, ModeDeMiseAJour::Manuelle),
        ] {
            let choisie = reduite(langue, mode);
            assert_eq!(version_ecrite(&choisie), 4, "{langue:?} {mode:?}");
            assert!(choisie.ecrire().contains("\"reduire_a_1x\": true"));
            assert_eq!(Configuration::lire(&choisie.ecrire()).unwrap(), choisie);
        }
        let revenue = Configuration {
            reduire_a_1x: false,
            ..reduite(Some("en"), ModeDeMiseAJour::Automatique)
        };
        assert_eq!(version_ecrite(&revenue), 2);
    }

    /// Écrit à la main, `false` se lit — c'est le défaut —, mais demande la version 4 comme
    /// `true` : la 0.4.0 refuserait le champ.
    #[test]
    fn la_reduction_se_refuse_avant_la_version_4() {
        let json = reduite(None, ModeDeMiseAJour::Automatique).ecrire();
        for ancienne in [1, 2, 3] {
            let declare = json.replace("\"version\": 4", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("reduire_a_1x") && erreur.contains("version 4"),
                "{ancienne} : {erreur}"
            );
        }
        let explicite = json.replace("\"reduire_a_1x\": true", "\"reduire_a_1x\": false");
        let lue = Configuration::lire(&explicite).unwrap();
        assert!(!lue.reduire_a_1x);
        assert_eq!(version_ecrite(&lue), 1, "réécrite, elle redescend");

        let pas_un_booleen = json.replace("\"reduire_a_1x\": true", "\"reduire_a_1x\": \"oui\"");
        assert!(Configuration::lire(&pas_un_booleen).is_err());
    }

    fn a_gauche() -> ReglageDeLaVignette {
        ReglageDeLaVignette {
            cote: CoteDeLaVignette::Gauche,
            ..ReglageDeLaVignette::default()
        }
    }

    fn fermee_apres_glisser() -> ReglageDeLaVignette {
        ReglageDeLaVignette {
            fermer_apres_glisser: true,
            ..ReglageDeLaVignette::default()
        }
    }

    /// Chacun des deux réglages de la vignette demande la version 4, quoi qu'on règle
    /// d'autre, et n'écrit que lui ; revenus au défaut, ils ne s'écrivent plus.
    #[test]
    fn la_vignette_demande_la_version_4_et_n_ecrit_que_ce_qui_change() {
        for (vignette, ecrit, tait) in [
            (a_gauche(), "\"cote\": \"gauche\"", "fermer_apres_glisser"),
            (
                fermee_apres_glisser(),
                "\"fermer_apres_glisser\": true",
                "cote",
            ),
        ] {
            for (langue, mode) in [
                (None, ModeDeMiseAJour::Automatique),
                (Some("en"), ModeDeMiseAJour::Proposee),
            ] {
                let mut choisie = avec_mode(mode);
                choisie.langue = langue.map(Into::into);
                choisie.vignette = vignette;
                let json = choisie.ecrire();
                assert_eq!(
                    version_ecrite(&choisie),
                    4,
                    "{vignette:?} {langue:?} {mode:?}"
                );
                assert!(json.contains(ecrit) && !json.contains(tait), "{json}");
                assert_eq!(Configuration::lire(&json).unwrap(), choisie);
            }
        }
        let defaut = Configuration::default();
        assert!(!defaut.ecrire().contains("vignette"), "{}", defaut.ecrire());
        assert_eq!(version_ecrite(&defaut), 1);
    }

    /// Les fenêtres détourées sont le défaut, qui ne s'écrit pas : un fichier qui les garde
    /// reste lisible par la 0.5.0. Seul le refus s'écrit, en version 5 ; et une configuration
    /// qui l'écrit en se déclarant plus ancienne est refusée — la version qui la lirait y
    /// perdrait le réglage.
    #[test]
    fn les_fenetres_non_detourees_demandent_la_version_5() {
        let defaut = Configuration::default();
        assert!(defaut.fenetres_detourees);
        assert!(
            !defaut.ecrire().contains("fenetres_detourees"),
            "{}",
            defaut.ecrire()
        );
        assert_eq!(version_ecrite(&defaut), 1);
        // Absent, il se relit à son défaut.
        assert_eq!(Configuration::lire(&defaut.ecrire()).unwrap(), defaut);

        let brutes = Configuration {
            fenetres_detourees: false,
            ..Configuration::default()
        };
        let json = brutes.ecrire();
        assert_eq!(version_ecrite(&brutes), 5);
        assert!(json.contains("\"fenetres_detourees\": false"), "{json}");
        assert_eq!(Configuration::lire(&json).unwrap(), brutes);

        for ancienne in [1, 2, 3, 4] {
            let declare = json.replace("\"version\": 5", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« fenetres_detourees »") && erreur.contains("version 5"),
                "{ancienne} : {erreur}"
            );
        }
        // Écrit à la main à sa valeur par défaut, en version 5, il se lit.
        let explicite = json.replace(
            "\"fenetres_detourees\": false",
            "\"fenetres_detourees\": true",
        );
        assert!(Configuration::lire(&explicite).unwrap().fenetres_detourees);
    }

    /// Le cadre posé d'office demande la version 5, et se relit tel qu'écrit. Écrit à la main,
    /// seul son style est exigé : le reste prend les valeurs de l'éditeur — taille moyenne,
    /// couleur du style, coins arrondis. Une configuration qui l'écrit en se déclarant plus
    /// ancienne est refusée, comme un style inconnu.
    #[test]
    fn le_cadre_d_office_demande_la_version_5() {
        let avec = Configuration {
            cadre: Some(CadreDOffice {
                style: StyleDuCadre::PassePartout,
                taille: TailleDuCadre::Grande,
                couleur: Some(Couleur::opaque(0x12, 0x34, 0x56)),
                coins: false,
                fond_blanc: true,
                creux: true,
                cotes: vec![Cote::Haut, Cote::Gauche],
            }),
            ..Configuration::default()
        };
        let json = avec.ecrire();
        assert_eq!(version_ecrite(&avec), 5);
        assert!(
            json.contains("\"passe_partout\"") && json.contains("#123456"),
            "{json}"
        );
        assert_eq!(Configuration::lire(&json).unwrap(), avec);
        assert!(!Configuration::default().ecrire().contains("cadre"));

        // Le défaut écrit, en version 5, avec un cadre réduit à son style.
        let defaut = Configuration::default().ecrire();
        let a_la_main = format!(
            "{},\n  \"cadre\": {{ \"style\": \"filet\" }}\n}}",
            defaut
                .replacen("\"version\": 1", "\"version\": 5", 1)
                .trim_end()
                .strip_suffix('}')
                .unwrap()
                .trim_end()
        );
        let lue = Configuration::lire(&a_la_main).unwrap();
        assert_eq!(
            lue.cadre,
            Some(CadreDOffice {
                style: StyleDuCadre::Filet,
                taille: TailleDuCadre::Moyenne,
                couleur: None,
                coins: true,
                fond_blanc: false,
                creux: false,
                cotes: Vec::new(),
            })
        );
        for ancienne in [1, 2, 3, 4] {
            let declare = a_la_main.replace("\"version\": 5", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« cadre »") && erreur.contains("version 5"),
                "{ancienne} : {erreur}"
            );
        }
        let inconnu = a_la_main.replace("\"filet\"", "\"neon\"");
        assert!(Configuration::lire(&inconnu).is_err());
    }

    /// La langue du texte reconnu demande la version 6, et se relit telle qu'écrite ; absente,
    /// rien ne s'écrit. Une configuration qui l'écrit en se déclarant plus ancienne est
    /// refusée — la 0.6.0 refuserait le champ —, comme une langue qui n'est pas un code.
    #[test]
    fn la_langue_du_texte_reconnu_demande_la_version_6() {
        let defaut = Configuration::default();
        assert!(
            !defaut.ecrire().contains("texte_reconnu"),
            "{}",
            defaut.ecrire()
        );

        let francais = Configuration {
            texte_reconnu: ReglageDuTexteReconnu {
                langue: Some("fr".into()),
            },
            ..Configuration::default()
        };
        let json = francais.ecrire();
        assert_eq!(version_ecrite(&francais), 6);
        assert!(
            json.contains("\"texte_reconnu\": {\n    \"langue\": \"fr\""),
            "{json}"
        );
        assert_eq!(Configuration::lire(&json).unwrap(), francais);

        for ancienne in [1, 2, 3, 4, 5] {
            let declare = json.replace("\"version\": 6", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« texte_reconnu »") && erreur.contains("version 6"),
                "{ancienne} : {erreur}"
            );
        }
        for mauvaise in [
            json.replace("\"fr\"", "\"fr-FR\""),
            json.replace("\"fr\"", "\"Français\""),
            json.replace("\"langue\"", "\"langage\""),
        ] {
            assert!(Configuration::lire(&mauvaise).is_err(), "{mauvaise}");
        }
        // Écrit à la main sans langue, en version 6, il se lit, et réécrit redescend.
        let vide = json.replace("{\n    \"langue\": \"fr\"\n  }", "{}");
        let lue = Configuration::lire(&vide).unwrap();
        assert_eq!(lue.texte_reconnu, ReglageDuTexteReconnu::default());
        assert_eq!(version_ecrite(&lue), 1, "réécrite, elle redescend");
    }

    /// Le projet en cours demande la version 7 ; sans projet, rien ne s'écrit, et la 0.10.0
    /// lit encore le fichier. Déclaré plus ancien, il est refusé — la 0.10.0 refuserait le
    /// champ.
    #[test]
    fn le_projet_demande_la_version_7() {
        let defaut = Configuration::default();
        assert!(!defaut.ecrire().contains("projet"), "{}", defaut.ecrire());

        let client = Configuration {
            projet: Some("Client A".into()),
            ..Configuration::default()
        };
        let json = client.ecrire();
        assert_eq!(version_ecrite(&client), 7);
        assert!(json.contains("\"projet\": \"Client A\""), "{json}");
        assert_eq!(Configuration::lire(&json).unwrap(), client);

        for ancienne in 1..=6 {
            let declare = json.replace("\"version\": 7", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« projet »") && erreur.contains("version 7"),
                "{ancienne} : {erreur}"
            );
        }
        let revenue = Configuration {
            projet: None,
            ..client
        };
        assert_eq!(version_ecrite(&revenue), 1, "sans projet, elle redescend");
    }

    // --- La version 8 : la carte du presse-papiers (issue #73, ADR 0053) -----------------

    fn delai(secondes: u8) -> Configuration {
        Configuration {
            vignette: ReglageDeLaVignette {
                delai_du_presse_papiers: Some(secondes),
                ..ReglageDeLaVignette::default()
            },
            ..Configuration::default()
        }
    }

    /// Le délai de la carte du presse-papiers demande la version 8, et n'écrit que lui ; absent,
    /// il vaut cinq secondes, et rien ne s'écrit : la 0.11.0 lit encore le fichier. Déclaré
    /// plus ancien, il est refusé — la 0.11.0 refuserait le champ, et la configuration
    /// entière avec lui.
    #[test]
    fn le_delai_du_presse_papiers_demande_la_version_8() {
        let defaut = Configuration::default();
        assert_eq!(defaut.vignette.secondes_du_presse_papiers(), 5);
        assert!(
            !defaut.ecrire().contains("delai_du_presse_papiers"),
            "{}",
            defaut.ecrire()
        );

        let dix = delai(10);
        let json = dix.ecrire();
        assert_eq!(version_ecrite(&dix), 8);
        assert!(json.contains("\"delai_du_presse_papiers\": 10"), "{json}");
        assert!(
            !json.contains("cote") && !json.contains("fermer_apres_glisser"),
            "{json}"
        );
        let relue = Configuration::lire(&json).unwrap();
        assert_eq!(relue, dix);
        assert_eq!(relue.vignette.secondes_du_presse_papiers(), 10);

        for ancienne in 4..=7 {
            let declare = json.replace("\"version\": 8", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« vignette.delai_du_presse_papiers »")
                    && erreur.contains("version 8"),
                "{ancienne} : {erreur}"
            );
        }
        // Écrit à la main à sa valeur par défaut, il se lit, et garde sa version.
        let cinq = delai(5);
        assert_eq!(version_ecrite(&cinq), 8);
        assert_eq!(Configuration::lire(&cinq.ecrire()).unwrap(), cinq);
    }

    /// Hors de ses bornes, le délai rend la configuration illisible : un délai ramené en
    /// silence ne ferait pas ce que dit le fichier.
    #[test]
    fn un_delai_hors_de_ses_bornes_est_refuse() {
        let (min, max) = DELAIS_DU_PRESSE_PAPIERS;
        for bon in [min, DELAI_DU_PRESSE_PAPIERS, max] {
            assert!(Configuration::lire(&delai(bon).ecrire()).is_ok(), "{bon}");
        }
        for mauvais in [0, max + 1, 255] {
            let erreur = Configuration::lire(&delai(mauvais).ecrire())
                .unwrap_err()
                .to_string();
            assert!(
                erreur.contains("delai_du_presse_papiers") && erreur.contains("secondes"),
                "{mauvais} : {erreur}"
            );
        }
    }

    /// La garde : la configuration se copie d'une machine à l'autre. Un projet qu'un système
    /// refuserait pour nom de dossier — ou qui sortirait de la bibliothèque, ou se lirait
    /// comme un mois — y ferait échouer chaque capture, ou la rangerait ailleurs.
    #[test]
    fn un_projet_qui_ne_nomme_pas_un_dossier_est_refuse() {
        let json = Configuration {
            projet: Some("Client A".into()),
            ..Configuration::default()
        }
        .ecrire();
        for mauvais in [
            "../Ailleurs",
            "/tmp/x",
            r"C:\\Windows",
            ".originaux",
            "2026-11",
            "CON",
            "Client A ",
            "a:b",
            "",
        ] {
            let ecrit = json.replace("\"Client A\"", &serde_json::to_string(mauvais).unwrap());
            let erreur = Configuration::lire(&ecrit).map(|c| c.projet);
            assert!(erreur.is_err(), "{mauvais:?} : {erreur:?}");
        }
    }

    /// Écrite à la main, même à ses valeurs par défaut, la vignette demande la version 4 : la
    /// 0.4.0 refuserait le champ.
    #[test]
    fn la_vignette_se_refuse_avant_la_version_4() {
        let mut choisie = Configuration::default();
        choisie.vignette = a_gauche();
        let json = choisie.ecrire();
        for ancienne in [1, 2, 3] {
            let declare = json.replace("\"version\": 4", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« vignette »") && erreur.contains("version 4"),
                "{ancienne} : {erreur}"
            );
        }
        let explicite = json.replace("\"cote\": \"gauche\"", "\"cote\": \"droite\"");
        let lue = Configuration::lire(&explicite).unwrap();
        assert_eq!(lue.vignette, ReglageDeLaVignette::default());
        assert_eq!(version_ecrite(&lue), 1, "réécrite, elle redescend");

        for mauvaise in [
            json.replace("\"gauche\"", "\"haut\""),
            json.replace("\"cote\"", "\"coin\""),
        ] {
            assert!(Configuration::lire(&mauvaise).is_err(), "{mauvaise}");
        }
    }

    fn avec_prereglages() -> Configuration {
        Configuration {
            apres_capture: Actions {
                sur_l_ecran: false,
                vignette: false,
                copier: true,
                annoter: true,
            },
            prereglages: vec![
                Prereglage {
                    profil: None,
                    nom: "Zone, puis copier".into(),
                    raccourci: Some(Accord::lire("commande+maj+C").unwrap()),
                    mode: ModeDeCapture::Zone,
                    actions: Actions {
                        sur_l_ecran: false,
                        vignette: false,
                        copier: true,
                        annoter: false,
                    },
                },
                Prereglage {
                    profil: None,
                    nom: "Fenêtre, puis annoter".into(),
                    raccourci: Some(Accord::lire("option+maj+F5").unwrap()),
                    mode: ModeDeCapture::Fenetre,
                    actions: Actions {
                        sur_l_ecran: false,
                        vignette: false,
                        copier: false,
                        annoter: true,
                    },
                },
                Prereglage {
                    profil: None,
                    nom: "Ranger seulement".into(),
                    raccourci: None,
                    mode: ModeDeCapture::Zone,
                    actions: Actions::AUCUNE,
                },
            ],
            ..avec_texte("Confidentiel")
        }
    }

    /// Ce qui suit chaque capture et les préréglages demandent la version 6, chacun seul ; ils
    /// se relisent tels qu'écrits, et rien ne s'écrit de ce qui vaut le défaut.
    #[test]
    fn les_prereglages_demandent_la_version_6() {
        let avec = avec_prereglages();
        let json = avec.ecrire();
        assert_eq!(version_ecrite(&avec), 6);
        assert_eq!(Configuration::lire(&json).unwrap(), avec);
        assert!(
            json.contains("\"apres_capture\": [\n    \"copier\",\n    \"annoter\"\n  ]")
                && json.contains("\"raccourci\": \"option+maj+F5\"")
                && json.contains("\"mode\": \"fenetre\"")
                && json.contains("\"actions\": []"),
            "{json}"
        );
        // Le mode zone, et un raccourci absent, ne s'écrivent pas.
        assert_eq!(json.matches("\"mode\"").count(), 1, "{json}");
        assert_eq!(json.matches("\"raccourci\"").count(), 2, "{json}");

        let seuls_les_prereglages = Configuration {
            apres_capture: Actions::default(),
            ..avec.clone()
        };
        assert_eq!(version_ecrite(&seuls_les_prereglages), 6);
        assert!(!seuls_les_prereglages.ecrire().contains("apres_capture"));
        let seule_l_apres_capture = Configuration {
            prereglages: Vec::new(),
            ..avec.clone()
        };
        assert_eq!(version_ecrite(&seule_l_apres_capture), 6);
        assert!(!seule_l_apres_capture.ecrire().contains("prereglages"));
        // Sans rien choisir, comme avant.
        let rien = Configuration {
            apres_capture: Actions::default(),
            prereglages: Vec::new(),
            ..avec
        };
        assert_eq!(version_ecrite(&rien), 1);
    }

    /// La 0.6.0 lit les versions 1 à 5 et refuserait ces champs : une configuration qui les
    /// porte en se déclarant plus ancienne est refusée ici aussi.
    #[test]
    fn les_prereglages_se_refusent_avant_la_version_6() {
        let json = avec_prereglages().ecrire();
        for ancienne in 1..=5 {
            let declare = json.replace("\"version\": 6", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« apres_capture »") && erreur.contains("version 6"),
                "{ancienne} : {erreur}"
            );
        }
        let sans_apres = Configuration {
            apres_capture: Actions::default(),
            ..avec_prereglages()
        }
        .ecrire()
        .replace("\"version\": 6", "\"version\": 5");
        let erreur = Configuration::lire(&sans_apres).unwrap_err().to_string();
        assert!(erreur.contains("« prereglages »"), "{erreur}");
    }

    /// Un raccourci hors des règles, deux préréglages au même raccourci, une action inconnue,
    /// un préréglage sans actions : la configuration entière est refusée, et dit pourquoi.
    #[test]
    fn un_prereglage_hors_des_regles_rend_la_configuration_illisible() {
        let json = avec_prereglages().ecrire();
        for (mauvaise, raison) in [
            (
                json.replace("commande+maj+C", "commande+maj+A"),
                "même place",
            ),
            (json.replace("commande+maj+C", "commande+maj+4"), "⇧⌘4"),
            (
                json.replace("option+maj+F5", "commande+maj+C"),
                "même raccourci",
            ),
            (json.replace("\"annoter\"", "\"epingler\""), "epingler"),
            (json.replace(",\n      \"actions\": []", ""), "actions"),
            (
                json.replace("\"actions\": []", "\"actions\": [],\n      \"cadre\": 1"),
                "cadre",
            ),
            (json.replace("\"Ranger seulement\"", "\"\""), "pas de nom"),
            (json.replace("\"fenetre\"", "\"ecran\""), "ecran"),
        ] {
            let erreur = Configuration::lire(&mauvaise)
                .map(|_| ())
                .unwrap_err()
                .to_string();
            assert!(erreur.contains(raison), "{raison} : {erreur}");
        }
    }

    /// Chaque capture s'annote sur l'écran figé, sans qu'on ait rien réglé : c'est le défaut,
    /// et il ne s'écrit pas (issue #83, ADR 0060). Revenir à la vignette s'écrit, dans la
    /// version que lisent les outils d'avant.
    #[test]
    fn chaque_capture_s_annote_sur_l_ecran_par_defaut() {
        let rien = Configuration::lire(&Configuration::default().ecrire()).unwrap();
        assert_eq!(
            rien.apres_capture,
            Actions {
                sur_l_ecran: true,
                ..Actions::AUCUNE
            }
        );
        let vignette = Configuration {
            apres_capture: Actions {
                vignette: true,
                ..Actions::AUCUNE
            },
            ..Configuration::default()
        };
        let json = vignette.ecrire();
        assert_eq!(version_ecrite(&vignette), 6);
        assert!(
            json.contains("\"apres_capture\": [\n    \"vignette\"\n  ]"),
            "{json}"
        );
        assert_eq!(Configuration::lire(&json).unwrap(), vignette);
    }

    /// Nommer l'action demande la version 11, pour chaque capture comme pour un préréglage,
    /// et quoi que demande le reste : la 0.15.1 lit les versions 1 à 10 et refuserait le nom.
    #[test]
    fn l_annotation_sur_l_ecran_demande_la_version_11() {
        let puis_copier = Actions {
            sur_l_ecran: true,
            copier: true,
            ..Actions::AUCUNE
        };
        let chaque = Configuration {
            apres_capture: puis_copier,
            ..avec_themes()
        };
        let mut prereglage = avec_prereglages();
        prereglage.prereglages[2].actions = puis_copier;
        prereglage.themes = avec_themes().themes;
        prereglage.themes[0].fleche.profil = ProfilDeFleche::Elegant;
        for avec in [chaque, prereglage] {
            let json = avec.ecrire();
            assert_eq!(version_ecrite(&avec), 11, "{json}");
            assert_eq!(Configuration::lire(&json).unwrap(), avec);
            let declaree = json.replacen("\"version\": 11", "\"version\": 10", 1);
            let erreur = Configuration::lire(&declaree).unwrap_err().to_string();
            assert!(
                erreur.contains("« sur_l_ecran »") && erreur.contains("version 11"),
                "{erreur}"
            );
        }
    }

    /// La vignette et la copie, réglées avant l'annotation sur l'écran, ne la refusaient pas :
    /// la vignette était le défaut, et seule la copie avait été cochée (issue #86, ADR 0061).
    /// La même liste, choisie depuis, se garde : elle s'écrit en version 11. Les autres listes
    /// disent toutes un choix.
    #[test]
    fn la_vignette_puis_la_copie_d_avant_passent_a_l_annotation_sur_l_ecran() {
        let lire = |version: u32, actions: &str| {
            let mut json: serde_json::Value =
                serde_json::from_str(&Configuration::default().ecrire()).unwrap();
            json["version"] = version.into();
            json["apres_capture"] = serde_json::from_str(actions).unwrap();
            Configuration::lire(&json.to_string())
                .unwrap()
                .apres_capture
        };
        let actions = |sur_l_ecran, vignette, copier, annoter| Actions {
            sur_l_ecran,
            vignette,
            copier,
            annoter,
        };
        for version in [6, 7, 10] {
            for ecrite in [r#"["vignette","copier"]"#, r#"["copier","vignette"]"#] {
                assert_eq!(
                    lire(version, ecrite),
                    actions(true, false, true, false),
                    "version {version}, {ecrite}"
                );
            }
        }
        for (ecrite, gardee) in [
            (r#"["vignette"]"#, actions(false, true, false, false)),
            (r#"["copier"]"#, actions(false, false, true, false)),
            (r#"["annoter"]"#, actions(false, false, false, true)),
            (
                r#"["vignette","copier","annoter"]"#,
                actions(false, true, true, true),
            ),
            ("[]", Actions::AUCUNE),
        ] {
            assert_eq!(lire(7, ecrite), gardee, "{ecrite}");
        }

        let choisie = Configuration {
            apres_capture: actions(false, true, true, false),
            ..Configuration::default()
        };
        assert_eq!(version_ecrite(&choisie), 11);
        assert_eq!(Configuration::lire(&choisie.ecrire()).unwrap(), choisie);
    }

    // --- La version 7 et les thèmes (issue #64, ADR 0046) ---------------------------------

    fn avec_themes() -> Configuration {
        let mut notice = Theme::nomme("Notice");
        notice.fleche.ombre = true;
        notice.bulle.couleur = Couleur::opaque(0, 0x90, 0xff);
        Configuration {
            themes: vec![notice, Theme::nomme("Ticket")],
            theme: Some("Notice".into()),
            ..avec_texte("Confidentiel")
        }
    }

    /// L'élégante et le chevron, de la version 10 : un seul thème qui les emploie la demande,
    /// à côté d'un autre en version 9 (ADR 0055).
    #[test]
    fn un_theme_avec_un_style_de_cleanshot_demande_la_version_10() {
        for profil in [ProfilDeFleche::Elegant, ProfilDeFleche::Chevron] {
            let mut avec = avec_themes();
            avec.themes[0].fleche.profil = ProfilDeFleche::Effile;
            assert_eq!(avec.version(), 9);
            avec.themes[1].fleche.profil = profil;
            assert_eq!(avec.version(), 10);
            let ecrit = avec.ecrire();
            assert_eq!(Configuration::lire(&ecrit).unwrap(), avec);
            let ancien = ecrit.replacen(r#""version": 10"#, r#""version": 9"#, 1);
            let message = Configuration::lire(&ancien).unwrap_err().to_string();
            assert!(
                message.contains("profil de flèche du thème demande la version 10"),
                "{message}"
            );
        }
    }

    #[test]
    fn un_theme_avec_un_profil_de_fleche_demande_la_version_9() {
        let mut avec = avec_themes();
        avec.themes[0].fleche.profil = ProfilDeFleche::Ouvert;
        assert_eq!(avec.version(), 9);
        let ecrit = avec.ecrire();
        assert_eq!(Configuration::lire(&ecrit).unwrap(), avec);
        let ancien = ecrit.replacen(r#""version": 9"#, r#""version": 8"#, 1);
        assert!(
            Configuration::lire(&ancien)
                .unwrap_err()
                .to_string()
                .contains("profil de flèche")
        );
        avec.themes[0].fleche.profil = ProfilDeFleche::Classique;
        assert_eq!(avec.version(), 7);
        assert!(!avec.ecrire().contains(r#""profil""#));
    }

    /// Les thèmes et le thème en cours demandent la version 7, chacun seul ; ils se relisent
    /// tels qu'écrits, et sans eux la configuration garde sa version.
    #[test]
    fn les_themes_demandent_la_version_7() {
        let avec = avec_themes();
        let json = avec.ecrire();
        assert_eq!(version_ecrite(&avec), 7);
        assert_eq!(Configuration::lire(&json).unwrap(), avec);
        assert!(json.contains("\"theme\": \"Notice\""), "{json}");
        // L'éditeur écrit tous les champs d'un thème : neuf outils portent une ombre.
        assert_eq!(json.matches("\"ombre\"").count(), 2 * 9, "{json}");
        let sans_en_cours = Configuration {
            theme: None,
            ..avec.clone()
        };
        assert_eq!(version_ecrite(&sans_en_cours), 7);
        assert!(!sans_en_cours.ecrire().contains("\"theme\""));
        let rien = Configuration {
            themes: Vec::new(),
            theme: None,
            ..avec
        };
        assert_eq!(version_ecrite(&rien), 1);
        assert!(!rien.ecrire().contains("themes"));
    }

    /// La 0.10.0 lit les versions 1 à 6 et refuserait ces champs.
    #[test]
    fn les_themes_se_refusent_avant_la_version_7() {
        let json = avec_themes().ecrire();
        for ancienne in 1..=6 {
            let declare = json.replace("\"version\": 7", &format!("\"version\": {ancienne}"));
            let erreur = Configuration::lire(&declare).unwrap_err().to_string();
            assert!(
                erreur.contains("« themes »") && erreur.contains("version 7"),
                "{ancienne} : {erreur}"
            );
        }
    }

    /// Un thème écrit à la main ne dit que ce qu'il change : le reste est celui du thème par
    /// défaut. Un thème hors des règles rend la configuration illisible, et le dit.
    #[test]
    fn un_theme_ecrit_a_la_main_se_lit_et_un_theme_hors_des_regles_se_refuse() {
        let ecrit = Configuration::default()
            .ecrire()
            .replace("\"version\": 1", "\"version\": 7")
            .replace(
                "\n}\n",
                r##",
  "themes": [ { "nom": "Notice", "bulle": { "couleur": "#0090ff", "ombre": true } } ],
  "theme": "Notice"
}
"##,
            );
        let ecrit = ecrit.as_str();
        let lue = Configuration::lire(ecrit).unwrap();
        let mut attendu = Theme::nomme("Notice");
        attendu.bulle.couleur = Couleur::opaque(0, 0x90, 0xff);
        attendu.bulle.ombre = true;
        assert_eq!(lue.themes, vec![attendu]);
        for (mauvaise, raison) in [
            (
                ecrit.replace("\"theme\": \"Notice\"", "\"theme\": \"Ticket\""),
                "« Ticket »",
            ),
            (
                ecrit.replace("\"nom\": \"Notice\"", "\"nom\": \"Capture-Craft\""),
                "défaut",
            ),
            (
                ecrit.replace("\"ombre\": true", "\"ombre\": true, \"lueur\": 2"),
                "lueur",
            ),
            (
                ecrit.replace("\"bulle\"", "\"surligneur\""),
                "unknown field `ombre`",
            ),
        ] {
            let erreur = Configuration::lire(&mauvaise)
                .map(|_| ())
                .unwrap_err()
                .to_string();
            assert!(erreur.contains(raison), "{raison} : {erreur}");
        }
    }
}
