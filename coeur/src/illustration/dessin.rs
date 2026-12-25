//! La même liste de primitives alimente les deux sorties. Le SVG ne peut
//! émettre que des nombres, des couleurs opaques et deux balises géométriques.
use super::*;
use crate::{GenreMasque, ZoneMasque};
use std::fmt::Write;
use tiny_skia::Pixmap;

#[derive(Clone, Copy)]
struct Primitive {
    z: RectPx,
    c: Couleur,
    rayon: u32,
    ellipse: bool,
}
impl Primitive {
    fn rectangle(z: RectPx, c: Couleur) -> Self {
        Self {
            z,
            c,
            rayon: 0,
            ellipse: false,
        }
    }
    fn peindre(self, toile: &mut Pixmap) {
        let z = self.z;
        let n = toile.width() as usize;
        let (l, h) = (z.largeur as f64, z.hauteur as f64);
        let r = self.rayon as f64;
        let c = self.c;
        let data = toile.data_mut();
        for y in 0..z.hauteur {
            let dy = y as f64 + 0.5;
            let marge = if self.ellipse {
                l * 0.5 * (1. - (1. - (dy * 2. / h - 1.).powi(2)).max(0.).sqrt())
            } else {
                let b = (r - dy.min(h - dy)).max(0.);
                r - (r * r - b * b).max(0.).sqrt()
            };
            let bord = (marge.round() as u32).min(z.largeur / 2);
            let debut = 4 * ((z.y + y) as usize * n + (z.x + bord) as usize);
            let fin = debut + 4 * (z.largeur - 2 * bord) as usize;
            for pixel in data[debut..fin].chunks_exact_mut(4) {
                pixel.copy_from_slice(&[c.r, c.v, c.b, 255]);
            }
        }
    }
    fn svg(self, sortie: &mut String, zone: RectPx) {
        let z = self.z;
        let (x, y, w, h) = (z.x - zone.x, z.y - zone.y, z.largeur, z.hauteur);
        if self.ellipse {
            let (rx, ry) = (w as f64 / 2., h as f64 / 2.);
            writeln!(
                sortie,
                r#"<ellipse cx="{}" cy="{}" rx="{rx}" ry="{ry}" fill="{}"/>"#,
                x as f64 + rx,
                y as f64 + ry,
                self.c
            )
            .unwrap();
        } else {
            writeln!(
                sortie,
                r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{}" fill="{}"/>"#,
                self.rayon, self.c
            )
            .unwrap();
        }
    }
}
impl Illustration {
    fn primitives(&self, d: &Document, mut tracer: impl FnMut(Primitive)) {
        let papier = self.style.palette[0];
        let coupe = d.zone_gardee();
        let protections: Vec<_> = masques(d).collect();
        if self.autonome {
            tracer(Primitive::rectangle(coupe, papier));
        }
        for o in &self.objets {
            let z = o.cadre;
            // Sur la capture, le détail gardé se voit. Le papier uni n'en a pas : la forme le
            // représente, sinon l'annotation qui le désigne montre du vide.
            if (o.conserve && !self.autonome)
                || !touche(coupe, z)
                || (self.autonome
                    && (!contient(coupe, z) || protections.iter().any(|m| touche(*m, z))))
            {
                continue;
            }
            let c = self.style.palette[o.couleur];
            let mut forme = Primitive::rectangle(z, c);
            let (w, h) = (z.largeur, z.hauteur);
            // Les coins d'un pictogramme ou d'une barre ne doivent pas
            // laisser réapparaître les lettres remplacées.
            if !self.autonome && o.forme != Forme::Aplat {
                tracer(Primitive::rectangle(z, papier));
            }
            match o.forme {
                Forme::Barre => {
                    forme.z.y += h / 4;
                    forme.z.hauteur = h - 2 * (h / 4);
                    forme.rayon = w.min(forme.z.hauteur) / 2;
                }
                Forme::Aplat => {}
                Forme::Arrondi => forme.rayon = w.min(h) / 5,
                Forme::Disque => forme.ellipse = true,
                Forme::Image | Forme::Plus => {
                    forme.rayon = w.min(h) / 6;
                    tracer(forme);
                    if w >= 8 && h >= 8 {
                        let contrast = c.encre_lisible();
                        let petit = |x, y, l, k| {
                            Primitive::rectangle(
                                RectPx {
                                    x: z.x + x,
                                    y: z.y + y,
                                    largeur: l,
                                    hauteur: k,
                                },
                                contrast,
                            )
                        };
                        if o.forme == Forme::Plus {
                            tracer(petit(w / 4, h / 2 - h / 16, w / 2, (h / 8).max(1)));
                            tracer(petit(w / 2 - w / 16, h / 4, (w / 8).max(1), h / 2));
                        } else {
                            let mut soleil = petit(w / 5, h / 5, w / 5, h / 5);
                            soleil.ellipse = true;
                            tracer(soleil);
                            tracer(petit(w / 5, 3 * h / 5, 3 * w / 5, h / 5));
                        }
                    }
                    continue;
                }
            }
            tracer(forme);
        }
    }
    pub(crate) fn peindre(&self, toile: &mut Pixmap, d: &Document) {
        self.primitives(d, |p| p.peindre(toile));
    }
}

/// Ce qui empêche d'écrire un document en SVG. L'auteur doit savoir quoi retirer.
#[derive(Clone, Debug, PartialEq)]
pub enum RefusSvg {
    /// Le document lui-même est refusé, et pourquoi.
    Document(String),
    /// Rien à dessiner, ou un dessin posé sur la capture.
    SansPapierUni,
    NonValidee,
    Cadre,
    Cotes,
    /// Seul un masque en aplat rectangulaire se représente.
    Annotation(Annotation),
}

/// Tout ce qui s'oppose au SVG, et pas seulement le premier obstacle.
pub fn refus_svg(d: &Document) -> Vec<RefusSvg> {
    if let Err(e) = d.valider() {
        return vec![RefusSvg::Document(e.to_string())];
    }
    let mut refus = vec![];
    match &d.illustration {
        Some(i) if i.autonome => {
            if !i.validee(d) {
                refus.push(RefusSvg::NonValidee);
            }
        }
        _ => refus.push(RefusSvg::SansPapierUni),
    }
    if d.cadre.is_some() {
        refus.push(RefusSvg::Cadre);
    }
    if !d.cotes.is_empty() {
        refus.push(RefusSvg::Cotes);
    }
    let representable = |a: &Annotation| {
        matches!(
            a,
            Annotation::Masque {
                zone: ZoneMasque::Rectangle(_),
                motif: GenreMasque::Aplat { .. },
            }
        )
    };
    refus.extend(
        d.pile_visible()
            .filter(|a| !representable(a))
            .cloned()
            .map(RefusSvg::Annotation),
    );
    refus
}

pub fn svg(d: &Document) -> Result<String, Vec<RefusSvg>> {
    let refus = refus_svg(d);
    let Some(i) = d.illustration.as_ref().filter(|_| refus.is_empty()) else {
        return Err(refus);
    };
    let zone = d.zone_gardee();
    let mut sortie = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">
"#,
        zone.largeur, zone.hauteur, zone.largeur, zone.hauteur
    );
    i.primitives(d, |p| p.svg(&mut sortie, zone));
    for a in d.pile_visible() {
        let Annotation::Masque {
            zone: ZoneMasque::Rectangle(z),
            motif: GenreMasque::Aplat { couleur },
        } = a
        else {
            return Err(vec![RefusSvg::Annotation(a.clone())]);
        };
        if touche(*z, zone) {
            let x = z.x.max(zone.x);
            let y = z.y.max(zone.y);
            let w = (zone.x + zone.largeur).min(z.x.saturating_add(z.largeur)) - x;
            let h = (zone.y + zone.hauteur).min(z.y.saturating_add(z.hauteur)) - y;
            Primitive::rectangle(
                RectPx {
                    x,
                    y,
                    largeur: w,
                    hauteur: h,
                },
                *couleur,
            )
            .svg(&mut sortie, zone);
        }
    }
    sortie.push_str("</svg>\n");
    Ok(sortie)
}
