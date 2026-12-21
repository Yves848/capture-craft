use super::*;
// Un cadre est confirmé par quatre ruptures franches. Le contenu intérieur
// (par exemple le prix ou l'heure) n'entre pas dans la reconnaissance.
fn bord(i: &ImageRvba, vertical: bool, pos: u32, debut: u32, fin: u32) -> u32 {
    if pos == 0 || pos >= if vertical { i.largeur() } else { i.hauteur() } || fin <= debut {
        return 0;
    }
    let lire = |x, y| {
        if vertical {
            i.pixel(x, y)
        } else {
            i.pixel(y, x)
        }
    };
    let n = (fin - debut).min(48);
    (0..n)
        .filter(|j| {
            let p = debut + (fin - debut) * j / n;
            delta(lire(pos - 1, p), lire(pos, p)) >= 18
        })
        .count() as u32
        * 100
        / n
}
fn limites(i: &ImageRvba, vertical: bool, r: RectPx, rayon: u32) -> Option<(u32, u32)> {
    let (a, b, u, v, limite) = if vertical {
        (r.x, r.largeur, r.y, r.hauteur, i.largeur())
    } else {
        (r.y, r.hauteur, r.x, r.largeur, i.hauteur())
    };
    let mut candidats = Vec::new();
    for cote in [a, a + b] {
        let mut positions = vec![];
        for p in cote.saturating_sub(rayon)..=cote.saturating_add(rayon).min(limite) {
            let force = bord(i, vertical, p, u, u + v);
            if force >= 35 {
                positions.push((p, force))
            }
        }
        candidats.push(positions);
    }
    let mut solutions = vec![];
    for &(x, f) in &candidats[0] {
        for &(y, g) in &candidats[1] {
            if y <= x + 1 || (y - x).abs_diff(b) > rayon {
                continue;
            }
            let cout =
                2 * (y - x).abs_diff(b) + x.abs_diff(a) + y.abs_diff(a + b) + (200 - f - g) / 8;
            solutions.push((cout, x, y))
        }
    }
    solutions.sort_unstable();
    let &(score, x, y) = solutions.first()?;
    if solutions.get(1).is_some_and(|v| v.0 == score) {
        return None;
    }
    Some((x, y - x))
}
pub(super) fn retrouver(a: &ImageRvba, b: &ImageRvba, r: RectPx, plan: &Plan) -> Option<RectPx> {
    if r.largeur < 3 || r.hauteur < 3 {
        return None;
    }
    for v in [true, false] {
        limites(a, v, r, 0)?;
    }
    let (x, largeur) = limites(b, true, r, 48)?;
    let (y, hauteur) = limites(b, false, RectPx { x, largeur, ..r }, 48)?;
    let s = RectPx {
        x,
        y,
        largeur,
        hauteur,
    };
    if !contient(entier(b), s)
        || plan.zones.iter().any(|z| {
            matches!(z.regle, Regle::Confidentielle | Regle::Ignoree) && croise(z.cadre, s)
        })
    {
        return None;
    }
    for v in [true, false] {
        limites(b, v, s, 0)?;
    }
    Some(s)
}
