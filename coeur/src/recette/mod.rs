//! Recette ponctuelle sur deux rendus aplatis. Toutes les mesures sont dans
//! le repère de la référence. Le zoom de la vue n'entre jamais dans le calcul.
mod calage;
mod composants;
use crate::{ImageRvba, RectPx, comparaison};
use serde::{Deserialize, Serialize};
pub type Point = [u32; 2];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regle {
    Stricte,
    Geometrie,
    Dynamique,
    Mobile,
    Couleur,
    Ignoree,
    Confidentielle,
}
impl Regle {
    pub const TOUTES: [Self; 7] = [
        Self::Stricte,
        Self::Geometrie,
        Self::Dynamique,
        Self::Mobile,
        Self::Couleur,
        Self::Ignoree,
        Self::Confidentielle,
    ];
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub cadre: RectPx,
    pub regle: Regle,
    pub tolerance: u8,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Calage {
    Automatique,
    Reperes([Point; 2]),
    Manuel([i32; 2]),
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub calage: Calage,
    /// Pixels par unité logique, respectivement référence et observation.
    pub echelles: [f64; 2],
    pub zones: Vec<Zone>,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            calage: Calage::Automatique,
            echelles: [1., 1.],
            zones: vec![],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Etat {
    Conforme,
    Tolere,
    Ecart,
    NonVerifie,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motif {
    Reperes,
    Echelle,
    HorsCadre,
    Conflit,
    Ambigu,
    Vide,
    Limite,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mesure {
    pub zone: Zone,
    pub observe: Option<RectPx>,
    pub pixels: u64,
    pub canal: u8,
    pub etat: Etat,
    pub motif: Option<Motif>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bilan {
    pub translation: [i32; 2],
    pub comparable: RectPx,
    pub reperes: Option<[Point; 2]>,
    pub mesures: Vec<Mesure>,
    pub etat: Etat,
}
pub struct Revue {
    pub bilan: Bilan,
    pub reference: ImageRvba,
    pub observation: ImageRvba,
}
pub fn entier(i: &ImageRvba) -> RectPx {
    RectPx {
        x: 0,
        y: 0,
        largeur: i.largeur(),
        hauteur: i.hauteur(),
    }
}
fn contient(a: RectPx, b: RectPx) -> bool {
    b.largeur > 0
        && b.hauteur > 0
        && a.x <= b.x
        && a.y <= b.y
        && b.x as u64 + b.largeur as u64 <= a.x as u64 + a.largeur as u64
        && b.y as u64 + b.hauteur as u64 <= a.y as u64 + a.hauteur as u64
}
fn croise(a: RectPx, b: RectPx) -> bool {
    a.x < b.x.saturating_add(b.largeur)
        && b.x < a.x.saturating_add(a.largeur)
        && a.y < b.y.saturating_add(b.hauteur)
        && b.y < a.y.saturating_add(a.hauteur)
}
fn delta(a: [u8; 4], b: [u8; 4]) -> u8 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| x.abs_diff(y))
        .max()
        .unwrap_or(0)
}
pub fn verifier_plan(plan: &Plan, cadre: RectPx) -> Result<(), Motif> {
    if plan.zones.len() > 128 {
        return Err(Motif::Limite);
    }
    if plan.echelles.iter().any(|e| !(0.25..=8.).contains(e)) {
        return Err(Motif::Echelle);
    }
    for (n, z) in plan.zones.iter().enumerate() {
        if !contient(cadre, z.cadre) {
            return Err(Motif::HorsCadre);
        }
        if plan.zones[..n].iter().any(|v| croise(v.cadre, z.cadre)) {
            return Err(Motif::Conflit);
        }
    }
    Ok(())
}
const APLAT: [u8; 4] = [27, 30, 42, 255];
fn image(i: &ImageRvba, data: Vec<u8>) -> ImageRvba {
    ImageRvba::new(i.largeur(), i.hauteur(), data)
        .expect("dimensions")
        .avec_densite(i.densite())
}
/// L'aplat protège aussi les canaux invisibles des deux images.
pub fn proteger(i: &ImageRvba, zones: &[Zone]) -> ImageRvba {
    let mut data = i.octets().to_vec();
    for z in zones.iter().filter(|z| z.regle == Regle::Confidentielle) {
        if let Some((x, y, x1, y1)) = z.cadre.dans(i.largeur(), i.hauteur()) {
            for ligne in y..y1 {
                let k = (ligne as usize * i.largeur() as usize + x as usize) * 4;
                for dest in data[k..k + (x1 - x) as usize * 4].chunks_exact_mut(4) {
                    dest.copy_from_slice(&APLAT)
                }
            }
        }
    }
    image(i, data)
}
pub fn contours(i: &ImageRvba, seuil: u8) -> ImageRvba {
    let mut data = vec![0; i.octets().len()];
    let w = i.largeur() as usize * 4;
    for y in 1..i.hauteur() as usize {
        for x in 1..i.largeur() as usize {
            let k = y * w + 4 * x;
            if (0..4).any(|c| {
                [4, w]
                    .iter()
                    .any(|d| i.octets()[k + c].abs_diff(i.octets()[k + c - d]) >= seuil.max(1))
            }) {
                data[k..k + 4].copy_from_slice(&[62, 159, 255, 255]);
            }
        }
    }
    image(i, data)
}
fn redresser(
    a: &ImageRvba,
    b: &ImageRvba,
    k: f64,
    [dx, dy]: [i32; 2],
    zones: &[Zone],
) -> Result<(ImageRvba, RectPx), Motif> {
    let axe = |longueur: u32, decalage: i32, max: u32| -> Vec<u32> {
        (0..longueur)
            .map(|x| {
                let p = ((x as f64 + decalage as f64 + 0.5) * k).floor();
                if p < 0. || p >= max as f64 {
                    u32::MAX
                } else {
                    p as u32
                }
            })
            .collect()
    };
    let xs = axe(a.largeur(), dx, b.largeur());
    let ys = axe(a.hauteur(), dy, b.hauteur());
    let commun = |v: &[u32]| -> Result<(u32, u32), Motif> {
        let p = v
            .iter()
            .position(|&x| x != u32::MAX)
            .ok_or(Motif::HorsCadre)?;
        Ok((
            p as u32,
            v[p..].iter().take_while(|&&x| x != u32::MAX).count() as u32,
        ))
    };
    let (x, largeur) = commun(&xs)?;
    let (y, hauteur) = commun(&ys)?;
    let comparable = RectPx {
        x,
        y,
        largeur,
        hauteur,
    };
    if largeur as u64 * hauteur as u64 * 2 < a.largeur() as u64 * a.hauteur() as u64 {
        return Err(Motif::HorsCadre);
    }
    if zones.iter().any(|z| {
        !matches!(z.regle, Regle::Ignoree | Regle::Confidentielle) && !contient(comparable, z.cadre)
    }) {
        return Err(Motif::HorsCadre);
    }
    let mut data = vec![0; a.octets().len()];
    // Écarter les zones privées avant toute lecture de la candidate.
    for z in zones.iter().filter(|z| z.regle == Regle::Confidentielle) {
        let r = z.cadre;
        for y in r.y..r.y + r.hauteur {
            let k = (y as usize * a.largeur() as usize + r.x as usize) * 4;
            for p in data[k..k + r.largeur as usize * 4].chunks_exact_mut(4) {
                p.copy_from_slice(&APLAT)
            }
        }
    }
    for (ligne, y) in data.chunks_exact_mut(xs.len() * 4).zip(ys) {
        for (p, &x) in ligne.chunks_exact_mut(4).zip(&xs) {
            if p[3] == 0 {
                if x == u32::MAX || y == u32::MAX {
                    p.copy_from_slice(&APLAT)
                } else {
                    p.copy_from_slice(&b.pixel(x, y))
                }
            }
        }
    }
    Ok((image(a, data), comparable))
}
fn etat(d: u32, t: u8) -> Etat {
    if d == 0 {
        Etat::Conforme
    } else if d <= t.into() {
        Etat::Tolere
    } else {
        Etat::Ecart
    }
}
/// Un écart de couleur au milieu d'un aplat, dans les deux vues : le lissage
/// des bords, qui change avec la densité, ne peut pas l'expliquer.
fn ecart_en_aplat(a: &ImageRvba, b: &ImageRvba, zone: Zone) -> bool {
    let r = zone.cadre;
    let plat = |i: &ImageRvba, x: u32, y: u32| {
        let c = i.pixel(x, y);
        (y.saturating_sub(1)..(y + 2).min(i.hauteur())).all(|v| {
            (x.saturating_sub(1)..(x + 2).min(i.largeur()))
                .all(|u| delta(i.pixel(u, v), c) <= zone.tolerance)
        })
    };
    (r.y..r.y + r.hauteur).any(|y| {
        (r.x..r.x + r.largeur).any(|x| {
            delta(a.pixel(x, y), b.pixel(x, y)) > zone.tolerance && plat(a, x, y) && plat(b, x, y)
        })
    })
}
fn mesurer(a: &ImageRvba, b: &ImageRvba, zone: Zone, plan: &Plan) -> Mesure {
    let r = zone.cadre;
    let mut m = Mesure {
        zone,
        observe: Some(r),
        pixels: 0,
        canal: 0,
        etat: Etat::Conforme,
        motif: None,
    };
    // Deux densités ne donnent jamais les mêmes pixels, même sans changement :
    // une règle qui exige l'identité n'a pas de verdict (ADR 0079).
    let densites = plan.echelles[0] != plan.echelles[1];
    if densites && matches!(zone.regle, Regle::Stricte | Regle::Mobile) {
        m.motif = Some(Motif::Echelle);
        m.etat = Etat::NonVerifie;
        m.observe = None;
        return m;
    }
    for y in r.y..r.y + r.hauteur {
        for x in r.x..r.x + r.largeur {
            let d = delta(a.pixel(x, y), b.pixel(x, y));
            m.canal = m.canal.max(d);
            m.pixels += u64::from(d != 0);
        }
    }
    match zone.regle {
        Regle::Stricte => m.etat = etat(m.canal.into(), 0),
        Regle::Couleur => {
            m.etat = etat(m.canal.into(), zone.tolerance);
            if densites && m.etat == Etat::Ecart && !ecart_en_aplat(a, b, zone) {
                m.motif = Some(Motif::Echelle);
                m.etat = Etat::NonVerifie;
            }
        }
        Regle::Geometrie | Regle::Dynamique | Regle::Mobile => {
            m.observe = composants::retrouver(a, b, r, plan);
            if let Some(s) = m.observe {
                let position = s.x.abs_diff(r.x).max(s.y.abs_diff(r.y));
                let taille = s
                    .largeur
                    .abs_diff(r.largeur)
                    .max(s.hauteur.abs_diff(r.hauteur));
                m.etat = etat(position.max(taille), zone.tolerance);
                if zone.regle == Regle::Mobile
                    && (taille > 0
                        || (0..r.hauteur).any(|y| {
                            (0..r.largeur)
                                .any(|x| a.pixel(r.x + x, r.y + y) != b.pixel(s.x + x, s.y + y))
                        }))
                {
                    m.etat = Etat::Ecart
                }
                if zone.regle == Regle::Dynamique && m.etat == Etat::Conforme && m.pixels > 0 {
                    m.etat = Etat::Tolere
                }
            } else {
                m.motif = Some(Motif::Ambigu);
                m.etat = Etat::NonVerifie
            }
        }
        Regle::Ignoree | Regle::Confidentielle => unreachable!(),
    }
    m
}
pub fn verifier(a: &ImageRvba, b: &ImageRvba, plan: &Plan) -> Result<Revue, Motif> {
    verifier_plan(plan, entier(a))?;
    if a.octets().len() > 256 * 1024 * 1024 || b.octets().len() > 256 * 1024 * 1024 {
        return Err(Motif::Limite);
    }
    let k = plan.echelles[1] / plan.echelles[0];
    let (translation, reperes) = calage::trouver(a, b, plan, k)?;
    let reference = proteger(a, &plan.zones);
    let (observation, comparable) = redresser(a, b, k, translation, &plan.zones)?;
    let mut mesures = vec![];
    for z in &plan.zones {
        if !matches!(z.regle, Regle::Ignoree | Regle::Confidentielle) {
            mesures.push(mesurer(&reference, &observation, *z, plan));
        }
    }
    // Sans règle de composant, réutiliser les régions connexes de la comparaison.
    if mesures.is_empty() {
        if plan.echelles[0] != plan.echelles[1] {
            return Err(Motif::Echelle);
        }
        let mut regles = comparaison::Regles {
            zones: plan
                .zones
                .iter()
                .map(|z| comparaison::Zone {
                    regle: comparaison::Regle::Ignoree,
                    cadre: z.cadre,
                })
                .collect(),
            ..Default::default()
        };
        let r = comparable;
        for cadre in [
            RectPx {
                largeur: r.x,
                ..entier(a)
            },
            RectPx {
                hauteur: r.y,
                ..entier(a)
            },
            RectPx {
                x: r.x + r.largeur,
                largeur: a.largeur() - r.x - r.largeur,
                ..entier(a)
            },
            RectPx {
                y: r.y + r.hauteur,
                hauteur: a.hauteur() - r.y - r.hauteur,
                ..entier(a)
            },
        ] {
            if cadre.largeur > 0 && cadre.hauteur > 0 {
                regles.zones.push(comparaison::Zone {
                    regle: comparaison::Regle::Ignoree,
                    cadre,
                })
            }
        }
        let resultat =
            comparaison::comparer(&reference, &observation, &regles).map_err(|e| match e {
                comparaison::Refus::SurfaceVide => Motif::Vide,
                _ => Motif::Limite,
            })?;
        if resultat.regions.len() > 4096 {
            return Err(Motif::Limite);
        }
        for e in resultat.regions {
            let zone = Zone {
                cadre: e.cadre,
                regle: Regle::Stricte,
                tolerance: 0,
            };
            mesures.push(Mesure {
                zone,
                observe: Some(e.cadre),
                pixels: e.pixels,
                canal: 0,
                etat: Etat::Ecart,
                motif: None,
            });
        }
    }
    let etat = mesures
        .iter()
        .map(|m| m.etat)
        .max_by_key(|e| *e as u8)
        .unwrap_or(Etat::Conforme);
    Ok(Revue {
        bilan: Bilan {
            translation,
            comparable,
            reperes,
            mesures,
            etat,
        },
        reference,
        observation,
    })
}
/// Image autonome, sans données originales incorporées.
pub fn annoter(r: &Revue) -> ImageRvba {
    let i = &r.observation;
    let mut data = i.octets().to_vec();
    for m in &r.bilan.mesures {
        if m.etat == Etat::Conforme {
            continue;
        }
        for (cadre, c) in [
            (Some(m.zone.cadre), [45, 116, 220, 255]),
            (m.observe, [232, 84, 53, 255]),
        ] {
            let Some(z) = cadre else { continue };
            let mut poser = |x: u32, y: u32| {
                let k = (y as usize * i.largeur() as usize + x as usize) * 4;
                data[k..k + 4].copy_from_slice(&c)
            };
            for x in z.x..z.x + z.largeur {
                poser(x, z.y);
                poser(x, z.y + z.hauteur - 1)
            }
            for y in z.y..z.y + z.hauteur {
                poser(z.x, y);
                poser(z.x + z.largeur - 1, y)
            }
        }
    }
    image(i, data)
}
#[cfg(test)]
mod tests;
