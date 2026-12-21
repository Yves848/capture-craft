//! Les fenêtres OCR se recouvrent. On conserve une occurrence par position
//! et par texte. Une même chaîne sur la ligne suivante reste indépendante.
use crate::{LigneLue, RectPx};
use std::collections::BTreeMap;
pub fn plages(l: u32, h: u32) -> Vec<RectPx> {
    let axe = |n: u32| {
        let mut debut = 0;
        let mut v = vec![];
        while debut < n && v.len() < 4096 {
            let taille = (n - debut).min(2048);
            v.push((debut, taille));
            if debut + taille == n {
                break;
            }
            debut += taille - 192;
        }
        v
    };
    let mut zones = vec![];
    for (y, hauteur) in axe(h) {
        for (x, largeur) in axe(l) {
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
    zones: BTreeMap<(u32, u32), Vec<LigneLue>>,
}
fn commun(a: [f32; 4], b: [f32; 4]) -> bool {
    (0..2).all(|i| {
        (a[i] + a[i + 2]).min(b[i] + b[i + 2]) - a[i].max(b[i]) >= a[i + 2].min(b[i + 2]) * 0.65
    })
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
        self.zones.insert((zone.y, zone.x), lignes);
    }
    pub fn lignes(&self) -> Vec<LigneLue> {
        let mut toutes: Vec<_> = self.zones.values().flatten().cloned().collect();
        toutes.sort_by(|a, b| {
            a.cadre[1]
                .total_cmp(&b.cadre[1])
                .then(a.cadre[0].total_cmp(&b.cadre[0]))
        });
        let mut uniques: Vec<LigneLue> = vec![];
        for l in toutes {
            let voisine = uniques
                .iter_mut()
                .rev()
                .take_while(|a| l.cadre[1] - a.cadre[1] < 256.)
                .find(|a| {
                    commun(a.cadre, l.cadre)
                        && (a.texte.contains(l.texte.trim()) || l.texte.contains(a.texte.trim()))
                });
            if let Some(a) = voisine {
                if l.texte.len() > a.texte.len() {
                    *a = l
                }
            } else {
                uniques.push(l)
            }
        }
        uniques
    }
}
