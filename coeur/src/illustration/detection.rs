//! L'analyse opère sur un rendu rogné où tous les masques sont opaques.
//! Aucune chaîne reconnue n'est enregistrée, même pour les objets retenus.
use super::*;
use crate::{GenreMasque, ImageRvba, LigneLue, OrigineChargee};
use std::collections::{BTreeMap, VecDeque};

pub fn analyse(d: &Document, o: &OrigineChargee) -> Result<ImageRvba, crate::Erreur> {
    image_protegee(d, o, false)
}

pub(crate) fn image_protegee(
    d: &Document,
    o: &OrigineChargee,
    avec_illustration: bool,
) -> Result<ImageRvba, crate::Erreur> {
    let mut copie = d.clone();
    if !avec_illustration {
        copie.illustration = None;
    }
    copie.cotes.clear();
    copie.cadre = None;
    copie.annotations.retain(Annotation::est_un_masque);
    copie.objets.clear();
    for a in &mut copie.annotations {
        if let Annotation::Masque { motif, .. } = a {
            *motif = GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            };
        }
    }
    o.aplatir(&copie)
}

pub fn palette(d: &Document, image: &ImageRvba) -> [Couleur; 5] {
    let mut histogramme = BTreeMap::<[u8; 3], (u32, Couleur)>::new();
    let z = d.zone_gardee();
    let pas = (image.largeur().max(image.hauteur()) / 300).max(1) as usize;
    let masques: Vec<_> = masques(d).collect();
    for y in (0..image.hauteur()).step_by(pas) {
        for x in (0..image.largeur()).step_by(pas) {
            let [r, v, b, a] = image.pixel(x, y);
            if a != 255
                || masques
                    .iter()
                    .any(|m| dans(*m, Point::new((x + z.x) as f32, (y + z.y) as f32)))
            {
                continue;
            }
            let e = histogramme
                .entry([r / 16, v / 16, b / 16])
                .or_insert((0, Couleur::opaque(r, v, b)));
            e.0 += 1;
        }
    }
    let mut couleurs: Vec<_> = histogramme.into_values().collect();
    couleurs.sort_by_key(|e| std::cmp::Reverse(e.0));
    let defaut = Style::default().palette;
    let Some(&(_, papier)) = couleurs.first() else {
        return defaut;
    };
    let encre = papier.encre_lisible();
    let accent = couleurs
        .iter()
        .find(|(_, c)| {
            c.r.max(c.b).max(c.v) - c.r.min(c.b).min(c.v) > 52 && distance(*c, papier) > 92
        })
        .map_or(defaut[4], |e| e.1);
    let teinte = |k: u16| {
        let v = |a: u8, b: u8| ((u16::from(a) * (100 - k) + u16::from(b) * k) / 100) as u8;
        Couleur::opaque(
            v(papier.r, encre.r),
            v(papier.v, encre.v),
            v(papier.b, encre.b),
        )
    };
    [papier, teinte(14), teinte(37), teinte(64), accent]
}
fn distance(a: Couleur, b: Couleur) -> u16 {
    u16::from(a.r.abs_diff(b.r)) + u16::from(a.v.abs_diff(b.v)) + u16::from(a.b.abs_diff(b.b))
}
fn cadre([x, y, w, h]: [f32; 4], z: RectPx) -> Option<RectPx> {
    if ![x, y, w, h].iter().all(|v| v.is_finite()) || w <= 0. || h <= 0. {
        return None;
    }
    let a = (x.floor() as u32).saturating_sub(2);
    let b = (y.floor() as u32).saturating_sub(2);
    let r = ((x + w).ceil() as u32).saturating_add(2).min(z.largeur);
    let s = ((y + h).ceil() as u32).saturating_add(2).min(z.hauteur);
    if a >= r || b >= s {
        return None;
    }
    Some(RectPx {
        x: z.x + a,
        y: z.y + b,
        largeur: r - a,
        hauteur: s - b,
    })
}

/// Composantes connexes d'une grille d'encre. Sa définition est bornée
/// indépendamment de la densité de la capture. Les grandes nappes unies
/// sont des fonds et non des propositions de remplacement.
fn composants(image: &ImageRvba, z: RectPx, style: &Style) -> Vec<(RectPx, Role)> {
    let pas = (image.largeur().max(image.hauteur()) / 640).max(4);
    let (nx, ny) = (image.largeur().div_ceil(pas), image.hauteur().div_ceil(pas));
    let mut grille = vec![0u8; (nx * ny) as usize];
    let fond = style.palette[0];
    for y in 0..ny {
        for x in 0..nx {
            let mut n = 0;
            for dy in [0, pas / 2, pas - 1] {
                for dx in [0, pas / 2, pas - 1] {
                    let [r, v, b, a] = image.pixel(
                        (x * pas + dx).min(image.largeur() - 1),
                        (y * pas + dy).min(image.hauteur() - 1),
                    );
                    if a != 0
                        && distance(Couleur::opaque(r, v, b), fond)
                            > u16::from(4 - style.detail) * 30
                    {
                        n += 1;
                    }
                }
            }
            if n >= (4 - style.detail) {
                grille[(y * nx + x) as usize] = n;
            }
        }
    }
    let mut resultat = vec![];
    for debut in 0..grille.len() {
        if grille[debut] == 0 {
            continue;
        }
        let mut file = VecDeque::from([debut as u32]);
        let (mut x0, mut y0, mut x1, mut y1, mut n) = (nx, ny, 0, 0, 0);
        while let Some(i) = file.pop_front() {
            if std::mem::take(&mut grille[i as usize]) == 0 {
                continue;
            }
            let (x, y) = (i % nx, i / nx);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + 1);
            y1 = y1.max(y + 1);
            n += 1;
            if x > 0 {
                file.push_back(i - 1)
            }
            if x + 1 < nx {
                file.push_back(i + 1)
            }
            if y > 0 {
                file.push_back(i - nx)
            }
            if y + 1 < ny {
                file.push_back(i + nx)
            }
        }
        let w = (x1 * pas).min(z.largeur) - x0 * pas;
        let h = (y1 * pas).min(z.hauteur) - y0 * pas;
        if n < 3 || w < 6 || h < 6 || (w > z.largeur * 3 / 4 && h > z.hauteur / 3) {
            continue;
        }
        let role = if h <= pas * 11 && w > h * 2 {
            Role::Bouton
        } else if h <= pas * 10 && w <= pas * 10 {
            Role::Icone
        } else {
            Role::Image
        };
        resultat.push((
            RectPx {
                x: z.x + x0 * pas,
                y: z.y + y0 * pas,
                largeur: w,
                hauteur: h,
            },
            role,
        ));
        if resultat.len() >= 2048 {
            break;
        }
    }
    resultat
}

pub fn propositions(
    d: &Document,
    image: &ImageRvba,
    lignes: &[LigneLue],
    style: &Style,
) -> Vec<Objet> {
    let z = d.zone_gardee();
    if (z.largeur, z.hauteur) != (image.largeur(), image.hauteur()) || !style.valide() {
        return vec![];
    }
    let masques: Vec<_> = masques(d).collect();
    let points: Vec<_> = cibles(d).collect();
    let libre = |r| !masques.iter().any(|m| touche(r, *m));
    let mut zones = vec![];
    let mut colonnes = BTreeMap::<u32, usize>::new();
    for ligne in lignes.iter().take(4096) {
        let mut ajouter = |b| {
            if let Some(r) = cadre(b, z)
                && libre(r)
            {
                *colonnes.entry(r.x / 8).or_default() += 1;
                zones.push(r);
            }
        };
        if style.detail == 3 && !ligne.mots.is_empty() {
            for m in ligne.mots.iter().take(128) {
                ajouter(m.cadre);
            }
        } else {
            ajouter(ligne.cadre);
        }
        if zones.len() >= 4096 {
            break;
        }
    }
    let mut formes = vec![];
    for r in zones {
        let entete = r.y - z.y < z.hauteur / 9;
        let tableau = colonnes[&(r.x / 8)] >= 3;
        let role = if entete {
            Role::Entete
        } else if tableau {
            Role::Tableau
        } else {
            Role::Texte
        };
        if (tableau && !style.tableaux) || (!tableau && !style.textes) {
            continue;
        }
        if style.detail == 1 && r.largeur < r.hauteur * 2 {
            continue;
        }
        formes.push((r, role));
    }
    if style.boutons || style.images {
        for (r, role) in composants(image, z, style) {
            if !libre(r)
                || (role == Role::Bouton && !style.boutons)
                || (role != Role::Bouton && !style.images)
            {
                continue;
            }
            if formes.iter().any(|(t, _)| touche(*t, r)) {
                if role != Role::Bouton
                    || !formes
                        .iter()
                        .any(|(t, _)| contient(r, *t) && r.hauteur > t.hauteur + 4)
                {
                    continue;
                }
                formes.retain(|(t, _)| !contient(r, *t));
            }
            formes.push((r, role));
        }
    }
    formes.sort_by_key(|(r, _)| (r.y, r.x));
    formes
        .into_iter()
        .enumerate()
        .map(|(i, (cadre, role))| {
            let (forme, couleur) = match role {
                Role::Icone => (Forme::Disque, 2),
                Role::Image => (style.forme_image, 1),
                Role::Bouton => (style.forme_bouton, 4),
                Role::Entete => (style.forme_texte, 3),
                _ => (style.forme_texte, 2),
            };
            let conserve = (role == Role::Entete && style.garder_entetes)
                || (style.garder_cibles && points.iter().any(|p| dans(cadre, *p)));
            Objet {
                id: i as u64 + 1,
                cadre,
                forme,
                couleur,
                role,
                conserve,
                a_revoir: false,
            }
        })
        .collect()
}
