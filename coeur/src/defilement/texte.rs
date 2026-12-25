//! La lecture par zones d'une grande image, et la réunion de ce que chacune a lu.
//!
//! Le moteur du système ne voit qu'une zone à la fois. Au bord, il lit une moitié de lettre
//! pour une autre, ou l'ignore, et rend un mot qui a l'air entier : « camille.vandenbroeck@ex »
//! d'un côté, « enbroeck@exemple.be » de l'autre. Le masquage assisté part de ces mots : un
//! fragment laissé seul montre le reste du secret. Trois règles l'évitent :
//!
//! - les zones se recouvrent assez en largeur pour qu'une adresse, un jeton ou un IBAN tienne
//!   entier dans l'une d'elles ([`RECOUVREMENT_EN_LARGEUR`]) ;
//! - là où deux zones ont lu le même endroit, la lecture entière l'emporte sur celle que le
//!   bord a tranchée, jamais l'ordre des zones ;
//! - un mot plus long encore se recolle sur les lettres communes à ses deux fragments.
//!
//! Une même chaîne sur la ligne suivante reste indépendante : seule la place compte.
use crate::lecture::en_ordre_de_lecture;
use crate::{LigneLue, MotLu, RectPx};
use std::collections::BTreeMap;

/// Le côté d'une zone, en pixels : ce que chaque moteur lit sans réduire l'image.
const COTE_D_UNE_ZONE: u32 = 2048;
/// Une demi-zone : un mot plus étroit est toujours entier quelque part. 192 px ne tenaient
/// qu'une dizaine de lettres en 34 px, et le début d'une adresse restait hors du masque.
const RECOUVREMENT_EN_LARGEUR: u32 = 1024;
/// En hauteur, il suffit qu'une ligne de texte y tienne.
const RECOUVREMENT_EN_HAUTEUR: u32 = 192;

pub fn plages(l: u32, h: u32) -> Vec<RectPx> {
    plages_ancrees(l, h, [0, 0])
}

/// Les mêmes zones, comptées depuis `ancre` et non depuis le coin de l'image. Une image qui
/// grandit, même par le haut ou par la gauche, garde ses zones au même endroit du contenu
/// tant que l'ancre suit celui-ci : celles que l'ajout ne touche pas ont les mêmes pixels.
pub fn plages_ancrees(l: u32, h: u32, ancre: [i32; 2]) -> Vec<RectPx> {
    let axe = |n: u32, recouvrement: u32, ancre: i32| {
        let pas = COTE_D_UNE_ZONE - recouvrement;
        let decalage = ancre.rem_euclid(pas as i32) as u32;
        // Devant l'ancre, une première zone écourtée, qui recouvre la suivante autant que les
        // autres.
        let mut debut = 0;
        let mut fin = if decalage > 0 && decalage < n {
            decalage + recouvrement
        } else {
            COTE_D_UNE_ZONE
        };
        let mut v = vec![];
        while debut < n && v.len() < 4096 {
            v.push((debut, fin.min(n) - debut));
            if fin >= n {
                break;
            }
            debut = fin - recouvrement;
            fin = debut + COTE_D_UNE_ZONE;
        }
        v
    };
    let mut zones = vec![];
    for (y, hauteur) in axe(h, RECOUVREMENT_EN_HAUTEUR, ancre[1]) {
        for (x, largeur) in axe(l, RECOUVREMENT_EN_LARGEUR, ancre[0]) {
            if zones.len() >= 4096 {
                return vec![];
            }
            zones.push(RectPx {
                x,
                y,
                largeur,
                hauteur,
            })
        }
    }
    zones
}

#[derive(Default)]
pub struct Index {
    zones: BTreeMap<(u32, u32), (RectPx, Vec<LigneLue>)>,
}

impl Index {
    pub fn remplacer(&mut self, zone: RectPx, mut lignes: Vec<LigneLue>) {
        let decaler = |r: &mut [f32; 4]| {
            r[0] += zone.x as f32;
            r[1] += zone.y as f32;
        };
        for l in &mut lignes {
            decaler(&mut l.cadre);
            for m in &mut l.mots {
                decaler(&mut m.cadre)
            }
        }
        self.zones.insert((zone.y, zone.x), (zone, lignes));
    }

    /// Les lignes de l'image entière, dans l'ordre de lecture. Les zones d'une même bande se
    /// réunissent d'abord, de gauche à droite, puis les bandes de haut en bas : une ligne est
    /// donc entière en largeur quand se décide laquelle de ses deux lectures garder.
    pub fn lignes(&self) -> Vec<LigneLue> {
        let mut bandes: Vec<(RectPx, Vec<LigneLue>)> = vec![];
        for (zone, lignes) in self.zones.values() {
            match bandes.last_mut() {
                Some((bande, deja)) if bande.y == zone.y => {
                    let limite = Limite {
                        en_hauteur: false,
                        debut: zone.x as f32,
                        fin: (bande.x + bande.largeur) as f32,
                    };
                    *deja = limite.reunir(std::mem::take(deja), lignes.clone());
                    bande.largeur = bande.largeur.max(zone.x + zone.largeur - bande.x);
                }
                _ => bandes.push((*zone, lignes.clone())),
            }
        }
        let mut toutes = vec![];
        let mut bas = 0;
        for (bande, lignes) in bandes {
            let limite = Limite {
                en_hauteur: true,
                debut: bande.y as f32,
                fin: bas as f32,
            };
            toutes = limite.reunir(toutes, lignes);
            bas = bas.max(bande.y + bande.hauteur);
        }
        en_ordre_de_lecture(toutes.into_iter().map(|l| (l.cadre, l)))
            .into_iter()
            .flatten()
            .collect()
    }
}

/// Le recouvrement de deux lectures voisines : la seconde commence à `debut`, la première
/// s'arrête à `fin`.
struct Limite {
    en_hauteur: bool,
    debut: f32,
    fin: f32,
}

/// Un mot et la ligne d'où il vient. Une ligne sans mots en est un seul.
struct Piece {
    ligne: usize,
    mot: MotLu,
}

impl Piece {
    fn hauteur(&self) -> f32 {
        self.mot.cadre[3]
    }
}

fn union(cadres: impl IntoIterator<Item = [f32; 4]>) -> [f32; 4] {
    let [x0, y0, x1, y1] = cadres.into_iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |u, [x, y, l, h]| {
            [
                u[0].min(x),
                u[1].min(y),
                u[2].max(x + l.max(0.)),
                u[3].max(y + h.max(0.)),
            ]
        },
    );
    [x0, y0, x1 - x0, y1 - y0]
}

/// La longueur commune à deux étendues, sur l'axe `i` des cadres.
fn commun(a: [f32; 4], b: [f32; 4], i: usize) -> f32 {
    (a[i] + a[i + 2]).min(b[i] + b[i + 2]) - a[i].max(b[i])
}

/// Des ensembles d'indices qui se rejoignent de proche en proche.
struct Groupes(Vec<usize>);
impl Groupes {
    fn chef(&mut self, i: usize) -> usize {
        let mut i = i;
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn joindre(&mut self, a: usize, b: usize) {
        let (a, b) = (self.chef(a), self.chef(b));
        self.0[a.max(b)] = a.min(b);
    }
}

impl Limite {
    fn reunir(&self, avant: Vec<LigneLue>, apres: Vec<LigneLue>) -> Vec<LigneLue> {
        let premiere = avant.len();
        let mut lignes = avant;
        lignes.extend(apres);
        if self.fin <= self.debut || premiere == 0 || premiere == lignes.len() {
            return lignes;
        }
        let pieces: Vec<Piece> = lignes
            .iter()
            .enumerate()
            .flat_map(|(ligne, l)| {
                let mots = if l.mots.is_empty() {
                    vec![MotLu {
                        texte: l.texte.clone(),
                        confiance: None,
                        cadre: l.cadre,
                    }]
                } else {
                    l.mots.clone()
                };
                mots.into_iter().map(move |mot| Piece { ligne, mot })
            })
            .collect();
        let i = usize::from(self.en_hauteur);
        let au_raccord = |p: &Piece| {
            let c = p.mot.cadre;
            c[i] <= self.fin && c[i] + c[i + 2] >= self.debut
        };
        let (gauches, droites): (Vec<usize>, Vec<usize>) = (0..pieces.len())
            .filter(|&p| au_raccord(&pieces[p]))
            .partition(|&p| pieces[p].ligne < premiere);
        let mut mots = Groupes((0..pieces.len()).collect());
        let mut rangs = Groupes((0..lignes.len()).collect());
        for &a in &gauches {
            for &b in &droites {
                if self.meme_endroit(&pieces[a], &pieces[b]) {
                    mots.joindre(a, b);
                    rangs.joindre(pieces[a].ligne, pieces[b].ligne);
                }
            }
        }
        let mut lectures: BTreeMap<usize, [Vec<&Piece>; 2]> = BTreeMap::new();
        for (p, piece) in pieces.iter().enumerate() {
            let cote = usize::from(piece.ligne >= premiere);
            lectures.entry(mots.chef(p)).or_default()[cote].push(piece);
        }
        // Les mots retenus de chaque ligne réunie.
        let mut retenus: BTreeMap<usize, Vec<MotLu>> = BTreeMap::new();
        for [a, b] in lectures.into_values() {
            let ligne = rangs.chef(a.first().or(b.first()).map_or(0, |p| p.ligne));
            retenus
                .entry(ligne)
                .or_default()
                .extend(self.departager(a, b));
        }
        let mut membres: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for l in 0..lignes.len() {
            membres.entry(rangs.chef(l)).or_default().push(l);
        }
        let mut reunies = vec![];
        for (chef, membres) in membres {
            // Une ligne que la voisine n'a pas vue ressort telle que le moteur l'a rendue.
            if let [seule] = membres[..] {
                reunies.push(lignes[seule].clone());
                continue;
            }
            let retenus = retenus.remove(&chef).unwrap_or_default();
            let sans_mots = membres.iter().all(|&l| lignes[l].mots.is_empty());
            let rangees = en_ordre_de_lecture(membres.iter().map(|&l| (lignes[l].cadre, ())));
            // Une lecture qui a pris deux rangées pour une ne les fait pas s'entremêler.
            let rangees = if rangees.len() > 1 {
                en_ordre_de_lecture(retenus.into_iter().map(|m| (m.cadre, m)))
            } else {
                let mut mots = retenus;
                mots.sort_by(|a, b| a.cadre[0].total_cmp(&b.cadre[0]));
                vec![mots]
            };
            for mots in rangees {
                let textes: Vec<&str> = mots.iter().map(|m| m.texte.trim()).collect();
                reunies.push(LigneLue {
                    texte: textes.join(" "),
                    cadre: union(mots.iter().map(|m| m.cadre)),
                    mots: if sans_mots { vec![] } else { mots },
                });
            }
        }
        reunies
    }

    /// Le même endroit de l'image, lu deux fois : la moitié de la hauteur du plus petit en
    /// commun, un tiers de sa largeur. Un mot deux fois plus haut que l'autre n'est pas sur
    /// la même rangée, sauf quand le bord a tranché la rangée elle-même.
    fn meme_endroit(&self, a: &Piece, b: &Piece) -> bool {
        let (ca, cb) = (a.mot.cadre, b.mot.cadre);
        let (petit, grand) = (ca[3].min(cb[3]), ca[3].max(cb[3]));
        commun(ca, cb, 1) >= petit * 0.5
            && commun(ca, cb, 0) > ca[2].min(cb[2]) * 0.34
            && (self.en_hauteur || grand < petit * 2.5)
    }

    /// Le mot touche-t-il le bord de sa zone ? Sa dernière lettre est alors douteuse. Une
    /// lettre que le moteur a laissée tomber se voit autrement : l'autre lecture va plus loin.
    fn tranche(&self, p: &Piece, premiere: bool) -> bool {
        self.distance(p, premiere) < (p.hauteur() * 0.15).max(4.)
    }

    /// La distance d'un mot au bord qui a pu le trancher.
    fn distance(&self, p: &Piece, premiere: bool) -> f32 {
        let i = usize::from(self.en_hauteur);
        let c = p.mot.cadre;
        if premiere {
            self.fin - c[i] - c[i + 2]
        } else {
            c[i] - self.debut
        }
    }

    /// Choisit entre deux lectures du même endroit : celle qui couvre tout ce que les deux
    /// ont vu, et que le bord n'a pas tranchée. S'il n'y en a pas, les fragments se recollent.
    fn departager(&self, a: Vec<&Piece>, b: Vec<&Piece>) -> Vec<MotLu> {
        let copie = |v: &[&Piece]| v.iter().map(|p| p.mot.clone()).collect::<Vec<_>>();
        if a.is_empty() || b.is_empty() {
            return copie(if a.is_empty() { &b } else { &a });
        }
        let etendue = |v: &[&Piece]| union(v.iter().map(|p| p.mot.cadre));
        let (ea, eb) = (etendue(&a), etendue(&b));
        let tout = union([ea, eb]);
        // Moins qu'un « i » : une lettre de plus d'un côté n'est pas du jeu.
        let jeu = (tout[3] * 0.2).max(3.);
        let couvre = |e: [f32; 4]| e[0] <= tout[0] + jeu && e[0] + e[2] >= tout[0] + tout[2] - jeu;
        let entiere = |v: &[&Piece], premiere| !v.iter().any(|p| self.tranche(p, premiere));
        let recul = |v: &[&Piece], premiere| {
            v.iter()
                .map(|p| self.distance(p, premiere))
                .fold(f32::MAX, f32::min)
        };
        let (na, nb) = (entiere(&a, true), entiere(&b, false));
        // Tranchée en hauteur, une lecture ne vaut rien : ses lettres n'ont plus que leur haut
        // ou leur bas. Tranchée en largeur, elle garde des lettres justes.
        let bonne_a = na && (couvre(ea) || self.en_hauteur && !nb);
        let bonne_b = nb && (couvre(eb) || self.en_hauteur && !na);
        let choix = match (bonne_a, bonne_b) {
            (true, true) if recul(&a, true) >= recul(&b, false) => Some(&a),
            (_, true) => Some(&b),
            (true, false) => Some(&a),
            // Un fragment pris dans l'étendue de l'autre n'a rien à lui ajouter.
            (false, false) if couvre(ea) && eb[0] + eb[2] < ea[0] + ea[2] - jeu => Some(&a),
            (false, false) if couvre(eb) && ea[0] > eb[0] + jeu => Some(&b),
            (false, false) => None,
        };
        let mut mots = match choix {
            Some(v) => copie(v),
            None if eb[0] < ea[0] - jeu => vec![recoller(&b, &a)],
            None => vec![recoller(&a, &b)],
        };
        // Ce que l'autre lecture a vu de plus reste couvert : un cadre un peu large vaut mieux
        // qu'une lettre qui dépasse du masque.
        mots.sort_by(|a, b| a.cadre[0].total_cmp(&b.cadre[0]));
        if let Some(m) = mots.first_mut() {
            let fin = m.cadre[0] + m.cadre[2];
            m.cadre[0] = tout[0];
            m.cadre[2] = fin - tout[0];
        }
        if let Some(m) = mots.last_mut() {
            m.cadre[2] = m.cadre[2].max(tout[0] + tout[2] - m.cadre[0]);
        }
        mots
    }
}

/// Un seul mot des deux fragments d'un mot plus long que le recouvrement : `a` en porte le
/// début, `b` la fin. Les lettres du milieu viennent du fragment qui les a lues loin de son
/// bord.
fn recoller(a: &[&Piece], b: &[&Piece]) -> MotLu {
    let lettres = |v: &[&Piece]| -> Vec<char> {
        let mut v: Vec<_> = v.iter().map(|p| &p.mot).collect();
        v.sort_by(|a, b| a.cadre[0].total_cmp(&b.cadre[0]));
        v.iter().flat_map(|m| m.texte.trim().chars()).collect()
    };
    let (ta, tb) = (lettres(a), lettres(b));
    let (ca, cb) = (
        union(a.iter().map(|p| p.mot.cadre)),
        union(b.iter().map(|p| p.mot.cadre)),
    );
    let (na, nb) = jonction(&ta, &tb, ca, cb);
    MotLu {
        texte: ta[..na].iter().chain(&tb[nb..]).collect(),
        confiance: a.iter().chain(b).filter_map(|p| p.mot.confiance).min(),
        cadre: union([ca, cb]),
    }
}

/// Où passer de `a` à `b` : le nombre de lettres gardées de `a`, et de lettres sautées dans
/// `b`. Les deux textes se superposent là où leurs lettres s'accordent le mieux, près de la
/// longueur que les cadres annoncent ; les deux lettres du bord peuvent être fausses.
fn jonction(a: &[char], b: &[char], ca: [f32; 4], cb: [f32; 4]) -> (usize, usize) {
    let commun = commun(ca, cb, 0).max(0.);
    let chasse = (ca[2] + cb[2]) / (a.len() + b.len()).max(1) as f32;
    let attendu = commun / chasse.max(0.1);
    let mut meilleur: Option<(f32, usize, usize)> = None;
    for fin in 0..=2 {
        for debut in 0..=2 {
            let max = a
                .len()
                .saturating_sub(fin)
                .min(b.len().saturating_sub(debut));
            for n in 3..=max {
                let ecart = ((n + fin + debut) as f32 - attendu).abs();
                if ecart > (attendu * 0.35).max(3.) {
                    continue;
                }
                let depart = a.len() - fin - n;
                let justes = (0..n).filter(|&k| a[depart + k] == b[debut + k]).count();
                if justes * 5 < n * 4 {
                    continue;
                }
                let note = justes as f32 - 3. * (n - justes) as f32 - ecart * 0.25;
                if meilleur.is_none_or(|(m, ..)| note > m) {
                    meilleur = Some((note, depart + n / 2, debut + n / 2));
                }
            }
        }
    }
    if let Some((_, na, nb)) = meilleur {
        return (na, nb);
    }
    // Rien ne s'accorde : la place des lettres décide, au milieu du recouvrement.
    let milieu = cb[0] + commun / 2.;
    let part = |n: usize, c: [f32; 4]| {
        let p = (milieu - c[0]) / c[2].max(0.1) * n as f32;
        (p.round().max(0.) as usize).min(n)
    };
    (part(a.len(), ca), part(b.len(), cb))
}

#[cfg(test)]
mod tests;
