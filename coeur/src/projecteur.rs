//! Le projecteur (issue #44, ADR 0037) : un voile sur l'image, percé là où l'on veut mener
//! l'œil. Le geste d'une notice — « regarde ici » — sans rien dessiner sur ce qu'on montre.
//!
//! Tous les projecteurs d'un document percent **un même voile**. Il se pose une fois, à la
//! place du premier projecteur de la liste : ce qui est dessiné avant lui est voilé hors des
//! zones, ce qui l'est après reste vif. L'éditeur range donc les projecteurs en tête, et les
//! flèches et les bulles d'une notice restent nettes partout. Deux projecteurs qui se
//! recouvrent ne voilent pas deux fois : leurs zones s'unissent.
//!
//! Le voile ne lit rien de l'image : il assombrit chaque pixel d'une quantité qui ne dépend
//! que du document. Ce qu'un masque a détruit le reste.

use tiny_skia::{FillRule, Mask, Path, PathBuilder, Pixmap, Transform};

use crate::{Annotation, Couleur, Rect, Silhouette};

/// Le contour d'une zone de projecteur : le rectangle, ou l'ellipse qui s'y inscrit.
pub(crate) fn contour(zone: Rect, forme: Silhouette) -> Option<Path> {
    let r = tiny_skia::Rect::from_xywh(zone.x, zone.y, zone.largeur, zone.hauteur)?;
    match forme {
        Silhouette::Rectangle => Some(PathBuilder::from_rect(r)),
        Silhouette::Ellipse => PathBuilder::from_oval(r),
    }
}

/// Pose le voile des projecteurs d'un document, percé de leurs zones. `projecteurs` : toutes
/// les annotations du document — seules les projecteurs y comptent.
pub(crate) fn voiler(toile: &mut Pixmap, annotations: &[Annotation]) {
    let mut voile: Option<Couleur> = None;
    let (largeur, hauteur) = (toile.width(), toile.height());
    let Some(mut trous) = Mask::new(largeur, hauteur) else {
        return;
    };
    for annotation in annotations {
        if let Annotation::Projecteur {
            zone,
            forme,
            voile: couleur,
        } = annotation
        {
            voile.get_or_insert(*couleur);
            if let Some(chemin) = contour(*zone, *forme) {
                trous.fill_path(&chemin, FillRule::Winding, true, Transform::identity());
            }
        }
    }
    let Some(voile) = voile else {
        return;
    };
    trous.invert();
    let Some(tout) = tiny_skia::Rect::from_xywh(0.0, 0.0, largeur as f32, hauteur as f32) else {
        return;
    };
    let mut peinture = tiny_skia::Paint::default();
    peinture.set_color_rgba8(voile.r, voile.v, voile.b, voile.a);
    peinture.anti_alias = false;
    toile.fill_rect(tout, &peinture, Transform::identity(), Some(&trous));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, ImageRvba, encoder_png};

    fn png(largeur: u32, hauteur: u32) -> Vec<u8> {
        encoder_png(
            &ImageRvba::new(
                largeur,
                hauteur,
                [200, 200, 200, 255].repeat((largeur * hauteur) as usize),
            )
            .unwrap(),
        )
        .unwrap()
    }

    fn projecteur(x: f32, y: f32, forme: Silhouette) -> Annotation {
        Annotation::Projecteur {
            zone: Rect {
                x,
                y,
                largeur: 20.0,
                hauteur: 20.0,
            },
            forme,
            voile: Couleur {
                r: 0,
                v: 0,
                b: 0,
                a: 128,
            },
        }
    }

    fn rendre(annotations: Vec<Annotation>) -> ImageRvba {
        let png = png(100, 60);
        let (mut document, _) = Document::nouveau("o.png", &png).unwrap();
        document.annotations = annotations;
        crate::aplatir(&document, &png).unwrap().image
    }

    #[test]
    fn le_voile_assombrit_hors_de_la_zone_et_pas_dedans() {
        let image = rendre(vec![projecteur(10.0, 10.0, Silhouette::Rectangle)]);
        assert_eq!(image.pixel(20, 20), [200, 200, 200, 255], "dans la zone");
        let dehors = image.pixel(60, 40);
        assert!(dehors[0] < 120, "hors de la zone : {dehors:?}");
    }

    #[test]
    fn deux_projecteurs_percent_un_seul_voile() {
        let seul = rendre(vec![projecteur(10.0, 10.0, Silhouette::Ellipse)]);
        let deux = rendre(vec![
            projecteur(10.0, 10.0, Silhouette::Ellipse),
            projecteur(60.0, 20.0, Silhouette::Rectangle),
        ]);
        // Hors des deux zones, le voile est le même : il ne s'est pas posé deux fois.
        assert_eq!(seul.pixel(45, 50), deux.pixel(45, 50));
        // La seconde zone est percée.
        assert_eq!(deux.pixel(70, 30), [200, 200, 200, 255]);
        assert_ne!(seul.pixel(70, 30), [200, 200, 200, 255]);
    }

    #[test]
    fn ce_qui_vient_apres_le_premier_projecteur_reste_vif() {
        let rouge = Couleur::opaque(255, 0, 0);
        let rectangle = Annotation::Rectangle {
            zone: Rect {
                x: 70.0,
                y: 40.0,
                largeur: 10.0,
                hauteur: 10.0,
            },
            trace: None,
            fond: Some(rouge),
            rotation: 0.0,
            ombre: false,
        };
        let apres = rendre(vec![
            projecteur(10.0, 10.0, Silhouette::Rectangle),
            rectangle.clone(),
        ]);
        assert_eq!(apres.pixel(75, 45), [255, 0, 0, 255]);
        let avant = rendre(vec![
            rectangle,
            projecteur(10.0, 10.0, Silhouette::Rectangle),
        ]);
        assert_ne!(avant.pixel(75, 45), [255, 0, 0, 255]);
    }
}
