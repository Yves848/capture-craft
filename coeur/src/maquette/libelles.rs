//! Les libellés que la lecture d'une capture propose, sans l'icône qui les accompagne.
//!
//! Un moteur de texte lit une icône comme un signe, « @ », « Q » ou « > ». Remplacer le libellé
//! l'effacerait et l'écrirait en toutes lettres.
use super::dessin::{Pixel, distance};
use super::estimation::ECART;
use super::*;
use crate::{LigneLue, MotLu, illustration};

/// Le mot du bout d'une ligne est-il une icône ? Un signe ou une lettre seule, plus loin de son
/// voisin qu'une espace, ou plus haut que le texte.
fn icone(mot: &MotLu, voisin: &MotLu, texte: f32) -> bool {
    let lettres = mot.texte.chars().filter(|c| c.is_alphanumeric()).count();
    if mot.texte.chars().count() > if lettres == 0 { 3 } else { 1 } {
        return false;
    }
    let ([x, _, l, h], [u, _, v, _]) = (mot.cadre, voisin.cadre);
    let ecart = (u - (x + l)).max(x - (u + v));
    // Une espace prend le quart ou le tiers d'un cadratin.
    ecart >= 0.45 * h.max(texte) || h >= if lettres == 0 { 1.25 } else { 1.8 } * texte
}

/// Les mots d'une ligne, sans l'icône d'un bout ou de l'autre.
fn sans_icones(mots: &[MotLu]) -> &[MotLu] {
    let mut reste = mots;
    let ecrit = |m: &[MotLu]| {
        m.iter()
            .any(|m| m.texte.chars().any(char::is_alphanumeric))
            .then(|| {
                let mut h: Vec<_> = m.iter().map(|m| m.cadre[3]).collect();
                h.sort_by(f32::total_cmp);
                h[h.len() / 2]
            })
    };
    if let [premier, suite @ ..] = reste
        && let Some(texte) = ecrit(suite)
        && icone(premier, &suite[0], texte)
    {
        reste = suite
    }
    if let [suite @ .., dernier] = reste
        && let Some(texte) = ecrit(suite)
        && icone(dernier, &suite[suite.len() - 1], texte)
    {
        reste = suite
    }
    reste
}

/// Ce que couvre un texte dont le moteur n'a rien lu, quand une icône l'accompagne : un groupe
/// d'encre à peu près carré, presque aussi haut que lui, et plus loin qu'un mot du suivant.
fn hors_icones(groupes: &[RectPx]) -> Option<RectPx> {
    let icone = |g: RectPx, texte: RectPx, ecart: u32| {
        g.hauteur >= texte.hauteur * 4 / 5
            && (3 * g.hauteur..=6 * g.hauteur).contains(&(4 * g.largeur))
            && 5 * ecart >= 3 * texte.hauteur
            && 20 * ecart >= 9 * g.hauteur
    };
    let ecart = |a: RectPx, b: RectPx| b.x - (a.x + a.largeur);
    let mut reste = groupes;
    if let [g, suite @ ..] = reste
        && let Some(t) = suite.iter().max_by_key(|t| t.largeur)
        && t.largeur > g.largeur
        && icone(*g, *t, ecart(*g, suite[0]))
    {
        reste = suite
    }
    if let [suite @ .., g] = reste
        && let Some(t) = suite.iter().max_by_key(|t| t.largeur)
        && t.largeur > g.largeur
        && icone(*g, *t, ecart(suite[suite.len() - 1], *g))
    {
        reste = suite
    }
    if reste.len() < groupes.len() {
        ensemble(reste)
    } else {
        None
    }
}

/// Ce que couvrent des groupes d'encre rangés de gauche à droite.
fn ensemble(groupes: &[RectPx]) -> Option<RectPx> {
    let (premier, dernier) = (groupes.first()?, groupes.last()?);
    let haut = groupes.iter().map(|g| g.y).min()?;
    let bas = groupes.iter().map(|g| g.y + g.hauteur).max()?;
    Some(RectPx {
        x: premier.x,
        y: haut,
        largeur: dernier.x + dernier.largeur - premier.x,
        hauteur: bas - haut,
    })
}

impl Scene {
    /// Les textes à proposer, chacun à sa place : ni protégés, ni sensibles. La protection se
    /// juge sur la ligne entière, icône comprise.
    pub fn libelles(&self, lignes: &[LigneLue]) -> Vec<(RectPx, String)> {
        let zone = |[x, y, l, h]: [f32; 4]| RectPx {
            x: self.zone().x.saturating_add(x.max(0.) as u32),
            y: self.zone().y.saturating_add(y.max(0.) as u32),
            largeur: l.ceil() as u32,
            hauteur: h.ceil() as u32,
        };
        lignes
            .iter()
            .filter(|l| self.libre(zone(l.cadre)) && !Operation::texte_sensible(&l.texte))
            .map(|l| {
                let mots = sans_icones(&l.mots);
                if mots.len() == l.mots.len() {
                    return (zone(l.cadre), l.texte.clone());
                }
                let mut b = [f32::MAX, f32::MAX, 0., 0.];
                for [x, y, l, h] in mots.iter().map(|m| m.cadre) {
                    b = [b[0].min(x), b[1].min(y), b[2].max(x + l), b[3].max(y + h)]
                }
                let texte: Vec<_> = mots.iter().map(|m| m.texte.as_str()).collect();
                (
                    zone([b[0], b[1], b[2] - b[0], b[3] - b[1]]),
                    texte.join(" "),
                )
            })
            .filter(|(z, _)| self.libre(*z))
            .collect()
    }

    /// La sélection `z`, sans l'icône posée à côté de son texte, `lu` si le moteur l'a trouvé :
    /// elle s'arrête à mi-chemin. Le texte peut prendre toute la place qui reste, sauf les coins
    /// arrondis, que le fond uni remplirait.
    pub fn sans_icone(&self, z: RectPx, lu: Option<RectPx>) -> RectPx {
        if !self.libre(z) || lu.is_some_and(|t| !contient(z, t)) {
            return z;
        }
        let Some(fond) = self.fond_dominant(z) else {
            return z;
        };
        let groupes = self.groupes(z, fond);
        let Some(texte) = lu.or_else(|| hors_icones(&groupes)) else {
            return ensemble(&groupes).map_or(z, |texte| self.sans_coins(z, z, texte, fond));
        };
        // Le bord du bouton n'est pas une icône.
        let bord = illustration::pas(self.protegee());
        let (mut debut, mut fin) = (z.x, z.x + z.largeur);
        let gauche = self.marge(texte, fond, true);
        if gauche > 0 && texte.x - gauche > z.x + bord {
            debut = texte.x - gauche / 2
        }
        let droite = self.marge(texte, fond, false);
        let bout = texte.x + texte.largeur;
        if droite > 0 && bout + droite + bord < fin {
            fin = bout + droite / 2
        }
        let reste = RectPx {
            x: debut,
            largeur: fin - debut,
            ..z
        };
        self.sans_coins(z, reste, texte, fond)
    }

    /// Ce qu'on garde du `bouton`, `z`, sans son bord ni ses coins arrondis : resserré là où il
    /// en touche encore un bout, jusqu'à n'avoir que du `fond` sur son pourtour. Tel quel si le
    /// `texte` ne le permet pas.
    fn sans_coins(&self, bouton: RectPx, z: RectPx, texte: RectPx, fond: Pixel) -> RectPx {
        let uni = |x: u32, y: u32| self.lire(x, y).is_some_and(|p| distance(p, fond) <= ECART);
        let bout = |r: RectPx| (r.x + r.largeur, r.y + r.hauteur);
        let gauche = u32::from(z.x == bouton.x);
        let droite = u32::from(bout(z).0 == bout(bouton).0);
        let place = [
            (gauche, texte.x.saturating_sub(z.x)),
            (droite, bout(z).0.saturating_sub(bout(texte).0)),
        ];
        let place = place.iter().filter(|p| p.0 > 0).map(|p| p.1).min();
        let place = place.unwrap_or(1);
        let bord = texte.y.saturating_sub(z.y);
        let bord = bord.min(bout(z).1.saturating_sub(bout(texte).1));
        let bord = bord.min(illustration::pas(self.protegee()) + 1);
        (0..bord)
            .flat_map(|haut| (0..place).map(move |cote| (haut, cote)))
            .map(|(haut, cote)| RectPx {
                x: z.x + cote * gauche,
                y: z.y + haut,
                largeur: z.largeur - cote * (gauche + droite),
                hauteur: z.hauteur - 2 * haut,
            })
            .find(|z| {
                let (droite, bas) = (bout(*z).0 - 1, bout(*z).1 - 1);
                (z.x..=droite).all(|x| uni(x, z.y) && uni(x, bas))
                    && (z.y..=bas).all(|y| uni(z.x, y) && uni(droite, y))
            })
            .unwrap_or(z)
    }
}
