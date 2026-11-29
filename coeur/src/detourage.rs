//! Le détourage (issue #53, ADR 0042) : isoler d'une capture ce qui se détache de son fond,
//! et rendre ce fond transparent — de quoi faire un tampon d'une icône, d'un bouton, d'un
//! logo pris à l'écran.
//!
//! Sans modèle appris, que la spécification exclut (§ 5.7) : le détourage lit le **bord de la
//! zone choisie**, où il n'y a d'ordinaire que du fond, et en tire les couleurs du fond — une
//! seule sur un aplat, quelques-unes sur un fond en deux tons ou en dégradé léger. Puis :
//!
//! 1. **Le fond se suit depuis le bord.** Un pixel est du fond s'il est proche de l'une de ses
//!    couleurs — à la tolérance près — et relié au bord par d'autres pixels du fond. Le blanc
//!    d'une icône posée sur du blanc, mais entouré de son trait, reste à elle. `partout`
//!    retire aussi le fond qu'aucun chemin ne relie au bord : l'intérieur d'un « o ».
//! 2. **Le bord du sujet se lisse.** Un pixel du sujet qui touche le fond est souvent un
//!    mélange des deux, laissé par le lissage de l'écran. Sa couleur est lue entre celle du
//!    fond et celle du sujet à côté de lui : la part du sujet fait son opacité, et il reprend
//!    la couleur du sujet. Le bord net d'un sujet uni reste opaque ; seuls les mélanges
//!    deviennent translucides.
//! 3. **L'image se rogne** à ce qui reste.
//!
//! Tout se calcule en entiers : la même capture donne le même tampon sur toutes les machines.
//!
//! Ce que le détourage ne sait pas faire, et ne prétend pas faire : isoler un sujet sur un fond
//! chargé — une photographie, un fond d'écran. Il le dit quand rien ne se distingue du fond ;
//! la zone choisie et la tolérance restent les leviers.

use std::collections::VecDeque;

use crate::{Erreur, ImageRvba, RectPx};

/// Les réglages d'un détourage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Detourage {
    /// De 0 à 100 : l'écart de couleur, en pourcents du plus grand, en deçà duquel un pixel
    /// ressemble au fond.
    pub tolerance: u8,
    /// Le fond se retire aussi là où il n'est pas relié au bord de la zone.
    pub partout: bool,
}

/// Une tolérance qui prend le fond d'une capture, lissage de l'écran compris, sans mordre sur
/// un sujet de teinte voisine.
pub const TOLERANCE_PAR_DEFAUT: u8 = 12;

impl Default for Detourage {
    fn default() -> Self {
        Detourage {
            tolerance: TOLERANCE_PAR_DEFAUT,
            partout: false,
        }
    }
}

/// Le plus de couleurs que le fond peut avoir, et la part du bord que doit couvrir chacune :
/// moins, c'est le sujet qui touche le bord, pas le fond.
const COULEURS_MAX_DU_FOND: usize = 8;
const PART_MIN_DU_BORD: usize = 20; // un vingtième : 5 %
/// En deçà de cette opacité, un pixel compte pour transparent.
const OPACITE_MIN: u8 = 128;
/// Le plus grand écart entre deux couleurs, à la mesure de [`ecart2`] : entre le noir et le
/// blanc.
const ECART2_MAX: u64 = 649_740;

/// La partie de l'image dans `zone`, telle quelle. `None` : l'image entière.
pub fn decouper(image: &ImageRvba, zone: Option<RectPx>) -> Result<ImageRvba, Erreur> {
    let (x0, y0, x1, y1) = bornes(image, zone)?;
    let mut octets = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    for y in y0..y1 {
        let debut = ((y * image.largeur() + x0) * 4) as usize;
        let fin = ((y * image.largeur() + x1) * 4) as usize;
        octets.extend_from_slice(&image.octets()[debut..fin]);
    }
    Ok(ImageRvba::new(x1 - x0, y1 - y0, octets)?.avec_densite(image.densite()))
}

fn bornes(image: &ImageRvba, zone: Option<RectPx>) -> Result<(u32, u32, u32, u32), Erreur> {
    let zone = zone.unwrap_or(RectPx {
        x: 0,
        y: 0,
        largeur: image.largeur(),
        hauteur: image.hauteur(),
    });
    zone.dans(image.largeur(), image.hauteur()).ok_or_else(|| {
        Erreur::Image(format!(
            "zone {} × {} en ({}, {}) : elle ne couvre aucun pixel de l'image de {} × {}",
            zone.largeur,
            zone.hauteur,
            zone.x,
            zone.y,
            image.largeur(),
            image.hauteur()
        ))
    })
}

/// Détoure la partie de l'image dans `zone` — l'image entière sans zone : son fond devient
/// transparent, et elle se rogne à ce qui reste. Refuse une zone où rien ne se distingue du
/// fond.
pub fn detourer(
    image: &ImageRvba,
    zone: Option<RectPx>,
    reglage: Detourage,
) -> Result<ImageRvba, Erreur> {
    let morceau = decouper(image, zone)?;
    let (l, h) = (morceau.largeur() as usize, morceau.hauteur() as usize);
    let pixels: Vec<[u8; 4]> = morceau.octets().as_chunks::<4>().0.to_vec();

    let fond_couleurs = couleurs_du_fond(&pixels, l, h);
    let seuil2 = {
        let t = u64::from(reglage.tolerance.min(100));
        ECART2_MAX * t * t / 10_000
    };
    let proche = |p: [u8; 4]| fond_couleurs.iter().any(|f| ecart2(p, *f) <= seuil2);

    // 1. Le fond, depuis le bord ou partout.
    let mut fond = vec![false; l * h];
    if reglage.partout {
        for (i, p) in pixels.iter().enumerate() {
            fond[i] = proche(*p);
        }
    } else {
        let mut file = VecDeque::new();
        for y in 0..h {
            for x in 0..l {
                if (x == 0 || y == 0 || x + 1 == l || y + 1 == h) && proche(pixels[y * l + x]) {
                    fond[y * l + x] = true;
                    file.push_back((x, y));
                }
            }
        }
        while let Some((x, y)) = file.pop_front() {
            let voisins = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ];
            for (vx, vy) in voisins {
                if vx < l && vy < h && !fond[vy * l + vx] && proche(pixels[vy * l + vx]) {
                    fond[vy * l + vx] = true;
                    file.push_back((vx, vy));
                }
            }
        }
    }

    // 2. Le bord du sujet, lissé sur le fond qu'il touche.
    let mut sortie = pixels.clone();
    for y in 0..h {
        for x in 0..l {
            let i = y * l + x;
            if fond[i] {
                sortie[i] = [0, 0, 0, 0];
                continue;
            }
            let touche_le_fond = (y.saturating_sub(1)..(y + 2).min(h))
                .any(|vy| (x.saturating_sub(1)..(x + 2).min(l)).any(|vx| fond[vy * l + vx]));
            if !touche_le_fond {
                continue;
            }
            let p = pixels[i];
            let Some(f) = fond_couleurs
                .iter()
                .filter(|f| f[3] >= OPACITE_MIN)
                .min_by_key(|f| ecart2(p, **f))
            else {
                continue;
            };
            // La couleur du sujet : celle, autour du pixel et lui compris, qui s'écarte le
            // plus du fond. Sur un sujet uni, c'est la sienne, et son bord reste opaque.
            let mut sujet = p;
            for vy in y.saturating_sub(1)..(y + 2).min(h) {
                for vx in x.saturating_sub(1)..(x + 2).min(l) {
                    let v = pixels[vy * l + vx];
                    if !fond[vy * l + vx] && ecart2(v, *f) > ecart2(sujet, *f) {
                        sujet = v;
                    }
                }
            }
            sortie[i] = degager(p, *f, sujet);
        }
    }

    // 3. Rogné à ce qui reste.
    let (mut x0, mut y0, mut x1, mut y1) = (l, h, 0, 0);
    for y in 0..h {
        for x in 0..l {
            if sortie[y * l + x][3] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x0 >= x1 {
        return Err(Erreur::Image(format!(
            "rien ne se détache du fond à une tolérance de {} % : tout y ressemble ; baisser \
             la tolérance, ou choisir une zone dont le bord ne touche que le fond",
            reglage.tolerance
        )));
    }
    let mut octets = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
    for y in y0..y1 {
        for p in &sortie[y * l + x0..y * l + x1] {
            octets.extend_from_slice(p);
        }
    }
    Ok(ImageRvba::new((x1 - x0) as u32, (y1 - y0) as u32, octets)?.avec_densite(image.densite()))
}

/// Les couleurs du fond, lues sur le bord : les teintes qui en couvrent chacune au moins un
/// vingtième, au plus huit, la plus fréquente d'abord. Chacune est la moyenne des pixels du
/// bord qui lui ressemblent à 1/16 près par composante ; les pixels presque transparents en
/// font une à eux seuls. Un bord sans teinte dominante donne la plus fréquente.
fn couleurs_du_fond(pixels: &[[u8; 4]], l: usize, h: usize) -> Vec<[u8; 4]> {
    let mut bord = Vec::new();
    for y in 0..h {
        for x in 0..l {
            if x == 0 || y == 0 || x + 1 == l || y + 1 == h {
                bord.push(pixels[y * l + x]);
            }
        }
    }
    // Une case par teinte, rangées par clé : l'ordre ne dépend que des pixels.
    let cle = |p: [u8; 4]| -> u32 {
        if p[3] < OPACITE_MIN {
            u32::MAX
        } else {
            u32::from(p[0] >> 4) << 8 | u32::from(p[1] >> 4) << 4 | u32::from(p[2] >> 4)
        }
    };
    let mut cases: Vec<(u32, usize, [u64; 4])> = Vec::new();
    let mut tries: Vec<(u32, [u8; 4])> = bord.iter().map(|p| (cle(*p), *p)).collect();
    tries.sort_unstable_by_key(|(c, _)| *c);
    for (c, p) in tries {
        match cases.last_mut() {
            Some((derniere, n, somme)) if *derniere == c => {
                *n += 1;
                for k in 0..4 {
                    somme[k] += u64::from(p[k]);
                }
            }
            _ => cases.push((c, 1, p.map(u64::from))),
        }
    }
    cases.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let minimum = bord.len().div_ceil(PART_MIN_DU_BORD);
    let mut couleurs: Vec<[u8; 4]> = cases
        .iter()
        .filter(|(_, n, _)| *n >= minimum)
        .take(COULEURS_MAX_DU_FOND)
        .map(|(c, n, somme)| {
            if *c == u32::MAX {
                [0, 0, 0, 0]
            } else {
                let n = *n as u64;
                somme.map(|s| ((s + n / 2) / n) as u8)
            }
        })
        .collect();
    if couleurs.is_empty()
        && let Some((c, n, somme)) = cases.first()
    {
        let n = *n as u64;
        couleurs.push(if *c == u32::MAX {
            [0, 0, 0, 0]
        } else {
            somme.map(|s| ((s + n / 2) / n) as u8)
        });
    }
    couleurs
}

/// L'écart entre deux couleurs, au carré : une distance pondérée par le rouge moyen, plus
/// proche de l'œil qu'une distance droite dans le cube des couleurs. Une couleur presque
/// transparente n'est proche que d'une autre presque transparente.
fn ecart2(a: [u8; 4], b: [u8; 4]) -> u64 {
    match (a[3] < OPACITE_MIN, b[3] < OPACITE_MIN) {
        (true, true) => return 0,
        (true, false) | (false, true) => return ECART2_MAX + 1,
        (false, false) => {}
    }
    let rouge_moyen = (u64::from(a[0]) + u64::from(b[0])) / 2;
    let d = |k: usize| u64::from(a[k].abs_diff(b[k]));
    (((512 + rouge_moyen) * d(0) * d(0)) >> 8)
        + 4 * d(1) * d(1)
        + (((767 - rouge_moyen) * d(2) * d(2)) >> 8)
}

/// Le pixel `p`, mélange de `sujet` et de `fond` : la part du sujet, projetée sur l'écart
/// qui va du fond au sujet, fait son opacité ; sa couleur est celle qui, posée sur le fond à
/// cette opacité, redonne `p`. Un pixel aussi loin du fond que le sujet reste tel quel. Un
/// sujet trop proche du fond pour en juger laisse le pixel tel quel aussi.
fn degager(p: [u8; 4], fond: [u8; 4], sujet: [u8; 4]) -> [u8; 4] {
    let d = |a: [u8; 4], k: usize| i64::from(a[k]) - i64::from(fond[k]);
    let numerateur: i64 = (0..3).map(|k| d(p, k) * d(sujet, k)).sum();
    let denominateur: i64 = (0..3).map(|k| d(sujet, k) * d(sujet, k)).sum();
    // Moins d'un seizième d'écart par composante : rien ne distingue le sujet du fond.
    if denominateur < 3 * 16 * 16 || numerateur <= 0 {
        return p;
    }
    let opacite = (numerateur * 255 / denominateur).min(255);
    if opacite == 0 {
        return [0, 0, 0, 0];
    }
    if opacite == 255 {
        return p;
    }
    let couleur = |k: usize| -> u8 {
        let (c, f) = (i64::from(p[k]), i64::from(fond[k]));
        ((255 * c - (255 - opacite) * f + opacite / 2) / opacite).clamp(0, 255) as u8
    };
    [
        couleur(0),
        couleur(1),
        couleur(2),
        ((opacite * i64::from(p[3]) + 127) / 255) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLANC: [u8; 4] = [255, 255, 255, 255];
    const NOIR: [u8; 4] = [17, 17, 17, 255];
    const ROUGE: [u8; 4] = [229, 72, 77, 255];

    /// Une image de `l` × `h`, faite par `pixel(x, y)`.
    fn image(l: u32, h: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> ImageRvba {
        let mut octets = Vec::new();
        for y in 0..h {
            for x in 0..l {
                octets.extend_from_slice(&pixel(x, y));
            }
        }
        ImageRvba::new(l, h, octets).unwrap()
    }

    /// Un anneau noir de rayon 8 à 12 centré en (20, 20), sur du blanc ; son trou est blanc.
    fn anneau(x: u32, y: u32) -> [u8; 4] {
        let d2 = (x as i32 - 20).pow(2) + (y as i32 - 20).pow(2);
        if (64..=144).contains(&d2) {
            NOIR
        } else {
            BLANC
        }
    }

    #[test]
    fn le_fond_devient_transparent_et_l_image_se_rogne_au_sujet() {
        let carre = image(30, 20, |x, y| {
            if (10..18).contains(&x) && (5..12).contains(&y) {
                ROUGE
            } else {
                BLANC
            }
        });
        let tampon = detourer(&carre, None, Detourage::default()).unwrap();
        assert_eq!((tampon.largeur(), tampon.hauteur()), (8, 7));
        assert!(
            tampon
                .octets()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == ROUGE)
        );
    }

    #[test]
    fn le_fond_enferme_reste_sauf_partout() {
        let image = image(40, 40, anneau);
        let relie = detourer(&image, None, Detourage::default()).unwrap();
        // Rogné à l'anneau : 25 pixels de côté ; son centre, blanc, n'est pas relié au bord.
        assert_eq!((relie.largeur(), relie.hauteur()), (25, 25));
        assert_eq!(relie.pixel(12, 12), BLANC);
        assert_eq!(relie.pixel(0, 0)[3], 0);
        let partout = detourer(
            &image,
            None,
            Detourage {
                partout: true,
                ..Detourage::default()
            },
        )
        .unwrap();
        assert_eq!(partout.pixel(12, 12)[3], 0);
        assert_eq!(partout.pixel(12, 2), NOIR);
    }

    #[test]
    fn un_fond_de_deux_tons_part_en_entier() {
        // Le haut gris clair, le bas gris plus sombre, et un disque rouge à cheval.
        let image = image(30, 30, |x, y| {
            let d2 = (x as i32 - 15).pow(2) + (y as i32 - 15).pow(2);
            if d2 <= 36 {
                ROUGE
            } else if y < 15 {
                [230, 232, 235, 255]
            } else {
                [180, 184, 190, 255]
            }
        });
        let tampon = detourer(&image, None, Detourage::default()).unwrap();
        assert_eq!((tampon.largeur(), tampon.hauteur()), (13, 13));
        assert_eq!(tampon.pixel(6, 6), ROUGE);
        assert_eq!(tampon.pixel(0, 0)[3], 0);
    }

    #[test]
    fn le_bord_lisse_garde_sa_couleur_et_prend_une_opacite() {
        // Un pixel à mi-chemin du rouge et du blanc, au bord du sujet.
        let melange = [242, 164, 166, 255];
        let image = image(9, 5, |x, y| match (x, y) {
            (3, 2) => melange,
            (4..=5, 1..=3) => ROUGE,
            _ => BLANC,
        });
        let tampon = detourer(&image, None, Detourage::default()).unwrap();
        let bord = tampon.pixel(0, 1);
        assert!((120..=135).contains(&bord[3]), "{bord:?}");
        for k in 0..3 {
            assert!(bord[k].abs_diff(ROUGE[k]) <= 4, "{bord:?}");
        }
        // Le cœur du sujet ne bouge pas.
        assert_eq!(tampon.pixel(2, 1), ROUGE);
    }

    #[test]
    fn la_zone_borne_ce_qui_se_detoure() {
        // L'anneau à gauche, un aplat bleu à droite, hors de la zone.
        let image = image(60, 40, |x, y| {
            if x >= 40 {
                [0, 144, 255, 255]
            } else {
                anneau(x, y)
            }
        });
        let zone = RectPx {
            x: 2,
            y: 2,
            largeur: 34,
            hauteur: 36,
        };
        let tampon = detourer(&image, Some(zone), Detourage::default()).unwrap();
        assert_eq!((tampon.largeur(), tampon.hauteur()), (25, 25));
        let hors = RectPx {
            x: 70,
            y: 0,
            largeur: 5,
            hauteur: 5,
        };
        assert!(detourer(&image, Some(hors), Detourage::default()).is_err());
        assert_eq!(
            decouper(&image, Some(zone)).unwrap().largeur(),
            34,
            "découpée, la zone reste entière"
        );
    }

    #[test]
    fn un_sujet_deja_transparent_se_rogne_seulement() {
        let image = image(20, 20, |x, y| {
            if (5..9).contains(&x) && (6..8).contains(&y) {
                NOIR
            } else {
                [0, 0, 0, 0]
            }
        });
        let tampon = detourer(&image, None, Detourage::default()).unwrap();
        assert_eq!((tampon.largeur(), tampon.hauteur()), (4, 2));
        assert!(
            tampon
                .octets()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == NOIR)
        );
    }

    #[test]
    fn refuse_une_zone_ou_rien_ne_se_detache_du_fond() {
        let uni = image(10, 10, |_, _| BLANC);
        let refus = detourer(&uni, None, Detourage::default()).unwrap_err();
        assert!(refus.to_string().contains("rien ne se détache"), "{refus}");
    }

    #[test]
    fn la_tolerance_decide_de_ce_qui_ressemble_au_fond() {
        // Un gris très clair sur du blanc : sujet à tolérance nulle, fond à la tolérance par
        // défaut.
        let image = image(10, 10, |x, y| {
            if (3..7).contains(&x) && (3..7).contains(&y) {
                [246, 246, 246, 255]
            } else {
                BLANC
            }
        });
        let stricte = Detourage {
            tolerance: 0,
            partout: false,
        };
        assert_eq!(detourer(&image, None, stricte).unwrap().largeur(), 4);
        assert!(detourer(&image, None, Detourage::default()).is_err());
    }
}
