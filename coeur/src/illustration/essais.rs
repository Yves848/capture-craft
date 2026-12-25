//! Un écran inventé, dessiné en points puis agrandi : la même interface claire ou sombre, à
//! 1× ou à 2×, doit donner les mêmes propositions.
use super::*;
use crate::{Densite, GenreMasque, ImageRvba, LigneLue, MotLu, OrigineChargee, ZoneMasque};

type Teinte = [u8; 3];

struct Toile {
    k: u32,
    l: u32,
    h: u32,
    pixels: Vec<u8>,
}
impl Toile {
    fn nouvelle(l: u32, h: u32, k: u32, papier: Teinte) -> Self {
        let [r, v, b] = papier;
        Self {
            k,
            l: l * k,
            h: h * k,
            pixels: [r, v, b, 255].repeat((l * k * h * k) as usize),
        }
    }
    /// `teinte` reçoit la place du pixel dans le rectangle, en points.
    fn peindre(&mut self, r: RectPx, teinte: impl Fn(u32, u32) -> Teinte) {
        let k = self.k;
        for y in 0..r.hauteur * k {
            for x in 0..r.largeur * k {
                let i = (((r.y * k + y) * self.l + r.x * k + x) * 4) as usize;
                self.pixels[i..i + 3].copy_from_slice(&teinte(x / k, y / k));
            }
        }
    }
    fn aplat(&mut self, r: RectPx, teinte: Teinte) {
        self.peindre(r, |_, _| teinte);
    }
    fn contour(&mut self, r: RectPx, teinte: Teinte) {
        for bord in [
            z(r.x, r.y, r.largeur, 1),
            z(r.x, r.y + r.hauteur - 1, r.largeur, 1),
            z(r.x, r.y, 1, r.hauteur),
            z(r.x + r.largeur - 1, r.y, 1, r.hauteur),
        ] {
            self.aplat(bord, teinte);
        }
    }
    /// Un trait d'un point dont les coins suivent un quart de cercle.
    fn arrondi(&mut self, r: RectPx, rayon: u32, teinte: Teinte) {
        let k = self.k;
        let (l, h, rayon) = (r.largeur * k, r.hauteur * k, f64::from(rayon * k));
        // Combien le point rentre dans le rectangle arrondi : négatif dehors.
        let dedans = |x: u32, y: u32| {
            let bord = |v: u32, cote: u32| f64::from(v.min(cote - 1 - v)) + 0.5;
            let (x, y) = (bord(x, l), bord(y, h));
            if x < rayon && y < rayon {
                rayon - (rayon - x).hypot(rayon - y)
            } else {
                x.min(y)
            }
        };
        for y in 0..h {
            for x in 0..l {
                if (0. ..f64::from(k)).contains(&dedans(x, y)) {
                    let i = (((r.y * k + y) * self.l + r.x * k + x) * 4) as usize;
                    self.pixels[i..i + 3].copy_from_slice(&teinte);
                }
            }
        }
    }
    /// Des jambages, comme un mot en laisse sur son fond.
    fn mot(&mut self, x: u32, y: u32, largeur: u32, teinte: Teinte) {
        for i in (0..largeur).step_by(5) {
            self.aplat(z(x + i, y, 2, 11), teinte);
        }
        self.aplat(z(x, y + 9, largeur, 2), teinte);
    }
    fn document(self) -> (Document, OrigineChargee) {
        let image = ImageRvba::new(self.l, self.h, self.pixels)
            .unwrap()
            .avec_densite(Densite::depuis_ppp(72. * f64::from(self.k)));
        let png = crate::encoder_png(&image).unwrap();
        let (d, _) = Document::nouveau("ecran.png", &png).unwrap();
        let o = OrigineChargee::charger(&d.origine, &png).unwrap();
        (d, o)
    }
}
fn z(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
    RectPx {
        x,
        y,
        largeur,
        hauteur,
    }
}

const PLEIN: RectPx = RectPx {
    x: 44,
    y: 300,
    largeur: 128,
    hauteur: 40,
};
const CONTOUR: RectPx = RectPx {
    x: 192,
    y: 300,
    largeur: 100,
    hauteur: 36,
};
const ICONE: RectPx = RectPx {
    x: 560,
    y: 28,
    largeur: 24,
    hauteur: 24,
};
const PHOTO: RectPx = RectPx {
    x: 420,
    y: 100,
    largeur: 200,
    hauteur: 132,
};

/// Une page, une carte plus claire qu'elle, deux boutons dans la carte, une icône sans texte
/// et une photo.
fn ecran(sombre: bool, k: u32) -> (Document, OrigineChargee) {
    let [papier, carte, trait_, encre] = if sombre {
        [[14, 16, 24], [40, 43, 52], [84, 88, 102], [226, 229, 236]]
    } else {
        [
            [240, 242, 246],
            [255, 255, 255],
            [168, 176, 190],
            [32, 38, 52],
        ]
    };
    let mut t = Toile::nouvelle(660, 400, k, papier);
    let bloc = z(28, 84, 360, 280);
    t.aplat(bloc, carte);
    t.contour(bloc, trait_);
    t.aplat(PLEIN, [46, 118, 238]);
    t.mot(72, 314, 72, [255, 255, 255]);
    t.contour(CONTOUR, trait_);
    t.mot(216, 312, 52, encre);
    t.aplat(ICONE, encre);
    t.peindre(PHOTO, |x, y| {
        [
            (70 + x / 2) as u8,
            (150 - y / 2) as u8,
            (90 + (x + y) / 4) as u8,
        ]
    });
    t.document()
}

fn proches(a: RectPx, b: RectPx, marge: u32) -> bool {
    a.x.abs_diff(b.x) <= marge
        && a.y.abs_diff(b.y) <= marge
        && (a.x + a.largeur).abs_diff(b.x + b.largeur) <= marge
        && (a.y + a.hauteur).abs_diff(b.y + b.hauteur) <= marge
}
fn fois(r: RectPx, k: u32) -> RectPx {
    z(r.x * k, r.y * k, r.largeur * k, r.hauteur * k)
}

#[test]
fn les_boutons_icones_et_images_se_reperent_en_clair_en_sombre_et_a_deux_fois() {
    let mut ecarts = vec![];
    for sombre in [false, true] {
        for k in [1, 2] {
            let (d, o) = ecran(sombre, k);
            let image = analyse(&d, &o).unwrap();
            let v = propositions(&d, &image, &[], &Style::default());
            for (attendu, role) in [
                (PLEIN, Role::Bouton),
                (CONTOUR, Role::Bouton),
                (ICONE, Role::Icone),
                (PHOTO, Role::Image),
            ] {
                let zone = fois(attendu, k);
                let trouves: Vec<_> = v
                    .iter()
                    .filter(|p| touche(p.cadre, zone))
                    .map(|p| (p.role, p.cadre))
                    .collect();
                if !matches!(trouves[..], [(r, c)] if r == role && proches(c, zone, 5 * k)) {
                    ecarts.push(format!(
                        "sombre {sombre}, {k}× : {role:?} {zone:?} donne {trouves:?}"
                    ));
                }
            }
            if v.len() != 4 {
                ecarts.push(format!("sombre {sombre}, {k}× : {} propositions", v.len()));
            }
        }
    }
    assert!(ecarts.is_empty(), "{}", ecarts.join("\n"));
}

/// Une ligne lue, faite de mots `(x, largeur)` de 12 px de haut.
/// Dans le noir, un bouton n'est souvent qu'un gris à peine plus clair que sa fenêtre : autant
/// d'écart, en clair, passerait pour une nuance du papier.
#[test]
fn un_bouton_a_peine_plus_clair_que_sa_fenetre_sombre_se_repere() {
    let bouton = z(100, 60, 120, 32);
    let trouves = |papier, teinte| {
        let mut t = Toile::nouvelle(400, 200, 1, papier);
        t.aplat(bouton, teinte);
        let (d, o) = t.document();
        let image = analyse(&d, &o).unwrap();
        propositions(&d, &image, &[], &Style::default())
    };
    let v = trouves([28, 28, 32], [44, 44, 50]);
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(v[0].role, Role::Bouton);
    assert!(proches(v[0].cadre, bouton, 5), "{v:?}");
    assert_eq!(trouves([250, 250, 252], [234, 234, 234]), []);
}

/// Sur un bouton, Tesseract prend parfois le bouton lui-même pour un mot, ou son bord pour une
/// barre droite. Un mot aussi haut que la plaque qui le porte n'en est pas un : il ne doit ni
/// remplacer le bouton, ni l'accrocher à son voisin. Les boîtes sont celles qu'il a rendues.
#[test]
fn un_bouton_pris_pour_un_mot_reste_un_bouton() {
    let (plein, contour) = (z(50, 320, 110, 36), z(180, 320, 100, 36));
    let mut t = Toile::nouvelle(600, 420, 1, [38, 40, 44]);
    t.aplat(plein, [90, 150, 255]);
    t.mot(70, 332, 64, [255, 255, 255]);
    t.contour(contour, [96, 98, 106]);
    t.mot(202, 332, 49, [232, 232, 235]);
    t.mot(50, 100, 90, [232, 232, 235]);
    let (d, o) = t.document();
    let image = analyse(&d, &o).unwrap();
    let mot = |cadre: [f32; 4]| MotLu {
        texte: "mot".into(),
        cadre,
        confiance: None,
    };
    let lue = |mots: &[[f32; 4]], cadre| LigneLue {
        texte: "mots".into(),
        cadre,
        mots: mots.iter().map(|c| mot(*c)).collect(),
    };
    let titre = [50., 100., 90., 12.];
    for boutons in [
        &[[46., 316., 116., 48.], [202., 328., 49., 36.]][..],
        &[
            [48., 318., 88., 42.],
            [146., 318., 14., 42.],
            [202., 332., 49., 12.],
        ],
    ] {
        let lignes = [lue(&[titre], titre), lue(boutons, [46., 316., 205., 48.])];
        let v = propositions(&d, &image, &lignes, &Style::default());
        let roles: Vec<_> = v.iter().map(|p| p.role).collect();
        assert_eq!(roles, [Role::Texte, Role::Bouton, Role::Bouton], "{v:?}");
        assert!(proches(v[1].cadre, plein, 5) && proches(v[2].cadre, contour, 5));
    }
}

/// Un bouton à simple trait, aux coins arrondis comme presque tous : son trait passe d'une
/// case à l'autre en diagonale, et reste d'un seul tenant.
#[test]
fn un_contour_aux_coins_arrondis_fait_un_seul_bouton() {
    let bouton = z(180, 320, 100, 36);
    let mut ecarts = vec![];
    for (nom, papier, teinte) in [
        ("clair", [255, 255, 255], [214, 217, 223]),
        ("sombre", [38, 40, 44], [70, 72, 80]),
    ] {
        for k in [1, 2] {
            let mut t = Toile::nouvelle(600, 420, k, papier);
            t.arrondi(bouton, 6, teinte);
            let (d, o) = t.document();
            let image = analyse(&d, &o).unwrap();
            let v = propositions(&d, &image, &[], &Style::default());
            if !matches!(&v[..], [p] if p.role == Role::Bouton
                && proches(p.cadre, fois(bouton, k), 5 * k))
            {
                ecarts.push(format!("{nom}, {k}× : {v:?}"));
            }
        }
    }
    assert!(ecarts.is_empty(), "{}", ecarts.join("\n"));
}

/// Une fenêtre au milieu d'une page assombrie : la page l'entoure sans l'avaler, et les
/// boutons de la fenêtre se trouvent.
#[test]
fn une_fenetre_au_dessus_d_une_page_assombrie_garde_ses_boutons() {
    let mut t = Toile::nouvelle(800, 500, 1, [96, 98, 104]);
    t.aplat(z(120, 60, 560, 380), [250, 250, 252]);
    let boutons = [z(160, 380, 120, 32), z(520, 380, 120, 32)];
    for b in boutons {
        t.aplat(b, [46, 118, 238]);
    }
    let (d, o) = t.document();
    let image = analyse(&d, &o).unwrap();
    let v = propositions(&d, &image, &[], &Style::default());
    for b in boutons {
        assert!(
            v.iter()
                .any(|p| p.role == Role::Bouton && proches(p.cadre, b, 5)),
            "{b:?} manque : {v:?}"
        );
    }
}

fn ligne(y: u32, mots: &[(u32, u32)]) -> LigneLue {
    let mots: Vec<_> = mots
        .iter()
        .map(|&(x, l)| MotLu {
            texte: "mot".into(),
            cadre: [x as f32, y as f32, l as f32, 12.],
            confiance: None,
        })
        .collect();
    let (x, dernier) = (mots[0].cadre[0], mots[mots.len() - 1].cadre);
    LigneLue {
        texte: "mots".into(),
        cadre: [x, y as f32, dernier[0] + dernier[2] - x, 12.],
        mots,
    }
}
fn page(l: u32, h: u32) -> (Document, ImageRvba) {
    let (d, o) = Toile::nouvelle(l, h, 1, [255, 255, 255]).document();
    let image = analyse(&d, &o).unwrap();
    (d, image)
}
fn cadres(d: &Document, image: &ImageRvba, lignes: &[LigneLue]) -> Vec<RectPx> {
    propositions(d, image, lignes, &Style::default())
        .into_iter()
        .map(|p| p.cadre)
        .collect()
}

#[test]
fn un_grand_blanc_separe_deux_colonnes_mais_pas_deux_mots() {
    let (d, image) = page(600, 400);
    let lignes = [ligne(200, &[(40, 50), (95, 30), (300, 70)])];
    assert_eq!(
        cadres(&d, &image, &lignes),
        [z(38, 198, 89, 16), z(298, 198, 74, 16)]
    );
}

#[test]
fn les_cellules_d_une_colonne_ne_disent_plus_la_longueur_de_ce_qu_elles_portent() {
    let (mut d, image) = page(600, 400);
    // Un numéro, puis un montant calé à droite sur x = 500, sur quatre rangées.
    let mut lignes: Vec<_> = [(56, 18), (87, 24), (47, 21), (70, 24)]
        .iter()
        .enumerate()
        .map(|(i, &(montant, numero))| {
            ligne(
                100 + 40 * i as u32,
                &[(40, numero), (500 - montant, montant)],
            )
        })
        .collect();
    // Un titre et un paragraphe au même bord gauche que les numéros gardent leur longueur.
    lignes.insert(0, ligne(60, &[(40, 210)]));
    lignes.push(ligne(300, &[(40, 260)]));
    let v = cadres(&d, &image, &lignes);
    assert_eq!((v[0].largeur, v[9].largeur), (214, 264), "{v:?}");
    let (numeros, montants): (Vec<RectPx>, Vec<RectPx>) =
        v[1..9].iter().copied().partition(|c| c.x < 100);
    assert!(
        numeros.iter().all(|c| (c.x, c.largeur) == (38, 28)),
        "{numeros:?}"
    );
    assert!(
        montants.iter().all(|c| (c.x, c.largeur) == (411, 91)),
        "{montants:?}"
    );
    // La largeur commune ne passe jamais sur un masque voisin.
    d.annotations.push(Annotation::Masque {
        zone: ZoneMasque::Rectangle(z(420, 170, 30, 30)),
        motif: GenreMasque::Aplat {
            couleur: Couleur::opaque(0, 0, 0),
        },
    });
    let v = cadres(&d, &image, &lignes);
    assert!(v.iter().all(|c| !touche(*c, z(420, 170, 30, 30))), "{v:?}");
    assert_eq!(v.len(), 10);
}

/// Trois formes d'une capture : une période, un bouton, une ligne plus bas.
const PERIODE: RectPx = RectPx {
    x: 206,
    y: 94,
    largeur: 78,
    hauteur: 20,
};
const EXPORTER: RectPx = RectPx {
    x: 840,
    y: 90,
    largeur: 130,
    hauteur: 40,
};
const LIGNE: RectPx = RectPx {
    x: 206,
    y: 200,
    largeur: 300,
    hauteur: 20,
};
fn vise(a: Annotation) -> ([bool; 3], usize) {
    let (mut d, _) = page(1000, 400);
    d.annotations.push(a);
    let v = viser(&d, &[PERIODE, EXPORTER, LIGNE]);
    (v.formes.try_into().unwrap(), v.sans_forme)
}
fn trace() -> crate::Trace {
    crate::Trace {
        couleur: Couleur::opaque(229, 72, 77),
        epaisseur: 4.,
    }
}
fn fleche(x: f32, y: f32) -> Annotation {
    Annotation::Fleche {
        de: Point::new(700., 40.),
        vers: Point::new(x, y),
        trace: trace(),
        ombre: false,
        milieu: None,
        double: false,
        profil: Default::default(),
    }
}

#[test]
fn une_fleche_qui_s_arrete_au_bord_vise_quand_meme() {
    assert_eq!(vise(fleche(900., 110.)), ([false, true, false], 0));
    assert_eq!(vise(fleche(834., 106.)), ([false, true, false], 0));
    // Loin de tout, elle ne vise aucune forme, et cela se dit.
    assert_eq!(vise(fleche(640., 300.)), ([false; 3], 1));
}

#[test]
fn un_encadrement_garde_tout_ce_qu_il_entoure_et_rien_de_ce_qu_il_frole() {
    let cadre = |zone| Annotation::Rectangle {
        zone,
        trace: Some(trace()),
        fond: None,
        ombre: false,
        rotation: 0.,
    };
    let autour = |x, y, largeur, hauteur| crate::Rect {
        x,
        y,
        largeur,
        hauteur,
    };
    assert_eq!(
        vise(cadre(autour(200., 86., 780., 48.))),
        ([true, true, false], 0)
    );
    // Le bas du cadre mord de 4 px sur la ligne : elle n'est pas visée pour autant.
    assert_eq!(
        vise(cadre(autour(200., 86., 120., 118.))),
        ([true, false, false], 0)
    );
    let loupe = Annotation::Loupe {
        zone: z(880, 96, 30, 20),
        centre: Point::new(600., 300.),
        grossissement: 2,
        forme: crate::Silhouette::Rectangle,
        trace: trace(),
        lien: Default::default(),
    };
    assert_eq!(vise(loupe), ([false, true, false], 0));
}

#[test]
fn une_etape_posee_au_coin_de_ce_qu_elle_numerote_le_vise() {
    let etape = |x, y| Annotation::Etape {
        numero: 1,
        centre: Point::new(x, y),
        taille: 36.,
        forme: crate::FormeEtape::Cercle,
        couleur: Couleur::opaque(229, 72, 77),
        ombre: false,
    };
    assert_eq!(vise(etape(820., 76.)), ([false, true, false], 0));
    assert_eq!(vise(etape(600., 340.)), ([false; 3], 1));
}

#[test]
fn changer_de_style_garde_ce_que_l_auteur_a_corrige() {
    let objet = |id: u64, role, forme, conserve| Objet {
        role,
        conserve,
        ..Objet::nouveau(id, z(10 * id as u32, 10, 8, 8), forme, 2)
    };
    let mut i = Illustration {
        objets: vec![
            objet(1, Role::Texte, Forme::Barre, false),
            // L'auteur a préféré un aplat, et a rendu son détail à un bouton.
            objet(2, Role::Texte, Forme::Aplat, false),
            objet(3, Role::Bouton, Forme::Arrondi, true),
            objet(4, Role::Entete, Forme::Barre, true),
            objet(5, Role::Entete, Forme::Barre, false),
            objet(6, Role::Manuel, Forme::Barre, false),
            objet(7, Role::Image, Forme::Image, false),
        ],
        approbation: Some("accord".into()),
        ..Default::default()
    };
    let style = Style {
        forme_texte: Forme::Disque,
        forme_bouton: Forme::Plus,
        garder_entetes: false,
        ..Default::default()
    };
    i.restyler(&style);
    let etats: Vec<_> = i.objets.iter().map(|o| (o.forme, o.conserve)).collect();
    assert_eq!(
        etats,
        [
            (Forme::Disque, false),
            (Forme::Aplat, false),
            (Forme::Plus, true),
            (Forme::Disque, false),
            (Forme::Disque, false),
            (Forme::Barre, false),
            (Forme::Image, false),
        ]
    );
    assert_eq!(i.style, style);
    assert_eq!(i.approbation, None);
}

#[test]
fn les_variantes_d_une_capture_rendent_leur_illustration_commune() {
    let objet = |id: u64, conserve| Objet {
        conserve,
        ..Objet::nouveau(id, z(10 * id as u32, 10, 8, 8), Forme::Barre, 2)
    };
    let variante = |objets: Vec<Objet>| Illustration {
        objets,
        autonome: true,
        approbation: Some("accord".into()),
        ..Default::default()
    };
    // Chaque étape rend son détail à sa cible ; la deuxième a déplacé une forme, la troisième
    // en a ajouté une ; toutes gardent l'en-tête.
    let mut deplacee = objet(4, false);
    deplacee.cadre.x += 3;
    let a = variante(vec![
        objet(1, true),
        objet(2, true),
        objet(3, false),
        objet(4, false),
    ]);
    let mut b = variante(vec![
        objet(1, true),
        objet(2, false),
        objet(3, true),
        deplacee,
    ]);
    b.style.detail = 1;
    let c = variante(vec![
        objet(1, true),
        objet(2, false),
        objet(3, false),
        objet(4, false),
        objet(5, false),
    ]);
    let commune = super::commune(&[a.clone(), b.clone(), c.clone()]).unwrap();
    assert_eq!(
        commune.objets,
        [objet(1, true), objet(2, false), objet(3, false)]
    );
    assert!(commune.autonome);
    assert_eq!(commune.approbation, None);
    assert_eq!(super::commune(&[b, c, a.clone()]), Some(commune));
    // Une seule variante n'a rien de commun avec personne.
    assert_eq!(super::commune(&[a]), None);
}

/// Une ligne lue dont on donne les mots : leur place et ce qu'ils disent.
fn dite(y: u32, mots: &[(u32, u32, &str)]) -> LigneLue {
    let places: Vec<_> = mots.iter().map(|&(x, l, _)| (x, l)).collect();
    let mut lue = ligne(y, &places);
    for (m, (_, _, texte)) in lue.mots.iter_mut().zip(mots) {
        m.texte = (*texte).into();
    }
    lue
}
fn entetes(lignes: &[LigneLue]) -> Vec<(u32, u32)> {
    let (d, image) = page(1000, 560);
    propositions(&d, &image, lignes, &Style::default())
        .iter()
        .filter(|o| o.role == Role::Entete)
        .map(|o| (o.cadre.x + 2, o.cadre.y + 2))
        .collect()
}

/// Un tableau de factures sous le titre de sa page, avec un menu à gauche : ses titres de
/// colonnes sont des en-têtes, comme le titre de la page.
#[test]
fn les_titres_des_colonnes_d_un_tableau_sont_des_en_tetes() {
    let factures = [
        ("1041", "Atelier", "12/07/2026", "240,00"),
        ("1042", "Imprimerie", "13/07/2026", "86,50"),
        ("1043", "Vert", "14/07/2026", "904,10"),
        ("1044", "Garage", "15/07/2026", "430,00"),
    ];
    let mut lignes = vec![
        dite(30, &[(212, 105, "Factures")]),
        dite(93, &[(24, 50, "Accueil")]),
        dite(104, &[(222, 28, "Juin"), (257, 34, "2026")]),
        dite(137, &[(25, 65, "Factures")]),
        dite(
            162,
            &[
                (211, 55, "Numéro"),
                (331, 41, "Client"),
                (601, 69, "Échéance"),
                (781, 57, "Montant"),
            ],
        ),
        dite(181, &[(25, 47, "Clients")]),
        dite(225, &[(25, 63, "Rapports")]),
    ];
    for (i, (numero, client, date, montant)) in factures.into_iter().enumerate() {
        lignes.push(dite(
            205 + 52 * i as u32,
            &[
                (211, 34, numero),
                (331, 60, client),
                (601, 78, date),
                (781, 47, montant),
            ],
        ));
    }
    assert_eq!(
        entetes(&lignes),
        [(212, 30), (211, 162), (331, 162), (601, 162), (781, 162)]
    );
    // Mot à mot, un titre de deux mots reste entier.
    let mut fins = lignes.clone();
    fins[4].mots[3].cadre[2] = 40.;
    let mut limite = fins[4].mots[3].clone();
    limite.cadre = [826., 162., 40., 12.];
    fins[4].mots.push(limite);
    let (d, image) = page(1000, 560);
    let style = Style {
        detail: 3,
        ..Default::default()
    };
    let v = propositions(&d, &image, &fins, &style);
    let rangee = v
        .iter()
        .filter(|o| o.cadre.y == 160 && o.role == Role::Entete);
    assert_eq!(rangee.count(), 5, "{v:?}");
    // Sans titres, la première rangée est une facture comme les autres : elle se simplifie.
    lignes.remove(4);
    assert_eq!(entetes(&lignes), [(212, 30)]);
}

/// Un formulaire n'a pas de titres : sa première ligne est une valeur, un nom peut-être. Que
/// d'autres valeurs portent des chiffres n'y change rien.
#[test]
fn la_premiere_ligne_d_un_formulaire_n_est_pas_un_en_tete() {
    let lignes: Vec<_> = [
        ("Nom", "Dupont"),
        ("Code", "4210"),
        ("Client", "8812"),
        ("Poste", "17"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (nom, valeur))| dite(120 + 40 * i as u32, &[(60, 50, nom), (240, 60, valeur)]))
    .collect();
    assert_eq!(entetes(&lignes), []);
}

/// Un tableau de mots n'a pas de chiffres pour trahir ses titres : leur encre ou leur fond le
/// fait, en clair comme en sombre.
#[test]
fn les_titres_d_un_tableau_de_mots_se_lisent_a_leur_encre_ou_a_leur_fond() {
    let ([noir, gris, blanc], bande) = ([[32, 38, 52], [128, 136, 150], [255; 3]], [226, 231, 240]);
    for (cas, papier, titre, fond, texte, attendus) in [
        ("encre", blanc, gris, blanc, noir, 2),
        ("fond", blanc, noir, bande, noir, 2),
        (
            "sombre",
            [28, 30, 36],
            [150, 154, 164],
            [28, 30, 36],
            [236; 3],
            2,
        ),
        ("sans titre", blanc, noir, blanc, noir, 0),
    ] {
        let mut t = Toile::nouvelle(1000, 560, 1, papier);
        t.aplat(z(40, 154, 600, 28), fond);
        let mut lignes = vec![];
        for i in 0..4 {
            let y = 162 + 40 * i;
            for x in [60, 300] {
                t.mot(x, y, 60, if i == 0 { titre } else { texte });
            }
            lignes.push(dite(y, &[(60, 60, "Vert"), (300, 60, "Namur")]));
        }
        let (d, o) = t.document();
        let image = analyse(&d, &o).unwrap();
        for detail in 1..=3 {
            let style = Style {
                detail,
                ..Default::default()
            };
            let v = propositions(&d, &image, &lignes, &style);
            let n = v.iter().filter(|o| o.role == Role::Entete).count();
            assert_eq!(n, attendus, "{cas}, détail {detail} : {v:?}");
        }
    }
}

/// Sur papier uni, la capture ne montre plus ce que l'étape garde : sa forme le représente,
/// sans quoi l'annotation désigne du vide. Un masque l'écarte toujours en entier.
#[test]
fn le_papier_uni_represente_ce_que_l_etape_garde() {
    let (mut d, _) = page(200, 120);
    let gardee = |id, cadre| Objet {
        conserve: true,
        ..Objet::nouveau(id, cadre, Forme::Aplat, 4)
    };
    d.annotations.push(Annotation::Masque {
        zone: ZoneMasque::Rectangle(z(100, 60, 40, 40)),
        motif: GenreMasque::Aplat {
            couleur: Couleur::opaque(0, 0, 0),
        },
    });
    let mut i = Illustration {
        objets: vec![gardee(1, z(20, 20, 60, 20)), gardee(2, z(130, 70, 60, 20))],
        autonome: true,
        ..Default::default()
    };
    i.valider(&d).unwrap();
    let accent = i.style.palette[4].to_string();
    d.illustration = Some(i);
    let dessin = svg(&d).unwrap();
    assert_eq!(dessin.matches(&accent).count(), 1, "{dessin}");
    assert!(dessin.contains(r#"x="20" y="20" width="60""#), "{dessin}");
}

/// Un moteur de lecture manque le blanc sur une couleur et le gris sur du sombre. On sait où
/// regarder de nouveau : un bouton entier, des mots voisins ensemble, et rien là où il a lu.
#[test]
fn ce_qui_n_a_pas_ete_lu_se_retrouve_a_sa_silhouette() {
    for (papier, encre) in [([255; 3], [32, 38, 52]), ([28, 30, 36], [150, 154, 164])] {
        for k in [1, 2] {
            let mut t = Toile::nouvelle(600, 300, k, papier);
            t.aplat(z(400, 40, 120, 40), [37, 99, 235]);
            t.mot(430, 54, 60, [255; 3]);
            for (x, l) in [(40, 40), (86, 34), (300, 60)] {
                t.mot(x, 200, l, encre);
            }
            let (d, o) = t.document();
            let image = analyse(&d, &o).unwrap();
            let k = k as f32;
            let mut lue = dite(200, &[(300, 60, "Namur")]);
            for c in [&mut lue.cadre, &mut lue.mots[0].cadre] {
                *c = c.map(|v| v * k);
            }
            let v = non_lus(&image, &[lue]);
            assert_eq!(v.len(), 2, "{v:?}");
            let couvre = |r: RectPx, x: f32, y: f32| dans(r, Point::new(x * k, y * k));
            assert!(couvre(v[0], 431., 60.) && couvre(v[0], 489., 60.), "{v:?}");
            assert!(couvre(v[1], 41., 205.) && couvre(v[1], 119., 205.), "{v:?}");
            assert!(!couvre(v[1], 300., 205.), "{v:?}");
        }
    }
}
