//! Le document : la description d'une capture annotée, telle qu'elle s'écrit en JSON.
//!
//! Le format est décidé par l'ADR 0005. Deux règles y commandent tout le reste :
//!
//! - le document **désigne** son image d'origine, par un nom de fichier et une empreinte,
//!   et ne la contient pas ;
//! - ce que ce code ne connaît pas, il le **refuse**. Une annotation d'un type inconnu
//!   qu'on sauterait pourrait être un masque : l'image sortirait sans lui, et rien ne le
//!   dirait.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::etape::{self, FormeEtape, TAILLE_MAX_ETAPE};
use crate::tampon::{self, Dessin, OPACITE_PLEINE};
use crate::texte::{self, Graisse};
use crate::{
    Avertissement, Cadre, Couleur, Emprise, Erreur, Point, PointPx, ProfilDeFleche, Rect, RectPx,
    decoder_png, masque,
};

/// Ce que porte le champ `format` de tout document.
pub const FORMAT: &str = "capture-craft/document";

/// La plus récente version du format que ce code connaît. Il lit toutes les versions de 1 à
/// celle-ci, et écrit chaque document dans la plus ancienne qui contient tout ce qu'il
/// emploie (ADR 0017) : un document sans étape numérotée ni cadre reste lisible par la 0.1.0.
///
/// - version 1 — figée par la 0.1.0 : ligne, flèche, rectangle, ellipse, crayon,
///   surligneur, masque, texte, et la provenance ;
/// - version 2 — figée par la 0.2.0 : l'étape numérotée, le cadre (ADR 0018), le masque en
///   ellipse ou en contour, et la pixelisation (ADR 0022, ADR 0023) ;
/// - version 3 — figée par la 0.6.0 : la flèche courbe et la flèche à double pointe, le texte
///   sur un fond (ADR 0034) ;
/// - version 4 — figée par la 0.7.0 : le projecteur, la loupe, la bulle — un texte encadré
///   qui pointe —, le fond dégradé du cadre (ADR 0037) ;
/// - version 5 — figée par la 0.8.0 : la rotation d'un rectangle, d'une ellipse et d'un texte,
///   l'alignement des lignes d'un texte, le phylactère — la forme, la queue, le bord et
///   l'ombre d'une bulle —, le lien d'une loupe à son détail, et les repères (ADR 0040) ;
/// - version 6 — figée par la 0.10.0 : le tampon (ADR 0042) ;
/// - version 7 — figée par la 0.11.0 : l'ombre de la ligne, de la flèche, du rectangle, de l'ellipse, du
///   crayon, de l'étape, du tampon et du texte sans fond (ADR 0046).
/// - version 8 — figée par la 0.13.0 : les profils de flèche effilé et ouvert (issue #74) ;
/// - version 9 — figée par la 0.14.0 : les profils de flèche élégant et chevron, ceux des styles de CleanShot
///   (issue #75, ADR 0055) ;
/// - version 10 — figée par la 0.16.0 : le rognage, la part de la capture qui reste (issue #83, ADR 0059).
/// - version 11 — les formes de simplification indépendantes des masques, les cotations et les propriétés des objets.
pub const VERSION: u32 = 11;
const VERSION_ILLUSTRATION: u32 = 11;

const VERSION_DES_PROFILS_DE_FLECHE: u32 = 8;

/// La version du format qui a introduit les profils élégant et chevron (ADR 0055).
const VERSION_DES_STYLES_DE_CLEANSHOT: u32 = 9;

/// La version du format qui a introduit le rognage (ADR 0059, issue #83).
const VERSION_DU_ROGNAGE: u32 = 10;

/// La version du format qui a introduit les styles de la flèche et du texte (ADR 0034).
const VERSION_DES_STYLES: u32 = 3;

/// La version du format qui a introduit le projecteur, la loupe, la bulle et le fond dégradé
/// du cadre : ce qu'il faut à une notice (ADR 0037, issue #44).
pub(crate) const VERSION_DE_LA_NOTICE: u32 = 4;

/// La version du format qui a introduit la mise en page : la rotation, l'alignement des
/// lignes, le phylactère, le lien d'une loupe, les repères (ADR 0040, issues #45 à #49).
pub(crate) const VERSION_DE_LA_MISE_EN_PAGE: u32 = 5;

/// La version du format qui a introduit le tampon (ADR 0042, issue #53).
pub(crate) const VERSION_DES_TAMPONS: u32 = 6;

/// La version du format qui a introduit l'ombre des annotations — celle d'une bulle est de la
/// version 5 (ADR 0046, issue #64).
pub(crate) const VERSION_DE_L_OMBRE: u32 = 7;

/// La version du format qui a introduit le cadre (ADR 0018). Un seul nombre pour l'écriture
/// et pour la lecture : elles ne peuvent pas se contredire.
pub(crate) const VERSION_DU_CADRE: u32 = 2;

/// Une capture annotée. Sa version n'est pas un champ : elle se déduit de ce qu'elle
/// contient ([`Document::version`]), et s'écrit avec elle. Un état en double pourrait mentir.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub format: String,
    pub origine: Origine,
    /// D'où vient la capture. Absente d'un document fait à partir d'une image quelconque.
    pub provenance: Option<Provenance>,
    /// Dans l'ordre où elles se dessinent : la dernière est au-dessus.
    pub annotations: Vec<Annotation>,
    /// Propriétés facultatives, indexées par le rang dans la pile des annotations.
    pub objets: Objets,
    /// Ce qui entoure la capture dans l'image aplatie, posé après les annotations — depuis la
    /// version 2 du format.
    pub cadre: Option<Cadre>,
    /// La part de la capture qui reste dans l'image aplatie, en pixels de l'image d'origine —
    /// depuis la version 10 du format. Elle se découpe après les annotations et les masques,
    /// avant le filigrane et le cadre (ADR 0059) ; `None`, la capture entière.
    pub rognage: Option<RectPx>,
    pub illustration: Option<crate::illustration::Illustration>,
    pub cotes: Vec<crate::mesures::Cote>,
    /// Les repères tirés des règles de l'éditeur, pour y aligner les annotations — depuis la
    /// version 5 du format. Ils ne se dessinent pas.
    pub reperes: Option<Reperes>,
}

/// Une entrée absente correspond à un objet visible, libre et indépendant.
pub type Objets = std::collections::BTreeMap<usize, ObjetAnnotation>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ObjetAnnotation {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub nom: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cache: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub verrouille: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groupe: Option<u32>,
}

impl Document {
    /// Les masques restent présents même pendant la vérification d'un document.
    pub fn pile_visible(&self) -> impl Iterator<Item = &Annotation> {
        self.annotations.iter().enumerate().filter_map(|(i, a)| {
            (a.est_un_masque() || !self.objets.get(&i).is_some_and(|o| o.cache)).then_some(a)
        })
    }

    /// Le rendu, les loupes et les projecteurs doivent tous voir la même pile.
    pub fn annotations_visibles(&self) -> std::borrow::Cow<'_, [Annotation]> {
        if self.objets.values().any(|o| o.cache) {
            std::borrow::Cow::Owned(self.pile_visible().cloned().collect())
        } else {
            std::borrow::Cow::Borrowed(&self.annotations)
        }
    }

    /// Après une suppression ou une découpe, le dernier membre d’un groupe
    /// redevient indépendant. Ne jamais corriger silencieusement un fichier lu.
    pub fn nettoyer_objets(&mut self) {
        let mut tailles = std::collections::BTreeMap::new();
        for g in self.objets.values().filter_map(|o| o.groupe) {
            *tailles.entry(g).or_insert(0) += 1;
        }
        self.objets.retain(|_, o| {
            if o.groupe.is_some_and(|g| tailles[&g] < 2) {
                o.groupe = None;
            }
            *o != ObjetAnnotation::default()
        });
    }

    fn valider_objets(&self) -> Result<(), Erreur> {
        let mut groupes = std::collections::BTreeMap::new();
        for (&i, o) in &self.objets {
            if self
                .annotations
                .get(i)
                .is_none_or(Annotation::est_un_masque)
                || o.nom.chars().count() > 96
                || o.nom.chars().any(char::is_control)
            {
                return Err(Erreur::DocumentInvalide(format!(
                    "propriétés de l’objet {i} invalides ou masque protégé"
                )));
            }
            if let Some(g) = o.groupe {
                let (cache, verrouille, n) = groupes.entry(g).or_insert((o.cache, o.verrouille, 0));
                if g == 0 || o.cache != *cache || o.verrouille != *verrouille {
                    return Err(Erreur::DocumentInvalide(format!(
                        "état incohérent du groupe {g}"
                    )));
                }
                *n += 1;
            }
        }
        if groupes.values().any(|(_, _, n)| *n < 2) {
            return Err(Erreur::DocumentInvalide("groupe sans second membre".into()));
        }
        Ok(())
    }
}

/// Les repères d'un document (issue #47) : des droites verticales, chacune à son abscisse, et
/// horizontales, chacune à son ordonnée, en pixels de l'image d'origine. Ils servent à aligner
/// et à aimanter dans l'éditeur ; le rendu ne les voit pas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reperes {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verticaux: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub horizontaux: Vec<f32>,
}

/// Le plus grand nombre de repères de chaque sens. Au-delà, ils ne guident plus rien.
pub const REPERES_MAX: usize = 256;

impl Reperes {
    pub fn est_vide(&self) -> bool {
        self.verticaux.is_empty() && self.horizontaux.is_empty()
    }

    fn valider(&self, largeur: u32, hauteur: u32) -> Result<(), String> {
        if self.est_vide() {
            return Err("aucun repère : des repères vides ne s'écrivent pas".into());
        }
        for (sens, valeurs, max) in [
            ("vertical", &self.verticaux, largeur),
            ("horizontal", &self.horizontaux, hauteur),
        ] {
            if valeurs.len() > REPERES_MAX {
                return Err(format!(
                    "{} repères de sens {sens} : il en faut au plus {REPERES_MAX}",
                    valeurs.len()
                ));
            }
            if let Some(v) = valeurs
                .iter()
                .find(|v| !v.is_finite() || **v < 0.0 || **v > max as f32)
            {
                return Err(format!(
                    "repère {sens} en {v} : il doit être dans l'image, de 0 à {max}"
                ));
            }
        }
        Ok(())
    }
}

/// Le document tel qu'il s'écrit : sa version, déduite, entre son format et son origine.
#[derive(Serialize)]
struct Ecrit<'a> {
    format: &'a str,
    version: u32,
    origine: &'a Origine,
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: &'a Option<Provenance>,
    annotations: &'a [Annotation],
    #[serde(skip_serializing_if = "Objets::is_empty")]
    objets: &'a Objets,
    #[serde(skip_serializing_if = "Option::is_none")]
    cadre: &'a Option<Cadre>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rognage: &'a Option<RectPx>,
    #[serde(skip_serializing_if = "Option::is_none")]
    illustration: &'a Option<crate::illustration::Illustration>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cotes: &'a Vec<crate::mesures::Cote>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reperes: &'a Option<Reperes>,
}

/// Le document tel qu'il se lit : sa version, déclarée.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lu {
    format: String,
    version: u32,
    origine: Origine,
    #[serde(default)]
    provenance: Option<Provenance>,
    annotations: Vec<Annotation>,
    #[serde(default)]
    objets: Objets,
    #[serde(default)]
    cadre: Option<Cadre>,
    #[serde(default)]
    rognage: Option<RectPx>,
    #[serde(default)]
    illustration: Option<crate::illustration::Illustration>,
    #[serde(default)]
    cotes: Vec<crate::mesures::Cote>,
    #[serde(default)]
    reperes: Option<Reperes>,
}

impl Serialize for Document {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Ecrit {
            format: &self.format,
            version: self.version(),
            origine: &self.origine,
            provenance: &self.provenance,
            annotations: &self.annotations,
            objets: &self.objets,
            cadre: &self.cadre,
            rognage: &self.rognage,
            illustration: &self.illustration,
            cotes: &self.cotes,
            reperes: &self.reperes,
        }
        .serialize(s)
    }
}

/// L'image d'origine, désignée et non contenue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origine {
    /// Le chemin du fichier PNG, relatif au dossier du document, séparé par des `/`.
    pub fichier: String,
    /// L'empreinte SHA-256 des octets de ce fichier, en hexadécimal minuscule.
    pub sha256: String,
    pub largeur: u32,
    pub hauteur: u32,
}

/// D'où vient une capture, relevé d'office au moment où elle est prise (spécification,
/// § 4.1). Elle reste dans le document, que la bibliothèque range à l'écart : le titre d'une
/// fenêtre peut être aussi confidentiel que ce qu'elle montre, et l'image qui sort de l'outil
/// ne porte que ses pixels (§ 5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    /// La date et l'heure de la capture, à la seconde, et le décalage de l'heure locale :
    /// RFC 3339, `2026-11-19T14:02:11+01:00`.
    pub date: String,
    /// L'application dont une fenêtre était sous la zone capturée — son nom pour
    /// l'utilisateur, pas celui de son exécutable quand le système les distingue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application: Option<String>,
    /// Le titre de cette fenêtre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fenetre: Option<String>,
}

/// Un trait : sa couleur et son épaisseur, en pixels de l'image.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub couleur: Couleur,
    pub epaisseur: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Annotation {
    /// `ombre`, sur chacune des annotations qui en portent une : une ombre douce sous ce
    /// qu'elle dessine — voir le module `ombre`. Version 7 du format.
    Ligne {
        de: Point,
        vers: Point,
        trace: Trace,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// La pointe est en `vers`. Droite, ou courbe : elle passe alors par `milieu` à
    /// mi-chemin — voir le module `fleche`. `double` : une pointe en `de` aussi. Ces deux
    /// champs sont de la version 3 du format.
    Fleche {
        de: Point,
        vers: Point,
        trace: Trace,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        milieu: Option<Point>,
        #[serde(default, skip_serializing_if = "est_faux")]
        double: bool,
        #[serde(default, skip_serializing_if = "ProfilDeFleche::est_classique")]
        profil: ProfilDeFleche,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// Un contour, un fond, ou les deux. `rotation` : en degrés, dans le sens des aiguilles
    /// d'une montre, autour du centre de la zone — version 5 du format.
    Rectangle {
        zone: Rect,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trace: Option<Trace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fond: Option<Couleur>,
        #[serde(default, skip_serializing_if = "est_nul")]
        rotation: f32,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// Inscrite dans `zone`, tournée comme un rectangle.
    Ellipse {
        zone: Rect,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trace: Option<Trace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fond: Option<Couleur>,
        #[serde(default, skip_serializing_if = "est_nul")]
        rotation: f32,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// Un trait à main levée, par ses points.
    Crayon {
        points: Vec<Point>,
        trace: Trace,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// Comme un crayon, mais qui teinte ce qu'il couvre au lieu de le recouvrir : un texte
    /// noir surligné reste noir.
    Surligneur { points: Vec<Point>, trace: Trace },
    /// Couvre sa zone : un aplat et une mosaïque y détruisent l'image sans la lire, une
    /// pixelisation la lit — voir le module `masque`.
    Masque {
        zone: ZoneMasque,
        motif: GenreMasque,
    },
    /// Un texte, écrit avec la police de l'outil (ADR 0006) : `position` est le coin haut
    /// gauche de sa première ligne, `taille` son cadratin en pixels. Les lignes se séparent
    /// par `\n`.
    Texte {
        position: Point,
        texte: String,
        taille: f32,
        couleur: Couleur,
        graisse: Graisse,
        /// Un liseré autour des lettres, tracé sous elles : `epaisseur` pixels dépassent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        contour: Option<Trace>,
        /// Un fond plein aux coins arrondis, sous le texte et son liseré, qui le déborde
        /// d'une marge proportionnelle à `taille` — voir le module `texte`. Version 3 du
        /// format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fond: Option<Couleur>,
        /// La pointe d'une bulle : le fond s'étire en une queue jusqu'à ce point — voir le
        /// module `texte`. Elle demande un fond. Version 4 du format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pointe: Option<Point>,
        /// L'alignement des lignes entre elles. Version 5 du format.
        #[serde(default, skip_serializing_if = "Alignement::est_a_gauche")]
        alignement: Alignement,
        /// La forme du fond, celle d'un phylactère (issue #46) : absente, le rectangle aux
        /// coins arrondis des versions 3 et 4. Elle demande un fond. Version 5 du format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        forme: Option<FormeDeBulle>,
        /// La façon dont la bulle rejoint sa pointe : absente, le triangle de la version 4.
        /// Elle demande une pointe. Version 5 du format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        queue: Option<Queue>,
        /// Le trait qui cerne le fond et sa queue. Il demande un fond. Version 5 du format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bord: Option<Trace>,
        /// Une ombre douce sous le fond et sa queue — version 5 du format —, ou, sans fond, sous
        /// les lettres et leur liseré — version 7.
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
        /// En degrés, dans le sens des aiguilles d'une montre, autour du centre des lignes. La
        /// pointe d'une bulle ne tourne pas : elle désigne un point de l'image. Version 5.
        #[serde(default, skip_serializing_if = "est_nul")]
        rotation: f32,
    },
    /// Une étape numérotée (issue #17) : une pastille pleine de `couleur`, haute de
    /// `taille` pixels et centrée en `centre`, et `numero` dessus, dans l'encre qui se lit sur
    /// elle — voir le module `etape`. Version 2 du format.
    Etape {
        numero: u32,
        centre: Point,
        taille: f32,
        forme: FormeEtape,
        couleur: Couleur,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
    /// Un projecteur (issue #44) : il voile l'image hors de sa zone, pour y mener l'œil. Les
    /// projecteurs d'un document percent un même voile, posé à la place du premier d'entre
    /// eux — voir le module `projecteur`. Version 4 du format.
    Projecteur {
        zone: Rect,
        forme: Silhouette,
        voile: Couleur,
    },
    /// Une loupe (issue #44) : les pixels de `zone`, agrandis `grossissement` fois, dans une
    /// lentille centrée en `centre`, cernée de `trace` — voir le module `loupe`. Elle lit
    /// l'image, comme la pixelisation, et jamais ce qu'un aplat ou une mosaïque détruit.
    /// Version 4 du format.
    Loupe {
        zone: RectPx,
        centre: Point,
        grossissement: u32,
        forme: Silhouette,
        trace: Trace,
        /// Ce qui relie la lentille à son détail, qu'il cerne (issue #45) : absent, rien ne
        /// les relie. Version 5 du format.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lien: Option<Lien>,
    },
    /// Un tampon (issue #53) : un dessin, vectoriel ou bitmap, contenu dans le document,
    /// étiré dans `zone`, tourné de `rotation` degrés autour de son centre comme un
    /// rectangle, à `opacite` pourcents. Rien n'en sort de sa zone — voir le module `tampon`.
    /// Version 6 du format.
    Tampon {
        zone: Rect,
        dessin: Dessin,
        #[serde(default = "opacite_pleine", skip_serializing_if = "est_pleine")]
        opacite: u8,
        #[serde(default, skip_serializing_if = "est_nul")]
        rotation: f32,
        #[serde(default, skip_serializing_if = "est_faux")]
        ombre: bool,
    },
}

fn opacite_pleine() -> u8 {
    OPACITE_PLEINE
}

fn est_pleine(opacite: &u8) -> bool {
    *opacite == OPACITE_PLEINE
}

/// L'alignement des lignes d'un texte entre elles : sur la gauche, au centre, sur la droite de
/// la plus longue (issue #46). Version 5 du format, hors la gauche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alignement {
    #[default]
    Gauche,
    Centre,
    Droite,
}

impl Alignement {
    pub const TOUS: [Alignement; 3] = [Alignement::Gauche, Alignement::Centre, Alignement::Droite];

    fn est_a_gauche(&self) -> bool {
        *self == Alignement::Gauche
    }

    /// La part de ce qui manque à une ligne pour faire la plus longue, qui se met devant
    /// elle.
    pub(crate) fn part(self) -> f32 {
        match self {
            Alignement::Gauche => 0.0,
            Alignement::Centre => 0.5,
            Alignement::Droite => 1.0,
        }
    }
}

/// La forme du fond d'une bulle — un phylactère (issue #46).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormeDeBulle {
    /// Le rectangle aux coins arrondis des versions 3 et 4.
    Arrondie,
    /// Un rectangle aux coins vifs : l'encadré d'une notice.
    Rectangle,
    /// L'ellipse qui passe par les coins du fond.
    Ovale,
    /// L'ovale bordé de festons : une pensée.
    Nuage,
    /// L'ovale hérissé de pointes : un cri, une alerte.
    Cri,
}

impl FormeDeBulle {
    pub const TOUTES: [FormeDeBulle; 5] = [
        FormeDeBulle::Arrondie,
        FormeDeBulle::Rectangle,
        FormeDeBulle::Ovale,
        FormeDeBulle::Nuage,
        FormeDeBulle::Cri,
    ];
}

/// La façon dont une bulle rejoint sa pointe (issue #46).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Queue {
    /// Le triangle de la version 4.
    Pointe,
    /// Un triangle aux côtés courbes, qui s'effile : la queue d'une bande dessinée.
    Courbe,
    /// Trois ronds qui décroissent jusqu'à la pointe : une pensée.
    Pensee,
    /// Un trait droit jusqu'à la pointe : une légende.
    Trait,
}

impl Queue {
    pub const TOUTES: [Queue; 4] = [Queue::Pointe, Queue::Courbe, Queue::Pensee, Queue::Trait];
}

/// Ce qui relie une loupe à son détail (issue #45). Chacun cerne le détail d'un cadre de la
/// forme et du trait de la lentille.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lien {
    /// Deux traits fins, qui joignent le cadre du détail à la lentille par l'extérieur.
    Net,
    /// Les mêmes, et le cadre du détail, en pointillé.
    Pointille,
    /// Le faisceau qu'ils bordent, teinté : le détail se projette dans la lentille.
    Faisceau,
    /// La lentille s'étire en une queue pleine jusqu'au détail, comme une bulle.
    Bulle,
    /// Un éclair, du détail à la lentille.
    Eclair,
}

impl Lien {
    pub const TOUS: [Lien; 5] = [
        Lien::Net,
        Lien::Pointille,
        Lien::Faisceau,
        Lien::Bulle,
        Lien::Eclair,
    ];
}

/// La forme d'un projecteur ou d'une loupe : un rectangle, ou l'ellipse qui s'y inscrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Silhouette {
    Rectangle,
    Ellipse,
}

impl Silhouette {
    pub const TOUTES: [Silhouette; 2] = [Silhouette::Rectangle, Silhouette::Ellipse];
}

/// Le plus petit et le plus grand grossissement d'une loupe. En deçà de 2, elle ne montre
/// rien de plus que l'image ; au-delà de 8, un pixel y devient un pavé qu'on ne lit plus.
pub const GROSSISSEMENT_MIN: u32 = 2;
pub const GROSSISSEMENT_MAX: u32 = 8;

fn est_faux(b: &bool) -> bool {
    !b
}

fn est_nul(v: &f32) -> bool {
    *v == 0.0
}

/// La plus grande rotation admise, en degrés, dans un sens ou dans l'autre : un tour.
pub const ROTATION_MAX: f32 = 360.0;

/// La plus grande taille de texte admise, en pixels. Au-delà, aucune image ne contient une
/// lettre entière, et les coordonnées des contours s'approchent de ce qu'un nombre à virgule
/// flottante ne représente plus : le texte ne se dessinerait pas, sans le dire.
pub const TAILLE_MAX_TEXTE: f32 = 10_000.0;

/// Le plus petit grain d'une pixelisation, en pixels. En deçà, un texte pixelisé se lit
/// presque à l'œil.
pub const GRAIN_MIN_PIXELISATION: u32 = 4;

/// Ce qu'un masque met à la place de l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "genre", rename_all = "snake_case", deny_unknown_fields)]
pub enum GenreMasque {
    /// Une couleur unie. Ne lit pas l'image.
    Aplat { couleur: Couleur },
    /// Des pavés de `grain` pixels de côté, autour de `couleur`, tirés de `graine`. Ne lit pas
    /// l'image.
    Mosaique {
        couleur: Couleur,
        grain: u32,
        graine: u32,
    },
    /// Des pavés de `grain` pixels de côté, chacun de la couleur moyenne de ce qu'il couvre
    /// (issue #20, ADR 0022). Elle **lit** l'image : un texte pixelisé peut se retrouver.
    /// Version 2 du format.
    Pixelisation { grain: u32 },
}

impl GenreMasque {
    /// Ce motif détruit-il ce qu'il couvre ? Vrai de l'aplat et de la mosaïque, qui ne lisent
    /// pas l'image ; faux de la pixelisation, qui en garde la moyenne de chaque pavé.
    pub fn detruit(&self) -> bool {
        match self {
            GenreMasque::Aplat { .. } | GenreMasque::Mosaique { .. } => true,
            GenreMasque::Pixelisation { .. } => false,
        }
    }
}

/// La zone d'un masque, en pixels entiers (ADR 0023). Elle couvre un pixel quand le centre
/// de ce pixel est dedans ou sur son bord : un pixel est couvert en entier ou pas du tout.
///
/// Dans le document, un rectangle s'écrit comme en version 1, `{ "x", "y", "largeur",
/// "hauteur" }` ; une ellipse, `{ "ellipse": { "x", "y", "largeur", "hauteur" } }`, inscrite
/// dans ce rectangle ; un contour, `{ "contour": [[x, y], …] }`, un polygone fermé dont les
/// sommets sont des coins de pixels — tracé point par point au lasso ou à main levée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ZoneLue", into = "ZoneEcrite")]
pub enum ZoneMasque {
    Rectangle(RectPx),
    /// Version 2 du format.
    Ellipse(RectPx),
    /// Au moins trois sommets. Version 2 du format.
    Contour(Vec<PointPx>),
}

/// Le plus petit nombre de sommets d'un contour.
const SOMMETS_MIN: usize = 3;

impl ZoneMasque {
    /// Le coin haut gauche de la zone : celui de son rectangle, de celui où l'ellipse est
    /// inscrite, ou le plus petit `x` et le plus petit `y` des sommets du contour. Les pavés
    /// d'une mosaïque ou d'une pixelisation se comptent depuis lui.
    pub fn coin(&self) -> PointPx {
        match self {
            ZoneMasque::Rectangle(r) | ZoneMasque::Ellipse(r) => PointPx::new(r.x, r.y),
            ZoneMasque::Contour(sommets) => PointPx::new(
                sommets.iter().map(|p| p.x).min().unwrap_or(0),
                sommets.iter().map(|p| p.y).min().unwrap_or(0),
            ),
        }
    }

    /// Le rectangle qui contient la zone.
    pub fn englobant(&self) -> RectPx {
        match self {
            ZoneMasque::Rectangle(r) | ZoneMasque::Ellipse(r) => *r,
            ZoneMasque::Contour(sommets) => {
                let coin = self.coin();
                let x1 = sommets.iter().map(|p| p.x).max().unwrap_or(0);
                let y1 = sommets.iter().map(|p| p.y).max().unwrap_or(0);
                RectPx {
                    x: coin.x,
                    y: coin.y,
                    largeur: x1 - coin.x,
                    hauteur: y1 - coin.y,
                }
            }
        }
    }

    /// La zone couvre-t-elle au moins un pixel d'une image de cette taille ? Un masque qui
    /// ne couvre rien est le pire des résultats plausibles : le document dit « masqué »,
    /// l'image dit tout.
    pub fn couvre_un_pixel(&self, largeur: u32, hauteur: u32) -> bool {
        let mut couvre = false;
        masque::segments(self, largeur, hauteur, |_, _, _| couvre = true);
        couvre
    }

    /// Le nombre de pixels que la zone couvre dans une image de cette taille.
    pub fn pixels_couverts(&self, largeur: u32, hauteur: u32) -> u64 {
        let mut n = 0;
        masque::segments(self, largeur, hauteur, |_, x0, x1| n += u64::from(x1 - x0));
        n
    }
}

/// Une zone telle qu'elle se lit : les champs de chacune des trois formes, dont une seule
/// doit être là.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ZoneLue {
    x: Option<u32>,
    y: Option<u32>,
    largeur: Option<u32>,
    hauteur: Option<u32>,
    ellipse: Option<RectPx>,
    contour: Option<Vec<PointPx>>,
}

impl TryFrom<ZoneLue> for ZoneMasque {
    type Error = String;

    fn try_from(lue: ZoneLue) -> Result<Self, String> {
        let rectangle = [lue.x, lue.y, lue.largeur, lue.hauteur];
        let formes = usize::from(rectangle.iter().any(Option::is_some))
            + usize::from(lue.ellipse.is_some())
            + usize::from(lue.contour.is_some());
        if formes != 1 {
            return Err(
                "la zone d'un masque est un rectangle { x, y, largeur, hauteur }, une \
                        { ellipse } ou un { contour }, et une seule des trois"
                    .into(),
            );
        }
        if let Some(ellipse) = lue.ellipse {
            return Ok(ZoneMasque::Ellipse(ellipse));
        }
        if let Some(contour) = lue.contour {
            return Ok(ZoneMasque::Contour(contour));
        }
        match rectangle {
            [Some(x), Some(y), Some(largeur), Some(hauteur)] => Ok(ZoneMasque::Rectangle(RectPx {
                x,
                y,
                largeur,
                hauteur,
            })),
            _ => {
                let manquants: Vec<_> = ["x", "y", "largeur", "hauteur"]
                    .iter()
                    .zip(rectangle)
                    .filter(|(_, v)| v.is_none())
                    .map(|(nom, _)| format!("« {nom} »"))
                    .collect();
                Err(format!(
                    "rectangle de masque incomplet : il manque {}",
                    manquants.join(", ")
                ))
            }
        }
    }
}

/// Une zone telle qu'elle s'écrit : un rectangle comme en version 1.
#[derive(Serialize)]
#[serde(untagged)]
enum ZoneEcrite {
    Rectangle(RectPx),
    Ellipse { ellipse: RectPx },
    Contour { contour: Vec<PointPx> },
}

impl From<ZoneMasque> for ZoneEcrite {
    fn from(zone: ZoneMasque) -> Self {
        match zone {
            ZoneMasque::Rectangle(r) => ZoneEcrite::Rectangle(r),
            ZoneMasque::Ellipse(ellipse) => ZoneEcrite::Ellipse { ellipse },
            ZoneMasque::Contour(contour) => ZoneEcrite::Contour { contour },
        }
    }
}

impl Annotation {
    /// Le nom du type, tel qu'il s'écrit dans le document.
    pub fn nom(&self) -> &'static str {
        match self {
            Annotation::Ligne { .. } => "ligne",
            Annotation::Fleche { .. } => "fleche",
            Annotation::Rectangle { .. } => "rectangle",
            Annotation::Ellipse { .. } => "ellipse",
            Annotation::Crayon { .. } => "crayon",
            Annotation::Surligneur { .. } => "surligneur",
            Annotation::Masque { .. } => "masque",
            Annotation::Texte { .. } => "texte",
            Annotation::Etape { .. } => "etape",
            Annotation::Projecteur { .. } => "projecteur",
            Annotation::Loupe { .. } => "loupe",
            Annotation::Tampon { .. } => "tampon",
        }
    }

    /// L'annotation porte-t-elle une ombre ? Celle d'une bulle comprise ; pas celle d'une
    /// loupe, qui fait partie de sa lentille.
    pub fn ombre(&self) -> bool {
        match self {
            Annotation::Ligne { ombre, .. }
            | Annotation::Fleche { ombre, .. }
            | Annotation::Rectangle { ombre, .. }
            | Annotation::Ellipse { ombre, .. }
            | Annotation::Crayon { ombre, .. }
            | Annotation::Texte { ombre, .. }
            | Annotation::Etape { ombre, .. }
            | Annotation::Tampon { ombre, .. } => *ombre,
            Annotation::Surligneur { .. }
            | Annotation::Masque { .. }
            | Annotation::Projecteur { .. }
            | Annotation::Loupe { .. } => false,
        }
    }

    /// Pose ou retire l'ombre d'une annotation qui peut en porter une ; rend faux pour une
    /// autre — un surligneur, qui multiplie, la foncerait ; un masque, un projecteur, une
    /// loupe n'en ont pas.
    pub fn ombrer(&mut self, oui: bool) -> bool {
        match self {
            Annotation::Ligne { ombre, .. }
            | Annotation::Fleche { ombre, .. }
            | Annotation::Rectangle { ombre, .. }
            | Annotation::Ellipse { ombre, .. }
            | Annotation::Crayon { ombre, .. }
            | Annotation::Texte { ombre, .. }
            | Annotation::Etape { ombre, .. }
            | Annotation::Tampon { ombre, .. } => {
                *ombre = oui;
                true
            }
            Annotation::Surligneur { .. }
            | Annotation::Masque { .. }
            | Annotation::Projecteur { .. }
            | Annotation::Loupe { .. } => false,
        }
    }

    /// La version du format qui a introduit ce qu'emploie cette annotation (ADR 0017) : son
    /// type, pour un masque sa zone et son motif, pour une flèche et un texte leur style.
    /// Pas de cas par défaut : un type, une zone ou un motif ajouté ne compile pas tant que
    /// sa version n'est pas dite ici. Un champ ajouté, lui, se dit à la main.
    pub fn version_requise(&self) -> u32 {
        if let Annotation::Fleche { profil, .. } = self {
            match profil {
                ProfilDeFleche::Classique => {}
                ProfilDeFleche::Effile | ProfilDeFleche::Ouvert => {
                    return VERSION_DES_PROFILS_DE_FLECHE;
                }
                ProfilDeFleche::Elegant | ProfilDeFleche::Chevron => {
                    return VERSION_DES_STYLES_DE_CLEANSHOT;
                }
            }
        }
        // L'ombre est de la version 7, sauf sous le fond d'une bulle, où elle est de la 5.
        let bulle_ombree = matches!(
            self,
            Annotation::Texte {
                fond: Some(_),
                ombre: true,
                ..
            }
        );
        if self.ombre() && !bulle_ombree {
            return VERSION_DE_L_OMBRE;
        }
        match self {
            Annotation::Rectangle { rotation, .. } | Annotation::Ellipse { rotation, .. } => {
                if *rotation != 0.0 {
                    VERSION_DE_LA_MISE_EN_PAGE
                } else {
                    1
                }
            }
            Annotation::Ligne { .. }
            | Annotation::Crayon { .. }
            | Annotation::Surligneur { .. } => 1,
            Annotation::Fleche { milieu, double, .. } => {
                if milieu.is_some() || *double {
                    VERSION_DES_STYLES
                } else {
                    1
                }
            }
            Annotation::Texte {
                fond,
                pointe,
                alignement,
                forme,
                queue,
                bord,
                ombre,
                rotation,
                ..
            } => {
                if *alignement != Alignement::Gauche
                    || forme.is_some()
                    || queue.is_some()
                    || bord.is_some()
                    || *ombre
                    || *rotation != 0.0
                {
                    VERSION_DE_LA_MISE_EN_PAGE
                } else if pointe.is_some() {
                    VERSION_DE_LA_NOTICE
                } else if fond.is_some() {
                    VERSION_DES_STYLES
                } else {
                    1
                }
            }
            Annotation::Masque { zone, motif } => {
                let zone = match zone {
                    ZoneMasque::Rectangle(_) => 1,
                    ZoneMasque::Ellipse(_) | ZoneMasque::Contour(_) => 2,
                };
                let motif = match motif {
                    GenreMasque::Aplat { .. } | GenreMasque::Mosaique { .. } => 1,
                    GenreMasque::Pixelisation { .. } => 2,
                };
                zone.max(motif)
            }
            Annotation::Etape { .. } => 2,
            Annotation::Loupe { lien: Some(_), .. } => VERSION_DE_LA_MISE_EN_PAGE,
            Annotation::Projecteur { .. } | Annotation::Loupe { .. } => VERSION_DE_LA_NOTICE,
            Annotation::Tampon { .. } => VERSION_DES_TAMPONS,
        }
    }

    pub fn est_un_masque(&self) -> bool {
        matches!(self, Annotation::Masque { .. })
    }

    /// L'annotation décalée de (`dx`, `dy`) pixels entiers : celle d'une capture qu'on accole
    /// à une autre (ADR 0036), ou qu'on ramène au coin de ce qu'il en reste (ADR 0059). Un masque reste sur la grille et
    /// couvre, décalés, exactement les mêmes pixels. `None` si une zone de masque sortirait
    /// des entiers de la grille : la ramener au bord en changerait les pixels couverts.
    pub fn decalee(&self, dx: i64, dy: i64) -> Option<Annotation> {
        let sur_la_grille = |v: u32, d: i64| u32::try_from(i64::from(v) + d).ok();
        let (fx, fy) = (dx as f32, dy as f32);
        let decale = |p: Point| Point::new(p.x + fx, p.y + fy);
        let rect = |r: RectPx| {
            Some(RectPx {
                x: sur_la_grille(r.x, dx)?,
                y: sur_la_grille(r.y, dy)?,
                ..r
            })
        };
        let mut a = self.clone();
        match &mut a {
            Annotation::Ligne { de, vers, .. } => {
                *de = decale(*de);
                *vers = decale(*vers);
            }
            Annotation::Fleche {
                de, vers, milieu, ..
            } => {
                *de = decale(*de);
                *vers = decale(*vers);
                if let Some(m) = milieu {
                    *m = decale(*m);
                }
            }
            Annotation::Rectangle { zone, .. }
            | Annotation::Ellipse { zone, .. }
            | Annotation::Projecteur { zone, .. }
            | Annotation::Tampon { zone, .. } => {
                zone.x += fx;
                zone.y += fy;
            }
            Annotation::Loupe { zone, centre, .. } => {
                *zone = rect(*zone)?;
                *centre = decale(*centre);
            }
            Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => {
                for p in points {
                    *p = decale(*p);
                }
            }
            Annotation::Masque { zone, .. } => {
                *zone = match zone {
                    ZoneMasque::Rectangle(r) => ZoneMasque::Rectangle(rect(*r)?),
                    ZoneMasque::Ellipse(r) => ZoneMasque::Ellipse(rect(*r)?),
                    ZoneMasque::Contour(sommets) => ZoneMasque::Contour(
                        sommets
                            .iter()
                            .map(|s| {
                                Some(PointPx::new(
                                    sur_la_grille(s.x, dx)?,
                                    sur_la_grille(s.y, dy)?,
                                ))
                            })
                            .collect::<Option<_>>()?,
                    ),
                };
            }
            Annotation::Texte {
                position, pointe, ..
            } => {
                *position = decale(*position);
                if let Some(p) = pointe {
                    *p = decale(*p);
                }
            }
            Annotation::Etape { centre, .. } => *centre = decale(*centre),
        }
        Some(a)
    }
}

/// L'empreinte SHA-256 d'une suite d'octets, en hexadécimal minuscule.
pub fn empreinte_sha256(octets: &[u8]) -> String {
    Sha256::digest(octets)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

/// Ce qu'il faut lire d'un document avant de le lire en entier : assez pour dire « ce n'en
/// est pas un » ou « il est trop récent », plutôt que « champ inconnu ».
#[derive(Deserialize)]
struct Entete {
    format: String,
    version: u32,
}

impl Document {
    /// Un document sans annotation pour ce fichier PNG, nommé `fichier` relativement au
    /// dossier où le document sera rangé.
    pub fn nouveau(
        fichier: &str,
        octets_png: &[u8],
    ) -> Result<(Document, Vec<Avertissement>), Erreur> {
        let lue = decoder_png(octets_png)?;
        let document = Document::de_l_origine(Origine {
            fichier: fichier.to_owned(),
            sha256: empreinte_sha256(octets_png),
            largeur: lue.image.largeur(),
            hauteur: lue.image.hauteur(),
        });
        document.valider()?;
        Ok((document, lue.avertissements))
    }

    /// Un document sans annotation pour cette image d'origine.
    pub fn de_l_origine(origine: Origine) -> Document {
        Document {
            format: FORMAT.to_owned(),
            origine,
            provenance: None,
            annotations: Vec::new(),
            objets: Objets::new(),
            cadre: None,
            rognage: None,
            illustration: None,
            cotes: vec![],
            reperes: None,
        }
    }

    /// La version dans laquelle ce document s'écrit : la plus ancienne qui contient tout ce
    /// qu'il emploie (ADR 0017).
    pub fn version(&self) -> u32 {
        let cadre = self.cadre.as_ref().map(Cadre::version_requise);
        let reperes = self.reperes.as_ref().map(|_| VERSION_DE_LA_MISE_EN_PAGE);
        let rognage = self.rognage.map(|_| VERSION_DU_ROGNAGE);
        self.annotations
            .iter()
            .map(Annotation::version_requise)
            .chain(cadre)
            .chain(reperes)
            .chain(rognage)
            .chain((!self.cotes.is_empty() || !self.objets.is_empty()).then_some(11))
            .chain(self.illustration.as_ref().map(|_| VERSION_ILLUSTRATION))
            .max()
            .unwrap_or(1)
    }

    /// Lit un document. Refuse ce qui n'en est pas un, une version inconnue, un champ ou un
    /// type d'annotation inconnu, ce que sa version n'a pas, et ce qui se lit mais ne se rend
    /// pas.
    pub fn lire(json: &str) -> Result<Document, Erreur> {
        let entete: Entete =
            serde_json::from_str(json).map_err(|e| Erreur::Lecture(e.to_string()))?;
        if entete.format != FORMAT {
            return Err(Erreur::Lecture(format!(
                "le champ « format » vaut « {} », attendu « {FORMAT} »",
                entete.format
            )));
        }
        if !(1..=VERSION).contains(&entete.version) {
            return Err(Erreur::VersionInconnue(entete.version));
        }
        let lu: Lu = serde_json::from_str(json).map_err(|e| Erreur::Lecture(e.to_string()))?;
        // Ce que la version déclarée n'a pas, la version de l'outil qui la lit le refuserait
        // pour « type inconnu » : le rendre ici ferait d'un même document une image dans un
        // outil et un refus dans l'autre.
        for (i, annotation) in lu.annotations.iter().enumerate() {
            let requise = annotation.version_requise();
            if requise > lu.version {
                // Un masque, une flèche, un texte sont de la version 1 ; une zone, un motif,
                // un style peut ne pas l'être.
                let quoi = match annotation {
                    _ if requise == VERSION_DE_L_OMBRE && annotation.ombre() => "cette ombre",
                    Annotation::Fleche { profil, .. }
                        if !profil.est_classique() && requise >= VERSION_DES_PROFILS_DE_FLECHE =>
                    {
                        "ce profil de flèche"
                    }
                    Annotation::Masque { .. } => "cette zone ou ce motif de masque",
                    Annotation::Fleche { .. } => "cette courbe ou cette double pointe",
                    Annotation::Rectangle { .. } | Annotation::Ellipse { .. } => "cette rotation",
                    Annotation::Texte { .. } if requise >= VERSION_DE_LA_MISE_EN_PAGE => {
                        "cette rotation, cet alignement ou cette forme de bulle"
                    }
                    Annotation::Texte {
                        pointe: Some(_), ..
                    } => "cette pointe de bulle",
                    Annotation::Texte { .. } => "ce fond de texte",
                    Annotation::Loupe { lien: Some(_), .. }
                        if lu.version >= VERSION_DE_LA_NOTICE =>
                    {
                        "ce lien de loupe"
                    }
                    _ => "ce type",
                };
                return Err(Erreur::DocumentInvalide(format!(
                    "annotation n° {} ({}) : {quoi} est de la version {requise} du format, et \
                     le document se déclare en version {}",
                    i + 1,
                    annotation.nom(),
                    lu.version
                )));
            }
        }
        if let Some(cadre) = &lu.cadre
            && cadre.version_requise() > lu.version
        {
            let (quoi, requise) = if lu.version < VERSION_DU_CADRE {
                ("le cadre", VERSION_DU_CADRE)
            } else {
                ("le fond dégradé du cadre", cadre.version_requise())
            };
            return Err(Erreur::DocumentInvalide(format!(
                "{quoi} est de la version {requise} du format, et le document se déclare en \
                 version {}",
                lu.version
            )));
        }
        if lu.reperes.is_some() && lu.version < VERSION_DE_LA_MISE_EN_PAGE {
            return Err(Erreur::DocumentInvalide(format!(
                "les repères sont de la version {VERSION_DE_LA_MISE_EN_PAGE} du format, et le \
                 document se déclare en version {}",
                lu.version
            )));
        }
        if !lu.objets.is_empty() && lu.version < 11 {
            return Err(Erreur::DocumentInvalide(
                "les propriétés des objets exigent la version 11".into(),
            ));
        }
        if !lu.cotes.is_empty() && lu.version < 11 {
            return Err(Erreur::DocumentInvalide(
                "les cotes exigent la version 11".into(),
            ));
        }
        if lu.illustration.is_some() && lu.version < VERSION_ILLUSTRATION {
            return Err(Erreur::DocumentInvalide(
                "la simplification est de la version 11 du format".into(),
            ));
        }
        if lu.rognage.is_some() && lu.version < VERSION_DU_ROGNAGE {
            return Err(Erreur::DocumentInvalide(format!(
                "le rognage est de la version {VERSION_DU_ROGNAGE} du format, et le document se \
                 déclare en version {}",
                lu.version
            )));
        }
        let document = Document {
            format: lu.format,
            origine: lu.origine,
            provenance: lu.provenance,
            annotations: lu.annotations,
            objets: lu.objets,
            cadre: lu.cadre,
            rognage: lu.rognage,
            illustration: lu.illustration,
            cotes: lu.cotes,
            reperes: lu.reperes,
        };
        document.valider()?;
        Ok(document)
    }

    /// Écrit le document, indenté : il doit se lire et se comparer sans l'outil.
    pub fn ecrire(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("un document s'écrit toujours");
        json.push('\n');
        json
    }

    /// La part de l'image d'origine que montre l'image aplatie : la zone du rognage, ou
    /// l'image entière.
    pub fn zone_gardee(&self) -> RectPx {
        self.rognage.unwrap_or(RectPx {
            x: 0,
            y: 0,
            largeur: self.origine.largeur,
            hauteur: self.origine.hauteur,
        })
    }

    /// Où la [zone gardée](Self::zone_gardee) de l'image d'origine se pose dans l'image
    /// aplatie, et la taille de celle-ci : ce qu'il faut à l'éditeur pour passer d'un point de l'une à un point de l'autre.
    pub fn emprise(&self) -> Emprise {
        let RectPx {
            largeur, hauteur, ..
        } = self.zone_gardee();
        match &self.cadre {
            Some(cadre) => cadre.emprise(largeur, hauteur),
            None => Emprise::sans_cadre(largeur, hauteur),
        }
    }

    /// Vérifie que ce que le document décrit se rend. Appelée à la lecture, et de nouveau
    /// avant chaque rendu : un document construit en mémoire n'est pas passé par la lecture.
    pub fn valider(&self) -> Result<(), Erreur> {
        let invalide = |m: String| Err(Erreur::DocumentInvalide(m));
        self.valider_objets()?;
        if self.format != FORMAT {
            return invalide(format!("format « {} », attendu « {FORMAT} »", self.format));
        }
        let o = &self.origine;
        valider_chemin(&o.fichier).map_err(|raison| {
            Erreur::DocumentInvalide(format!(
                "chemin de l'image d'origine « {} » : {raison}",
                o.fichier
            ))
        })?;
        if o.sha256.len() != 64
            || !o
                .sha256
                .bytes()
                .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
        {
            return invalide(
                "l'empreinte de l'image d'origine n'est pas un SHA-256 en hexadécimal minuscule"
                    .into(),
            );
        }
        if o.largeur == 0 || o.hauteur == 0 {
            return invalide(format!(
                "image d'origine vide ({} × {})",
                o.largeur, o.hauteur
            ));
        }
        if let Some(provenance) = &self.provenance
            && !est_une_date_rfc3339(&provenance.date)
        {
            return invalide(format!(
                "date de provenance « {} » : attendue au format 2026-11-19T14:02:11+01:00",
                provenance.date
            ));
        }
        for (i, annotation) in self.annotations.iter().enumerate() {
            if let Err(raison) = annotation.valider(o.largeur, o.hauteur) {
                return invalide(format!(
                    "annotation n° {} ({}) : {raison}",
                    i + 1,
                    annotation.nom()
                ));
            }
        }
        valider_les_projecteurs(&self.annotations).map_err(Erreur::DocumentInvalide)?;
        if let Some(reperes) = &self.reperes {
            reperes
                .valider(o.largeur, o.hauteur)
                .map_err(|raison| Erreur::DocumentInvalide(format!("repères : {raison}")))?;
        }
        if self.cotes.len() > 512 || !self.cotes.iter().all(|c| c.valide(o.largeur, o.hauteur)) {
            return Err(Erreur::DocumentInvalide("cotation incorrecte".into()));
        }
        if let Some(i) = &self.illustration {
            i.verifier(o.largeur, o.hauteur)
                .map_err(Erreur::DocumentInvalide)?;
        }
        if let Some(z) = self.rognage {
            // Une zone qui sort de l'image n'est pas ramenée à elle : on montrerait moins, ou
            // autre chose, que ce que le document dit garder.
            let dedans = z.dans(o.largeur, o.hauteur)
                == Some((
                    z.x,
                    z.y,
                    z.x.saturating_add(z.largeur),
                    z.y.saturating_add(z.hauteur),
                ));
            if !dedans {
                return invalide(format!(
                    "rognage : la zone {} × {} en ({}, {}) doit être dans l'image, qui fait \
                     {} × {}, et d'un pixel au moins",
                    z.largeur, z.hauteur, z.x, z.y, o.largeur, o.hauteur
                ));
            }
        }
        if let Some(cadre) = &self.cadre {
            let gardee = self.zone_gardee();
            cadre
                .valider(gardee.largeur, gardee.hauteur)
                .map_err(|raison| Erreur::DocumentInvalide(format!("cadre : {raison}")))?;
        }
        Ok(())
    }
}

/// Le chemin de l'image d'origine doit se résoudre de la même façon sous macOS, Windows et
/// Linux : relatif au dossier du document, séparé par des `/`. Un chemin écrit à la façon de
/// Windows, ou absolu, désignerait sur l'autre machine un fichier qui n'existe pas — ou un
/// autre.
fn valider_chemin(chemin: &str) -> Result<(), String> {
    if chemin.is_empty() {
        return Err("vide".into());
    }
    if chemin.contains('\\') {
        return Err(
            "il contient « \\ » : les dossiers se séparent par « / » sur tous les systèmes".into(),
        );
    }
    let lettre_de_lecteur = chemin.len() >= 2
        && chemin.as_bytes()[0].is_ascii_alphabetic()
        && chemin.as_bytes()[1] == b':';
    if chemin.starts_with('/') || lettre_de_lecteur {
        return Err("absolu : il doit être relatif au dossier du document".into());
    }
    if chemin
        .split('/')
        .any(|partie| partie.is_empty() || partie == ".")
    {
        return Err("il contient un élément vide ou « . »".into());
    }
    if chemin.split('/').next_back() == Some("..") {
        return Err("il désigne un dossier, pas un fichier".into());
    }
    Ok(())
}

/// `AAAA-MM-JJTHH:MM:SS`, suivi de `Z` ou d'un décalage `±HH:MM` : la date de provenance
/// telle que l'outil l'écrit. Une date qu'on ne sait pas relire trierait mal une
/// bibliothèque, sans que rien ne le dise.
fn est_une_date_rfc3339(date: &str) -> bool {
    let octets = date.as_bytes();
    let chiffres = |de: usize, a: usize| octets[de..a].iter().all(u8::is_ascii_digit);
    if octets.len() < 20 || !date.is_ascii() {
        return false;
    }
    let corps = chiffres(0, 4)
        && octets[4] == b'-'
        && chiffres(5, 7)
        && octets[7] == b'-'
        && chiffres(8, 10)
        && octets[10] == b'T'
        && chiffres(11, 13)
        && octets[13] == b':'
        && chiffres(14, 16)
        && octets[16] == b':'
        && chiffres(17, 19);
    let decalage = match &octets[19..] {
        [b'Z'] => true,
        [b'+' | b'-', _, _, b':', _, _] => chiffres(20, 22) && chiffres(23, 25),
        _ => false,
    };
    corps && decalage
}

impl Origine {
    /// Refuse des octets qui ne sont pas ceux du fichier que le document désigne.
    ///
    /// Sans cette garde, un document posé à côté d'une autre image de même taille se
    /// rendrait sans erreur — ses masques à l'endroit où le secret était dans la première,
    /// pas là où il est dans la seconde.
    pub fn verifier(&self, octets_png: &[u8]) -> Result<(), Erreur> {
        let trouvee = empreinte_sha256(octets_png);
        if trouvee != self.sha256 {
            return Err(Erreur::OrigineDifferente(format!(
                "« {} » n'est pas l'image que ce document annote : empreinte {trouvee}, attendue {}",
                self.fichier, self.sha256
            )));
        }
        Ok(())
    }
}

impl Trace {
    fn valider(&self) -> Result<(), String> {
        if !self.epaisseur.is_finite() || self.epaisseur <= 0.0 {
            return Err(format!(
                "épaisseur de trait {} : elle doit être positive",
                self.epaisseur
            ));
        }
        Ok(())
    }
}

impl Rect {
    fn valider(&self) -> Result<(), String> {
        let fini = [self.x, self.y, self.largeur, self.hauteur]
            .iter()
            .all(|v| v.is_finite());
        if !fini || self.largeur <= 0.0 || self.hauteur <= 0.0 {
            return Err(format!(
                "zone {} × {} en ({}, {}) : il lui faut une largeur et une hauteur positives",
                self.largeur, self.hauteur, self.x, self.y
            ));
        }
        Ok(())
    }
}

fn valider_points(points: &[Point], minimum: usize) -> Result<(), String> {
    if points.len() < minimum {
        return Err(format!(
            "{} point(s), il en faut au moins {minimum}",
            points.len()
        ));
    }
    if !points.iter().all(|p| p.est_fini()) {
        return Err("une coordonnée n'est pas un nombre fini".into());
    }
    Ok(())
}

impl Annotation {
    pub(crate) fn valider(&self, largeur: u32, hauteur: u32) -> Result<(), String> {
        match self {
            Annotation::Ligne {
                de, vers, trace, ..
            } => {
                valider_points(&[*de, *vers], 2)?;
                if de == vers {
                    return Err("ses deux extrémités sont confondues".into());
                }
                trace.valider()
            }
            Annotation::Fleche {
                de,
                vers,
                trace,
                milieu,
                ..
            } => {
                valider_points(&[*de, *vers], 2)?;
                if de == vers {
                    return Err("ses deux extrémités sont confondues".into());
                }
                if milieu.is_some_and(|m| !m.est_fini()) {
                    return Err("son milieu n'est pas fait de nombres finis".into());
                }
                trace.valider()
            }
            Annotation::Rectangle {
                zone,
                trace,
                fond,
                rotation,
                ..
            }
            | Annotation::Ellipse {
                zone,
                trace,
                fond,
                rotation,
                ..
            } => {
                zone.valider()?;
                valider_la_rotation(*rotation)?;
                if trace.is_none() && fond.is_none() {
                    return Err("ni contour ni fond : elle ne dessinerait rien".into());
                }
                trace.map_or(Ok(()), |t| t.valider())
            }
            Annotation::Crayon { points, trace, .. } | Annotation::Surligneur { points, trace } => {
                valider_points(points, 2)?;
                trace.valider()
            }
            Annotation::Masque { zone, motif } => {
                if let ZoneMasque::Contour(sommets) = zone
                    && sommets.len() < SOMMETS_MIN
                {
                    return Err(format!(
                        "contour de {} sommet(s), il en faut au moins {SOMMETS_MIN}",
                        sommets.len()
                    ));
                }
                // Un masque qui ne couvre rien est le pire des résultats plausibles : le
                // document dit « masqué », l'image dit tout.
                if !zone.couvre_un_pixel(largeur, hauteur) {
                    let r = zone.englobant();
                    return Err(format!(
                        "zone {} × {} en ({}, {}) : elle ne couvre aucun pixel d'une image de \
                         {largeur} × {hauteur}",
                        r.largeur, r.hauteur, r.x, r.y
                    ));
                }
                let couleur = match motif {
                    GenreMasque::Aplat { couleur } => couleur,
                    GenreMasque::Mosaique { couleur, grain, .. } => {
                        if *grain == 0 {
                            return Err("mosaïque de grain 0 : il faut au moins 1 pixel".into());
                        }
                        couleur
                    }
                    GenreMasque::Pixelisation { grain } => {
                        if *grain < GRAIN_MIN_PIXELISATION {
                            return Err(format!(
                                "pixelisation de grain {grain} : il faut au moins \
                                 {GRAIN_MIN_PIXELISATION} pixels, en deçà la zone se lit presque"
                            ));
                        }
                        return Ok(());
                    }
                };
                if !couleur.est_opaque() {
                    return Err(format!(
                        "couleur {couleur} translucide : un masque est opaque, sans quoi il \
                         laisse voir ce qu'il couvre"
                    ));
                }
                Ok(())
            }
            Annotation::Texte {
                position,
                texte: contenu,
                taille,
                graisse,
                contour,
                fond,
                pointe,
                forme,
                queue,
                bord,
                rotation,
                ..
            } => {
                valider_points(&[*position], 1)?;
                valider_la_rotation(*rotation)?;
                if fond.is_none() {
                    if forme.is_some() {
                        return Err(
                            "une forme de bulle sans fond : elle n'aurait rien à former".into()
                        );
                    }
                    if bord.is_some() {
                        return Err("un bord sans fond : il n'aurait rien à cerner".into());
                    }
                }
                if queue.is_some() && pointe.is_none() {
                    return Err("une queue sans pointe : elle n'aurait nulle part où aller".into());
                }
                bord.map_or(Ok(()), |t| t.valider())?;
                if let Some(pointe) = pointe {
                    if fond.is_none() {
                        return Err(
                            "une pointe sans fond : une bulle est un texte encadré qui pointe"
                                .into(),
                        );
                    }
                    if !pointe.est_fini() {
                        return Err("sa pointe n'est pas faite de nombres finis".into());
                    }
                }
                if !taille.is_finite() || *taille <= 0.0 || *taille > TAILLE_MAX_TEXTE {
                    return Err(format!(
                        "taille {taille} : elle doit être positive, et d'au plus \
                         {TAILLE_MAX_TEXTE} pixels"
                    ));
                }
                contour.map_or(Ok(()), |t| t.valider())?;
                // La même mise en page que le dessin : ce qui est accepté ici s'écrit.
                let mise = texte::mettre_en_page(contenu, *graisse)?;
                if mise.chemin(Point::new(0.0, 0.0), 1.0)?.is_none() {
                    return Err("aucun signe visible : il ne dessinerait rien".into());
                }
                Ok(())
            }
            Annotation::Etape {
                numero,
                centre,
                taille,
                forme,
                ..
            } => {
                valider_points(&[*centre], 1)?;
                if !taille.is_finite() || *taille <= 0.0 || *taille > TAILLE_MAX_ETAPE {
                    return Err(format!(
                        "taille {taille} : elle doit être positive, et d'au plus \
                         {TAILLE_MAX_ETAPE} pixels"
                    ));
                }
                // La même pastille que le dessin : ce qui est accepté ici se dessine.
                etape::pastille(*centre, *numero, *taille, *forme).map(|_| ())
            }
            Annotation::Projecteur { zone, voile, .. } => {
                zone.valider()?;
                if voile.a == 0 {
                    return Err(format!(
                        "voile {voile} transparent : le projecteur ne montrerait rien"
                    ));
                }
                Ok(())
            }
            Annotation::Loupe {
                zone,
                centre,
                grossissement,
                trace,
                ..
            } => {
                valider_points(&[*centre], 1)?;
                if !(GROSSISSEMENT_MIN..=GROSSISSEMENT_MAX).contains(grossissement) {
                    return Err(format!(
                        "grossissement {grossissement} : il va de {GROSSISSEMENT_MIN} à \
                         {GROSSISSEMENT_MAX}"
                    ));
                }
                // Une loupe sur ce qui n'est pas l'image agrandirait du vide, et le dirait
                // agrandi.
                let dans_l_image = zone.largeur > 0
                    && zone.hauteur > 0
                    && u64::from(zone.x) + u64::from(zone.largeur) <= u64::from(largeur)
                    && u64::from(zone.y) + u64::from(zone.hauteur) <= u64::from(hauteur);
                if !dans_l_image {
                    return Err(format!(
                        "zone {} × {} en ({}, {}) : elle doit tenir dans l'image de {largeur} × \
                         {hauteur}, et n'être pas vide",
                        zone.largeur, zone.hauteur, zone.x, zone.y
                    ));
                }
                trace.valider()
            }
            Annotation::Tampon {
                zone,
                dessin,
                opacite,
                rotation,
                ..
            } => {
                zone.valider()?;
                valider_la_rotation(*rotation)?;
                tampon::valider_l_opacite(*opacite)?;
                dessin.valider()
            }
        }
    }
}

/// Une rotation, en degrés : un nombre fini, d'au plus un tour dans un sens ou dans l'autre.
fn valider_la_rotation(rotation: f32) -> Result<(), String> {
    if !rotation.is_finite() || rotation.abs() > ROTATION_MAX {
        return Err(format!(
            "rotation {rotation} : un nombre de degrés, de -{ROTATION_MAX} à {ROTATION_MAX}"
        ));
    }
    Ok(())
}

/// Ce que les projecteurs d'un document doivent avoir en commun : ils percent un même voile,
/// qui n'a qu'une couleur. Deux voiles différents seraient l'un ignoré, sans que rien ne le
/// dise.
fn valider_les_projecteurs(annotations: &[Annotation]) -> Result<(), String> {
    let mut voiles = annotations.iter().filter_map(|a| match a {
        Annotation::Projecteur { voile, .. } => Some(*voile),
        _ => None,
    });
    if let Some(premier) = voiles.next()
        && let Some(autre) = voiles.find(|v| *v != premier)
    {
        return Err(format!(
            "projecteurs de voiles différents, {premier} et {autre} : ils percent un même \
             voile, d'une seule couleur"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texte::Graisse;
    use crate::{FormeEtape, ImageRvba, encoder_png};

    fn png() -> Vec<u8> {
        encoder_png(&ImageRvba::new(20, 10, [9, 8, 7, 255].repeat(200)).unwrap()).unwrap()
    }

    /// Un document complet, une annotation de chaque type, tel qu'un humain l'écrirait.
    fn exemple() -> String {
        format!(
            r##"{{
  "format": "capture-craft/document",
  "version": 1,
  "origine": {{ "fichier": "origine.png", "sha256": "{}", "largeur": 20, "hauteur": 10 }},
  "annotations": [
    {{ "type": "ligne", "de": [1, 1], "vers": [5, 5], "trace": {{ "couleur": "#ff0000", "epaisseur": 2 }} }},
    {{ "type": "fleche", "de": [1, 1], "vers": [9, 1], "trace": {{ "couleur": "#ff000080", "epaisseur": 1.5 }} }},
    {{ "type": "rectangle", "zone": {{ "x": 1, "y": 1, "largeur": 4, "hauteur": 3 }}, "fond": "#00ff00" }},
    {{ "type": "ellipse", "zone": {{ "x": 1, "y": 1, "largeur": 4, "hauteur": 3 }}, "trace": {{ "couleur": "#0000ff", "epaisseur": 1 }} }},
    {{ "type": "crayon", "points": [[0, 0], [1, 2], [3, 1]], "trace": {{ "couleur": "#000000", "epaisseur": 3 }} }},
    {{ "type": "surligneur", "points": [[0, 5], [19, 5]], "trace": {{ "couleur": "#ffff00", "epaisseur": 4 }} }},
    {{ "type": "masque", "zone": {{ "x": 2, "y": 2, "largeur": 6, "hauteur": 3 }}, "motif": {{ "genre": "aplat", "couleur": "#000000" }} }},
    {{ "type": "masque", "zone": {{ "x": 10, "y": 2, "largeur": 6, "hauteur": 3 }}, "motif": {{ "genre": "mosaique", "couleur": "#808080", "grain": 2, "graine": 42 }} }},
    {{ "type": "texte", "position": [1, 1], "texte": "Étape 1\nà vérifier", "taille": 6, "couleur": "#ff0000", "graisse": "grasse", "contour": {{ "couleur": "#ffffff", "epaisseur": 1 }} }}
  ]
}}"##,
            empreinte_sha256(&png())
        )
    }

    /// Le même document en version 2, avec une étape numérotée de chaque forme à la fin.
    fn exemple_v2() -> String {
        exemple()
            .replacen(r#""version": 1"#, r#""version": 2"#, 1)
            .replacen(
                "\n  ]\n}",
                r##",
    { "type": "etape", "numero": 12, "centre": [10, 5], "taille": 8, "forme": "cercle", "couleur": "#e5484d" },
    { "type": "etape", "numero": 0, "centre": [4.5, 4], "taille": 6, "forme": "carre", "couleur": "#ffd60a80" }
  ]
}"##,
                1,
            )
    }

    /// Le même document en version 3 : une flèche courbe à double pointe, une flèche
    /// droite à double pointe, et un texte sur un fond, à la fin.
    fn exemple_v3() -> String {
        exemple_v2()
            .replacen(r#""version": 2"#, r#""version": 3"#, 1)
            .replacen(
                "\n  ]\n}",
                r##",
    { "type": "fleche", "de": [1, 8], "vers": [19, 8], "trace": { "couleur": "#0090ff", "epaisseur": 1 }, "milieu": [10, 2], "double": true },
    { "type": "fleche", "de": [1, 9], "vers": [19, 9], "trace": { "couleur": "#0090ff", "epaisseur": 1 }, "double": true },
    { "type": "texte", "position": [2, 2], "texte": "Ok", "taille": 5, "couleur": "#ffffff", "graisse": "grasse", "fond": "#e5484d" }
  ]
}"##,
                1,
            )
    }

    /// Le même document en version 4 : un projecteur, une loupe et une bulle à la fin, et un
    /// cadre au fond dégradé.
    fn exemple_v4() -> String {
        exemple_v3()
            .replacen(r#""version": 3"#, r#""version": 4"#, 1)
            .replacen(
                "\n  ]\n}",
                r##",
    { "type": "projecteur", "zone": { "x": 2, "y": 2, "largeur": 8, "hauteur": 5 }, "forme": "ellipse", "voile": "#00000080" },
    { "type": "loupe", "zone": { "x": 1, "y": 1, "largeur": 3, "hauteur": 2 }, "centre": [14, 5], "grossissement": 2, "forme": "rectangle", "trace": { "couleur": "#ffffff", "epaisseur": 1 } },
    { "type": "texte", "position": [2, 2], "texte": "Ici", "taille": 4, "couleur": "#ffffff", "graisse": "grasse", "fond": "#0090ff", "pointe": [16, 9] }
  ],
  "cadre": { "marge": 6, "degrade": { "couleurs": ["#6366f1", "#a855f7", "#ec4899"], "sens": "bas-droite" } }
}"##,
                1,
            )
    }

    /// La version 5 : un rectangle et une ellipse tournés, un phylactère, une loupe liée à son
    /// détail, des repères — un de chaque.
    fn exemple_v5() -> String {
        exemple_v4()
            .replacen(r#""version": 4"#, r#""version": 5"#, 1)
            .replacen(
                "\n  ],\n  \"cadre\"",
                r##",
    { "type": "rectangle", "zone": { "x": 2, "y": 2, "largeur": 8, "hauteur": 4 }, "trace": { "couleur": "#e5484d", "epaisseur": 1 }, "rotation": 30 },
    { "type": "ellipse", "zone": { "x": 2, "y": 2, "largeur": 8, "hauteur": 4 }, "fond": "#0090ff", "rotation": -45 },
    { "type": "texte", "position": [3, 3], "texte": "Là\nici", "taille": 3, "couleur": "#111111", "graisse": "grasse", "fond": "#ffffff", "pointe": [18, 9], "alignement": "centre", "forme": "nuage", "queue": "pensee", "bord": { "couleur": "#111111", "epaisseur": 0.5 }, "ombre": true, "rotation": 8 },
    { "type": "loupe", "zone": { "x": 1, "y": 6, "largeur": 2, "hauteur": 2 }, "centre": [15, 3], "grossissement": 2, "forme": "ellipse", "trace": { "couleur": "#ffffff", "epaisseur": 1 }, "lien": "faisceau" }
  ],
  "cadre""##,
                1,
            )
            .replacen(
                "\n}",
                r#",
  "reperes": { "verticaux": [4, 10.5], "horizontaux": [5] }
}"#,
                1,
            )
    }

    /// Un tampon bitmap : un pixel rouge et un transparent.
    fn tampon_bitmap() -> String {
        let image = ImageRvba::new(2, 1, vec![255, 0, 0, 255, 0, 0, 0, 0]).unwrap();
        String::from(crate::ImageDeTampon::depuis_image(&image).unwrap())
    }

    /// La version 6 : un tampon vectoriel tourné et translucide, et un tampon bitmap.
    fn exemple_v6() -> String {
        exemple_v5()
            .replacen(r#""version": 5"#, r#""version": 6"#, 1)
            .replacen(
                "\n  ],\n  \"cadre\"",
                &format!(
                    r##",
    {{ "type": "tampon", "zone": {{ "x": 2, "y": 2, "largeur": 6, "hauteur": 6 }}, "dessin": {{ "vecteur": {{ "largeur": 100, "hauteur": 100, "formes": [ {{ "chemin": "M50 4 C75 4 96 25 96 50 C96 75 75 96 50 96 C25 96 4 75 4 50 C4 25 25 4 50 4 Z", "fond": "#30a46c" }}, {{ "chemin": "M29 51 L44 66 L72 36", "trace": {{ "couleur": "#ffffff", "epaisseur": 10 }} }} ] }} }}, "opacite": 80, "rotation": -8 }},
    {{ "type": "tampon", "zone": {{ "x": 12, "y": 4, "largeur": 4, "hauteur": 2 }}, "dessin": {{ "image": "{}" }} }}
  ],
  "cadre""##,
                    tampon_bitmap()
                ),
                1,
            )
    }

    /// La version 7 : l'ombre de chaque annotation qui en porte une — une ligne, une flèche
    /// courbe, un rectangle, une ellipse, un crayon, un texte sans fond, une étape, un tampon.
    fn exemple_v7() -> String {
        exemple_v6()
            .replacen(r#""version": 6"#, r#""version": 7"#, 1)
            .replacen(
                "\n  ],\n  \"cadre\"",
                r##",
    { "type": "ligne", "de": [2, 3], "vers": [18, 3], "trace": { "couleur": "#e5484d", "epaisseur": 1 }, "ombre": true },
    { "type": "fleche", "de": [2, 9], "vers": [18, 9], "trace": { "couleur": "#0090ff", "epaisseur": 1 }, "milieu": [10, 6], "ombre": true },
    { "type": "rectangle", "zone": { "x": 3, "y": 3, "largeur": 6, "hauteur": 4 }, "trace": { "couleur": "#30a46c", "epaisseur": 1 }, "ombre": true },
    { "type": "ellipse", "zone": { "x": 11, "y": 2, "largeur": 6, "hauteur": 5 }, "fond": "#ffd60a", "ombre": true },
    { "type": "crayon", "points": [[2, 7], [6, 8], [9, 7]], "trace": { "couleur": "#111111", "epaisseur": 1 }, "ombre": true },
    { "type": "texte", "position": [4, 1], "texte": "Ok", "taille": 4, "couleur": "#ffffff", "graisse": "grasse", "ombre": true },
    { "type": "etape", "numero": 3, "centre": [15, 5], "taille": 6, "forme": "cercle", "couleur": "#f76b15", "ombre": true },
    { "type": "tampon", "zone": { "x": 6, "y": 4, "largeur": 4, "hauteur": 4 }, "dessin": { "vecteur": { "largeur": 10, "hauteur": 10, "formes": [ { "chemin": "M0 0 L10 0 L10 10 Z", "fond": "#111111" } ] } }, "ombre": true }
  ],
  "cadre""##,
                1,
            )
    }

    fn refus(json: &str) -> Erreur {
        Document::lire(json).expect_err("ce document aurait dû être refusé")
    }

    fn remplacer_v2(de: &str, par: &str) -> String {
        let json = exemple_v2();
        assert!(json.contains(de), "« {de} » absent de l'exemple");
        json.replacen(de, par, 1)
    }

    fn version_ecrite(document: &Document) -> u64 {
        let ecrit: serde_json::Value = serde_json::from_str(&document.ecrire()).unwrap();
        ecrit["version"].as_u64().unwrap()
    }

    fn remplacer(de: &str, par: &str) -> String {
        let json = exemple();
        assert!(json.contains(de), "« {de} » absent de l'exemple");
        json.replacen(de, par, 1)
    }

    #[test]
    fn lit_un_document_complet() {
        let document = Document::lire(&exemple()).unwrap();
        let types: Vec<_> = document.annotations.iter().map(Annotation::nom).collect();
        assert_eq!(
            types,
            [
                "ligne",
                "fleche",
                "rectangle",
                "ellipse",
                "crayon",
                "surligneur",
                "masque",
                "masque",
                "texte"
            ]
        );
        assert_eq!(
            document.annotations[8],
            Annotation::Texte {
                position: Point::new(1.0, 1.0),
                texte: "Étape 1\nà vérifier".into(),
                taille: 6.0,
                couleur: Couleur::opaque(255, 0, 0),
                graisse: Graisse::Grasse,
                contour: Some(Trace {
                    couleur: Couleur::opaque(255, 255, 255),
                    epaisseur: 1.0
                }),
                fond: None,
                pointe: None,
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
            }
        );
        assert_eq!(
            document.annotations[1],
            Annotation::Fleche {
                de: Point::new(1.0, 1.0),
                vers: Point::new(9.0, 1.0),
                trace: Trace {
                    couleur: Couleur {
                        r: 255,
                        v: 0,
                        b: 0,
                        a: 128
                    },
                    epaisseur: 1.5
                },
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
            }
        );
        assert_eq!(
            document.annotations[7],
            Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x: 10,
                    y: 2,
                    largeur: 6,
                    hauteur: 3
                }),
                motif: GenreMasque::Mosaique {
                    couleur: Couleur::opaque(128, 128, 128),
                    grain: 2,
                    graine: 42
                },
            }
        );
    }

    #[test]
    fn s_ecrit_et_se_relit_a_l_identique() {
        let document = Document::lire(&exemple()).unwrap();
        let ecrit = document.ecrire();
        assert_eq!(Document::lire(&ecrit).unwrap(), document);
        assert_eq!(Document::lire(&ecrit).unwrap().ecrire(), ecrit);
    }

    #[test]
    fn un_nouveau_document_designe_son_image() {
        let (document, avertissements) = Document::nouveau("2026/capture.png", &png()).unwrap();
        assert_eq!(document.origine.fichier, "2026/capture.png");
        assert_eq!(document.origine.sha256, empreinte_sha256(&png()));
        assert_eq!(
            (document.origine.largeur, document.origine.hauteur),
            (20, 10)
        );
        assert!(document.annotations.is_empty());
        assert!(avertissements.is_empty());
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        document.origine.verifier(&png()).unwrap();
        assert!(matches!(
            document.origine.verifier(b"autre"),
            Err(Erreur::OrigineDifferente(_))
        ));
    }

    /// La garde de l'ADR 0005 : ce qui n'est pas connu n'est pas sauté.
    #[test]
    fn refuse_un_type_d_annotation_inconnu() {
        let json = remplacer(r#""type": "ligne""#, r#""type": "flou""#);
        assert!(matches!(refus(&json), Erreur::Lecture(m) if m.contains("flou")));
    }

    #[test]
    fn refuse_une_graisse_inconnue() {
        let json = remplacer(r#""graisse": "grasse""#, r#""graisse": "maigre""#);
        assert!(matches!(refus(&json), Erreur::Lecture(m) if m.contains("maigre")));
    }

    #[test]
    fn refuse_un_genre_de_masque_inconnu() {
        let json = remplacer(r#""genre": "aplat""#, r#""genre": "flou""#);
        assert!(matches!(refus(&json), Erreur::Lecture(_)));
    }

    #[test]
    fn refuse_un_champ_inconnu_a_chaque_niveau() {
        for (de, par) in [
            (r#""version": 1,"#, r#""version": 1, "calques": [],"#),
            (r#""largeur": 20,"#, r#""largeur": 20, "profil": "P3","#),
            (r#""type": "ligne","#, r#""type": "ligne", "lueur": true,"#),
            (
                r#""epaisseur": 2 }"#,
                r#""epaisseur": 2, "pointilles": [2, 2] }"#,
            ),
            (r#""x": 2, "y": 2,"#, r#""x": 2, "y": 2, "z": 1,"#),
            (r#""genre": "aplat","#, r#""genre": "aplat", "flou": 3,"#),
            (
                r#""graisse": "grasse","#,
                r#""graisse": "grasse", "italique": true,"#,
            ),
            (
                r#""x": 1, "y": 1, "largeur": 4, "hauteur": 3 }, "fond""#,
                r#""x": 1, "y": 1, "largeur": 4, "hauteur": 3, "rayon": 2 }, "fond""#,
            ),
        ] {
            assert!(
                matches!(refus(&remplacer(de, par)), Erreur::Lecture(_)),
                "accepté : {par}"
            );
        }
    }

    #[test]
    fn refuse_une_autre_version_en_le_disant() {
        for version in [0, VERSION + 1, 17] {
            let json = remplacer(r#""version": 1"#, &format!(r#""version": {version}"#));
            assert_eq!(refus(&json), Erreur::VersionInconnue(version));
        }
        // Même quand le reste ne se lirait pas : la version se lit d'abord, pour que le refus
        // dise « trop récent » et non « champ inconnu ».
        let json = remplacer(
            r#""version": 1,"#,
            &format!(r#""version": {}, "calques": [],"#, VERSION + 1),
        );
        assert_eq!(refus(&json), Erreur::VersionInconnue(VERSION + 1));
        let message = refus(&json).to_string();
        assert!(
            message.contains(&format!("versions 1 à {VERSION}")),
            "{message}"
        );
    }

    // --- La version 2 et l'étape numérotée (ADR 0017) ----------------------------------

    #[test]
    fn lit_une_etape_numerotee_en_version_2() {
        let document = Document::lire(&exemple_v2()).unwrap();
        assert_eq!(document.annotations.len(), 11);
        assert_eq!(
            document.annotations[9],
            Annotation::Etape {
                numero: 12,
                centre: Point::new(10.0, 5.0),
                taille: 8.0,
                forme: FormeEtape::Cercle,
                couleur: Couleur::opaque(0xe5, 0x48, 0x4d),
                ombre: false,
            }
        );
        assert!(matches!(
            document.annotations[10],
            Annotation::Etape {
                numero: 0,
                forme: FormeEtape::Carre,
                couleur: Couleur { a: 0x80, .. },
                ..
            }
        ));
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        assert_eq!(
            Document::lire(&document.ecrire()).unwrap().ecrire(),
            document.ecrire()
        );
    }

    /// La garde de l'ADR 0017 : un document s'écrit dans la plus ancienne version qui le
    /// contient. Sans étape, il reste lisible par la 0.1.0, qui ne lit que la version 1.
    #[test]
    fn un_document_s_ecrit_dans_la_plus_ancienne_version_qui_le_contient() {
        let (mut document, _) = Document::nouveau("origine.png", &png()).unwrap();
        assert_eq!(version_ecrite(&document), 1);
        assert_eq!(version_ecrite(&Document::lire(&exemple()).unwrap()), 1);

        let mut v2 = Document::lire(&exemple_v2()).unwrap();
        assert_eq!(version_ecrite(&v2), 2);
        document.annotations.push(v2.annotations[9].clone());
        assert_eq!(version_ecrite(&document), 2);

        // Ses étapes retirées, un document de version 2 se réécrit en version 1.
        v2.annotations
            .retain(|a| !matches!(a, Annotation::Etape { .. }));
        assert_eq!(version_ecrite(&v2), 1);
        // Et un document qui déclare une version plus récente que ce qu'il emploie se lit.
        let sans_etape = remplacer(r#""version": 1"#, r#""version": 2"#);
        assert_eq!(version_ecrite(&Document::lire(&sans_etape).unwrap()), 1);
    }

    /// Chaque type connu en est : un document qui les emploie tous s'écrit dans la plus
    /// récente version. Un type ajouté à l'exemple sans que sa version soit dite fait échouer
    /// ce test.
    #[test]
    fn un_document_qui_emploie_tous_les_types_s_ecrit_dans_la_derniere_version() {
        // Les flèches effilées sont de la version 8.
        let v8 = exemple_v7()
            .replace(r#""version": 7"#, r#""version": 8"#)
            .replace(
                r#""type": "fleche","#,
                r#""type": "fleche", "profil": "effile","#,
            );
        let document = Document::lire(&v8).unwrap();
        assert_eq!(version_ecrite(&document), 8);
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        let trop_ancien = v8.replace(r#""version": 8"#, r#""version": 7"#);
        assert!(refus(&trop_ancien).to_string().contains("profil de flèche"));
        // Une seule élégante, ou un seul chevron, le fait passer en version 9 (ADR 0055).
        for profil in ["elegant", "chevron"] {
            let exemple = v8.replace(r#""version": 8"#, r#""version": 9"#).replacen(
                r#""profil": "effile""#,
                &format!(r#""profil": "{profil}""#),
                1,
            );
            let mut document = Document::lire(&exemple).unwrap();
            assert_eq!(version_ecrite(&document), 9);
            assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
            // Recadrée, en version 10 (ADR 0059).
            document.rognage = Some(document.zone_gardee());
            assert_eq!(version_ecrite(&document), u64::from(VERSION_DU_ROGNAGE));
            assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
            let trop_ancien = exemple.replace(r#""version": 9"#, r#""version": 8"#);
            let message = refus(&trop_ancien).to_string();
            assert!(
                message.contains("ce profil de flèche est de la version 9"),
                "{message}"
            );
        }
    }

    // --- La version 6 et le tampon (ADR 0042) ---------------------------------------------

    #[test]
    fn lit_les_tampons_en_version_6_et_les_reecrit() {
        let document = Document::lire(&exemple_v6()).unwrap();
        let n = document.annotations.len();
        let [vectoriel, bitmap] = &document.annotations[n - 2..] else {
            unreachable!()
        };
        assert!(matches!(
            vectoriel,
            Annotation::Tampon { dessin: Dessin::Vecteur(v), opacite: 80, rotation, .. }
                if v.formes.len() == 2 && *rotation == -8.0
        ));
        assert!(matches!(
            bitmap,
            Annotation::Tampon { dessin: Dessin::Image(_), opacite: 100, rotation, .. }
                if *rotation == 0.0
        ));
        let ecrit = document.ecrire();
        assert_eq!(Document::lire(&ecrit).unwrap(), document);
        // L'opacité pleine et la rotation nulle ne s'écrivent pas.
        let relu: serde_json::Value = serde_json::from_str(&ecrit).unwrap();
        let bitmap = &relu["annotations"][n - 1];
        assert!(bitmap.get("opacite").is_none() && bitmap.get("rotation").is_none());
        assert_eq!(relu["annotations"][n - 2]["opacite"], 80);

        // Ses tampons retirés, le document revient à la version 5.
        let mut sans = document.clone();
        sans.annotations.truncate(n - 2);
        assert_eq!(version_ecrite(&sans), 5);
        let mut seul = sans.clone();
        seul.annotations.push(document.annotations[n - 1].clone());
        assert_eq!(version_ecrite(&seul), 6);
    }

    #[test]
    fn refuse_un_tampon_dans_un_document_de_version_5() {
        let json = exemple_v6().replacen(r#""version": 6"#, r#""version": 5"#, 1);
        let message = refus(&json).to_string();
        assert!(
            message.contains("(tampon) : ce type est de la version 6 du format"),
            "{message}"
        );
    }

    #[test]
    fn refuse_un_tampon_qui_ne_se_rend_pas() {
        let v6 = exemple_v6();
        let changer = |de: &str, par: &str| {
            assert!(v6.contains(de), "« {de} » absent de l'exemple");
            refus(&v6.replacen(de, par, 1)).to_string()
        };
        for (de, par, attendu) in [
            (r#""opacite": 80"#, r#""opacite": 0"#, "opacité 0"),
            (r#""opacite": 80"#, r#""opacite": 101"#, "opacité 101"),
            (r#""rotation": -8"#, r#""rotation": 400"#, "rotation 400"),
            (
                r#""largeur": 6, "hauteur": 6"#,
                r#""largeur": 0, "hauteur": 6"#,
                "largeur et une hauteur positives",
            ),
            (
                r#""largeur": 100, "hauteur": 100"#,
                r#""largeur": -1, "hauteur": 100"#,
                "largeur de la boîte de dessin",
            ),
            (
                r#""M29 51 L44 66 L72 36""#,
                r#""M29 51 A4 4 0 0 0 72 36""#,
                "forme n° 2 : chemin : position 8",
            ),
            (
                r##""fond": "#30a46c" "##,
                r##""fond": "#30a46c", "ombre": true "##,
                "unknown field `ombre`",
            ),
            (
                r#""dessin": { "image""#,
                r#""dessin": { "gif""#,
                "unknown variant `gif`",
            ),
            (
                r#""data:image/png;base64,"#,
                r#""data:image/png;base64,!"#,
                "base64",
            ),
        ] {
            let message = changer(de, par);
            assert!(message.contains(attendu), "{par} : {message}");
        }
        // Un dessin vide, ou deux dessins.
        let sans_dessin = v6.replacen(r#", "dessin": { "image""#, r#", "rien": { "image""#, 1);
        assert!(refus(&sans_dessin).to_string().contains("dessin"));
    }

    // --- La version 7 et l'ombre des annotations (ADR 0046) ------------------------------

    /// Les huit ombres de l'exemple, dans l'ordre où il les pose.
    const OMBREES: usize = 8;

    #[test]
    fn lit_les_ombres_en_version_7_et_les_reecrit() {
        let document = Document::lire(&exemple_v7()).unwrap();
        let n = document.annotations.len();
        let ombrees = &document.annotations[n - OMBREES..];
        assert!(ombrees.iter().all(Annotation::ombre), "{ombrees:?}");
        let noms: Vec<_> = ombrees.iter().map(Annotation::nom).collect();
        assert_eq!(
            noms,
            [
                "ligne",
                "fleche",
                "rectangle",
                "ellipse",
                "crayon",
                "texte",
                "etape",
                "tampon"
            ]
        );
        let ecrit = document.ecrire();
        assert_eq!(Document::lire(&ecrit).unwrap(), document);
        // Sans ombre, le champ ne s'écrit pas, et le document revient à la version 6.
        let mut sans = document.clone();
        for a in &mut sans.annotations[n - OMBREES..] {
            assert!(a.ombrer(false));
        }
        assert_eq!(version_ecrite(&sans), 6);
        let relu: serde_json::Value = serde_json::from_str(&sans.ecrire()).unwrap();
        assert!(relu["annotations"][n - 1].get("ombre").is_none());
        // Une seule ombre suffit à la version 7, quelle qu'elle soit.
        for i in n - OMBREES..n {
            let mut une = sans.clone();
            une.annotations[i].ombrer(true);
            assert_eq!(version_ecrite(&une), 7, "{}", une.annotations[i].nom());
        }
    }

    /// L'ombre d'une bulle est de la version 5 ; celle d'un texte sans fond, de la 7.
    #[test]
    fn l_ombre_sous_un_fond_reste_de_la_version_5() {
        let v5 = Document::lire(&exemple_v5()).unwrap();
        assert!(v5.annotations.iter().any(|a| matches!(
            a,
            Annotation::Texte {
                fond: Some(_),
                ombre: true,
                ..
            }
        )));
        assert_eq!(version_ecrite(&v5), 5);
    }

    #[test]
    fn refuse_une_ombre_dans_un_document_de_version_6() {
        let json = exemple_v7().replacen(r#""version": 7"#, r#""version": 6"#, 1);
        let message = refus(&json).to_string();
        assert!(
            message.contains("(ligne) : cette ombre est de la version 7 du format"),
            "{message}"
        );
    }

    /// Le surligneur, le masque, le projecteur et la loupe ne portent pas d'ombre : le champ
    /// leur est inconnu, et refusé comme tel.
    #[test]
    fn refuse_l_ombre_de_ce_qui_n_en_porte_pas() {
        let v7 = exemple_v7();
        for (de, par) in [
            (
                r#""type": "surligneur","#,
                r#""type": "surligneur", "ombre": true,"#,
            ),
            (
                r#""type": "masque","#,
                r#""type": "masque", "ombre": true,"#,
            ),
            (
                r#""type": "projecteur","#,
                r#""type": "projecteur", "ombre": true,"#,
            ),
            (r#""type": "loupe","#, r#""type": "loupe", "ombre": true,"#),
        ] {
            assert!(v7.contains(de), "« {de} » absent de l'exemple");
            let message = refus(&v7.replacen(de, par, 1)).to_string();
            assert!(
                message.contains("unknown field `ombre`"),
                "{par} : {message}"
            );
        }
        let mut surligneur = Document::lire(&exemple()).unwrap().annotations;
        surligneur.retain(|a| matches!(a, Annotation::Surligneur { .. }));
        assert!(!surligneur[0].ombrer(true));
        assert!(!surligneur[0].ombre());
    }

    #[test]
    fn un_tampon_decale_garde_son_dessin() {
        let document = Document::lire(&exemple_v6()).unwrap();
        let tampon = document.annotations.last().unwrap();
        let Some(Annotation::Tampon { zone, dessin, .. }) = tampon.decalee(10, 20) else {
            panic!("un tampon se décale");
        };
        assert_eq!((zone.x, zone.y, zone.largeur), (22.0, 24.0, 4.0));
        assert!(matches!(dessin, Dessin::Image(_)));
    }

    // --- La version 4 et la notice : projecteur, loupe, bulle, dégradé (ADR 0037) -------

    #[test]
    fn lit_la_notice_en_version_4_et_la_reecrit() {
        let document = Document::lire(&exemple_v4()).unwrap();
        let n = document.annotations.len();
        let [projecteur, loupe, bulle] = &document.annotations[n - 3..] else {
            unreachable!()
        };
        assert!(matches!(
            projecteur,
            Annotation::Projecteur { forme: Silhouette::Ellipse, voile, .. } if voile.a == 0x80
        ));
        assert!(matches!(
            loupe,
            Annotation::Loupe { grossissement: 2, centre, .. } if *centre == Point::new(14.0, 5.0)
        ));
        assert!(matches!(
            bulle,
            Annotation::Texte { pointe: Some(p), fond: Some(_), .. } if *p == Point::new(16.0, 9.0)
        ));
        let degrade = document
            .cadre
            .as_ref()
            .and_then(|c| c.degrade.as_ref())
            .unwrap();
        assert_eq!(degrade.couleurs.len(), 3);
        assert_eq!(degrade.sens, crate::Sens::BasDroite);
        assert_eq!(version_ecrite(&document), 4);
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        // Et elle se rend.
        crate::aplatir(&document, &png()).unwrap();
    }

    /// Chaque élément de la notice, seul, fait écrire le document en version 4 ; retiré, il
    /// revient à la version de ce qu'il emploie encore.
    #[test]
    fn chaque_element_de_la_notice_seul_fait_la_version_4() {
        let v4 = Document::lire(&exemple_v4()).unwrap();
        let n = v4.annotations.len();
        let (document, _) = Document::nouveau("origine.png", &png()).unwrap();
        for annotation in &v4.annotations[n - 3..] {
            let mut d = document.clone();
            d.annotations.push(annotation.clone());
            assert_eq!(version_ecrite(&d), 4, "{annotation:?}");
            assert_eq!(Document::lire(&d.ecrire()).unwrap(), d);
        }
        let mut d = document.clone();
        d.cadre = v4.cadre.clone();
        assert_eq!(version_ecrite(&d), 4);
        // Un fond uni à la place du dégradé : le cadre de la version 2.
        let cadre = d.cadre.as_mut().unwrap();
        cadre.degrade = None;
        cadre.fond = Some(Couleur::opaque(255, 255, 255));
        assert_eq!(version_ecrite(&d), 2);
        // La bulle sans sa pointe : un texte encadré de la version 3.
        let mut d = document.clone();
        let mut bulle = v4.annotations[n - 1].clone();
        if let Annotation::Texte { pointe, .. } = &mut bulle {
            *pointe = None;
        }
        d.annotations.push(bulle);
        assert_eq!(version_ecrite(&d), 3);
        assert!(!d.ecrire().contains("pointe"));
    }

    /// Ce que la version 4 ajoute, dans un document qui se déclare en version 3 : la 0.6.0 le
    /// refuserait pour « type inconnu » ou « champ inconnu », il est refusé ici aussi, en le
    /// nommant.
    #[test]
    fn refuse_la_notice_dans_un_document_de_version_3() {
        let v4 = exemple_v4();
        let v3 = |json: &str| json.replacen(r#""version": 4"#, r#""version": 3"#, 1);
        let sans_cadre = |json: &str| {
            let debut = json.find(",\n  \"cadre\"").unwrap();
            format!("{}\n}}", &json[..debut])
        };
        let annotations_seules = sans_cadre(&v4);
        for (retirer, quoi) in [
            (
                ["loupe", "texte\", \"position\": [2, 2], \"texte\": \"Ici"],
                "projecteur",
            ),
            (
                [
                    "projecteur",
                    "texte\", \"position\": [2, 2], \"texte\": \"Ici",
                ],
                "loupe",
            ),
            (["projecteur", "loupe"], "pointe de bulle"),
        ] {
            let lignes: Vec<_> = annotations_seules
                .lines()
                .filter(|l| {
                    !retirer
                        .iter()
                        .any(|r| l.contains(&format!("\"type\": \"{r}")))
                })
                .collect();
            let mut json = lignes.join("\n");
            // La dernière annotation gardée ne prend plus de virgule.
            json = json.replace("},\n  ]", "}\n  ]");
            Document::lire(&json).unwrap_or_else(|e| panic!("{quoi} : {e}"));
            let message = refus(&v3(&json)).to_string();
            assert!(
                message.contains(quoi) && message.contains("version 4"),
                "{quoi} : {message}"
            );
        }
        let message = refus(&v3(&exemple_v3().replacen(
            "\n  ]\n}",
            "\n  ],\n  \"cadre\": { \"marge\": 4, \"degrade\": { \"couleurs\": [\"#000000\", \"#ffffff\"], \"sens\": \"bas\" } }\n}",
            1,
        )))
        .to_string();
        assert!(
            message.contains("dégradé") && message.contains("version 4"),
            "{message}"
        );
    }

    // --- La version 5 et la mise en page (ADR 0040) ---------------------------------------

    #[test]
    fn lit_la_mise_en_page_en_version_5_et_la_reecrit() {
        let document = Document::lire(&exemple_v5()).unwrap();
        let n = document.annotations.len();
        let [rectangle, ellipse, phylactere, loupe] = &document.annotations[n - 4..] else {
            unreachable!()
        };
        assert!(matches!(rectangle, Annotation::Rectangle { rotation, .. } if *rotation == 30.0));
        assert!(matches!(ellipse, Annotation::Ellipse { rotation, .. } if *rotation == -45.0));
        assert!(matches!(
            phylactere,
            Annotation::Texte {
                alignement: Alignement::Centre,
                forme: Some(FormeDeBulle::Nuage),
                queue: Some(Queue::Pensee),
                bord: Some(_),
                ombre: true,
                rotation,
                ..
            } if *rotation == 8.0
        ));
        assert!(matches!(
            loupe,
            Annotation::Loupe {
                lien: Some(Lien::Faisceau),
                ..
            }
        ));
        assert_eq!(
            document.reperes,
            Some(Reperes {
                verticaux: vec![4.0, 10.5],
                horizontaux: vec![5.0],
            })
        );
        assert_eq!(version_ecrite(&document), 5);
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        crate::aplatir(&document, &png()).unwrap();
    }

    /// Chaque élément de la mise en page, seul, fait écrire le document en version 5 ; retiré,
    /// il revient à la version de ce qu'il emploie encore — et ne s'écrit plus.
    #[test]
    fn chaque_element_de_la_mise_en_page_seul_fait_la_version_5() {
        let (document, _) = Document::nouveau("origine.png", &png()).unwrap();
        let rectangle = Annotation::Rectangle {
            zone: Rect {
                x: 2.0,
                y: 2.0,
                largeur: 6.0,
                hauteur: 4.0,
            },
            trace: None,
            fond: Some(Couleur::opaque(0, 0, 0)),
            rotation: 0.0,
            ombre: false,
        };
        let texte = Annotation::Texte {
            position: Point::new(2.0, 2.0),
            texte: "a\nbc".into(),
            taille: 3.0,
            couleur: Couleur::opaque(0, 0, 0),
            graisse: Graisse::Normale,
            contour: None,
            fond: Some(Couleur::opaque(255, 255, 255)),
            pointe: Some(Point::new(18.0, 9.0)),
            alignement: Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        };
        let loupe = Annotation::Loupe {
            zone: RectPx {
                x: 1,
                y: 1,
                largeur: 2,
                hauteur: 2,
            },
            centre: Point::new(14.0, 5.0),
            grossissement: 2,
            forme: Silhouette::Rectangle,
            trace: Trace {
                couleur: Couleur::opaque(0, 0, 0),
                epaisseur: 1.0,
            },
            lien: None,
        };
        let avec = |a: &Annotation, changer: &dyn Fn(&mut Annotation)| {
            let mut a = a.clone();
            changer(&mut a);
            let mut d = document.clone();
            d.annotations.push(a);
            d
        };
        let cas: Vec<(&str, Document, u64, &str)> = vec![
            (
                "rotation d'un rectangle",
                avec(&rectangle, &|a| {
                    if let Annotation::Rectangle { rotation, .. } = a {
                        *rotation = 15.0;
                    }
                }),
                1,
                "rotation",
            ),
            (
                "alignement",
                avec(&texte, &|a| {
                    if let Annotation::Texte { alignement, .. } = a {
                        *alignement = Alignement::Droite;
                    }
                }),
                4,
                "alignement",
            ),
            (
                "forme de bulle",
                avec(&texte, &|a| {
                    if let Annotation::Texte { forme, .. } = a {
                        *forme = Some(FormeDeBulle::Cri);
                    }
                }),
                4,
                "forme",
            ),
            (
                "queue",
                avec(&texte, &|a| {
                    if let Annotation::Texte { queue, .. } = a {
                        *queue = Some(Queue::Courbe);
                    }
                }),
                4,
                "queue",
            ),
            (
                "bord",
                avec(&texte, &|a| {
                    if let Annotation::Texte { bord, .. } = a {
                        *bord = Some(Trace {
                            couleur: Couleur::opaque(0, 0, 0),
                            epaisseur: 1.0,
                        });
                    }
                }),
                4,
                "bord",
            ),
            (
                "ombre",
                avec(&texte, &|a| {
                    if let Annotation::Texte { ombre, .. } = a {
                        *ombre = true;
                    }
                }),
                4,
                "ombre",
            ),
            (
                "rotation d'un texte",
                avec(&texte, &|a| {
                    if let Annotation::Texte { rotation, .. } = a {
                        *rotation = -20.0;
                    }
                }),
                4,
                "rotation",
            ),
            (
                "lien de loupe",
                avec(&loupe, &|a| {
                    if let Annotation::Loupe { lien, .. } = a {
                        *lien = Some(Lien::Eclair);
                    }
                }),
                4,
                "lien",
            ),
        ];
        for (quoi, d, sans, champ) in cas {
            assert_eq!(version_ecrite(&d), 5, "{quoi}");
            assert_eq!(Document::lire(&d.ecrire()).unwrap(), d, "{quoi}");
            crate::aplatir(&d, &png()).unwrap_or_else(|e| panic!("{quoi} : {e}"));
            // Retiré, l'élément ne s'écrit plus, et la version revient.
            let mut retire = d.clone();
            match retire.annotations.last_mut().unwrap() {
                Annotation::Rectangle { rotation, .. } => *rotation = 0.0,
                Annotation::Texte {
                    alignement,
                    forme,
                    queue,
                    bord,
                    ombre,
                    rotation,
                    ..
                } => {
                    *alignement = Alignement::Gauche;
                    *forme = None;
                    *queue = None;
                    *bord = None;
                    *ombre = false;
                    *rotation = 0.0;
                }
                Annotation::Loupe { lien, .. } => *lien = None,
                _ => unreachable!(),
            }
            assert_eq!(version_ecrite(&retire), sans, "{quoi}");
            assert!(
                !retire.ecrire().contains(&format!("\"{champ}\"")),
                "{quoi} : {}",
                retire.ecrire()
            );
        }
        let mut d = document.clone();
        d.reperes = Some(Reperes {
            verticaux: vec![3.0],
            horizontaux: Vec::new(),
        });
        assert_eq!(version_ecrite(&d), 5);
        assert!(!d.ecrire().contains("horizontaux"));
        assert_eq!(Document::lire(&d.ecrire()).unwrap(), d);
        d.reperes = None;
        assert_eq!(version_ecrite(&d), 1);
    }

    /// Ce que la version 5 ajoute, dans un document qui se déclare en version 4 : la 0.7.0 le
    /// refuserait pour « champ inconnu », il est refusé ici aussi, en le nommant.
    #[test]
    fn refuse_la_mise_en_page_dans_un_document_de_version_4() {
        let v4 = |json: String| json.replacen(r#""version": 5"#, r#""version": 4"#, 1);
        let base = Document::lire(&exemple_v4()).unwrap();
        let v5 = Document::lire(&exemple_v5()).unwrap();
        let n = v5.annotations.len();
        for (annotation, quoi) in [
            (&v5.annotations[n - 4], "rotation"),
            (&v5.annotations[n - 3], "rotation"),
            (&v5.annotations[n - 2], "forme de bulle"),
            (&v5.annotations[n - 1], "lien de loupe"),
        ] {
            let mut d = base.clone();
            d.annotations.push(annotation.clone());
            let message = refus(&v4(d.ecrire())).to_string();
            assert!(
                message.contains(quoi) && message.contains("version 5"),
                "{quoi} : {message}"
            );
        }
        let mut d = base.clone();
        d.reperes = v5.reperes.clone();
        let message = refus(&v4(d.ecrire())).to_string();
        assert!(
            message.contains("repères") && message.contains("version 5"),
            "{message}"
        );
    }

    #[test]
    fn refuse_une_mise_en_page_qui_ne_se_rend_pas() {
        let v5 = exemple_v5();
        let phylactere = r##""fond": "#ffffff", "pointe": [18, 9], "alignement": "centre", "forme": "nuage", "queue": "pensee", "bord": { "couleur": "#111111", "epaisseur": 0.5 }, "ombre": true, "rotation": 8"##;
        assert!(v5.contains(phylactere));
        for (de, par, attendu) in [
            (r#""rotation": 30"#, r#""rotation": 400"#, "rotation 400"),
            (r#""rotation": -45"#, r#""rotation": -361"#, "rotation -361"),
            (
                phylactere,
                r#""alignement": "centre", "forme": "nuage""#,
                "forme de bulle sans fond",
            ),
            (
                phylactere,
                r##""bord": { "couleur": "#111111", "epaisseur": 0.5 }"##,
                "bord sans fond",
            ),
            // Sans fond, l'ombre tombe sous les lettres : c'est la version 7.
            (
                phylactere,
                r#""ombre": true"#,
                "cette ombre est de la version 7",
            ),
            (
                phylactere,
                r##""fond": "#ffffff", "queue": "trait""##,
                "queue sans pointe",
            ),
            (
                r#""epaisseur": 0.5 }"#,
                r#""epaisseur": 0 }"#,
                "épaisseur de trait 0",
            ),
            (
                r#""alignement": "centre""#,
                r#""alignement": "justifie""#,
                "justifie",
            ),
            (r#""forme": "nuage""#, r#""forme": "etoile""#, "etoile"),
            (r#""queue": "pensee""#, r#""queue": "fleche""#, "fleche"),
            (r#""lien": "faisceau""#, r#""lien": "corde""#, "corde"),
            (
                r#""verticaux": [4, 10.5]"#,
                r#""verticaux": [4, 21]"#,
                "repère vertical en 21",
            ),
            (
                r#""horizontaux": [5]"#,
                r#""horizontaux": [-1]"#,
                "repère horizontal en -1",
            ),
            (
                r#""verticaux": [4, 10.5], "horizontaux": [5]"#,
                "",
                "aucun repère",
            ),
            (
                r#""reperes": { "verticaux""#,
                r#""reperes": { "obliques": [1], "verticaux""#,
                "obliques",
            ),
        ] {
            assert!(v5.contains(de), "{de}");
            let message = refus(&v5.replacen(de, par, 1)).to_string();
            assert!(message.contains(attendu), "{attendu} : {message}");
        }
        let trop: Vec<String> = (0..=REPERES_MAX).map(|i| format!("{}", i % 20)).collect();
        let message = refus(&v5.replacen(
            r#""verticaux": [4, 10.5]"#,
            &format!(r#""verticaux": [{}]"#, trop.join(", ")),
            1,
        ))
        .to_string();
        assert!(message.contains("au plus 256"), "{message}");
    }

    #[test]
    fn refuse_une_notice_qui_ne_se_rend_pas() {
        let v4 = exemple_v4();
        for (de, par, attendu) in [
            (
                r##""fond": "#0090ff", "pointe""##,
                r#""pointe""#,
                "pointe sans fond",
            ),
            (r#""pointe": [16, 9]"#, r#""pointe": [1e39, 9]"#, ""),
            (
                r##""voile": "#00000080""##,
                r##""voile": "#00000000""##,
                "transparent",
            ),
            (
                r#""grossissement": 2"#,
                r#""grossissement": 1"#,
                "grossissement 1",
            ),
            (
                r#""grossissement": 2"#,
                r#""grossissement": 9"#,
                "grossissement 9",
            ),
            (
                r#""zone": { "x": 1, "y": 1, "largeur": 3, "hauteur": 2 }"#,
                r#""zone": { "x": 18, "y": 1, "largeur": 3, "hauteur": 2 }"#,
                "tenir dans l'image",
            ),
            (
                r#""zone": { "x": 1, "y": 1, "largeur": 3, "hauteur": 2 }"#,
                r#""zone": { "x": 1, "y": 1, "largeur": 0, "hauteur": 2 }"#,
                "pas vide",
            ),
            (r#""forme": "ellipse""#, r#""forme": "losange""#, ""),
            (r#""sens": "bas-droite""#, r#""sens": "en-haut""#, ""),
            (
                r##""couleurs": ["#6366f1", "#a855f7", "#ec4899"]"##,
                r##""couleurs": ["#6366f1"]"##,
                "1 couleur",
            ),
            (
                r##""couleurs": ["#6366f1", "#a855f7", "#ec4899"]"##,
                r##""couleurs": ["#6366f1", "#a855f7", "#ec4899", "#000000", "#ffffff"]"##,
                "5 couleur",
            ),
            (
                r#""marge": 6,"#,
                r##""marge": 6, "fond": "#ffffff","##,
                "pas les deux",
            ),
        ] {
            assert!(v4.contains(de), "« {de} » absent de l'exemple");
            let message = refus(&v4.replacen(de, par, 1)).to_string();
            assert!(message.contains(attendu), "{par} : {message}");
        }
        // Deux projecteurs de voiles différents.
        let json = v4.replacen(
            "\n  ],\n  \"cadre\"",
            r##",
    { "type": "projecteur", "zone": { "x": 12, "y": 2, "largeur": 4, "hauteur": 4 }, "forme": "rectangle", "voile": "#000000a0" }
  ],
  "cadre""##,
            1,
        );
        let message = refus(&json).to_string();
        assert!(message.contains("voiles différents"), "{message}");
        Document::lire(&json.replacen("#000000a0", "#00000080", 1)).unwrap();
    }

    // --- La version 3 et les styles de la flèche et du texte (ADR 0034) ----------------

    #[test]
    fn lit_les_styles_en_version_3_et_les_reecrit() {
        let document = Document::lire(&exemple_v3()).unwrap();
        let n = document.annotations.len();
        let [courbe, droite, texte] = &document.annotations[n - 3..] else {
            unreachable!()
        };
        assert!(matches!(
            courbe,
            Annotation::Fleche { milieu: Some(m), double: true, .. } if *m == Point::new(10.0, 2.0)
        ));
        assert!(matches!(
            droite,
            Annotation::Fleche {
                milieu: None,
                double: true,
                ..
            }
        ));
        assert!(matches!(
            texte,
            Annotation::Texte { fond: Some(c), contour: None, .. } if *c == Couleur::opaque(0xe5, 0x48, 0x4d)
        ));
        assert_eq!(version_ecrite(&document), 3);
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
    }

    /// Chaque style, seul, fait écrire le document en version 3 ; retirés, il revient à la
    /// version de ce qu'il emploie encore. Une flèche droite et un texte sans fond s'écrivent
    /// sans les champs nouveaux : la 0.1.0 les lit.
    #[test]
    fn chaque_style_seul_fait_la_version_3() {
        let fleche = |milieu, double| Annotation::Fleche {
            de: Point::new(1.0, 1.0),
            vers: Point::new(9.0, 1.0),
            trace: Trace {
                couleur: Couleur::opaque(255, 0, 0),
                epaisseur: 1.0,
            },
            milieu,
            double,
            profil: Default::default(),
            ombre: false,
        };
        let texte = |fond| Annotation::Texte {
            position: Point::new(1.0, 1.0),
            texte: "Ok".into(),
            taille: 5.0,
            couleur: Couleur::opaque(255, 255, 255),
            graisse: Graisse::Grasse,
            contour: None,
            fond,
            pointe: None,
            alignement: crate::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        };
        let (document, _) = Document::nouveau("origine.png", &png()).unwrap();
        for (annotation, version) in [
            (fleche(None, false), 1),
            (fleche(Some(Point::new(5.0, 0.0)), false), 3),
            (fleche(None, true), 3),
            (texte(None), 1),
            (texte(Some(Couleur::opaque(0, 0, 0))), 3),
        ] {
            let mut d = document.clone();
            d.annotations.push(annotation.clone());
            assert_eq!(version_ecrite(&d), version, "{annotation:?}");
            let ecrit = d.ecrire();
            if version == 1 {
                for champ in ["milieu", "double", "\"fond\""] {
                    assert!(!ecrit.contains(champ), "{champ} écrit : {ecrit}");
                }
            }
            assert_eq!(Document::lire(&ecrit).unwrap(), d);
        }
    }

    /// Un style dans un document qui se déclare en version 2 : la 0.5.0 le refuserait pour
    /// « champ inconnu », il est refusé ici aussi, en nommant l'annotation et la version.
    #[test]
    fn refuse_un_style_dans_un_document_de_version_2() {
        let trace = r##""trace": { "couleur": "#0090ff", "epaisseur": 1 }"##;
        for (style, quoi) in [
            (
                format!(r#"{{ "type": "fleche", "de": [1, 8], "vers": [19, 8], {trace}, "milieu": [10, 2] }}"#),
                "courbe",
            ),
            (
                format!(r#"{{ "type": "fleche", "de": [1, 8], "vers": [19, 8], {trace}, "double": true }}"#),
                "double pointe",
            ),
            (
                r##"{ "type": "texte", "position": [2, 2], "texte": "Ok", "taille": 5, "couleur": "#ffffff", "graisse": "grasse", "fond": "#e5484d" }"##.to_owned(),
                "fond",
            ),
        ] {
            let json = exemple_v2().replacen("\n  ]\n}", &format!(",\n    {style}\n  ]\n}}"), 1);
            let erreur = refus(&json);
            let message = erreur.to_string();
            assert!(matches!(erreur, Erreur::DocumentInvalide(_)), "{message}");
            assert!(
                message.contains("n° 12") && message.contains("version 3") && message.contains(quoi),
                "{message}"
            );
            // Le même, déclaré en version 3, se lit.
            Document::lire(&json.replacen(r#""version": 2"#, r#""version": 3"#, 1)).unwrap();
        }
    }

    #[test]
    fn refuse_un_milieu_qui_ne_se_lit_pas() {
        for par in [r#""milieu": [10],"#, r#""milieu": [1e39, 2],"#] {
            let json = exemple_v3().replacen(r#""milieu": [10, 2],"#, par, 1);
            assert!(Document::lire(&json).is_err(), "accepté : {par}");
        }
        // Un milieu qui n'est pas un nombre fini ne vient pas que d'un fichier : la
        // validation le refuse aussi.
        let mut document = Document::lire(&exemple_v3()).unwrap();
        let n = document.annotations.len();
        for mauvais in [f32::NAN, f32::INFINITY] {
            if let Annotation::Fleche { milieu, .. } = &mut document.annotations[n - 3] {
                *milieu = Some(Point::new(mauvais, 2.0));
            }
            let erreur = document.valider().expect_err("milieu accepté").to_string();
            assert!(erreur.contains("milieu"), "{erreur}");
        }
    }

    /// Ce que la version déclarée n'a pas, la 0.1.0 le refuserait : il est refusé ici aussi,
    /// en le disant.
    #[test]
    fn refuse_une_etape_dans_un_document_de_version_1() {
        let json = exemple_v2().replacen(r#""version": 2"#, r#""version": 1"#, 1);
        let erreur = refus(&json);
        let message = erreur.to_string();
        assert!(matches!(erreur, Erreur::DocumentInvalide(_)), "{message}");
        assert!(
            message.contains("n° 10") && message.contains("etape") && message.contains("version 2"),
            "{message}"
        );
    }

    #[test]
    fn refuse_ce_qu_une_etape_ne_connait_pas() {
        for (de, par) in [
            (r#""forme": "cercle""#, r#""forme": "losange""#),
            (
                r#""forme": "cercle","#,
                r#""forme": "cercle", "contour": 2,"#,
            ),
            (r#""numero": 12"#, r#""numero": -1"#),
            (r#""numero": 12"#, r#""numero": 1.5"#),
            (r#""numero": 12"#, r#""numero": 4294967296"#),
            (r#""numero": 12, "#, ""),
        ] {
            assert!(
                matches!(refus(&remplacer_v2(de, par)), Erreur::Lecture(_)),
                "accepté : {par}"
            );
        }
    }

    #[test]
    fn refuse_une_etape_qui_ne_se_dessine_pas() {
        for (de, par) in [
            (r#""taille": 8"#, r#""taille": 0"#),
            (r#""taille": 8"#, r#""taille": -8"#),
            (r#""taille": 8"#, r#""taille": 10001"#),
            (r#""centre": [10, 5]"#, r#""centre": [1e39, 5]"#),
        ] {
            let erreur = refus(&remplacer_v2(de, par));
            assert!(
                matches!(&erreur, Erreur::DocumentInvalide(m) if m.contains("n° 10")),
                "{par} : {erreur}"
            );
        }
        // Le plus grand numéro se dessine : la pastille s'allonge pour lui.
        Document::lire(&remplacer_v2(r#""numero": 12"#, r#""numero": 4294967295"#)).unwrap();
    }

    // --- Le cadre, version 2 du format (ADR 0018) ------------------------------------------

    // --- Les masques de la version 2 : ellipse, contour, pixelisation -------------------

    /// L'exemple, en `version`, et trois masques à la fin : une mosaïque en ellipse, un aplat
    /// en contour, une pixelisation en rectangle.
    fn avec_masques_v2(version: u32) -> String {
        exemple()
            .replacen(r#""version": 1"#, &format!(r#""version": {version}"#), 1)
            .replacen(
                "\n  ]\n}",
                r##",
    { "type": "masque", "zone": { "ellipse": { "x": 2, "y": 1, "largeur": 8, "hauteur": 6 } }, "motif": { "genre": "mosaique", "couleur": "#808080", "grain": 2, "graine": 3 } },
    { "type": "masque", "zone": { "contour": [[1, 1], [12, 2], [6, 9]] }, "motif": { "genre": "aplat", "couleur": "#000000" } },
    { "type": "masque", "zone": { "x": 10, "y": 0, "largeur": 10, "hauteur": 10 }, "motif": { "genre": "pixelisation", "grain": 4 } }
  ]
}"##,
                1,
            )
    }

    fn rect_px(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    #[test]
    fn lit_les_masques_de_la_version_2_et_les_relit_a_l_identique() {
        let document = Document::lire(&avec_masques_v2(2)).unwrap();
        let masques = &document.annotations[9..];
        assert_eq!(
            masques,
            [
                Annotation::Masque {
                    zone: ZoneMasque::Ellipse(rect_px(2, 1, 8, 6)),
                    motif: GenreMasque::Mosaique {
                        couleur: Couleur::opaque(128, 128, 128),
                        grain: 2,
                        graine: 3
                    },
                },
                Annotation::Masque {
                    zone: ZoneMasque::Contour(vec![
                        PointPx::new(1, 1),
                        PointPx::new(12, 2),
                        PointPx::new(6, 9)
                    ]),
                    motif: GenreMasque::Aplat {
                        couleur: Couleur::opaque(0, 0, 0)
                    },
                },
                Annotation::Masque {
                    zone: ZoneMasque::Rectangle(rect_px(10, 0, 10, 10)),
                    motif: GenreMasque::Pixelisation { grain: 4 },
                },
            ]
        );
        let ecrit = document.ecrire();
        assert_eq!(version_ecrite(&document), 2);
        assert_eq!(Document::lire(&ecrit).unwrap(), document);
        assert_eq!(Document::lire(&ecrit).unwrap().ecrire(), ecrit);
        // Le rectangle s'écrit comme en version 1 : la 0.1.0 relit ce qui n'a pas changé.
        assert!(ecrit.contains("\"zone\": {\n        \"x\": 10,"), "{ecrit}");
    }

    /// Chaque nouveauté du masque demande la version 2, et elle seule : un aplat ou une
    /// mosaïque rectangulaires restent en version 1, lisibles par la 0.1.0.
    #[test]
    fn chaque_nouveaute_du_masque_et_elle_seule_demande_la_version_2() {
        let aplat = GenreMasque::Aplat {
            couleur: Couleur::opaque(0, 0, 0),
        };
        let mosaique = GenreMasque::Mosaique {
            couleur: Couleur::opaque(9, 9, 9),
            grain: 2,
            graine: 1,
        };
        let rectangle = ZoneMasque::Rectangle(rect_px(1, 1, 4, 4));
        let ellipse = ZoneMasque::Ellipse(rect_px(1, 1, 4, 4));
        let contour = ZoneMasque::Contour(vec![
            PointPx::new(1, 1),
            PointPx::new(6, 1),
            PointPx::new(3, 5),
        ]);
        for (zone, motif, version) in [
            (&rectangle, aplat, 1),
            (&rectangle, mosaique, 1),
            (&rectangle, GenreMasque::Pixelisation { grain: 4 }, 2),
            (&ellipse, aplat, 2),
            (&contour, mosaique, 2),
        ] {
            let (mut document, _) = Document::nouveau("origine.png", &png()).unwrap();
            document.annotations.push(Annotation::Masque {
                zone: zone.clone(),
                motif,
            });
            document.valider().unwrap();
            assert_eq!(version_ecrite(&document), version, "{zone:?} {motif:?}");
            assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        }
    }

    #[test]
    fn refuse_un_masque_de_la_version_2_dans_un_document_de_version_1() {
        let message = refus(&avec_masques_v2(1)).to_string();
        assert!(
            message.contains("n° 10")
                && message.contains("zone ou ce motif de masque")
                && message.contains("version 2"),
            "{message}"
        );
    }

    #[test]
    fn refuse_une_zone_de_masque_ambigue_incomplete_ou_qui_ne_couvre_rien() {
        let lecture = [
            (
                r#"{ "ellipse": { "x": 2,"#,
                r#"{ "x": 2, "ellipse": { "x": 2,"#,
            ),
            (
                r#""ellipse": { "x": 2, "y": 1, "largeur": 8, "hauteur": 6 }"#,
                r#""ellipse": { "x": 2, "y": 1, "largeur": 8, "hauteur": 6, "rayon": 1 }"#,
            ),
            (r#"[[1, 1], [12, 2]"#, r#"[[1.5, 1], [12, 2]"#),
            (r#"[[1, 1], [12, 2]"#, r#"[[-1, 1], [12, 2]"#),
            (r#"[[1, 1], [12, 2]"#, r#"[[1, 1, 1], [12, 2]"#),
            (r#""largeur": 10, "hauteur": 10 }"#, r#""largeur": 10 }"#),
            (
                r#"{ "contour": [[1, 1], [12, 2], [6, 9]] }"#,
                r#"{ "contour": [[1, 1], [12, 2], [6, 9]], "ellipse": { "x": 0, "y": 0, "largeur": 2, "hauteur": 2 } }"#,
            ),
            (r#"{ "contour": [[1, 1], [12, 2], [6, 9]] }"#, "{}"),
            (
                r#""genre": "pixelisation", "grain": 4"#,
                r##""genre": "pixelisation", "grain": 4, "couleur": "#000000""##,
            ),
            (
                r#""genre": "pixelisation", "grain": 4"#,
                r#""genre": "pixelisation""#,
            ),
            (
                r#""genre": "pixelisation", "grain": 4"#,
                r#""genre": "flou", "grain": 4"#,
            ),
        ];
        for (de, par) in lecture {
            let json = avec_masques_v2(2);
            assert!(json.contains(de), "« {de} » absent de l'exemple");
            let json = json.replacen(de, par, 1);
            assert!(
                matches!(refus(&json), Erreur::Lecture(_)),
                "accepté, ou refusé autrement qu'à la lecture : {par}"
            );
        }
        // Deux sommets ne couvrent rien ; le refus dit pourquoi.
        let json =
            avec_masques_v2(2).replacen(r#"[[1, 1], [12, 2], [6, 9]]"#, r#"[[1, 1], [12, 2]]"#, 1);
        let message = refus(&json).to_string();
        assert!(message.contains("il en faut au moins 3"), "{message}");
        let invalides = [
            (
                r#"[[1, 1], [12, 2], [6, 9]]"#,
                r#"[[30, 1], [42, 2], [36, 9]]"#,
            ),
            // Un contour aplati qui ne passe par aucun centre de pixel.
            (
                r#"[[1, 1], [12, 2], [6, 9]]"#,
                r#"[[1, 1], [5, 1], [9, 1]]"#,
            ),
            (
                r#""x": 2, "y": 1, "largeur": 8"#,
                r#""x": 20, "y": 1, "largeur": 8"#,
            ),
            (
                r#""x": 2, "y": 1, "largeur": 8"#,
                r#""x": 2, "y": 1, "largeur": 0"#,
            ),
            (
                r#""genre": "pixelisation", "grain": 4"#,
                r#""genre": "pixelisation", "grain": 3"#,
            ),
            (
                r#""genre": "pixelisation", "grain": 4"#,
                r#""genre": "pixelisation", "grain": 0"#,
            ),
        ];
        for (de, par) in invalides {
            let json = avec_masques_v2(2);
            assert!(json.contains(de), "« {de} » absent de l'exemple");
            let json = json.replacen(de, par, 1);
            assert!(
                matches!(refus(&json), Erreur::DocumentInvalide(_)),
                "accepté : {par}"
            );
        }
    }

    fn avec_cadre(version: u32, cadre: &str) -> String {
        remplacer(r#""version": 1"#, &format!(r#""version": {version}"#)).replacen(
            "\n  ]\n}",
            &format!("\n  ],\n  \"cadre\": {cadre}\n}}"),
            1,
        )
    }

    const CADRE_COMPLET: &str = r##"{ "bord": { "genre": "arrondi", "rayon": 3 }, "bordure": { "couleur": "#c0c4ca", "epaisseur": 2, "relief": "saillant" }, "ombre": { "couleur": "#00000060", "flou": 6, "decalage": [0, 2] }, "marge": 4, "fond": "#ffffff" }"##;

    #[test]
    fn un_cadre_se_lit_en_version_2_et_se_relit_a_l_identique() {
        let document = Document::lire(&avec_cadre(2, CADRE_COMPLET)).unwrap();
        assert_eq!(
            document.cadre,
            Some(Cadre {
                bord: crate::Bord::Arrondi { rayon: 3 },
                bordure: Some(crate::Bordure {
                    couleur: Couleur::opaque(0xc0, 0xc4, 0xca),
                    epaisseur: 2,
                    relief: Some(crate::Relief::Saillant),
                }),
                ombre: Some(crate::Ombre {
                    couleur: Couleur {
                        r: 0,
                        v: 0,
                        b: 0,
                        a: 0x60
                    },
                    flou: 6,
                    decalage: [0, 2],
                }),
                marge: 4,
                fond: Some(Couleur::opaque(255, 255, 255)),
                degrade: None,
            })
        );
        let ecrit = document.ecrire();
        assert!(ecrit.contains(r#""version": 2"#), "{ecrit}");
        assert_eq!(Document::lire(&ecrit).unwrap(), document);
        assert_eq!(Document::lire(&ecrit).unwrap().ecrire(), ecrit);

        // Un bord déchiré, et un cadre réduit à une bordure : ce qui n'est pas dit est droit,
        // sans ombre, sans marge, sans fond.
        let dechire = r##"{ "bord": { "genre": "dechire", "cotes": ["bas", "droite"], "profondeur": 3, "pas": 4, "graine": 9 } }"##;
        let document = Document::lire(&avec_cadre(2, dechire)).unwrap();
        assert!(matches!(
            document.cadre.as_ref().unwrap().bord,
            crate::Bord::Dechire { ref cotes, .. } if cotes == &[crate::Cote::Bas, crate::Cote::Droite]
        ));
        let filet = r##"{ "bordure": { "couleur": "#808080", "epaisseur": 1 } }"##;
        let document = Document::lire(&avec_cadre(2, filet)).unwrap();
        let ecrit = document.ecrire();
        assert!(!ecrit.contains("bord\""), "{ecrit}");
        assert!(!ecrit.contains("marge"), "{ecrit}");
    }

    /// La version 1 est figée par la version 0.1.0 de l'outil (ADR 0007) : un document qui
    /// s'y dit ne peut pas porter de cadre, qu'elle ne connaît pas.
    #[test]
    fn un_cadre_en_version_1_est_refuse() {
        let json = avec_cadre(1, CADRE_COMPLET);
        assert!(
            matches!(refus(&json), Erreur::DocumentInvalide(m) if m.contains("version 2")),
            "accepté : un cadre en version 1"
        );
    }

    /// Un document dont la capture est recadrée : l'image d'origine des exemples fait 20 × 10.
    fn avec_rognage(version: u32, zone: [u32; 4]) -> String {
        let [x, y, l, h] = zone;
        remplacer(r#""version": 1"#, &format!(r#""version": {version}"#)).replacen(
            "\n  ]\n}",
            &format!(
                "\n  ],\n  \"rognage\": {{ \"x\": {x}, \"y\": {y}, \"largeur\": {l}, \"hauteur\": {h} }}\n}}"
            ),
            1,
        )
    }

    #[test]
    fn un_rognage_s_ecrit_en_version_10_et_se_relit_a_l_identique() {
        let document = Document::lire(&avec_rognage(10, [3, 2, 12, 7])).unwrap();
        let zone = RectPx {
            x: 3,
            y: 2,
            largeur: 12,
            hauteur: 7,
        };
        assert_eq!(document.rognage, Some(zone));
        assert_eq!(document.zone_gardee(), zone);
        let ecrit = document.ecrire();
        assert!(ecrit.contains(r#""version": 10"#), "{ecrit}");
        assert_eq!(Document::lire(&ecrit).unwrap(), document);

        // Retiré, le document revient à la version de ce qu'il emploie encore.
        let entiere = Document {
            rognage: None,
            ..document
        };
        assert_eq!(entiere.version(), 1);
        assert!(!entiere.ecrire().contains("rognage"));
        assert_eq!(
            entiere.zone_gardee(),
            RectPx {
                x: 0,
                y: 0,
                largeur: 20,
                hauteur: 10
            }
        );
    }

    /// Une version qui n'a pas le rognage rendrait la capture entière : ce qu'on a coupé y
    /// reparaîtrait sans un mot.
    #[test]
    fn un_rognage_en_version_9_est_refuse() {
        assert!(
            matches!(
                refus(&avec_rognage(9, [3, 2, 12, 7])),
                Erreur::DocumentInvalide(m) if m.contains("version 10")
            ),
            "accepté : un rognage en version 9"
        );
    }

    #[test]
    fn un_rognage_vide_ou_hors_de_l_image_est_refuse() {
        for zone in [
            [3, 2, 0, 7],
            [3, 2, 12, 0],
            [9, 2, 12, 7],
            [3, 4, 12, 7],
            [u32::MAX, 0, u32::MAX, 1],
        ] {
            assert!(
                matches!(
                    refus(&avec_rognage(10, zone)),
                    Erreur::DocumentInvalide(m) if m.contains("rognage")
                ),
                "accepté : {zone:?}"
            );
        }
        // L'image entière est une zone comme une autre.
        Document::lire(&avec_rognage(10, [0, 0, 20, 10])).unwrap();
    }

    /// Le cadre entoure ce qui reste, pas la capture entière.
    #[test]
    fn l_emprise_est_celle_de_la_zone_gardee() {
        let mut document = Document::lire(&avec_rognage(10, [3, 2, 12, 7])).unwrap();
        assert_eq!(document.emprise(), Emprise::sans_cadre(12, 7));
        let cadre = Cadre {
            marge: 4,
            ..Cadre::default()
        };
        document.cadre = Some(cadre.clone());
        assert_eq!(document.emprise(), cadre.emprise(12, 7));
        assert_eq!(document.emprise().largeur, 20);
    }

    /// La garde de l'ADR 0017, pour le cadre : un document encadré s'écrit en version 2 ;
    /// son cadre retiré, il redevient lisible par la 0.1.0.
    #[test]
    fn un_cadre_fait_ecrire_le_document_en_version_2() {
        let (mut document, _) = Document::nouveau("origine.png", &png()).unwrap();
        assert!(!document.ecrire().contains("cadre"));
        document.cadre = Some(Cadre {
            marge: 2,
            ..Cadre::default()
        });
        document.valider().unwrap();
        assert_eq!(version_ecrite(&document), 2);
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        document.cadre = None;
        assert_eq!(version_ecrite(&document), 1);
    }

    #[test]
    fn refuse_un_cadre_inconnu_ou_qui_ne_se_rend_pas() {
        // Ce qui ne se lit pas.
        for cadre in [
            r##"{ "marge": 4, "biseau": 2 }"##,
            r##"{ "bord": { "genre": "ondule" } }"##,
            r##"{ "bord": { "genre": "arrondi", "rayon": 3, "lisse": true } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": ["dessous"], "profondeur": 3, "pas": 4, "graine": 1 } }"##,
            r##"{ "bordure": { "couleur": "#808080", "epaisseur": 1, "relief": "bombe" } }"##,
            r##"{ "bordure": { "couleur": "#808080", "epaisseur": 1.5 } }"##,
            r##"{ "ombre": { "couleur": "#00000080", "flou": 4 } }"##,
            r##"{ "ombre": { "couleur": "#00000080", "flou": 4, "decalage": [0, 2], "angle": 45 } }"##,
            r##"{ "marge": -2 }"##,
        ] {
            assert!(
                matches!(refus(&avec_cadre(2, cadre)), Erreur::Lecture(_)),
                "accepté : {cadre}"
            );
        }
        // Ce qui se lit mais ne se rend pas, ou rien.
        for cadre in [
            r##"{}"##,
            r##"{ "bord": { "genre": "droit" } }"##,
            r##"{ "bord": { "genre": "arrondi", "rayon": 0 } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": [], "profondeur": 3, "pas": 4, "graine": 1 } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": ["bas", "bas"], "profondeur": 3, "pas": 4, "graine": 1 } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": ["bas"], "profondeur": 0, "pas": 4, "graine": 1 } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": ["bas"], "profondeur": 3, "pas": 1, "graine": 1 } }"##,
            r##"{ "bord": { "genre": "dechire", "cotes": ["bas"], "profondeur": 3, "pas": 4, "graine": 1 }, "bordure": { "couleur": "#808080", "epaisseur": 2, "relief": "creux" } }"##,
            r##"{ "bordure": { "couleur": "#808080", "epaisseur": 0 } }"##,
            r##"{ "bordure": { "couleur": "#808080", "epaisseur": 1001 } }"##,
            r##"{ "ombre": { "couleur": "#00000000", "flou": 4, "decalage": [0, 2] } }"##,
            r##"{ "ombre": { "couleur": "#00000080", "flou": 4, "decalage": [0, -1001] } }"##,
            r##"{ "ombre": { "couleur": "#00000080", "flou": 1001, "decalage": [0, 0] } }"##,
            r##"{ "marge": 1001 }"##,
        ] {
            assert!(
                matches!(refus(&avec_cadre(2, cadre)), Erreur::DocumentInvalide(m) if m.contains("cadre")),
                "accepté : {cadre}"
            );
        }
        // Un fond seul n'est pas vide : il comble les pixels transparents de l'image.
        Document::lire(&avec_cadre(2, r##"{ "fond": "#ffffff" }"##)).unwrap();
    }

    #[test]
    fn refuse_ce_qui_n_est_pas_un_document() {
        assert!(matches!(refus("pas du json"), Erreur::Lecture(_)));
        assert!(matches!(refus(r#"{"version": 1}"#), Erreur::Lecture(_)));
        let json = remplacer(
            r#""format": "capture-craft/document""#,
            r#""format": "autre""#,
        );
        assert!(matches!(refus(&json), Erreur::Lecture(m) if m.contains("autre")));
    }

    #[test]
    fn refuse_ce_qui_se_lit_mais_ne_se_rend_pas() {
        for (de, par) in [
            // Un masque translucide laisse voir ce qu'il couvre.
            (
                r##""genre": "aplat", "couleur": "#000000""##,
                r##""genre": "aplat", "couleur": "#000000fe""##,
            ),
            (
                r##""couleur": "#808080", "grain""##,
                r##""couleur": "#80808080", "grain""##,
            ),
            // Un masque qui ne couvre rien.
            (
                r#""x": 2, "y": 2, "largeur": 6"#,
                r#""x": 20, "y": 2, "largeur": 6"#,
            ),
            (
                r#""x": 2, "y": 2, "largeur": 6"#,
                r#""x": 2, "y": 2, "largeur": 0"#,
            ),
            (r#""grain": 2"#, r#""grain": 0"#),
            (r#""epaisseur": 2 }"#, r#""epaisseur": 0 }"#),
            (r#""epaisseur": 2 }"#, r#""epaisseur": -1 }"#),
            (
                r#""de": [1, 1], "vers": [5, 5]"#,
                r#""de": [1, 1], "vers": [1, 1]"#,
            ),
            (
                r#""points": [[0, 0], [1, 2], [3, 1]]"#,
                r#""points": [[0, 0]]"#,
            ),
            (
                r#""largeur": 4, "hauteur": 3 }, "fond""#,
                r#""largeur": -4, "hauteur": 3 }, "fond""#,
            ),
            (r##", "fond": "#00ff00""##, ""),
            (
                r#""largeur": 20, "hauteur": 10"#,
                r#""largeur": 0, "hauteur": 10"#,
            ),
            (r#""fichier": "origine.png""#, r#""fichier": """#),
            (
                r#""fichier": "origine.png""#,
                r#""fichier": "/tmp/origine.png""#,
            ),
            (
                r#""fichier": "origine.png""#,
                r#""fichier": "C:/captures/origine.png""#,
            ),
            (
                r#""fichier": "origine.png""#,
                r#""fichier": "captures\\origine.png""#,
            ),
            (
                r#""fichier": "origine.png""#,
                r#""fichier": "captures//origine.png""#,
            ),
            (
                r#""fichier": "origine.png""#,
                r#""fichier": "./origine.png""#,
            ),
            (r#""fichier": "origine.png""#, r#""fichier": "captures/..""#),
            // Un texte qui ne s'écrirait pas, ou pas en entier.
            (r#""taille": 6"#, r#""taille": 0"#),
            (r#""taille": 6"#, r#""taille": -6"#),
            (r#""taille": 6"#, r#""taille": 10001"#),
            (r#""position": [1, 1]"#, r#""position": [1e39, 1]"#),
            (r#""texte": "Étape 1\nà vérifier""#, r#""texte": """#),
            (
                r#""texte": "Étape 1\nà vérifier""#,
                r#""texte": " \n\u00a0""#,
            ),
            (r#""texte": "Étape 1\nà vérifier""#, r#""texte": "\u200b""#),
            (r#""texte": "Étape 1\nà vérifier""#, r#""texte": "a\tb""#),
            (r#""texte": "Étape 1\nà vérifier""#, r#""texte": "ok 😀""#),
            (
                r##""couleur": "#ffffff", "epaisseur": 1 }"##,
                r##""couleur": "#ffffff", "epaisseur": 0 }"##,
            ),
        ] {
            assert!(
                matches!(refus(&remplacer(de, par)), Erreur::DocumentInvalide(_)),
                "accepté : {par}"
            );
        }
        let json = exemple();
        let empreinte = empreinte_sha256(&png());
        for faux in [
            empreinte[..63].to_owned(),
            empreinte.to_uppercase(),
            "z".repeat(64),
        ] {
            let json = json.replace(&empreinte, &faux);
            assert!(
                matches!(refus(&json), Erreur::DocumentInvalide(_)),
                "accepté : {faux}"
            );
        }
    }

    #[test]
    fn admet_un_chemin_relatif_qui_remonte() {
        for chemin in [
            "origine.png",
            "2026/11/origine.png",
            "../originaux/origine.png",
        ] {
            let json = remplacer(
                r#""fichier": "origine.png""#,
                &format!(r#""fichier": "{chemin}""#),
            );
            assert_eq!(Document::lire(&json).unwrap().origine.fichier, chemin);
        }
    }

    #[test]
    fn le_refus_d_un_texte_nomme_le_caractere_que_la_police_n_a_pas() {
        let json = remplacer(
            r#""texte": "Étape 1\nà vérifier""#,
            r#""texte": "Étape 1 ✅""#,
        );
        let message = refus(&json).to_string();
        assert!(
            message.contains("n° 9") && message.contains("✅") && message.contains("U+2705"),
            "{message}"
        );
    }

    #[test]
    fn le_refus_nomme_l_annotation_fautive() {
        let json = remplacer(r#""grain": 2"#, r#""grain": 0"#);
        let message = refus(&json).to_string();
        assert!(
            message.contains("n° 8") && message.contains("masque"),
            "{message}"
        );
    }

    /// La provenance d'une capture prise par l'outil : elle se relit telle qu'écrite, et un
    /// document qui n'en a pas — fait d'une image quelconque — reste lisible.
    #[test]
    fn la_provenance_s_ecrit_et_se_relit() {
        let avec = remplacer(
            r#""annotations": ["#,
            r#""provenance": { "date": "2026-11-19T14:02:11+01:00", "application": "Safari", "fenetre": "Issue #8 · capture-craft" },
  "annotations": ["#,
        );
        let document = Document::lire(&avec).unwrap();
        assert_eq!(
            document.provenance,
            Some(Provenance {
                date: "2026-11-19T14:02:11+01:00".into(),
                application: Some("Safari".into()),
                fenetre: Some("Issue #8 · capture-craft".into()),
            })
        );
        assert_eq!(Document::lire(&document.ecrire()).unwrap(), document);
        assert_eq!(Document::lire(&exemple()).unwrap().provenance, None);
        assert!(
            !Document::lire(&exemple())
                .unwrap()
                .ecrire()
                .contains("provenance")
        );

        let sans_fenetre = remplacer(
            r#""annotations": ["#,
            r#""provenance": { "date": "2026-11-19T13:02:11Z" },
  "annotations": ["#,
        );
        let provenance = Document::lire(&sans_fenetre).unwrap().provenance.unwrap();
        assert_eq!((provenance.application, provenance.fenetre), (None, None));
    }

    #[test]
    fn refuse_une_provenance_inconnue_ou_mal_datee() {
        let provenance = |contenu: &str| {
            remplacer(
                r#""annotations": ["#,
                &format!(
                    r#""provenance": {{ {contenu} }},
  "annotations": ["#
                ),
            )
        };
        assert!(matches!(
            refus(&provenance(
                r#""date": "2026-11-19T14:02:11+01:00", "ecran": 2"#
            )),
            Erreur::Lecture(_)
        ));
        assert!(matches!(
            refus(&provenance(r#""application": "Safari""#)),
            Erreur::Lecture(_)
        ));
        for date in [
            "19/11/2026 14:02:11",
            "2026-11-19 14:02:11+01:00",
            "2026-11-19T14:02:11",
            "2026-11-19T14:02:11+0100",
            "2026-11-19T14:02:11+01:00 ",
            "",
        ] {
            let message = refus(&provenance(&format!(r#""date": "{date}""#))).to_string();
            assert!(message.contains("date de provenance"), "{date} : {message}");
        }
    }
}
