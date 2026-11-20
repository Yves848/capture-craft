//! Le masque : ce qui couvre une zone de l'image (spécification, § 5.3 ;
//! docs/format-document.md).
//!
//! **L'aplat et la mosaïque n'ont pas accès à l'image qu'ils couvrent.** Ils reçoivent une
//! toile où écrire et n'en lisent jamais un octet — ni pour faire une moyenne, ni pour
//! choisir une teinte. Ce qu'ils écrivent ne dépend que du document : la zone, la couleur, le
//! grain, la graine. Une mosaïque « classique » fait la moyenne des pixels de chaque pavé :
//! elle garde une trace de ce qu'elle couvre, et du texte pixellisé de cette façon se
//! retrouve en essayant des candidats jusqu'à obtenir les mêmes pavés. Celle-ci a l'allure
//! d'une mosaïque et rien de son contenu.
//!
//! **La pixelisation, elle, est cette mosaïque classique** (issue #20, ADR 0022) : chaque
//! pavé prend la couleur moyenne de ce qu'il couvre sur la toile. Elle ne détruit pas
//! l'information, et elle ne doit pas affaiblir les masques qui la détruisent : les pixels
//! qu'un aplat ou une mosaïque posé *après* elle recouvrira n'entrent dans aucune de ses
//! moyennes — ceux d'un masque posé avant elle sont déjà, sur la toile, ceux du masque.
//!
//! La zone se trame en pixels entiers (ADR 0023) : un pixel est couvert quand son centre est
//! dans la zone ou sur son bord, en entier ou pas du tout. Le calcul se fait en nombres
//! entiers — aucun arrondi de virgule flottante ne décide d'un pixel au bord, sur aucune
//! machine.

use crate::alea::{PAS, melanger};
use crate::{Couleur, GenreMasque, PointPx, RectPx, ZoneMasque};

/// L'écart maximal d'un pavé à la couleur de la mosaïque, sur chaque composante.
const ECART: i32 = 40;

/// La couleur du pavé `(colonne, rangee)` d'une mosaïque. Les pavés se comptent depuis le
/// coin de la zone, pas depuis celui de l'image : déplacer un masque déplace son motif.
pub(crate) fn pave(couleur: Couleur, graine: u32, colonne: u32, rangee: u32) -> [u8; 4] {
    let tirage = melanger(
        melanger(u64::from(graine).wrapping_add(PAS))
            ^ (u64::from(rangee) << 32 | u64::from(colonne)),
    );
    let ecart = (tirage % (2 * ECART as u64 + 1)) as i32 - ECART;
    let teinte = |c: u8| (i32::from(c) + ecart).clamp(0, 255) as u8;
    [teinte(couleur.r), teinte(couleur.v), teinte(couleur.b), 255]
}

/// Pose un masque sur une toile de `largeur` × `hauteur` pixels, 4 octets par pixel,
/// prémultipliés.
///
/// Un aplat ou une mosaïque n'**écrit** que des pixels opaques : prémultipliés ou non, ils
/// ont les mêmes octets. Une pixelisation lit la toile sous sa zone, sauf les pixels que
/// couvre l'une des zones `detruites_ensuite` — celles des aplats et des mosaïques posés
/// après elle.
pub(crate) fn poser(
    toile: &mut [u8],
    largeur: u32,
    hauteur: u32,
    zone: &ZoneMasque,
    motif: GenreMasque,
    detruites_ensuite: &[&ZoneMasque],
) {
    let coin = zone.coin();
    match motif {
        GenreMasque::Aplat { couleur } => {
            let pixel = [couleur.r, couleur.v, couleur.b, 255];
            segments(zone, largeur, hauteur, |y, x0, x1| {
                for x in x0..x1 {
                    ecrire(toile, largeur, x, y, pixel);
                }
            });
        }
        GenreMasque::Mosaique {
            couleur,
            grain,
            graine,
        } => segments(zone, largeur, hauteur, |y, x0, x1| {
            for x in x0..x1 {
                let pixel = pave(couleur, graine, (x - coin.x) / grain, (y - coin.y) / grain);
                ecrire(toile, largeur, x, y, pixel);
            }
        }),
        GenreMasque::Pixelisation { grain } => pixeliser(
            toile,
            largeur,
            hauteur,
            zone,
            coin,
            grain,
            detruites_ensuite,
        ),
    }
}

fn ecrire(toile: &mut [u8], largeur: u32, x: u32, y: u32, pixel: [u8; 4]) {
    let i = (y as usize * largeur as usize + x as usize) * 4;
    toile[i..i + 4].copy_from_slice(&pixel);
}

/// Chaque pavé prend la moyenne, composante par composante, des pixels prémultipliés qu'il
/// couvre et que rien ne détruira : la moyenne de couleurs prémultipliées en est une. Un
/// pavé dont tous les pixels seront recouverts par un masque posé ensuite n'est pas écrit.
fn pixeliser(
    toile: &mut [u8],
    largeur: u32,
    hauteur: u32,
    zone: &ZoneMasque,
    coin: PointPx,
    grain: u32,
    detruites_ensuite: &[&ZoneMasque],
) {
    let mut rangees = Vec::new();
    segments(zone, largeur, hauteur, |y, x0, x1| {
        rangees.push((y, x0, x1))
    });
    let (Some(&(y_min, ..)), Some(&(y_max, ..))) = (rangees.first(), rangees.last()) else {
        return;
    };
    let x_min = rangees.iter().map(|r| r.1).min().unwrap_or(0);
    let x_max = rangees.iter().map(|r| r.2).max().unwrap_or(0);
    // Les pixels de l'englobant que détruira un masque posé ensuite.
    let (l, h) = ((x_max - x_min) as usize, (y_max - y_min + 1) as usize);
    let mut detruit = vec![
        false;
        if detruites_ensuite.is_empty() {
            0
        } else {
            l * h
        }
    ];
    for autre in detruites_ensuite {
        segments(autre, largeur, hauteur, |y, x0, x1| {
            if y < y_min || y > y_max {
                return;
            }
            let (x0, x1) = (x0.max(x_min), x1.min(x_max));
            for x in x0..x1 {
                detruit[(y - y_min) as usize * l + (x - x_min) as usize] = true;
            }
        });
    }
    // Les pavés, comptés depuis le coin de la zone. Chaque segment se parcourt par tronçons
    // qui tiennent dans un seul pavé.
    let (c0, c1) = ((x_min - coin.x) / grain, (x_max - 1 - coin.x) / grain);
    let (r0, r1) = ((y_min - coin.y) / grain, (y_max - coin.y) / grain);
    let colonnes = (c1 - c0 + 1) as usize;
    let mut sommes = vec![[0u64; 5]; colonnes * (r1 - r0 + 1) as usize];
    let troncons = |y: u32, x0: u32, x1: u32| {
        let rangee = ((y - coin.y) / grain - r0) as usize * colonnes;
        let mut x = x0;
        std::iter::from_fn(move || {
            (x < x1).then(|| {
                let colonne = (x - coin.x) / grain;
                let fin = (coin.x + (colonne + 1) * grain).min(x1);
                let troncon = (rangee + (colonne - c0) as usize, x, fin);
                x = fin;
                troncon
            })
        })
    };
    let ligne = largeur as usize * 4;
    for &(y, x0, x1) in &rangees {
        let debut = y as usize * ligne;
        let detruits = (!detruit.is_empty()).then(|| {
            let i = (y - y_min) as usize * l;
            &detruit[i..i + l]
        });
        for (pave, a, b) in troncons(y, x0, x1) {
            let somme = &mut sommes[pave];
            for x in a..b {
                if detruits.is_some_and(|d| d[(x - x_min) as usize]) {
                    continue;
                }
                let i = debut + x as usize * 4;
                somme[0] += u64::from(toile[i]);
                somme[1] += u64::from(toile[i + 1]);
                somme[2] += u64::from(toile[i + 2]);
                somme[3] += u64::from(toile[i + 3]);
                somme[4] += 1;
            }
        }
    }
    let moyennes: Vec<Option<[u8; 4]>> = sommes
        .iter()
        .map(|&[r, v, b, a, n]| {
            let moyenne = |s: u64| ((s + n / 2) / n) as u8;
            (n > 0).then(|| [moyenne(r), moyenne(v), moyenne(b), moyenne(a)])
        })
        .collect();
    for &(y, x0, x1) in &rangees {
        let debut = y as usize * ligne;
        for (pave, a, b) in troncons(y, x0, x1) {
            if let Some(pixel) = moyennes[pave] {
                for octets in
                    toile[debut + a as usize * 4..debut + b as usize * 4].chunks_exact_mut(4)
                {
                    octets.copy_from_slice(&pixel);
                }
            }
        }
    }
}

/// Appelle `f(y, x0, x1)` pour chaque suite de pixels `x0..x1` de la rangée `y` que couvre
/// la zone, dans une image de `largeur` × `hauteur` : rangée par rangée, de haut en bas, et
/// de gauche à droite dans une rangée, sans qu'aucun pixel ne revienne deux fois.
pub(crate) fn segments(
    zone: &ZoneMasque,
    largeur: u32,
    hauteur: u32,
    mut f: impl FnMut(u32, u32, u32),
) {
    match zone {
        ZoneMasque::Rectangle(r) => {
            if let Some((x0, y0, x1, y1)) = r.dans(largeur, hauteur) {
                for y in y0..y1 {
                    f(y, x0, x1);
                }
            }
        }
        ZoneMasque::Ellipse(r) => ellipse(*r, largeur, hauteur, f),
        ZoneMasque::Contour(sommets) => contour(sommets, largeur, hauteur, f),
    }
}

/// La partie entière inférieure de `a / b`, `b` positif.
fn plancher(a: i128, b: i128) -> i128 {
    a.div_euclid(b)
}

/// La partie entière supérieure de `a / b`, `b` positif.
fn plafond(a: i128, b: i128) -> i128 {
    -(-a).div_euclid(b)
}

/// Les pixels `x` dont le centre, en coordonnées doublées `2x + 1`, est entre `gauche` et
/// `droite` compris, bornés à `0..largeur`.
fn pixels_entre(gauche: (i128, i128), droite: (i128, i128), largeur: u32) -> Option<(u32, u32)> {
    // 2x + 1 ≥ n / d  ⇔  x ≥ (n − d) / 2d ; 2x + 1 ≤ n / d  ⇔  x ≤ (n − d) / 2d.
    let (n, d) = gauche;
    let premier = plafond(n - d, 2 * d).max(0);
    let (n, d) = droite;
    let dernier = plancher(n - d, 2 * d).min(i128::from(largeur) - 1);
    (premier <= dernier).then(|| (premier as u32, dernier as u32 + 1))
}

/// L'ellipse inscrite dans `r` : le pixel `(x, y)` est couvert quand, en coordonnées
/// doublées — centre du pixel `(2x + 1, 2y + 1)`, centre de l'ellipse `(2r.x + l, 2r.y + h)`,
/// demi-axes `l` et `h` —, `dx²·h² + dy²·l² ≤ l²·h²`.
fn ellipse(r: RectPx, largeur: u32, hauteur: u32, mut f: impl FnMut(u32, u32, u32)) {
    let Some((_, y0, _, y1)) = r.dans(largeur, hauteur) else {
        return;
    };
    let (l, h) = (u128::from(r.largeur), u128::from(r.hauteur));
    let cx = 2 * i128::from(r.x) + i128::from(r.largeur);
    let cy = 2 * i128::from(r.y) + i128::from(r.hauteur);
    for y in y0..y1 {
        let dy = (2 * i128::from(y) + 1 - cy).unsigned_abs();
        if dy > h {
            continue;
        }
        // dx² ≤ l²·(h² − dy²) / h² : le plus grand dx entier, exactement.
        let reste = l * l * (h * h - dy * dy) / (h * h);
        let dx = reste.isqrt() as i128;
        let gauche = (cx - dx, 1);
        let droite = (cx + dx, 1);
        if let Some((x0, x1)) = pixels_entre(gauche, droite, largeur) {
            f(y, x0, x1);
        }
    }
}

/// Un côté du contour, en coordonnées doublées, du sommet `de` au sommet `vers`.
struct Cote {
    de: (i128, i128),
    vers: (i128, i128),
    /// Les rangées de pixels dont il traverse la ligne des centres.
    premiere: u32,
    derniere: u32,
    /// +1 s'il descend, −1 s'il monte : le sens du tour.
    sens: i32,
}

/// Le polygone de `sommets`, fermé, rempli selon la règle de l'enroulement non nul : un
/// pixel est couvert si le contour tourne autour de son centre, ou passe dessus. Un lasso
/// qui se croise couvre ainsi tout ce qu'il entoure, sans trou là où il repasse.
fn contour(sommets: &[PointPx], largeur: u32, hauteur: u32, mut f: impl FnMut(u32, u32, u32)) {
    if sommets.len() < 3 {
        return;
    }
    let double = |p: &PointPx| (2 * i128::from(p.x), 2 * i128::from(p.y));
    let mut cotes: Vec<Cote> = sommets
        .iter()
        .zip(sommets.iter().cycle().skip(1))
        .filter(|(a, b)| a.y != b.y)
        .map(|(a, b)| Cote {
            de: double(a),
            vers: double(b),
            // Une ligne de centres 2y + 1 est entre 2·min et 2·max des ordonnées pour les
            // rangées min ..= max − 1.
            premiere: a.y.min(b.y),
            derniere: a.y.max(b.y) - 1,
            sens: if a.y < b.y { 1 } else { -1 },
        })
        .collect();
    cotes.sort_by_key(|c| c.premiere);
    let Some(y_min) = cotes.first().map(|c| c.premiere) else {
        return;
    };
    let y_max = cotes.iter().map(|c| c.derniere).max().unwrap_or(0);
    let mut actifs: Vec<&Cote> = Vec::new();
    let mut suivant = 0;
    let mut croisements: Vec<(i128, i128, i32)> = Vec::new();
    let mut pixels: Vec<(u32, u32)> = Vec::new();
    for y in y_min..=y_max.min(hauteur.saturating_sub(1)) {
        while suivant < cotes.len() && cotes[suivant].premiere <= y {
            actifs.push(&cotes[suivant]);
            suivant += 1;
        }
        actifs.retain(|c| c.derniere >= y);
        if y >= hauteur {
            break;
        }
        // L'abscisse où chaque côté croise la ligne des centres, en fraction n / d, d > 0.
        let ligne = 2 * i128::from(y) + 1;
        croisements.clear();
        for c in &actifs {
            let ((ax, ay), (bx, by)) = (c.de, c.vers);
            let (mut n, mut d) = (ax * (by - ay) + (ligne - ay) * (bx - ax), by - ay);
            if d < 0 {
                (n, d) = (-n, -d);
            }
            croisements.push((n, d, c.sens));
        }
        croisements.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
        // Les intervalles où l'enroulement n'est pas nul, bornes comprises.
        pixels.clear();
        let mut enroulement = 0;
        let mut debut = (0, 1);
        for &(n, d, sens) in &croisements {
            let avant = enroulement;
            enroulement += sens;
            if avant == 0 && enroulement != 0 {
                debut = (n, d);
            } else if avant != 0
                && enroulement == 0
                && let Some(s) = pixels_entre(debut, (n, d), largeur)
            {
                // Deux intervalles qui se touchent en un point peuvent prendre le même pixel.
                match pixels.last_mut() {
                    Some(dernier) if s.0 <= dernier.1 => dernier.1 = dernier.1.max(s.1),
                    _ => pixels.push(s),
                }
            }
        }
        for &(x0, x1) in &pixels {
            f(y, x0, x1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alea::melanger;

    /// Le pixel `(x, y)` est-il couvert ? Calculé pixel par pixel, sans balayage : ce que le
    /// balayage doit retrouver.
    fn couvert(zone: &ZoneMasque, x: u32, y: u32) -> bool {
        let (px, py) = (2 * i128::from(x) + 1, 2 * i128::from(y) + 1);
        match zone {
            ZoneMasque::Rectangle(r) => {
                x >= r.x
                    && y >= r.y
                    && u64::from(x) < u64::from(r.x) + u64::from(r.largeur)
                    && u64::from(y) < u64::from(r.y) + u64::from(r.hauteur)
            }
            ZoneMasque::Ellipse(r) => {
                let (l, h) = (i128::from(r.largeur), i128::from(r.hauteur));
                let dx = px - (2 * i128::from(r.x) + l);
                let dy = py - (2 * i128::from(r.y) + h);
                dx * dx * h * h + dy * dy * l * l <= l * l * h * h
            }
            ZoneMasque::Contour(sommets) => {
                let mut enroulement = 0;
                for (a, b) in sommets.iter().zip(sommets.iter().cycle().skip(1)) {
                    let (ax, ay) = (2 * i128::from(a.x), 2 * i128::from(a.y));
                    let (bx, by) = (2 * i128::from(b.x), 2 * i128::from(b.y));
                    // Sur le côté : aligné, et entre ses deux bouts.
                    let produit = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
                    if produit == 0
                        && px >= ax.min(bx)
                        && px <= ax.max(bx)
                        && py >= ay.min(by)
                        && py <= ay.max(by)
                    {
                        return true;
                    }
                    if ay <= py && by > py && produit > 0 {
                        enroulement += 1;
                    } else if ay > py && by <= py && produit < 0 {
                        enroulement -= 1;
                    }
                }
                enroulement != 0
            }
        }
    }

    fn tramee(zone: &ZoneMasque, largeur: u32, hauteur: u32) -> Vec<bool> {
        let mut pixels = vec![false; (largeur * hauteur) as usize];
        let mut precedent = None;
        segments(zone, largeur, hauteur, |y, x0, x1| {
            assert!(x0 < x1 && x1 <= largeur && y < hauteur, "({y}, {x0}, {x1})");
            assert!(
                precedent.is_none_or(|(py, px1)| y > py || (y == py && x0 > px1)),
                "segments dans le désordre ou qui se touchent : {precedent:?} puis ({y}, {x0})"
            );
            precedent = Some((y, x1));
            for x in x0..x1 {
                pixels[(y * largeur + x) as usize] = true;
            }
        });
        pixels
    }

    fn comparer(zone: &ZoneMasque, largeur: u32, hauteur: u32) {
        let pixels = tramee(zone, largeur, hauteur);
        for y in 0..hauteur {
            for x in 0..largeur {
                assert_eq!(
                    pixels[(y * largeur + x) as usize],
                    couvert(zone, x, y),
                    "pixel ({x}, {y}) de {zone:?}"
                );
            }
        }
    }

    fn rect(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    fn contour_de(points: &[[u32; 2]]) -> ZoneMasque {
        ZoneMasque::Contour(points.iter().map(|&p| PointPx::from(p)).collect())
    }

    /// Un tirage de 0 à `n − 1`, tiré de `graine` et de `i`.
    fn tirer(graine: u64, i: u64, n: u32) -> u32 {
        (melanger(graine.wrapping_mul(PAS) ^ i.wrapping_mul(0x2545_F491_4F6C_DD1D)) % u64::from(n))
            as u32
    }

    /// Le balayage rangée par rangée couvre exactement les pixels dont le centre est dans la
    /// zone ou sur son bord, pour des centaines de zones tirées au hasard : contours croisés,
    /// côtés en diagonale qui passent par des centres, zones qui débordent de l'image.
    #[test]
    fn le_balayage_couvre_les_pixels_dont_le_centre_est_dans_la_zone() {
        for graine in 0..300u64 {
            let (largeur, hauteur) = (1 + tirer(graine, 0, 24), 1 + tirer(graine, 1, 20));
            let ellipse = ZoneMasque::Ellipse(rect(
                tirer(graine, 2, 30),
                tirer(graine, 3, 25),
                1 + tirer(graine, 4, 30),
                1 + tirer(graine, 5, 25),
            ));
            comparer(&ellipse, largeur, hauteur);
            let n = 3 + tirer(graine, 6, 9);
            let points: Vec<[u32; 2]> = (0..n)
                .map(|i| {
                    [
                        tirer(graine, 10 + 2 * u64::from(i), 32),
                        tirer(graine, 11 + 2 * u64::from(i), 28),
                    ]
                })
                .collect();
            comparer(&contour_de(&points), largeur, hauteur);
            comparer(
                &ZoneMasque::Rectangle(rect(
                    tirer(graine, 40, 30),
                    tirer(graine, 41, 25),
                    tirer(graine, 42, 12),
                    tirer(graine, 43, 12),
                )),
                largeur,
                hauteur,
            );
        }
    }

    #[test]
    fn un_contour_croise_couvre_ses_deux_boucles_et_ce_qu_il_entoure_deux_fois() {
        // Un huit : la boucle de gauche tourne dans un sens, celle de droite dans l'autre.
        let huit = contour_de(&[[0, 0], [10, 10], [10, 0], [0, 10]]);
        let pixels = tramee(&huit, 10, 10);
        assert!(pixels[(5 * 10 + 1) as usize], "boucle de gauche");
        assert!(pixels[(5 * 10 + 8) as usize], "boucle de droite");
        // Un carré parcouru deux fois : tout ce qu'il entoure, sans trou.
        let deux_fois = contour_de(&[
            [1, 1],
            [9, 1],
            [9, 9],
            [1, 9],
            [1, 1],
            [9, 1],
            [9, 9],
            [1, 9],
        ]);
        let pixels = tramee(&deux_fois, 10, 10);
        assert_eq!(pixels.iter().filter(|p| **p).count(), 64);
    }

    #[test]
    fn un_rectangle_en_contour_couvre_les_memes_pixels_qu_un_rectangle() {
        let zone = rect(3, 2, 7, 5);
        let comme_contour = contour_de(&[[3, 2], [10, 2], [10, 7], [3, 7]]);
        assert_eq!(
            tramee(&ZoneMasque::Rectangle(zone), 16, 12),
            tramee(&comme_contour, 16, 12)
        );
    }

    #[test]
    fn une_ellipse_couvre_son_centre_et_laisse_les_coins() {
        let pixels = tramee(&ZoneMasque::Ellipse(rect(0, 0, 20, 10)), 20, 10);
        assert!(pixels[(5 * 20 + 10) as usize]);
        assert!(!pixels[0] && !pixels[19] && !pixels[9 * 20] && !pixels[9 * 20 + 19]);
        // Les plus petites ellipses couvrent encore un pixel.
        for (l, h) in [(1, 1), (1, 2), (2, 1), (2, 2), (3, 1)] {
            let zone = ZoneMasque::Ellipse(rect(4, 4, l, h));
            assert!(zone.couvre_un_pixel(10, 10), "{l} × {h}");
        }
    }

    /// Des zones immenses ne débordent d'aucun calcul : coordonnées et produits restent dans
    /// leurs entiers, et seule la partie dans l'image se balaie.
    #[test]
    fn les_zones_demesurees_ne_debordent_pas() {
        // L'image est dans le coin du rectangle, hors de l'ellipse qui y est inscrite.
        let enorme = rect(0, 0, u32::MAX, u32::MAX);
        assert_eq!(ZoneMasque::Ellipse(enorme).pixels_couverts(8, 8), 0);
        let haute = rect(0, 0, 8, u32::MAX);
        assert_eq!(ZoneMasque::Ellipse(haute).pixels_couverts(8, 8), 0);
        let au_milieu = rect(0, 0, 8, 8);
        assert_eq!(ZoneMasque::Ellipse(au_milieu).pixels_couverts(8, 8), 52);
        let loin = contour_de(&[[0, 0], [u32::MAX, 0], [u32::MAX, u32::MAX], [0, u32::MAX]]);
        assert_eq!(loin.pixels_couverts(8, 8), 64);
        let dehors = contour_de(&[[100, 100], [200, 100], [150, 200]]);
        assert!(!dehors.couvre_un_pixel(50, 50));
    }
}
