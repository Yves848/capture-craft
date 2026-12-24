//! La carte des prises : ce qui est acquis, ce qui manque dans l'enveloppe des vues, et de
//! quel côté aller le chercher. Au-delà de l'enveloppe, rien n'est annoncé : personne ne sait
//! où finit une page qui défile.
use super::*;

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

    /// Les rectangles de l'enveloppe qu'aucune vue ne couvre, de haut en bas.
    pub fn trous(&self) -> Vec<Vue> {
        if self.complete() {
            return vec![];
        }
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
        let mut trous: Vec<Vue> = vec![];
        for y in ys.windows(2) {
            let mut rangee: Vec<Vue> = vec![];
            for x in xs.windows(2) {
                if vues.iter().any(|v| {
                    v.x <= x[0]
                        && v.y <= y[0]
                        && v.x + v.largeur as i32 >= x[1]
                        && v.y + v.hauteur as i32 >= y[1]
                }) {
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
