//! Ce qu'un libellé laisse deviner de lui-même : sa taille, sa graisse, son encre, son
//! alignement et sa ligne de base. L'encre se mesure à part de ce qui l'entoure, et les
//! métriques d'Inter la ramènent à une taille. C'est une estimation : tout reste réglable.
use super::dessin::{Pixel, distance};
use super::*;
use crate::{Point, texte::mettre_en_page};

/// L'écart de couleur, de 0 à 765, à partir duquel un pixel n'est plus le fond.
const ECART: u32 = 48;
/// Au-delà, un trait est gras : sa largeur, en cadratins. Celui d'Inter fait 0,10 en
/// normal et 0,16 en gras.
const GRAS: f32 = 0.128;

/// Les écarts au fond dans la sélection, sans ce qui n'est pas du texte.
struct Encre {
    l: usize,
    h: usize,
    /// De 0, le fond, à 1, le plus contrasté.
    parts: Vec<f32>,
}

/// Une ligne de texte dans la sélection, au pixel près et moins : le haut de l'encre, sa
/// ligne de base et son bas, puis ses côtés.
struct Ligne {
    haut: f32,
    base: f32,
    bas: f32,
    gauche: f32,
    droite: f32,
}

impl Encre {
    fn part(&self, x: usize, y: usize) -> f32 {
        self.parts[y * self.l + x]
    }

    /// La première ligne parmi les plus hautes : un accent détaché rejoint ses lettres, un
    /// point isolé ne compte pas.
    fn ligne(&self) -> Option<Ligne> {
        let force: Vec<f32> = (0..self.h)
            .map(|y| (0..self.l).map(|x| self.part(x, y)).fold(0., f32::max))
            .collect();
        let mut blocs: Vec<[usize; 2]> = vec![];
        for (y, _) in force.iter().enumerate().filter(|(_, f)| **f > 0.2) {
            match blocs.last_mut() {
                Some(b) if y - b[1] <= 1 + (b[1] - b[0]) / 6 => b[1] = y + 1,
                _ => blocs.push([y, y + 1]),
            }
        }
        let haute = blocs.iter().map(|b| b[1] - b[0]).max()?;
        let [y0, y1] = *blocs.iter().find(|b| (b[1] - b[0]) * 5 >= haute * 4)?;
        // Un bord à demi couvert ne vaut qu'une part de pixel.
        let haut = y0 as f32 + 1. - force[y0];
        let bas = (y1 - 1) as f32 + force[y1 - 1];
        // La ligne de base : là où l'encre tombe d'un coup, sous les barres des « e ». Avec
        // des descendantes, elle est aux trois quarts de la hauteur ; sans elles, tout en bas.
        let encre = |y: usize| (0..self.l).map(|x| self.part(x, y)).sum::<f32>();
        let base = (y0 + (y1 - y0) * 17 / 25..y1)
            .map(|y| (y, encre(y) - if y + 1 < y1 { encre(y + 1) } else { 0. }))
            .max_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        let colonne = |x: usize| (y0..y1).map(|y| self.part(x, y)).fold(0., f32::max);
        let gauche = (0..self.l).find(|x| colonne(*x) > 0.2)?;
        let droite = (0..self.l).rev().find(|x| colonne(*x) > 0.2)?;
        Some(Ligne {
            haut,
            base: if base + 1 == y1 {
                bas
            } else {
                (base + 1) as f32
            },
            bas,
            gauche: gauche as f32 + 1. - colonne(gauche),
            droite: droite as f32 + colonne(droite),
        })
    }

    /// La largeur ordinaire d'un trait, prise en travers de chaque lettre.
    fn trait_moyen(&self, ligne: &Ligne) -> f32 {
        let mut traits = vec![];
        for y in ligne.haut as usize..(ligne.base.ceil() as usize).min(self.h) {
            let mut cours = 0.;
            for x in 0..=self.l {
                let part = if x < self.l { self.part(x, y) } else { 0. };
                if part > 0.04 {
                    cours += part
                } else if cours > 0. {
                    if cours > 0.5 {
                        traits.push(cours)
                    }
                    cours = 0.
                }
            }
        }
        traits.sort_by(f32::total_cmp);
        // Un trait horizontal est long, et rare : la médiane l'ignore.
        traits.get(traits.len() * 2 / 5).copied().unwrap_or(0.)
    }
}

/// Du haut d'un texte inconnu à sa ligne de base, en cadratins : entre une capitale, à 0,73,
/// et un « l » ou un accent, à 0,76 et plus.
const ASCENDANTE: f32 = 0.738;

/// Le haut, la base et les côtés d'un texte d'Inter, en cadratins depuis le coin de sa ligne.
fn metriques(texte: &str, graisse: Graisse) -> Option<[f32; 4]> {
    let t = mettre_en_page(texte, graisse).ok()?;
    let b = t.chemin(Point::new(0., 0.), 100.).ok()??.bounds();
    Some([b.top(), b.bottom(), b.left(), b.right()].map(|n| n / 100.))
}

impl Scene {
    /// Le fond de la sélection : sa couleur la plus répandue.
    fn fond_dominant(&self, z: RectPx) -> Option<Pixel> {
        let mut paniers = std::collections::BTreeMap::<[u8; 3], (u32, Pixel)>::new();
        for y in z.y..z.y + z.hauteur {
            for x in z.x..z.x + z.largeur {
                let p = self.lire(x, y)?;
                let n = paniers
                    .entry([p[0] >> 3, p[1] >> 3, p[2] >> 3])
                    .or_insert((0, p));
                n.0 += 1;
            }
        }
        paniers.into_values().max_by_key(|n| n.0).map(|n| n.1)
    }

    /// L'encre de la sélection, et la partie de celle-ci que son fond occupe quand elle
    /// déborde d'un composant. Un bouton pris en entier montre son bord, et la page dans ses
    /// coins : ce n'est pas du texte.
    fn encre(&self, z: RectPx, fond: Pixel) -> (Encre, Option<RectPx>, Option<Pixel>) {
        let (l, h) = (z.largeur as usize, z.hauteur as usize);
        let lire = |x: usize, y: usize| self.lire(z.x + x as u32, z.y + y as u32).unwrap_or(fond);
        let mut ecarts: Vec<u32> = (0..l * h)
            .map(|i| distance(fond, lire(i % l, i / l)))
            .collect();
        let mut vus = vec![false; l * h];
        let mut cadre = false;
        for (depart, coins) in [(0, 1), (l - 1, 2), ((h - 1) * l, 4), (h * l - 1, 8)] {
            if ecarts[depart] <= ECART || vus[depart] {
                continue;
            }
            let (mut pile, mut forme) = (vec![depart], vec![]);
            vus[depart] = true;
            let (mut touches, mut bas, mut large) = (coins, [h, 0], [l, 0]);
            while let Some(i) = pile.pop() {
                forme.push(i);
                let (x, y) = (i % l, i / l);
                bas = [bas[0].min(y), bas[1].max(y + 1)];
                large = [large[0].min(x), large[1].max(x + 1)];
                for (coin, signe) in [(0, 1), (l - 1, 2), ((h - 1) * l, 4), (h * l - 1, 8)] {
                    if i == coin {
                        touches |= signe
                    }
                }
                for v in y.saturating_sub(1)..(y + 2).min(h) {
                    for u in x.saturating_sub(1)..(x + 2).min(l) {
                        let j = v * l + u;
                        if ecarts[j] > ECART && !vus[j] {
                            vus[j] = true;
                            pile.push(j)
                        }
                    }
                }
            }
            // Une lettre serrée par la sélection en touche un ou deux coins, sur sa hauteur.
            let lettre = matches!(touches, 1 | 2 | 4 | 8 | 5 | 10)
                && (bas[1] - bas[0]) * 2 >= h
                && large[1] - large[0] > 1
                && (large[1] - large[0]) * 4 < l * 3;
            if !lettre {
                cadre = true;
                forme.into_iter().for_each(|i| ecarts[i] = 0);
            }
        }
        let interieur = cadre.then(|| {
            let dedans: Vec<usize> = (0..l * h)
                .filter(|&i| distance(fond, lire(i % l, i / l)) <= ECART)
                .collect();
            let bornes = |f: &dyn Fn(usize) -> usize| {
                let v = dedans.iter().map(|i| f(*i));
                (v.clone().min().unwrap_or(0), v.max().unwrap_or(0) + 1)
            };
            let ((x0, x1), (y0, y1)) = (bornes(&|i| i % l), bornes(&|i| i / l));
            RectPx {
                x: z.x + x0 as u32,
                y: z.y + y0 as u32,
                largeur: (x1 - x0) as u32,
                hauteur: (y1 - y0) as u32,
            }
        });
        let fort = (0..l * h).max_by_key(|i| ecarts[*i]).unwrap_or(0);
        let max = ecarts[fort];
        let couleur = (max > ECART).then(|| lire(fort % l, fort / l));
        let parts = ecarts
            .iter()
            .map(|e| *e as f32 / max.max(1) as f32)
            .collect();
        let encre = Encre { l, h, parts };
        (encre, interieur, couleur)
    }

    /// La place libre d'un côté d'une ligne de texte, jusqu'au premier trait, bord ou texte.
    fn marge(&self, z: RectPx, fond: Pixel, vers_la_gauche: bool) -> u32 {
        (1..)
            .take_while(|n| {
                let x = if vers_la_gauche {
                    z.x.checked_sub(*n)
                } else {
                    (z.x + z.largeur).checked_add(n - 1)
                };
                x.is_some_and(|x| {
                    (z.y..z.y + z.hauteur)
                        .all(|y| self.lire(x, y).is_some_and(|p| distance(fond, p) <= ECART))
                })
            })
            .count() as u32
    }

    /// Une retouche du libellé que `z` contient, réglée pour que le même texte retombe à sa
    /// place. `texte`, s'il a été reconnu, affine la mesure.
    pub fn estimer(&self, z: RectPx, texte: Option<&str>) -> Resultat<Operation> {
        if !self.libre(z) {
            return Err(Refus::Protection);
        }
        let mut o = Operation::nouvelle(Action::Libelle, z);
        let fond = self.fond_dominant(z).ok_or(Refus::Fond)?;
        let (encre, interieur, couleur) = self.encre(z, fond);
        let (Some(c), Some(ligne)) = (couleur, encre.ligne()) else {
            return Ok(o);
        };
        o.encre = Couleur::opaque(c[0], c[1], c[2]);
        if let Some(r) = interieur.filter(|r| self.libre(*r)) {
            // Le composant entier : son fond se repeint, celui de la page ne le remplace pas.
            o.source = r;
            o.destination = r;
            o.fond = Some(Couleur::opaque(fond[0], fond[1], fond[2]));
        }
        // Du haut des capitales à la ligne de base, ou toute l'encre d'un texte connu.
        let connu = texte
            .and_then(|t| t.lines().find(|l| !l.trim().is_empty()))
            .filter(|t| metriques(t.trim(), Graisse::Normale).is_some())
            .map(str::trim);
        let hauteur = if connu.is_some() {
            ligne.bas - ligne.haut
        } else {
            ligne.base - ligne.haut
        };
        let mesurer = |graisse| {
            let mut m = metriques(connu.unwrap_or("H"), graisse).ok_or(Refus::Libelle)?;
            if connu.is_none() {
                m[0] = m[1] - ASCENDANTE
            }
            Ok(m)
        };
        let taille = |[haut, bas, ..]: [f32; 4]| hauteur / (bas - haut);
        let normale = taille(mesurer(Graisse::Normale)?);
        if encre.trait_moyen(&ligne) > GRAS * normale {
            o.graisse = Graisse::Grasse
        }
        let m = mesurer(o.graisse)?;
        o.taille = (taille(m).round() as u32).clamp(6, 256);
        let em = o.taille as f32;

        let [gauche, droite] = [ligne.gauche, ligne.droite].map(|x| z.x as f32 + x);
        let x = [gauche as u32, droite.ceil() as u32];
        // Le lissage déborde d'un pixel : il n'est pas une limite.
        let bande = RectPx {
            x: x[0].saturating_sub(1),
            y: z.y + ligne.haut as u32,
            largeur: x[1] - x[0] + 2,
            hauteur: ((ligne.bas - ligne.haut).ceil() as u32).max(1),
        };
        let [a, b] = [true, false].map(|gauche| self.marge(bande, fond, gauche));
        o.alignement = if a.abs_diff(b) <= 3.max((a + b) / 10) && a as f32 >= 0.4 * em {
            Alignement::Centre
        } else if a <= b {
            Alignement::Gauche
        } else {
            Alignement::Droite
        };

        // La place du texte : la hauteur d'une ligne, posée sur la ligne de base mesurée.
        // Inter est plus large que la plupart des polices d'interface : d'un texte inconnu, on
        // prend un peu plus que l'encre.
        let t = mettre_en_page(connu.unwrap_or("H"), o.graisse).map_err(|_| Refus::Libelle)?;
        let (chasse, haute) = t.dimensions(em);
        let (large, retrait) = if connu.is_some() {
            (chasse.ceil() as u32, m[2] * em)
        } else {
            (
                ((droite - gauche) * 1.08 + 0.12 * em).ceil() as u32,
                0.06 * em,
            )
        };
        let haute = haute.ceil() as u32;
        let y = (z.y as f32 + ligne.haut - m[0] * em).round();
        let s = o.source;
        let (debut, fin) = (s.x, s.x + s.largeur);
        let (debut, fin) = match o.alignement {
            Alignement::Gauche => {
                let debut = (gauche - retrait).round().max(0.) as u32;
                (debut, fin.max(debut + large))
            }
            Alignement::Droite => {
                let fin = (droite + retrait).round() as u32;
                (debut.min(fin.saturating_sub(large)), fin)
            }
            Alignement::Centre => {
                // Autant de place des deux côtés du texte, jusqu'au bord le plus proche.
                let a = ((gauche + droite - large as f32) / 2.).round().max(0.) as u32;
                let marge = a.saturating_sub(debut).min(fin.saturating_sub(a + large));
                (a - marge, a + large + marge)
            }
        };
        let place = RectPx {
            x: debut,
            y: y.max(0.) as u32,
            largeur: fin - debut,
            hauteur: haute,
        };
        let centre = o.fond.is_some() && o.alignement == Alignement::Centre;
        let tient = o.source.hauteur >= haute && o.source.largeur >= large;
        if centre && tient {
            // Le libellé d'un bouton y est déjà centré.
        } else if self.libre(place) {
            o.destination = place
        } else if !tient {
            // Contre un masque ou un bord, le texte se réduit à la place choisie.
            o.taille = o.taille.min(o.source.hauteur * 4 / 5).max(6)
        }
        Ok(o)
    }
}
