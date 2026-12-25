//! Un lecteur simulé lit chaque zone comme le fait Tesseract : il ne voit que ses pixels.
//! Une lettre tranchée par le bord sort fausse ou ne sort pas, et le mot continue comme si
//! de rien n'était.
use super::*;
use crate::{GenreDeSecret as Genre, ImageRvba, MotLu, Proposition, proposer};

struct Ecrit {
    x: f32,
    y: f32,
    /// La hauteur des lettres. Leur largeur en dépend, et varie d'une lettre à l'autre.
    h: f32,
    texte: String,
}

fn ecrit(x: f32, y: f32, h: f32, texte: &str) -> Ecrit {
    Ecrit {
        x,
        y,
        h,
        texte: texte.into(),
    }
}

fn chasse(c: char, h: f32) -> f32 {
    h * match c {
        'i' | 'l' | 'j' | '.' | ' ' | 't' => 0.34,
        'm' | 'w' | 'M' | 'W' | '@' => 1.05,
        _ => 0.62,
    }
}

impl Ecrit {
    /// Les mots et leur cadre dans l'image entière.
    fn mots(&self) -> Vec<(String, [f32; 4])> {
        let mut x = self.x;
        let mut mots = vec![];
        for mot in self.texte.split(' ') {
            let l: f32 = mot.chars().map(|c| chasse(c, self.h)).sum();
            mots.push((mot.to_owned(), [x, self.y, l, self.h]));
            x += l + chasse(' ', self.h);
        }
        mots
    }
    fn cadre(&self) -> [f32; 4] {
        let mots = self.mots();
        let fin = mots.last().unwrap().1;
        [self.x, self.y, fin[0] + fin[2] - self.x, self.h]
    }
}

/// Ce que le moteur rend d'une zone, dans les coordonnées de la zone.
fn lire_la_zone(page: &[Ecrit], zone: RectPx) -> Vec<LigneLue> {
    let (gauche, droite) = (zone.x as f32, (zone.x + zone.largeur) as f32);
    let (haut, bas) = (zone.y as f32, (zone.y + zone.hauteur) as f32);
    // Deux lectures du même mot ne rendent pas le même cadre au pixel près.
    let gigue = ((zone.x / 7 + zone.y / 3) % 3) as f32 - 1.;
    let mut lignes = vec![];
    for ligne in page {
        let (y0, y1) = (ligne.y.max(haut), (ligne.y + ligne.h).min(bas));
        if y1 - y0 < ligne.h * 0.3 {
            continue;
        }
        let tranchee = y1 - y0 < ligne.h;
        let mut mots = vec![];
        for (texte, [x, ..]) in ligne.mots() {
            let mut lu = String::new();
            let mut etendue: Option<[f32; 2]> = None;
            let mut x = x;
            for c in texte.chars() {
                let l = chasse(c, ligne.h);
                let (a, b) = (x.max(gauche), (x + l).min(droite));
                x += l;
                // Une lettre à peine entamée ne se voit pas ; à moitié là, elle se lit mal.
                if b - a < l * 0.4 {
                    continue;
                }
                lu.push(if tranchee || b - a < l * 0.95 { 'c' } else { c });
                etendue = Some([etendue.map_or(a, |e| e[0]), b]);
            }
            let Some([a, b]) = etendue else { continue };
            mots.push(MotLu {
                texte: lu,
                confiance: None,
                cadre: [a - gauche + gigue, y0 - haut, b - a, y1 - y0],
            });
        }
        let (Some(premier), Some(dernier)) = (mots.first(), mots.last()) else {
            continue;
        };
        let x = premier.cadre[0];
        lignes.push(LigneLue {
            texte: mots
                .iter()
                .map(|m| m.texte.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            cadre: [
                x,
                premier.cadre[1],
                dernier.cadre[0] + dernier.cadre[2] - x,
                premier.cadre[3],
            ],
            mots,
        });
    }
    lignes
}

fn lire(page: &[Ecrit], largeur: u32, hauteur: u32) -> Vec<LigneLue> {
    let mut index = Index::default();
    for zone in plages(largeur, hauteur) {
        index.remplacer(zone, lire_la_zone(page, zone));
    }
    index.lignes()
}

fn textes(lignes: &[LigneLue]) -> Vec<&str> {
    lignes.iter().map(|l| l.texte.as_str()).collect()
}

fn blanche(l: u32, h: u32) -> ImageRvba {
    ImageRvba::new(l, h, vec![255; (l * h * 4) as usize]).unwrap()
}

/// Le masque proposé couvre-t-il tout `cadre`, à la gigue du moteur près ?
fn couvre(p: &Proposition, cadre: [f32; 4]) -> bool {
    let z = p.zone;
    z.x as f32 <= cadre[0] + 1.
        && (z.x + z.largeur) as f32 >= cadre[0] + cadre[2] - 1.
        && z.y as f32 <= cadre[1]
        && (z.y + z.hauteur) as f32 >= cadre[1] + cadre[3]
}

const JETON: &str = "ghp_9aKxT4mZq7LrW2vNc8YdPf3HsJ6uBe1RtQ5G";

/// Un jeton signé, plus long qu'une zone de lecture une fois écrit en 34 px.
fn jeton_long() -> String {
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_";
    let mut n = 7_u32;
    let mut suite = |l: usize| -> String {
        (0..l)
            .map(|_| {
                n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                alphabet[(n >> 16) as usize % alphabet.len()] as char
            })
            .collect()
    };
    format!("eyJ{}.eyJ{}.{}", suite(33), suite(60), suite(43))
}

/// Critère 134.2 : où que tombe la limite entre deux zones, le masque couvre tout le mot.
#[test]
fn un_secret_se_masque_en_entier_ou_que_tombe_la_limite() {
    let long = jeton_long();
    let secrets = [
        ("camille.vandenbroeck@exemple-client.be", Genre::Courriel),
        (JETON, Genre::Jeton),
        (long.as_str(), Genre::Jeton),
        ("BE68539007547034", Genre::Numero),
        ("BE68 5390 0754 7034", Genre::Numero),
        ("192.168.50.10:8443", Genre::AdresseIp),
    ];
    let image = blanche(6400, 100);
    let mut manques = vec![];
    for (secret, genre) in secrets {
        for h in [14., 34., 60.] {
            for x in (150..2300).step_by(83) {
                let page = [ecrit(x as f32, 20., h, secret)];
                let cadre = page[0].cadre();
                if cadre[0] + cadre[2] > 6300. {
                    continue;
                }
                let lignes = lire(&page, 6400, 100);
                let proposees = proposer(&lignes, &image);
                if !matches!(&proposees[..], [p] if p.genre == genre && couvre(p, cadre)) {
                    manques.push(format!("{secret} h={h} x={x} : {:?}", textes(&lignes)));
                }
            }
        }
    }
    assert!(
        manques.is_empty(),
        "{} secrets mal couverts, dont {:#?}",
        manques.len(),
        &manques[..manques.len().min(6)]
    );
}

/// La phrase de l'audit, puis une ligne qui traverse quatre zones : une seule ligne, chaque
/// mot une fois.
#[test]
fn une_ligne_plus_longue_que_le_recouvrement_reste_une_ligne() {
    let phrase = "Facture 1041 pour la boutique de Bordeaux centre";
    let longue = (1..=70)
        .map(|n| format!("mot{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    for x in (300..2200).step_by(43) {
        let page = [
            ecrit(x as f32, 60., 34., phrase),
            ecrit(40., 160., 30., &longue),
            ecrit(x as f32, 240., 34., "Montant 14,99"),
            ecrit(x as f32, 300., 34., "Montant 14,99"),
        ];
        let lignes = lire(&page, 8000, 420);
        assert_eq!(
            textes(&lignes),
            [phrase, &longue, "Montant 14,99", "Montant 14,99"],
            "x = {x}"
        );
    }
}

/// Une ligne tranchée par le bas d'une zone sort fausse de celle-ci, juste de la suivante.
#[test]
fn une_ligne_tranchee_en_hauteur_ne_laisse_pas_de_charabia() {
    for y in 1820..2060 {
        let page = [
            ecrit(1500., y as f32, 24., "Total 1 245,00"),
            ecrit(
                1500.,
                y as f32 + 30.,
                24.,
                "camille.vandenbroeck@exemple.be",
            ),
        ];
        assert_eq!(
            textes(&lire(&page, 3000, 3000)),
            ["Total 1 245,00", "camille.vandenbroeck@exemple.be"],
            "y = {y}"
        );
    }
}

/// Critère 134.3 : deux colonnes d'une même rangée se lisent de gauche à droite, même si le
/// moteur place la seconde une fraction de pixel plus haut.
#[test]
fn deux_colonnes_d_une_rangee_se_lisent_de_gauche_a_droite() {
    let ligne = |texte: &str, x, y| LigneLue {
        texte: texte.into(),
        cadre: [x, y, 90., 20.],
        mots: vec![],
    };
    let mut index = Index::default();
    index.remplacer(
        plages(800, 600)[0],
        vec![
            ligne("Montant", 500., 40.),
            ligne("Ville", 40., 40.4),
            ligne("Bordeaux", 40., 90.),
        ],
    );
    assert_eq!(textes(&index.lignes()), ["Ville", "Montant", "Bordeaux"]);
}

/// Critère 134.4 : une image qui grandit garde ses zones au même endroit du contenu, d'où
/// qu'elle grandisse. Seules celles que l'ajout touche changent.
#[test]
fn les_zones_suivent_le_contenu_quand_l_image_grandit() {
    // Les zones, comptées depuis l'ancre : le même endroit du contenu a la même place.
    let zones = |l, h, ancre: [i32; 2]| -> Vec<[i64; 4]> {
        plages_ancrees(l, h, ancre)
            .into_iter()
            .map(|z| {
                let place = |n: u32, a: i32| i64::from(n) - i64::from(a);
                let (l, h) = (i64::from(z.largeur), i64::from(z.hauteur));
                [place(z.x, ancre[0]), place(z.y, ancre[1]), l, h]
            })
            .collect()
    };
    let avant = zones(3000, 9000, [0, 0]);
    assert_eq!(plages_ancrees(3000, 9000, [0, 0]), plages(3000, 9000));
    for (l, h, ancre) in [
        (3000, 9400, [0, 0]),
        (3000, 9400, [0, 400]),
        (3000, 12_700, [0, 3700]),
        (3300, 9000, [300, 0]),
    ] {
        let apres = zones(l, h, ancre);
        let gardees = avant.iter().filter(|z| apres.contains(z)).count();
        // Une bande ou une colonne de zones au plus se relit, en plus de ce qui est neuf.
        assert!(
            gardees * 5 >= avant.len() * 2,
            "{gardees} sur {} : {ancre:?}",
            avant.len()
        );
        // Tout est lu, et deux zones voisines se recouvrent toujours assez.
        for y in [0, h / 2, h - 192] {
            for x in [0, l / 2, l - 1024] {
                assert!(
                    plages_ancrees(l, h, ancre).iter().any(|z| x >= z.x
                        && y >= z.y
                        && x + 1024 <= z.x + z.largeur
                        && y + 192 <= z.y + z.hauteur),
                    "{x}, {y} dans {l} × {h}, {ancre:?}"
                );
            }
        }
    }
}
