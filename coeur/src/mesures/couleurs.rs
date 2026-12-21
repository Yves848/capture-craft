use super::*;
use std::collections::{BTreeMap, HashSet};
pub fn ecart(a: Couleur, b: Couleur) -> u8 {
    [
        a.r.abs_diff(b.r),
        a.v.abs_diff(b.v),
        a.b.abs_diff(b.b),
        a.a.abs_diff(b.a),
    ]
    .into_iter()
    .max()
    .unwrap()
}
fn melanger(a: Couleur, b: Couleur, t: f64) -> Couleur {
    let f = |i: u8, j: u8| (i as f64 * (1. - t) + j as f64 * t).round() as u8;
    Couleur {
        r: f(a.r, b.r),
        v: f(a.v, b.v),
        b: f(a.b, b.b),
        a: f(a.a, b.a),
    }
}
pub fn notations(c: Couleur) -> [String; 3] {
    let Couleur { r, v, b, a } = c;
    let [x, y, z] = [r, v, b].map(|i| i as f64 / 255.);
    let max = x.max(y).max(z);
    let min = x.min(y).min(z);
    let l = (max + min) * 0.5;
    let d = max - min;
    let (h, s) = if d == 0. {
        (0., 0.)
    } else {
        let teinte = if max == x {
            ((y - z) / d).rem_euclid(6.)
        } else if max == y {
            (z - x) / d + 2.
        } else {
            (x - y) / d + 4.
        };
        (60. * teinte, d / (1. - (2. * l - 1.).abs()))
    };
    let alpha = if a == 255 {
        String::new()
    } else {
        format!(" / {:.4}", a as f64 / 255.)
    };
    [
        c.to_string(),
        format!("rgb({r} {v} {b}{alpha})"),
        format!("hsl({h:.2} {:.2}% {:.2}%{alpha})", 100. * s, 100. * l),
    ]
}
#[derive(Clone, Debug)]
pub struct Nuance {
    pub nom: String,
    pub couleur: Couleur,
}
pub fn identifiant(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 56
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
pub fn exporter(p: &[Nuance]) -> Option<(String, String)> {
    let mut vus = HashSet::new();
    if p.is_empty()
        || p.iter()
            .any(|n| !identifiant(&n.nom) || !vus.insert(n.nom.to_lowercase()))
    {
        return None;
    }
    let mut css = String::from(":root {\n");
    let mut valeurs = vec![];
    for n in p {
        css.push_str(&format!("  --{}: {};\n", n.nom, n.couleur));
        let [hex, rgb, hsl] = notations(n.couleur);
        valeurs.push(serde_json::json!({"nom":n.nom,"hex":hex,"rgb":rgb,"hsl":hsl}))
    }
    css.push_str("}\n");
    let json = serde_json::json!({"format":"capture-craft/palette","version":1,"espace":"sRGB","couleurs":valeurs});
    Some((css, serde_json::to_string_pretty(&json).ok()?))
}
#[derive(Default)]
struct Cumul {
    n: u64,
    v: [u64; 4],
}
impl Cumul {
    fn ajouter(&mut self, c: Couleur) {
        self.n += 1;
        for (s, v) in self.v.iter_mut().zip([c.r, c.v, c.b, c.a]) {
            *s += v as u64
        }
    }
    fn couleur(&self) -> Option<Couleur> {
        if self.n == 0 {
            return None;
        }
        let [r, v, b, a] = self.v.map(|x| ((x + self.n / 2) / self.n) as u8);
        Some(Couleur { r, v, b, a })
    }
}
#[derive(Clone, Debug)]
pub struct Echantillon {
    pub zone: RectPx,
    pub n: u64,
    pub moyenne: Couleur,
    pub palette: Vec<Couleur>,
}
impl Observation {
    pub fn prelever(&self, r: RectPx) -> Option<Echantillon> {
        let z = self.zone;
        let mut total = Cumul::default();
        let mut groupes = BTreeMap::<[u8; 4], Cumul>::new();
        let x = r.x.max(z.x);
        let y = r.y.max(z.y);
        let x1 = r.x.saturating_add(r.largeur).min(z.x + z.largeur);
        let y1 = r.y.saturating_add(r.hauteur).min(z.y + z.hauteur);
        if x >= x1 || y >= y1 {
            return None;
        }
        for j in y..y1 {
            for i in x..x1 {
                if let Some(c) = self.pixel([i, j]) {
                    total.ajouter(c);
                    groupes
                        .entry([c.r / 24, c.v / 24, c.b / 24, c.a / 32])
                        .or_default()
                        .ajouter(c);
                }
            }
        }
        let mut groupes: Vec<_> = groupes.into_values().collect();
        groupes.sort_by_key(|e| std::cmp::Reverse(e.n));
        let mut palette = vec![];
        for c in groupes.iter().filter_map(Cumul::couleur) {
            if palette.iter().all(|p| ecart(*p, c) > 20) {
                palette.push(c)
            }
            if palette.len() == 12 {
                break;
            }
        }
        Some(Echantillon {
            zone: RectPx {
                x,
                y,
                largeur: x1 - x,
                hauteur: y1 - y,
            },
            moyenne: total.couleur()?,
            n: total.n,
            palette,
        })
    }
    pub fn degrade(&self, z: RectPx) -> Option<Degrade> {
        if !self.visible(z) || z.largeur < 2 || z.hauteur < 2 {
            return None;
        }
        let coins = [
            [z.x, z.y],
            [z.x + z.largeur - 1, z.y],
            [z.x, z.y + z.hauteur - 1],
            [z.x + z.largeur - 1, z.y + z.hauteur - 1],
        ];
        let [Some(a), Some(b), Some(c), Some(d)] = coins.map(|p| self.pixel(p)) else {
            return None;
        };
        let m = |x, y| melanger(x, y, 0.5);
        let mut meilleur = None;
        for (angle, de, a) in [
            (90., m(a, c), m(b, d)),
            (180., m(a, b), m(c, d)),
            (135., a, d),
            (45., c, b),
        ] {
            let mut g = Degrade {
                angle,
                de,
                a,
                erreur: 0,
            };
            for j in 0..=12 {
                for i in 0..=12 {
                    let x = (z.largeur - 1) as u64 * i / 12;
                    let y = (z.hauteur - 1) as u64 * j / 12;
                    let v = self.pixel([z.x + x as u32, z.y + y as u32])?;
                    g.erreur = g.erreur.max(ecart(
                        v,
                        g.point(
                            x as f64 / (z.largeur - 1) as f64,
                            y as f64 / (z.hauteur - 1) as f64,
                        ),
                    ));
                }
            }
            if meilleur.is_none_or(|o: Degrade| g.erreur < o.erreur) {
                meilleur = Some(g)
            }
        }
        meilleur
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Degrade {
    pub angle: f64,
    pub de: Couleur,
    pub a: Couleur,
    pub erreur: u8,
}
impl Degrade {
    pub fn point(&self, x: f64, y: f64) -> Couleur {
        let (u, v) = self.angle.to_radians().sin_cos();
        melanger(
            self.de,
            self.a,
            (0.5 + ((x - 0.5) * u - (y - 0.5) * v) / (u.abs() + v.abs())).clamp(0., 1.),
        )
    }
    pub fn css(&self) -> String {
        format!(
            "linear-gradient({:.1}deg, {}, {})",
            self.angle, self.de, self.a
        )
    }
}
fn lineaire(v: u8) -> f64 {
    let x = f64::from(v) / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn luminance(c: Couleur) -> f64 {
    0.2126 * lineaire(c.r) + 0.7152 * lineaire(c.v) + 0.0722 * lineaire(c.b)
}
pub fn contraste(a: Couleur, b: Couleur) -> Option<f64> {
    if !a.est_opaque() || !b.est_opaque() {
        return None;
    }
    let (x, y) = (luminance(a), luminance(b));
    Some((x.max(y) + 0.05) / (x.min(y) + 0.05))
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Usage {
    Texte,
    Grand,
    Objet,
}
impl Usage {
    pub fn seuil(self, aaa: bool) -> Option<f64> {
        match (self, aaa) {
            (Self::Texte, true) => Some(7.),
            (Self::Texte, false) | (Self::Grand, true) => Some(4.5),
            (Self::Grand | Self::Objet, false) => Some(3.),
            (Self::Objet, true) => None,
        }
    }
    pub fn satisfait(self, ratio: f64, aaa: bool) -> Option<bool> {
        self.seuil(aaa).map(|s| ratio >= s)
    }
}
pub fn corriger(c: Couleur, fond: Couleur, seuil: f64) -> Option<(Couleur, f64)> {
    for i in 0..=255 {
        for b in [0, 255] {
            let v = melanger(c, Couleur::opaque(b, b, b), f64::from(i) / 255.);
            let rapport = contraste(v, fond)?;
            if rapport >= seuil {
                return Some((v, rapport));
            }
        }
    }
    None
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vision {
    Original,
    Protanopie,
    Deuteranopie,
    Tritanopie,
}
impl Vision {
    /// Modèle de Machado, Oliveira et Fernandes (2009), sévérité 1,
    /// appliqué aux composantes linéaires avant retour en sRGB.
    pub fn simuler(self, c: Couleur) -> Couleur {
        let matrice = match self {
            Self::Original => return c,
            Self::Protanopie => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Self::Deuteranopie => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Self::Tritanopie => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
        };
        let [r, v, b] = [c.r, c.v, c.b].map(lineaire);
        let [r, v, b] = matrice.map(|[x, y, z]| {
            let s = (x * r + y * v + z * b).clamp(0., 1.);
            let f = if s <= 0.0031308 {
                12.92 * s
            } else {
                1.055 * s.powf(1. / 2.4) - 0.055
            };
            (255. * f).round() as u8
        });
        Couleur { r, v, b, a: c.a }
    }
    pub fn image(self, image: &ImageRvba) -> ImageRvba {
        let mut p = image.octets().to_vec();
        for v in p.chunks_exact_mut(4) {
            let c = self.simuler(Couleur {
                r: v[0],
                v: v[1],
                b: v[2],
                a: v[3],
            });
            v.copy_from_slice(&[c.r, c.v, c.b, c.a]);
        }
        ImageRvba::new(image.largeur(), image.hauteur(), p).expect("dimensions déjà validées")
    }
}
