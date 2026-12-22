use super::*;
use crate::{Graisse, Point, texte};
use tiny_skia::{Color, FillRule, Paint, Pixmap, Transform};

impl Raccord {
    pub(super) fn epaisseur(self) -> u32 {
        match self {
            Self::Invisible => 0,
            Self::Droit | Self::Pointille => 5,
            Self::Ondule | Self::Dechire => 11,
            Self::Legende => 24,
        }
    }
    fn dessiner(
        self,
        largeur: u32,
        b: Bande,
        origine: u32,
        espace: (u32, u32),
    ) -> Result<Pixmap, Refus> {
        let h = self.epaisseur();
        let mut p = Pixmap::new(largeur, h).ok_or(Refus::Limite)?;
        p.fill(Color::from_rgba8(241, 246, 250, 255));
        let encre = Color::from_rgba8(34, 63, 88, 255);
        for x in 0..largeur {
            let milieu = match self {
                Self::Ondule => (5. + 3. * (x as f32 * 0.32).sin()).round() as u32,
                Self::Dechire => [4, 3, 2, 4, 5, 7, 6, 8, 7, 4, 2, 3, 5, 6, 5][x as usize % 15],
                Self::Pointille if x % 8 >= 4 => continue,
                Self::Legende => 1,
                _ => h / 2,
            };
            p.pixels_mut()[(milieu * largeur + x) as usize] = encre.premultiply().to_color_u8();
            if self == Self::Legende {
                p.pixels_mut()[((h - 2) * largeur + x) as usize] =
                    encre.premultiply().to_color_u8();
            }
        }
        if self == Self::Legende {
            let axe = if b.axe == Axe::Lignes { "y" } else { "x" };
            let legende = format!(
                "…  {axe} [{} – {}[ px  …",
                b.debut + origine,
                b.fin + origine
            );
            let page =
                texte::mettre_en_page(&legende, Graisse::Grasse).map_err(|_| Refus::Format)?;
            let taille = 12f32.min(12. * espace.1 as f32 / page.dimensions(12.).0);
            let (w, h) = page.dimensions(taille);
            let pos = Point::new(espace.0 as f32 + (espace.1 as f32 - w) / 2., (24. - h) / 2.);
            if let Some(chemin) = page.chemin(pos, taille).map_err(|_| Refus::Format)? {
                let mut peinture = Paint::default();
                peinture.set_color(encre);
                p.fill_path(
                    &chemin,
                    &peinture,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
        Ok(p)
    }
}
impl Prise {
    pub fn exporter(&self, e: &Extrait) -> Result<ImageRvba, Refus> {
        if e.revoir {
            return Err(Refus::Revoir);
        }
        if e.plan.coupes(self.source.zone())?.is_empty() {
            return Err(Refus::Vide);
        }
        self.rendre(&e.plan)
    }
    pub fn rendre(&self, plan: &Plan) -> Result<ImageRvba, Refus> {
        let b = self.bilan(plan)?;
        if b.loupes {
            return Err(Refus::Loupe);
        }
        let src = self.image(plan);
        let style = plan.style();
        let ep = style.epaisseur();
        let w = b.largeur as usize;
        let mut sortie = vec![0; 4 * w * b.hauteur as usize];
        // Copier seulement les rectangles conservés. Les raccords ont leur
        // propre fond opaque et n'échantillonnent aucun pixel voisin.
        let lignes = inverse(Axe::Lignes, src.hauteur(), &b.coupes);
        let colonnes = inverse(Axe::Colonnes, src.largeur(), &b.coupes);
        let mut y = 0;
        for l in &lignes {
            if l.debut > 0 {
                y += ep
            }
            for sy in l.debut..l.fin {
                let mut x = 0;
                for c in &colonnes {
                    if c.debut > 0 {
                        x += ep
                    }
                    let n = (c.fin - c.debut) as usize * 4;
                    let a = (sy as usize * src.largeur() as usize + c.debut as usize) * 4;
                    let i = (y as usize * w + x as usize) * 4;
                    sortie[i..i + n].copy_from_slice(&src.octets()[a..a + n]);
                    x += c.fin - c.debut;
                }
                y += 1;
            }
        }
        if ep > 0 {
            for axe in AXES {
                let mut retire = 0;
                let mut ajoute = 0;
                let longueur = if axe == Axe::Lignes {
                    b.largeur
                } else {
                    b.hauteur
                };
                // Une colonne de raccord ne doit pas recouvrir une légende
                // horizontale. Choisir le plus long segment resté intact.
                let mut espace = (0, 0);
                let mut position = 0;
                for c in if axe == Axe::Lignes {
                    &colonnes
                } else {
                    &lignes
                } {
                    if c.debut > 0 {
                        position += ep
                    }
                    let n = c.fin - c.debut;
                    if n > espace.1 {
                        espace = (position, n)
                    }
                    position += n;
                }
                for &c in b.coupes.iter().filter(|c| c.axe == axe) {
                    let pos = c.debut - retire + ajoute;
                    let marque = style.dessiner(longueur, c, axe.origine(self.original), espace)?;
                    for j in 0..ep {
                        for i in 0..longueur {
                            let (x, y) = if axe == Axe::Lignes {
                                (i, pos + j)
                            } else {
                                (pos + ep - 1 - j, i)
                            };
                            let k = 4 * (y * w as u32 + x) as usize;
                            let a = 4 * (j * longueur + i) as usize;
                            sortie[k..k + 4].copy_from_slice(&marque.data()[a..a + 4]);
                        }
                    }
                    retire += c.fin - c.debut;
                    ajoute += ep;
                }
            }
        }
        for pixel in sortie.as_chunks_mut::<4>().0 {
            if pixel[3] == 0 {
                pixel.fill(0)
            }
        }
        Ok(ImageRvba::new(b.largeur, b.hauteur, sortie)
            .map_err(|_| Refus::Limite)?
            .avec_densite(src.densite()))
    }
}
