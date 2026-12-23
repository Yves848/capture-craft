//! Composition depuis les seuls rectangles choisis. Le plan ne possède aucun pixel.
//! Aperçu et image définitive parcourent les mêmes placements. Même pour une réduction,
//! les coordonnées d’échantillonnage restent strictement à l’intérieur de chaque extrait.
use crate::{
    ImageRvba, Point, RectPx,
    etape::{FormeEtape, pastille},
};
use serde::{Deserialize, Serialize};
use tiny_skia::{FillRule, Paint, Pixmap, Transform};

pub const MAX_ZONES: usize = 64;
const PIXELS_MAX: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub ecran: usize,
    pub rect: RectPx,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disposition {
    #[default]
    Colonne,
    Ligne,
    Grille,
    Positions,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignement {
    Debut,
    #[default]
    Centre,
    Fin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Montage {
    pub zones: Vec<Zone>,
    pub disposition: Disposition,
    pub alignement: Alignement,
    pub espace: u32,
    pub marge: u32,
    pub fond: Option<[u8; 3]>,
    pub numeros: bool,
}

impl Default for Montage {
    fn default() -> Self {
        Self {
            zones: Vec::new(),
            disposition: Disposition::Colonne,
            alignement: Alignement::Centre,
            espace: 12,
            marge: 0,
            fond: None,
            numeros: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ecran<'a> {
    pub image: &'a ImageRvba,
    /// Coordonnées communes du bureau, en points sur Mac et en pixels physiques sous Windows.
    pub cadre: Option<[f64; 4]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refus {
    Zone,
    TropGrand,
    Position,
    Rendu,
}

pub struct Plan<'a> {
    montage: &'a Montage,
    sources: Vec<&'a ImageRvba>,
    places: Vec<RectPx>,
    pub taille: [u32; 2],
}

impl Montage {
    pub fn plan<'a>(&'a self, ecrans: &[Ecran<'a>]) -> Result<Plan<'a>, Refus> {
        let n = self.zones.len();
        if !(1..=MAX_ZONES).contains(&n) || self.marge > 256 || self.espace > 256 {
            return Err(Refus::Zone);
        }
        let mut sources = Vec::with_capacity(n);
        let mut places = Vec::with_capacity(n);
        for z in &self.zones {
            let im = ecrans.get(z.ecran).ok_or(Refus::Zone)?.image;
            let r = z.rect;
            if r.largeur == 0
                || r.hauteur == 0
                || r.x.checked_add(r.largeur).is_none_or(|x| x > im.largeur())
                || r.y.checked_add(r.hauteur).is_none_or(|y| y > im.hauteur())
            {
                return Err(Refus::Zone);
            }
            if r.largeur > 65535 || r.hauteur > 65535 {
                return Err(Refus::TropGrand);
            }
            sources.push(im);
            places.push(r);
        }
        if self.disposition == Disposition::Positions {
            self.positions(ecrans, &mut places)?;
        } else {
            // Les lignes et les colonnes épousent leur contenu le plus grand.
            let colonnes = match self.disposition {
                Disposition::Ligne => n,
                Disposition::Grille => (n as f64).sqrt().ceil() as usize,
                _ => 1,
            };
            let mut largeurs = vec![0; colonnes];
            let mut hauteurs = vec![0; n.div_ceil(colonnes)];
            for (i, p) in places.iter().enumerate() {
                largeurs[i % colonnes] = largeurs[i % colonnes].max(p.largeur);
                hauteurs[i / colonnes] = hauteurs[i / colonnes].max(p.hauteur);
            }
            let placer = |cases: &[u32], i: usize, taille: u32| {
                let reste = cases[i] - taille;
                let bord = match self.alignement {
                    Alignement::Debut => 0,
                    Alignement::Centre => reste / 2,
                    Alignement::Fin => reste,
                };
                self.marge + cases[..i].iter().sum::<u32>() + self.espace * i as u32 + bord
            };
            for (i, p) in places.iter_mut().enumerate() {
                p.x = placer(&largeurs, i % colonnes, p.largeur);
                p.y = placer(&hauteurs, i / colonnes, p.hauteur);
            }
        }
        let l = places.iter().map(|p| p.x + p.largeur).max().unwrap() + self.marge;
        let h = places.iter().map(|p| p.y + p.hauteur).max().unwrap() + self.marge;
        if l > 65535 || h > 65535 || u64::from(l) * u64::from(h) > PIXELS_MAX {
            return Err(Refus::TropGrand);
        }
        Ok(Plan {
            montage: self,
            sources,
            places,
            taille: [l, h],
        })
    }

    fn positions(&self, ecrans: &[Ecran<'_>], places: &mut [RectPx]) -> Result<(), Refus> {
        // Un seul écran peut se passer de géométrie système. Sur plusieurs, utiliser la
        // grille la plus fine du bureau sans jamais réduire une source.
        let seul = self.zones.iter().all(|z| z.ecran == self.zones[0].ecran);
        let mut echelle = 1f64;
        let mut cadres = Vec::new();
        for z in &self.zones {
            let e = &ecrans[z.ecran];
            let (l, h) = (e.image.largeur() as f64, e.image.hauteur() as f64);
            let [x, y, w, b] = if seul {
                [0., 0., l, h]
            } else {
                e.cadre.ok_or(Refus::Position)?
            };
            if ![x, y, w, b].iter().all(|v| v.is_finite()) || w <= 0. || b <= 0. {
                return Err(Refus::Position);
            }
            let k = l / w;
            if (h / k - b).abs() > 1. || !(0.1..=10.).contains(&k) {
                return Err(Refus::Position);
            }
            cadres.push((x, y, k));
            echelle = echelle.max(k);
        }
        let mut points = Vec::new();
        let mut min = [f64::INFINITY; 2];
        for (r, (x, y, k)) in places.iter().zip(cadres) {
            let p = [
                (x + r.x as f64 / k) * echelle,
                (y + r.y as f64 / k) * echelle,
            ];
            min = [min[0].min(p[0]), min[1].min(p[1])];
            points.push((p, echelle / k));
        }
        for (r, (p, k)) in places.iter_mut().zip(points) {
            let arrondi = |a: f64| {
                if (0.0..=65535.).contains(&a) {
                    Ok(a.round() as u32)
                } else {
                    Err(Refus::TropGrand)
                }
            };
            r.x = self.marge + arrondi(p[0] - min[0])?;
            r.y = self.marge + arrondi(p[1] - min[1])?;
            r.largeur = arrondi(r.largeur as f64 * k)?;
            r.hauteur = arrondi(r.hauteur as f64 * k)?;
        }
        Ok(())
    }
}

impl Plan<'_> {
    /// Une limite pour l’aperçu seulement. Le montage sort à sa résolution d’origine.
    pub fn rendre(&self, limite: Option<[u32; 2]>) -> Result<ImageRvba, Refus> {
        let [l, h] = self.taille;
        let k = limite.map_or(1., |[x, y]| {
            (x as f64 / l as f64).min(y as f64 / h as f64).min(1.)
        });
        let px = |x: u32| (x as f64 * k).round() as u32;
        let (w, b) = (px(l).max(1), px(h).max(1));
        let fond = self.montage.fond.map_or([0; 4], |[r, g, b]| [r, g, b, 255]);
        let mut data = fond.repeat(w as usize * b as usize);
        for ((z, p), im) in self
            .montage
            .zones
            .iter()
            .zip(&self.places)
            .zip(&self.sources)
        {
            let r = z.rect;
            let (x0, y0) = (px(p.x).min(w - 1), px(p.y).min(b - 1));
            let (dx, dy) = (
                (px(p.x + p.largeur) - x0).max(1),
                (px(p.y + p.hauteur) - y0).max(1),
            );
            for y in 0..dy {
                let sy = r.y + (y * r.hauteur / dy);
                let debut = ((y0 + y) as usize * w as usize + x0 as usize) * 4;
                let ligne = &mut data[debut..debut + dx as usize * 4];
                if dx == r.largeur {
                    let i = (sy as usize * im.largeur() as usize + r.x as usize) * 4;
                    ligne.copy_from_slice(&im.octets()[i..i + dx as usize * 4]);
                } else {
                    for (x, pixel) in ligne.chunks_exact_mut(4).enumerate() {
                        pixel.copy_from_slice(&im.pixel(r.x + x as u32 * r.largeur / dx, sy));
                    }
                }
            }
        }
        // Des sources transparentes ne laissent jamais de couleur cachée.
        for pixel in data.chunks_exact_mut(4) {
            if pixel[3] == 0 {
                pixel.copy_from_slice(&fond);
            }
        }
        let densite = self
            .sources
            .iter()
            .filter_map(|s| s.densite())
            .max_by_key(|d| d.pixels_par_metre());
        let image = ImageRvba::new(w, b, data)
            .map_err(|_| Refus::Rendu)?
            .avec_densite(densite);
        if !self.montage.numeros {
            return Ok(image);
        }
        let mut toile = crate::rendu::vers_toile(&image).map_err(|_| Refus::Rendu)?;
        for (i, p) in self.places.iter().enumerate() {
            numero(&mut toile, i as u32 + 1, *p, k as f32)?;
        }
        crate::rendu::depuis_toile(&toile, &image).map_err(|_| Refus::Rendu)
    }
}

fn numero(toile: &mut Pixmap, i: u32, p: RectPx, k: f32) -> Result<(), Refus> {
    let taille = (p.largeur.min(p.hauteur) as f32 * 0.6).min(28.);
    let centre = Point::new(
        (p.x as f32 + taille * 0.8) * k,
        (p.y as f32 + taille * 0.7) * k,
    );
    if taille * k < 1. {
        return Ok(());
    }
    let n = pastille(centre, i, taille * k, FormeEtape::Cercle).map_err(|_| Refus::Rendu)?;
    for (path, [r, g, b]) in [(&n.fond, [21, 89, 181]), (&n.chiffres, [255, 255, 255])] {
        let mut peinture = Paint::default();
        peinture.set_color_rgba8(r, g, b, 255);
        toile.fill_path(
            path,
            &peinture,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    Ok(())
}

/// Cherche quatre transitions soutenues autour du pointeur. Le vote sur plusieurs
/// lignes ignore les petites ruptures du texte. Sans quatre bords, laisser tracer.
pub fn element(image: &ImageRvba, [x, y]: [u32; 2]) -> Option<RectPx> {
    let (w, h) = (image.largeur(), image.hauteur());
    if x >= w || y >= h {
        return None;
    }
    let rupture = |a: [u8; 4], b: [u8; 4]| (0..3).any(|i| a[i].abs_diff(b[i]) >= 24);
    let bord = |horizontal: bool, sens: i64| {
        let (de, autre, max, lim) = if horizontal {
            (x, y, w, h)
        } else {
            (y, x, h, w)
        };
        let pixel = |a, b| {
            if horizontal {
                image.pixel(a, b)
            } else {
                image.pixel(b, a)
            }
        };
        let mut a = de;
        for _ in 0..1536 {
            let b = (i64::from(a) + sens) as u32;
            if b >= max {
                return None;
            }
            let votes = (-4..=4)
                .filter(|i| {
                    let j = (i64::from(autre) + i * 2) as u32;
                    j < lim && rupture(pixel(a, j), pixel(b, j))
                })
                .count();
            if votes >= 6 {
                return Some(a.max(b));
            }
            a = b;
        }
        None
    };
    let (g, d, t, b) = (
        bord(true, -1)?,
        bord(true, 1)?,
        bord(false, -1)?,
        bord(false, 1)?,
    );
    if d - g < 12 || b - t < 12 {
        return None;
    }
    // Une ligne de texte ou deux boîtes voisines ne font pas un panneau.
    let continu = |vertical: bool, a: u32, debut: u32, fin: u32| {
        (1..=9)
            .filter(|i| {
                let j = debut + (fin - debut) * i / 10;
                if vertical {
                    rupture(image.pixel(a - 1, j), image.pixel(a, j))
                } else {
                    rupture(image.pixel(j, a - 1), image.pixel(j, a))
                }
            })
            .count()
            >= 6
    };
    (continu(true, g, t, b)
        && continu(true, d, t, b)
        && continu(false, t, g, d)
        && continu(false, b, g, d))
    .then_some(RectPx {
        x: g,
        y: t,
        largeur: d - g,
        hauteur: b - t,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn z(ecran: usize, x: u32, y: u32, largeur: u32, hauteur: u32) -> Zone {
        Zone {
            ecran,
            rect: RectPx {
                x,
                y,
                largeur,
                hauteur,
            },
        }
    }
    fn source(image: &ImageRvba) -> Ecran<'_> {
        Ecran { image, cadre: None }
    }
    fn mire(valeur: u8) -> ImageRvba {
        let mut data = [valeur, 18, 212, 255].repeat(120 * 80);
        for y in 20..60 {
            for x in 20..95 {
                let i = (y * 120 + x) * 4;
                data[i..i + 4].copy_from_slice(&[21, 39, 48, 255]);
            }
        }
        ImageRvba::new(120, 80, data).unwrap()
    }
    #[test]
    fn le_contenu_exclu_ne_change_aucun_octet_pas_meme_en_apercu() {
        let (a, b) = (mire(72), mire(255));
        let mut m = Montage {
            zones: vec![z(0, 20, 20, 18, 13), z(0, 74, 40, 16, 20)],
            ..Default::default()
        };
        for disposition in [
            Disposition::Colonne,
            Disposition::Ligne,
            Disposition::Grille,
            Disposition::Positions,
        ] {
            m.disposition = disposition;
            for limite in [None, Some([10, 8])] {
                let rendu = |im: &ImageRvba| m.plan(&[source(im)]).unwrap().rendre(limite).unwrap();
                let res = rendu(&a);
                assert_eq!(res.octets(), rendu(&b).octets());
                assert!(
                    res.octets()
                        .chunks_exact(4)
                        .all(|p| p == [0; 4] || p == [21, 39, 48, 255])
                );
                if limite.is_none() && disposition == Disposition::Positions {
                    assert_eq!(res.pixel(24, 18), [0; 4]);
                    assert_eq!(res.pixel(54, 20), [21, 39, 48, 255]);
                }
            }
        }
    }
    #[test]
    fn grille_marges_alignement_et_numeros() {
        let im = mire(17);
        let mut m = Montage {
            zones: vec![z(0, 0, 0, 40, 30), z(0, 0, 0, 20, 20), z(0, 0, 0, 30, 30)],
            marge: 4,
            espace: 7,
            fond: Some([10, 20, 30]),
            disposition: Disposition::Grille,
            alignement: Alignement::Fin,
            ..Default::default()
        };
        let p = m.plan(&[source(&im)]).unwrap();
        assert_eq!(p.taille, [75, 75]);
        assert_eq!(p.places[2].x, 14);
        assert_eq!(p.places[1].y, 14);
        let sans = p.rendre(None).unwrap();
        assert_eq!(sans.pixel(64, 55), [10, 20, 30, 255]);
        m.numeros = true;
        let avec = m.plan(&[source(&im)]).unwrap().rendre(None).unwrap();
        assert_ne!(avec.octets(), sans.octets());
    }
    #[test]
    fn le_moniteur_de_gauche_a_une_origine_negative_et_la_moitie_des_pixels() {
        let a = mire(37);
        let b = mire(88);
        let ecrans = [
            Ecran {
                image: &a,
                cadre: Some([-120., -20., 120., 80.]),
            },
            Ecran {
                image: &b,
                cadre: Some([0., 0., 60., 40.]),
            },
        ];
        let m = Montage {
            zones: vec![z(0, 110, 20, 10, 10), z(1, 0, 0, 20, 20)],
            disposition: Disposition::Positions,
            ..Default::default()
        };
        let p = m.plan(&ecrans).unwrap();
        assert_eq!(p.taille, [40, 20]);
        let res = p.rendre(None).unwrap();
        assert_eq!(res.pixel(19, 5), a.pixel(119, 22));
        assert_eq!(res.pixel(20, 5), b.pixel(0, 5));
    }
    #[test]
    fn un_modele_hors_limites_ou_un_bureau_trop_grand_est_refuse_avant_allocation() {
        let im = mire(0);
        let mut m = Montage {
            zones: vec![z(0, u32::MAX, 0, 40, 30)],
            ..Default::default()
        };
        assert!(matches!(m.plan(&[source(&im)]), Err(Refus::Zone)));
        m.zones = vec![z(0, 0, 0, 4, 5), z(1, 0, 0, 4, 5)];
        m.disposition = Disposition::Positions;
        assert!(matches!(
            m.plan(&[source(&im), source(&im)]),
            Err(Refus::Position)
        ));
        let a = Ecran {
            image: &im,
            cadre: Some([0., 0., 120., 80.]),
        };
        let b = Ecran {
            image: &im,
            cadre: Some([9000., 9000., 120., 80.]),
        };
        assert!(matches!(m.plan(&[a, b]), Err(Refus::TropGrand)));
    }
    #[test]
    fn un_bouton_est_propose_mais_pas_le_fond() {
        let im = mire(200);
        assert_eq!(element(&im, [60, 40]), Some(z(0, 20, 20, 75, 40).rect));
        assert_eq!(element(&im, [5, 6]), None);
        assert_eq!(element(&im, [120, 80]), None);
    }
}
