//! Où se pose une nouvelle vue. Le recouvrement doit être exact, unique, et montrer quelque
//! chose : du blanc coïncide avec du blanc à n'importe quelle hauteur. Deux marges vides ne
//! rendent donc pas une vue ambiguë, et une vue vide ne se colle nulle part.
use super::*;

/// Ce qu'une partie commune prouve d'un déplacement.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Preuve {
    /// La même couleur tout du long : tous les déplacements s'y valent.
    Aucune,
    /// Elle change le long du déplacement, sans détail : un trait de tableau, des rayures.
    Faible,
    /// Des coins de lettres ou de cadres, qui ne se superposent qu'à eux-mêmes.
    Sure,
}

/// Une ou deux lettres : en deçà, rien ne distingue une place d'une autre. Une toute petite
/// zone n'en demande pas tant.
fn requis(surface: u64) -> u32 {
    (surface / 8).clamp(1, 16) as u32
}

/// Les détails de la partie mobile d'une vue, dans ses propres coordonnées.
struct Details {
    /// Les coins : un pixel qui diffère de son voisin de gauche et de celui du dessus. Le bord
    /// d'un trait n'en est pas un.
    coins: Vec<(u32, u32)>,
    /// Combien de coins avant chaque ligne, avant chaque colonne.
    coins_avant: [Vec<u32>; 2],
    /// Combien de lignes, de colonnes, diffèrent de la précédente.
    ruptures_avant: [Vec<u32>; 2],
}

impl Details {
    fn de(image: &ImageRvba, bandes: Bandes, vue: Vue) -> Self {
        let (l, h) = (vue.largeur, vue.hauteur);
        let pixel = |x: u32, y: u32| image.pixel(bandes.gauche + x, bandes.haut + y);
        let mut coins = vec![];
        let mut par = [vec![0u32; h as usize], vec![0u32; l as usize]];
        let mut ruptures = [vec![false; h as usize], vec![false; l as usize]];
        for y in 0..h {
            for x in 0..l {
                let p = pixel(x, y);
                let dessus = y > 0 && pixel(x, y - 1) != p;
                let gauche = x > 0 && pixel(x - 1, y) != p;
                ruptures[0][y as usize] |= dessus;
                ruptures[1][x as usize] |= gauche;
                if dessus && gauche {
                    coins.push((x, y));
                    par[0][y as usize] += 1;
                    par[1][x as usize] += 1;
                }
            }
        }
        let cumuler = |v: &[u32]| {
            let mut total = 0;
            std::iter::once(0)
                .chain(v.iter().map(|n| {
                    total += n;
                    total
                }))
                .collect::<Vec<u32>>()
        };
        Self {
            coins,
            coins_avant: par.map(|v| cumuler(&v)),
            ruptures_avant: ruptures
                .map(|v| cumuler(&v.into_iter().map(u32::from).collect::<Vec<_>>())),
        }
    }

    /// Ce que prouve la partie commune `debut..fin`, prise le long du déplacement. Un pixel
    /// du bord n'y compte que comparé à un voisin lui aussi commun.
    fn preuve(&self, horizontal: bool, debut: u32, fin: u32, travers: u32) -> Preuve {
        let axe = usize::from(horizontal);
        let entre = |v: &[u32]| v[fin as usize] - v[(debut + 1).min(fin) as usize];
        if entre(&self.coins_avant[axe]) >= requis(u64::from(fin - debut) * u64::from(travers)) {
            Preuve::Sure
        } else if entre(&self.ruptures_avant[axe]) > 0 {
            Preuve::Faible
        } else {
            Preuve::Aucune
        }
    }
}

/// L'endroit où une vue contredit l'assemblage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflit {
    /// La place de la vue, là où le reste de son contenu s'accorde.
    pub vue: Vue,
    /// Les pixels différents, dans la nouvelle vue.
    pub zone: RectPx,
}

impl Planche {
    /// Le conflit du dernier ajout refusé, tant qu'aucun autre n'a été tenté.
    pub fn conflit(&self) -> Option<Conflit> {
        self.conflit
    }

    /// Ce que l'assemblage montre déjà à l'endroit d'une `zone` de `vue`. Un pixel jamais
    /// pris reste transparent.
    pub fn deja_la(&self, vue: Vue, zone: RectPx) -> ImageRvba {
        let mut pixels = Vec::with_capacity(zone.largeur as usize * zone.hauteur as usize * 4);
        for y in zone.y..zone.y + zone.hauteur {
            for x in zone.x..zone.x + zone.largeur {
                let p = self.pixel(self.bandes.point(vue, x, y));
                pixels.extend_from_slice(&p.unwrap_or([0; 4]));
            }
        }
        ImageRvba::new(zone.largeur, zone.hauteur, pixels)
            .expect("autant de pixels que la zone en compte")
            .avec_densite(self.densite)
    }

    /// Le pixel d'une vue, à sa place dans la partie mobile.
    fn mobile(&self, image: &ImageRvba, v: Vue, (x, y): Point) -> Pixel {
        image.pixel(
            self.bandes.gauche + (x - v.x) as u32,
            self.bandes.haut + (y - v.y) as u32,
        )
    }

    fn score(&self, v: Vue, image: &ImageRvba) -> Option<(u32, u32)> {
        let a = self.derniere();
        let x0 = v.x.max(a.x);
        let y0 = v.y.max(a.y);
        let x1 = (v.x + v.largeur as i32).min(a.x + a.largeur as i32);
        let y1 = (v.y + v.hauteur as i32).min(a.y + a.hauteur as i32);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let mut erreurs = 0;
        let mut total = 0;
        for y in (y0..y1).step_by(((y1 - y0) / 13).max(1) as usize) {
            for x in (x0..x1).step_by(((x1 - x0) / 19).max(1) as usize) {
                if self.pixel((x, y))? != self.mobile(image, v, (x, y)) {
                    erreurs += 1
                }
                total += 1;
                if erreurs > 40 {
                    return None;
                }
            }
        }
        Some((erreurs, total))
    }

    fn identique(&self, v: Vue, image: &ImageRvba) -> bool {
        let a = self.derniere();
        for y in v.y.max(a.y)..(v.y + v.hauteur as i32).min(a.y + a.hauteur as i32) {
            for x in v.x.max(a.x)..(v.x + v.largeur as i32).min(a.x + a.largeur as i32) {
                if self.pixel((x, y)) != Some(self.mobile(image, v, (x, y))) {
                    return false;
                }
            }
        }
        true
    }

    /// Le poids de ce qui s'accorde quand `v` est la bonne place et qu'une partie du contenu
    /// a changé : les détails des lignes restées les mêmes. `None` si ce n'est pas la bonne
    /// place. Des lignes de tableau décalées d'un cran se ressemblent sans qu'aucune soit la
    /// même ; il faut donc des lignes entières, à bonne distance de celles qui diffèrent.
    fn accord_partiel(
        &self,
        v: Vue,
        image: &ImageRvba,
        details: &Details,
        horizontal: bool,
    ) -> Option<u32> {
        const ECART: usize = 4;
        let a = self.derniere();
        let axe = |v: Vue, h: bool| {
            if h {
                (v.x, v.x + v.largeur as i32)
            } else {
                (v.y, v.y + v.hauteur as i32)
            }
        };
        let commun = |h: bool| {
            let ((a0, a1), (b0, b1)) = (axe(a, h), axe(v, h));
            (a0.max(b0), a1.min(b1))
        };
        let (long, travers) = (commun(horizontal), commun(!horizontal));
        let point = |i: i32, j: i32| if horizontal { (i, j) } else { (j, i) };
        // Quelques coins suffisent à écarter presque toutes les places.
        let dedans: Vec<Point> = details
            .coins
            .iter()
            .step_by((details.coins.len() / 160).max(1))
            .map(|&(x, y)| (v.x + x as i32, v.y + y as i32))
            .filter(|&(x, y)| {
                let (i, j) = if horizontal { (x, y) } else { (y, x) };
                (long.0..long.1).contains(&i) && (travers.0..travers.1).contains(&j)
            })
            .collect();
        let justes = dedans
            .iter()
            .filter(|&&p| self.pixel(p) == Some(self.mobile(image, v, p)))
            .count();
        if justes * 5 < dedans.len() * 2 {
            return None;
        }
        let pareilles: Vec<bool> = (long.0..long.1)
            .map(|i| {
                (travers.0..travers.1).all(|j| {
                    let p = point(i, j);
                    self.pixel(p) == Some(self.mobile(image, v, p))
                })
            })
            .collect();
        let avant = &details.coins_avant[usize::from(horizontal)];
        let debut = (long.0 - axe(v, horizontal).0) as usize;
        let n = pareilles.len();
        let accord: u32 = (0..n)
            .filter(|&k| {
                pareilles[k.saturating_sub(ECART)..(k + ECART + 1).min(n)]
                    .iter()
                    .all(|p| *p)
            })
            .map(|k| avant[debut + k + 1] - avant[debut + k])
            .sum();
        let total = avant[debut + n] - avant[debut];
        let surface = n as u64 * (travers.1 - travers.0) as u64;
        (accord >= requis(surface) && accord * 5 >= total * 2).then_some(accord)
    }

    /// Le cadre des pixels de `image` qui contredisent l'assemblage quand elle est en `v`.
    fn differences(&self, v: Vue, image: &ImageRvba) -> Option<Conflit> {
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for y in 0..image.hauteur() {
            for x in 0..image.largeur() {
                let deja = self.pixel(self.bandes.point(v, x, y));
                if deja.is_some_and(|p| p != image.pixel(x, y)) {
                    (x0, y0) = (x0.min(x), y0.min(y));
                    (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        (x0 < x1).then(|| Conflit {
            vue: v,
            zone: RectPx {
                x: x0,
                y: y0,
                largeur: x1 - x0,
                hauteur: y1 - y0,
            },
        })
    }

    /// La place d'une vue qui ne touche pas la dernière, cherchée contre toutes les autres :
    /// revenir d'un coup au début d'une page. Tout ce qui y est déjà pris doit être le même,
    /// sur un cinquième de la vue au moins, et un seul endroit doit convenir.
    fn retrouver(&self, b: Vue, image: &ImageRvba, details: &Details) -> Resultat<Option<Vue>> {
        let temoins: Vec<(u32, u32)> = details
            .coins
            .iter()
            .step_by((details.coins.len() / 24).max(1))
            .copied()
            .collect();
        let mut places = BTreeSet::new();
        for e in self.vues().map(|v| (v, b)).collect::<Vec<_>>() {
            let (a, b) = e;
            for (horizontal, avant, apres) in
                [(false, a.hauteur, b.hauteur), (true, a.largeur, b.largeur)]
            {
                let min = (avant.min(apres) / 5).max(2) as i32;
                for d in min - apres as i32..=avant as i32 - min {
                    places.insert(if horizontal {
                        (a.x + d, a.y)
                    } else {
                        (a.x, a.y + d)
                    });
                }
            }
        }
        let mut trouvee = None;
        'place: for (x, y) in places {
            let v = Vue { x, y, ..b };
            let mut vus = 0;
            for &(u, w) in &temoins {
                let p = (x + u as i32, y + w as i32);
                match self.pixel(p) {
                    Some(q) if q == self.mobile(image, v, p) => vus += 1,
                    Some(_) => continue 'place,
                    None => {}
                }
            }
            if vus == 0 {
                continue;
            }
            let mut deja = 0u64;
            for j in y..y + b.hauteur as i32 {
                for i in x..x + b.largeur as i32 {
                    match self.pixel((i, j)) {
                        Some(q) if q == self.mobile(image, v, (i, j)) => deja += 1,
                        Some(_) => continue 'place,
                        None => {}
                    }
                }
            }
            let coins = details
                .coins
                .iter()
                .filter(|&&(u, w)| self.pixel((x + u as i32, y + w as i32)).is_some())
                .count() as u32;
            if deja * 5 < b.surface() || coins < requis(deja) {
                continue;
            }
            if trouvee.is_some() {
                return Err(Incident::Ambigu);
            }
            trouvee = Some(v);
        }
        Ok(trouvee)
    }

    /// On ne déduit jamais une position d'un numéro de ligne. Deux placements
    /// exacts concurrents interdisent de retenir le plus grand par défaut.
    pub fn ajouter(&mut self, image: &ImageRvba) -> Resultat<Raccord> {
        self.conflit = None;
        if image.densite() != self.densite {
            return Err(Incident::Dimensions);
        }
        let a = self.derniere();
        let b = self.bandes.interieur(image)?;
        let sur_place = Vue {
            x: a.x,
            y: a.y,
            ..b
        };
        let immobile = sur_place == a && self.identique(a, image);
        let details = Details::de(image, self.bandes, b);
        let mut position = None;
        let mut faibles = 0;
        let mut change: Option<(u32, Vue)> = None;
        for horizontal in [false, true] {
            let (avant, apres, travers) = if horizontal {
                (a.largeur, b.largeur, a.hauteur.min(b.hauteur))
            } else {
                (a.hauteur, b.hauteur, a.largeur.min(b.largeur))
            };
            let min = (avant.min(apres) / 5).max(2) as i32;
            for delta in min - apres as i32..=avant as i32 - min {
                if delta == 0 && (horizontal || immobile) {
                    continue;
                }
                let v = Vue {
                    x: a.x + if horizontal { delta } else { 0 },
                    y: a.y + if horizontal { 0 } else { delta },
                    ..b
                };
                let debut = (-delta).max(0) as u32;
                let fin = (avant as i32 - delta).min(apres as i32) as u32;
                let preuve = details.preuve(horizontal, debut, fin, travers);
                if preuve == Preuve::Aucune {
                    continue;
                }
                let Some((ecarts, n)) = self.score(v, image) else {
                    continue;
                };
                if ecarts == 0 && self.identique(v, image) {
                    if preuve == Preuve::Faible {
                        faibles += 1;
                    } else if position.is_some() || immobile {
                        return Err(Incident::Ambigu);
                    } else {
                        position = Some(v)
                    }
                } else if ecarts * 8 <= n
                    && preuve == Preuve::Sure
                    && let Some(accord) = self.accord_partiel(v, image, &details, horizontal)
                    && change.is_none_or(|(mieux, _)| accord > mieux)
                {
                    change = Some((accord, v))
                }
            }
        }
        if immobile {
            // Le contenu n'a pas bougé ; une bande fixe a pu changer.
            self.conflit = self.differences(a, image);
            return if self.conflit.is_some() {
                Err(Incident::Modifie)
            } else {
                Ok(Raccord::Immobile)
            };
        }
        if position.is_none() {
            if let Some((_, v)) = change {
                self.conflit = self.differences(v, image);
                return Err(Incident::Modifie);
            }
            position = self.retrouver(b, image, &details)?;
        }
        let v = position.ok_or(if faibles > 1 {
            Incident::Ambigu
        } else {
            Incident::AucunRepere
        })?;
        let pixels = match self.inserer(image, v) {
            Err(Incident::Modifie) => {
                self.conflit = self.differences(v, image);
                return Err(Incident::Modifie);
            }
            r => r?,
        };
        Ok(if pixels == 0 {
            Raccord::Retour
        } else {
            Raccord::Ajout {
                dx: v.x - a.x,
                dy: v.y - a.y,
                pixels,
            }
        })
    }
}
