//! Critères 123.3, 123.4 et 124.3 : un composant part avec son bord, et ce qu'il recouvre en
//! arrivant se signale.
use super::*;
use crate::Densite;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

pub(super) type Teinte = [u8; 3];
pub(super) const PAGE: Teinte = [245, 247, 251];
pub(super) const BLANC: Teinte = [255, 255, 255];
pub(super) const GRIS: Teinte = [138, 148, 166];
pub(super) const ENCRE: Teinte = [28, 36, 48];

/// Une page dessinée en points, avec le lissage d'une vraie interface.
pub(super) struct Page {
    k: f32,
    toile: Pixmap,
}
impl Page {
    pub(super) fn nouvelle(l: u32, h: u32, k: u32, fond: Teinte) -> Self {
        let mut toile = Pixmap::new(l * k, h * k).unwrap();
        toile.fill(tiny_skia::Color::from_rgba8(fond[0], fond[1], fond[2], 255));
        Self { k: k as f32, toile }
    }
    fn remplir(&mut self, chemin: &Path, peinture: Paint, k: f32) {
        let t = Transform::from_scale(k, k);
        self.toile
            .fill_path(chemin, &peinture, FillRule::Winding, t, None);
    }
    fn arrondi(z: RectPx, retrait: f32, rayon: f32) -> Path {
        let (x0, y0) = (z.x as f32 + retrait, z.y as f32 + retrait);
        let (x1, y1) = (
            (z.x + z.largeur) as f32 - retrait,
            (z.y + z.hauteur) as f32 - retrait,
        );
        let r = (rayon - retrait).max(0.);
        let c = r * 0.448;
        let mut p = PathBuilder::new();
        p.move_to(x0 + r, y0);
        p.line_to(x1 - r, y0);
        p.cubic_to(x1 - c, y0, x1, y0 + c, x1, y0 + r);
        p.line_to(x1, y1 - r);
        p.cubic_to(x1, y1 - c, x1 - c, y1, x1 - r, y1);
        p.line_to(x0 + r, y1);
        p.cubic_to(x0 + c, y1, x0, y1 - c, x0, y1 - r);
        p.line_to(x0, y0 + r);
        p.cubic_to(x0, y0 + c, x0 + c, y0, x0 + r, y0);
        p.close();
        p.finish().unwrap()
    }
    fn uni([r, v, b]: Teinte) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8(r, v, b, 255);
        p
    }
    pub(super) fn plaque(&mut self, z: RectPx, rayon: f32, c: Teinte) -> &mut Self {
        self.remplir(&Self::arrondi(z, 0., rayon), Self::uni(c), self.k);
        self
    }
    /// Un bouton à bord : le trait, puis l'intérieur.
    pub(super) fn bouton(&mut self, z: RectPx, rayon: f32, trait_: (f32, Teinte), c: Teinte) {
        self.plaque(z, rayon, trait_.1);
        self.remplir(&Self::arrondi(z, trait_.0, rayon), Self::uni(c), self.k);
    }
    pub(super) fn disque(&mut self, x: f32, y: f32, rayon: f32, c: Teinte) {
        let p = PathBuilder::from_circle(x, y, rayon).unwrap();
        self.remplir(&p, Self::uni(c), self.k);
    }
    /// Un texte, par le coin de sa ligne.
    pub(super) fn texte(&mut self, texte: &str, x: f32, y: f32, taille: f32, c: Teinte) {
        let k = self.k;
        let p = crate::texte::mettre_en_page(texte, Graisse::Normale)
            .unwrap()
            .chemin(crate::Point::new(x * k, y * k), taille * k)
            .unwrap()
            .unwrap();
        self.remplir(&p, Self::uni(c), 1.);
    }
    /// Chaque pixel de `z` reprend `teinte`, qui reçoit sa place.
    pub(super) fn nuancer(&mut self, z: RectPx, teinte: impl Fn(Teinte, u32, u32) -> Teinte) {
        let (l, k) = (self.toile.width(), self.k as u32);
        let octets = self.toile.data_mut();
        for y in z.y * k..(z.y + z.hauteur) * k {
            for x in z.x * k..(z.x + z.largeur) * k {
                let i = 4 * (y * l + x) as usize;
                let c = teinte([octets[i], octets[i + 1], octets[i + 2]], x, y);
                octets[i..i + 3].copy_from_slice(&c);
            }
        }
    }
    pub(super) fn scene(self, masque: Option<RectPx>) -> Scene {
        let (l, h) = (self.toile.width(), self.toile.height());
        let image = ImageRvba::new(l, h, self.toile.take())
            .unwrap()
            .avec_densite(Densite::depuis_ppp(72. * f64::from(self.k)));
        charger(image, masque)
    }
}
pub(super) fn fois(z: RectPx, k: u32) -> RectPx {
    zone(z.x * k, z.y * k, z.largeur * k, z.hauteur * k)
}
pub(super) fn deplacer(source: RectPx, x: u32, y: u32) -> Operation {
    let mut o = Operation::nouvelle(Action::Deplacer, source);
    (o.destination.x, o.destination.y) = (x, y);
    o
}
pub(super) fn etat(operations: Vec<Operation>) -> EtatPrive {
    EtatPrive {
        operations,
        ..Default::default()
    }
}

/// La détection compte en cases de quatre points. Où qu'un bouton tombe sur elles, son cadre
/// est le sien, au pixel : déplacé, il ne laisse rien et n'emporte rien d'autre.
#[test]
fn un_bouton_a_bord_fin_part_en_entier_ou_qu_il_tombe() {
    let mut ecarts = vec![];
    // Seize places à 1×, où un trait d'un pixel se perd ; quatre suffisent ailleurs.
    let places = (0..16)
        .map(|d| (1, 1., [d % 4, d / 4]))
        .chain((0..4).flat_map(|d| [(1, 2., [d, d]), (2, 1., [d, 3 - d])]));
    let places: Vec<_> = places.collect();
    for (nom, papier, interieur, bord, encre) in [
        ("clair", PAGE, BLANC, GRIS, ENCRE),
        ("blanc sur blanc", BLANC, BLANC, [214, 217, 223], ENCRE),
        ("sombre", [38, 40, 44], [38, 40, 44], [70, 72, 80], BLANC),
    ] {
        for &(k, epaisseur, [dx, dy]) in &places {
            let b = zone(20 + dx, 16 + dy, 110, 38);
            let mut p = Page::nouvelle(150, 120, k, papier);
            p.bouton(b, 6., (epaisseur, bord), interieur);
            p.texte("Archiver", b.x as f32 + 26., b.y as f32 + 9., 16., encre);
            let s = p.scene(None);
            let vrai = fois(b, k);
            let trouves: Vec<_> = s.composants().iter().map(|c| c.cadre).collect();
            if trouves != [vrai] {
                ecarts.push(format!("{nom} {k}× {epaisseur} px : {vrai:?} {trouves:?}"));
                continue;
            }
            let e = etat(vec![deplacer(vrai, vrai.x, vrai.y + 48 * k)]);
            let (avant, apres) = (s.observee().unwrap(), s.rendre(&e, false).unwrap());
            for y in 0..vrai.hauteur {
                for x in 0..vrai.largeur {
                    let (x, y) = (vrai.x + x, vrai.y + y);
                    let page = [papier[0], papier[1], papier[2], 255];
                    assert_eq!(apres.pixel(x, y), page, "{nom} {k}× reste en {x}, {y}");
                    assert_eq!(apres.pixel(x, y + 48 * k), avant.pixel(x, y));
                }
            }
        }
    }
    assert!(ecarts.is_empty(), "{}\n{}", ecarts.len(), ecarts.join("\n"));
}

/// Un cadre ne se recale que sur ce qui se lit : ni sur un voisin, ni sous un masque.
#[test]
fn le_cadre_s_arrete_au_voisin_au_degrade_et_au_masque() {
    let (a, b) = (zone(21, 17, 60, 30), zone(87, 17, 60, 30));
    let mut p = Page::nouvelle(170, 70, 1, PAGE);
    p.nuancer(zone(0, 0, 170, 70), |c, x, _| {
        [c[0] - (x / 3) as u8, c[1], c[2]]
    });
    p.bouton(a, 6., (1., GRIS), BLANC);
    p.bouton(b, 6., (1., GRIS), BLANC);
    let s = p.scene(None);
    assert_eq!(s.caler(zone(24, 16, 56, 32)), a, "manque son bord gauche");
    assert_eq!(s.caler(zone(84, 16, 64, 32)), b, "emporte un peu de page");
    // Rien à quoi se tenir : le cadre reste celui qu'on a donné.
    let vide = zone(30, 52, 40, 12);
    assert_eq!(s.caler(vide), vide);

    let mut p = Page::nouvelle(170, 70, 1, PAGE);
    p.bouton(a, 6., (1., GRIS), BLANC);
    let secret = zone(18, 17, 4, 30);
    let s = p.scene(Some(secret));
    let cale = s.caler(zone(24, 16, 56, 32));
    assert!(s.libre(cale), "{cale:?} touche le masque");
}

/// La page de l'essai : une carte, trois boutons, un bouton à icône, un champ et deux lignes.
pub(super) const CARTE: RectPx = zone(20, 90, 250, 160);
pub(super) const DANS_LA_CARTE: RectPx = zone(40, 200, 90, 32);
pub(super) const MODIFIER: RectPx = zone(20, 20, 120, 40);
pub(super) const ARCHIVER: RectPx = zone(180, 30, 120, 40);
pub(super) const EXPORTER: RectPx = zone(300, 200, 170, 40);
pub(super) fn ecran(masque: Option<RectPx>) -> Scene {
    let mut p = Page::nouvelle(500, 300, 1, BLANC);
    p.plaque(CARTE, 10., [223, 230, 243]);
    p.texte("Livraison du jeudi", 40., 104., 18., ENCRE);
    p.texte("Trois colis", 40., 140., 16., ENCRE);
    p.texte("Avant dix heures", 40., 164., 16., ENCRE);
    p.plaque(DANS_LA_CARTE, 6., [37, 99, 235]);
    p.texte("Ouvrir", 60., 206., 16., BLANC);
    for (b, t, x) in [(MODIFIER, "Modifier", 50.), (ARCHIVER, "Archiver", 210.)] {
        p.plaque(b, 8., [214, 226, 250]);
        p.texte(t, x, b.y as f32 + 10., 17., ENCRE);
    }
    p.plaque(EXPORTER, 8., [205, 238, 218]);
    p.disque(324., 220., 12., [31, 111, 74]);
    p.texte("Exporter", 348., 210., 17., ENCRE);
    p.scene(masque)
}
fn recouvre(s: &Scene, o: Operation) -> bool {
    let e = etat(vec![o]);
    let refus: Vec<_> = s.apercu(&e).unwrap().1;
    let mut p = Projet::nouveau(s.document());
    p.variantes[0].modifier(e.clone());
    let valide = p.valider(0, s);
    // Ce qui se signale est ce qui retient la validation, et rien d'autre ici.
    match refus[..] {
        [] => assert_eq!(valide, Ok(()), "{:?}", e.operations),
        [(0, Refus::Recouvrement)] => assert_eq!(valide, Err(Refus::Recouvrement)),
        _ => panic!("{refus:?}"),
    }
    // La décision de l'auteur lève l'alerte, comme entre deux retouches.
    let mut e = e;
    e.operations[0].superposer = true;
    assert_eq!(s.apercu(&e).unwrap().1, []);
    p.variantes[0].modifier(e);
    assert_eq!(p.valider(0, s), Ok(()));
    !refus.is_empty()
}

#[test]
fn une_retouche_posee_sur_un_element_reste_en_place_se_signale() {
    let s = ecran(None);
    let copie = |source, x, y| Operation {
        action: Action::Dupliquer,
        ..deplacer(source, x, y)
    };
    let mut long = Operation::nouvelle(Action::Libelle, zone(50, 30, 66, 20));
    long.texte = "Modifier les coordonnées".into();
    long.taille = 17;
    long.destination = zone(50, 30, 220, 22);
    for (nom, o) in [
        ("à moitié sur le voisin", deplacer(EXPORTER, 100, 45)),
        ("tout entier sur lui", deplacer(MODIFIER, 180, 30)),
        ("sur une ligne de texte", deplacer(EXPORTER, 60, 150)),
        (
            "à cheval sur le bouton de la carte",
            deplacer(MODIFIER, 90, 215),
        ),
        (
            "dans le bouton, sur son texte",
            deplacer(zone(311, 207, 26, 26), 220, 38),
        ),
        ("la copie sur son modèle", copie(EXPORTER, 312, 212)),
        (
            "l’icône sur le texte de son bouton",
            deplacer(zone(311, 207, 26, 26), 360, 208),
        ),
        ("le libellé allongé sur le voisin", long),
    ] {
        assert!(recouvre(&s, o), "{nom}");
    }
}

#[test]
fn ce_qui_se_pose_dans_un_cadre_ou_sur_son_ancienne_place_ne_se_signale_pas() {
    let s = ecran(None);
    let mut court = Operation::nouvelle(Action::Libelle, zone(50, 30, 66, 20));
    court.texte = "Éditer".into();
    court.taille = 17;
    court.destination = zone(46, 29, 80, 24);
    // Le bouton s'élargit avec son texte : son propre bord droit n'est pas un voisin.
    let mut large = Operation::nouvelle(Action::Libelle, zone(342, 200, 128, 40));
    large.texte = "Exporter la liste".into();
    large.taille = 17;
    large.fond = Some(Couleur::opaque(205, 238, 218));
    large.destination = zone(342, 200, 150, 40);
    for (nom, o) in [
        ("sur la page", deplacer(EXPORTER, 300, 120)),
        ("dans la carte", deplacer(ARCHIVER, 145, 190)),
        ("sur sa propre place", deplacer(EXPORTER, 306, 206)),
        (
            "dans la carte, un peu plus loin",
            deplacer(DANS_LA_CARTE, 60, 206),
        ),
        (
            "l’icône dans son bouton",
            deplacer(zone(311, 207, 26, 26), 306, 207),
        ),
        (
            "l’icône dans un autre, à côté du texte",
            deplacer(zone(311, 207, 26, 26), 184, 37),
        ),
        ("le libellé dans son bouton", court),
        ("le libellé qui élargit son bouton", large),
    ] {
        assert!(!recouvre(&s, o), "{nom}");
    }
    // Un voisin parti ailleurs, ou effacé, ne gêne plus.
    let e = etat(vec![
        Operation::nouvelle(Action::Effacer, ARCHIVER),
        Operation {
            superposer: true,
            ..deplacer(EXPORTER, 170, 30)
        },
    ]);
    assert_eq!(s.recouvre(&e, 1), None);
}
