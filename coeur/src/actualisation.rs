//! Propositions locales sur les pixels déjà protégés. Ce module n'a pas
//! accès à l'original. Aucun déplacement n'est appliqué par le calcul.
use crate::{Annotation, Document, ImageRvba, LigneLue, Point, Rect, RectPx, Trace, ZoneMasque};

pub fn cible(a: &Annotation) -> Option<Point> {
    match a {
        Annotation::Fleche { vers, .. } | Annotation::Ligne { vers, .. } => Some(*vers),
        Annotation::Etape { centre, .. } => Some(*centre),
        Annotation::Texte {
            pointe: Some(p), ..
        } => Some(*p),
        Annotation::Loupe { zone, .. } => Some(centre(*zone)),
        Annotation::Masque { zone, .. } => Some(centre(zone.englobant())),
        Annotation::Projecteur { zone, .. }
        | Annotation::Rectangle { zone, .. }
        | Annotation::Ellipse { zone, .. }
        | Annotation::Tampon { zone, .. } => Some(zone.centre()),
        _ => a.boite().map(|b| b.centre()),
    }
}

fn centre(r: RectPx) -> Point {
    Point::new(
        r.x as f32 + r.largeur as f32 * 0.5,
        r.y as f32 + r.hauteur as f32 * 0.5,
    )
}

fn pixels(z: &mut RectPx, k: f32) {
    let x = (z.x as f32 * k).floor() as u32;
    let y = (z.y as f32 * k).floor() as u32;
    z.largeur = ((z.x.saturating_add(z.largeur) as f32 * k).ceil() as u32)
        .saturating_sub(x)
        .max(1);
    z.hauteur = ((z.y.saturating_add(z.hauteur) as f32 * k).ceil() as u32)
        .saturating_sub(y)
        .max(1);
    z.x = x;
    z.y = y;
}

/// La mise à l'échelle est uniforme et toujours annoncée. Les masques
/// rectangulaires s'étendent jusqu'au pixel entier qui couvre leur bord.
pub fn adapter(d: &mut Document, k: f32) {
    if k.is_finite()
        && k > 0.
        && let Some(i) = &mut d.illustration
    {
        i.approbation = None;
        for objet in &mut i.objets {
            pixels(&mut objet.cadre, k);
            objet.a_revoir = true;
        }
    }
    if k == 1. || !k.is_finite() || k <= 0. {
        return;
    }
    for c in &mut d.cotes {
        for p in [&mut c.a, &mut c.b, &mut c.c] {
            *p = p.map(|v| (v as f32 * k).round() as u32);
        }
        if let Some(s) = &mut c.echelle {
            *s *= f64::from(k);
        }
    }
    let point = |p: &mut Point| {
        p.x *= k;
        p.y *= k;
    };
    let zone = |r: &mut Rect| {
        r.x *= k;
        r.y *= k;
        r.largeur *= k;
        r.hauteur *= k;
    };
    let trace = |t: &mut Trace| t.epaisseur *= k;
    if let Some(z) = &mut d.rognage {
        pixels(z, k);
    }
    if let Some(r) = &mut d.reperes {
        for x in r.verticaux.iter_mut().chain(&mut r.horizontaux) {
            *x *= k;
        }
    }
    for a in &mut d.annotations {
        match a {
            Annotation::Ligne {
                de, vers, trace: t, ..
            } => {
                point(de);
                point(vers);
                trace(t);
            }
            Annotation::Fleche {
                de,
                vers,
                milieu,
                trace: t,
                ..
            } => {
                point(de);
                point(vers);
                if let Some(p) = milieu {
                    point(p)
                }
                trace(t);
            }
            Annotation::Rectangle {
                zone: z, trace: t, ..
            }
            | Annotation::Ellipse {
                zone: z, trace: t, ..
            } => {
                zone(z);
                if let Some(t) = t {
                    trace(t)
                }
            }
            Annotation::Crayon {
                points, trace: t, ..
            }
            | Annotation::Surligneur { points, trace: t } => {
                for p in points {
                    point(p)
                }
                trace(t);
            }
            Annotation::Masque { zone: z, .. } => match z {
                ZoneMasque::Rectangle(r) | ZoneMasque::Ellipse(r) => pixels(r, k),
                ZoneMasque::Contour(v) => {
                    for p in v {
                        p.x = (p.x as f32 * k).round() as u32;
                        p.y = (p.y as f32 * k).round() as u32;
                    }
                }
            },
            Annotation::Texte {
                position,
                taille,
                pointe,
                contour,
                bord,
                ..
            } => {
                point(position);
                *taille *= k;
                if let Some(p) = pointe {
                    point(p)
                }
                for t in [contour, bord].into_iter().flatten() {
                    trace(t)
                }
            }
            Annotation::Etape { centre, taille, .. } => {
                point(centre);
                *taille *= k;
            }
            Annotation::Projecteur { zone: z, .. } | Annotation::Tampon { zone: z, .. } => zone(z),
            Annotation::Loupe {
                zone: z,
                centre,
                trace: t,
                ..
            } => {
                pixels(z, k);
                point(centre);
                trace(t);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposition {
    pub point: Point,
    pub libelle: Option<String>,
    pub renomme: bool,
}
fn mots(lignes: &[LigneLue]) -> impl Iterator<Item = (&str, [f32; 4])> {
    lignes.iter().flat_map(|l| {
        l.mots
            .iter()
            .map(|m| (m.texte.as_str(), m.cadre))
            .chain(l.mots.is_empty().then_some((l.texte.as_str(), l.cadre)))
    })
}

fn distance(p: Point, [x, y, l, h]: [f32; 4]) -> f32 {
    (p.x - p.x.clamp(x, x + l.max(0.))).hypot(p.y - p.y.clamp(y, y + h.max(0.)))
}

fn proche(p: Point, lignes: &[LigneLue]) -> Option<(&str, [f32; 4])> {
    mots(lignes)
        .filter(|(s, r)| !s.trim().is_empty() && distance(p, *r) <= 28.)
        .min_by(|a, b| distance(p, a.1).total_cmp(&distance(p, b.1)))
}

/// Les libellés identiques restent des choix distincts. Un mot remplacé
/// à l'emplacement attendu ne vaut jamais preuve d'identité.
pub fn par_texte(
    p: Point,
    avant: &[LigneLue],
    apres: &[LigneLue],
    k: f32,
) -> Option<(String, Vec<Proposition>)> {
    let (texte, [x, y, w, h]) = proche(p, avant)?;
    let normal = texte.to_lowercase();
    let mut candidats: Vec<_> = mots(apres)
        .filter(|(s, _)| s.to_lowercase() == normal)
        .take(16)
        .map(|(s, [u, v, l, t])| Proposition {
            point: Point::new(
                u + l / 2. + (p.x - x - w / 2.) * k,
                v + t / 2. + (p.y - y - h / 2.) * k,
            ),
            libelle: Some(s.into()),
            renomme: false,
        })
        .collect();
    if candidats.is_empty()
        && let Some((s, _)) = proche(Point::new(p.x * k, p.y * k), apres)
    {
        candidats.push(Proposition {
            point: Point::new(p.x * k, p.y * k),
            libelle: Some(s.into()),
            renomme: true,
        });
    }
    Some((texte.to_owned(), candidats))
}

/// Une empreinte locale autour de la cible. Les aplats, vides de détail,
/// n'identifient rien. On présente les ex æquo éloignés, sans en choisir un.
pub fn par_voisinage(p: Point, avant: &ImageRvba, apres: &ImageRvba, k: f32) -> Vec<Proposition> {
    let (x, y) = (p.x.round() as i32, p.y.round() as i32);
    let mut echantillons = Vec::new();
    for dy in (-12..=12).step_by(4) {
        for dx in (-12..=12).step_by(4) {
            let Some([r, g, b, a]) = lire(avant, x + dx, y + dy) else {
                continue;
            };
            if a == 255 {
                echantillons.push((
                    (dx as f32 * k).round() as i32,
                    (dy as f32 * k).round() as i32,
                    [r, g, b],
                ));
            }
        }
    }
    let Some((_, _, c)) = echantillons.first() else {
        return vec![];
    };
    if echantillons.len() < 12 || !echantillons.iter().any(|(_, _, p)| ecart(*c, *p) > 90) {
        return vec![];
    }
    let (cx, cy) = ((p.x * k).round() as i32, (p.y * k).round() as i32);
    let max = echantillons.len() as u32 * 15;
    let mut valeurs = Vec::new();
    for v in (cy - 96).max(0)..=(cy + 96).min(apres.hauteur() as i32 - 1) {
        'colonne: for u in (cx - 96).max(0)..=(cx + 96).min(apres.largeur() as i32 - 1) {
            let mut somme = 0;
            for (dx, dy, p) in &echantillons {
                let Some([r, g, b, 255]) = lire(apres, u + dx, v + dy) else {
                    continue 'colonne;
                };
                somme += ecart(*p, [r, g, b]);
                if somme > max {
                    continue 'colonne;
                }
            }
            valeurs.push((somme, (u - cx).abs() + (v - cy).abs(), u, v));
        }
    }
    valeurs.sort_unstable();
    let Some(&(meilleur, ..)) = valeurs.first() else {
        return vec![];
    };
    let mut choix: Vec<Proposition> = vec![];
    for (score, _, x, y) in valeurs {
        if score > meilleur + max / 5 || choix.len() >= 6 {
            break;
        }
        if choix
            .iter()
            .all(|c| (c.point.x - x as f32).hypot(c.point.y - y as f32) > 14.)
        {
            choix.push(Proposition {
                point: Point::new(x as f32, y as f32),
                libelle: None,
                renomme: false,
            });
        }
    }
    choix
}
fn ecart(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.into_iter()
        .zip(b)
        .map(|(a, b)| u32::from(a.abs_diff(b)))
        .sum()
}
fn lire(image: &ImageRvba, x: i32, y: i32) -> Option<[u8; 4]> {
    (x >= 0 && y >= 0 && (x as u32) < image.largeur() && (y as u32) < image.hauteur())
        .then(|| image.pixel(x as u32, y as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deux_commandes_et_un_changement_de_nom_demandent_un_choix() {
        let ligne = |texte: &str, x: f32| LigneLue {
            texte: texte.into(),
            cadre: [x, 4., 40., 18.],
            mots: vec![],
        };
        let avant = [ligne("Exporter", 6.)];
        let p = Point::new(22., 9.);
        let (_, v) = par_texte(
            p,
            &avant,
            &[ligne("Exporter", 28.), ligne("Exporter", 100.)],
            1.,
        )
        .unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].point, Point::new(44., 9.));
        let (_, v) = par_texte(p, &avant, &[ligne("Télécharger", 6.)], 1.).unwrap();
        assert!(v[0].renomme);
        assert!(par_texte(p, &avant, &[], 1.).unwrap().1.is_empty());
    }
    #[test]
    fn une_icone_change_de_place_mais_un_aplat_ne_donne_pas_d_indice() {
        let icone = |x: usize| {
            let mut pixels = [255; 4].repeat(128 * 64);
            for j in 17..32 {
                for i in x..x + 14 {
                    if i == x + 2 || j == 19 || j >= 26 {
                        pixels[(j * 128 + i) * 4] = 0;
                    }
                }
            }
            ImageRvba::new(128, 64, pixels).unwrap()
        };
        let v = par_voisinage(Point::new(22., 23.), &icone(20), &icone(67), 1.);
        assert!(!v.is_empty() && (v[0].point.x - 69.).abs() < 3.);
        assert!(par_voisinage(Point::new(95., 24.), &icone(20), &icone(67), 1.).is_empty());
    }
}
