//! D'une prise à l'autre, combien de pixels de la nouvelle pour un de l'ancienne. La densité le
//! dit quand les deux images la portent. À 1×, une capture n'en dit pas (ADR 0028) : les tailles
//! confirment alors ce que l'autre laisse supposer, à quelques pixels près, parce qu'une zone se
//! retrace à la main.
use crate::{Densite, ImageRvba};

/// Les pixels par pouce d'un écran à 1× : 96 sous Windows et Linux, 72 sous macOS.
const BASES: [f64; 2] = [96., 72.];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echelle {
    pub k: f32,
    /// Les tailles et les densités disent la même chose. Sinon, l'auteur vérifie.
    pub sure: bool,
    /// À cette échelle, les deux images ont la même taille, à quelques pixels près.
    pub meme_cadrage: bool,
}

/// Ce qu'on sait d'une prise : sa taille, et sa densité si elle la dit.
#[derive(Clone, Copy, Debug)]
pub struct Mesuree {
    pub taille: [u32; 2],
    pub densite: Option<Densite>,
}

impl From<&ImageRvba> for Mesuree {
    fn from(i: &ImageRvba) -> Self {
        Self {
            taille: [i.largeur(), i.hauteur()],
            densite: i.densite(),
        }
    }
}

/// Les deux côtés correspondent, à ce qu'un tracé à la main laisse d'écart : une dizaine de
/// points, moins sur une petite image, où deux échelles voisines se confondraient.
fn meme_cadrage([l, h]: [u32; 2], [lb, hb]: [u32; 2], k: f64) -> bool {
    [(l, lb), (h, hb)].into_iter().all(|(avant, apres)| {
        let attendu = f64::from(avant) * k;
        (f64::from(apres) - attendu).abs() <= (10. * k.max(1.)).min(attendu * 0.04).max(1.)
    })
}

/// L'écart entre une échelle et le rapport des tailles, sans préférer un sens.
fn eloignement([l, h]: [u32; 2], [lb, hb]: [u32; 2], k: f64) -> f64 {
    [(l, lb), (h, hb)]
        .into_iter()
        .map(|(a, b)| (f64::from(b) / f64::from(a.max(1)) / k).ln().abs())
        .sum()
}

/// À cette échelle, les deux prises montrent la même zone, à quelques pixels près.
pub fn se_recouvrent(avant: Mesuree, apres: Mesuree, k: f32) -> bool {
    meme_cadrage(avant.taille, apres.taille, f64::from(k))
}

pub fn echelle(avant: Mesuree, apres: Mesuree) -> Echelle {
    let cadre = |k| meme_cadrage(avant.taille, apres.taille, k);
    let ppp = |m: Mesuree| m.densite.map(Densite::ppp);
    let candidats = match (ppp(avant), ppp(apres)) {
        (Some(a), Some(b)) => {
            // Deux densités connues font foi, même si le cadrage a changé. Une taille identique
            // au pixel près les contredit : 144 ppp vaut 2× sur un Mac et 1,5× sur un PC.
            let k = arrondie(b / a);
            return Echelle {
                k: k as f32,
                sure: cadre(k) || ![1., k * 0.75, k / 0.75].into_iter().any(cadre),
                meme_cadrage: cadre(k),
            };
        }
        (None, Some(b)) => vec![1., b / BASES[0], b / BASES[1]],
        (Some(a), None) => vec![1., BASES[0] / a, BASES[1] / a],
        // Aucune densité : seul le double, ou la moitié, se reconnaît sans se tromper.
        (None, None) => vec![1., 2., 0.5],
    };
    let dite = avant.densite.or(apres.densite).is_some();
    let k = candidats
        .into_iter()
        .map(arrondie)
        .min_by(|a, b| {
            let e = |k: f64| eloignement(avant.taille, apres.taille, k);
            e(*a).total_cmp(&e(*b))
        })
        .unwrap_or(1.);
    let exacte = (0..2).all(|i| f64::from(avant.taille[i]) * k == f64::from(apres.taille[i]));
    // Sans densité ni taille qui s'en approche, rien ne justifie de changer l'échelle.
    let k = if dite || cadre(k) { k } else { 1. };
    Echelle {
        k: k as f32,
        sure: exacte || cadre(k) && (dite || k == 1.),
        meme_cadrage: cadre(k),
    }
}

/// La densité d'un PNG s'écrit en pixels par mètre, arrondie : 192 sur 96 y donne 1,9997.
fn arrondie(k: f64) -> f64 {
    (k * 1000.).round() / 1000.
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prise(l: u32, h: u32, ppp: Option<f64>) -> Mesuree {
        Mesuree {
            taille: [l, h],
            densite: ppp.and_then(Densite::depuis_ppp),
        }
    }
    fn mesurer(a: (u32, u32, Option<f64>), b: (u32, u32, Option<f64>)) -> (f32, bool, bool) {
        let e = echelle(prise(a.0, a.1, a.2), prise(b.0, b.1, b.2));
        (e.k, e.sure, e.meme_cadrage)
    }

    /// 103.6, 104.6 : de 1× à 2×, la zone retracée à la main n'est jamais exactement double.
    #[test]
    fn une_zone_retracee_a_quelques_pixels_pres_garde_le_rapport_des_densites() {
        // Les tailles relevées à l'essai, dans les deux sens.
        for (l, h) in [
            (1380, 822),
            (1380, 819),
            (1376, 826),
            (1388, 816),
            (1381, 820),
        ] {
            let (une, deux) = ((690, 410, None), (l, h, Some(192.)));
            assert_eq!(mesurer(une, deux), (2., true, true), "{l} × {h}");
            assert_eq!(mesurer(deux, une), (0.5, true, true), "{l} × {h}");
        }
        // Sur un Mac, la base est 72.
        let mac = mesurer((690, 410, None), (1378, 822, Some(144.)));
        assert_eq!(mac, (2., true, true));
        // Les échelles intermédiaires de Windows et d'Hyprland.
        let demie = mesurer((690, 410, None), (1036, 613, Some(144.)));
        assert_eq!(demie, (1.5, true, true));
        let quart = mesurer((690, 410, Some(96.)), (864, 512, Some(120.)));
        assert_eq!(quart, (1.25, true, true));
    }

    #[test]
    fn deux_densites_connues_font_foi_meme_recadrees() {
        let a = (690, 410, Some(96.));
        assert_eq!(mesurer(a, (900, 700, Some(192.))), (2., true, false));
        // Même taille au pixel près, densités de deux systèmes : à vérifier.
        let mac_puis_pc = mesurer((1380, 820, Some(144.)), (1380, 820, Some(192.)));
        assert!(!mac_puis_pc.1, "{mac_puis_pc:?}");
    }

    #[test]
    fn sans_densite_seul_un_rapport_evident_change_l_echelle() {
        let a = (690, 410, None);
        assert_eq!(mesurer(a, (690, 410, None)), (1., true, true));
        assert_eq!(mesurer(a, (688, 412, None)), (1., true, true));
        // Exactement double : c'était déjà reconnu. À peu près : proposé, à vérifier.
        assert_eq!(mesurer(a, (1380, 820, None)), (2., true, true));
        assert_eq!(mesurer(a, (1384, 818, None)), (2., false, true));
        // Une fenêtre élargie d'un seul côté, ou agrandie de moitié : une autre taille de
        // fenêtre, pas une autre densité.
        assert_eq!(mesurer(a, (1380, 410, None)), (1., false, false));
        assert_eq!(mesurer(a, (1035, 615, None)), (1., false, false));
        // Collée sans sa densité, l'ancienne était déjà à 2×.
        let collee = mesurer((1380, 820, None), (1382, 818, Some(192.)));
        assert_eq!(collee, (1., true, true));
        // Recadrée de beaucoup : l'échelle la plus proche, à vérifier.
        assert_eq!(mesurer(a, (1100, 700, Some(192.))), (2., false, false));
    }
}
