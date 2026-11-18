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

use crate::texte::{self, Graisse};
use crate::{Avertissement, Couleur, Erreur, Point, Rect, RectPx, decoder_png};

/// Ce que porte le champ `format` de tout document.
pub const FORMAT: &str = "capture-craft/document";

/// La version du format que ce code écrit, et la seule qu'il lit.
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub format: String,
    pub version: u32,
    pub origine: Origine,
    /// Dans l'ordre où elles se dessinent : la dernière est au-dessus.
    pub annotations: Vec<Annotation>,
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
    Ligne {
        de: Point,
        vers: Point,
        trace: Trace,
    },
    /// La pointe est en `vers`.
    Fleche {
        de: Point,
        vers: Point,
        trace: Trace,
    },
    /// Un contour, un fond, ou les deux.
    Rectangle {
        zone: Rect,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trace: Option<Trace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fond: Option<Couleur>,
    },
    /// Inscrite dans `zone`.
    Ellipse {
        zone: Rect,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trace: Option<Trace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fond: Option<Couleur>,
    },
    /// Un trait à main levée, par ses points.
    Crayon { points: Vec<Point>, trace: Trace },
    /// Comme un crayon, mais qui teinte ce qu'il couvre au lieu de le recouvrir : un texte
    /// noir surligné reste noir.
    Surligneur { points: Vec<Point>, trace: Trace },
    /// Détruit ce qu'il couvre, sans le lire — voir le module `masque`.
    Masque { zone: RectPx, motif: GenreMasque },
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
    },
}

/// La plus grande taille de texte admise, en pixels. Au-delà, aucune image ne contient une
/// lettre entière, et les coordonnées des contours s'approchent de ce qu'un nombre à virgule
/// flottante ne représente plus : le texte ne se dessinerait pas, sans le dire.
pub const TAILLE_MAX_TEXTE: f32 = 10_000.0;

/// Ce qu'un masque met à la place de l'image. Aucun des deux ne lit l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "genre", rename_all = "snake_case", deny_unknown_fields)]
pub enum GenreMasque {
    /// Une couleur unie.
    Aplat { couleur: Couleur },
    /// Des pavés de `grain` pixels de côté, autour de `couleur`, tirés de `graine`.
    Mosaique {
        couleur: Couleur,
        grain: u32,
        graine: u32,
    },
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
        }
    }

    pub fn est_un_masque(&self) -> bool {
        matches!(self, Annotation::Masque { .. })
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
        let document = Document {
            format: FORMAT.to_owned(),
            version: VERSION,
            origine: Origine {
                fichier: fichier.to_owned(),
                sha256: empreinte_sha256(octets_png),
                largeur: lue.image.largeur(),
                hauteur: lue.image.hauteur(),
            },
            annotations: Vec::new(),
        };
        document.valider()?;
        Ok((document, lue.avertissements))
    }

    /// Lit un document. Refuse ce qui n'en est pas un, une version inconnue, un champ ou un
    /// type d'annotation inconnu, et ce qui se lit mais ne se rend pas.
    pub fn lire(json: &str) -> Result<Document, Erreur> {
        let entete: Entete =
            serde_json::from_str(json).map_err(|e| Erreur::Lecture(e.to_string()))?;
        if entete.format != FORMAT {
            return Err(Erreur::Lecture(format!(
                "le champ « format » vaut « {} », attendu « {FORMAT} »",
                entete.format
            )));
        }
        if entete.version != VERSION {
            return Err(Erreur::VersionInconnue(entete.version));
        }
        let document: Document =
            serde_json::from_str(json).map_err(|e| Erreur::Lecture(e.to_string()))?;
        document.valider()?;
        Ok(document)
    }

    /// Écrit le document, indenté : il doit se lire et se comparer sans l'outil.
    pub fn ecrire(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("un document s'écrit toujours");
        json.push('\n');
        json
    }

    /// Vérifie que ce que le document décrit se rend. Appelée à la lecture, et de nouveau
    /// avant chaque rendu : un document construit en mémoire n'est pas passé par la lecture.
    pub fn valider(&self) -> Result<(), Erreur> {
        let invalide = |m: String| Err(Erreur::DocumentInvalide(m));
        if self.format != FORMAT {
            return invalide(format!("format « {} », attendu « {FORMAT} »", self.format));
        }
        if self.version != VERSION {
            return Err(Erreur::VersionInconnue(self.version));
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
        for (i, annotation) in self.annotations.iter().enumerate() {
            if let Err(raison) = annotation.valider(o.largeur, o.hauteur) {
                return invalide(format!(
                    "annotation n° {} ({}) : {raison}",
                    i + 1,
                    annotation.nom()
                ));
            }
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
    fn valider(&self, largeur: u32, hauteur: u32) -> Result<(), String> {
        match self {
            Annotation::Ligne { de, vers, trace } | Annotation::Fleche { de, vers, trace } => {
                valider_points(&[*de, *vers], 2)?;
                if de == vers {
                    return Err("ses deux extrémités sont confondues".into());
                }
                trace.valider()
            }
            Annotation::Rectangle { zone, trace, fond }
            | Annotation::Ellipse { zone, trace, fond } => {
                zone.valider()?;
                if trace.is_none() && fond.is_none() {
                    return Err("ni contour ni fond : elle ne dessinerait rien".into());
                }
                trace.map_or(Ok(()), |t| t.valider())
            }
            Annotation::Crayon { points, trace } | Annotation::Surligneur { points, trace } => {
                valider_points(points, 2)?;
                trace.valider()
            }
            Annotation::Masque { zone, motif } => {
                // Un masque qui ne couvre rien est le pire des résultats plausibles : le
                // document dit « masqué », l'image dit tout.
                if zone.dans(largeur, hauteur).is_none() {
                    return Err(format!(
                        "zone {} × {} en ({}, {}) : elle ne couvre aucun pixel d'une image de \
                         {largeur} × {hauteur}",
                        zone.largeur, zone.hauteur, zone.x, zone.y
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
                ..
            } => {
                valider_points(&[*position], 1)?;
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texte::Graisse;
    use crate::{ImageRvba, encoder_png};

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

    fn refus(json: &str) -> Erreur {
        Document::lire(json).expect_err("ce document aurait dû être refusé")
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
            }
        );
        assert_eq!(
            document.annotations[7],
            Annotation::Masque {
                zone: RectPx {
                    x: 10,
                    y: 2,
                    largeur: 6,
                    hauteur: 3
                },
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
            (r#""type": "ligne","#, r#""type": "ligne", "ombre": true,"#),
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
        for version in [0, 2, 17] {
            let json = remplacer(r#""version": 1"#, &format!(r#""version": {version}"#));
            assert_eq!(refus(&json), Erreur::VersionInconnue(version));
        }
        // Même quand le reste ne se lirait pas en version 1 : la version se lit d'abord,
        // pour que le refus dise « trop récent » et non « champ inconnu ».
        let json = remplacer(r#""version": 1,"#, r#""version": 2, "calques": [],"#);
        assert_eq!(refus(&json), Erreur::VersionInconnue(2));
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
}
