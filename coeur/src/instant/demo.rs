//! Chronologie en millisecondes. Les états et les gestes restent rattachés à
//! leurs temps source, même lorsque la lecture prolonge un incident.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geste {
    pub ms: u64,
    pub point: [u32; 2],
    pub clic: bool,
    pub manuel: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vue {
    pub indice: usize,
    pub source: u64,
    pub debut: u64,
    pub duree: u64,
    pub geste: Option<Geste>,
}

#[derive(Debug)]
pub struct Plan {
    pub vues: Vec<Vue>,
    pub duree: u64,
    pub ajout: u64,
    pub observee: u64,
}

impl Plan {
    /// Les deux bords de chaque alerte et les clics échappent à la
    /// décimation. Une prise identique ne crée pas une nouvelle transition.
    pub fn creer(
        film: &Film,
        incident: usize,
        alertes: &[usize],
        gestes: &[Geste],
        pas: u64,
        maintien: u64,
        fin: Option<u64>,
    ) -> Result<Self, Refus> {
        let etats = film.vues();
        let zero = etats.front().ok_or(Refus::Ordre)?.debut();
        let dernier = etats.back().ok_or(Refus::Ordre)?;
        let d = etats.get(incident).ok_or(Refus::Ordre)?;
        if film.nombre() < 2 || maintien > 5000 || pas > 1000 || dernier.fin() - zero > 30_000 {
            return Err(Refus::Ordre);
        }
        let borne = fin
            .filter(|&t| t > dernier.debut() && t >= dernier.fin())
            .unwrap_or_else(|| {
                dernier
                    .fin()
                    .saturating_add(if dernier.nombre() == 1 { 100 } else { 0 })
            });
        let duree = borne
            .checked_sub(zero)
            .filter(|n| *n > 0 && *n <= 30_100)
            .ok_or(Refus::Limite)?;
        let suivant = etats.get(incident + 1).map_or(borne, Etat::debut);
        let observee = suivant - d.debut();
        let ajout = maintien.saturating_sub(observee);
        let mut vues: Vec<Vue> = Vec::new();
        let mut prochain = 0;
        for (i, e) in etats.iter().enumerate() {
            for &ms in &e.temps {
                if ms >= borne {
                    break;
                }
                let source = ms - zero;
                let geste = gestes
                    .iter()
                    .rev()
                    .find(|g| g.ms == ms || (g.manuel && g.ms == e.debut()))
                    .copied();
                let cle = ms == e.debut()
                    && (i == 0
                        || i == incident
                        || i == incident + 1
                        || i + 1 == etats.len()
                        || alertes
                            .iter()
                            .any(|&a| a == i || a.checked_add(1) == Some(i)));
                if source < prochain && !cle && !geste.is_some_and(|g| g.clic) {
                    continue;
                }
                if source >= prochain && pas > 0 {
                    prochain = (source / pas + 1) * pas
                }
                if let Some(v) = vues.last_mut() {
                    let identique = match (v.geste, geste) {
                        (Some(a), Some(b)) if !a.clic && !b.clic => {
                            a.point == b.point && a.manuel == b.manuel
                        }
                        (a, b) => a == b,
                    };
                    if v.indice == i && identique {
                        continue;
                    }
                    v.duree = source + if ms >= suivant { ajout } else { 0 } - v.debut;
                }
                let debut = source + if ms >= suivant { ajout } else { 0 };
                vues.push(Vue {
                    indice: i,
                    source,
                    debut,
                    duree: duree + ajout - debut,
                    geste,
                });
            }
        }
        if vues.is_empty() || vues.iter().any(|v| v.duree == 0) {
            return Err(Refus::Ordre);
        }
        Ok(Self {
            vues,
            duree: duree + ajout,
            ajout,
            observee,
        })
    }
}

/// Transformation sur une image déjà protégée. Ne lit aucun pixel hors du cadre.
pub fn ajuster(image: &ImageRvba, r: RectPx, [w, h]: [u32; 2]) -> Result<ImageRvba, Refus> {
    use image::{ImageBuffer, Rgba, imageops};
    if !valide(r, taille(image)) || w == 0 || h == 0 || w > 4096 || h > 4096 {
        return Err(Refus::Taille);
    }
    let source =
        ImageBuffer::<Rgba<u8>, _>::from_raw(image.largeur(), image.hauteur(), image.octets())
            .ok_or(Refus::Taille)?;
    let region = imageops::crop_imm(&source, r.x, r.y, r.largeur, r.hauteur);
    let sortie = imageops::resize(&*region, w, h, imageops::FilterType::Triangle);
    ImageRvba::new(w, h, sortie.into_raw()).map_err(|_| Refus::Taille)
}

pub fn zoom([w, h]: [u32; 2], [x, y]: [u32; 2], facteur: u32) -> RectPx {
    let l = (w * 100 / facteur.max(100)).max(1);
    let k = (h * 100 / facteur.max(100)).max(1);
    RectPx {
        x: x.saturating_sub(l / 2).min(w - l),
        y: y.saturating_sub(k / 2).min(h - k),
        largeur: l,
        hauteur: k,
    }
}

/// Recherche de copies du contenu d'un rectangle en mémoire. Les pixels
/// d'ancrage et les comparaisons ne sortent jamais de cette fonction.
/// Un échantillon uniforme, ambigu ou trop coûteux impose une relecture.
pub fn suivre(
    reference: &ImageRvba,
    image: &ImageRvba,
    z: RectPx,
) -> Result<(Vec<RectPx>, bool), Refus> {
    if taille(reference) != taille(image) || !valide(z, taille(image)) {
        return Err(Refus::Zone);
    }
    let (w, h) = (image.largeur(), image.hauteur());
    let ligne = |im: &ImageRvba, x: u32, y: u32| ((y * im.largeur() + x) * 4) as usize;
    let memes = |x: u32, y: u32| {
        (0..z.hauteur).all(|j| {
            let a = ligne(reference, z.x, z.y + j);
            let b = ligne(image, x, y + j);
            let l = z.largeur as usize * 4;
            reference.octets()[a..a + l] == image.octets()[b..b + l]
        })
    };
    let stable = memes(z.x, z.y);
    // Choisir une arête intérieure contrastée plutôt qu'un fond uni.
    let mut ancre = None;
    'ligne: for dy in 0..z.hauteur {
        for dx in 1..z.largeur {
            let a = reference.pixel(z.x + dx - 1, z.y + dy);
            let b = reference.pixel(z.x + dx, z.y + dy);
            if (0..3).any(|c| a[c].abs_diff(b[c]) >= 32) {
                ancre = Some((dx, dy, a, b));
                break 'ligne;
            }
        }
    }
    let Some((dx, dy, a, b)) = ancre else {
        return Ok((vec![], true));
    };
    let mut ajouts = vec![];
    let mut essais = 0;
    for y in 0..=h - z.hauteur {
        let deb = ligne(image, dx, y + dy);
        for (x, p) in image.octets()[deb..deb + (w - z.largeur + 1) as usize * 4]
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
        {
            let x = x as u32;
            if *p != b || (x == z.x && y == z.y) || image.pixel(x + dx - 1, y + dy) != a {
                continue;
            }
            essais += 1;
            if essais > 4096 || ajouts.len() >= 32 {
                return Ok((ajouts, true));
            }
            if memes(x, y) {
                ajouts.push(RectPx { x, y, ..z })
            }
        }
    }
    let incertain = !stable || !ajouts.is_empty();
    Ok((ajouts, incertain))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn exemple() -> Film {
        let mut f = Film::default();
        for n in 0..50 {
            f.ajouter(
                900 + n * 100,
                ImageRvba::new(1, 1, vec![n as u8; 4]).unwrap(),
                u64::MAX,
            )
            .unwrap()
        }
        f
    }
    #[test]
    fn le_gif_allege_garde_les_deux_bornes_de_l_alerte() {
        let f = exemple();
        let p = Plan::creer(&f, 24, &[27], &[], 1000, 0, None).unwrap();
        assert_eq!(p.duree, 5000);
        let horodatages = p.vues.iter().map(|v| v.source).collect::<Vec<_>>();
        assert!(horodatages.contains(&2400) && horodatages.contains(&2800));
        assert_eq!(
            p.vues
                .iter()
                .filter(|v| (2400..2800).contains(&v.source))
                .map(|v| v.duree)
                .sum::<u64>(),
            400
        );
        assert!(
            p.vues
                .windows(2)
                .all(|p| p[0].debut + p[0].duree == p[1].debut)
        );
    }
    #[test]
    fn guidage_et_clics_ne_deplacent_pas_les_sources() {
        let f = exemple();
        let clic = Geste {
            ms: 1200,
            point: [0, 0],
            manuel: true,
            clic: true,
        };
        let p = Plan::creer(&f, 24, &[], &[clic], 1000, 2000, None).unwrap();
        assert_eq!(p.ajout, 1900);
        assert_eq!(p.duree, 6900);
        assert!(
            p.vues
                .iter()
                .any(|v| v.geste == Some(clic) && v.debut == 300)
        );
        assert!(p.vues.iter().any(|v| v.source == 2500 && v.debut == 4400));
        assert_eq!(p.vues.iter().map(|v| v.duree).sum::<u64>(), p.duree);
    }
    #[test]
    fn le_pointeur_immobile_ne_multiplie_pas_les_images_et_le_clic_reste() {
        let mut f = Film::default();
        let mut gestes = vec![];
        for ms in [0, 100, 200, 300, 400] {
            f.ajouter(ms, ImageRvba::new(1, 1, vec![255; 4]).unwrap(), u64::MAX)
                .unwrap();
            gestes.push(Geste {
                ms,
                point: [0, 0],
                clic: ms == 200,
                manuel: false,
            });
        }
        let p = Plan::creer(&f, 0, &[], &gestes, 0, 0, Some(500)).unwrap();
        assert_eq!(
            p.vues.iter().map(|v| v.duree).collect::<Vec<_>>(),
            [200, 100, 200]
        );
        assert!(p.vues[1].geste.unwrap().clic);
    }
    #[test]
    fn le_motif_est_retrouve_deplace_ou_duplique() {
        let motif = |x: usize, copie: bool| {
            let mut p = vec![235; 4 * 16 * 8];
            p[x * 4 + 8] = 0;
            if copie {
                p[4 * 4 + 8] = 0
            }
            ImageRvba::new(16, 8, p).unwrap()
        };
        let r = RectPx {
            x: 4,
            y: 0,
            largeur: 4,
            hauteur: 5,
        };
        let base = motif(4, false);
        for copie in [true, false] {
            let i = motif(11, copie);
            let (z, relire) = suivre(&base, &i, r).unwrap();
            assert!(relire);
            assert_eq!(z, [RectPx { x: 11, ..r }]);
            assert_eq!(
                proteger(&i, &[r, z[0]], None).unwrap().pixel(13, 0),
                [21, 26, 42, 255]
            )
        }
        assert_eq!(suivre(&base, &base, r).unwrap(), (vec![], false));
        assert!(suivre(&base, &base, RectPx { y: 2, ..r }).unwrap().1);
    }
    #[test]
    fn cadre_au_bord_et_serie_trop_longue() {
        let mut f = exemple();
        assert_eq!(
            zoom([800, 600], [799, 0], 200),
            RectPx {
                x: 400,
                y: 0,
                largeur: 400,
                hauteur: 300
            }
        );
        f.ajouter(39000, ImageRvba::new(1, 1, vec![0; 4]).unwrap(), u64::MAX)
            .unwrap();
        assert!(Plan::creer(&f, 0, &[], &[], 0, 0, None).is_err());
        assert_eq!(f.ecart_maximal(), 33200);
    }
}
