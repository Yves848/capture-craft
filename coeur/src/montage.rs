//! Les mêmes rectangles servent au dessin, au pointage et aux repères du montage.
//! L'appelant fournit uniquement des images déjà protégées.
use crate::{Graisse, ImageRvba, Point, RectPx, rendu, texte::mettre_en_page};
use serde::{Deserialize, Serialize};
use tiny_skia::{FillRule, FilterQuality, Paint, Pixmap, PixmapPaint, Rect, Transform};

pub const MAX_PIECES: usize = 48;
const COTE: u32 = 32768;
const PIXELS: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Disposition {
    Colonne,
    Ligne,
    Grille,
    Libre,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub taille: u32,
    pub bord: u32,
    pub ombre: bool,
    pub position: [u32; 2],
}

impl Default for Style {
    fn default() -> Self {
        Self {
            taille: 100,
            bord: 1,
            ombre: false,
            position: [0; 2],
        }
    }
}

pub struct Extrait<'a> {
    pub image: &'a ImageRvba,
    pub style: Style,
    pub legende: &'a str,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub largeur: u32,
    pub hauteur: u32,
    pub images: Vec<RectPx>,
    pub cadres: Vec<RectPx>,
}

fn peinture(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p
}

impl Plan {
    fn calculer(extraits: &[Extrait<'_>], mode: Disposition, espace: u32) -> Option<Self> {
        let n = extraits.len();
        if !(1..=MAX_PIECES).contains(&n) || espace > 160 {
            return None;
        }
        let colonnes = match mode {
            Disposition::Colonne | Disposition::Libre => 1,
            Disposition::Ligne => n,
            Disposition::Grille => (n as f32).sqrt().ceil() as usize,
        };
        let mut cadres = Vec::new();
        let mut images = Vec::new();
        let mut largeurs = vec![0; colonnes];
        let mut hauteurs = vec![0; n.div_ceil(colonnes)];
        for (i, e) in extraits.iter().enumerate() {
            let s = e.style;
            if !(10..=300).contains(&s.taille)
                || s.bord > 16
                || s.position.iter().any(|&v| v > COTE)
                || e.legende.chars().count() > 100
                || e.legende.chars().any(char::is_control)
            {
                return None;
            }
            let dimension = |v: u32| {
                v.checked_mul(s.taille)?
                    .checked_add(50)
                    .map(|d| (d / 100).max(1))
            };
            let (l, h) = (dimension(e.image.largeur())?, dimension(e.image.hauteur())?);
            let (tl, th) = if e.legende.trim().is_empty() {
                (0, 0)
            } else {
                let (l, h) = mettre_en_page(e.legende, Graisse::Normale)
                    .ok()?
                    .dimensions(16.);
                (l.ceil() as u32 + 4, h.ceil() as u32 + 10)
            };
            let largeur = (l + 2 * s.bord).max(tl);
            let hauteur = h + 2 * s.bord + th + if s.ombre { 8 } else { 0 };
            if largeur > COTE || hauteur > COTE {
                return None;
            }
            largeurs[i % colonnes] = largeurs[i % colonnes].max(largeur);
            hauteurs[i / colonnes] = hauteurs[i / colonnes].max(hauteur);
            cadres.push(RectPx {
                x: 0,
                y: 0,
                largeur,
                hauteur,
            });
            images.push(RectPx {
                x: (largeur - l) / 2,
                y: s.bord,
                largeur: l,
                hauteur: h,
            });
        }
        let (mut largeur, mut hauteur) = (0, 0);
        for (i, r) in cadres.iter_mut().enumerate() {
            let [x, y] = if mode == Disposition::Libre {
                extraits[i].style.position
            } else {
                let col = i % colonnes;
                let ligne = i / colonnes;
                [
                    largeurs[..col].iter().sum::<u32>()
                        + col as u32 * espace
                        + (largeurs[col] - r.largeur) / 2,
                    hauteurs[..ligne].iter().sum::<u32>() + ligne as u32 * espace,
                ]
            };
            r.x = x + espace;
            r.y = y + espace;
            images[i].x += r.x;
            images[i].y += r.y;
            largeur = largeur.max(r.x + r.largeur + espace);
            hauteur = hauteur.max(r.y + r.hauteur + espace);
        }
        if largeur > COTE || hauteur > COTE || u64::from(largeur) * u64::from(hauteur) > PIXELS {
            return None;
        }
        Some(Self {
            largeur,
            hauteur,
            images,
            cadres,
        })
    }

    /// Aligne bords et centres. Les positions et les repères incluent la marge.
    pub fn aligner(
        &self,
        indice: usize,
        mut position: [u32; 2],
        seuil: u32,
    ) -> ([u32; 2], [Option<u32>; 2]) {
        let mut guides = [None; 2];
        for axe in 0..2 {
            let dimension = |r: RectPx| if axe == 0 { r.largeur } else { r.hauteur };
            let d = dimension(self.cadres[indice]);
            let mut ecart = seuil;
            let depart = position[axe];
            for (j, &r) in self.cadres.iter().enumerate() {
                if j == indice {
                    continue;
                }
                let bord = if axe == 0 { r.x } else { r.y };
                let l = dimension(r);
                for (offset, refe) in [(0, 0), (d, l), (d / 2, l / 2), (0, l), (d, 0)] {
                    let Some(cible) = (bord + refe).checked_sub(offset) else {
                        continue;
                    };
                    let delta = cible.abs_diff(depart);
                    if delta < ecart || (delta == ecart && guides[axe].is_none()) {
                        ecart = delta;
                        position[axe] = cible;
                        guides[axe] = Some(bord + refe);
                    }
                }
            }
        }
        (position, guides)
    }
}

/// Refuse les dimensions excessives avant d'allouer la surface.
pub fn composer(
    extraits: &[Extrait<'_>],
    mode: Disposition,
    espace: u32,
) -> Option<(Plan, ImageRvba)> {
    let plan = Plan::calculer(extraits, mode, espace)?;
    let mut toile = Pixmap::new(plan.largeur, plan.hauteur)?;
    toile.fill(tiny_skia::Color::from_rgba8(247, 249, 252, 255));
    for (i, e) in extraits.iter().enumerate() {
        let r = plan.images[i];
        let b = e.style.bord;
        let x = (r.x - b) as f32;
        let y = (r.y - b) as f32;
        let l = (r.largeur + 2 * b) as f32;
        let h = (r.hauteur + 2 * b) as f32;
        if e.style.ombre {
            for j in 0..8 {
                let v = j as f32 / 2.;
                toile.fill_rect(
                    Rect::from_xywh(x - v, y + 4. - v, l + 2. * v, h + 2. * v)?,
                    &peinture([18, 30, 50, 8]),
                    Transform::identity(),
                    None,
                );
            }
        }
        if b > 0 {
            toile.fill_rect(
                Rect::from_xywh(x, y, l, h)?,
                &peinture([64, 81, 104, 255]),
                Transform::identity(),
                None,
            );
        }
        let image = rendu::vers_toile(e.image).ok()?;
        let p = PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        };
        toile.draw_pixmap(
            0,
            0,
            image.as_ref(),
            &p,
            Transform::from_row(
                r.largeur as f32 / image.width() as f32,
                0.,
                0.,
                r.hauteur as f32 / image.height() as f32,
                r.x as f32,
                r.y as f32,
            ),
            None,
        );
        if !e.legende.trim().is_empty() {
            let texte = mettre_en_page(e.legende, Graisse::Normale).ok()?;
            let z = plan.cadres[i];
            let tx = z.x as f32 + (z.largeur as f32 - texte.dimensions(16.).0) / 2.;
            let ty = y + h + if e.style.ombre { 16. } else { 8. };
            let chemin = texte.chemin(Point::new(tx, ty), 16.).ok()??;
            toile.fill_path(
                &chemin,
                &peinture([29, 43, 62, 255]),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    // Le fond opaque rend les octets prémultipliés identiques au RGBA.
    let image = ImageRvba::new(plan.largeur, plan.hauteur, toile.take()).ok()?;
    Some((plan, image))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source() -> ImageRvba {
        ImageRvba::new(60, 40, [222, 17, 42, 255].repeat(2400)).unwrap()
    }
    fn extrait(image: &ImageRvba) -> Extrait<'_> {
        Extrait {
            image,
            style: Style {
                bord: 0,
                ..Default::default()
            },
            legende: "",
        }
    }
    #[test]
    fn dispositions_dimensions_et_pixel_de_la_deuxieme_piece() {
        let im = source();
        for (mode, dim, pos) in [
            (Disposition::Colonne, [80, 160], [10, 60]),
            (Disposition::Ligne, [220, 60], [80, 10]),
            (Disposition::Grille, [150, 110], [80, 10]),
            (Disposition::Libre, [141, 111], [71, 61]),
        ] {
            let mut pieces = [extrait(&im), extrait(&im), extrait(&im)];
            pieces[1].style.position = [61, 51];
            let (plan, r) = composer(&pieces, mode, 10).unwrap();
            assert_eq!([r.largeur(), r.hauteur()], dim);
            let z = plan.images[1];
            assert_eq!([z.x, z.y], pos);
            assert_eq!(r.pixel(z.x + 2, z.y + 2), [222, 17, 42, 255]);
            assert_eq!(r.pixel(0, 0), [247, 249, 252, 255]);
        }
    }
    #[test]
    fn repere_sur_un_voisin_et_absence_de_saut_loin_des_bords() {
        let im = source();
        let p = Plan::calculer(&[extrait(&im), extrait(&im)], Disposition::Ligne, 10).unwrap();
        assert_eq!(p.aligner(1, [73, 13], 4), ([70, 10], [Some(70), Some(10)]));
        assert_eq!(p.aligner(1, [99, 64], 4), ([99, 64], [None, None]));
    }
    #[test]
    fn taille_ombre_bord_et_legende_reservent_leur_place() {
        let im = source();
        let mut e = extrait(&im);
        e.style = Style {
            taille: 50,
            bord: 4,
            ombre: true,
            ..Default::default()
        };
        e.legende = "Crédit reçu";
        let (p, r) = composer(&[e], Disposition::Grille, 10).unwrap();
        assert_eq!(p.images[0].largeur, 30);
        assert!(p.cadres[0].largeur > 38);
        assert!(p.cadres[0].hauteur > 48);
        assert_eq!(r.pixel(p.images[0].x - 2, 19), [64, 81, 104, 255]);
    }
    #[test]
    fn refuse_avant_allocation() {
        let im = source();
        assert!(composer(&[], Disposition::Ligne, 0).is_none());
        for v in [u32::MAX, 9000] {
            let mut e = extrait(&im);
            e.style.position = [v, v];
            assert!(composer(&[e], Disposition::Libre, 1).is_none());
        }
    }
}
