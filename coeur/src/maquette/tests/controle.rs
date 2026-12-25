//! Un contrôle dit « conforme » seulement si la page autour de la retouche est la même.
//! La page d'essai : un titre fixe, un tableau dont chaque ligne diffère, un bouton dessous.
use super::*;
use crate::Densite;
use crate::comparaison::Calage;

const L: u32 = 480;
const H: u32 = 360;
const FOND: [u8; 4] = [248, 250, 253, 255];
const BOUTON: RectPx = RectPx {
    x: 40,
    y: 280,
    largeur: 64,
    hauteur: 28,
};

struct Page {
    pixels: Vec<u8>,
}
impl Page {
    fn vide() -> Self {
        Self {
            pixels: FOND.repeat((L * H) as usize),
        }
    }
    fn plein(&mut self, x: i32, y: i32, l: i32, h: i32, c: [u8; 4]) {
        for v in y.max(0)..(y + h).min(H as i32) {
            for u in x.max(0)..(x + l).min(L as i32) {
                let i = 4 * (v as u32 * L + u as u32) as usize;
                self.pixels[i..i + 4].copy_from_slice(&c);
            }
        }
    }
    /// Des lettres de 5 × 7, une forme par graine.
    fn mots(&mut self, x: i32, y: i32, graine: u32, n: i32, c: [u8; 4]) {
        for k in 0..n {
            let mut bits = (graine * 97 + k as u32 + 1).wrapping_mul(2_654_435_761);
            bits ^= bits >> 13;
            for i in 0..30 {
                if bits >> (i % 32) & 1 == 1 {
                    self.plein(x + k * 7 + i % 5, y + i / 5, 1, 1, c);
                }
            }
        }
    }
    fn image(self) -> ImageRvba {
        ImageRvba::new(L, H, self.pixels).unwrap()
    }
}

/// La page défilée de `defile` pixels sous son titre fixe, avec un bouton à chaque place.
fn page(defile: i32, boutons: &[(u32, u32)]) -> ImageRvba {
    let encre = [30, 41, 66, 255];
    let mut p = Page::vide();
    for r in 0..8 {
        let y = 60 + r * 24 - defile;
        // « Dossier », pareil sur chaque ligne, puis un numéro et une ville.
        p.mots(50, y, 1, 7, encre);
        p.mots(110, y, 50 + r as u32, 2, encre);
        p.mots(200, y, 80 + r as u32, 5, encre);
        p.plein(40, y + 14, 380, 1, [214, 220, 232, 255]);
    }
    for &(x, y) in boutons {
        let (x, y) = (x as i32, y as i32 - defile);
        p.plein(x, y, 64, 28, [37, 99, 235, 255]);
        p.mots(x + 25, y + 11, 7, 2, [255; 4]);
    }
    p.plein(0, 0, L as i32, 40, [32, 64, 150, 255]);
    p.mots(40, 16, 9, 12, [255; 4]);
    p.image()
}

fn retirer() -> EtatPrive {
    EtatPrive {
        operations: vec![Operation::nouvelle(Action::Effacer, BOUTON)],
        ..Default::default()
    }
}
fn deplacer() -> EtatPrive {
    let mut o = Operation::nouvelle(Action::Deplacer, BOUTON);
    o.destination.x = 340;
    EtatPrive {
        operations: vec![o],
        ..Default::default()
    }
}
fn verdicts(e: &EtatPrive, nouvelle: ImageRvba, regles: &Regles) -> Vec<(Verdict, &'static str)> {
    let observee = charger(page(0, &[(40, 280)]), None);
    observee
        .controler(e, &charger(nouvelle, None), regles)
        .unwrap()
        .criteres
        .iter()
        .map(|c| (c.verdict, c.motif))
        .collect()
}

/// Critère 127.3 : un élément hors champ ne passe pas pour supprimé.
#[test]
fn une_page_vide_ou_defilee_ne_prouve_aucune_retouche() {
    let regles = Regles::default();
    for e in [retirer(), deplacer()] {
        let vide = verdicts(&e, Page::vide().image(), &regles);
        assert!(
            vide.iter().all(|v| v.0 == Verdict::NonVerifie),
            "page vide : {vide:?}"
        );
        // 24 et 48 px : la page tombe sur ses propres lignes, seuls les numéros changent.
        for defile in [6, 24, 48, 95, 170, 330] {
            let v = verdicts(&e, page(defile, &[(40, 280)]), &regles);
            assert!(
                v.iter()
                    .all(|v| *v == (Verdict::NonVerifie, "contexte_different")),
                "défilée de {defile} px : {v:?}"
            );
        }
    }
}

/// Une page sans aucun détail autour de la retouche ne se distingue pas d'une page vide.
#[test]
fn sans_repere_autour_rien_n_est_conforme() {
    let mut p = Page::vide();
    p.plein(40, 280, 64, 28, [37, 99, 235, 255]);
    let observee = charger(p.image(), None);
    let livree = charger(Page::vide().image(), None);
    let r = observee
        .controler(&retirer(), &livree, &Regles::default())
        .unwrap();
    assert_eq!(r.criteres[0].verdict, Verdict::NonVerifie);
    assert_eq!(r.criteres[0].motif, "sans_repere");
}

/// Ce que le contrôle savait déjà dire reste vrai : une livraison juste, partielle, ou posée
/// quelques pixels à côté.
#[test]
fn une_livraison_juste_partielle_ou_decalee_garde_son_verdict() {
    use Verdict::{Conforme, Ecart};
    let regles = Regles::default();
    let v = |e, boutons: &[(u32, u32)]| -> Vec<Verdict> {
        verdicts(&e, page(0, boutons), &regles)
            .into_iter()
            .map(|v| v.0)
            .collect()
    };
    assert_eq!(v(retirer(), &[]), [Conforme]);
    assert_eq!(v(retirer(), &[(40, 280)]), [Ecart]);
    assert_eq!(v(deplacer(), &[(340, 280)]), [Conforme, Conforme]);
    assert_eq!(v(deplacer(), &[(40, 280)]), [Ecart, Ecart]);
    assert_eq!(v(deplacer(), &[(330, 280)]), [Conforme, Ecart]);
    assert_eq!(v(deplacer(), &[(340, 286)]), [Conforme, Ecart]);
}

/// La même livraison sur un écran deux fois plus dense, et une page décalée d'un bloc que le
/// calage global retrouve.
#[test]
fn le_repere_suit_la_densite_et_le_calage_global() {
    let regles = Regles {
        calage: Calage::Automatique,
        ..Default::default()
    };
    let dense = |image: ImageRvba, ppp| image.avec_densite(Densite::depuis_ppp(ppp));
    let livree = page(0, &[(340, 280)]);
    let mut double = vec![];
    for y in 0..H * 2 {
        for x in 0..L * 2 {
            double.extend_from_slice(&livree.pixel(x / 2, y / 2));
        }
    }
    let double = ImageRvba::new(L * 2, H * 2, double).unwrap();
    let observee = charger(dense(page(0, &[(40, 280)]), 72.), None);
    let r = observee
        .controler(&deplacer(), &charger(dense(double, 144.), None), &regles)
        .unwrap();
    assert!(
        r.criteres.iter().all(|c| c.verdict == Verdict::Conforme),
        "{:?}",
        r.criteres
    );
    let mut decalee = Page::vide();
    for y in 0..H - 5 {
        for x in 0..L {
            let p = livree.pixel(x, y);
            decalee.plein(x as i32, y as i32 + 5, 1, 1, p);
        }
    }
    let v = verdicts(&deplacer(), decalee.image(), &regles);
    assert!(v.iter().all(|v| v.0 == Verdict::Conforme), "{v:?}");
}
