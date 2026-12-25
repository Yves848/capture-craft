//! Propositions locales sur les pixels déjà protégés. Ce module n'a pas
//! accès à l'original. Aucun déplacement n'est appliqué par le calcul.
mod formes;
mod libelles;
use crate::{Annotation, Document, ImageRvba, LigneLue, Point, Rect, RectPx, Trace, ZoneMasque};
pub use formes::{Etat, FormeSuivie, Suivi, suivre};
pub use libelles::{Renomme, citation, renommes};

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

/// Ramène dans l'image ce que quelques pixels de moins en font sortir : la zone gardée, les
/// repères, les cotes et les formes de l'illustration. Une image nettement plus petite reste
/// refusée par le document : on montrerait autre chose que ce qu'il dit garder.
pub fn border(d: &mut Document) {
    let (l, h) = (d.origine.largeur, d.origine.hauteur);
    let ramener = |z: &mut RectPx| {
        z.x = z.x.min(l.saturating_sub(1));
        z.y = z.y.min(h.saturating_sub(1));
        z.largeur = z.largeur.min(l - z.x);
        z.hauteur = z.hauteur.min(h - z.y);
    };
    if let Some(z) = &mut d.rognage {
        ramener(z);
    }
    for objet in d.illustration.iter_mut().flat_map(|i| &mut i.objets) {
        ramener(&mut objet.cadre);
    }
    if let Some(r) = &mut d.reperes {
        for (valeurs, max) in [(&mut r.verticaux, l), (&mut r.horizontaux, h)] {
            for v in valeurs {
                *v = v.min(max as f32);
            }
        }
    }
    for c in &mut d.cotes {
        for p in [&mut c.a, &mut c.b, &mut c.c] {
            *p = [p[0].min(l), p[1].min(h)];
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

/// Une image et ce qu'on y a lu.
pub type Lue<'a> = (&'a ImageRvba, &'a [LigneLue]);

/// Le libellé d'abord : retrouvé, il suffit. Absent, remplacé ou jamais lu, c'est le dessin
/// de la commande qui se cherche, et un libellé remplacé reste proposé à côté.
pub fn chercher(
    p: Point,
    avant: Lue<'_>,
    apres: Lue<'_>,
    k: f32,
) -> (Option<String>, Vec<Proposition>) {
    let (libelle, mut choix) =
        par_texte(p, avant.1, apres.1, k).map_or((None, vec![]), |(l, c)| (Some(l), c));
    if choix.iter().all(|c| c.renomme) {
        for c in par_voisinage(p, avant.0, apres.0, k) {
            if choix.iter().all(|d| eloignes(c.point, d.point)) {
                choix.push(c);
            }
        }
    }
    (libelle, choix)
}

fn eloignes(a: Point, b: Point) -> bool {
    (a.x - b.x).hypot(a.y - b.y) > 14.
}

/// Une empreinte locale autour de la cible, cherchée dans toute l'image : une
/// commande déménage d'un coin à l'autre, et une seconde, identique, doit se
/// voir même quand la première n'a pas bougé. Les aplats, vides de détail,
/// n'identifient rien. On présente les ex æquo éloignés, sans en choisir un.
pub fn par_voisinage(p: Point, avant: &ImageRvba, apres: &ImageRvba, k: f32) -> Vec<Proposition> {
    let Some(mut echantillons) = indice(p, avant, k) else {
        return vec![];
    };
    // Les pixels les plus loin du fond d'abord : ailleurs, presque tout est du fond, et
    // chaque place s'écarte alors en quelques pixels.
    let semblables = |c: [u8; 3]| echantillons.iter().filter(|e| ecart(c, e.2) <= 30).count();
    let fond = echantillons
        .iter()
        .map(|e| e.2)
        .max_by_key(|c| semblables(*c))
        .unwrap_or_default();
    echantillons.sort_by_key(|e| std::cmp::Reverse(ecart(fond, e.2)));
    let (cx, cy) = ((p.x * k).round() as i32, (p.y * k).round() as i32);
    let max = echantillons.len() as u32 * 15;
    let mut valeurs = Vec::new();
    // Toute l'image se parcourt : on y lit les octets par décalages, sans vérifier chaque
    // bord.
    let (l, h) = (apres.largeur() as i32, apres.hauteur() as i32);
    let octets = apres.octets();
    let decales: Vec<_> = echantillons
        .iter()
        .map(|&(dx, dy, c)| ((dy as isize * l as isize + dx as isize) * 4, c))
        .collect();
    let bornes = |cote: i32, d: &dyn Fn(&Echantillon) -> i32| {
        let (min, max) = echantillons
            .iter()
            .map(d)
            .fold((0, 0), |(a, b), v| (a.min(v), b.max(v)));
        -min..cote - max
    };
    for v in bornes(h, &|e| e.1) {
        'place: for u in bornes(l, &|e| e.0) {
            let place = (v as isize * l as isize + u as isize) * 4;
            let mut somme = 0;
            for (d, c) in &decales {
                let i = (place + d) as usize;
                if octets[i + 3] != 255 {
                    continue 'place;
                }
                somme += ecart(*c, [octets[i], octets[i + 1], octets[i + 2]]);
                if somme > max {
                    continue 'place;
                }
            }
            valeurs.push((somme, (u - cx).abs() + (v - cy).abs(), u, v));
        }
    }
    valeurs.sort_unstable();
    let Some(&(meilleur, ..)) = valeurs.first() else {
        return vec![];
    };
    valeurs.retain(|v| v.0 <= meilleur + max / 5);
    valeurs.truncate(20_000);
    // Un pixel sur quatre laisse plusieurs places à égalité autour de la bonne. Tous les
    // pixels de l'empreinte les départagent.
    let fine = empreinte(p, avant, 1, k);
    for v in &mut valeurs {
        v.0 = difference(&fine, apres, v.2, v.3);
    }
    valeurs.sort_unstable();
    let limite = valeurs[0].0.saturating_add(fine.len() as u32 * 3);
    let mut choix: Vec<Proposition> = vec![];
    for (score, _, x, y) in valeurs {
        if score > limite || choix.len() >= 6 {
            break;
        }
        let point = Point::new(x as f32, y as f32);
        if choix.iter().all(|c| eloignes(c.point, point)) {
            choix.push(Proposition {
                point,
                libelle: None,
                renomme: false,
            });
        }
    }
    choix
}

/// Un pixel de l'empreinte : son écart à la cible dans la nouvelle image, et sa couleur.
type Echantillon = (i32, i32, [u8; 3]);

fn empreinte(p: Point, image: &ImageRvba, pas: usize, k: f32) -> Vec<Echantillon> {
    let (x, y) = (p.x.round() as i32, p.y.round() as i32);
    let dans_la_nouvelle = |d: i32| (d as f32 * k).round() as i32;
    (-12..=12)
        .step_by(pas)
        .flat_map(|dy| (-12..=12).step_by(pas).map(move |dx| (dx, dy)))
        .filter_map(|(dx, dy)| match lire(image, x + dx, y + dy) {
            Some([r, g, b, 255]) => Some((dans_la_nouvelle(dx), dans_la_nouvelle(dy), [r, g, b])),
            _ => None,
        })
        .collect()
}
/// L'empreinte espacée d'une cible, si elle a de quoi la reconnaître.
fn indice(p: Point, image: &ImageRvba, k: f32) -> Option<Vec<Echantillon>> {
    let e = empreinte(p, image, 4, k);
    let premier = e.first()?.2;
    (e.len() >= 12 && e.iter().any(|(_, _, c)| ecart(premier, *c) > 90)).then_some(e)
}
fn difference(e: &[Echantillon], image: &ImageRvba, x: i32, y: i32) -> u32 {
    e.iter()
        .map(|(dx, dy, c)| match lire(image, x + dx, y + dy) {
            Some([r, g, b, 255]) => ecart(*c, [r, g, b]),
            _ => 765,
        })
        .sum()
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

    /// Un écran inventé, et ses boutons « Exporter » : fond bleu, icône et jambages blancs.
    fn ecran(boutons: &[(u32, u32)]) -> ImageRvba {
        let (l, h) = (600, 340);
        let mut pixels = [250, 251, 253, 255].repeat((l * h) as usize);
        let mut aplat = |x: u32, y: u32, largeur: u32, hauteur: u32, c: [u8; 3]| {
            for v in y..y + hauteur {
                for u in x..x + largeur {
                    let i = ((v * l + u) * 4) as usize;
                    pixels[i..i + 3].copy_from_slice(&c);
                }
            }
        };
        for i in 0..3 {
            aplat(60, 150 + 40 * i, 300 + 30 * i, 12, [70, 80, 96]);
        }
        for &(x, y) in boutons {
            aplat(x, y, 130, 40, [30, 104, 224]);
            aplat(x + 14, y + 13, 12, 4, [255; 3]);
            aplat(x + 18, y + 17, 4, 10, [255; 3]);
            for j in [0, 6, 13, 17, 26, 33, 41, 52] {
                aplat(x + 38 + j, y + 14, 2 + j % 3, 12, [255; 3]);
            }
        }
        ImageRvba::new(l, h, pixels).unwrap()
    }
    fn places(v: &[Proposition]) -> Vec<(i32, i32)> {
        v.iter()
            .map(|p| (p.point.x as i32, p.point.y as i32))
            .collect()
    }

    #[test]
    fn une_commande_sans_texte_lu_se_retrouve_a_l_autre_bout_de_l_ecran() {
        let avant = ecran(&[(440, 40)]);
        let p = Point::new(460., 60.);
        let chercher = |apres| places(&par_voisinage(p, &avant, &apres, 1.));
        assert_eq!(chercher(ecran(&[(60, 280)])), [(80, 300)]);
        // Restée en place et dédoublée : les deux se proposent, la plus proche d'abord.
        assert_eq!(
            chercher(ecran(&[(440, 40), (60, 280)])),
            [(460, 60), (80, 300)]
        );
        assert!(chercher(ecran(&[])).is_empty());
    }

    #[test]
    fn un_libelle_disparu_laisse_chercher_la_commande_par_son_dessin() {
        let mot = |texte: &str, x: f32, y: f32| LigneLue {
            texte: texte.into(),
            cadre: [x, y, 90., 14.],
            mots: vec![],
        };
        let (avant, apres) = (ecran(&[(440, 40)]), ecran(&[(60, 280)]));
        let lus = [mot("Juin 2026", 330., 53.)];
        let (libelle, v) = chercher(
            Point::new(442., 60.),
            (&avant, &lus),
            (&apres, &[mot("Accueil", 340., 53.)]),
            1.,
        );
        assert_eq!(libelle.as_deref(), Some("Juin 2026"));
        assert!(v[0].renomme, "{v:?}");
        assert_eq!(places(&v[1..]), [(62, 300)]);
        // Un libellé retrouvé suffit : le dessin n'ajoute rien.
        let (_, v) = chercher(
            Point::new(442., 60.),
            (&avant, &lus),
            (&apres, &[mot("Juin 2026", 330., 253.)]),
            1.,
        );
        assert_eq!(places(&v), [(442, 260)]);
    }

    #[test]
    fn chaque_forme_dit_ce_qu_elle_est_devenue_et_ce_qui_apparait_se_voit() {
        use crate::illustration::{Forme, Illustration, Objet};
        let zone = |x, y, largeur, hauteur| RectPx {
            x,
            y,
            largeur,
            hauteur,
        };
        let document = |image: &ImageRvba| {
            let png = crate::encoder_png(image).unwrap();
            Document::nouveau("ecran.png", &png).unwrap().0
        };
        // « Exporter » déménage, « Fermer » reste, « Aide » disparaît, « Partager » arrive ; la
        // date a un double de plus.
        let mot = |texte: &str, x: f32, y: f32| LigneLue {
            texte: texte.into(),
            cadre: [x, y, 80., 14.],
            mots: vec![],
        };
        let avant = ecran(&[(440, 40)]);
        let lus = [
            mot("Fermer", 120., 60.),
            mot("Aide", 260., 60.),
            mot("12/07", 120., 100.),
        ];
        let apres = ecran(&[(60, 280)]);
        let relus = [
            mot("Fermer", 120., 61.),
            mot("12/07", 120., 100.),
            mot("12/07", 250., 310.),
            mot("Partager", 420., 310.),
        ];
        let (mut a, mut b) = (document(&avant), document(&apres));
        let formes = [
            zone(440, 40, 130, 40),
            zone(118, 58, 84, 18),
            zone(258, 58, 84, 18),
            zone(118, 98, 84, 18),
            zone(500, 200, 60, 60),
        ];
        let illustration = Illustration {
            objets: formes
                .iter()
                .enumerate()
                .map(|(i, r)| Objet::nouveau(i as u64 + 1, *r, Forme::Barre, 2))
                .collect(),
            ..Default::default()
        };
        a.illustration = Some(illustration.clone());
        b.illustration = Some(illustration);
        let s = suivre(&a, (&avant, &lus), &b, (&apres, &relus), 1.);
        let etats: Vec<_> = s.formes.iter().map(|f| (f.id, f.etat)).collect();
        assert_eq!(
            etats,
            [
                (1, Etat::Deplacee),
                (2, Etat::EnPlace),
                (3, Etat::Manquante),
                (4, Etat::Ambigue),
                (5, Etat::SansIndice),
            ]
        );
        assert_eq!(s.formes[0].points, [Point::new(125., 300.)]);
        assert_eq!(s.apparues, [zone(418, 308, 84, 18)]);

        // Un masque n'est jamais regardé : la forme qu'il couvre n'est pas « manquante ».
        a.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(zone(250, 50, 100, 30)),
            motif: crate::GenreMasque::Aplat {
                couleur: crate::Couleur::opaque(0, 0, 0),
            },
        });
        let s = suivre(&a, (&avant, &lus), &b, (&apres, &relus), 1.);
        assert_eq!(s.formes[2].etat, Etat::NonCherchee);
        assert_eq!(s.combien(Etat::Manquante), 0);
    }
}
