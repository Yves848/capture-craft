//! L'estimation d'un libellé. La preuve : remplacer un texte par lui-même redonne la page.
use super::*;

const FOND: Couleur = Couleur::opaque(248, 250, 253);
const BLEU: Couleur = Couleur::opaque(37, 99, 235);
const BOUTON: RectPx = RectPx {
    x: 40,
    y: 120,
    largeur: 96,
    hauteur: 44,
};

/// Un texte posé par le rendu lui-même, à une taille connue.
struct Pose {
    texte: &'static str,
    /// Le coin de sa ligne, haute de 1,21 fois sa taille.
    coin: [u32; 2],
    taille: u32,
    graisse: Graisse,
    encre: Couleur,
    fond: Couleur,
}
impl Pose {
    fn operation(&self) -> Operation {
        let mut o = Operation::nouvelle(Action::Libelle, zone(self.coin[0], self.coin[1], 1, 1));
        o.texte = self.texte.into();
        o.taille = self.taille;
        o.graisse = self.graisse;
        o.encre = self.encre;
        o.fond = Some(self.fond);
        o.alignement = Alignement::Gauche;
        let (l, h) = dimensions_texte(&o).unwrap();
        o.destination.largeur = l;
        o.destination.hauteur = h;
        o.source = o.destination;
        o
    }
}

/// Un tableau, un bouton arrondi dessous, et les textes demandés.
fn page(textes: &[Pose]) -> Scene {
    let mut pixels = vec![];
    for y in 0..200u32 {
        for x in 0..480u32 {
            let (u, v) = (x.wrapping_sub(BOUTON.x), y.wrapping_sub(BOUTON.y));
            let dedans = u < BOUTON.largeur && v < BOUTON.hauteur;
            // Des coins de 8 px, sans lissage.
            let (cu, cv) = (
                u.min(BOUTON.largeur.wrapping_sub(1).wrapping_sub(u)),
                v.min(BOUTON.hauteur.wrapping_sub(1).wrapping_sub(v)),
            );
            let coin = cu < 8 && cv < 8 && (8 - cu).pow(2) + (8 - cv).pow(2) > 64;
            let c = if dedans && !coin {
                BLEU
            } else if y < 100
                && (y % 50 == 49 || (20..460).contains(&x) && (x == 20 || x == 240 || x == 459))
            {
                Couleur::opaque(214, 220, 232)
            } else {
                FOND
            };
            pixels.extend_from_slice(&[c.r, c.v, c.b, 255]);
        }
    }
    let nue = charger(ImageRvba::new(480, 200, pixels).unwrap(), None);
    let operations = textes.iter().map(Pose::operation).collect();
    let e = EtatPrive {
        operations,
        ..Default::default()
    };
    charger(nue.rendre(&e, false).unwrap(), None)
}
fn ok() -> Pose {
    Pose {
        texte: "OK",
        coin: [74, 131],
        taille: 18,
        graisse: Graisse::Grasse,
        encre: Couleur::opaque(255, 255, 255),
        fond: BLEU,
    }
}
fn dossier() -> Pose {
    Pose {
        texte: "Dossier 1041",
        coin: [36, 13],
        taille: 20,
        graisse: Graisse::Normale,
        encre: Couleur::opaque(30, 41, 66),
        fond: FOND,
    }
}
/// Le plus grand écart entre les pixels d'une page et ceux d'une autre, en part du texte :
/// la moyenne sur la zone, de 0 à 765.
fn ecart(a: &ImageRvba, b: &ImageRvba, z: RectPx) -> f64 {
    let mut total = 0u64;
    for y in z.y..z.y + z.hauteur {
        for x in z.x..z.x + z.largeur {
            total += u64::from(super::super::dessin::distance(a.pixel(x, y), b.pixel(x, y)));
        }
    }
    total as f64 / f64::from(z.largeur * z.hauteur)
}

/// Critère 124.2 : la taille, la graisse, l'encre et l'alignement, que la sélection serre le
/// texte, déborde d'un côté ou prenne tout le bouton.
#[test]
fn un_libelle_s_estime_quelle_que_soit_la_selection() {
    let s = page(&[ok(), dossier()]);
    let observee = s.observee().unwrap();
    let cas = [
        ("OK serré", zone(74, 135, 28, 15), ok(), Alignement::Centre),
        ("OK large", zone(60, 126, 60, 34), ok(), Alignement::Centre),
        (
            "OK de travers",
            zone(70, 125, 38, 26),
            ok(),
            Alignement::Centre,
        ),
        ("bouton entier", BOUTON, ok(), Alignement::Centre),
        (
            "bouton et sa marge",
            zone(34, 114, 108, 56),
            ok(),
            Alignement::Centre,
        ),
        (
            "Dossier serré",
            zone(37, 16, 118, 18),
            dossier(),
            Alignement::Gauche,
        ),
        (
            "Dossier large",
            zone(26, 6, 190, 38),
            dossier(),
            Alignement::Gauche,
        ),
    ];
    for (nom, z, pose, alignement) in cas {
        for texte in [None, Some(pose.texte)] {
            let mut o = s.estimer(z, texte).unwrap();
            let quoi = format!("{nom}, texte connu : {} : {o:?}", texte.is_some());
            assert!(o.taille.abs_diff(pose.taille) <= 1, "{quoi}");
            assert_eq!(o.graisse, pose.graisse, "{quoi}");
            assert_eq!(o.alignement, alignement, "{quoi}");
            let (e, v) = (o.encre, pose.encre);
            assert!(
                e.r.abs_diff(v.r) < 12 && e.v.abs_diff(v.v) < 12 && e.b.abs_diff(v.b) < 12,
                "{quoi}"
            );
            // Un bouton pris avec sa marge se retouche sans elle.
            let source = if nom.ends_with("sa marge") { BOUTON } else { z };
            assert_eq!(o.source, source, "{quoi}");
            // Le même texte retombe au même endroit : la ligne de base et les marges sont là.
            o.texte = pose.texte.into();
            let e = EtatPrive {
                operations: vec![o],
                ..Default::default()
            };
            let rendue = s
                .rendre(&e, false)
                .unwrap_or_else(|r| panic!("{r:?} {quoi}"));
            let part = ecart(&observee, &rendue, pose.operation().destination);
            // Le texte connu retombe au pixel près. Sans lui, la taille varie d'un pixel et le
            // décale d'autant ; le texte effacé donnerait près de deux cents.
            let limite = if texte.is_some() { 30. } else { 90. };
            assert!(part < limite, "{part} {quoi}");
        }
    }
}

/// Un descendant n'est pas de la hauteur de capitale, et une ligne sur deux n'en fait pas une
/// grande.
#[test]
fn les_descendantes_et_les_lignes_ne_grossissent_pas_le_texte() {
    let pose = |texte, y, taille, graisse| Pose {
        texte,
        coin: [260, y],
        taille,
        graisse,
        ..dossier()
    };
    for graisse in [Graisse::Normale, Graisse::Grasse] {
        for taille in [12, 14, 16, 22, 30] {
            let s = page(&[pose("Page réglée", 4, taille, graisse)]);
            let o = s.estimer(zone(250, 1, 200, 46), None).unwrap();
            // Un accent dépasse les capitales : la mesure s'en ressent, d'un quinzième au plus.
            let marge = 1.max(taille / 15);
            assert!(o.taille.abs_diff(taille) <= marge, "{taille} {o:?}");
            assert_eq!(o.graisse, graisse, "{taille} {o:?}");
            let o = s
                .estimer(zone(250, 1, 200, 46), Some("Page réglée"))
                .unwrap();
            assert!(o.taille.abs_diff(taille) <= 1, "connu : {taille} {o:?}");
        }
    }
    let s = page(&[
        pose("Facture", 104, 14, Graisse::Normale),
        pose("Agence", 124, 14, Graisse::Normale),
    ]);
    let o = s.estimer(zone(250, 100, 120, 50), None).unwrap();
    assert!(o.taille.abs_diff(14) <= 1, "{o:?}");
}
