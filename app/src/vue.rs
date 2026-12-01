//! Ce que la toile de l'éditeur montre de l'image : à quelle échelle, et quelle part
//! (issue #56).
//!
//! Tant qu'aucun zoom n'est choisi, l'image est *ajustée* : entière dans la toile, jamais
//! plus grande qu'à 100 % — ce que la toile a toujours montré. Un zoom choisi — Ctrl et la
//! molette, le pincement, `Ctrl+=` et `Ctrl+-`, *100 %* — garde son échelle quand la fenêtre
//! change de taille ; la molette, ou Espace tenu et un glisser, déplacent alors l'image sous
//! la toile, sans jamais la décoller d'un bord.
//!
//! Rien ici ne lit la souris ni le clavier : la toile passe les gestes, la vue dit où poser
//! l'image. Le zoom se compte en pixels de l'écran par pixel de l'image — 1 vaut 100 %, ce
//! qu'affiche la barre d'état —, les positions à l'écran en points d'egui.

use eframe::egui::{Pos2, Rangef, Rect, Vec2};

/// Les paliers de `Ctrl+=` et `Ctrl+-`, en pixels de l'écran par pixel de l'image.
const PALIERS: [f32; 16] = [
    0.1,
    0.25,
    1.0 / 3.0,
    0.5,
    2.0 / 3.0,
    1.0,
    1.5,
    2.0,
    3.0,
    4.0,
    6.0,
    8.0,
    12.0,
    16.0,
    24.0,
    32.0,
];
/// Le zoom choisi le plus faible — une image ajustée plus petite descend en dessous —, et le
/// plus fort : un pixel de l'image sur 32 de l'écran, de quoi voir où s'arrête un masque.
const ZOOM_MIN: f32 = 0.1;
const ZOOM_MAX: f32 = 32.0;
/// Les points d'écran par pixel de l'image, au moins : une fenêtre écrasée ne réduit pas
/// l'image à rien.
const ECHELLE_PLANCHER: f32 = 1e-3;

/// Ce qu'on demande à la vue hors de la toile — le clavier, le menu de la barre d'état. La
/// toile l'applique : elle seule sait où est l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commande {
    /// Le palier au-dessus, `Ctrl+=`.
    Plus,
    /// Le palier au-dessous, `Ctrl+-`.
    Moins,
    /// L'image entière.
    Ajuster,
    /// Un pixel de l'image sur un pixel de l'écran.
    CentPourCent,
}

/// La toile et l'image, à une passe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometrie {
    /// Où l'image se montre : la toile, moins ses règles et sa marge.
    pub zone: Rect,
    /// L'image affichée, cadre compris, en pixels.
    pub taille: Vec2,
    /// Où l'image d'origine commence dans l'image affichée, en pixels : ce que le cadre
    /// ajoute à gauche et en haut.
    pub origine: Vec2,
    /// Les pixels de l'écran par point.
    pub ppp: f32,
}

impl Geometrie {
    /// Le zoom de l'image ajustée : entière dans la zone, jamais au-delà de 100 %.
    pub fn zoom_ajuste(&self) -> f32 {
        let entiere = (self.zone.width() / self.taille.x).min(self.zone.height() / self.taille.y);
        (entiere * self.ppp)
            .min(1.0)
            .max(ECHELLE_PLANCHER * self.ppp)
    }

    /// Un zoom choisi, ramené dans ses bornes.
    fn borner(&self, zoom: f32) -> f32 {
        let bas = ZOOM_MIN.min(self.zoom_ajuste());
        if zoom.is_finite() {
            zoom.clamp(bas, ZOOM_MAX)
        } else {
            bas
        }
    }
}

/// Où poser l'image à cette passe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Le coin haut gauche de l'image affichée, en points, sur un pixel de l'écran.
    pub coin: Pos2,
    /// Les points d'écran par pixel de l'image.
    pub s: f32,
}

impl Placement {
    /// Le coin haut gauche de l'image d'origine, celle dont parlent les annotations.
    pub fn origine(&self, g: &Geometrie) -> Pos2 {
        self.coin + g.origine * self.s
    }

    /// Le point de l'image d'origine, en pixels, sous `p`, un point de l'écran.
    pub fn vers_image(&self, g: &Geometrie, p: Pos2) -> Pos2 {
        let o = self.origine(g);
        Pos2::new((p.x - o.x) / self.s, (p.y - o.y) / self.s)
    }

    /// Le point de l'écran sur `p`, un point de l'image d'origine en pixels.
    pub fn vers_ecran(&self, g: &Geometrie, p: Pos2) -> Pos2 {
        self.origine(g) + p.to_vec2() * self.s
    }
}

/// Ce que la toile montre de l'image. Elle vit avec la capture ouverte : une autre capture
/// s'ouvre ajustée.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vue {
    /// Le zoom choisi ; `None` : l'image ajustée.
    zoom: Option<f32>,
    /// Le point de l'image au centre de la zone, en pixels depuis le coin de l'image
    /// d'origine : un cadre posé ou retiré ne déplace pas ce qu'on regarde.
    centre: Vec2,
}

impl Vue {
    /// Le zoom en vigueur.
    pub fn zoom(&self, g: &Geometrie) -> f32 {
        self.zoom.map_or_else(|| g.zoom_ajuste(), |z| g.borner(z))
    }

    /// Où poser l'image à cette passe. Le centre retenu revient dans ses bornes : une
    /// fenêtre agrandie ne laisse pas l'image décollée d'un bord.
    pub fn placer(&mut self, g: &Geometrie) -> Placement {
        let (coin, s) = self.caler(g);
        // Sur un pixel de l'écran : à 100 %, chaque pixel de l'image tombe sur un pixel.
        // L'arrondi ne vaut que pour l'affichage : la vue garde sa position exacte, sans
        // quoi chaque cran de molette y ajouterait le sien.
        let coin = Pos2::new(
            (coin.x * g.ppp).round() / g.ppp,
            (coin.y * g.ppp).round() / g.ppp,
        );
        Placement { coin, s }
    }

    /// Ramène le centre dans ses bornes, et rend le coin exact de l'image affichée, et les
    /// points par pixel.
    fn caler(&mut self, g: &Geometrie) -> (Pos2, f32) {
        let s = self.zoom(g) / g.ppp;
        let centre = match self.zoom {
            None => g.taille / 2.0,
            Some(_) => {
                let voulu = self.centre + g.origine;
                Vec2::new(
                    borner_le_centre(voulu.x, g.taille.x, s, g.zone.width()),
                    borner_le_centre(voulu.y, g.taille.y, s, g.zone.height()),
                )
            }
        };
        self.centre = centre - g.origine;
        (g.zone.center() - centre * s, s)
    }

    /// Multiplie le zoom par `facteur` — la molette, le pincement —, le point de l'image sous
    /// `autour` restant sous lui.
    pub fn zoomer(&mut self, facteur: f32, autour: Pos2, g: &Geometrie) {
        let zoom = self.zoom(g) * facteur;
        self.zoomer_a(zoom, autour, g);
    }

    /// Passe au zoom `zoom`, le point de l'image sous `autour` restant sous lui.
    fn zoomer_a(&mut self, zoom: f32, autour: Pos2, g: &Geometrie) {
        let (coin, s) = self.caler(g);
        let sous = (autour - coin) / s;
        let zoom = g.borner(zoom);
        let s = zoom / g.ppp;
        self.zoom = Some(zoom);
        self.centre = sous + (g.zone.center() - autour) / s - g.origine;
        self.caler(g);
    }

    /// Déplace l'image de `delta` points, dans le sens où le contenu bouge : celui de la
    /// molette d'egui, et celui de la main qui glisse. Une image ajustée ne bouge pas : elle
    /// est déjà toute visible.
    pub fn defiler(&mut self, delta: Vec2, g: &Geometrie) {
        if self.zoom.is_none() || !delta.is_finite() {
            return;
        }
        let s = self.zoom(g) / g.ppp;
        self.centre -= delta / s;
        self.caler(g);
    }

    /// Applique ce que le clavier ou la barre d'état demandent. Les paliers et 100 % zooment
    /// autour du centre de la zone.
    pub fn commander(&mut self, commande: Commande, g: &Geometrie) {
        let zoom = self.zoom(g);
        match commande {
            Commande::Ajuster => self.zoom = None,
            Commande::CentPourCent => self.zoomer_a(1.0, g.zone.center(), g),
            Commande::Plus => {
                let palier = PALIERS.into_iter().find(|&p| p > zoom * 1.001);
                self.zoomer_a(palier.unwrap_or(ZOOM_MAX), g.zone.center(), g);
            }
            Commande::Moins => {
                let palier = PALIERS.into_iter().rev().find(|&p| p < zoom * 0.999);
                self.zoomer_a(palier.unwrap_or(0.0), g.zone.center(), g);
            }
        }
    }
}

/// Le centre de la vue sur un axe, en pixels de l'image affichée : au milieu d'une image qui
/// tient dans `etendue` points ; sinon, assez loin de ses bords pour qu'elle couvre la zone.
fn borner_le_centre(centre: f32, taille: f32, s: f32, etendue: f32) -> f32 {
    let demi = etendue / 2.0 / s;
    if !centre.is_finite() || taille <= 2.0 * demi {
        taille / 2.0
    } else {
        centre.clamp(demi, taille - demi)
    }
}

/// Les lignes d'une grille de `ecart` points, de `debut` à `fin` sans les bords, qui
/// tombent dans `visible`. Chacune se compte depuis `debut` : en ajoutant l'écart de ligne en
/// ligne, l'erreur d'arrondi s'accumule, et à fort zoom les lignes s'écartent de plusieurs
/// points des pixels qu'elles bordent — et de là où l'aimant pose les annotations.
pub fn lignes_de_grille(
    debut: f32,
    fin: f32,
    ecart: f32,
    visible: Rangef,
) -> impl Iterator<Item = f32> {
    let premiere = ((visible.min - debut) / ecart).floor().max(1.0);
    let derniere = ((visible.max.min(fin) - debut) / ecart).ceil();
    let (premiere, derniere) = if premiere.is_finite() && derniere.is_finite() {
        (premiere as i64, derniere as i64)
    } else {
        (1, 0)
    };
    (premiere..=derniere)
        .map(move |k| debut + k as f32 * ecart)
        .filter(move |&x| x < fin - 0.5 && visible.contains(x))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    /// Une toile de 1 000 × 800 points à 1,25 pixel par point — Windows à 125 % —, et une
    /// image de 3 000 × 2 000 pixels, sans cadre.
    fn geometrie() -> Geometrie {
        Geometrie {
            zone: Rect::from_min_size(pos2(100.0, 50.0), vec2(1000.0, 800.0)),
            taille: vec2(3000.0, 2000.0),
            origine: Vec2::ZERO,
            ppp: 1.25,
        }
    }

    /// Le point de l'image d'origine sous `p`, d'après la position exacte de la vue, sans
    /// l'arrondi de l'affichage au pixel de l'écran.
    fn sous_exact(vue: &mut Vue, g: &Geometrie, p: Pos2) -> Pos2 {
        let (coin, s) = vue.caler(g);
        ((p - coin) / s - g.origine).to_pos2()
    }

    /// Sans zoom choisi, la toile montre l'image comme avant : entière, au centre, jamais
    /// plus grande qu'à 100 %.
    #[test]
    fn ajustee_l_image_est_entiere_et_jamais_agrandie() {
        let g = geometrie();
        let mut vue = Vue::default();
        let p = vue.placer(&g);
        let affichee = Rect::from_min_size(p.coin, g.taille * p.s);
        assert!(vue.zoom.is_none());
        assert!((p.s - 1000.0 / 3000.0).abs() < 1e-6, "{}", p.s);
        assert!(g.zone.expand(1.0).contains_rect(affichee), "{affichee:?}");
        assert!((affichee.center() - g.zone.center()).length() < 1.0);
        let petite = Geometrie {
            taille: vec2(200.0, 100.0),
            ..g
        };
        assert_eq!(Vue::default().placer(&petite).s * petite.ppp, 1.0);
    }

    /// La molette et le pincement zooment autour du pointeur : le point de l'image qu'il
    /// désigne reste sous lui — sinon le masque qu'on vient vérifier glisse hors de la vue.
    /// Les crans s'enchaînent sans dériver : l'arrondi de l'affichage au pixel de l'écran
    /// ne s'accumule pas d'un cran à l'autre. (Sur un axe où elle tient dans la zone,
    /// l'image reste au centre : l'essai part de 100 %, où elle déborde des deux côtés.)
    #[test]
    fn le_zoom_garde_sous_le_pointeur_le_point_qu_il_designe() {
        let g = geometrie();
        let mut vue = Vue::default();
        vue.commander(Commande::CentPourCent, &g);
        let pointeur = pos2(812.0, 333.0);
        let avant = sous_exact(&mut vue, &g, pointeur);
        // Une molette d'abord : trente petits crans, là où l'arrondi pèse le plus lourd en
        // pixels de l'image. Puis des pincements, dans un sens et dans l'autre.
        let mut crans = vec![1.08_f32; 30];
        crans.extend([1.7, 0.6, 2.5, 0.5]);
        for (n, facteur) in crans.into_iter().enumerate() {
            vue.zoomer(facteur, pointeur, &g);
            let exact = sous_exact(&mut vue, &g, pointeur);
            assert!(
                (exact - avant).length() < 1e-2,
                "cran {n}, ×{facteur} : {avant:?} devenu {exact:?}"
            );
            // Tel qu'on le voit : à moins d'un pixel de l'écran du pointeur.
            let vu = vue.placer(&g).vers_ecran(&g, avant);
            assert!(
                (vu - pointeur).length() <= 0.75 / g.ppp,
                "cran {n} : {vu:?}"
            );
        }
        assert!(vue.zoom.is_some());
    }

    /// Les paliers du clavier : de l'image ajustée, `Ctrl+=` passe au palier suivant, et
    /// `Ctrl+-` revient ; ni l'un ni l'autre ne passe les bornes.
    #[test]
    fn le_clavier_va_de_palier_en_palier() {
        let g = geometrie();
        let mut vue = Vue::default();
        assert!((vue.zoom(&g) - 1000.0 / 3000.0 * 1.25).abs() < 1e-6);
        vue.commander(Commande::Plus, &g);
        assert_eq!(vue.zoom(&g), 0.5);
        vue.commander(Commande::Plus, &g);
        assert_eq!(vue.zoom(&g), 2.0 / 3.0);
        vue.commander(Commande::CentPourCent, &g);
        assert_eq!(vue.zoom(&g), 1.0);
        vue.commander(Commande::Plus, &g);
        assert_eq!(vue.zoom(&g), 1.5);
        vue.commander(Commande::Moins, &g);
        vue.commander(Commande::Moins, &g);
        assert_eq!(vue.zoom(&g), 2.0 / 3.0);
        for _ in 0..40 {
            vue.commander(Commande::Plus, &g);
        }
        assert_eq!(vue.zoom(&g), ZOOM_MAX);
        for _ in 0..40 {
            vue.commander(Commande::Moins, &g);
        }
        assert_eq!(vue.zoom(&g), ZOOM_MIN);
        vue.commander(Commande::Ajuster, &g);
        assert!(vue.zoom.is_none());
    }

    /// Une image zoomée défile, mais ne se décolle jamais d'un bord de la zone ; une image
    /// qui tient dans la zone reste au centre.
    #[test]
    fn le_defilement_ne_decolle_jamais_l_image_d_un_bord() {
        let g = geometrie();
        let mut vue = Vue::default();
        vue.commander(Commande::CentPourCent, &g);
        let couvre = |vue: &mut Vue| {
            let p = vue.placer(&g);
            let affichee = Rect::from_min_size(p.coin, g.taille * p.s);
            affichee.expand(1.0).contains_rect(g.zone)
        };
        assert!(couvre(&mut vue));
        let depart = vue.placer(&g).coin;
        vue.defiler(vec2(-120.0, 45.0), &g);
        let arrivee = vue.placer(&g).coin;
        assert!(
            (arrivee - depart - vec2(-120.0, 45.0)).length() <= 1.0,
            "{depart:?} → {arrivee:?}"
        );
        for delta in [vec2(1e6, 0.0), vec2(0.0, -1e6), vec2(-1e6, 1e6)] {
            vue.defiler(delta, &g);
            assert!(couvre(&mut vue), "après {delta:?}");
        }
        // Un défilement qui bute sur un bord ne s'accumule pas : en sens inverse, l'image
        // repart aussitôt.
        vue.defiler(vec2(1e6, 0.0), &g);
        let au_bord = vue.placer(&g).coin;
        vue.defiler(vec2(-10.0, 0.0), &g);
        assert!((vue.placer(&g).coin.x - (au_bord.x - 10.0)).abs() <= 1.0);
        // Ajustée, l'image ne défile pas.
        let mut ajustee = Vue::default();
        let avant = ajustee.placer(&g);
        ajustee.defiler(vec2(300.0, 300.0), &g);
        assert_eq!(ajustee.placer(&g), avant);
        // Plus petite que la zone sur un axe, elle y reste au centre.
        let mut large = Vue::default();
        large.commander(Commande::Moins, &g);
        large.defiler(vec2(500.0, 500.0), &g);
        let p = large.placer(&g);
        let affichee = Rect::from_min_size(p.coin, g.taille * p.s);
        assert!((affichee.center() - g.zone.center()).length() < 1.0);
    }

    /// Ce qu'on regarde se retrouve d'un pixel de l'écran au pixel de l'image et retour, à
    /// toute échelle — c'est par là que passent les tracés, les poignées et l'aimant. Un cadre
    /// qui s'ajoute autour de l'image ne déplace pas ce qu'on regarde.
    #[test]
    fn l_ecran_et_l_image_se_correspondent_a_toute_echelle() {
        let g = geometrie();
        let mut vue = Vue::default();
        let point = pos2(1234.5, 987.25);
        for zoom in [0.2_f32, 1.0, 3.7, 16.0, 32.0] {
            vue.zoomer(zoom / vue.zoom(&g), g.zone.center(), &g);
            let p = vue.placer(&g);
            let retour = p.vers_image(&g, p.vers_ecran(&g, point));
            assert!((retour - point).length() < 1e-2, "à {zoom} : {retour:?}");
        }
        vue.commander(Commande::CentPourCent, &g);
        let regarde = sous_exact(&mut vue, &g, g.zone.center());
        let encadree = Geometrie {
            taille: g.taille + vec2(80.0, 80.0),
            origine: vec2(40.0, 40.0),
            ..g
        };
        let apres = sous_exact(&mut vue, &encadree, encadree.zone.center());
        assert!((apres - regarde).length() < 1e-2, "{regarde:?} → {apres:?}");
    }

    /// À 100 %, le coin de l'image tombe sur un pixel de l'écran : chaque pixel de l'image
    /// en occupe un, net.
    #[test]
    fn a_cent_pour_cent_l_image_tombe_sur_les_pixels_de_l_ecran() {
        let g = geometrie();
        let mut vue = Vue::default();
        vue.commander(Commande::CentPourCent, &g);
        vue.defiler(vec2(-33.3, 17.77), &g);
        let coin = vue.placer(&g).coin;
        for v in [coin.x * g.ppp, coin.y * g.ppp] {
            assert!((v - v.round()).abs() < 1e-3, "{coin:?}");
        }
    }

    /// Les lignes de la grille tombent là où l'image les met, à toute échelle : un zoom
    /// quelconque, choisi à la molette, et une image vue loin de son coin.
    #[test]
    fn la_grille_reste_sur_les_pixels_a_fort_zoom() {
        let mut graine = 7_u64;
        let mut hasard = |bas: f32, haut: f32| {
            graine = graine
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            bas + (haut - bas) * ((graine >> 40) as f32 / (1_u64 << 24) as f32)
        };
        let mut pire = 0.0_f64;
        for _ in 0..200 {
            let s = hasard(1.0, 26.0);
            let pas = [5.0_f32, 7.0, 10.0, 20.0, 25.0, 50.0][(hasard(0.0, 5.99)) as usize];
            let debut = -hasard(1_000.0, 150_000.0);
            let fin = debut + 8_000.0 * s;
            let ecart = pas * s;
            let visible = Rangef::new(debut, fin);
            for (k, x) in lignes_de_grille(debut, fin, ecart, visible).enumerate() {
                let exact = f64::from(debut) + (k as f64 + 1.0) * f64::from(pas) * f64::from(s);
                pire = pire.max((f64::from(x) - exact).abs());
            }
        }
        assert!(pire < 0.05, "une ligne s'écarte de {pire} points");
        // Seules les lignes visibles, et jamais sur les bords.
        let lignes: Vec<f32> =
            lignes_de_grille(0.0, 100.0, 10.0, Rangef::new(25.0, 55.0)).collect();
        assert_eq!(lignes, vec![30.0, 40.0, 50.0]);
        let toutes: Vec<f32> =
            lignes_de_grille(0.0, 30.0, 10.0, Rangef::new(-50.0, 500.0)).collect();
        assert_eq!(toutes, vec![10.0, 20.0]);
    }
}
