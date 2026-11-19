//! L'étape numérotée (issue #17) : une pastille pleine, et son numéro dessus.
//!
//! La géométrie vit ici, et nulle part ailleurs : le rendu la dessine, la validation la
//! construit pour s'assurer qu'elle se dessine, la boîte la mesure. Les trois voient donc la
//! même pastille.
//!
//! Le numéro s'écrit avec la police de l'outil, en grasse (ADR 0006), à une taille fixe par
//! rapport à la pastille : de l'étape 1 à l'étape 12, les chiffres ont la même hauteur, et une
//! suite d'étapes reste homogène. C'est la pastille qui s'allonge quand le numéro ne tient
//! plus dans un cercle — en gélule, ou en rectangle aux coins arrondis —, comme une pastille
//! de notification.

use serde::{Deserialize, Serialize};
use tiny_skia::{Path, PathBuilder, Transform};

use crate::texte::{self, Graisse};
use crate::{Point, Rect};

/// La forme d'une étape numérotée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormeEtape {
    /// Un disque ; une gélule quand le numéro est trop large pour lui.
    Cercle,
    /// Un carré aux coins arrondis ; un rectangle quand le numéro est trop large pour lui.
    Carre,
}

impl FormeEtape {
    pub const TOUTES: [FormeEtape; 2] = [FormeEtape::Cercle, FormeEtape::Carre];
}

/// La plus grande taille d'étape admise, en pixels : celle du texte, pour la même raison.
pub(crate) const TAILLE_MAX_ETAPE: f32 = crate::TAILLE_MAX_TEXTE;

/// Le cadratin des chiffres, en fraction de la taille de la pastille. Les chiffres d'Inter
/// ont la hauteur des capitales, 0,727 cadratin : ils occupent ainsi 44 % de la hauteur.
const CHIFFRES: f32 = 0.6;
/// La place laissée autour du numéro quand la pastille s'allonge pour lui, de part et
/// d'autre ensemble, en fraction de sa taille.
const MARGE: f32 = 0.5;
/// Le rayon des coins du carré, en fraction de sa taille.
const COINS_DU_CARRE: f32 = 0.22;
/// Les poignées d'un quart de cercle tracé par une courbe de Bézier cubique.
const KAPPA: f32 = 0.552_284_8;

/// Une étape, prête à dessiner : le fond, les chiffres, et la boîte qui contient le tout.
pub(crate) struct Pastille {
    pub(crate) fond: Path,
    pub(crate) chiffres: Path,
    pub(crate) boite: Rect,
}

/// La pastille d'une étape centrée en `centre`, haute de `taille` pixels.
///
/// Elle est au moins aussi large que haute ; au-delà, aussi large que l'encre de son numéro
/// plus la moitié de sa taille. Le numéro est centré par son encre, et non par l'avance de
/// ses chiffres : un « 1 », étroit et décalé dans sa chasse, tombe au milieu.
pub(crate) fn pastille(
    centre: Point,
    numero: u32,
    taille: f32,
    forme: FormeEtape,
) -> Result<Pastille, String> {
    let mise = texte::mettre_en_page(&numero.to_string(), Graisse::Grasse)?;
    let chiffres = mise
        .chemin(Point::new(0.0, 0.0), taille * CHIFFRES)?
        .ok_or("le numéro n'a pas de dessin")?;
    let encre = chiffres.bounds();
    let largeur = taille.max(encre.width() + MARGE * taille);
    let boite = Rect {
        x: centre.x - largeur / 2.0,
        y: centre.y - taille / 2.0,
        largeur,
        hauteur: taille,
    };
    let chiffres = chiffres
        .transform(Transform::from_translate(
            centre.x - (encre.left() + encre.width() / 2.0),
            centre.y - (encre.top() + encre.height() / 2.0),
        ))
        .ok_or("le numéro ne se place pas")?;
    let rayon = match forme {
        FormeEtape::Cercle => taille / 2.0,
        FormeEtape::Carre => taille * COINS_DU_CARRE,
    };
    let fond = rectangle_arrondi(boite, rayon).ok_or("la pastille ne se dessine pas")?;
    Ok(Pastille {
        fond,
        chiffres,
        boite,
    })
}

/// Un rectangle aux coins arrondis de `rayon`, borné à la moitié du plus petit côté : à cette
/// borne, un carré devient un disque et un rectangle une gélule.
fn rectangle_arrondi(r: Rect, rayon: f32) -> Option<Path> {
    let rayon = rayon.min(r.largeur / 2.0).min(r.hauteur / 2.0);
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.largeur, r.y + r.hauteur);
    let k = rayon * KAPPA;
    let mut c = PathBuilder::new();
    c.move_to(x0 + rayon, y0);
    c.line_to(x1 - rayon, y0);
    c.cubic_to(x1 - rayon + k, y0, x1, y0 + rayon - k, x1, y0 + rayon);
    c.line_to(x1, y1 - rayon);
    c.cubic_to(x1, y1 - rayon + k, x1 - rayon + k, y1, x1 - rayon, y1);
    c.line_to(x0 + rayon, y1);
    c.cubic_to(x0 + rayon - k, y1, x0, y1 - rayon + k, x0, y1 - rayon);
    c.line_to(x0, y0 + rayon);
    c.cubic_to(x0, y0 + rayon - k, x0 + rayon - k, y0, x0 + rayon, y0);
    c.close();
    c.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn largeur(numero: u32) -> f32 {
        pastille(Point::new(100.0, 100.0), numero, 40.0, FormeEtape::Cercle)
            .unwrap()
            .boite
            .largeur
    }

    /// Un chiffre tient dans le disque ; deux et plus l'allongent, sans que les chiffres
    /// rapetissent.
    #[test]
    fn la_pastille_s_allonge_pour_un_numero_large_et_pas_avant() {
        for n in [0, 1, 4, 7, 8, 9] {
            assert_eq!(largeur(n), 40.0, "{n}");
        }
        assert!(largeur(10) > 40.0);
        assert!(largeur(888) > largeur(88));
        let hauteur = |n| {
            pastille(Point::new(0.0, 0.0), n, 40.0, FormeEtape::Carre)
                .unwrap()
                .chiffres
                .bounds()
                .height()
        };
        // Le même chiffre, seul ou répété : la même hauteur, la pastille ne réduit rien.
        assert!((hauteur(1) - hauteur(1111)).abs() < 0.01);
    }

    /// Le numéro est centré par son encre, sur le centre de la pastille.
    #[test]
    fn le_numero_est_au_centre_de_la_pastille() {
        for n in [1, 7, 42, 1000] {
            let p = pastille(Point::new(50.0, 30.0), n, 24.0, FormeEtape::Cercle).unwrap();
            let e = p.chiffres.bounds();
            let (cx, cy) = (e.left() + e.width() / 2.0, e.top() + e.height() / 2.0);
            assert!(
                (cx - 50.0).abs() < 0.01 && (cy - 30.0).abs() < 0.01,
                "{n} : {e:?}"
            );
            let b = p.fond.bounds();
            assert!(
                (b.left() - p.boite.x).abs() < 0.01 && (b.width() - p.boite.largeur).abs() < 0.01
            );
        }
    }
}
