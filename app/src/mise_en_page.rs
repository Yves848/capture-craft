//! La mise en page dans l'éditeur, sans egui (issues #47, #48, #49) : les poignées qui
//! étirent et tournent ce qu'on a choisi, l'alignement et la répartition, l'aimantation à la
//! grille, aux repères, aux bords de l'image et aux autres annotations.
//!
//! Tout se mesure en pixels de l'image. Ce qui étire ou déplace rend des annotations neuves :
//! `modele` en fait une seule modification de l'historique.

use ccraft_coeur::{Annotation, Point, PointPx, Rect, RectPx, Reperes, ZoneMasque};

// --- Les poignées ---------------------------------------------------------------------------

/// Ce qu'une poignée fait quand on la tire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prise {
    /// Étirer : -1, 0 ou 1 sur chaque axe, dans le repère de l'annotation — un coin, un côté.
    Etirer(i8, i8),
    /// Tourner autour du centre.
    Tourner,
    /// Un bout d'un trait : 0 le départ, 1 l'arrivée.
    Bout(u8),
}

/// Une poignée, et où elle se tient sur l'image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poignee {
    pub prise: Prise,
    pub point: Point,
}

/// Ce que les poignées étirent : un rectangle, tourné de `angle` degrés autour de son centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gabarit {
    pub rect: Rect,
    pub angle: f32,
}

impl Gabarit {
    fn droit(rect: Rect) -> Gabarit {
        Gabarit { rect, angle: 0.0 }
    }

    /// Le point du gabarit en (`hx`, `hy`), de -1 à 1 sur chaque axe.
    pub fn point(&self, hx: f32, hy: f32) -> Point {
        let c = self.rect.centre();
        Point::new(
            c.x + hx * self.rect.largeur / 2.0,
            c.y + hy * self.rect.hauteur / 2.0,
        )
        .tourne(c, self.angle)
    }

    /// Ses quatre coins, dans l'ordre du tour.
    pub fn coins(&self) -> [Point; 4] {
        self.rect.coins_tournes(self.angle)
    }
}

/// Le gabarit d'une annotation seule : son corps, tourné, pour un rectangle, une ellipse ou
/// un texte ; pour une loupe, le détail qu'elle agrandit ; pour les autres, l'étendue de ce
/// qu'elles tracent. `None` pour un trait — il se prend par ses bouts.
pub fn gabarit(annotation: &Annotation) -> Option<Gabarit> {
    if let Some((rect, angle)) = annotation.corps() {
        return Some(Gabarit { rect, angle });
    }
    let r = match annotation {
        Annotation::Ligne { .. } | Annotation::Fleche { .. } => return None,
        Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => {
            etendue(points.iter().copied())?
        }
        Annotation::Masque { zone, .. } => rect_de(&zone.englobant()),
        Annotation::Projecteur { zone, .. } => *zone,
        Annotation::Loupe { zone, .. } => rect_de(zone),
        _ => annotation.boite()?,
    };
    Some(Gabarit::droit(r))
}

/// Le gabarit d'un groupe : l'union des boîtes de ce qu'il porte.
pub fn gabarit_du_groupe(annotations: &[&Annotation]) -> Option<Gabarit> {
    annotations
        .iter()
        .filter_map(|a| a.boite())
        .reduce(union)
        .map(Gabarit::droit)
}

/// Les annotations qui tournent : celles qui ont un corps.
pub fn tourne(annotation: &Annotation) -> bool {
    matches!(
        annotation,
        Annotation::Rectangle { .. }
            | Annotation::Ellipse { .. }
            | Annotation::Texte { .. }
            | Annotation::Tampon { .. }
    )
}

/// Les poignées d'une annotation seule. `ecart` : ce qui sépare la poignée de rotation du
/// haut du gabarit, en pixels de l'image.
pub fn poignees(annotation: &Annotation, ecart: f32) -> Vec<Poignee> {
    match annotation {
        Annotation::Ligne { de, vers, .. } | Annotation::Fleche { de, vers, .. } => vec![
            Poignee {
                prise: Prise::Bout(0),
                point: *de,
            },
            Poignee {
                prise: Prise::Bout(1),
                point: *vers,
            },
        ],
        _ => {
            let Some(g) = gabarit(annotation) else {
                return Vec::new();
            };
            let mut p = poignees_d_etirement(&g);
            if tourne(annotation) {
                p.push(Poignee {
                    prise: Prise::Tourner,
                    point: point_de_rotation(&g, ecart),
                });
            }
            p
        }
    }
}

/// Les huit poignées d'étirement d'un gabarit : ses coins, puis le milieu de ses côtés.
pub fn poignees_d_etirement(g: &Gabarit) -> Vec<Poignee> {
    [
        (-1, -1),
        (1, -1),
        (1, 1),
        (-1, 1),
        (0, -1),
        (1, 0),
        (0, 1),
        (-1, 0),
    ]
    .into_iter()
    .map(|(hx, hy)| Poignee {
        prise: Prise::Etirer(hx, hy),
        point: g.point(f32::from(hx), f32::from(hy)),
    })
    .collect()
}

/// Où se tient la poignée de rotation : au-dessus du milieu du haut, tournée avec lui.
pub fn point_de_rotation(g: &Gabarit, ecart: f32) -> Point {
    let c = g.rect.centre();
    Point::new(c.x, g.rect.y - ecart).tourne(c, g.angle)
}

/// La plus petite mesure d'un côté étiré, en pixels de l'image.
const COTE_MIN: f32 = 2.0;

/// L'annotation `avant`, étirée par la poignée `prise` tirée jusqu'à `pointeur`. Le côté ou
/// le coin opposé ne bouge pas. Un texte et une étape gardent leurs proportions : leur taille
/// suit ; un tampon les garde quand on le tire par un coin ; un trait se prend par ses bouts.
pub fn etiree(
    avant: &Annotation,
    g: &Gabarit,
    prise: Prise,
    pointeur: Point,
    (largeur, hauteur): (u32, u32),
) -> Annotation {
    let (hx, hy) = match prise {
        Prise::Bout(n) => {
            let mut a = avant.clone();
            if let Annotation::Ligne { de, vers, .. } | Annotation::Fleche { de, vers, .. } = &mut a
            {
                *if n == 0 { de } else { vers } = pointeur;
            }
            return a;
        }
        Prise::Tourner => return avant.clone(),
        Prise::Etirer(hx, hy) => (f32::from(hx), f32::from(hy)),
    };
    let c = g.rect.centre();
    // Dans le repère du gabarit : le point fixe, et le pointeur.
    let fixe = Point::new(
        c.x - hx * g.rect.largeur / 2.0,
        c.y - hy * g.rect.hauteur / 2.0,
    );
    let q = pointeur.tourne(c, -g.angle);
    let (x0, x1) = if hx == 0.0 {
        (g.rect.x, g.rect.x + g.rect.largeur)
    } else {
        etendre(fixe.x, q.x, hx)
    };
    let (y0, y1) = if hy == 0.0 {
        (g.rect.y, g.rect.y + g.rect.hauteur)
    } else {
        etendre(fixe.y, q.y, hy)
    };
    let local = Rect {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    };
    // Un tampon tiré par un coin garde ses proportions, celles qu'il a : le plus grand des
    // deux côtés tirés l'emporte, depuis le coin opposé. Par un côté, il s'étire.
    let local = match avant {
        Annotation::Tampon { .. } if hx != 0.0 && hy != 0.0 => {
            let k = proportion(g.rect, local, hx, hy);
            let (l, h) = (
                (g.rect.largeur * k).max(COTE_MIN),
                (g.rect.hauteur * k).max(COTE_MIN),
            );
            Rect {
                x: if hx > 0.0 { fixe.x } else { fixe.x - l },
                y: if hy > 0.0 { fixe.y } else { fixe.y - h },
                largeur: l,
                hauteur: h,
            }
        }
        _ => local,
    };
    match avant {
        // Un corps qui tourne : son nouveau centre, ramené à l'écran autour de l'ancien.
        Annotation::Rectangle { .. } | Annotation::Ellipse { .. } | Annotation::Tampon { .. } => {
            let centre = local.centre().tourne(c, g.angle);
            let zone = Rect {
                x: centre.x - local.largeur / 2.0,
                y: centre.y - local.hauteur / 2.0,
                largeur: local.largeur,
                hauteur: local.hauteur,
            };
            let mut a = avant.clone();
            if let Annotation::Rectangle { zone: z, .. }
            | Annotation::Ellipse { zone: z, .. }
            | Annotation::Tampon { zone: z, .. } = &mut a
            {
                *z = au_dixieme_r(zone);
            }
            a
        }
        Annotation::Texte { taille, .. } => {
            let k = proportion(g.rect, local, hx, hy);
            let mut a = avant.clone();
            retailler_le_texte(
                &mut a,
                (taille * k).clamp(2.0, ccraft_coeur::TAILLE_MAX_TEXTE),
            );
            // Le coin opposé reste où il était : on décale la position de ce qu'il a bougé.
            let Some(apres) = gabarit(&a) else {
                return avant.clone();
            };
            let ici = apres.point(-hx, -hy);
            let la = g.point(-hx, -hy);
            if let Annotation::Texte { position, .. } = &mut a {
                *position = au_dixieme(Point::new(
                    position.x + la.x - ici.x,
                    position.y + la.y - ici.y,
                ));
            }
            a
        }
        Annotation::Etape { taille, centre, .. } => {
            let k = proportion(g.rect, local, hx, hy);
            let nouvelle = (taille * k).clamp(4.0, ccraft_coeur::TAILLE_MAX_TEXTE);
            let k = nouvelle / taille;
            // Le point fixe reste ; le centre s'en rapproche ou s'en éloigne de `k`.
            let mut a = avant.clone();
            if let Annotation::Etape {
                taille: t,
                centre: ct,
                ..
            } = &mut a
            {
                *t = (nouvelle * 10.0).round() / 10.0;
                *ct = au_dixieme(Point::new(
                    fixe.x + (centre.x - fixe.x) * k,
                    fixe.y + (centre.y - fixe.y) * k,
                ));
            }
            a
        }
        // Les autres suivent leur gabarit, droit : chacun de leurs points s'y replace.
        _ => {
            let mut a = avant.clone();
            replacer(&mut a, g.rect, local, (largeur, hauteur), true);
            a
        }
    }
}

/// Les deux bords d'un côté étiré : le fixe, et celui que tire le pointeur — au moins à
/// `COTE_MIN` de lui, du côté où était la poignée.
fn etendre(fixe: f32, pointeur: f32, sens: f32) -> (f32, f32) {
    let tire = if (pointeur - fixe) * sens < COTE_MIN {
        fixe + sens * COTE_MIN
    } else {
        pointeur
    };
    (fixe.min(tire), fixe.max(tire))
}

/// Ce dont grandit un gabarit qui garde ses proportions : celle du côté tiré, ou la plus
/// grande des deux pour un coin.
fn proportion(avant: Rect, apres: Rect, hx: f32, hy: f32) -> f32 {
    let kx = apres.largeur / avant.largeur.max(1e-3);
    let ky = apres.hauteur / avant.hauteur.max(1e-3);
    match (hx != 0.0, hy != 0.0) {
        (true, true) => kx.max(ky),
        (true, false) => kx,
        _ => ky,
    }
}

/// Donne à un texte une taille neuve : son liseré et son bord la suivent.
pub fn retailler_le_texte(annotation: &mut Annotation, nouvelle: f32) {
    if let Annotation::Texte {
        taille,
        contour,
        bord,
        ..
    } = annotation
    {
        let k = nouvelle / *taille;
        *taille = (nouvelle * 10.0).round() / 10.0;
        for t in [contour, bord].into_iter().flatten() {
            t.epaisseur = ((t.epaisseur * k * 10.0).round() / 10.0).max(0.1);
        }
    }
}

/// Replace chaque point de l'annotation de `avant` dans `apres`, à la même place relative.
/// `seule` : l'annotation est seule — une loupe y garde sa lentille où elle est, un texte ou
/// une étape d'un groupe ne font que suivre.
fn replacer(
    a: &mut Annotation,
    avant: Rect,
    apres: Rect,
    (largeur, hauteur): (u32, u32),
    seule: bool,
) {
    let kx = apres.largeur / avant.largeur.max(1e-3);
    let ky = apres.hauteur / avant.hauteur.max(1e-3);
    let f = |p: Point| {
        au_dixieme(Point::new(
            apres.x + (p.x - avant.x) * kx,
            apres.y + (p.y - avant.y) * ky,
        ))
    };
    let fr = |r: Rect| {
        let (a, b) = (
            f(Point::new(r.x, r.y)),
            f(Point::new(r.x + r.largeur, r.y + r.hauteur)),
        );
        Rect {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            largeur: (b.x - a.x).abs().max(1.0),
            hauteur: (b.y - a.y).abs().max(1.0),
        }
    };
    // Un rectangle de pixels : arrondi à la grille, dans l'image, d'au moins `min` de côté.
    let fpx = |r: &RectPx, min: u32| {
        let n = fr(rect_de(r));
        let x0 = (n.x.round().max(0.0) as u32).min(largeur.saturating_sub(min));
        let y0 = (n.y.round().max(0.0) as u32).min(hauteur.saturating_sub(min));
        let x1 = ((n.x + n.largeur).round().max(0.0) as u32).clamp(x0 + min, largeur.max(x0 + min));
        let y1 = ((n.y + n.hauteur).round().max(0.0) as u32).clamp(y0 + min, hauteur.max(y0 + min));
        RectPx {
            x: x0,
            y: y0,
            largeur: x1 - x0,
            hauteur: y1 - y0,
        }
    };
    match a {
        Annotation::Ligne { de, vers, .. } => {
            *de = f(*de);
            *vers = f(*vers);
        }
        Annotation::Fleche {
            de, vers, milieu, ..
        } => {
            *de = f(*de);
            *vers = f(*vers);
            if let Some(m) = milieu {
                *m = f(*m);
            }
        }
        Annotation::Rectangle { zone, rotation, .. }
        | Annotation::Ellipse { zone, rotation, .. }
        | Annotation::Tampon { zone, rotation, .. } => {
            if *rotation == 0.0 {
                *zone = fr(*zone);
            } else {
                // Tourné, il ne se déforme pas en losange : son centre suit, ses côtés aussi.
                let c = f(zone.centre());
                let (l, h) = (zone.largeur * kx, zone.hauteur * ky);
                *zone = au_dixieme_r(Rect {
                    x: c.x - l / 2.0,
                    y: c.y - h / 2.0,
                    largeur: l.max(1.0),
                    hauteur: h.max(1.0),
                });
            }
        }
        Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => {
            for p in points {
                *p = f(*p);
            }
        }
        Annotation::Masque { zone, .. } => {
            let neuve = match zone {
                ZoneMasque::Rectangle(r) => ZoneMasque::Rectangle(fpx(r, 1)),
                ZoneMasque::Ellipse(r) => ZoneMasque::Ellipse(fpx(r, 1)),
                ZoneMasque::Contour(sommets) => ZoneMasque::Contour(
                    sommets
                        .iter()
                        .map(|s| {
                            let p = f(Point::new(s.x as f32, s.y as f32));
                            PointPx::new(
                                (p.x.round().max(0.0) as u32).min(largeur),
                                (p.y.round().max(0.0) as u32).min(hauteur),
                            )
                        })
                        .collect(),
                ),
            };
            if neuve.couvre_un_pixel(largeur, hauteur) {
                *zone = neuve;
            }
        }
        Annotation::Texte {
            position, pointe, ..
        } => {
            *position = f(*position);
            if let Some(p) = pointe {
                *p = f(*p);
            }
        }
        Annotation::Etape { centre, .. } => *centre = f(*centre),
        Annotation::Projecteur { zone, .. } => *zone = fr(*zone),
        Annotation::Loupe { zone, centre, .. } => {
            *zone = fpx(zone, 2);
            if !seule {
                *centre = f(*centre);
            }
        }
    }
}

/// Les annotations d'un groupe, étirées ensemble par une poignée de son gabarit.
pub fn groupe_etire(
    avant: &[Annotation],
    g: &Gabarit,
    prise: Prise,
    pointeur: Point,
    dimensions: (u32, u32),
) -> Vec<Annotation> {
    let Prise::Etirer(hx, hy) = prise else {
        return avant.to_vec();
    };
    let (hx, hy) = (f32::from(hx), f32::from(hy));
    let c = g.rect.centre();
    let fixe = Point::new(
        c.x - hx * g.rect.largeur / 2.0,
        c.y - hy * g.rect.hauteur / 2.0,
    );
    let (x0, x1) = if hx == 0.0 {
        (g.rect.x, g.rect.x + g.rect.largeur)
    } else {
        etendre(fixe.x, pointeur.x, hx)
    };
    let (y0, y1) = if hy == 0.0 {
        (g.rect.y, g.rect.y + g.rect.hauteur)
    } else {
        etendre(fixe.y, pointeur.y, hy)
    };
    let apres = Rect {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    };
    avant
        .iter()
        .map(|a| {
            let mut a = a.clone();
            replacer(&mut a, g.rect, apres, dimensions, false);
            a
        })
        .collect()
}

/// Le pas d'une rotation aimantée, en degrés.
pub const PAS_DE_ROTATION: f32 = 15.0;

/// La rotation d'une annotation `avant` tournée par sa poignée, de `depart` à `pointeur`
/// autour de `centre`. Aimantée, elle se pose sur les multiples de 15° qu'elle frôle.
pub fn rotation_tiree(
    avant: f32,
    centre: Point,
    depart: Point,
    pointeur: Point,
    aimantee: bool,
) -> f32 {
    let angle = |p: Point| (p.y - centre.y).atan2(p.x - centre.x).to_degrees();
    let mut r = avant + angle(pointeur) - angle(depart);
    if aimantee {
        let proche = (r / PAS_DE_ROTATION).round() * PAS_DE_ROTATION;
        if (r - proche).abs() <= 4.0 {
            r = proche;
        }
    }
    normaliser(r)
}

/// Un angle ramené dans ]-180, 180], au dixième de degré.
pub fn normaliser(degres: f32) -> f32 {
    let mut r = degres % 360.0;
    if r > 180.0 {
        r -= 360.0;
    } else if r <= -180.0 {
        r += 360.0;
    }
    let r = (r * 10.0).round() / 10.0;
    if r == -180.0 { 180.0 } else { r }
}

/// Donne une rotation à une annotation qui en a une.
pub fn tourner(annotation: &mut Annotation, degres: f32) {
    if let Annotation::Rectangle { rotation, .. }
    | Annotation::Ellipse { rotation, .. }
    | Annotation::Texte { rotation, .. }
    | Annotation::Tampon { rotation, .. } = annotation
    {
        *rotation = normaliser(degres);
    }
}

// --- Aligner et répartir --------------------------------------------------------------------

/// Le bord, ou le milieu, sur lequel on aligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bord {
    Gauche,
    CentreH,
    Droite,
    Haut,
    CentreV,
    Bas,
}

impl Bord {
    pub const TOUS: [Bord; 6] = [
        Bord::Gauche,
        Bord::CentreH,
        Bord::Droite,
        Bord::Haut,
        Bord::CentreV,
        Bord::Bas,
    ];

    fn horizontal(self) -> bool {
        matches!(self, Bord::Gauche | Bord::CentreH | Bord::Droite)
    }

    /// Où est ce bord dans `r` : 0 au début, ½ au milieu, 1 à la fin.
    fn part(self) -> f32 {
        match self {
            Bord::Gauche | Bord::Haut => 0.0,
            Bord::CentreH | Bord::CentreV => 0.5,
            Bord::Droite | Bord::Bas => 1.0,
        }
    }
}

/// Ce par rapport à quoi on aligne et on répartit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    /// Les annotations choisies entre elles — l'image, s'il n'y en a qu'une.
    Selection,
    /// Les bords de l'image.
    Image,
    /// Les repères : le plus proche pour aligner, les deux extrêmes pour répartir.
    Reperes,
}

impl Reference {
    pub const TOUTES: [Reference; 3] = [Reference::Selection, Reference::Image, Reference::Reperes];
}

/// L'image sur laquelle on dispose : sa taille d'origine, qui borne les masques, et ce qu'on
/// en garde (ADR 0059), dont les bords sont ceux qu'on voit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image {
    pub dimensions: (u32, u32),
    pub gardee: Rect,
}

/// Le sens d'une répartition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axe {
    Horizontal,
    Vertical,
}

/// Un intervalle d'une boîte sur un axe : son début et sa longueur.
fn sur(r: Rect, horizontal: bool) -> (f32, f32) {
    if horizontal {
        (r.x, r.largeur)
    } else {
        (r.y, r.hauteur)
    }
}

/// Chaque groupe compte pour une seule boîte. Conserver l’ordre pour les ex æquo.
pub(crate) fn boites(doc: &ccraft_coeur::Document, selection: &[usize]) -> Vec<(Vec<usize>, Rect)> {
    let mut resultat: Vec<(Vec<usize>, Rect)> = vec![];
    let mut groupes = std::collections::BTreeMap::new();
    for &i in selection {
        let Some(r) = doc.annotations.get(i).and_then(Annotation::boite) else {
            continue;
        };
        if let Some(g) = doc.objets.get(&i).and_then(|o| o.groupe) {
            let k = *groupes.entry(g).or_insert(resultat.len());
            if let Some((ids, zone)) = resultat.get_mut(k) {
                ids.push(i);
                *zone = union(*zone, r);
                continue;
            }
        }
        resultat.push((vec![i], r));
    }
    resultat
}

/// Les repères dans un sens : verticaux pour l'alignement horizontal.
fn reperes_du_sens(reperes: Option<&Reperes>, horizontal: bool) -> Vec<f32> {
    let mut v = reperes
        .map(|r| {
            if horizontal {
                r.verticaux.clone()
            } else {
                r.horizontaux.clone()
            }
        })
        .unwrap_or_default();
    v.sort_by(f32::total_cmp);
    v
}

/// Aligne les annotations choisies sur `bord`. Rend chacune déplacée, avec son indice ;
/// rien si l'alignement n'a pas de quoi se faire — des repères absents.
pub fn aligner(
    doc: &ccraft_coeur::Document,
    selection: &[usize],
    bord: Bord,
    reference: Reference,
    image: Image,
    reperes: Option<&Reperes>,
) -> Vec<(usize, Annotation)> {
    let boites = boites(doc, selection);
    let Some(ensemble) = boites.iter().map(|(_, r)| *r).reduce(union) else {
        return Vec::new();
    };
    let h = bord.horizontal();
    let cible = match reference {
        Reference::Selection if boites.len() > 1 => {
            let (debut, long) = sur(ensemble, h);
            debut + long * bord.part()
        }
        Reference::Selection | Reference::Image => {
            let (debut, long) = sur(image.gardee, h);
            debut + long * bord.part()
        }
        Reference::Reperes => {
            let (debut, long) = sur(ensemble, h);
            let ici = debut + long * bord.part();
            match reperes_du_sens(reperes, h)
                .into_iter()
                .min_by(|a, b| (a - ici).abs().total_cmp(&(b - ici).abs()))
            {
                Some(r) => r,
                None => return Vec::new(),
            }
        }
    };
    boites
        .into_iter()
        .flat_map(|(ids, r)| {
            let (debut, long) = sur(r, h);
            let d = cible - (debut + long * bord.part());
            let (dx, dy) = if h { (d, 0.) } else { (0., d) };
            ids.into_iter()
                .filter(move |_| d.abs() >= 0.05)
                .map(move |i| {
                    (
                        i,
                        crate::modele::deplacee(&doc.annotations[i], dx, dy, image.dimensions),
                    )
                })
        })
        .collect()
}

/// Répartit les annotations choisies le long d'`axe`. Sans `ecart`, les vides entre elles
/// deviennent égaux : entre les deux extrêmes pour la sélection, et d'un bord à l'autre —
/// marges comprises — pour l'image ou les deux repères extrêmes. Avec `ecart`, chacune suit
/// la précédente à `ecart` pixels, à partir de la première.
pub fn repartir(
    doc: &ccraft_coeur::Document,
    selection: &[usize],
    axe: Axe,
    ecart: Option<f32>,
    reference: Reference,
    image: Image,
    reperes: Option<&Reperes>,
) -> Vec<(usize, Annotation)> {
    let h = axe == Axe::Horizontal;
    let mut boites = boites(doc, selection);
    boites.sort_by(|a, b| sur(a.1, h).0.total_cmp(&sur(b.1, h).0));
    let n = boites.len();
    let total: f32 = boites.iter().map(|(_, r)| sur(*r, h).1).sum();
    let (depart, vide) = match (ecart, reference) {
        (Some(e), _) if n >= 2 => (sur(boites[0].1, h).0, e),
        (Some(_), _) => return Vec::new(),
        (None, Reference::Selection) => {
            if n < 3 {
                return Vec::new();
            }
            let debut = sur(boites[0].1, h).0;
            let fin = boites
                .iter()
                .map(|(_, r)| {
                    let (d, l) = sur(*r, h);
                    d + l
                })
                .fold(f32::NEG_INFINITY, f32::max);
            (debut, (fin - debut - total) / (n - 1) as f32)
        }
        (None, Reference::Image | Reference::Reperes) => {
            let (debut, fin) = if reference == Reference::Image {
                let (debut, long) = sur(image.gardee, h);
                (debut, debut + long)
            } else {
                let r = reperes_du_sens(reperes, h);
                match (r.first(), r.last()) {
                    (Some(&a), Some(&b)) if b > a => (a, b),
                    _ => return Vec::new(),
                }
            };
            if n == 0 {
                return Vec::new();
            }
            let vide = (fin - debut - total) / (n + 1) as f32;
            (debut + vide, vide)
        }
    };
    let mut ici = depart;
    let mut rendues = Vec::new();
    for (ids, r) in boites {
        let (debut, long) = sur(r, h);
        let d = ici - debut;
        if d.abs() >= 0.05 {
            let (dx, dy) = if h { (d, 0.0) } else { (0.0, d) };
            for i in ids {
                rendues.push((
                    i,
                    crate::modele::deplacee(&doc.annotations[i], dx, dy, image.dimensions),
                ));
            }
        }
        ici += long + vide;
    }
    rendues
}

// --- L'aimantation --------------------------------------------------------------------------

/// À quoi s'aimante ce qu'on déplace, étire ou trace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aimant {
    /// Le pas de la grille, en pixels de l'image, quand elle aimante.
    pub grille: Option<f32>,
    /// Aux repères, aux bords et au milieu de l'image, aux autres annotations.
    pub reperes: bool,
    pub image: bool,
    pub objets: bool,
    /// La distance, en pixels de l'image, sous laquelle une cible prend.
    pub seuil: f32,
}

/// Une ligne de rappel : la cible où quelque chose vient de s'aimanter, pour la montrer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rappel {
    /// Une ligne verticale en x = `position`, ou horizontale en y = `position`.
    pub verticale: bool,
    pub position: f32,
}

/// Les cibles de l'aimantation, sur chaque axe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cibles {
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    pub pas: Option<f32>,
    /// D'où part la grille : le coin de l'image.
    pub coin: (f32, f32),
}

/// Les cibles d'un document : ses repères, les bords et le milieu de `image` — ce qu'on garde
/// de l'origine —, les bords et le milieu des annotations qui ne sont pas dans `exclues`.
pub fn cibles(
    annotations: &[Annotation],
    exclues: &[usize],
    reperes: Option<&Reperes>,
    image: Rect,
    aimant: &Aimant,
) -> Cibles {
    let mut c = Cibles {
        pas: aimant.grille.filter(|p| *p >= 1.0),
        coin: (image.x, image.y),
        ..Cibles::default()
    };
    if aimant.reperes
        && let Some(r) = reperes
    {
        c.xs.extend(&r.verticaux);
        c.ys.extend(&r.horizontaux);
    }
    if aimant.image {
        let (x, y, l, h) = (image.x, image.y, image.largeur, image.hauteur);
        c.xs.extend([x, x + l / 2.0, x + l]);
        c.ys.extend([y, y + h / 2.0, y + h]);
    }
    if aimant.objets {
        for (i, a) in annotations.iter().enumerate() {
            if exclues.contains(&i) {
                continue;
            }
            if let Some(b) = a.boite() {
                c.xs.extend([b.x, b.x + b.largeur / 2.0, b.x + b.largeur]);
                c.ys.extend([b.y, b.y + b.hauteur / 2.0, b.y + b.hauteur]);
            }
        }
    }
    c
}

/// La meilleure correction d'un axe : celle qui mène l'un des `bords` sur une cible, ou sur une
/// ligne de la grille — son départ et son pas —, la plus courte sous le seuil. Une cible nommée prime sur la grille à égalité.
fn corriger(
    bords: &[f32],
    cibles: &[f32],
    grille: Option<(f32, f32)>,
    seuil: f32,
) -> (f32, Option<f32>) {
    let mut meilleure: Option<(f32, Option<f32>)> = None;
    let mut garder = |d: f32, cible: Option<f32>| {
        if d.abs() <= seuil && meilleure.is_none_or(|(m, _)| d.abs() < m.abs() - 1e-4) {
            meilleure = Some((d, cible));
        }
    };
    for &b in bords {
        for &c in cibles {
            garder(c - b, Some(c));
        }
    }
    if let Some((coin, pas)) = grille {
        for &b in bords {
            garder(coin + ((b - coin) / pas).round() * pas - b, None);
        }
    }
    meilleure.unwrap_or((0.0, None))
}

/// La correction qui aimante une boîte déplacée : ses bords et son milieu, sur chaque axe.
pub fn aimanter_la_boite(boite: Rect, cibles: &Cibles, seuil: f32) -> (f32, f32, Vec<Rappel>) {
    let (dx, cx) = corriger(
        &[
            boite.x,
            boite.x + boite.largeur / 2.0,
            boite.x + boite.largeur,
        ],
        &cibles.xs,
        cibles.pas.map(|p| (cibles.coin.0, p)),
        seuil,
    );
    let (dy, cy) = corriger(
        &[
            boite.y,
            boite.y + boite.hauteur / 2.0,
            boite.y + boite.hauteur,
        ],
        &cibles.ys,
        cibles.pas.map(|p| (cibles.coin.1, p)),
        seuil,
    );
    let mut rappels = Vec::new();
    if let Some(x) = cx {
        rappels.push(Rappel {
            verticale: true,
            position: x,
        });
    }
    if let Some(y) = cy {
        rappels.push(Rappel {
            verticale: false,
            position: y,
        });
    }
    (dx, dy, rappels)
}

/// Un point aimanté : un bout de trait, un coin tiré.
pub fn aimanter_le_point(p: Point, cibles: &Cibles, seuil: f32) -> (Point, Vec<Rappel>) {
    let (dx, cx) = corriger(
        &[p.x],
        &cibles.xs,
        cibles.pas.map(|pas| (cibles.coin.0, pas)),
        seuil,
    );
    let (dy, cy) = corriger(
        &[p.y],
        &cibles.ys,
        cibles.pas.map(|pas| (cibles.coin.1, pas)),
        seuil,
    );
    let mut rappels = Vec::new();
    if let Some(x) = cx {
        rappels.push(Rappel {
            verticale: true,
            position: x,
        });
    }
    if let Some(y) = cy {
        rappels.push(Rappel {
            verticale: false,
            position: y,
        });
    }
    (au_dixieme(Point::new(p.x + dx, p.y + dy)), rappels)
}

// --- Petits outils -------------------------------------------------------------------------

pub fn union(a: Rect, b: Rect) -> Rect {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    Rect {
        x,
        y,
        largeur: (a.x + a.largeur).max(b.x + b.largeur) - x,
        hauteur: (a.y + a.hauteur).max(b.y + b.hauteur) - y,
    }
}

fn etendue(points: impl Iterator<Item = Point>) -> Option<Rect> {
    points
        .map(|p| Rect {
            x: p.x,
            y: p.y,
            largeur: 0.0,
            hauteur: 0.0,
        })
        .reduce(union)
}

fn rect_de(r: &RectPx) -> Rect {
    Rect {
        x: r.x as f32,
        y: r.y as f32,
        largeur: r.largeur as f32,
        hauteur: r.hauteur as f32,
    }
}

fn au_dixieme(p: Point) -> Point {
    Point::new((p.x * 10.0).round() / 10.0, (p.y * 10.0).round() / 10.0)
}

fn au_dixieme_r(r: Rect) -> Rect {
    let d = |v: f32| (v * 10.0).round() / 10.0;
    Rect {
        x: d(r.x),
        y: d(r.y),
        largeur: d(r.largeur).max(0.1),
        hauteur: d(r.hauteur).max(0.1),
    }
}
