//! Où poser le numéro et la flèche d'un geste. Rien ne dit ce que l'écran montre : on relève
//! ses contours, et l'on cherche autour de la cible la place qui en couvre le moins. La flèche
//! s'arrête au bord du libellé visé, sans le toucher.
use ccraft_coeur::{ImageRvba, Point, RectPx};

/// Un rectangle : gauche, haut, droite, bas.
type Boite = [f32; 4];

pub(super) struct Gabarit {
    /// Les pixels de l'image pour un point.
    pub echelle: f32,
    /// Le diamètre du numéro et l'épaisseur du trait, en pixels de l'image.
    pub taille: f32,
    pub epaisseur: f32,
}

pub(super) struct Reperes {
    pub centre: Point,
    pub fleche: (Point, Point),
}

/// Les contours de l'image autour de la cible, en somme cumulée : compter ceux d'un rectangle
/// ne dépend pas de sa taille.
struct Contours<'a> {
    image: &'a ImageRvba,
    x: u32,
    y: u32,
    l: usize,
    h: usize,
    cumul: Vec<u32>,
}

/// L'écart, sur les trois composantes, qui fait un contour. Un dégradé reste dessous.
const CONTOUR: u32 = 45;

fn ecart(a: [u8; 4], b: [u8; 4]) -> u32 {
    (0..3).map(|i| u32::from(a[i].abs_diff(b[i]))).sum()
}

impl<'a> Contours<'a> {
    fn autour(image: &'a ImageRvba, p: Point, portee: f32) -> Self {
        let debut = |v: f32, cote: u32| ((v - portee).max(0.) as u32).min(cote - 1);
        let fin = |v: f32, cote: u32| ((v + portee).max(1.) as u32).clamp(1, cote);
        let (x, y) = (debut(p.x, image.largeur()), debut(p.y, image.hauteur()));
        let l = fin(p.x, image.largeur()).saturating_sub(x) as usize;
        let h = fin(p.y, image.hauteur()).saturating_sub(y) as usize;
        let mut cumul = vec![0u32; (l + 1) * (h + 1)];
        for j in 0..h {
            let mut rangee = 0;
            for i in 0..l {
                let (u, v) = (x + i as u32, y + j as u32);
                let ici = image.pixel(u, v);
                let bord = u > 0 && ecart(ici, image.pixel(u - 1, v)) > CONTOUR
                    || v > 0 && ecart(ici, image.pixel(u, v - 1)) > CONTOUR;
                rangee += u32::from(bord);
                cumul[(j + 1) * (l + 1) + i + 1] = cumul[j * (l + 1) + i + 1] + rangee;
            }
        }
        Self {
            image,
            x,
            y,
            l,
            h,
            cumul,
        }
    }

    fn compte(&self, [gauche, haut, droite, bas]: Boite) -> f32 {
        let x = |v: f32| (v - self.x as f32).clamp(0., self.l as f32) as usize;
        let y = |v: f32| (v - self.y as f32).clamp(0., self.h as f32) as usize;
        let (a, b) = (x(gauche.floor()), y(haut.floor()));
        let (c, d) = (x(droite.ceil()).max(a), y(bas.ceil()).max(b));
        let s = |i: usize, j: usize| self.cumul[j * (self.l + 1) + i];
        ((s(c, d) + s(a, b)) - (s(a, d) + s(c, b))) as f32
    }

    /// D'une rangée ou d'une colonne à l'autre, à partir de `debut`, tant que les contours se
    /// suivent à moins de `trou` pixels.
    fn etendre(
        &self,
        debut: f32,
        sens: f32,
        trou: f32,
        max: f32,
        vide: impl Fn(f32) -> bool,
    ) -> f32 {
        let (mut dernier, mut pas) = (debut, 0.);
        while pas <= max {
            let v = debut + sens * pas;
            if !vide(v) {
                dernier = v;
            } else if (v - dernier).abs() > trou {
                break;
            }
            pas += 1.;
        }
        dernier
    }

    /// Le texte sous la cible, ou juste à côté : ce que la flèche ne doit pas couvrir.
    fn libelle(&self, p: Point, k: f32) -> Option<Boite> {
        let colonne = |x: f32| self.compte([x, p.y - 8. * k, x + 1., p.y + 8. * k]) == 0.;
        let pas = (12. * k) as i32;
        let depart = (0..=pas)
            .flat_map(|d| [p.x + d as f32, p.x - d as f32])
            .find(|x| !colonne(*x))?;
        let (loin, mot) = (260. * k, 9. * k);
        let gauche = self.etendre(depart, -1., mot, loin, colonne);
        let droite = self.etendre(depart, 1., mot, loin, colonne) + 1.;
        let rangee = |y: f32| self.compte([gauche, y, droite, y + 1.]) == 0.;
        let ligne = (0..=(8. * k) as i32)
            .flat_map(|d| [p.y + d as f32, p.y - d as f32])
            .find(|y| !rangee(*y))?;
        let haut = self.etendre(ligne, -1., 2. * k, 14. * k, rangee);
        let bas = self.etendre(ligne, 1., 2. * k, 14. * k, rangee) + 1.;
        Some([gauche, haut, droite, bas])
    }

    /// Le bouton ou la rangée qui porte la cible : un aplat, jusqu'à ce que sa couleur change.
    /// Rien si l'aplat est plus haut qu'un élément : c'est la page.
    fn element(&self, p: Point, libelle: Option<Boite>, k: f32) -> Option<Boite> {
        let [gauche, haut, droite, bas] = libelle.unwrap_or([p.x, p.y, p.x, p.y]);
        let (cx, cy) = ((gauche + droite) / 2., (haut + bas) / 2.);
        let max = [
            self.image.largeur() as f32 - 1.,
            self.image.hauteur() as f32 - 1.,
        ];
        let couleur = |x: f32, y: f32| {
            let (x, y) = (x.clamp(0., max[0]), y.clamp(0., max[1]));
            self.image.pixel(x as u32, y as u32)
        };
        let marge = 2. * k;
        let aller = |x: f32, y: f32, dx: f32, dy: f32, loin: f32| {
            let fond = couleur(x, y);
            let mut d = 0.;
            while d < loin && ecart(couleur(x + dx * d, y + dy * d), fond) <= CONTOUR {
                d += 1.;
            }
            d
        };
        let vers_le_haut = aller(cx, haut - marge, 0., -1., 90. * k);
        let vers_le_bas = aller(cx, bas + marge, 0., 1., 90. * k);
        let a_gauche = aller(gauche - marge, cy, -1., 0., 400. * k);
        let a_droite = aller(droite + marge, cy, 1., 0., 400. * k);
        let boite = [
            gauche - marge - a_gauche,
            haut - marge - vers_le_haut,
            droite + marge + a_droite,
            bas + marge + vers_le_bas,
        ];
        (boite[3] - boite[1] <= 90. * k && boite[2] - boite[0] <= 400. * k).then_some(boite)
    }

    /// Ce que couvre un trait de `de` à `vers`, dont la pointe s'élargit depuis `vers`, avec un
    /// peu d'`air` : au ras de l'option voisine, on ne sait plus laquelle est visée.
    fn sous_le_trait(&self, de: Point, vers: Point, epaisseur: f32, air: f32) -> f32 {
        let (dx, dy) = (de.x - vers.x, de.y - vers.y);
        let longueur = dx.hypot(dy).max(1.);
        let pas = epaisseur.max(1.);
        let mut total = 0.;
        let mut s = pas / 2.;
        while s < longueur {
            let demi = (s * 0.7 + 1.).min(epaisseur * 1.8 + air);
            let (x, y) = (vers.x + dx * s / longueur, vers.y + dy * s / longueur);
            total += self.compte([x - demi, y - demi, x + demi, y + demi]) * pas / (2. * demi);
            s += pas;
        }
        total
    }
}

fn se_touchent(a: Boite, b: Boite) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
fn agrandie([a, b, c, d]: Boite, de: f32) -> Boite {
    [a - de, b - de, c + de, d + de]
}

/// Où la demi-droite partie de `p` sort de la boîte.
fn sortie(p: Point, (dx, dy): (f32, f32), [a, b, c, d]: Boite) -> f32 {
    let vers = |v: f32, sens: f32, min: f32, max: f32| match sens {
        s if s > 1e-4 => (max - v) / s,
        s if s < -1e-4 => (min - v) / s,
        _ => f32::INFINITY,
    };
    vers(p.x, dx, a, c).min(vers(p.y, dy, b, d)).max(0.)
}

/// Le libellé sous la cible, sur le fond de son bouton : ce que le moteur de texte lit mieux
/// seul que dans l'image entière, où un texte blanc sur une couleur lui échappe.
pub(super) fn libelle(image: &ImageRvba, p: Point, echelle: f32) -> Option<RectPx> {
    let b = Contours::autour(image, p, 300. * echelle).libelle(p, echelle)?;
    let [x, y, c, d] = agrandie(b, 5. * echelle).map(|v| v.max(0.) as u32);
    let (c, d) = (c.min(image.largeur()), d.min(image.hauteur()));
    Some(RectPx {
        x,
        y,
        largeur: c.checked_sub(x)?,
        hauteur: d.checked_sub(y)?,
    })
}

const DIRECTIONS: usize = 24;

/// Les places essayées, des plus proches aux plus lointaines, dans toutes les directions.
fn essais() -> impl Iterator<Item = ((f32, f32), f32)> {
    [18., 24., 30., 38., 48., 60., 76., 96., 120., 150., 190.]
        .into_iter()
        .flat_map(|loin| {
            (0..DIRECTIONS).map(move |i| {
                let angle = std::f32::consts::TAU * i as f32 / DIRECTIONS as f32;
                ((angle.cos(), angle.sin()), loin)
            })
        })
}

/// À couverture égale, le numéro reste près de la cible et va vers le milieu de l'image, où il
/// a de la place.
fn preference(image: &ImageRvba, p: Point, (dx, dy): (f32, f32), loin: f32) -> f32 {
    let vers = Point::new(
        image.largeur() as f32 / 2. - p.x,
        image.hauteur() as f32 / 2. - p.y,
    );
    let accord = (vers.x * dx + vers.y * dy) / vers.x.hypot(vers.y).max(1.);
    loin * 0.2 - accord * 3.
}

fn dans_l_image(image: &ImageRvba, c: Point, taille: f32) -> bool {
    let m = taille * 0.6;
    c.x >= m && c.y >= m && c.x <= image.largeur() as f32 - m && c.y <= image.hauteur() as f32 - m
}

fn autour_de(c: Point, rayon: f32) -> Boite {
    [c.x - rayon, c.y - rayon, c.x + rayon, c.y + rayon]
}

/// Pour un clic : une flèche courte, du numéro vers la cible. Rien si l'image est trop petite.
pub(super) fn clic(image: &ImageRvba, p: Point, g: &Gabarit) -> Option<Reperes> {
    let k = g.echelle;
    let c = Contours::autour(image, p, 300. * k);
    let libelle = c.libelle(p, k);
    let element = c.element(p, libelle, k);
    // La pointe s'arrête avant le texte ; sans texte, juste avant le point cliqué.
    let interdite = libelle.map_or(autour_de(p, 3. * k), |b| {
        let b = agrandie(b, 4. * k);
        [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)]
    });
    let rayon = g.taille / 2.;
    let mut mieux: Option<(f32, Reperes)> = None;
    for (sens, loin) in essais() {
        let (dx, dy) = sens;
        let d = sortie(p, sens, interdite);
        let vers = Point::new(p.x + dx * d, p.y + dy * d);
        let fin = d + loin * k + rayon;
        let centre = Point::new(p.x + dx * fin, p.y + dy * fin);
        if !dans_l_image(image, centre, g.taille) {
            continue;
        }
        let de = Point::new(centre.x - dx * rayon * 1.1, centre.y - dy * rayon * 1.1);
        let numero = autour_de(centre, rayon + 3. * k);
        let couverts = 3. * c.compte(numero) + 2. * c.sous_le_trait(de, vers, g.epaisseur, 3. * k);
        let mut note = couverts / k + preference(image, p, sens, loin);
        // Loin du point cliqué, au bout d'une longue phrase surtout, la pointe ne dirait plus
        // ce qui est visé.
        note += d / k * 0.6 + (d / k - 55.).max(0.) * 2.;
        // Par le côté d'un libellé, la pointe vise sa ligne ; par le haut ou le bas, le point
        // cliqué. Au coin, elle désignerait autant l'option voisine.
        let de_cote = vers.x <= interdite[0] + 0.5 || vers.x >= interdite[2] - 0.5;
        let travers = if de_cote {
            vers.y - (interdite[1] + interdite[3]) / 2.
        } else {
            vers.x - p.x
        };
        note += travers.abs() / k * 0.8;
        // Sous trente points, il ne reste de la flèche que sa pointe : à défaut de place.
        note += (30. - loin).max(0.) * 2.;
        if se_touchent(numero, interdite) {
            note += 1e6;
        }
        // Posé sur le bouton, le numéro n'en cache pas le texte, mais il en change l'aspect.
        if element.is_some_and(|e| se_touchent(numero, e)) {
            note += 60.;
        }
        if mieux.as_ref().is_none_or(|(n, _)| note < *n) {
            let fleche = (de, vers);
            mieux = Some((note, Reperes { centre, fleche }));
        }
    }
    mieux.map(|(_, r)| r)
}

/// Pour un glissement : la flèche est le geste lui-même. Seul le numéro cherche sa place, près
/// du départ et à l'écart du trait.
pub(super) fn glissement(image: &ImageRvba, de: Point, vers: Point, g: &Gabarit) -> Option<Point> {
    let k = g.echelle;
    let c = Contours::autour(image, de, 300. * k);
    let rayon = g.taille / 2.;
    let (tx, ty) = (vers.x - de.x, vers.y - de.y);
    let trait_ = tx.hypot(ty).max(1.);
    let mut mieux: Option<(f32, Point)> = None;
    for (sens, loin) in essais() {
        let fin = rayon + (loin - 12.) * k;
        let centre = Point::new(de.x + sens.0 * fin, de.y + sens.1 * fin);
        let (ax, ay) = (centre.x - de.x, centre.y - de.y);
        let le_long = ((ax * tx + ay * ty) / trait_).clamp(0., trait_);
        let ecart = (ax - tx * le_long / trait_).hypot(ay - ty * le_long / trait_);
        if !dans_l_image(image, centre, g.taille) || ecart < rayon + g.epaisseur * 1.5 {
            continue;
        }
        let note =
            c.compte(autour_de(centre, rayon + 3. * k)) / k + preference(image, de, sens, loin);
        if mieux.as_ref().is_none_or(|(n, _)| note < *n) {
            mieux = Some((note, centre));
        }
    }
    mieux.map(|(_, p)| p)
}
