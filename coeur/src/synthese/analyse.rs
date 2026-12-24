use super::*;
use crate::extraction::{Page, cadre, grave, joindre};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nature {
    Marge,
    Vide,
    Repetition,
    Alerte,
    Entete,
    Total,
    Reference,
}
#[derive(Clone, Copy, Debug)]
pub struct Suggestion {
    pub nature: Nature,
    pub bande: Bande,
}

const EMPREINTE: u64 = 0xcbf29ce484222325;
fn melanger(h: u64, c: u32) -> u64 {
    (h ^ u64::from(c)).wrapping_mul(0x100000001b3)
}
/// L'empreinte de chaque ligne ou colonne, et si elle est d'une seule couleur.
/// Tous les pixels comptent : un chiffre qui diffère tombe entre deux points
/// d'un échantillon. L'image se lit dans l'ordre de la mémoire pour les deux
/// axes, une seule fois.
fn profils(i: &ImageRvba, axe: Axe) -> Vec<(u64, bool)> {
    fn pixels(r: &[u8]) -> impl Iterator<Item = u32> {
        r.as_chunks::<4>().0.iter().map(|&p| u32::from_le_bytes(p))
    }
    let n = i.largeur() as usize * 4;
    let mut rangees = i.octets().chunks_exact(n).peekable();
    if axe == Axe::Lignes {
        return rangees
            .map(|r| (pixels(r).fold(EMPREINTE, melanger), r[4..] == r[..n - 4]))
            .collect();
    }
    let premiere: Vec<_> = rangees.peek().map_or(vec![], |r| pixels(r).collect());
    let mut v = vec![(EMPREINTE, true); premiere.len()];
    for r in rangees {
        for ((p, c), haut) in v.iter_mut().zip(pixels(r)).zip(&premiere) {
            *p = (melanger(p.0, c), p.1 & (c == *haut));
        }
    }
    v
}
#[derive(Default)]
pub struct Analyse {
    pub propositions: Vec<Suggestion>,
    separations: Vec<Bande>,
}
impl Analyse {
    pub fn lire(s: &Source, page: Option<&Page>) -> Self {
        let mut r = Self::default();
        for axe in AXES {
            let n = axe.taille(s.zone());
            let profils = profils(&s.image, axe);
            let mut k = 0;
            while k < n {
                let debut = k;
                let v = profils[k as usize];
                while k < n && profils[k as usize] == v {
                    k += 1
                }
                if v.1 || k - debut >= 3 {
                    r.separations.push(Bande { axe, debut, fin: k })
                }
                if k - debut >= 24 && k - debut < n {
                    let nature = if !v.1 {
                        Nature::Repetition
                    } else if debut == 0 || k == n {
                        Nature::Marge
                    } else {
                        Nature::Vide
                    };
                    r.propositions.push(Suggestion {
                        nature,
                        bande: Bande {
                            axe,
                            debut: debut + if debut == 0 { 0 } else { 6 },
                            fin: k - if k == n { 0 } else { 6 },
                        },
                    });
                }
            }
            // Blocs identiques consécutifs (p. ex. lignes d'une grille).
            let mut positions = std::collections::BTreeMap::new();
            let mut fin = 0;
            for (j, &(h, uni)) in profils.iter().enumerate() {
                if uni || j < fin {
                    continue;
                }
                let Some(i) = positions.insert(h, j) else {
                    continue;
                };
                let pas = j - i;
                if i < fin
                    || !(8..=2048).contains(&pas)
                    || j + pas > profils.len()
                    || profils[i..j] != profils[j..j + pas]
                {
                    continue;
                }
                fin = j + pas;
                while fin + pas <= profils.len() && profils[i..j] == profils[fin..fin + pas] {
                    fin += pas
                }
                r.propositions.push(Suggestion {
                    nature: Nature::Repetition,
                    bande: Bande {
                        axe,
                        debut: j as u32,
                        fin: fin as u32,
                    },
                });
            }
            if let Some(page) = page {
                let occupe = fusionner(
                    page.mots
                        .iter()
                        .flatten()
                        .map(|m| axe.bande(m.zone))
                        .collect(),
                );
                if !occupe.is_empty() {
                    r.separations.retain(|b| b.axe != axe);
                    r.separations.extend(inverse(axe, n, &occupe));
                }
            }
        }
        r.propositions.truncate(256);
        r
    }
    pub fn ajuster(&self, axe: Axe, px: u32, tolerance: u32) -> u32 {
        self.separations
            .iter()
            .filter(|b| b.axe == axe)
            .map(|b| px.clamp(b.debut, b.fin))
            .min_by_key(|x| x.abs_diff(px))
            .filter(|x| x.abs_diff(px) <= tolerance)
            .unwrap_or(px)
    }
}
/// Une ligne à garder : un niveau d'alerte du journal, les mots qui disent un
/// échec, au pluriel ou sans accent, et les classes comme NullPointerException.
fn alerte(texte: &str) -> bool {
    texte
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|mot| {
            let mot = mot.trim_end_matches('s').replace('é', "e");
            grave(&mot)
                || mot.ends_with("error")
                || mot.ends_with("exception")
                || matches!(
                    mot.as_str(),
                    "erreur"
                        | "avertissement"
                        | "echec"
                        | "echoue"
                        | "echouee"
                        | "failed"
                        | "panic"
                        | "panicked"
                )
        })
}
pub fn journal(p: &Page, contexte: usize) -> Vec<Suggestion> {
    let lignes: Vec<_> = p
        .mots
        .iter()
        .filter_map(|m| cadre(m).map(|z| (z, joindre(m))))
        .collect();
    let mut passages = vec![];
    for (i, (_, texte)) in lignes.iter().enumerate() {
        if alerte(texte) {
            let a = i.saturating_sub(contexte);
            let b = i.saturating_add(contexte).min(lignes.len() - 1);
            // Séparer deux lignes par le milieu du blanc qui les sépare.
            let bord = |j: usize| {
                if j == 0 {
                    0
                } else if j == lignes.len() {
                    p.zone.hauteur
                } else {
                    let z = lignes[j - 1].0;
                    (z.y + z.hauteur + lignes[j].0.y) / 2
                }
            };
            passages.push(Bande {
                axe: Axe::Lignes,
                debut: bord(a),
                fin: bord(b + 1),
            });
        }
    }
    fusionner(passages)
        .into_iter()
        .map(|bande| Suggestion {
            nature: Nature::Alerte,
            bande,
        })
        .collect()
}
pub fn tableau(p: &Page) -> Vec<Suggestion> {
    let mut v = vec![];
    let mut reference = vec![];
    for (i, m) in p.mots.iter().enumerate() {
        let Some(z) = cadre(m) else { continue };
        if let Some(mot) = m.first() {
            reference.push(mot.zone.x + mot.zone.largeur)
        }
        let nature = if i == 0 {
            Nature::Entete
        } else if joindre(m)
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .any(|s| {
                matches!(
                    s,
                    "total" | "totaux" | "totals" | "subtotal" | "somme" | "sum"
                )
            })
        {
            Nature::Total
        } else {
            continue;
        };
        v.push(Suggestion {
            nature,
            bande: Bande {
                axe: Axe::Lignes,
                debut: z.y.saturating_sub(3),
                fin: (z.y + z.hauteur + 3).min(p.zone.hauteur),
            },
        });
    }
    reference.sort_unstable();
    if let Some(x) = reference.get(reference.len() / 2) {
        v.push(Suggestion {
            nature: Nature::Reference,
            bande: Bande {
                axe: Axe::Colonnes,
                debut: 0,
                fin: (x + 4).min(p.zone.largeur),
            },
        })
    }
    v
}
/// L'empreinte d'une ligne pour un modèle, sur 256 points au plus. Elle est
/// écrite dans les modèles enregistrés : la changer les rendrait introuvables.
pub(super) fn signature(i: &ImageRvba, axe: Axe, k: u32) -> u64 {
    let n = if axe == Axe::Lignes {
        i.largeur()
    } else {
        i.hauteur()
    };
    (0..n)
        .step_by(n.div_ceil(256) as usize)
        .map(|j| {
            u32::from_le_bytes(if axe == Axe::Lignes {
                i.pixel(j, k)
            } else {
                i.pixel(k, j)
            })
        })
        .fold(EMPREINTE, melanger)
}
