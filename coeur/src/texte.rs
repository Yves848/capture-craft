//! Le texte : une police embarquée, façonnée par `harfrust`, dessinée en chemins (ADR 0006).
//!
//! Un texte se dessine comme toute autre forme : chaque glyphe devient un chemin que le
//! moteur du cœur remplit. Aucune police du système n'est lue, jamais — le même document
//! donne la même image sur toutes les machines.
//!
//! Le façonnage n'est pas un luxe : les polices actuelles ne crènent que par leur table
//! `GPOS`, qu'un dessin glyphe par glyphe ignore. Sans lui, « AVATAR » sort trop large de
//! 10,8 pixels à 32 pixels (mesure de l'ADR 0006).

use std::sync::OnceLock;

use harfrust::{Buffer, BufferFlags, Direction, ShapeOptions, ShaperFont, shape};
use serde::{Deserialize, Serialize};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
};
use tiny_skia::{Path, PathBuilder, Transform};

use crate::{Alignement, Point, Rect};

/// La graisse d'un texte : l'un des deux fichiers de la police embarquée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Graisse {
    Normale,
    Grasse,
}

/// Le nom de la police, tel que le disent les refus.
pub(crate) const NOM_POLICE: &str = "Inter";

/// Inter Regular, la police des annotations (ADR 0006). Publique pour que l'interface
/// l'emploie aussi sans l'embarquer une seconde fois.
pub const INTER_REGULAR: &[u8] = include_bytes!("../polices/Inter-Regular.ttf");
/// Inter Bold, la graisse grasse des annotations.
pub const INTER_BOLD: &[u8] = include_bytes!("../polices/Inter-Bold.ttf");

/// Une police prête à servir : ses octets, et ce que `harfrust` en a lu une fois pour toutes.
struct Police {
    octets: &'static [u8],
    faconnage: harfrust::Font,
    /// Unités de dessin par cadratin, ascendante, descendante (négative) et interligne,
    /// en unités de dessin.
    unites_par_em: f32,
    ascendante: f32,
    descendante: f32,
    interligne: f32,
}

impl Police {
    fn charger(octets: &'static [u8]) -> Police {
        // Les deux fichiers sont dans le binaire, et un test vérifie qu'ils se lisent : un
        // échec ici n'est pas une donnée de l'utilisateur, c'est un défaut de construction.
        let faconnage = harfrust::Font::new(octets, 0).expect("police embarquée illisible");
        let lecture = FontRef::new(octets).expect("police embarquée illisible");
        let mesures = lecture.metrics(Size::unscaled(), LocationRef::default());
        Police {
            octets,
            faconnage,
            unites_par_em: f32::from(mesures.units_per_em),
            ascendante: mesures.ascent,
            descendante: mesures.descent,
            interligne: mesures.leading,
        }
    }

    fn lecture(&self) -> FontRef<'static> {
        FontRef::new(self.octets).expect("police embarquée illisible")
    }

    /// La hauteur d'une ligne, en unités de dessin.
    fn hauteur_de_ligne(&self) -> f32 {
        self.ascendante - self.descendante + self.interligne
    }
}

fn police(graisse: Graisse) -> &'static Police {
    static NORMALE: OnceLock<Police> = OnceLock::new();
    static GRASSE: OnceLock<Police> = OnceLock::new();
    match graisse {
        Graisse::Normale => NORMALE.get_or_init(|| Police::charger(INTER_REGULAR)),
        Graisse::Grasse => GRASSE.get_or_init(|| Police::charger(INTER_BOLD)),
    }
}

/// Un glyphe placé, en unités de dessin : `x` depuis le début de sa ligne, `ligne` à partir
/// de 0, `y` au-dessus de la ligne de base.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    glyphe: u32,
    x: f32,
    y: f32,
    ligne: usize,
}

/// Un texte façonné, avant toute taille et toute position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MiseEnPage {
    graisse: Graisse,
    places: Vec<Place>,
    /// La largeur de la ligne la plus longue, et le nombre de lignes.
    largeur: f32,
    lignes: usize,
    /// La largeur de chaque ligne, pour les aligner entre elles (ADR 0040).
    largeurs: Vec<f32>,
}

/// Façonne un texte : une ligne par `\n`, chacune de gauche à droite.
///
/// Refuse un caractère de contrôle autre que `\n`, et tout caractère auquel la police ne
/// donne pas de glyphe. Le dessiner — le rectangle `.notdef` à sa place — rendrait une image
/// plausible et fausse : un rectangle à la place d'un mot, qui ne se voit pas dans une
/// vignette (spécification, § 5.5).
pub(crate) fn mettre_en_page(texte: &str, graisse: Graisse) -> Result<MiseEnPage, String> {
    if let Some(c) = texte.chars().find(|c| c.is_control() && *c != '\n') {
        return Err(format!(
            "le caractère de contrôle U+{:04X} n'a pas de dessin ; les lignes se séparent par \
             « \\n »",
            u32::from(c)
        ));
    }
    let police = police(graisse);
    let faconneur = ShaperFont::new(&police.faconnage);
    let mut places = Vec::new();
    let mut largeur: f32 = 0.0;
    let mut lignes = 0;
    let mut largeurs = Vec::new();
    for (n, ligne) in texte.split('\n').enumerate() {
        lignes = n + 1;
        largeurs.push(0.0);
        if ligne.is_empty() {
            continue;
        }
        let mut tampon = Buffer::new();
        tampon.push_str(ligne);
        tampon.guess_segment_properties();
        // Une seule direction : la police n'a aucune écriture de droite à gauche, et un
        // sens deviné d'après le contenu changerait l'ordre des glyphes sans le dire.
        tampon.set_direction(Direction::LeftToRight);
        tampon.set_flags(BufferFlags::BEGINNING_OF_TEXT | BufferFlags::END_OF_TEXT);
        shape(&faconneur, &mut tampon, ShapeOptions::new())
            .map_err(|e| format!("façonnage impossible : {e:?}"))?;

        let mut x = 0.0f32;
        for (info, position) in tampon.glyph_infos().iter().zip(tampon.glyph_positions()) {
            if info.glyph_id == 0 {
                let c = ligne
                    .get(info.cluster as usize..)
                    .and_then(|reste| reste.chars().next())
                    .unwrap_or('\u{FFFD}');
                return Err(format!(
                    "le caractère « {c} » (U+{:04X}) n'existe pas dans la police de l'outil, \
                     {NOM_POLICE} : il ne serait pas dessiné",
                    u32::from(c)
                ));
            }
            places.push(Place {
                glyphe: info.glyph_id,
                x: x + position.x_offset as f32,
                y: position.y_offset as f32,
                ligne: n,
            });
            x += position.x_advance as f32;
        }
        largeur = largeur.max(x);
        largeurs[n] = x;
    }
    Ok(MiseEnPage {
        graisse,
        places,
        largeur,
        lignes,
        largeurs,
    })
}

/// La marge du fond d'un texte autour de ses lignes, en largeur et en hauteur, et le rayon
/// de ses coins, en cadratins (ADR 0034). Une ligne d'Inter haute de 1,21 cadratin a 0,24
/// cadratin vide au-dessus de ses capitales et autant sous sa ligne de base : la marge
/// verticale, plus courte, les centre dans le fond.
const MARGE_DU_FOND: [f32; 2] = [0.35, 0.15];
const RAYON_DU_FOND: f32 = 0.25;

/// Le fond d'un texte posé en `position`, de `dimensions` en pixels pour une `taille` donnée
/// : son rectangle, et le rayon de ses coins.
pub(crate) fn fond(position: Point, (largeur, hauteur): (f32, f32), taille: f32) -> (Rect, f32) {
    let (mx, my) = (MARGE_DU_FOND[0] * taille, MARGE_DU_FOND[1] * taille);
    (
        Rect {
            x: position.x - mx,
            y: position.y - my,
            largeur: largeur + 2.0 * mx,
            hauteur: hauteur + 2.0 * my,
        },
        RAYON_DU_FOND * taille,
    )
}

/// La demi-largeur de la base de la queue d'une bulle, en cadratins : assez pour qu'elle se
/// voie, pas tant qu'elle mange le fond.
const DEMI_BASE_DE_LA_QUEUE: f32 = 0.42;

/// La queue d'une bulle (ADR 0037) : un triangle dont le sommet est la `pointe`, et la base
/// sur le côté du `fond` que la pointe dépasse le plus — le bas, le haut, la gauche ou la
/// droite. La base suit la pointe le long de ce côté, sans entrer dans
/// les coins arrondis ; elle s'enfonce dans le fond de la profondeur d'un coin, pour que fond
/// et queue ne fassent qu'un. `None` quand la pointe est dans le fond : il n'y a pas de queue
/// à tracer.
///
/// Les sommets sont rendus dans le sens du contour du fond (`rectangle_arrondi`) : remplis
/// ensemble, au pourtour non nul, fond et queue se recouvrent sans laisser de jour.
pub(crate) fn queue(fond: Rect, rayon: f32, pointe: Point, taille: f32) -> Option<[Point; 3]> {
    let (x0, y0) = (fond.x, fond.y);
    let (x1, y1) = (fond.x + fond.largeur, fond.y + fond.hauteur);
    if pointe.x > x0 && pointe.x < x1 && pointe.y > y0 && pointe.y < y1 {
        return None;
    }
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (dx, dy) = (pointe.x - cx, pointe.y - cy);
    let r = rayon.min(fond.largeur / 2.0).min(fond.hauteur / 2.0);
    // Le côté que la pointe dépasse le plus. Celui que traverse la droite du centre à la
    // pointe favoriserait le haut et le bas d'un fond large : une pointe loin sur le côté y
    // prendrait une queue en lame, sa base presque dans l'axe de la queue.
    let verticale = dy.abs() - fond.hauteur / 2.0 >= dx.abs() - fond.largeur / 2.0;
    // Sur le côté choisi : sa longueur droite, entre les coins, et la base qui y tient.
    let (debut, fin) = if verticale {
        (x0 + r, x1 - r)
    } else {
        (y0 + r, y1 - r)
    };
    let demi = (DEMI_BASE_DE_LA_QUEUE * taille)
        .min((fin - debut) / 2.0)
        .max(0.0);
    let suivre = if verticale { pointe.x } else { pointe.y };
    let milieu = suivre.clamp(debut + demi, (fin - demi).max(debut + demi));
    let base = |p: f32| {
        if verticale {
            let y = if dy > 0.0 { y1 - r } else { y0 + r };
            Point::new(p, y)
        } else {
            let x = if dx > 0.0 { x1 - r } else { x0 + r };
            Point::new(x, p)
        }
    };
    let (a, b) = (base(milieu - demi), base(milieu + demi));
    // Deux fois l'aire signée, dans le repère de l'écran : positive dans le sens du contour
    // du fond.
    let aire = (a.x * b.y - b.x * a.y)
        + (b.x * pointe.y - pointe.x * b.y)
        + (pointe.x * a.y - a.x * pointe.y);
    if !aire.is_finite() || aire == 0.0 {
        return None;
    }
    Some(if aire > 0.0 {
        [a, b, pointe]
    } else {
        [b, a, pointe]
    })
}

impl MiseEnPage {
    /// La largeur et la hauteur du texte en pixels, pour une taille donnée : la ligne la plus
    /// longue, et autant de hauteurs de ligne que de lignes.
    pub(crate) fn dimensions(&self, taille: f32) -> (f32, f32) {
        let police = police(self.graisse);
        let echelle = taille / police.unites_par_em;
        (
            self.largeur * echelle,
            self.lignes as f32 * police.hauteur_de_ligne() * echelle,
        )
    }

    /// Les contours de tous les glyphes, en pixels de l'image : `coin` est le coin haut gauche
    /// de la première ligne, `taille` le cadratin en pixels. `None` si aucun glyphe n'a de
    /// contour — un texte fait d'espaces.
    pub(crate) fn chemin(&self, coin: Point, taille: f32) -> Result<Option<Path>, String> {
        self.chemin_aligne(coin, taille, Alignement::Gauche)
    }

    /// Les mêmes contours, chaque ligne décalée de ce qui lui manque pour faire la plus
    /// longue, à proportion de l'`alignement` : rien à gauche, la moitié au centre, tout à
    /// droite. La boîte du texte ne change pas.
    pub(crate) fn chemin_aligne(
        &self,
        coin: Point,
        taille: f32,
        alignement: Alignement,
    ) -> Result<Option<Path>, String> {
        let police = police(self.graisse);
        let lecture = police.lecture();
        let contours = lecture.outline_glyphs();
        let mut chemin = PathBuilder::new();
        for place in &self.places {
            let glyphe = contours.get(GlyphId::new(place.glyphe)).ok_or_else(|| {
                format!(
                    "glyphe n° {} absent de la police {NOM_POLICE}",
                    place.glyphe
                )
            })?;
            let base = police.ascendante + place.ligne as f32 * police.hauteur_de_ligne();
            let retrait = (self.largeur - self.largeurs.get(place.ligne).copied().unwrap_or(0.0))
                * alignement.part();
            let mut stylo = Stylo {
                chemin: &mut chemin,
                dx: retrait + place.x,
                dy: base - place.y,
            };
            glyphe
                .draw(
                    DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                    &mut stylo,
                )
                .map_err(|e| format!("glyphe n° {} illisible : {e}", place.glyphe))?;
        }
        let echelle = taille / police.unites_par_em;
        Ok(chemin.finish().and_then(|c| {
            c.transform(Transform::from_row(
                echelle, 0.0, 0.0, echelle, coin.x, coin.y,
            ))
        }))
    }
}

/// Reçoit les contours d'un glyphe, en unités de dessin et l'axe des y vers le haut, et les
/// écrit dans le chemin, l'axe des y vers le bas, décalés à la place du glyphe.
struct Stylo<'a> {
    chemin: &'a mut PathBuilder,
    dx: f32,
    dy: f32,
}

impl OutlinePen for Stylo<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.chemin.move_to(self.dx + x, self.dy - y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.chemin.line_to(self.dx + x, self.dy - y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.chemin
            .quad_to(self.dx + cx, self.dy - cy, self.dx + x, self.dy - y);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.chemin.cubic_to(
            self.dx + cx0,
            self.dy - cy0,
            self.dx + cx1,
            self.dy - cy1,
            self.dx + x,
            self.dy - y,
        );
    }

    fn close(&mut self) {
        self.chemin.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::empreinte_sha256;

    /// La queue sort du côté que la pointe dépasse le plus. Un fond large, une pointe loin à
    /// gauche et un peu au-dessus : la queue part de la gauche. Prise en haut, sa base serait
    /// presque dans l'axe de la queue — une lame d'un pixel, vue sur `essai/capture.json`.
    #[test]
    fn la_queue_sort_du_cote_que_la_pointe_depasse_le_plus() {
        // Un fond de 200 × 36 aux coins de 6, une taille de 24 : base de 2 × 0,42 × 24.
        let fond = Rect {
            x: 100.0,
            y: 100.0,
            largeur: 200.0,
            hauteur: 36.0,
        };
        let (rayon, taille) = (6.0, 24.0);
        let base = 2.0 * DEMI_BASE_DE_LA_QUEUE * taille;

        let pointe = Point::new(40.0, 80.0);
        let [a, b, sommet] = queue(fond, rayon, pointe, taille).unwrap();
        assert_eq!(sommet, pointe);
        assert_eq!(
            (a.x, b.x),
            (106.0, 106.0),
            "la base est sur le côté gauche : {a:?} {b:?}"
        );
        assert!(((a.y - b.y).abs() - base).abs() < 1e-3);

        let pointe = Point::new(220.0, 200.0);
        let [a, b, _] = queue(fond, rayon, pointe, taille).unwrap();
        assert_eq!(
            (a.y, b.y),
            (130.0, 130.0),
            "la base est sur le bas : {a:?} {b:?}"
        );
        assert!(((a.x - b.x).abs() - base).abs() < 1e-3);

        let pointe = Point::new(360.0, 128.0);
        let [a, b, _] = queue(fond, rayon, pointe, taille).unwrap();
        assert_eq!(
            (a.x, b.x),
            (294.0, 294.0),
            "la base est sur le côté droit : {a:?} {b:?}"
        );

        assert_eq!(queue(fond, rayon, Point::new(150.0, 110.0), taille), None);
    }

    fn glyphes(texte: &str) -> Vec<u32> {
        let mise = mettre_en_page(texte, Graisse::Normale).unwrap();
        mise.places.iter().map(|p| p.glyphe).collect()
    }

    /// Les polices font partie du format : un autre fichier — même une version corrigée
    /// d'Inter — change l'image de tout document qui contient du texte (ADR 0006). Ce test
    /// échoue tant que ce changement n'a pas été fait exprès.
    #[test]
    fn les_polices_embarquees_sont_celles_d_inter_4_1() {
        assert_eq!(
            empreinte_sha256(INTER_REGULAR),
            "40d692fce188e4471e2b3cba937be967878f631ad3ebbbdcd587687c7ebe0c82"
        );
        assert_eq!(
            empreinte_sha256(INTER_BOLD),
            "288316099b1e0a47a4716d159098005eef7c0066921f34e3200393dbdb01947f"
        );
    }

    #[test]
    fn chaque_glyphe_des_deux_polices_se_dessine() {
        for graisse in [Graisse::Normale, Graisse::Grasse] {
            let police = police(graisse);
            let lecture = police.lecture();
            let contours = lecture.outline_glyphs();
            let nombre = lecture
                .metrics(Size::unscaled(), LocationRef::default())
                .glyph_count;
            assert!(nombre > 2000, "{nombre} glyphes seulement");
            let mut chemin = PathBuilder::new();
            for id in 0..nombre {
                let glyphe = contours.get(GlyphId::new(id)).expect("glyphe absent");
                let mut stylo = Stylo {
                    chemin: &mut chemin,
                    dx: 0.0,
                    dy: 0.0,
                };
                glyphe
                    .draw(
                        DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                        &mut stylo,
                    )
                    .unwrap_or_else(|e| panic!("{graisse:?}, glyphe {id} : {e}"));
            }
        }
    }

    /// La garde du façonnage : Inter ne crène que par `GPOS`. Sans façonnage, « AV » serait
    /// aussi large que « A » suivi de « V ».
    #[test]
    fn le_crenage_rapproche_a_et_v() {
        let a = mettre_en_page("A", Graisse::Normale).unwrap().largeur;
        let v = mettre_en_page("V", Graisse::Normale).unwrap().largeur;
        let av = mettre_en_page("AV", Graisse::Normale).unwrap().largeur;
        assert!(
            av < a + v - 50.0,
            "« AV » large de {av} unités, « A » + « V » de {} : le crénage n'est pas appliqué",
            a + v
        );
    }

    #[test]
    fn un_accent_combinant_donne_le_glyphe_du_caractere_compose() {
        assert_eq!(glyphes("e\u{301}"), glyphes("é"));
        assert_eq!(glyphes("E\u{300}"), glyphes("È"));
    }

    #[test]
    fn ecrit_tout_le_francais_et_les_signes_d_une_annotation() {
        let texte = "àâäçéèêëîïôöùûüÿœæ ÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸŒÆ « guillemets » l’apostrophe … \
                     – — 12\u{a0}€ 3\u{202f}: → ← ↑ ↓ ✓ ✗ ⚠ • № ①";
        for graisse in [Graisse::Normale, Graisse::Grasse] {
            mettre_en_page(texte, graisse).unwrap();
        }
    }

    /// La garde de la couverture : un caractère sans glyphe n'est ni sauté, ni remplacé.
    #[test]
    fn refuse_un_caractere_absent_de_la_police_en_le_nommant() {
        for (texte, code) in [
            ("ok 😀", "U+1F600"),
            ("مرحبا", "U+0645"),
            ("日本", "U+65E5"),
        ] {
            let refus = mettre_en_page(texte, Graisse::Grasse).unwrap_err();
            assert!(refus.contains(code), "{texte} : {refus}");
        }
    }

    #[test]
    fn refuse_un_caractere_de_controle_autre_que_le_saut_de_ligne() {
        for texte in ["a\tb", "a\r\nb", "a\u{7}"] {
            let refus = mettre_en_page(texte, Graisse::Normale).unwrap_err();
            assert!(refus.contains("contrôle"), "{texte:?} : {refus}");
        }
        mettre_en_page("a\nb", Graisse::Normale).unwrap();
    }

    #[test]
    fn chaque_ligne_se_place_sous_la_precedente() {
        let une = mettre_en_page("Ligne", Graisse::Normale).unwrap();
        let trois = mettre_en_page("Ligne\n\nLigne plus longue", Graisse::Normale).unwrap();
        let (l1, h1) = une.dimensions(20.0);
        let (l3, h3) = trois.dimensions(20.0);
        assert_eq!(trois.lignes, 3);
        assert!(
            (h3 - 3.0 * h1).abs() < 1e-3,
            "{h3} pour 3 lignes, {h1} pour une"
        );
        assert!(l3 > l1);
        // Inter : ascendante 1984, descendante −494, aucun interligne, 2048 unités par
        // cadratin — une ligne de 20 pixels en occupe 24,2.
        assert!((h1 - 20.0 * 2478.0 / 2048.0).abs() < 1e-3, "{h1}");
        let derniere = trois.places.last().unwrap();
        assert_eq!(derniere.ligne, 2);
    }
}
