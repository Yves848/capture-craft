//! L'analyse opère sur un rendu rogné où tous les masques sont opaques.
//! Aucune chaîne reconnue n'est enregistrée, même pour les objets retenus.
use super::*;
use crate::{GenreMasque, ImageRvba, LigneLue, OrigineChargee};
use std::{borrow::Cow, collections::BTreeMap};

pub fn analyse(d: &Document, o: &OrigineChargee) -> Result<ImageRvba, crate::Erreur> {
    image_protegee(d, o, false)
}

/// L'image telle que l'étape la montre, moins les annotations : une flèche ou un cadre posés sur
/// un mot empêchent de le lire, et le lecteur le voit quand même. Les masques y sont opaques.
pub fn sans_annotations(d: &Document, o: &OrigineChargee) -> Result<ImageRvba, crate::Erreur> {
    image_protegee(d, o, true)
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
pub(super) fn distance(a: Couleur, b: Couleur) -> u16 {
    u16::from(a.r.abs_diff(b.r)) + u16::from(a.v.abs_diff(b.v)) + u16::from(a.b.abs_diff(b.b))
}
/// La part de `a` que `b` recouvre.
pub(super) fn part_commune(a: RectPx, b: RectPx) -> f32 {
    let cote = |a: u32, la: u32, b: u32, lb: u32| {
        (a.saturating_add(la).min(b.saturating_add(lb))).saturating_sub(a.max(b)) as f32
    };
    cote(a.x, a.largeur, b.x, b.largeur) * cote(a.y, a.hauteur, b.y, b.hauteur)
        / (a.largeur as f32 * a.hauteur as f32).max(1.)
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

/// La ligne lue sans ce qui n'y est pas du texte. Sur un bouton, un moteur prend parfois la
/// plaque pour un mot, ou son bord pour une barre droite : un mot aussi haut que la plaque qui
/// le porte n'en est pas un. `None` quand il ne reste rien.
fn sans_les_plaques<'a>(ligne: &'a LigneLue, plaques: &[RectPx]) -> Option<Cow<'a, LigneLue>> {
    let est_la_plaque = |c: [f32; 4]| {
        let [x, y, l, h] = c.map(|v| v.max(0.));
        let mot = RectPx {
            x: x as u32,
            y: y as u32,
            largeur: l as u32,
            hauteur: h as u32,
        };
        plaques
            .iter()
            .any(|p| h >= p.hauteur as f32 * 0.9 && part_commune(mot, *p) >= 0.5)
    };
    if ligne.mots.is_empty() {
        return (!est_la_plaque(ligne.cadre)).then_some(Cow::Borrowed(ligne));
    }
    if !ligne.mots.iter().any(|m| est_la_plaque(m.cadre)) {
        return Some(Cow::Borrowed(ligne));
    }
    let mut reste = ligne.clone();
    reste.mots.retain(|m| !est_la_plaque(m.cadre));
    reste.cadre = reste.mots.first()?.cadre;
    Some(Cow::Owned(reste))
}

/// Le moteur a-t-il lu un mot à cet endroit ? Un signe seul est le plus souvent une icône. Une
/// silhouette peut n'être qu'un bout de mot : les centimes d'un montant.
fn lu(z: RectPx, lignes: &[LigneLue]) -> bool {
    let (cx, cy) = (
        z.x as f32 + z.largeur as f32 / 2.,
        z.y as f32 + z.hauteur as f32 / 2.,
    );
    let mot = |texte: &str, [x, y, l, h]: [f32; 4]| {
        texte.chars().filter(|c| c.is_alphanumeric()).count() >= 2
            && (dans(z, Point::new(x + l / 2., y + h / 2.))
                || ((x..=x + l).contains(&cx) && (y..=y + h).contains(&cy)))
    };
    lignes.iter().any(|l| {
        if l.mots.is_empty() {
            mot(&l.texte, l.cadre)
        } else {
            l.mots.iter().any(|m| mot(&m.texte, m.cadre))
        }
    })
}

/// Les endroits de `image` qui ont la silhouette d'un bouton ou d'un texte, et où `lignes` n'a
/// rien : un moteur de lecture passe souvent à côté du blanc sur une couleur. Les mots voisins
/// d'une même ligne n'y font qu'un.
pub fn non_lus(image: &ImageRvba, lignes: &[LigneLue]) -> Vec<RectPx> {
    let mut zones = vec![];
    let mut mots: Vec<RectPx> = vec![];
    for e in elements::reperer(image, &[], &Style::default()) {
        if lu(e.cadre, lignes) {
            continue;
        }
        if e.plaque && e.role == Role::Bouton {
            zones.push(e.cadre);
        } else if !e.plaque && e.cadre.hauteur <= 24 * elements::pas(image) {
            mots.push(e.cadre);
        }
    }
    mots.retain(|m| !zones.iter().any(|z| touche(*z, *m)));
    mots.sort_by_key(|m| (m.x, m.y));
    let mut suites: Vec<RectPx> = vec![];
    for m in mots {
        let suite = suites.iter_mut().find(|s| {
            let ecart = m.x.saturating_sub(s.x + s.largeur);
            let commun = (s.y + s.hauteur)
                .min(m.y + m.hauteur)
                .saturating_sub(s.y.max(m.y));
            ecart <= s.hauteur.max(m.hauteur) && commun * 2 >= s.hauteur.min(m.hauteur)
        });
        match suite {
            Some(s) => {
                let droite = (s.x + s.largeur).max(m.x + m.largeur);
                let bas = (s.y + s.hauteur).max(m.y + m.hauteur);
                s.y = s.y.min(m.y);
                (s.largeur, s.hauteur) = (droite - s.x, bas - s.y);
            }
            None => suites.push(m),
        }
    }
    // La silhouette suit les cases d'une grille : un accent ou un jambage peut en dépasser.
    let marge = elements::pas(image);
    zones.extend(
        (suites.iter())
            .filter(|s| s.largeur * 2 >= s.hauteur * 3)
            .map(|s| {
                let (x, y) = (s.x.saturating_sub(marge), s.y.saturating_sub(marge));
                RectPx {
                    x,
                    y,
                    largeur: (s.x + s.largeur + marge).min(image.largeur()) - x,
                    hauteur: (s.y + s.hauteur + marge).min(image.hauteur()) - y,
                }
            }),
    );
    zones.truncate(256);
    zones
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
    let libre = |r| !masques.iter().any(|m| touche(r, *m));
    let elements = if style.boutons || style.images {
        let depuis_z: Vec<_> = masques
            .iter()
            .filter(|m| touche(**m, z))
            .map(|m| RectPx {
                x: m.x.saturating_sub(z.x),
                y: m.y.saturating_sub(z.y),
                largeur: m.x.saturating_add(m.largeur) - m.x.max(z.x),
                hauteur: m.y.saturating_add(m.hauteur) - m.y.max(z.y),
            })
            .collect();
        elements::reperer(image, &depuis_z, style)
    } else {
        vec![]
    };
    let plaques: Vec<_> = elements
        .iter()
        .filter(|e| style.boutons && e.plaque && e.role == Role::Bouton)
        .map(|e| e.cadre)
        .collect();
    let mut zones = vec![];
    let mut aspects = vec![];
    for ligne in lignes.iter().take(4096) {
        let Some(ligne) = sans_les_plaques(ligne, &plaques) else {
            continue;
        };
        let mut ajouter = |b| {
            if let Some(r) = cadre(b, z)
                && libre(r)
            {
                let chiffres = ligne.mots.iter().any(|m| {
                    let milieu = m.cadre[0] + m.cadre[2] / 2.;
                    (b[0]..=b[0] + b[2]).contains(&milieu)
                        && m.texte.chars().any(|c| c.is_ascii_digit())
                });
                let dans_l_image = RectPx {
                    x: r.x - z.x,
                    y: r.y - z.y,
                    ..r
                };
                aspects.push(colonnes::Aspect::lire(image, dans_l_image, chiffres));
                zones.push(r);
            }
        };
        if style.detail == 3 && !ligne.mots.is_empty() {
            for m in ligne.mots.iter().take(128) {
                ajouter(m.cadre);
            }
        } else {
            colonnes::segments(&ligne)
                .into_iter()
                .for_each(&mut ajouter);
        }
        if zones.len() >= 4096 {
            break;
        }
    }
    let titres = colonnes::titres(&zones, &aspects);
    // Au détail le plus fin, chaque mot garde sa longueur.
    let repetees = colonnes::ranger(&mut zones, z, &masques, style.detail < 3);
    let mut formes = vec![];
    for ((r, tableau), titre) in zones.into_iter().zip(repetees).zip(titres) {
        let entete = titre || r.y - z.y < z.hauteur / 9;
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
    // Le cadre d'un élément tombe sur les cases : le mot seul y déborde déjà de sa ligne
    // lue. Un bouton le dépasse plus que cela.
    let marge = 2 * elements::pas(image) - 4;
    for elements::Element { cadre: r, role, .. } in elements {
        let r = RectPx {
            x: z.x + r.x,
            y: z.y + r.y,
            ..r
        };
        if !libre(r)
            || (role == Role::Bouton && !style.boutons)
            || (role != Role::Bouton && !style.images)
        {
            continue;
        }
        let (portes, voisins): (Vec<_>, Vec<_>) = formes
            .iter()
            .map(|(t, _)| *t)
            .filter(|t| touche(*t, r))
            .partition(|t| contient(r, *t));
        if voisins
            .iter()
            .any(|t| part_commune(*t, r).max(part_commune(r, *t)) > 0.25)
            || (role != Role::Bouton && !(portes.is_empty() && voisins.is_empty()))
            || (!portes.is_empty() && portes.iter().all(|t| r.hauteur <= t.hauteur + marge))
        {
            continue;
        }
        formes.retain(|(t, _)| !contient(r, *t));
        formes.push((r, role));
    }
    formes.sort_by_key(|(r, _)| (r.y, r.x));
    let visees = viser(d, &formes.iter().map(|f| f.0).collect::<Vec<_>>()).formes;
    formes
        .into_iter()
        .zip(visees)
        .enumerate()
        .map(|(i, ((cadre, role), visee))| {
            let (forme, couleur) = match role {
                Role::Icone => (Forme::Disque, 2),
                Role::Image => (style.forme_image, 1),
                Role::Bouton => (style.forme_bouton, 4),
                Role::Entete => (style.forme_texte, 3),
                _ => (style.forme_texte, 2),
            };
            let conserve =
                (role == Role::Entete && style.garder_entetes) || (style.garder_cibles && visee);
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
