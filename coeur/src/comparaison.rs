//! Comparer des images déjà aplaties. Toutes les zones et tous les comptes
//! restent dans les pixels de la référence, indépendamment de la vue.

use crate::{
    Alignement, Annotation, Couleur, Document, Graisse, ImageRvba, OrigineChargee, Point, Rect,
    RectPx, Trace, echelle::echelle,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regle {
    #[default]
    Standard,
    Stricte,
    Ignoree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub regle: Regle,
    pub cadre: RectPx,
}

impl Zone {
    /// La même zone sur l'image réduite de moitié, sans rien perdre de ses bords.
    fn reduite(&self) -> Self {
        let (droite, bas) = bornes(self.cadre);
        let (x, y) = (self.cadre.x / 2, self.cadre.y / 2);
        Self {
            regle: self.regle,
            cadre: RectPx {
                x,
                y,
                largeur: droite.div_ceil(2) - x,
                hauteur: bas.div_ceil(2) - y,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Calage {
    #[default]
    Aucun,
    Automatique,
    Manuel {
        dx: i32,
        dy: i32,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Regles {
    pub seuil_pourcent: f64,
    pub zones: Vec<Zone>,
    pub calage: Calage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Identique,
    AccepteAvecEcarts,
    Regression,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transformation {
    /// Décalage de la candidate par rapport à la référence après mise à l'échelle.
    pub dx: i32,
    pub dy: i32,
    pub reechelonnee: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ecart {
    pub cadre: RectPx,
    pub pixels: u64,
    pub strict: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bilan {
    pub verdict: Verdict,
    pub avant: [u32; 2],
    pub apres: [u32; 2],
    pub transformation: Transformation,
    pub compares: u64,
    pub differents: u64,
    pub ignores: u64,
    pub sans_correspondance: u64,
    pub pourcentage: f64,
    pub seuil_pourcent: f64,
    pub zones_en_ecart: Vec<usize>,
    pub regions: Vec<Ecart>,
}

impl Bilan {
    /// Les pixels de la candidate pour un de la référence : 1, 2 ou 0,5. Le rapport des
    /// tailles s'en écarte quand la zone a été retracée à la main.
    pub fn facteur(&self) -> f32 {
        match self.transformation.reechelonnee {
            false => 1.,
            true if self.apres[0] > self.avant[0] => 2.,
            true => 0.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refus {
    Dimensions,
    Seuil,
    Zone,
    Conflit,
    SurfaceVide,
    CalageIncertain,
    ZoneStricteIncomparable,
    TropDeRegions,
    TropGrand,
    /// À la même échelle, les deux images ne montrent pas la même zone.
    Cadrage,
    /// Le passage d'une densité à l'autre n'est pas du simple au double.
    Densite,
}

impl std::fmt::Display for Refus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Dimensions => {
                "dimensions incompatibles, vérifier la zone de capture et la densité"
            }
            Self::Seuil => "le seuil doit être compris entre 0 et 100 %",
            Self::Zone => "zone vide ou hors de la référence",
            Self::Conflit => "une exclusion recouvre une zone stricte",
            Self::SurfaceVide => "aucun pixel comparable",
            Self::CalageIncertain => "alignement ambigu ou recouvrement insuffisant",
            Self::ZoneStricteIncomparable => {
                "la zone stricte exige des pixels correspondants sans rééchantillonnage"
            }
            Self::TropDeRegions => "trop de régions distinctes, vérifier le cadrage",
            Self::TropGrand => "image trop grande pour cette opération",
            Self::Cadrage => {
                "à la même échelle, les deux images n’ont pas le même cadrage, reprendre la même zone"
            }
            Self::Densite => {
                "seules des densités du simple au double se comparent, reprendre à la même échelle"
            }
        })
    }
}
impl std::error::Error for Refus {}

pub fn dimensions(image: &ImageRvba) -> [u32; 2] {
    [image.largeur(), image.hauteur()]
}

fn bornes(r: RectPx) -> (u32, u32) {
    (r.x.saturating_add(r.largeur), r.y.saturating_add(r.hauteur))
}

fn verifier_zone(r: RectPx, [l, h]: [u32; 2]) -> Result<(), Refus> {
    let (x, y) = bornes(r);
    if r.largeur == 0 || r.hauteur == 0 || x > l || y > h {
        Err(Refus::Zone)
    } else {
        Ok(())
    }
}

fn intersectent(a: RectPx, b: RectPx) -> bool {
    let (ax, ay) = bornes(a);
    let (bx, by) = bornes(b);
    a.x < bx && a.y < by && b.x < ax && b.y < ay
}

impl Regles {
    pub fn verifier(&self, taille: [u32; 2]) -> Result<(), Refus> {
        if !(0.0..=100.0).contains(&self.seuil_pourcent) {
            return Err(Refus::Seuil);
        }
        if self.zones.len() > 256 {
            return Err(Refus::Zone);
        }
        for z in &self.zones {
            verifier_zone(z.cadre, taille)?;
            if z.regle == Regle::Stricte
                && self
                    .zones
                    .iter()
                    .any(|a| a.regle == Regle::Ignoree && intersectent(a.cadre, z.cadre))
            {
                return Err(Refus::Conflit);
            }
        }
        Ok(())
    }
}

fn couleur(image: &ImageRvba, x: u32, y: u32) -> [u8; 4] {
    let p = image.pixel(x, y);
    if p[3] == 0 { [0; 4] } else { p }
}

/// L'image doublée, ou réduite de moitié par une moyenne prémultipliée par l'alpha, posée au
/// coin d'une image de cette taille. Ce qui dépasse tombe, ce qui manque reste transparent.
pub(crate) fn ramener(b: &ImageRvba, [l, h]: [u32; 2], doubler: bool) -> Result<ImageRvba, Refus> {
    let mut pixels = Vec::with_capacity(l as usize * h as usize * 4);
    let [lb, hb] = a_l_echelle(dimensions(b), doubler);
    for y in 0..h {
        for x in 0..l {
            if x >= lb || y >= hb {
                pixels.extend_from_slice(&[0; 4]);
            } else if doubler {
                pixels.extend_from_slice(&couleur(b, x / 2, y / 2));
            } else {
                let mut sommes = [0u32; 4];
                for j in 0..2 {
                    for i in 0..2 {
                        let p = b.pixel(x * 2 + i, y * 2 + j);
                        for c in 0..3 {
                            sommes[c] += u32::from(p[c]) * u32::from(p[3]);
                        }
                        sommes[3] += u32::from(p[3]);
                    }
                }
                let a = sommes[3].max(1);
                for s in &sommes[..3] {
                    pixels.push(((s + a / 2) / a) as u8);
                }
                pixels.push(((sommes[3] + 2) / 4) as u8);
            }
        }
    }
    ImageRvba::new(l, h, pixels).map_err(|_| Refus::Dimensions)
}

/// Une rangée impaire n'a pas de moitié : elle reste sans correspondance.
fn a_l_echelle([l, h]: [u32; 2], doubler: bool) -> [u32; 2] {
    if doubler {
        [l.saturating_mul(2), h.saturating_mul(2)]
    } else {
        [l / 2, h / 2]
    }
}

/// Le décalage de `b` par rapport à `a`, prises à deux densités ou retracées à la main. Le
/// système ne lisse pas le texte pareil d'une densité à l'autre : les contours se rapprochent
/// donc sans devoir être égaux. Un décalage n'est rendu que s'il est net.
pub fn caler(a: &ImageRvba, b: &ImageRvba, zones: &[Zone]) -> Result<(i32, i32), Refus> {
    let ([l, h], [lb, hb]) = (dimensions(a), dimensions(b));
    let ignore = |x, y| {
        let point = RectPx {
            x,
            y,
            largeur: 1,
            hauteur: 1,
        };
        zones
            .iter()
            .any(|z| z.regle == Regle::Ignoree && intersectent(z.cadre, point))
    };
    let opaque = |p: [u8; 4]| {
        // La transparence compte comme une teinte : une ombre ne vaut pas un fond noir.
        [p[0], p[1], p[2]].map(|c| (u32::from(c) * u32::from(p[3]) / 255) as i32)
    };
    let ecart =
        |p: [i32; 3], q: [i32; 3]| (0..3).map(|i| (p[i] - q[i]).unsigned_abs()).sum::<u32>();
    let mut points = Vec::new();
    for y in 1..h {
        for x in 1..l {
            let p = opaque(couleur(a, x, y));
            let voisins = [couleur(a, x - 1, y), couleur(a, x, y - 1)].map(opaque);
            if voisins.iter().any(|q| ecart(p, *q) > CONTOUR) && !ignore(x, y) {
                points.push((x as i32, y as i32, p));
            }
        }
    }
    if points.len() < 32 {
        return Err(Refus::CalageIncertain);
    }
    let points: Vec<_> = points
        .iter()
        .step_by(points.len().div_ceil(4096))
        .copied()
        .collect();
    // L'écart moyen des contours, entre 0 et `PLAFOND`. Un point tombé hors de `b` ne compte
    // pas, mais un décalage qui en perd un quart n'explique plus l'image.
    let score = |dx: i32, dy: i32| {
        let (mut somme, mut vus) = (0u64, 0u64);
        for &(x, y, p) in &points {
            let (u, v) = (x + dx, y + dy);
            if u >= 0 && v >= 0 && u < lb as i32 && v < hb as i32 {
                somme += u64::from(ecart(p, opaque(couleur(b, u as u32, v as u32))).min(PLAFOND));
                vus += 1;
            }
        }
        (vus as usize * 4 >= points.len() * 3).then(|| somme as f64 / vus as f64)
    };
    let r = 32.min(l.min(h) / 5) as i32;
    let mut notes = Vec::with_capacity(((2 * r + 1) * (2 * r + 1)) as usize);
    for dy in -r..=r {
        for dx in -r..=r {
            if let Some(n) = score(dx, dy) {
                notes.push((n, dx.abs() + dy.abs(), dx, dy));
            }
        }
    }
    notes.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let Some(&(mieux, _, dx, dy)) = notes.first() else {
        return Err(Refus::CalageIncertain);
    };
    let second = notes
        .iter()
        .find(|n| (n.2 - dx).abs().max((n.3 - dy).abs()) > 1)
        .map_or(f64::from(PLAFOND), |n| n.0);
    if mieux > ACCORD || second < mieux * NETTETE + 1. {
        return Err(Refus::CalageIncertain);
    }
    Ok((dx, dy))
}

/// Un bord, en somme des écarts des trois composantes.
const CONTOUR: u32 = 60;
/// Au-delà, deux pixels sont simplement différents.
const PLAFOND: u32 = 300;
/// L'écart moyen toléré aux contours. Mesuré sur quatre écrans pris à 1× et à 2×, retracés de
/// quatre façons : de 58 à 76 pour le même écran, 119 au moins pour un autre.
const ACCORD: f64 = 100.;
/// De combien le deuxième décalage doit être plus mauvais : 1,56 fois au moins pour le même
/// écran, 1,24 au plus pour un autre.
const NETTETE: f64 = 1.35;

/// Un déplacement global doit expliquer des détails répartis sur l'image.
/// L'égalité à l'origine reste le choix par défaut quand seul un objet bouge.
fn translation(a: &ImageRvba, b: &ImageRvba, zones: &[Zone]) -> Result<(i32, i32), Refus> {
    let [l, h] = dimensions(a);
    let rayon = 32.min(l.min(h) / 5);
    if rayon == 0 {
        return Ok((0, 0));
    }
    let mut points = Vec::new();
    let pas = (l.max(h) / 160).max(1) as usize;
    for y in (1..h).step_by(pas) {
        for x in (1..l).step_by(pas) {
            let p = couleur(a, x, y);
            if p == couleur(a, x - 1, y) && p == couleur(a, x, y - 1) {
                continue;
            }
            if !zones.iter().any(|z| {
                z.regle == Regle::Ignoree
                    && intersectent(
                        z.cadre,
                        RectPx {
                            x,
                            y,
                            largeur: 1,
                            hauteur: 1,
                        },
                    )
            }) {
                points.push((x, y, p));
            }
        }
    }
    if points.len() < 8 {
        return Ok((0, 0));
    }
    let echantillon: Vec<_> = points
        .iter()
        .step_by(points.len().div_ceil(1024))
        .copied()
        .collect();
    let score = |dx: i32, dy: i32| {
        let mut bonnes = 0;
        let mut secteurs = 0u8;
        for &(x, y, p) in &echantillon {
            if let (Some(bx), Some(by)) = (x.checked_add_signed(dx), y.checked_add_signed(dy))
                && bx < l
                && by < h
                && couleur(b, bx, by) == p
            {
                bonnes += 1usize;
                secteurs |= 1 << (u8::from(x >= l / 2) + 2 * u8::from(y >= h / 2));
            }
        }
        (bonnes, secteurs.count_ones())
    };
    let initial = score(0, 0).0;
    if initial == echantillon.len() {
        return Ok((0, 0));
    }
    let mut mieux = (initial, 0, 0, 0);
    let mut second = 0;
    let r = rayon as i32;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx == 0 && dy == 0 {
                continue;
            }
            let (n, secteurs) = score(dx, dy);
            if n > mieux.0 {
                second = mieux.0;
                mieux = (n, dx, dy, secteurs);
            } else {
                second = second.max(n)
            }
        }
    }
    if mieux.0 <= initial + echantillon.len() / 5 || mieux.3 < 2 {
        return Ok((0, 0));
    }
    if mieux.0 * 4 < echantillon.len() * 3 || mieux.0 <= second + echantillon.len() / 100 {
        return Err(Refus::CalageIncertain);
    }
    Ok((mieux.1, mieux.2))
}

pub fn comparer(a: &ImageRvba, b: &ImageRvba, regles: &Regles) -> Result<Bilan, Refus> {
    let avant = dimensions(a);
    let apres = dimensions(b);
    regles.verifier(avant)?;
    let [l, h] = avant;
    let n = u64::from(l) * u64::from(h);
    if n > 100_000_000 {
        return Err(Refus::TropGrand);
    }
    let reechelonnee = avant != apres;
    let candidate = b;
    let ramenee;
    let mut doubler = false;
    let mut certaine = false;
    let b = if reechelonnee {
        if regles.calage != Calage::Automatique {
            return Err(Refus::Dimensions);
        }
        let e = echelle(a.into(), b.into());
        if e.k != 1. && e.k != 2. && e.k != 0.5 {
            return Err(Refus::Densite);
        }
        if e.k == 1. || !e.meme_cadrage {
            return Err(Refus::Cadrage);
        }
        doubler = e.k == 0.5;
        // Une densité et des tailles exactes suffisent. Sans elles, les images doivent
        // elles-mêmes montrer qu'elles se correspondent.
        certaine = (a.densite().is_some() || b.densite().is_some())
            && if doubler {
                a_l_echelle(apres, true) == avant
            } else {
                a_l_echelle(avant, true) == apres
            };
        ramenee = ramener(b, a_l_echelle(apres, doubler), doubler)?;
        &ramenee
    } else {
        b
    };
    let (dx, dy) = match regles.calage {
        Calage::Aucun => (0, 0),
        Calage::Automatique if reechelonnee => {
            // Ramenée à 2×, une image à 1× répète chaque pixel : décalée d'un pixel, elle se
            // ressemble autant qu'à sa place. Le déplacement se cherche donc à la plus petite
            // des deux tailles, dans un sens comme dans l'autre.
            let trouve = if doubler {
                let reduite = ramener(a, a_l_echelle(avant, false), false)?;
                let zones: Vec<_> = regles.zones.iter().map(Zone::reduite).collect();
                caler(&reduite, candidate, &zones).map(|(dx, dy)| (dx * 2, dy * 2))
            } else {
                caler(a, b, &regles.zones)
            };
            match trouve {
                Err(_) if certaine => (0, 0),
                trouve => trouve?,
            }
        }
        Calage::Automatique => translation(a, b, &regles.zones)?,
        Calage::Manuel { dx, dy } => (dx, dy),
    };
    let transformation = Transformation {
        dx,
        dy,
        reechelonnee,
    };
    // Ce que les deux images montrent toutes les deux, dans le repère de la référence.
    let [lb, hb] = dimensions(b);
    let commune = |cote: u32, autre: u32, d: i32| {
        let debut = d.saturating_neg().max(0) as u32;
        let fin = (i64::from(autre) - i64::from(d)).clamp(0, i64::from(cote)) as u32;
        (debut, fin.saturating_sub(debut))
    };
    let ((x, largeur), (y, hauteur)) = (commune(l, lb, dx), commune(h, hb, dy));
    let intersection = RectPx {
        x,
        y,
        largeur,
        hauteur,
    };
    let commun = u64::from(intersection.largeur) * u64::from(intersection.hauteur);
    if commun == 0 {
        return Err(Refus::SurfaceVide);
    }
    if commun * 2 < n {
        return Err(Refus::CalageIncertain);
    }
    let (droite, bas) = bornes(intersection);
    let mut carte = vec![0u8; n as usize];
    let mut ignores = 0u64;
    for zone in &regles.zones {
        let r = zone.cadre;
        let (x1, y1) = bornes(r);
        let valeur = match zone.regle {
            Regle::Standard => continue,
            Regle::Stricte => {
                if reechelonnee
                    || r.x < intersection.x
                    || r.y < intersection.y
                    || x1 > droite
                    || y1 > bas
                {
                    return Err(Refus::ZoneStricteIncomparable);
                }
                2
            }
            Regle::Ignoree => 1,
        };
        for y in r.y..y1 {
            carte[(y * l + r.x) as usize..(y * l + x1) as usize].fill(valeur);
        }
    }
    let mut differents = 0u64;
    let mut strict = false;
    for y in intersection.y..bas {
        for x in intersection.x..droite {
            let cell = &mut carte[(y * l + x) as usize];
            if *cell == 1 {
                ignores += 1;
                continue;
            }
            if couleur(a, x, y)
                != couleur(
                    b,
                    x.checked_add_signed(dx).unwrap(),
                    y.checked_add_signed(dy).unwrap(),
                )
            {
                strict |= *cell == 2;
                *cell |= 4;
                differents += 1;
            }
        }
    }
    let compares = commun - ignores;
    if compares == 0 {
        return Err(Refus::SurfaceVide);
    }
    let pourcentage = differents as f64 * 100. / compares as f64;
    let verdict = if strict || pourcentage > regles.seuil_pourcent {
        Verdict::Regression
    } else if differents == 0 && transformation == Transformation::default() {
        Verdict::Identique
    } else {
        Verdict::AccepteAvecEcarts
    };
    let zones_en_ecart = regles
        .zones
        .iter()
        .enumerate()
        .filter_map(|(i, z)| {
            let r = z.cadre;
            let (x1, y1) = bornes(r);
            (r.y..y1)
                .any(|y| {
                    carte[(y * l + r.x) as usize..(y * l + x1) as usize]
                        .iter()
                        .any(|v| v & 4 != 0)
                })
                .then_some(i)
        })
        .collect();
    let regions = regions(&mut carte, l, h)?;
    Ok(Bilan {
        verdict,
        avant,
        apres,
        transformation,
        compares,
        differents,
        ignores,
        sans_correspondance: n - commun,
        pourcentage,
        seuil_pourcent: regles.seuil_pourcent,
        zones_en_ecart,
        regions,
    })
}

fn regions(carte: &mut [u8], l: u32, h: u32) -> Result<Vec<Ecart>, Refus> {
    let mut regions = Vec::new();
    let mut file = VecDeque::new();
    for i in 0..carte.len() {
        if carte[i] & 4 == 0 {
            continue;
        }
        if regions.len() >= 100_000 {
            return Err(Refus::TropDeRegions);
        }
        let (mut x0, mut y0, mut x1, mut y1) = (l, h, 0, 0);
        let mut pixels = 0;
        let mut strict = false;
        file.push_back(i as u32);
        carte[i] &= !4;
        while let Some(k) = file.pop_front() {
            let (x, y) = (k % l, k / l);
            strict |= carte[k as usize] & 2 != 0;
            pixels += 1;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + 1);
            y1 = y1.max(y + 1);
            for j in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for p in x.saturating_sub(1)..=(x + 1).min(l - 1) {
                    let k = j * l + p;
                    if carte[k as usize] & 4 != 0 {
                        carte[k as usize] &= !4;
                        file.push_back(k);
                    }
                }
            }
        }
        regions.push(Ecart {
            cadre: RectPx {
                x: x0,
                y: y0,
                largeur: x1 - x0,
                hauteur: y1 - y0,
            },
            pixels,
            strict,
        });
    }
    Ok(regions)
}

/// Les réglages d'une référence sont transportables sans identité machine.
/// L'empreinte lie le jeu de règles au rendu approuvé, jamais à son chemin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub format: String,
    pub version: u32,
    pub nom: String,
    pub empreinte: String,
    pub pixels_par_metre: Option<u32>,
    pub dimensions: [u32; 2],
    pub regles: Regles,
}

impl Reference {
    pub fn nouvelle(nom: &str, image: &ImageRvba, regles: Regles) -> Result<Self, String> {
        let dimensions = dimensions(image);
        regles.verifier(dimensions).map_err(|e| e.to_string())?;
        if nom.trim().is_empty() || nom.chars().count() > 120 || nom.chars().any(char::is_control) {
            return Err("nom d’essai invalide".into());
        }
        Ok(Self {
            format: "capture-craft/essai-visuel".into(),
            version: 1,
            nom: nom.trim().into(),
            empreinte: crate::empreinte_sha256(image.octets()),
            pixels_par_metre: image.densite().map(|d| d.pixels_par_metre()),
            dimensions,
            regles,
        })
    }

    pub fn lire(texte: &str, image: &ImageRvba) -> Result<Self, String> {
        let reference: Self =
            serde_json::from_str(texte).map_err(|_| "fichier de référence invalide")?;
        if Self::nouvelle(&reference.nom, image, reference.regles.clone())? != reference {
            return Err("version inconnue ou image différente de la référence approuvée".into());
        }
        Ok(reference)
    }
}

pub(crate) fn texte(
    x: f32,
    y: f32,
    contenu: String,
    taille: f32,
    couleur: Couleur,
    fond: Option<Couleur>,
) -> Annotation {
    Annotation::Texte {
        position: Point::new(x, y),
        texte: contenu,
        taille,
        couleur,
        graisse: Graisse::Grasse,
        contour: None,
        fond,
        pointe: None,
        alignement: Alignement::Gauche,
        forme: None,
        queue: None,
        bord: None,
        ombre: false,
        rotation: 0.,
    }
}

pub(crate) fn contour(x: i32, y: i32, r: RectPx, couleur: Couleur, epaisseur: f32) -> Annotation {
    Annotation::Rectangle {
        zone: Rect {
            x: x as f32 + r.x as f32,
            y: y as f32 + r.y as f32,
            largeur: r.largeur as f32,
            hauteur: r.hauteur as f32,
        },
        trace: Some(Trace { couleur, epaisseur }),
        fond: None,
        ombre: false,
        rotation: 0.,
    }
}

/// Les phrases de la planche. Les lettres `S`, `N` et `I` sont celles qu'elle pose sur les zones.
#[derive(Debug, PartialEq)]
struct Mots {
    verdict: String,
    avant: String,
    apres: String,
    legende: String,
    calage: String,
}
impl Mots {
    fn de(bilan: &Bilan, en: bool) -> Self {
        let ([l, h], [lb, hb]) = (bilan.avant, bilan.apres);
        let t = bilan.transformation;
        if en {
            let verdict = match bilan.verdict {
                Verdict::Identique => "Identical",
                Verdict::AccepteAvecEcarts => "Accepted with differences",
                Verdict::Regression => "Regression",
            };
            let echelle = if t.reechelonnee {
                "    ·    rescaled"
            } else {
                ""
            };
            let regions = match bilan.regions.len() {
                1 => "1 region".into(),
                n => format!("{n} regions"),
            };
            return Self {
                verdict: format!(
                    "{verdict}    ·    {} / {} pixels    ·    {:.4}%    ·    threshold {}%",
                    bilan.differents, bilan.compares, bilan.pourcentage, bilan.seuil_pourcent
                ),
                avant: format!("BEFORE    {l} × {h}"),
                apres: format!("AFTER    {lb} × {hb}{echelle}"),
                legende: format!(
                    "{regions}    ·    S strict    ·    N standard    ·    I ignored    ·    {} ignored pixels",
                    bilan.ignores
                ),
                calage: format!(
                    "Offset ({}, {})    ·    {} unmatched pixels",
                    t.dx, t.dy, bilan.sans_correspondance
                ),
            };
        }
        let verdict = match bilan.verdict {
            Verdict::Identique => "Identique",
            Verdict::AccepteAvecEcarts => "Accepté avec écarts",
            Verdict::Regression => "Régression",
        };
        let echelle = if t.reechelonnee {
            "    ·    remis à l’échelle"
        } else {
            ""
        };
        Self {
            verdict: format!(
                "{verdict}    ·    {} / {} pixels    ·    {:.4} %    ·    seuil {} %",
                bilan.differents, bilan.compares, bilan.pourcentage, bilan.seuil_pourcent
            ),
            avant: format!("AVANT    {l} × {h}"),
            apres: format!("APRÈS    {lb} × {hb}{echelle}"),
            legende: format!(
                "{} régions    ·    S stricte    ·    N standard    ·    I ignorée    ·    {} pixels ignorés",
                bilan.regions.len(),
                bilan.ignores
            ),
            calage: format!(
                "Décalage ({}, {})    ·    {} pixels sans correspondance",
                t.dx, t.dy, bilan.sans_correspondance
            ),
        }
    }
}

/// Une planche est un nouveau rendu, opaque, sans métadonnées ni pixels
/// transparents récupérables. Aucune entrée ne fournit de calque au rapport. Elle s'écrit en
/// anglais si `en`, sinon en français.
pub fn rapport(
    a: &ImageRvba,
    b: &ImageRvba,
    regles: &Regles,
    bilan: &Bilan,
    en: bool,
) -> Result<ImageRvba, String> {
    if dimensions(a) != bilan.avant || dimensions(b) != bilan.apres {
        return Err(Refus::Dimensions.to_string());
    }
    let [l, h] = bilan.avant;
    let t = bilan.transformation;
    let ramenee;
    let b = if t.reechelonnee {
        ramenee = ramener(b, bilan.avant, bilan.facteur() < 1.).map_err(|e| e.to_string())?;
        &ramenee
    } else {
        b
    };
    let colonne = l.max(470) + 36;
    let largeur = colonne * 2;
    let hauteur = h + 158;
    if u64::from(largeur) * u64::from(hauteur) > 65_000_000 {
        return Err(Refus::TropGrand.to_string());
    }
    let mut fond = [17, 22, 32, 255u8].repeat(largeur as usize * hauteur as usize);
    let gauche = (colonne - l) / 2;
    let haut = 83;
    for (image, coin) in [(a, gauche), (b, colonne + gauche)] {
        for y in 0..h {
            for x in 0..l {
                let p = image.pixel(x, y);
                let debut = (((haut + y) * largeur + coin + x) * 4) as usize;
                let alpha = u32::from(p[3]);
                for c in 0..3 {
                    fond[debut + c] =
                        ((u32::from(p[c]) * alpha + 35 * (255 - alpha) + 127) / 255) as u8;
                }
            }
        }
    }
    let base = ImageRvba::new(largeur, hauteur, fond).map_err(|e| e.to_string())?;
    let (origine, chargee) = OrigineChargee::en_memoire("comparaison.png", Arc::new(base));
    let mut d = Document::de_l_origine(origine);
    let blanc = Couleur::opaque(245, 248, 255);
    let orange = Couleur::opaque(255, 176, 68);
    let rouge = Couleur::opaque(248, 84, 108);
    let bleu = Couleur::opaque(93, 187, 255);
    let gris = Couleur::opaque(169, 182, 203);
    let nuit = Couleur::opaque(18, 23, 32);
    let mots = Mots::de(bilan, en);
    d.annotations
        .push(texte(18., 12., mots.verdict, 20., blanc, None));
    d.annotations
        .push(texte(18., 49., mots.avant, 16., gris, None));
    d.annotations.push(texte(
        colonne as f32 + 18.,
        49.,
        mots.apres,
        16.,
        gris,
        None,
    ));
    let premier_x = gauche as i32;
    let premier_y = haut as i32;
    for (x, y) in [
        (premier_x, premier_y),
        (premier_x + colonne as i32 + t.dx, premier_y + t.dy),
    ] {
        for z in &regles.zones {
            let (couleur, nom) = match z.regle {
                Regle::Stricte => (rouge, "S"),
                Regle::Ignoree => (gris, "I"),
                Regle::Standard => (bleu, "N"),
            };
            d.annotations.push(contour(x, y, z.cadre, couleur, 2.));
            d.annotations.push(texte(
                (x + z.cadre.x as i32) as f32,
                (y + z.cadre.y as i32) as f32,
                nom.into(),
                12.,
                nuit,
                Some(couleur),
            ));
        }
        let mut etiquettes = Vec::<RectPx>::new();
        for (i, r) in bilan.regions.iter().enumerate() {
            let c = if r.strict { rouge } else { orange };
            let dense = bilan.regions.len() > 40;
            d.annotations.push(contour(
                x,
                y,
                r.cadre,
                if dense { Couleur { a: 145, ..c } } else { c },
                if dense { 1. } else { 2. },
            ));
            let etiquette = RectPx {
                x: r.cadre.x,
                y: r.cadre.y.saturating_sub(20),
                largeur: 50,
                hauteur: 27,
            };
            if etiquettes.len() < 64 && !etiquettes.iter().any(|e| intersectent(*e, etiquette)) {
                etiquettes.push(etiquette);
                d.annotations.push(texte(
                    (x + r.cadre.x as i32) as f32,
                    (y + r.cadre.y as i32 - 17) as f32,
                    (i + 1).to_string(),
                    12.,
                    nuit,
                    Some(c),
                ));
            }
        }
    }
    d.annotations
        .push(texte(18., (h + 99) as f32, mots.legende, 16., blanc, None));
    d.annotations
        .push(texte(18., (h + 126) as f32, mots.calage, 14., gris, None));
    chargee.aplatir(&d).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Densite;
    fn image(l: u32, h: u32, points: &[(u32, u32)]) -> ImageRvba {
        let mut p = [12, 13, 14, 255u8].repeat((l * h) as usize);
        for &(x, y) in points {
            p[((y * l + x) * 4) as usize] = 250;
        }
        ImageRvba::new(l, h, p).unwrap()
    }
    fn zone(regle: Regle, x: u32, y: u32, largeur: u32, hauteur: u32) -> Zone {
        Zone {
            regle,
            cadre: RectPx {
                x,
                y,
                largeur,
                hauteur,
            },
        }
    }

    #[test]
    fn le_seuil_inclusif_ne_s_arrondit_pas_et_le_strict_prevaut() {
        let a = image(20, 10, &[]);
        let b = image(20, 10, &[(9, 3)]);
        let mut r = Regles {
            seuil_pourcent: 0.5,
            ..Default::default()
        };
        let test = |r: &Regles| comparer(&a, &b, r).unwrap().verdict;
        assert_eq!(test(&r), Verdict::AccepteAvecEcarts);
        r.seuil_pourcent = 0.499999999999;
        assert_eq!(test(&r), Verdict::Regression);
        r.seuil_pourcent = 100.;
        r.zones.push(zone(Regle::Stricte, 8, 2, 2, 2));
        assert_eq!(test(&r), Verdict::Regression);
        let bilan = comparer(&a, &b, &r).unwrap();
        assert_eq!(bilan.zones_en_ecart, [0]);
        assert!(bilan.regions[0].strict);
        let planche = rapport(&a, &b, &r, &bilan, false).unwrap();
        assert!(planche.octets().chunks_exact(4).all(|p| p[3] == 255));
    }

    #[test]
    fn la_planche_s_ecrit_dans_la_langue_demandee() {
        let a = image(20, 10, &[]);
        let b = image(20, 10, &[(9, 3)]);
        let mut bilan = comparer(&a, &b, &Regles::default()).unwrap();
        bilan.transformation.reechelonnee = true;
        let mots = Mots::de(&bilan, true);
        assert_eq!(
            [
                mots.verdict,
                mots.avant,
                mots.apres,
                mots.legende,
                mots.calage
            ],
            [
                "Regression    ·    1 / 200 pixels    ·    0.5000%    ·    threshold 0%",
                "BEFORE    20 × 10",
                "AFTER    20 × 10    ·    rescaled",
                "1 region    ·    S strict    ·    N standard    ·    I ignored    ·    0 ignored pixels",
                "Offset (0, 0)    ·    0 unmatched pixels",
            ]
        );
        bilan.verdict = Verdict::Identique;
        assert!(Mots::de(&bilan, true).verdict.starts_with("Identical "));
        assert!(Mots::de(&bilan, false).verdict.starts_with("Identique "));
        bilan.verdict = Verdict::AccepteAvecEcarts;
        let accepte = Mots::de(&bilan, true).verdict;
        assert!(
            accepte.starts_with("Accepted with differences "),
            "{accepte}"
        );
    }

    #[test]
    fn le_denominateur_exclut_l_union_et_les_conflits_ne_passent_pas() {
        let a = image(30, 10, &[]);
        let b = image(30, 10, &[(0, 0), (2, 2), (11, 4), (12, 5), (21, 7)]);
        let mut r = Regles {
            zones: vec![
                zone(Regle::Ignoree, 0, 0, 10, 10),
                zone(Regle::Ignoree, 2, 1, 6, 6),
            ],
            ..Default::default()
        };
        let b1 = comparer(&a, &b, &r).unwrap();
        assert_eq!(
            (b1.compares, b1.ignores, b1.differents, b1.regions.len()),
            (200, 100, 3, 2)
        );
        assert_eq!(b1.regions[0].pixels, 2);
        r.zones.push(zone(Regle::Stricte, 9, 0, 2, 2));
        assert_eq!(comparer(&a, &b, &r), Err(Refus::Conflit));
        r.zones = vec![zone(Regle::Ignoree, 0, 0, 30, 10)];
        assert_eq!(comparer(&a, &b, &r), Err(Refus::SurfaceVide));
    }

    #[test]
    fn une_transformation_ne_donne_jamais_une_identite_exacte() {
        let a = image(20, 10, &[]).avec_densite(Densite::depuis_ppp(96.));
        let b = image(40, 20, &[]).avec_densite(Densite::depuis_ppp(192.));
        let mut r = Regles::default();
        assert_eq!(comparer(&a, &b, &r), Err(Refus::Dimensions));
        r.calage = Calage::Automatique;
        assert_eq!(
            comparer(&a, &b, &r).unwrap().verdict,
            Verdict::AccepteAvecEcarts
        );
        r.zones.push(zone(Regle::Stricte, 0, 0, 2, 2));
        assert_eq!(comparer(&a, &b, &r), Err(Refus::ZoneStricteIncomparable));
        r.calage = Calage::Manuel { dx: -1, dy: 0 };
        assert_eq!(comparer(&a, &a, &r), Err(Refus::ZoneStricteIncomparable));
    }

    #[test]
    fn le_deplacement_global_ne_corrige_pas_un_seul_bouton() {
        let points = [
            (15, 9),
            (30, 14),
            (33, 11),
            (42, 3),
            (20, 12),
            (21, 37),
            (34, 31),
            (7, 40),
            (8, 34),
            (25, 40),
            (35, 40),
        ];
        let a = image(50, 50, &points);
        let b = image(50, 50, &points.map(|(x, y)| (x + 2, y + 3)));
        let r = Regles {
            calage: Calage::Automatique,
            ..Default::default()
        };
        let resultat = comparer(&a, &b, &r).unwrap();
        let t = resultat.transformation;
        assert_eq!((t.dx, t.dy, resultat.differents), (2, 3, 0));
        assert_eq!(resultat.sans_correspondance, 2500 - 48 * 47);
        let mut autre = points;
        autre[1] = (29, 14);
        let b = image(50, 50, &autre);
        assert_eq!(
            comparer(&a, &b, &r).unwrap().transformation,
            Transformation::default()
        );
    }

    /// Un écran à `k` fois sa taille : un cadre, des textes lissés comme le système le fait
    /// à chaque densité, un bouton. `dx` et `dy` déplacent le tout.
    fn ecran(k: u32, lignes: &[&str], bouton: f32, dx: f32, dy: f32) -> ImageRvba {
        let (l, h) = (400 * k, 250 * k);
        let fond = [240, 242, 246, 255u8].repeat((l * h) as usize);
        let png = crate::encoder_png(&ImageRvba::new(l, h, fond).unwrap()).unwrap();
        let (mut d, _) = Document::nouveau("fond.png", &png).unwrap();
        let k = k as f32;
        let noir = Couleur::opaque(20, 24, 32);
        for (i, ligne) in lignes.iter().enumerate() {
            let (x, y) = ((30. + dx) * k, (20. + 45. * i as f32 + dy) * k);
            d.annotations
                .push(texte(x, y, (*ligne).into(), 16. * k, noir, None));
        }
        d.annotations.push(Annotation::Rectangle {
            zone: Rect {
                x: (bouton + dx) * k,
                y: (200. + dy) * k,
                largeur: 90. * k,
                hauteur: 26. * k,
            },
            trace: None,
            fond: Some(Couleur::opaque(48, 98, 220)),
            rotation: 0.,
            ombre: false,
        });
        OrigineChargee::charger(&d.origine, &png)
            .unwrap()
            .aplatir(&d)
            .unwrap()
            .avec_densite(Densite::depuis_ppp(96. * k as f64))
    }

    /// 99.1 : le même écran à 1× et à 2× se compare dans les deux sens, déplacé ou non. Un
    /// autre écran, ou un bouton déplacé, reste une régression dans les deux sens.
    #[test]
    fn une_paire_a_deux_densites_se_compare_dans_les_deux_sens() {
        let commande = [
            "Commande 4821",
            "Casque audio",
            "Étui rigide",
            "Total 129,90",
        ];
        let autre = ["Réglages", "Clavier et souris", "Langue", "Réseau local"];
        let r = Regles {
            calage: Calage::Automatique,
            seuil_pourcent: 5.,
            ..Default::default()
        };
        let (une, deux) = (
            ecran(1, &commande, 280., 0., 0.),
            ecran(2, &commande, 280., 0., 0.),
        );
        for (a, b) in [(&une, &deux), (&deux, &une)] {
            let bilan = comparer(a, b, &r).unwrap();
            assert_eq!(bilan.verdict, Verdict::AccepteAvecEcarts);
            assert_eq!((bilan.transformation.dx, bilan.transformation.dy), (0, 0));
            assert!(bilan.transformation.reechelonnee);
        }
        // Un écran différent, et un seul bouton déplacé : jamais acceptés à un seuil serré.
        let serre = |a: &ImageRvba, b: &ImageRvba, reference: &Bilan| {
            let regles = Regles {
                seuil_pourcent: reference.pourcentage + 0.2,
                ..r.clone()
            };
            comparer(a, b, &regles).map(|b| b.verdict)
        };
        let differents = [
            ecran(1, &autre, 280., 0., 0.),
            ecran(1, &commande, 90., 0., 0.),
        ];
        let aller = comparer(&une, &deux, &r).unwrap();
        let retour = comparer(&deux, &une, &r).unwrap();
        for d in &differents {
            assert_eq!(serre(d, &deux, &aller), Ok(Verdict::Regression));
            assert_eq!(serre(&deux, d, &retour), Ok(Verdict::Regression));
        }
    }

    /// Le déplacement se cherche à la plus petite des deux tailles et se rend dans les
    /// pixels de la référence, exclusions comprises.
    #[test]
    fn le_deplacement_se_retrouve_a_travers_un_changement_de_densite() {
        let points: Vec<_> = (0..40u32)
            .map(|i| (4 + (i * 37) % 80, 4 + (i * 53) % 80))
            .collect();
        let une = image(100, 100, &points).avec_densite(Densite::depuis_ppp(96.));
        let doubles: Vec<_> = points
            .iter()
            .flat_map(|(x, y)| {
                let (x, y) = (2 * (x + 3), 2 * (y + 2));
                [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
            })
            .collect();
        let deux = image(200, 200, &doubles).avec_densite(Densite::depuis_ppp(192.));
        let mut r = Regles {
            calage: Calage::Automatique,
            ..Default::default()
        };
        for (a, b, dx, dy) in [(&une, &deux, 3, 2), (&deux, &une, -6, -4)] {
            r.zones = vec![zone(Regle::Ignoree, 1, 1, 3, 3)];
            let bilan = comparer(a, b, &r).unwrap();
            let t = bilan.transformation;
            assert_eq!((t.dx, t.dy, bilan.differents), (dx, dy, 0));
        }
    }

    const COMMANDE: [&str; 4] = [
        "Commande 4821",
        "Casque audio",
        "Étui rigide",
        "Total 129,90",
    ];
    fn morceau(i: &ImageRvba, x: u32, y: u32, largeur: u32, hauteur: u32) -> ImageRvba {
        let pixels = (y..y + hauteur)
            .flat_map(|v| (x..x + largeur).flat_map(move |u| i.pixel(u, v)))
            .collect();
        ImageRvba::new(largeur, hauteur, pixels)
            .unwrap()
            .avec_densite(i.densite())
    }
    fn auto(seuil_pourcent: f64) -> Regles {
        Regles {
            calage: Calage::Automatique,
            seuil_pourcent,
            ..Default::default()
        }
    }

    /// 99.6 : une capture à 1× ne dit pas sa densité. Celle à 2× et les tailles suffisent.
    #[test]
    fn une_prise_a_1x_sans_densite_se_compare_a_la_meme_a_2x() {
        let une = ecran(1, &COMMANDE, 280., 0., 0.).avec_densite(None);
        let deux = ecran(2, &COMMANDE, 280., 0., 0.);
        for (a, b) in [(&une, &deux), (&deux, &une)] {
            let bilan = comparer(a, b, &auto(6.)).unwrap();
            assert_eq!(bilan.verdict, Verdict::AccepteAvecEcarts, "{bilan:?}");
            assert!(bilan.transformation.reechelonnee);
        }
    }

    /// 99.6 : la zone retracée à la main se retrouve, déplacée et de quelques pixels plus
    /// grande ou plus petite.
    #[test]
    fn une_zone_retracee_a_2x_se_recale_sur_celle_a_1x() {
        let une = morceau(&ecran(1, &COMMANDE, 280., 0., 0.), 12, 10, 370, 230).avec_densite(None);
        let deux = ecran(2, &COMMANDE, 280., 0., 0.);
        for (x, y, l, h, dx, dy) in [
            (20, 16, 744, 463, 2, 2),
            (28, 22, 736, 457, -2, -1),
            (24, 20, 741, 460, 0, 0),
        ] {
            let b = comparer(&une, &morceau(&deux, x, y, l, h), &auto(8.)).unwrap();
            let t = b.transformation;
            assert_eq!((t.dx, t.dy, t.reechelonnee), (dx, dy, true), "{x}, {y}");
            assert_eq!(b.verdict, Verdict::AccepteAvecEcarts, "{}", b.pourcentage);
            // La même paire, dans l'autre sens.
            let b = comparer(&morceau(&deux, x, y, l, h), &une, &auto(8.)).unwrap();
            let t = b.transformation;
            assert_eq!((t.dx, t.dy), (-2 * dx, -2 * dy), "{x}, {y}");
        }
    }

    #[test]
    fn la_reference_ne_s_applique_qu_a_l_image_approuvee() {
        let a = image(20, 10, &[]);
        let r = Reference::nouvelle("Commande", &a, Regles::default()).unwrap();
        let texte = serde_json::to_string(&r).unwrap();
        assert_eq!(Reference::lire(&texte, &a).unwrap(), r);
        assert!(Reference::lire(&texte, &image(20, 10, &[(8, 8)])).is_err());
        assert!(
            Reference::lire(&texte, &a.avec_densite(crate::Densite::depuis_ppp(144.))).is_err()
        );
    }
}
