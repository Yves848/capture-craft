//! Le contour de la région qu'on enregistre : quatre bandes autour d'elle, jamais dessus.
//!
//! Il n'entre pas dans le fichier parce qu'il est dehors, d'un point au moins, sur les trois
//! systèmes : aucun n'a besoin de l'exclure. Il ne prend ni la souris ni le clavier. Ce ne sont pas
//! des fenêtres d'egui : Hyprland ne fait pas de fenêtre de moins de vingt points, et la
//! transparence d'une fenêtre d'egui n'est pas sûre partout.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod systeme;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod systeme;
#[cfg(windows)]
#[path = "windows.rs"]
mod systeme;

pub use systeme::Contour;

/// Le rouge de ce qui enregistre : le contour, et le point du panneau.
pub const ROUGE: [u8; 3] = [0xff, 0x45, 0x3a];

/// L'air entre la région et le contour, et l'épaisseur de celui-ci, en points.
const AIR: f64 = 1.0;
const EPAISSEUR: f64 = 2.0;

/// Les bandes qui entourent `zone` sur `ecran` — x, y, largeur, hauteur, dans le repère du
/// système, où un point vaut `unite` —, sur des coordonnées entières. Ce qui sort de l'écran n'y
/// est pas : une zone qui en touche le bord n'a pas de contour de ce côté-là.
fn bandes(zone: [f64; 4], ecran: [f64; 4], unite: f64) -> Vec<[f64; 4]> {
    let (air, trait_) = ((AIR * unite).ceil(), (EPAISSEUR * unite).round().max(1.0));
    let [x, y, l, h] = zone;
    let (x0, y0) = (x.floor() - air, y.floor() - air);
    let (x1, y1) = ((x + l).ceil() + air, (y + h).ceil() + air);
    let bords = [
        [x0 - trait_, y0 - trait_, x1 + trait_, y0],
        [x0 - trait_, y1, x1 + trait_, y1 + trait_],
        [x0 - trait_, y0, x0, y1],
        [x1, y0, x1 + trait_, y1],
    ];
    let [ex, ey, el, eh] = ecran;
    bords
        .into_iter()
        .map(|[a, b, c, d]| [a.max(ex), b.max(ey), c.min(ex + el), d.min(ey + eh)])
        .filter(|[a, b, c, d]| c > a && d > b)
        .map(|[a, b, c, d]| [a, b, c - a, d - b])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_contour_entoure_la_region_sans_la_toucher() {
        for (zone, unite) in [
            ([100.0, 50.0, 400.0, 300.0], 1.0),
            ([100.4, 50.8, 401.3, 299.9], 1.0),
            ([100.0, 50.0, 400.0, 300.0], 1.5),
        ] {
            let b = bandes(zone, [0.0, 0.0, 1920.0, 1080.0], unite);
            assert_eq!(b.len(), 4);
            let [x, y, l, h] = zone;
            for [a, b, c, d] in b {
                assert!([a, b, c, d].iter().all(|v| v.fract() == 0.0));
                let dehors =
                    a + c <= x - 1.0 || a >= x + l + 1.0 || b + d <= y - 1.0 || b >= y + h + 1.0;
                assert!(dehors, "{:?} touche {zone:?}", [a, b, c, d]);
            }
        }
    }

    #[test]
    fn au_bord_de_l_ecran_le_contour_s_arrete() {
        let ecran = [1920.0, 0.0, 1000.0, 800.0];
        assert!(bandes(ecran, ecran, 1.0).is_empty());
        let coin = bandes([1920.0, 0.0, 300.0, 200.0], ecran, 1.0);
        assert_eq!(
            coin,
            [[1920.0, 201.0, 303.0, 2.0], [2221.0, 0.0, 2.0, 201.0]]
        );
    }
}
