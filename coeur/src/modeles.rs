//! La bibliothèque des tampons standards (issue #53) : des icônes — une coche, une croix, un
//! pointeur… — et des tampons encreurs — « APPROUVÉ », « CONFIDENTIEL »… —, tous vectoriels.
//!
//! Ils sont écrits ici en chemins, dans une boîte de dessin de 100 × 100 pour les icônes. Un
//! document ne les désigne pas par leur nom : il en contient le dessin (ADR 0042). Changer une
//! icône ici change les tampons à venir, jamais ceux déjà posés.
//!
//! Le texte d'un encreur est fait des contours de la police de l'outil, en grasse : il se
//! dessine comme un texte, sans dépendre d'elle une fois posé. L'application l'écrit dans la
//! langue de l'interface ; la ligne de commande, en français.

use crate::tampon::{Dessin, FormeDeTampon, Vecteur};
use crate::texte::{self, Graisse};
use crate::{Alignement, Couleur, Erreur, Point, Trace, chemin};

/// Un tampon d'une bibliothèque : son nom, et son dessin. Le nom d'un tampon standard est
/// fait de minuscules sans accent et de tirets : celui que donne `ccraft tamponner`.
#[derive(Clone, Debug, PartialEq)]
pub struct Tampon {
    pub nom: String,
    pub dessin: Dessin,
}

/// Un tampon encreur : un mot encadré, de l'encre d'une couleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Encreur {
    pub nom: &'static str,
    /// Son texte en français.
    pub texte: &'static str,
    pub couleur: Couleur,
}

const ROUGE: &str = "#e5484d";
const VERT: &str = "#30a46c";
const BLEU: &str = "#0090ff";
const VIOLET: &str = "#8e4ec6";
const AMBRE: &str = "#ffb224";
const JAUNE: &str = "#ffd60a";
const ARDOISE: &str = "#5a6070";
const NOIR: &str = "#111111";
const BLANC: &str = "#ffffff";

/// Les encreurs, dans l'ordre où la bibliothèque les montre.
pub const ENCREURS: [Encreur; 8] = [
    Encreur {
        nom: "approuve",
        texte: "APPROUVÉ",
        couleur: Couleur::opaque(0x21, 0x83, 0x58),
    },
    Encreur {
        nom: "refuse",
        texte: "REFUSÉ",
        couleur: Couleur::opaque(0xce, 0x2c, 0x31),
    },
    Encreur {
        nom: "confidentiel",
        texte: "CONFIDENTIEL",
        couleur: Couleur::opaque(0xce, 0x2c, 0x31),
    },
    Encreur {
        nom: "brouillon",
        texte: "BROUILLON",
        couleur: Couleur::opaque(0x5a, 0x60, 0x70),
    },
    Encreur {
        nom: "urgent",
        texte: "URGENT",
        couleur: Couleur::opaque(0xef, 0x5f, 0x00),
    },
    Encreur {
        nom: "a-verifier",
        texte: "À VÉRIFIER",
        couleur: Couleur::opaque(0xab, 0x64, 0x00),
    },
    Encreur {
        nom: "corrige",
        texte: "CORRIGÉ",
        couleur: Couleur::opaque(0x21, 0x83, 0x58),
    },
    Encreur {
        nom: "nouveau",
        texte: "NOUVEAU",
        couleur: Couleur::opaque(0x0d, 0x74, 0xce),
    },
];

fn couleur(texte: &str) -> Couleur {
    texte
        .parse()
        .expect("une couleur de la bibliothèque se lit")
}

fn remplie(chemin: String, fond: &str) -> FormeDeTampon {
    FormeDeTampon {
        chemin,
        fond: Some(couleur(fond)),
        trace: None,
    }
}

fn tracee(chemin: impl Into<String>, encre: &str, epaisseur: f32) -> FormeDeTampon {
    FormeDeTampon {
        chemin: chemin.into(),
        fond: None,
        trace: Some(Trace {
            couleur: couleur(encre),
            epaisseur,
        }),
    }
}

fn bordee(chemin: String, fond: &str, encre: &str, epaisseur: f32) -> FormeDeTampon {
    FormeDeTampon {
        trace: Some(Trace {
            couleur: couleur(encre),
            epaisseur,
        }),
        ..remplie(chemin, fond)
    }
}

/// Une ellipse en quatre courbes, dans le sens des aiguilles d'une montre.
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> String {
    // La constante des quatre quarts de cercle en courbes cubiques.
    const K: f32 = 0.552_284_8;
    let n = chemin::nombre;
    let (kx, ky) = (rx * K, ry * K);
    format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        n(cx),
        n(cy - ry),
        n(cx + kx),
        n(cy - ry),
        n(cx + rx),
        n(cy - ky),
        n(cx + rx),
        n(cy),
        n(cx + rx),
        n(cy + ky),
        n(cx + kx),
        n(cy + ry),
        n(cx),
        n(cy + ry),
        n(cx - kx),
        n(cy + ry),
        n(cx - rx),
        n(cy + ky),
        n(cx - rx),
        n(cy),
        n(cx - rx),
        n(cy - ky),
        n(cx - kx),
        n(cy - ry),
        n(cx),
        n(cy - ry),
    )
}

fn cercle(cx: f32, cy: f32, r: f32) -> String {
    ellipse(cx, cy, r, r)
}

fn polygone(points: &[(f32, f32)]) -> String {
    let mut texte = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        texte.push_str(if i == 0 { "M" } else { " L" });
        texte.push_str(&format!("{} {}", chemin::nombre(*x), chemin::nombre(*y)));
    }
    texte.push_str(" Z");
    texte
}

/// Un rectangle aux coins arrondis de `r`, en quarts d'ellipse cubiques.
fn rectangle_arrondi(x: f32, y: f32, l: f32, h: f32, r: f32) -> String {
    const K: f32 = 0.552_284_8;
    let n = chemin::nombre;
    let r = r.min(l / 2.0).min(h / 2.0);
    let k = r * K;
    let (x1, y1) = (x + l, y + h);
    format!(
        "M{} {} H{} C{} {} {} {} {} {} V{} C{} {} {} {} {} {} H{} C{} {} {} {} {} {} V{} C{} {} \
         {} {} {} {} Z",
        n(x + r),
        n(y),
        n(x1 - r),
        n(x1 - r + k),
        n(y),
        n(x1),
        n(y + r - k),
        n(x1),
        n(y + r),
        n(y1 - r),
        n(x1),
        n(y1 - r + k),
        n(x1 - r + k),
        n(y1),
        n(x1 - r),
        n(y1),
        n(x + r),
        n(x + r - k),
        n(y1),
        n(x),
        n(y1 - r + k),
        n(x),
        n(y1 - r),
        n(y + r),
        n(x),
        n(y + r - k),
        n(x + r - k),
        n(y),
        n(x + r),
        n(y),
    )
}

/// Une étoile à cinq branches, pointe en haut.
fn etoile(cx: f32, cy: f32, grand: f32, petit: f32) -> String {
    let points: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let angle = (-90.0 + 36.0 * i as f32).to_radians();
            let r = if i % 2 == 0 { grand } else { petit };
            (cx + r * angle.cos(), cy + r * angle.sin())
        })
        .collect();
    polygone(&points)
}

/// Le pointeur de la souris, la pointe en (`x`, `y`), à l'échelle `k` de 1 pour 70 de haut.
fn pointeur(x: f32, y: f32, k: f32) -> String {
    let points = [
        (0.0, 0.0),
        (0.0, 70.0),
        (17.0, 54.0),
        (29.0, 80.0),
        (40.0, 75.0),
        (28.0, 49.0),
        (50.0, 49.0),
    ];
    polygone(&points.map(|(px, py)| (x + px * k, y + py * k)))
}

fn icone(formes: Vec<FormeDeTampon>) -> Dessin {
    Dessin::Vecteur(Vecteur {
        largeur: 100.0,
        hauteur: 100.0,
        formes,
    })
}

/// Les icônes de la bibliothèque, dans l'ordre où elle les montre.
pub fn icones() -> Vec<Tampon> {
    let tampon = |nom: &str, formes| Tampon {
        nom: nom.into(),
        dessin: icone(formes),
    };
    vec![
        tampon(
            "coche",
            vec![
                remplie(cercle(50.0, 50.0, 46.0), VERT),
                tracee("M29 51 L44 66 L72 36", BLANC, 10.0),
            ],
        ),
        tampon(
            "croix",
            vec![
                remplie(cercle(50.0, 50.0, 46.0), ROUGE),
                tracee("M35 35 L65 65 M65 35 L35 65", BLANC, 10.0),
            ],
        ),
        tampon(
            "attention",
            vec![
                bordee(
                    polygone(&[(50.0, 12.0), (90.0, 84.0), (10.0, 84.0)]),
                    AMBRE,
                    AMBRE,
                    10.0,
                ),
                tracee("M50 38 L50 59", NOIR, 9.0),
                remplie(cercle(50.0, 72.0, 5.5), NOIR),
            ],
        ),
        tampon(
            "info",
            vec![
                remplie(cercle(50.0, 50.0, 46.0), BLEU),
                remplie(cercle(50.0, 29.0, 6.5), BLANC),
                tracee("M50 46 L50 74", BLANC, 12.0),
            ],
        ),
        tampon(
            "question",
            vec![
                remplie(cercle(50.0, 50.0, 46.0), VIOLET),
                tracee("M37 39 C37 25 63 25 63 39 C63 50 50 50 50 61", BLANC, 10.0),
                remplie(cercle(50.0, 74.0, 6.0), BLANC),
            ],
        ),
        tampon(
            "interdit",
            vec![
                bordee(cercle(50.0, 50.0, 40.0), BLANC, ROUGE, 12.0),
                tracee("M22 22 L78 78", ROUGE, 12.0),
            ],
        ),
        tampon(
            "etoile",
            vec![bordee(
                etoile(50.0, 53.0, 45.0, 19.0),
                JAUNE,
                "#f5a524",
                5.0,
            )],
        ),
        tampon(
            "coeur",
            vec![remplie(
                "M50 88 C20 68 7 51 7 34 C7 20 18 10 31 10 C40 10 46 15 50 22 C54 15 60 10 69 10 \
                 C82 10 93 20 93 34 C93 51 80 68 50 88 Z"
                    .into(),
                ROUGE,
            )],
        ),
        tampon(
            "idee",
            vec![
                bordee(
                    "M37 64 C27 57 21 48 21 37 C21 21 34 8 50 8 C66 8 79 21 79 37 C79 48 73 57 \
                     63 64 L63 72 L37 72 Z"
                        .into(),
                    JAUNE,
                    "#f5a524",
                    3.0,
                ),
                tracee("M42 46 L50 56 L58 46", "#f5a524", 3.0),
                remplie(rectangle_arrondi(36.0, 75.0, 28.0, 8.0, 3.0), ARDOISE),
                remplie(rectangle_arrondi(40.0, 85.0, 20.0, 7.0, 3.0), ARDOISE),
            ],
        ),
        tampon(
            "cadenas",
            vec![
                tracee("M33 46 V33 C33 13 67 13 67 33 V46", ARDOISE, 9.0),
                remplie(rectangle_arrondi(20.0, 44.0, 60.0, 46.0, 9.0), AMBRE),
                remplie(cercle(50.0, 62.0, 6.5), NOIR),
                tracee("M50 64 L50 76", NOIR, 6.0),
            ],
        ),
        tampon(
            "bug",
            vec![
                tracee(
                    "M30 50 L14 42 M28 62 L10 62 M30 74 L14 84 M70 50 L86 42 M72 62 L90 62 \
                     M70 74 L86 84",
                    NOIR,
                    5.0,
                ),
                remplie(ellipse(50.0, 60.0, 23.0, 29.0), ROUGE),
                tracee("M50 34 L50 88", NOIR, 3.0),
                remplie(cercle(40.0, 52.0, 4.0), NOIR),
                remplie(cercle(60.0, 52.0, 4.0), NOIR),
                remplie(cercle(39.0, 70.0, 4.0), NOIR),
                remplie(cercle(61.0, 70.0, 4.0), NOIR),
                remplie(cercle(50.0, 27.0, 11.0), NOIR),
                tracee("M45 19 L37 8 M55 19 L63 8", NOIR, 4.0),
            ],
        ),
        tampon(
            "pointeur",
            vec![bordee(pointeur(28.0, 8.0, 1.0), NOIR, BLANC, 5.0)],
        ),
        tampon(
            "clic",
            vec![
                tracee(
                    "M34 22 L24 12 M42 18 L42 5 M30 30 L17 30 M50 22 L58 13 M34 38 L26 45",
                    BLEU,
                    5.0,
                ),
                bordee(pointeur(42.0, 30.0, 0.75), NOIR, BLANC, 4.0),
            ],
        ),
    ]
}

/// L'épaisseur du cadre d'un encreur, celle de son filet, et ce qui les sépare, en unités de
/// dessin pour un texte d'un cadratin de 100.
const CADRE: f32 = 8.0;
const FILET: f32 = 3.0;
const ENTRE_DEUX: f32 = 6.0;
/// Ce qui sépare l'encre des lettres du bord du cadre, à gauche et à droite, en haut et en
/// bas.
const MARGES: (f32, f32) = (34.0, 26.0);

/// Un tampon encreur : `texte` en capitales grasses de la police de l'outil, centré dans un
/// cadre arrondi doublé d'un filet, de l'encre `couleur`. Ses lignes se séparent par `\n`.
/// Refuse ce que la police n'a pas, comme un texte.
pub fn encreur(texte: &str, couleur: Couleur) -> Result<Vecteur, Erreur> {
    let invalide = |m: String| Erreur::DocumentInvalide(format!("tampon « {texte} » : {m}"));
    let mise = texte::mettre_en_page(texte, Graisse::Grasse).map_err(invalide)?;
    let lettres = mise
        .chemin_aligne(Point::new(0.0, 0.0), 100.0, Alignement::Centre)
        .map_err(invalide)?
        .ok_or_else(|| invalide("aucun signe visible".into()))?;
    let encre = lettres
        .compute_tight_bounds()
        .ok_or_else(|| invalide("aucun signe visible".into()))?;
    let (l, h) = (
        encre.width() + 2.0 * MARGES.0,
        encre.height() + 2.0 * MARGES.1,
    );
    let lettres = lettres
        .transform(tiny_skia::Transform::from_translate(
            MARGES.0 - encre.left(),
            MARGES.1 - encre.top(),
        ))
        .ok_or_else(|| invalide("le texte ne se place pas".into()))?;
    let encre = |epaisseur| Some(Trace { couleur, epaisseur });
    let dedans = CADRE + ENTRE_DEUX + FILET / 2.0;
    Ok(Vecteur {
        largeur: (l * 100.0).round() / 100.0,
        hauteur: (h * 100.0).round() / 100.0,
        formes: vec![
            FormeDeTampon {
                chemin: rectangle_arrondi(CADRE / 2.0, CADRE / 2.0, l - CADRE, h - CADRE, 16.0),
                fond: None,
                trace: encre(CADRE),
            },
            FormeDeTampon {
                chemin: rectangle_arrondi(dedans, dedans, l - 2.0 * dedans, h - 2.0 * dedans, 9.0),
                fond: None,
                trace: encre(FILET),
            },
            FormeDeTampon {
                chemin: chemin::ecrire(&lettres),
                fond: Some(couleur),
                trace: None,
            },
        ],
    })
}

/// Toute la bibliothèque standard : les icônes, puis les encreurs, en français.
pub fn standards() -> Vec<Tampon> {
    let mut tampons = icones();
    for e in ENCREURS {
        tampons.push(Tampon {
            nom: e.nom.into(),
            dessin: Dessin::Vecteur(
                encreur(e.texte, e.couleur).expect("un encreur standard se dessine"),
            ),
        });
    }
    tampons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tampon::vignette;

    #[test]
    fn chaque_tampon_standard_se_dessine_et_porte_un_nom_a_lui() {
        let tampons = standards();
        assert_eq!(tampons.len(), 13 + ENCREURS.len());
        let mut noms: Vec<&str> = tampons.iter().map(|t| t.nom.as_str()).collect();
        for nom in &noms {
            assert!(
                !nom.is_empty() && nom.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'),
                "{nom}"
            );
        }
        noms.sort_unstable();
        noms.dedup();
        assert_eq!(noms.len(), tampons.len(), "deux tampons du même nom");
        for t in &tampons {
            t.dessin
                .valider()
                .unwrap_or_else(|e| panic!("{} : {e}", t.nom));
            let v = vignette(&t.dessin, 48).unwrap();
            let encres = v
                .octets()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] > 0)
                .count();
            assert!(
                encres > (v.largeur() * v.hauteur()) as usize / 10,
                "{} ne dessine presque rien",
                t.nom
            );
        }
    }

    #[test]
    fn les_icones_tiennent_dans_leur_boite() {
        // Rien d'une icône ne touche le bord de sa vignette : rien n'y est coupé.
        for t in icones() {
            let v = vignette(&t.dessin, 100).unwrap();
            for i in 0..100 {
                for (x, y) in [(i, 0), (i, 99), (0, i), (99, i)] {
                    assert!(
                        v.pixel(x, y)[3] < 40,
                        "{} touche son bord en ({x}, {y})",
                        t.nom
                    );
                }
            }
        }
    }

    #[test]
    fn un_encreur_encadre_son_texte_dans_son_encre() {
        let rouge = Couleur::opaque(0xce, 0x2c, 0x31);
        let court = encreur("OK", rouge).unwrap();
        let long = encreur("CONFIDENTIEL", rouge).unwrap();
        assert!(
            long.largeur > 3.0 * court.largeur,
            "{} / {}",
            long.largeur,
            court.largeur
        );
        assert_eq!(court.hauteur, long.hauteur);
        assert!(long.formes.iter().all(|f| {
            f.fond.is_none_or(|c| c == rouge) && f.trace.is_none_or(|t| t.couleur == rouge)
        }));
        // Les accents des capitales entrent dans le cadre : il est plus haut.
        assert!(encreur("À VÉRIFIER", rouge).unwrap().hauteur > court.hauteur);
    }

    #[test]
    fn un_encreur_refuse_ce_que_la_police_n_a_pas() {
        let refus = encreur("OK 🎉", Couleur::opaque(0, 0, 0)).unwrap_err();
        assert!(refus.to_string().contains("U+1F389"), "{refus}");
        assert!(encreur("   ", Couleur::opaque(0, 0, 0)).is_err());
    }
}
