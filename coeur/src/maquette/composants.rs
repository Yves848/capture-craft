//! Ce que l'observation montre déjà là où une retouche se pose : ses composants, au pixel, ceux
//! qu'elle recouvre en arrivant, et la place qui reste à côté.
//!
//! Tout se lit dans la vue protégée, sans moteur de lecture : une collision se signale aussi à
//! qui n'a pas lancé le repérage.
use super::dessin::{Pixel, distance};
use super::*;
use crate::illustration;
use std::collections::BTreeMap;

/// L'écart de couleur, de 0 à 765, qui sépare un composant de la page. Un dégradé y change
/// moins d'un pixel au suivant, un trait pâle davantage.
const TRAIT: u32 = 15;
/// Un voisin entré dans le pourtour n'a pas la couleur de la page.
const ETRANGER: u32 = 90;
/// L'écart entre deux pixels voisins qui fait un détail, et combien font un contenu.
const CONTRASTE: u32 = 60;
const DETAILS: usize = 6;
/// L'espace laissé entre un composant et sa copie.
const ESPACE: u32 = 8;

/// Un composant de l'observation.
pub(super) struct Composant {
    pub(super) cadre: RectPx,
    /// Son bord se lit tout autour. Sinon, son cadre peut n'être que le bout d'un dégradé.
    net: bool,
}
fn commune(a: RectPx, b: RectPx) -> Option<RectPx> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let droite = (a.x + a.largeur).min(b.x + b.largeur);
    let bas = (a.y + a.hauteur).min(b.y + b.hauteur);
    (droite > x && bas > y).then(|| RectPx {
        x,
        y,
        largeur: droite - x,
        hauteur: bas - y,
    })
}
/// Le même cadre, repoussé de `n` pixels de chaque côté.
fn elargir(z: RectPx, n: u32) -> RectPx {
    let (x, y) = (z.x.saturating_sub(n), z.y.saturating_sub(n));
    RectPx {
        x,
        y,
        largeur: (z.x + z.largeur).saturating_add(n) - x,
        hauteur: (z.y + z.hauteur).saturating_add(n) - y,
    }
}
fn resserrer(z: RectPx, n: u32) -> Option<RectPx> {
    Some(RectPx {
        x: z.x + n,
        y: z.y + n,
        largeur: z.largeur.checked_sub(2 * n).filter(|l| *l > 0)?,
        hauteur: z.hauteur.checked_sub(2 * n).filter(|h| *h > 0)?,
    })
}
/// `a` est-il dans `b` pour moitié au moins ?
fn moitie(a: RectPx, b: RectPx) -> bool {
    let aire = |z: RectPx| u64::from(z.largeur) * u64::from(z.hauteur);
    commune(a, b).is_some_and(|c| aire(c) * 2 >= aire(a))
}
/// Une retouche qui pose quelque chose ailleurs qu'à son départ.
fn se_pose(o: &Operation) -> bool {
    o.active
        && o.destination != o.source
        && matches!(
            o.action,
            Action::Deplacer | Action::Dupliquer | Action::Libelle
        )
}

/// Ce que la proposition efface ou emporte : ce n'est plus là.
fn partis(e: &EtatPrive) -> Vec<RectPx> {
    e.operations
        .iter()
        .filter(|a| a.active && !matches!(a.action, Action::Dupliquer | Action::Aspect))
        .map(|a| a.source)
        .collect()
}

impl Scene {
    /// Les composants de l'observation, chacun dans son cadre exact quand il se lit.
    pub(super) fn composants(&self) -> &[Composant] {
        self.composants.get_or_init(|| {
            let (d, image) = (self.document(), self.protegee());
            illustration::propositions(d, image, &[], &Default::default())
                .into_iter()
                .filter(|o| self.libre(o.cadre))
                .map(|o| {
                    let exact = self.cadre_exact(o.cadre);
                    Composant {
                        cadre: exact.unwrap_or(o.cadre),
                        net: exact.is_some(),
                    }
                })
                .collect()
        })
    }

    /// Le cadre exact du composant que `z` entoure à peu près. La détection compte en cases :
    /// son cadre emporte un peu de page, ou manque un bord fin tombé entre deux relevés. Rend
    /// `z` si le bord ne se lit pas : un composant collé à un autre, un fond chargé, un masque.
    pub fn caler(&self, z: RectPx) -> RectPx {
        self.cadre_exact(z).unwrap_or(z)
    }
    fn cadre_exact(&self, z: RectPx) -> Option<RectPx> {
        // Dans un coin arrondi, il peut manquer une case de plus.
        let pas = illustration::pas(self.protegee());
        [pas, 2 * pas]
            .into_iter()
            .find_map(|jeu| self.contour(z, jeu))
            .filter(|r| self.libre(*r))
    }

    /// Le cadre de ce qui se détache de la page dans `z`, à `jeu` pixels près de chaque côté.
    fn contour(&self, z: RectPx, jeu: u32) -> Option<RectPx> {
        let r = commune(elargir(z, jeu), self.zone())?;
        let (l, h) = (r.largeur as usize, r.hauteur as usize);
        let lu: Vec<Option<Pixel>> = (0..l * h)
            .map(|i| self.lire(r.x + (i % l) as u32, r.y + (i / l) as u32))
            .collect();
        // Un côté sur le bord de l'image n'a rien au-delà de lui : il ne dit pas la page.
        let page = self.zone();
        let ouverts = [
            r.x > page.x,
            r.x + r.largeur < page.x + page.largeur,
            r.y > page.y,
            r.y + r.hauteur < page.y + page.hauteur,
        ];
        let cotes = |x: usize, y: usize| [y * l, y * l + l - 1, x, (h - 1) * l + x];
        let mut comptes = BTreeMap::<[u8; 3], (u32, Pixel)>::new();
        let bouts = (0..l)
            .flat_map(|x| [(ouverts[2], x), (ouverts[3], (h - 1) * l + x)])
            .chain((0..h).flat_map(|y| [(ouverts[0], y * l), (ouverts[1], y * l + l - 1)]));
        for p in bouts.filter(|b| b.0).filter_map(|(_, i)| lu[i]) {
            comptes
                .entry([p[0] >> 4, p[1] >> 4, p[2] >> 4])
                .or_insert((0, p))
                .0 += 1;
        }
        let papier = comptes.into_values().max_by_key(|c| c.0)?.1;
        // Un pixel est de la page s'il ressemble à deux côtés du pourtour, en face de lui : un
        // dégradé ne change que dans un sens.
        let encre: Vec<bool> = (0..l * h)
            .map(|i| {
                let Some(p) = lu[i] else { return false };
                let (mut dits, mut pareils) = (0, 0);
                for (cote, ouvert) in cotes(i % l, i / l).into_iter().zip(ouverts) {
                    let Some(q) = lu[cote].filter(|_| ouvert) else {
                        continue;
                    };
                    if distance(q, papier) <= ETRANGER {
                        dits += 1;
                        pareils += u32::from(distance(p, q) <= TRAIT)
                    }
                }
                pareils < 2.min(dits.max(1))
            })
            .collect();
        let mut reste = encre;
        let mut cadre: Option<[u32; 4]> = None;
        for depart in 0..l * h {
            if !reste[depart] {
                continue;
            }
            let (mut pile, mut b, mut sort) = (vec![depart], [l, h, 0, 0], false);
            reste[depart] = false;
            while let Some(i) = pile.pop() {
                let (x, y) = (i % l, i / l);
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                sort |= [x == 0, x + 1 == l, y == 0, y + 1 == h]
                    .into_iter()
                    .zip(ouverts)
                    .any(|(touche, ouvert)| touche && ouvert);
                for v in y.saturating_sub(1)..(y + 2).min(h) {
                    for u in x.saturating_sub(1)..(x + 2).min(l) {
                        if std::mem::take(&mut reste[v * l + u]) {
                            pile.push(v * l + u)
                        }
                    }
                }
            }
            let b = [
                r.x + b[0] as u32,
                r.y + b[1] as u32,
                r.x + b[2] as u32,
                r.y + b[3] as u32,
            ];
            // Un voisin dépasse du pourtour ; une poussière tombe à côté du composant.
            let ici = RectPx {
                x: b[0],
                y: b[1],
                largeur: b[2] - b[0],
                hauteur: b[3] - b[1],
            };
            if sort || !touche(ici, z) {
                continue;
            }
            cadre = Some(cadre.map_or(b, |c| {
                [
                    c[0].min(b[0]),
                    c[1].min(b[1]),
                    c[2].max(b[2]),
                    c[3].max(b[3]),
                ]
            }));
        }
        let c = cadre?;
        let proche = |a: u32, b: u32| a.abs_diff(b) <= jeu;
        (proche(c[0], z.x)
            && proche(c[1], z.y)
            && proche(c[2], z.x + z.largeur)
            && proche(c[3], z.y + z.hauteur))
        .then(|| RectPx {
            x: c[0],
            y: c[1],
            largeur: c[2] - c[0],
            hauteur: c[3] - c[1],
        })
    }
    /// Le composant resté en place que la retouche `i` recouvre en se posant.
    ///
    /// Un composant qui la contient n'en est un que là où il porte quelque chose : on pose un
    /// bouton dans une carte, une icône dans un bouton. Celui d'où elle vient peut aussi
    /// déborder avec elle, quand son texte s'allonge.
    pub fn recouvre(&self, e: &EtatPrive, i: usize) -> Option<RectPx> {
        let o = e.operations.get(i).filter(|o| se_pose(o))?;
        let partis = partis(e);
        let recouvert = |r: &&Composant| {
            let c = r.cadre;
            let Some(vue) = commune(o.destination, c) else {
                return false;
            };
            if partis.iter().any(|p| moitie(c, *p)) {
                return false;
            }
            let chez_elle = contient(elargir(c, 2), o.source);
            if !chez_elle && !contient(c, elargir(o.destination, 1)) {
                return vue.largeur > 1 && vue.hauteur > 1 && (r.net || self.porte(vue, &partis));
            }
            // Son bord et ses coins arrondis ne sont pas ce qu'il porte.
            resserrer(c, 2 + c.largeur.min(c.hauteur) / 6)
                .and_then(|dedans| commune(vue, dedans))
                .is_some_and(|vue| self.porte(vue, &partis))
        };
        self.composants().iter().find(recouvert).map(|r| r.cadre)
    }

    /// Le pixel observé, s'il est dans `z` et encore là.
    fn reste(&self, z: RectPx, partis: &[RectPx], x: u32, y: u32) -> Option<Pixel> {
        let ici = RectPx {
            x,
            y,
            largeur: 1,
            hauteur: 1,
        };
        (touche(ici, z) && !partis.iter().any(|p| touche(ici, *p)))
            .then(|| self.lire(x, y))
            .flatten()
    }

    /// Y a-t-il du contenu dans `z`, hors de ce qui est parti ? Il se reconnaît à ses coins, là
    /// où la couleur change dans les deux sens : ni un aplat, ni un dégradé, ni un séparateur
    /// qui traverse n'en ont.
    fn porte(&self, z: RectPx, partis: &[RectPx]) -> bool {
        let partis: Vec<RectPx> = partis.iter().map(|p| elargir(*p, 2)).collect();
        let lire = |x, y| self.reste(z, &partis, x, y);
        let details = (z.y..z.y + z.hauteur)
            .flat_map(|y| (z.x..z.x + z.largeur).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let change = |p, u, v| lire(u, v).is_some_and(|q| distance(p, q) > CONTRASTE);
                lire(x, y).is_some_and(|p| change(p, x + 1, y) && change(p, x, y + 1))
            });
        details.take(DETAILS).count() == DETAILS
    }

    /// Ce que la place de la retouche `i` a contre elle : une zone protégée, une autre
    /// retouche, ou un élément resté en place.
    pub fn gene(&self, e: &EtatPrive, i: usize) -> Option<Refus> {
        let o = e.operations.get(i).filter(|o| o.active)?;
        if !self.permet(o) {
            return Some(Refus::Protection);
        }
        if o.superposer {
            return None;
        }
        let autres = e.operations.iter().enumerate();
        let mut autres = autres.filter(|(j, a)| *j != i && a.active);
        if autres.any(|(_, a)| a.zones().any(|z| o.zones().any(|y| touche(y, z)))) {
            return Some(Refus::Collision);
        }
        self.recouvre(e, i).map(|_| Refus::Recouvrement)
    }

    /// Rien que la page dans `z` : ni trait, ni bord de carte. Un dégradé en reste une.
    fn vide(&self, z: RectPx, partis: &[RectPx]) -> bool {
        let lire = |x, y| self.reste(z, partis, x, y);
        (z.y..z.y + z.hauteur).all(|y| {
            (z.x..z.x + z.largeur).all(|x| {
                let change = |p, u, v| lire(u, v).is_some_and(|q| distance(p, q) > TRAIT);
                !lire(x, y).is_some_and(|p| change(p, x + 1, y) || change(p, x, y + 1))
            })
        })
    }

    /// La première place libre pour `copie`, près de l'endroit où elle est : à droite, puis
    /// dessous, puis plus loin.
    pub fn place_libre(&self, e: &EtatPrive, copie: &Operation) -> Option<RectPx> {
        let d = copie.destination;
        let partis = partis(e);
        let mut e = e.clone();
        let i = e.operations.len();
        e.operations.push(Operation {
            superposer: false,
            ..copie.clone()
        });
        (1..=3u32)
            .flat_map(|n| [[n, 0], [0, n]])
            .map(|[a, b]| RectPx {
                x: d.x.saturating_add(a * (d.largeur + ESPACE)),
                y: d.y.saturating_add(b * (d.hauteur + ESPACE)),
                ..d
            })
            .find(|place| {
                e.operations[i].destination = *place;
                self.gene(&e, i).is_none() && self.vide(*place, &partis)
            })
    }
}
