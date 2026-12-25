//! La carte des prises : ce qui est acquis, ce qui manque dans l'enveloppe des vues, et de
//! quel côté aller le chercher. Au-delà de l'enveloppe, rien n'est annoncé : personne ne sait
//! où finit une page qui défile.
use super::*;

/// Les bords des vues, triés sur chaque axe, et combien de vues couvrent chaque case.
struct Cases {
    xs: Vec<i32>,
    ys: Vec<i32>,
    compte: Vec<i32>,
}

impl Cases {
    fn prise(&self, i: usize, j: usize) -> bool {
        self.compte[j * self.xs.len() + i] > 0
    }
}

impl Planche {
    /// Les vues qui ont apporté des pixels, dans l'ordre. Un retour sur une zone déjà prise
    /// n'en est pas une.
    pub fn acquises(&self) -> Vec<Vue> {
        let mut avant = 0;
        self.historique
            .iter()
            .filter(|e| std::mem::replace(&mut avant, e.mobile) < e.mobile)
            .map(|e| e.point)
            .collect()
    }

    /// Le découpage de l'enveloppe par les bords des vues, et ce que chaque case a de pris.
    fn cases(&self) -> Cases {
        let vues = self.acquises();
        let bornes = |axe: fn(&Vue) -> (i32, u32)| {
            let mut b: Vec<i32> = vues
                .iter()
                .map(axe)
                .flat_map(|(debut, n)| [debut, debut + n as i32])
                .collect();
            b.sort_unstable();
            b.dedup();
            b
        };
        let (xs, ys) = (bornes(|v| (v.x, v.largeur)), bornes(|v| (v.y, v.hauteur)));
        // Chaque vue s'inscrit à ses quatre coins ; le cumul dit combien couvrent une case.
        let l = xs.len();
        let mut compte = vec![0i32; l * ys.len()];
        let rang = |b: &[i32], v: i32| b.partition_point(|n| *n < v);
        for v in &vues {
            let (x0, x1) = (rang(&xs, v.x), rang(&xs, v.x + v.largeur as i32));
            let (y0, y1) = (rang(&ys, v.y), rang(&ys, v.y + v.hauteur as i32));
            compte[y0 * l + x0] += 1;
            compte[y0 * l + x1] -= 1;
            compte[y1 * l + x0] -= 1;
            compte[y1 * l + x1] += 1;
        }
        for i in 0..compte.len() {
            let (x, y) = (i % l, i / l);
            let gauche = if x > 0 { compte[i - 1] } else { 0 };
            let dessus = if y > 0 { compte[i - l] } else { 0 };
            let coin = if x > 0 && y > 0 { compte[i - l - 1] } else { 0 };
            compte[i] += gauche + dessus - coin;
        }
        Cases { xs, ys, compte }
    }

    /// Les rectangles de l'enveloppe qu'aucune vue ne couvre, de haut en bas.
    pub fn trous(&self) -> Vec<Vue> {
        if self.complete() {
            return vec![];
        }
        let cases = self.cases();
        let mut trous: Vec<Vue> = vec![];
        for (j, y) in cases.ys.windows(2).enumerate() {
            let mut rangee: Vec<Vue> = vec![];
            for (i, x) in cases.xs.windows(2).enumerate() {
                if cases.prise(i, j) {
                    continue;
                }
                let largeur = (x[1] - x[0]) as u32;
                match rangee.last_mut() {
                    Some(t) if t.x + t.largeur as i32 == x[0] => t.largeur += largeur,
                    _ => rangee.push(Vue {
                        x: x[0],
                        y: y[0],
                        largeur,
                        hauteur: (y[1] - y[0]) as u32,
                    }),
                }
            }
            for t in rangee {
                match trous
                    .iter_mut()
                    .find(|a| a.x == t.x && a.largeur == t.largeur && a.y + a.hauteur as i32 == t.y)
                {
                    Some(a) => a.hauteur += t.hauteur,
                    None => trous.push(t),
                }
            }
        }
        trous
    }

    /// Le plus grand rectangle sans trou de l'assemblage : là où une prise incomplète peut
    /// s'arrêter sans qu'un pixel manque. `None` quand elle est déjà entière.
    pub fn portion_complete(&self) -> Option<Vue> {
        if self.complete() {
            return None;
        }
        let cases = self.cases();
        let (xs, ys) = (&cases.xs, &cases.ys);
        let mut meilleure: Option<Vue> = None;
        // De bande en bande, la hauteur prise d'un seul tenant au-dessus de chaque colonne ;
        // puis le plus grand rectangle posé sur cette ligne, par une pile de hauteurs
        // croissantes.
        let mut hauteurs = vec![0i32; xs.len()];
        for j in 0..ys.len() - 1 {
            let mut pile: Vec<(i32, i32)> = vec![];
            for i in 0..xs.len() {
                let h = if i + 1 < xs.len() && cases.prise(i, j) {
                    hauteurs[i] + ys[j + 1] - ys[j]
                } else {
                    0
                };
                hauteurs[i] = h;
                let mut debut = xs[i];
                while let Some(&(x, k)) = pile.last()
                    && k >= h
                {
                    pile.pop();
                    debut = x;
                    let v = Vue {
                        x,
                        y: ys[j + 1] - k,
                        largeur: (xs[i] - x) as u32,
                        hauteur: k as u32,
                    };
                    if meilleure.is_none_or(|m| v.surface() > m.surface()) {
                        meilleure = Some(v);
                    }
                }
                if h > 0 {
                    pile.push((debut, h));
                }
            }
        }
        meilleure
    }

    /// S'en tient à la portion complète, ou revient à l'enveloppe entière. Rien n'est défait :
    /// les tuiles gardent tout, et une prise de plus rouvre l'assemblage.
    pub fn limiter(&mut self, oui: bool) -> bool {
        let portion = if oui { self.portion_complete() } else { None };
        if portion.is_none() && (oui || self.portion.is_none()) {
            return false;
        }
        self.portion = portion;
        self.version += 1;
        true
    }

    /// S'en tient-on à une portion ?
    pub fn limitee(&self) -> bool {
        self.portion.is_some()
    }

    /// Où tombe `zone`, prise dans l'image de la vue `v`, une fois dans le rendu : le coin,
    /// puis la taille. Une vue refusée peut en dépasser.
    pub fn place(&self, v: Vue, zone: RectPx, fixes: bool) -> [i32; 4] {
        let cadre = self.cadre();
        let axe = |debut: u32, n: u32, avant: u32, mobile: u32, ecart: i32, total: u32| {
            let fixe = if fixes { avant as i32 } else { 0 };
            let point = |p: u32| {
                if p < avant {
                    p.min(fixe as u32) as i32
                } else if p - avant < mobile {
                    fixe + ecart + (p - avant) as i32
                } else {
                    let pied = if fixes { p - avant - mobile } else { 0 };
                    fixe + (ecart + mobile as i32).max(total as i32) + pied as i32
                }
            };
            let a = point(debut);
            [a, (point(debut + n - 1) + 1 - a).max(1)]
        };
        let Bandes { gauche, haut, .. } = self.bandes;
        let [x, l] = axe(
            zone.x,
            zone.largeur,
            gauche,
            v.largeur,
            v.x - cadre.x,
            cadre.largeur,
        );
        let [y, h] = axe(
            zone.y,
            zone.hauteur,
            haut,
            v.hauteur,
            v.y - cadre.y,
            cadre.hauteur,
        );
        [x, y, l, h]
    }

    /// De quel côté défiler pour combler le trou le plus proche de la dernière vue : le signe
    /// en largeur, puis en hauteur. `None` quand il ne manque rien.
    pub fn direction(&self) -> Option<(i32, i32)> {
        let v = self.derniere();
        let vers = |debut: i32, n: u32, trou: i32, m: u32| {
            if trou < debut {
                trou - debut
            } else {
                (trou + m as i32 - debut - n as i32).max(0)
            }
        };
        self.trous()
            .iter()
            .map(|t| {
                (
                    vers(v.x, v.largeur, t.x, t.largeur),
                    vers(v.y, v.hauteur, t.y, t.hauteur),
                )
            })
            .min_by_key(|(x, y)| x.abs() + y.abs())
            .map(|(x, y)| (x.signum(), y.signum()))
    }
}
