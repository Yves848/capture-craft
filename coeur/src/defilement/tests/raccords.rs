//! Les raccords sur des pages presque blanches : du blanc sur du blanc coïncide partout, et
//! ne prouve donc rien.
use super::*;
use crate::alea::{PAS, melanger};

/// Une suite qui se rejoue : la même page à chaque passage.
struct Alea(u64);
impl Alea {
    fn nouveau(graine: u64) -> Self {
        Self(graine)
    }
    fn entier(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_add(PAS);
        (melanger(self.0) % u64::from(n)) as u32
    }
}

const ENCRE: Pixel = [30, 41, 66, 255];
const TRAIT: Pixel = [224, 228, 236, 255];

#[derive(Clone)]
pub(super) struct Page {
    l: u32,
    h: u32,
    pixels: Vec<u8>,
}
impl Page {
    pub(super) fn blanche(l: u32, h: u32) -> Self {
        Self {
            l,
            h,
            pixels: vec![255; (l * h * 4) as usize],
        }
    }
    pub(super) fn plein(&mut self, [x, y, l, h]: [u32; 4], c: Pixel) {
        for v in y..(y + h).min(self.h) {
            for u in x..(x + l).min(self.l) {
                let i = 4 * (v * self.l + u) as usize;
                self.pixels[i..i + 4].copy_from_slice(&c);
            }
        }
    }
    /// Un mot de lettres de 4 × 7, une forme par graine. Rend sa fin.
    pub(super) fn mot(&mut self, x: u32, y: u32, graine: u32, lettres: u32) -> u32 {
        for k in 0..lettres {
            let mut bits = (graine * 131 + k + 1).wrapping_mul(2_654_435_761);
            bits ^= bits >> 15;
            for i in 0..28 {
                if bits >> i & 1 == 1 {
                    self.plein([x + k * 6 + i % 4, y + i / 4, 1, 1], ENCRE);
                }
            }
        }
        x + lettres * 6
    }
    pub(super) fn vue(&self, x: u32, y: u32, l: u32, h: u32) -> ImageRvba {
        let image = ImageRvba::new(self.l, self.h, self.pixels.clone()).unwrap();
        decouper(
            &image,
            Some(RectPx {
                x,
                y,
                largeur: l,
                hauteur: h,
            }),
        )
        .unwrap()
    }
    pub(super) fn image(&self) -> ImageRvba {
        ImageRvba::new(self.l, self.h, self.pixels.clone()).unwrap()
    }
}

/// Un article : des lignes de mots entre deux marges, du blanc en haut et en bas.
fn article(l: u32, h: u32, marges: [u32; 2], blanc: [u32; 2], alea: &mut Alea) -> Page {
    let mut p = Page::blanche(l, h);
    let mut y = blanc[0];
    while y + 8 < h - blanc[1] {
        let mut x = marges[0];
        loop {
            let n = 2 + alea.entier(6);
            if x + n * 6 > l - marges[1] {
                break;
            }
            x = p.mot(x, y, alea.entier(5000), n) + 5;
        }
        y += 14;
        if alea.entier(6) == 0 {
            y += 13;
        }
    }
    p
}

fn commencer(image: &ImageRvba) -> Planche {
    Planche::commencer(image, Bandes::default(), BUDGET).unwrap()
}
fn deplacement(r: Resultat<Raccord>) -> Option<(i32, i32)> {
    match r {
        Ok(Raccord::Ajout { dx, dy, .. }) => Some((dx, dy)),
        _ => None,
    }
}

/// Critère 129.2 : deux marges blanches, chacune plus large qu'un cinquième de la zone.
#[test]
fn des_marges_blanches_ne_rendent_pas_la_vue_ambigue() {
    let mut alea = Alea::nouveau(129);
    for marges in [[60, 60], [80, 80], [20, 110], [110, 20]] {
        let page = article(240, 420, marges, [6, 6], &mut alea);
        let mut p = commencer(&page.vue(0, 0, 240, 160));
        for y in [90, 180, 260] {
            let r = p.ajouter(&page.vue(0, y, 240, 160));
            assert!(
                deplacement(r).is_some(),
                "marges {marges:?}, y = {y} : {r:?}"
            );
        }
        assert_eq!(p.rendu(true).unwrap(), page.image());
    }
}

/// Critères 129.2, 130.5 et 131.4 : une vue ne se colle qu'à sa place, ou ne se colle pas.
/// Trente-six pages au hasard, plus de cent prises, avec de grandes plages blanches en haut, en bas ou au milieu.
#[test]
fn une_vue_surtout_blanche_ne_se_colle_qu_a_sa_place() {
    let mut alea = Alea::nouveau(1041);
    let (mut raccords, mut prises) = (0, 0);
    for n in 0..36 {
        let [l, h, haut] = [160, 90, 230 + alea.entier(120)];
        let blanc = [alea.entier(86), alea.entier(86)];
        let marges = [6 + alea.entier(50), 6 + alea.entier(50)];
        let mut page = article(l, haut, marges, blanc, &mut alea);
        if n % 3 == 0 {
            // Un trait de tableau dans le blanc : pareil sur toute la largeur.
            page.plein([0, haut - 8, l, 1], TRAIT);
            page.plein([0, 5, l, 1], TRAIT);
        }
        let mut p = commencer(&page.vue(0, 0, l, h));
        let mut y = 0;
        while y < haut - h {
            let pas = (30 + alea.entier(40)).min(haut - h - y);
            prises += 1;
            let r = p.ajouter(&page.vue(0, y + pas, l, h));
            match r {
                Ok(Raccord::Ajout { dx, dy, .. }) => {
                    assert_eq!((dx, dy), (0, pas as i32), "page {n}, y = {y}, {blanc:?}");
                    raccords += 1;
                }
                Err(Incident::AucunRepere) => break,
                r => panic!("page {n}, y = {y}, {blanc:?}, {marges:?} : {r:?}"),
            }
            y += pas;
        }
    }
    assert!(
        raccords * 100 >= prises * 95,
        "{raccords} raccords sur {prises} prises"
    );
}

/// Une vue sans rien, ou qui ne montre qu'un trait, ne donne aucun repère.
#[test]
fn une_vue_blanche_ne_se_raccorde_pas() {
    let page = article(160, 200, [20, 40], [6, 80], &mut Alea::nouveau(7));
    let mut trait_seul = Page::blanche(160, 90);
    trait_seul.plein([0, 40, 160, 1], TRAIT);
    for vue in [Page::blanche(160, 90), trait_seul] {
        let mut p = commencer(&page.vue(0, 100, 160, 90));
        assert_eq!(p.ajouter(&vue.image()), Err(Incident::AucunRepere));
        assert_eq!(p.vues().count(), 1);
    }
}

/// Critère 130.6 : un diagramme sans grille, parcouru à droite puis vers le bas.
#[test]
fn un_diagramme_sans_grille_garde_la_place_de_ses_boites() {
    let mut page = Page::blanche(450, 350);
    let boites = [
        (20, 22),
        (155, 15),
        (295, 35),
        (375, 105),
        (60, 130),
        (215, 117),
        (310, 190),
        (30, 245),
        (160, 225),
        (250, 285),
        (375, 280),
    ];
    for (i, (x, y)) in boites.into_iter().enumerate() {
        page.plein([x, y, 48, 21], [60, 110, 200, 255]);
        page.plein([x + 1, y + 1, 46, 19], [232, 240, 254, 255]);
        page.mot(x + 5, y + 7, 40, 4);
        page.mot(x + 33, y + 7, 60 + i as u32, 2);
    }
    let mut p = commencer(&page.vue(0, 0, 200, 175));
    for (x, y) in [(100, 0), (200, 0), (250, 0), (250, 87), (250, 175)] {
        let avant = p.derniere();
        let r = p.ajouter(&page.vue(x, y, 200, 175));
        let attendu = (x as i32 - avant.x, y as i32 - avant.y);
        assert_eq!(deplacement(r), Some(attendu), "vue ({x}, {y}) : {r:?}");
    }
}

/// Des factures, une par ligne : même mise en page, numéro, ville et état propres à chacune.
fn factures(premiere: u32, n: u32, etat: impl Fn(u32) -> u32) -> ImageRvba {
    let mut p = Page::blanche(240, n * 24);
    for i in 0..n {
        let (f, y) = (premiere + i, i * 24);
        p.mot(8, y + 8, 1, 7);
        p.mot(52, y + 8, 100 + f, 4);
        p.mot(90, y + 8, 300 + f % 7, 6);
        p.mot(150, y + 8, 500 + etat(f), 8);
        p.plein([0, y + 23, 240, 1], TRAIT);
    }
    p.image()
}

/// Critère 131.1 : sauter une ligne n'est pas voir un contenu changer.
#[test]
fn l_absence_de_repere_se_distingue_d_un_contenu_modifie() {
    let etat = |f: u32| u32::from(f.is_multiple_of(3));
    let mut p = commencer(&factures(1041, 4, etat));
    assert_eq!(
        p.ajouter(&factures(1046, 4, etat)),
        Err(Incident::AucunRepere)
    );
    assert_eq!(p.conflit(), None);
    // 1044 change d'état entre les deux vues : 1043 reste le repère.
    let change = |f| if f == 1044 { 9 } else { etat(f) };
    assert_eq!(
        p.ajouter(&factures(1043, 4, change)),
        Err(Incident::Modifie)
    );
    // L'endroit : l'état de 1044, seconde ligne de la nouvelle vue.
    let c = p.conflit().unwrap();
    let z = c.zone;
    assert!(
        z.x >= 150 && z.x + z.largeur <= 200 && z.y >= 24 && z.y + z.hauteur <= 48,
        "{z:?}"
    );
    // Les deux versions, à la même échelle : l'ancienne vient de l'assemblage.
    let avant = decouper(&factures(1043, 4, etat), Some(z)).unwrap();
    assert_eq!(p.deja_la(c.vue, z), avant);
    assert_eq!(p.ajouter(&factures(1042, 4, etat)).map(|_| ()), Ok(()));
    assert_eq!(p.conflit(), None);
}

/// Critère 130.1 : revenir d'un coup sur une zone que la dernière vue ne touche pas.
#[test]
fn un_retour_d_un_coup_a_la_premiere_vue_est_reconnu() {
    let page = article(160, 420, [12, 30], [6, 6], &mut Alea::nouveau(130));
    let mut p = commencer(&page.vue(0, 0, 160, 90));
    for y in [60, 120, 180, 240] {
        assert!(deplacement(p.ajouter(&page.vue(0, y, 160, 90))).is_some());
    }
    let avant = p.rendu(true).unwrap();
    assert_eq!(p.ajouter(&page.vue(0, 0, 160, 90)), Ok(Raccord::Retour));
    assert_eq!((p.derniere().x, p.derniere().y), (0, 0));
    assert_eq!(p.ajouter(&page.vue(0, 215, 160, 90)), Ok(Raccord::Retour));
    assert_eq!(p.rendu(true).unwrap(), avant);
    // Ni une page étrangère, ni du blanc ne passent pour un retour.
    let autre = article(160, 100, [12, 30], [6, 6], &mut Alea::nouveau(8));
    assert_eq!(
        p.ajouter(&autre.vue(0, 0, 160, 90)),
        Err(Incident::AucunRepere)
    );
}

/// Critère 130.5 : une page répétitive avancée d'un motif entier ressemble à une page
/// immobile. Rien ne permet de trancher, et rien ne se colle.
#[test]
fn une_page_repetitive_reste_ambigue() {
    let mut page = Page::blanche(160, 300);
    for i in 0..15 {
        page.mot(8, i * 20 + 6, 3, 9);
        page.plein([0, i * 20 + 19, 160, 1], TRAIT);
    }
    for y in [10, 20, 40] {
        let mut p = commencer(&page.vue(0, 0, 160, 100));
        assert_eq!(p.ajouter(&page.vue(0, y, 160, 100)), Err(Incident::Ambigu));
    }
}
