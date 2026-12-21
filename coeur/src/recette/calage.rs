use super::*;
// Des motifs de 9 × 9 indépendants des objets contrôlés. Les aplats,
// répétitions et candidats ex aequo ne donnent jamais de position.
const R: i32 = 4;
const RECHERCHE: i32 = 48;
fn motif(p: Point) -> Option<RectPx> {
    Some(RectPx {
        x: p[0].checked_sub(R as u32)?,
        y: p[1].checked_sub(R as u32)?,
        largeur: 9,
        hauteur: 9,
    })
}
fn admissible(a: &ImageRvba, p: Point, plan: &Plan) -> bool {
    let Some(r) = motif(p) else { return false };
    if !contient(entier(a), r) || plan.zones.iter().any(|z| croise(z.cadre, r)) {
        return false;
    }
    let mut x = false;
    let mut y = false;
    for j in r.y..r.y + 8 {
        for i in r.x..r.x + 8 {
            let c = a.pixel(i, j);
            x |= delta(c, a.pixel(i + 1, j)) >= 24;
            y |= delta(c, a.pixel(i, j + 1)) >= 24;
            if x && y {
                return true;
            }
        }
    }
    false
}
fn chercher(a: &ImageRvba, b: &ImageRvba, p: Point, k: f64, plan: &Plan) -> Option<[i32; 2]> {
    if !admissible(a, p, plan) {
        return None;
    }
    let [x, y] = p.map(|v| v as i32);
    let projeter = |v: i32| ((v as f64 + 0.5) * k).floor() as i32;
    let mut choix = None;
    let mut meilleur = 81 * 14 + 1;
    let mut second = i32::MAX;
    let mut echantillons = vec![];
    for j in -R..=R {
        for i in -R..=R {
            echantillons.push((x + i, y + j, a.pixel((x + i) as u32, (y + j) as u32)))
        }
    }
    let rayon = RECHERCHE;
    for dy in -rayon..=rayon {
        if projeter(y + dy - R) < 0 || projeter(y + dy + R) >= b.hauteur() as i32 {
            continue;
        }
        'suivant: for dx in -rayon..=rayon {
            if projeter(x + dx - R) < 0 || projeter(x + dx + R) >= b.largeur() as i32 {
                continue;
            }
            // Interdire une lecture possible de données confidentielles,
            // y compris à l'autre extrémité de la plage de recherche.
            if plan.zones.iter().any(|z| {
                z.regle == Regle::Confidentielle
                    && croise(
                        z.cadre,
                        RectPx {
                            x: (x + dx - R - rayon).max(0) as u32,
                            y: (y + dy - R - rayon).max(0) as u32,
                            largeur: (rayon * 2 + 9) as u32,
                            hauteur: (rayon * 2 + 9) as u32,
                        },
                    )
            }) {
                continue;
            }
            let mut cout = 0;
            for &(i, j, c) in &echantillons {
                let d = b.pixel(projeter(i + dx) as u32, projeter(j + dy) as u32);
                cout += i32::from(delta(c, d));
                if cout >= meilleur + 100 {
                    continue 'suivant;
                }
            }
            if cout < meilleur {
                second = meilleur;
                meilleur = cout;
                choix = Some([dx, dy])
            } else {
                second = second.min(cout)
            }
        }
    }
    if second - meilleur < 81 { None } else { choix }
}
fn distants(a: Point, b: Point) -> bool {
    a[0].abs_diff(b[0]).max(a[1].abs_diff(b[1])) >= 16
}
pub(super) fn trouver(
    a: &ImageRvba,
    b: &ImageRvba,
    plan: &Plan,
    k: f64,
) -> Result<([i32; 2], Option<[Point; 2]>), Motif> {
    match plan.calage {
        Calage::Manuel(d) => Ok((d, None)),
        Calage::Reperes([p, q]) => {
            if !distants(p, q) {
                return Err(Motif::Reperes);
            }
            let d = chercher(a, b, p, k, plan).ok_or(Motif::Reperes)?;
            if chercher(a, b, q, k, plan) != Some(d) {
                return Err(Motif::Reperes);
            }
            Ok((d, Some([p, q])))
        }
        Calage::Automatique => {
            // Répartir les recherches dans 4 × 4 secteurs et exiger un consensus.
            let mut votes: Vec<(Point, [i32; 2])> = vec![];
            let pas = (a.largeur().max(a.hauteur()) / 500).max(2) as usize;
            for row in 0..4 {
                for col in 0..4 {
                    let mut essais = 0;
                    'secteur: for y in
                        (row * a.hauteur() / 4..(row + 1) * a.hauteur() / 4).step_by(pas)
                    {
                        for x in (col * a.largeur() / 4..(col + 1) * a.largeur() / 4).step_by(pas) {
                            let p = [x, y];
                            if !admissible(a, p, plan) {
                                continue;
                            }
                            if let Some(d) = chercher(a, b, p, k, plan) {
                                votes.push((p, d));
                                break 'secteur;
                            }
                            essais += 1;
                            if essais >= 2 {
                                break 'secteur;
                            }
                        }
                    }
                }
            }
            for &(p, d) in &votes {
                let groupe: Vec<_> = votes.iter().filter(|v| v.1 == d).collect();
                if groupe.len() * 2 > votes.len()
                    && let Some(q) = groupe.iter().find(|q| distants(p, q.0))
                {
                    return Ok((d, Some([p, q.0])));
                }
            }
            Err(Motif::Reperes)
        }
    }
}
