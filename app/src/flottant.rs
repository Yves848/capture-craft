//! Les contrôles flottants (issue #83, ADR 0058) : ceux qu'on a sous la main pendant qu'on
//! capture et qu'on annote — la barre de l'éditeur, son état, la barre de la sélection.
//!
//! Leur forme est la même sous les trois systèmes (issue #87, ADR 0065) : un panneau de nuit,
//! celui de RelyoHub, se pose sur la toile ou sur l'écran figé, et porte des tuiles sans contour,
//! chacune à peine teintée de la couleur de son outil. L'icône, une image d'objet en volume
//! ([`images`], ADR 0063), fait le reste. Une seule action est pleine, en bleu, et s'écrit en
//! toutes lettres. La bibliothèque, l'accueil et les réglages prennent ces tuiles (ADR 0066).

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shadow, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
    WidgetInfo, epaint::RectShape,
};

use crate::apparence::{self, Jetons, melange};
use crate::composants;
use crate::icones::{self, Icone, images};

/// Le côté d'un bouton d'icône.
pub const COTE: f32 = 38.0;
/// Le côté de son icône.
pub const ICONE: f32 = 26.0;
/// Le côté du dessin d'un réglage, au trait.
const REGLAGE: f32 = 21.0;
pub const ARRONDI: u8 = 10;
/// Entre deux boutons d'un même groupe.
pub const ECART: f32 = 5.0;
/// Entre deux groupes, leur filet au milieu.
pub const ENTRE_GROUPES: f32 = 15.0;
/// Ce qu'un menu ajoute à un bouton : son chevron.
const CHEVRON: f32 = 10.0;
/// Ce que le panneau et l'état laissent entre eux et les bords de la fenêtre.
pub const MARGE: f32 = 12.0;
/// Le panneau : l'air autour de ses tuiles, ses coins, et l'écart de ses deux rangées, un filet
/// au milieu.
pub const AIR_DU_PANNEAU: f32 = 8.0;
pub const ARRONDI_DU_PANNEAU: u8 = 15;
pub const ENTRE_RANGEES: f32 = 13.0;
/// Le panneau d'une rangée, et celui de deux.
pub const HAUTEUR_D_UNE_RANGEE: f32 = COTE + 2.0 * AIR_DU_PANNEAU;
pub const HAUTEUR_DU_PANNEAU: f32 = HAUTEUR_D_UNE_RANGEE + ENTRE_RANGEES + COTE;
/// Le haut de l'éditeur, où se tient le panneau, son ombre comprise.
pub const HAUTEUR_OUTILS: f32 = HAUTEUR_DU_PANNEAU + 2.0 * 9.0;
/// La pastille de l'état, et la rangée où elle se tient.
pub const HAUTEUR_PASTILLE: f32 = 30.0;
pub const HAUTEUR_ETAT: f32 = 50.0;
pub const ARRONDI_PASTILLE: u8 = 10;
/// Le côté d'une poignée, et l'écart entre son centre et le bord qu'elle tire.
pub const POIGNEE: f32 = 12.0;
pub const RETRAIT_DE_LA_POIGNEE: f32 = 7.0;
/// Entre une zone et les contrôles qui se tiennent contre elle : ses poignées, et un peu d'air.
pub const ECART_DE_LA_ZONE: f32 = RETRAIT_DE_LA_POIGNEE + POIGNEE;

// --- La place, sur l'écran figé ----------------------------------------------------------------

/// Où se tient une barre de `taille` qui sert `zone` (issue #87) : contre elle et centrée sur
/// elle, dessous, ou dessus si le bas manque. `utile` est ce que la barre peut occuper de
/// l'écran. Une zone qui tient toute la hauteur a forcément la barre sur elle : en haut. Sans
/// zone — vide, ou pas encore connue —, en haut aussi, au milieu.
pub fn contre_la_zone(utile: Rect, zone: Rect, taille: Vec2) -> Rect {
    let taille = Vec2::new(taille.x.min(utile.width()), taille.y);
    let (centre, y) = if zone.is_finite() && zone.is_positive() {
        let dessous = zone.bottom() + ECART_DE_LA_ZONE;
        let dessus = zone.top() - ECART_DE_LA_ZONE - taille.y;
        let y = if dessous + taille.y <= utile.bottom() {
            dessous.max(utile.top())
        } else if dessus >= utile.top() {
            dessus
        } else {
            utile.top()
        };
        (zone.center().x, y)
    } else {
        (utile.center().x, utile.top())
    };
    let gauche = (centre - taille.x / 2.0)
        .min(utile.right() - taille.x)
        .max(utile.left());
    Rect::from_min_size(egui::pos2(gauche, y), taille)
}

/// Où se tient la pastille de texte, de `taille`, au milieu de l'écran : en bas de `utile`, ou
/// en haut, du côté que ni la barre ni la zone ne prennent. La zone cède la première : la
/// pastille s'efface devant le geste, la barre non.
pub fn place_de_la_pastille(utile: Rect, barre: Rect, zone: Rect, taille: Vec2) -> Rect {
    let x = utile.center().x - taille.x / 2.0;
    let en = |y: f32| Rect::from_min_size(egui::pos2(x, y), taille);
    let cotes = [en(utile.bottom() - taille.y), en(utile.top())];
    let libre_de = |r: Rect, de: Rect| !r.intersects(de.expand(4.0));
    cotes
        .into_iter()
        .find(|r| libre_de(*r, barre) && libre_de(*r, zone))
        .or_else(|| cotes.into_iter().find(|r| libre_de(*r, barre)))
        .unwrap_or(cotes[0])
}

// --- Les teintes ---------------------------------------------------------------------------

/// Le panneau de RelyoHub : un dégradé de haut en bas. Son bord est plus clair que là-bas : il
/// doit se voir aussi sur un écran noir.
const PANNEAU: [Color32; 2] = [Jetons::NUIT.chrome, Jetons::NUIT.toile];
const BORD: Color32 = Jetons::NUIT.bord;
/// Les filets qui séparent des groupes.
const FILET: Color32 = Jetons::NUIT.filet;
/// Son seul bouton plein, en dégradé lui aussi.
const PRINCIPAL: [Color32; 2] = [
    Color32::from_rgb(0x24, 0x8c, 0xff),
    Color32::from_rgb(0x08, 0x66, 0xed),
];
/// Ce qui est choisi : un fond bleu, et un bord clair.
const CHOISI: Color32 = Jetons::NUIT.choisi;
const BORD_DU_CHOISI: Color32 = Jetons::NUIT.bord_du_choisi;

/// Où en est un bouton.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Etat {
    /// L'outil en main, le mode en cours.
    pub choisi: bool,
    pub eteint: bool,
    /// L'avancement du survol et de l'enfoncement, de 0 à 1.
    pub survol: f32,
    pub presse: f32,
}

/// Le fond d'un contrôle, son bord s'il en a un, et son encre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teinte {
    pub fond: Color32,
    pub bord: Stroke,
    pub encre: Color32,
}

/// Une tuile : le panneau, à peine teinté de `couleur` — de blanc pour un réglage, qui n'en a
/// pas —, et sans contour. L'outil en main seul a un bord, sur un fond bleu : il se voit aussi
/// sans distinguer les couleurs.
pub fn teinte(couleur: Option<Color32>, e: Etat) -> Teinte {
    let j = Jetons::NUIT;
    let elan = 0.08 * e.survol + 0.06 * e.presse;
    if e.choisi && !e.eteint {
        return Teinte {
            fond: melange(j.chrome, CHOISI, 0.45 + elan),
            bord: Stroke::new(1.5, BORD_DU_CHOISI),
            encre: j.texte,
        };
    }
    let (couleur, part) = couleur.map_or((Color32::WHITE, 0.07), |c| (c, 0.16));
    let (part, encre) = if e.eteint {
        (part / 2.5, j.texte_eteint)
    } else {
        (part + elan, j.texte)
    };
    Teinte {
        fond: melange(j.chrome, couleur, part),
        bord: Stroke::NONE,
        encre,
    }
}

// --- La matière ------------------------------------------------------------------------------

/// Un cadre peint d'un dégradé, du haut vers le bas. Une texture de deux pixels, l'un sur
/// l'autre, que la carte graphique mêle : ainsi les coins s'arrondissent et s'adoucissent comme
/// ceux d'un cadre uni, ce qu'un maillage ne ferait pas. Sans bord : le moteur ne trace pas un
/// trait dans un cadre peint d'une texture, il panique.
fn degrade(ctx: &egui::Context, cadre: Rect, rayon: u8, couleurs: [Color32; 2]) -> Shape {
    let id = Id::unique(("degrade", couleurs));
    let gardee: Option<TextureHandle> = ctx.data(|d| d.get_temp(id));
    let texture = gardee.unwrap_or_else(|| {
        let image = ColorImage::new([1, 2], couleurs.to_vec());
        let texture = ctx.load_texture("degrade", image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    // Du milieu d'un pixel à celui de l'autre : au-delà, il n'y a plus de mélange.
    let uv = Rect::from_min_max(egui::pos2(0.0, 0.25), egui::pos2(1.0, 0.75));
    let coins = CornerRadius::same(rayon);
    RectShape::filled(cadre, coins, Color32::WHITE)
        .with_texture(texture.id(), uv)
        .into()
}

/// Pose le panneau où se tiennent des tuiles. `sur_l_ecran` : sur l'écran figé, une grande ombre
/// le soulève ; sur la toile de l'éditeur, où la rangée la couperait, une courte suffit.
pub fn poser_le_panneau(peintre: &Painter, cadre: Rect, rayon: u8, sur_l_ecran: bool) {
    peintre.add(forme_du_panneau(peintre.ctx(), cadre, rayon, sur_l_ecran));
}

pub fn forme_du_panneau(ctx: &egui::Context, cadre: Rect, rayon: u8, sur_l_ecran: bool) -> Shape {
    let ombre = |offset, blur, noir| {
        let ombre = Shadow {
            offset,
            blur,
            spread: 0,
            color: Color32::from_black_alpha(noir),
        };
        Shape::from(ombre.as_shape(cadre, CornerRadius::same(rayon)))
    };
    let mut formes = Vec::with_capacity(3);
    if sur_l_ecran {
        formes.push(ombre([0, 14], 44, 150));
    }
    formes.push(ombre([0, 2], 12, 90));
    formes.push(degrade(ctx, cadre, rayon, PANNEAU));
    let (coins, bord) = (CornerRadius::same(rayon), Stroke::new(1.0, BORD));
    formes.push(Shape::rect_stroke(cadre, coins, bord, StrokeKind::Inside));
    Shape::Vec(formes)
}

/// Pose le fond de l'action principale : plein, en dégradé bleu.
fn poser_le_principal(peintre: &Painter, cadre: Rect, e: Etat) {
    if e.eteint {
        poser(peintre, cadre, ARRONDI, &teinte(None, e));
        return;
    }
    poser_le_plein(peintre, cadre, ARRONDI, e.survol, e.presse);
}

/// Le bleu d'une action principale, dans `cadre` : celle d'un panneau, ou le bouton par défaut
/// d'un dialogue.
pub fn poser_le_plein(peintre: &Painter, cadre: Rect, rayon: u8, survol: f32, presse: f32) {
    peintre.add(degrade(peintre.ctx(), cadre, rayon, PRINCIPAL));
    let voile = |couleur: Color32, t: f32| {
        if t > 0.0 {
            let coins = CornerRadius::same(rayon);
            peintre.rect_filled(cadre, coins, couleur.gamma_multiply(t));
        }
    };
    voile(Color32::from_white_alpha(28), survol);
    voile(Color32::from_black_alpha(60), presse);
}

/// Peint l'icône d'un bouton : son image ou, pour un réglage, son dessin au trait, de l'encre
/// du bouton.
fn peindre(peintre: &Painter, carre: Rect, icone: Icone, t: &Teinte, e: Etat) {
    if images::existe(icone) {
        images::dessiner(peintre, carre, icone, e.eteint, e.survol);
    } else {
        let cote = carre.width() * REGLAGE / ICONE;
        let carre = Rect::from_center_size(carre.center(), Vec2::splat(cote));
        icones::dessiner(peintre, carre, icone, t.encre, t.fond, e.survol);
    }
}

/// La tuile d'une icône devant ce qu'elle nomme : une rubrique, un projet, une action. Ce n'est
/// pas un bouton ; la rangée qui la porte l'est. `choisie` : posée sur le bleu de cette rangée.
pub fn tuile(peintre: &Painter, cadre: Rect, icone: Icone, choisie: bool, survol: f32) {
    let etat = Etat {
        survol,
        ..Etat::default()
    };
    let mut t = teinte(images::couleur(icone), etat);
    if choisie {
        let dessous = Jetons::NUIT.fond_choisi(Jetons::NUIT.chrome);
        t.fond = melange(dessous, Color32::WHITE, 0.10);
    }
    let cote = cadre.width();
    poser(peintre, cadre, (cote * 0.25).round() as u8 + 1, &t);
    let cote = (cote * ICONE / COTE).round();
    let carre = Rect::from_center_size(cadre.center(), Vec2::splat(cote));
    peindre(peintre, carre, icone, &t, etat);
}

/// Le fond et le bord d'un contrôle.
pub fn poser(peintre: &Painter, cadre: Rect, rayon: u8, t: &Teinte) {
    let coins = CornerRadius::same(rayon);
    peintre.rect(cadre, coins, t.fond, t.bord, StrokeKind::Inside);
}

/// Le fond d'une pastille de texte : celui du panneau, et son bord.
pub fn pastille() -> Teinte {
    Teinte {
        fond: Jetons::NUIT.chrome,
        bord: Stroke::new(1.0, BORD),
        encre: Jetons::NUIT.texte,
    }
}

/// La même, posée sur l'écran figé : elle laisse voir ce qu'elle couvre. Les tuiles et leur
/// panneau, eux, sont opaques : à demi transparents, ils prenaient la teinte du voile et s'y
/// perdaient (issue #87).
pub fn pastille_sur_l_ecran() -> Teinte {
    let pleine = pastille();
    Teinte {
        fond: pleine.fond.gamma_multiply(0.82),
        ..pleine
    }
}

// --- Les touches ------------------------------------------------------------------------------

/// L'air de part et d'autre de ce qui est écrit sur une touche, et sa hauteur.
const AIR_DE_LA_TOUCHE: f32 = 5.0;
const HAUTEUR_DE_LA_TOUCHE: f32 = 18.0;

fn ecrire(ctx: &egui::Context, texte: &str, police: FontId) -> std::sync::Arc<egui::Galley> {
    ctx.fonts_mut(|f| f.layout_no_wrap(texte.to_owned(), police, Color32::PLACEHOLDER))
}

fn police_de_la_touche() -> FontId {
    FontId::proportional(apparence::mesures().petit)
}

/// La largeur d'une touche dessinée sur un bouton : au moins carrée.
pub fn largeur_de_la_touche(ctx: &egui::Context, texte: &str) -> f32 {
    let l = ecrire(ctx, texte, police_de_la_touche()).size().x;
    (l + 2.0 * AIR_DE_LA_TOUCHE).max(HAUTEUR_DE_LA_TOUCHE)
}

/// Dessine une touche sur un bouton, son bord gauche en `gauche`, à mi-hauteur.
pub fn touche(peintre: &Painter, gauche: Pos2, texte: &str, encre: Color32) {
    let largeur = largeur_de_la_touche(peintre.ctx(), texte);
    let cadre = Rect::from_min_size(
        gauche - Vec2::new(0.0, HAUTEUR_DE_LA_TOUCHE / 2.0),
        Vec2::new(largeur, HAUTEUR_DE_LA_TOUCHE),
    );
    peintre.rect(
        cadre,
        CornerRadius::same(4),
        Color32::from_white_alpha(22),
        Stroke::new(1.0, Color32::from_white_alpha(48)),
        StrokeKind::Inside,
    );
    let galee = ecrire(peintre.ctx(), texte, police_de_la_touche());
    peintre.galley(cadre.center() - galee.size() / 2.0, galee, encre);
}

/// Un pointillé de l'accent au-dehors de `zone`, sans en couvrir un pixel : il cerne ce qui
/// sera copié. Un filet sombre dessous, si `sur_une_image` : l'accent s'y perdrait sur une
/// image de sa couleur.
pub fn cerner(peintre: &Painter, zone: Rect, accent: Color32, sur_une_image: bool) {
    let r = zone.expand(1.0);
    if sur_une_image {
        peintre.rect_stroke(
            zone,
            0.0,
            Stroke::new(2.0, Color32::from_black_alpha(120)),
            StrokeKind::Outside,
        );
    }
    let trait_ = Stroke::new(1.0, accent);
    for cote in [
        [r.left_top(), r.right_top()],
        [r.right_top(), r.right_bottom()],
        [r.left_bottom(), r.right_bottom()],
        [r.left_top(), r.left_bottom()],
    ] {
        peintre.extend(Shape::dashed_line(&cote, trait_, 4.0, 3.0));
    }
}

/// Une poignée : un carré blanc bordé de l'accent, lisible sur toute image.
pub fn poignee(peintre: &Painter, centre: Pos2, cote: f32, accent: Color32) {
    peintre.rect(
        Rect::from_center_size(centre, Vec2::splat(cote)),
        CornerRadius::same(3),
        Color32::WHITE,
        Stroke::new(2.0, accent),
        StrokeKind::Inside,
    );
}

/// Une poignée d'une zone : le côté qu'elle tire sur chaque axe, -1 le gauche ou le haut, 1
/// le droit ou le bas, 0 aucun — ce qu'attend [`crate::capture::geometrie::etirer`].
pub type Prise = [i8; 2];

/// Les huit poignées d'une zone, hors d'elle pour ne pas couvrir ce qu'elle montre ; les
/// coins seuls si son rapport est imposé. Sur un petit côté, celle du milieu couvrirait
/// celles des coins : elle n'y est pas.
pub fn poignees(zone: Rect, coins_seuls: bool) -> Vec<(Pos2, Prise)> {
    let dehors = zone.expand(RETRAIT_DE_LA_POIGNEE);
    let mut toutes = Vec::with_capacity(8);
    for v in [-1i8, 0, 1] {
        for h in [-1i8, 0, 1] {
            if (h, v) == (0, 0) || (coins_seuls && (h == 0 || v == 0)) {
                continue;
            }
            let trop_court = |cote: f32| cote < 2.0 * POIGNEE;
            if (h == 0 && trop_court(zone.width())) || (v == 0 && trop_court(zone.height())) {
                continue;
            }
            let p = dehors.center() + Vec2::new(f32::from(h), f32::from(v)) * dehors.size() / 2.0;
            toutes.push((p, [h, v]));
        }
    }
    toutes
}

/// Les huit poignées d'une zone, ramenées dans `ecran` quand elle en touche le bord : hors de
/// l'écran, on ne les attraperait pas.
pub fn poignees_dans(zone: Rect, ecran: Rect) -> Vec<(Pos2, Prise)> {
    ramener(poignees(zone, false), ecran)
}

pub fn ramener(mut poignees: Vec<(Pos2, Prise)>, ecran: Rect) -> Vec<(Pos2, Prise)> {
    let dedans = ecran.shrink(POIGNEE / 2.0 + 1.0);
    for (centre, _) in &mut poignees {
        *centre = dedans.clamp(*centre);
    }
    poignees
}

/// Celle de `poignees` qui est sous `p`, une marge autour d'elle : elle se vise sans
/// précision.
pub fn prise_sous(p: Pos2, poignees: &[(Pos2, Prise)]) -> Option<Prise> {
    let portee = POIGNEE / 2.0 + 3.0;
    poignees
        .iter()
        .filter(|(c, _)| (p.x - c.x).abs() <= portee && (p.y - c.y).abs() <= portee)
        .min_by(|a, b| a.0.distance_sq(p).total_cmp(&b.0.distance_sq(p)))
        .map(|&(_, prise)| prise)
}

pub fn curseur_de_la_prise(prise: Prise) -> CursorIcon {
    match prise {
        [0, _] => CursorIcon::ResizeVertical,
        [_, 0] => CursorIcon::ResizeHorizontal,
        [h, v] if h == v => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// Le filet entre deux groupes, à l'abscisse `x`, plus court que les boutons qu'il sépare.
pub fn filet(peintre: &Painter, x: f32, y: egui::Rangef) {
    peintre.vline(
        x,
        egui::Rangef::new(y.min + 8.0, y.max - 8.0),
        Stroke::new(1.0, FILET),
    );
}

/// Le filet entre les deux rangées du panneau.
pub fn filet_des_rangees(peintre: &Painter, x: egui::Rangef, y: f32) {
    let pixel = 1.0 / peintre.ctx().pixels_per_point();
    peintre.hline(x, (y / pixel).round() * pixel, Stroke::new(1.0, FILET));
}

/// Un chevron de menu, la pointe en bas.
pub fn chevron(peintre: &Painter, centre: Pos2, couleur: Color32) {
    peintre.line(
        vec![
            centre + Vec2::new(-3.0, -1.5),
            centre + Vec2::new(0.0, 1.5),
            centre + Vec2::new(3.0, -1.5),
        ],
        Stroke::new(1.4, couleur),
    );
}

// --- Les contrôles d'egui ----------------------------------------------------------------------

/// Si un bouton est l'action principale, pleine : une seule par panneau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Principal {
    #[default]
    Non,
    /// Son nom et sa touche écrits à côté de son icône.
    Ecrit,
    /// Faute de place, son icône seule.
    Icone,
}

/// Un bouton d'icône, sur le panneau.
pub struct Bouton<'a> {
    pub icone: Icone,
    /// Son nom pour l'accessibilité.
    pub nom: &'a str,
    /// Sa bulle ; à défaut, son nom.
    pub detail: Option<&'a str>,
    pub raccourci: Option<&'a str>,
    pub choisi: bool,
    pub permis: bool,
    pub principal: Principal,
    /// La clé de la confirmation qu'il montre ([`composants::cle`]).
    pub cle: Option<Id>,
}

/// Ce que l'action principale laisse à gauche de son icône, puis autour de son nom.
const AIR_DU_PRINCIPAL: f32 = 7.0;

fn police_du_principal() -> FontId {
    apparence::gras(apparence::mesures().texte)
}

/// La largeur de l'action principale, son nom et sa touche écrits.
pub fn largeur_du_principal(ctx: &egui::Context, nom: &str, raccourci: Option<&str>) -> f32 {
    let nom = ecrire(ctx, nom, police_du_principal()).size().x;
    let touche = raccourci.map_or(0.0, |t| AIR_DU_PRINCIPAL + largeur_de_la_touche(ctx, t));
    (4.0 * AIR_DU_PRINCIPAL + ICONE + nom + touche).ceil()
}

impl<'a> Bouton<'a> {
    pub fn new(icone: Icone, nom: &'a str) -> Bouton<'a> {
        Bouton {
            icone,
            nom,
            detail: None,
            raccourci: None,
            choisi: false,
            permis: true,
            principal: Principal::Non,
            cle: None,
        }
    }

    pub fn montrer(self, ui: &mut Ui) -> Response {
        let sens = if self.permis {
            Sense::click()
        } else {
            Sense::hover()
        };
        let ecrit = self.principal == Principal::Ecrit;
        let largeur = if ecrit {
            largeur_du_principal(ui.ctx(), self.nom, self.raccourci)
        } else {
            COTE
        };
        let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(largeur, COTE), sens);
        reponse
            .widget_info(|| WidgetInfo::selected(Role::Button, self.permis, self.choisi, self.nom));
        if !ui.is_rect_visible(cadre) {
            return reponse;
        }
        let etat = Etat {
            choisi: self.choisi,
            eteint: !self.permis,
            survol: composants::survol(ui, &reponse, self.permis),
            presse: composants::enfoncement(ui, &reponse, self.permis),
        };
        let t = teinte(images::couleur(self.icone), etat);
        if self.principal == Principal::Non {
            poser(ui.painter(), cadre, ARRONDI, &t);
        } else {
            poser_le_principal(ui.painter(), cadre, etat);
        }
        let mut place = cadre;
        if ecrit {
            place.min.x += AIR_DU_PRINCIPAL;
            place.max.x = place.min.x + ICONE;
            self.ecrire_le_nom(ui, place.right() + AIR_DU_PRINCIPAL, cadre, t.encre);
        }
        composants::dessiner_ou_confirmer(
            ui,
            self.cle,
            place,
            ICONE,
            etat.presse,
            self.icone,
            t.encre,
            t.fond,
            |carre| peindre(ui.painter(), carre, self.icone, &t, etat),
        );
        composants::infobulle(reponse, self.detail.unwrap_or(self.nom), self.raccourci)
    }

    /// Le nom et la touche de l'action principale, à partir de `x`.
    fn ecrire_le_nom(&self, ui: &Ui, x: f32, cadre: Rect, encre: Color32) {
        let nom = ecrire(ui.ctx(), self.nom, police_du_principal());
        let (largeur, y) = (nom.size().x, cadre.center().y);
        let haut = egui::pos2(x, y - nom.size().y / 2.0);
        ui.painter().galley(haut, nom, encre);
        if let Some(raccourci) = self.raccourci {
            let gauche = egui::pos2(x + largeur + AIR_DU_PRINCIPAL, y);
            touche(ui.painter(), gauche, raccourci, encre);
        }
    }
}

/// Ce que montre le bouton d'un menu, avant son chevron.
pub enum Apercu<'a> {
    Icone(Icone),
    Couleurs(&'a [Color32]),
}

/// La largeur du bouton d'un menu.
pub const LARGEUR_DE_MENU: f32 = COTE + CHEVRON;

/// Le bouton d'un menu : ce qui est en vigueur — une icône, une pastille — et un chevron.
/// Menu ouvert, il reste comme survolé.
pub fn menu(ui: &mut Ui, apercu: Apercu, nom: &str) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(LARGEUR_DE_MENU, COTE), Sense::click());
    reponse.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let ouvert = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&reponse));
    let etat = Etat {
        survol: composants::survol(ui, &reponse, true).max(if ouvert { 1.0 } else { 0.0 }),
        presse: composants::enfoncement(ui, &reponse, true),
        ..Etat::default()
    };
    let couleur = match &apercu {
        Apercu::Icone(icone) => images::couleur(*icone),
        Apercu::Couleurs(_) => None,
    };
    let t = teinte(couleur, etat);
    poser(ui.painter(), cadre, ARRONDI, &t);
    let place = Rect::from_min_size(
        cadre.min + Vec2::new(3.0, 0.0),
        Vec2::new(cadre.width() - CHEVRON - 3.0, cadre.height()),
    );
    match apercu {
        Apercu::Icone(icone) => peindre(
            ui.painter(),
            composants::cadre_d_icone(ui, place, ICONE, etat.presse),
            icone,
            &t,
            etat,
        ),
        Apercu::Couleurs(couleurs) => {
            let rayon = 9.0 - etat.presse;
            composants::disque(ui, place.center(), rayon, couleurs);
            // Un encadré noir se perdrait sur la nuit.
            let anneau = Stroke::new(2.0, Color32::from_white_alpha(70));
            ui.painter()
                .circle_stroke(place.center(), rayon + 1.0, anneau);
        }
    }
    let c = egui::pos2(cadre.right() - CHEVRON / 2.0 - 4.0, cadre.center().y + 0.5);
    chevron(ui.painter(), c, Jetons::NUIT.texte_second);
    composants::infobulle(reponse, nom, None)
}

/// Un bouton de texte de la hauteur d'une pastille : une bascule de la toile, l'échelle.
pub fn bouton_texte(ui: &mut Ui, texte: &str, choisi: bool) -> Response {
    let police = FontId::proportional(apparence::mesures().etat);
    let galee = ecrire(ui.ctx(), texte, police);
    let taille = Vec2::new(galee.size().x + 2.0 * 9.0, HAUTEUR_PASTILLE);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, true, choisi, texte));
    if ui.is_rect_visible(cadre) {
        let etat = Etat {
            choisi,
            eteint: false,
            survol: composants::survol(ui, &reponse, true),
            presse: composants::enfoncement(ui, &reponse, true),
        };
        let t = teinte(None, etat);
        poser(ui.painter(), cadre, 7, &t);
        ui.painter()
            .galley(cadre.center() - galee.size() / 2.0, galee, t.encre);
    }
    reponse
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::contraste;

    /// L'issue #87 : sur un grand écran, la barre se tient contre la zone, dans l'écran, sans la
    /// toucher tant qu'un côté est libre ; la pastille ne passe jamais dessous.
    #[test]
    fn la_barre_se_tient_contre_la_zone() {
        let utile = Rect::from_min_max(egui::pos2(0.0, 48.0), egui::pos2(2560.0, 1428.0));
        let taille = Vec2::new(1100.0, HAUTEUR_DU_PANNEAU);
        let zone = |x, y, l, h| Rect::from_min_size(egui::pos2(x, y), Vec2::new(l, h));
        for (z, dessous) in [
            (zone(900.0, 500.0, 400.0, 300.0), true),
            (zone(0.0, 0.0, 200.0, 100.0), true),
            (zone(2400.0, 1200.0, 160.0, 240.0), false),
            (zone(0.0, 300.0, 2560.0, 1140.0), false),
        ] {
            let b = contre_la_zone(utile, z, taille);
            assert!(utile.contains_rect(b), "{b:?}");
            let ecart = if dessous {
                b.top() - z.bottom()
            } else {
                z.top() - b.bottom()
            };
            assert_eq!(ecart, ECART_DE_LA_ZONE, "{b:?} pour {z:?}");
            let centre = z.center().x.clamp(550.0, 2560.0 - 550.0);
            assert_eq!(b.center().x, centre);
            let p = place_de_la_pastille(utile, b, z, Vec2::new(600.0, HAUTEUR_PASTILLE));
            assert!(!p.intersects(b), "{p:?} sur {b:?}");
        }
        for sans in [Rect::NOTHING, zone(0.0, 0.0, 2560.0, 1440.0)] {
            let b = contre_la_zone(utile, sans, taille);
            assert_eq!((b.top(), b.center().x), (48.0, 1280.0), "{sans:?}");
        }
    }

    /// Les états d'un bouton qu'on peut presser.
    fn etats() -> impl Iterator<Item = Etat> {
        [false, true].into_iter().flat_map(|choisi| {
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)].map(|(survol, presse)| Etat {
                choisi,
                eteint: false,
                survol,
                presse,
            })
        })
    }

    /// Chaque couleur qu'une tuile prend, et l'absence de couleur.
    fn couleurs() -> Vec<Option<Color32>> {
        let mut c: Vec<_> = images::EN_IMAGE
            .iter()
            .map(|i| images::couleur(*i))
            .collect();
        assert!(c.iter().all(Option::is_some));
        c.push(None);
        c
    }

    /// Un texte et un réglage se lisent sur leur tuile à 4,5:1 : au repos, survolée, pressée et
    /// choisie. La tuile n'a pas de contour ; l'outil en main seul en a un, qui se distingue du
    /// panneau à 3:1 au moins, et de toute autre tuile.
    #[test]
    fn les_teintes_se_lisent_et_le_choix_se_voit() {
        for couleur in couleurs() {
            for etat in etats() {
                let t = teinte(couleur, etat);
                let c = contraste(t.encre, t.fond);
                assert!(c >= 4.5, "{couleur:?} {etat:?} : {c:.2}:1");
                assert_eq!(!t.bord.is_empty(), etat.choisi, "{couleur:?} {etat:?}");
                if etat.choisi {
                    for fond in PANNEAU
                        .into_iter()
                        .chain([teinte(couleur, Etat::default()).fond])
                    {
                        let c = contraste(t.bord.color, fond);
                        assert!(c >= 3.0, "{couleur:?} : {c:.2}:1");
                    }
                }
            }
        }
        // L'action principale écrit en blanc sur son bleu, comme un bouton par défaut de macOS.
        for bleu in PRINCIPAL {
            assert!(contraste(Jetons::NUIT.texte, bleu) >= 3.0);
        }
    }

    /// L'issue #87 : un bouton a une forme. Au repos, sa tuile s'écarte du panneau, et celle d'un
    /// outil se distingue de celle d'un réglage par sa couleur.
    #[test]
    fn une_tuile_se_distingue_du_panneau_et_porte_sa_couleur() {
        let vivacite = |c: Color32| {
            let [r, g, b, _] = c.to_array();
            r.max(g).max(b) - r.min(g).min(b)
        };
        let ecart = |a: Color32, b: Color32| {
            let d = |i: usize| a.to_array()[i].abs_diff(b.to_array()[i]);
            d(0).max(d(1)).max(d(2))
        };
        let neutre = teinte(None, Etat::default()).fond;
        for couleur in couleurs() {
            let t = teinte(couleur, Etat::default());
            for fond in PANNEAU {
                assert!(ecart(t.fond, fond) >= 14, "{couleur:?} : {:?}", t.fond);
            }
            if let Some(c) = couleur.filter(|c| vivacite(*c) > 60) {
                assert!(ecart(t.fond, neutre) >= 12, "{c:?} : {:?}", t.fond);
            }
        }
    }

    /// L'issue #87 : le panneau se détache de l'écran figé quoi qu'il couvre. Opaque, son fond ou
    /// son bord s'écarte d'au moins 1,5:1 de tout gris, que son ombre assombrit.
    #[test]
    fn le_panneau_se_detache_de_tout_ecran() {
        assert!(PANNEAU.iter().all(|c| c.a() == 255));
        for v in 0..=255u8 {
            // L'ombre, au bord du panneau : à peu près la moitié de son noir.
            let ecran = Color32::from_gray(v).blend(Color32::from_black_alpha(75));
            let c = contraste(PANNEAU[0], ecran).max(contraste(BORD, ecran));
            assert!(c >= 1.5, "sur {v} : {c:.2}:1");
        }
    }

    /// Le panneau et l'action principale se peignent jusqu'au bout : leur dégradé est une
    /// texture, et le moteur refuse ce qui mêle une texture et un trait. Une passe seule ne le
    /// dit pas ; il faut mailler ce qu'elle a peint.
    #[test]
    fn le_panneau_et_son_action_se_maillent() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            for sur_l_ecran in [false, true] {
                let cadre = Rect::from_min_size(egui::pos2(40.0, 40.0), Vec2::new(300.0, 100.0));
                poser_le_panneau(ui.painter(), cadre, ARRONDI_DU_PANNEAU, sur_l_ecran);
            }
            for (principal, permis) in [
                (Principal::Ecrit, true),
                (Principal::Icone, true),
                (Principal::Ecrit, false),
            ] {
                let bouton = Bouton {
                    principal,
                    permis,
                    raccourci: Some("C"),
                    ..Bouton::new(Icone::Copier, "Copier")
                };
                bouton.montrer(ui);
            }
        });
        sortie.textures_delta.clear();
        let mailles = ctx.tessellate(sortie.shapes, 2.0);
        assert!(!mailles.is_empty());
    }

    /// Sur l'écran figé, la pastille de texte laisse voir ce qu'elle couvre, et se lit quoi
    /// qu'elle couvre.
    #[test]
    fn sur_l_ecran_la_pastille_est_translucide_et_se_lit() {
        let t = pastille_sur_l_ecran();
        assert!(t.fond.a() < 230, "elle ne laisse rien voir : {:?}", t.fond);
        assert_eq!((t.bord, t.encre), (pastille().bord, pastille().encre));
        for ecran in [Color32::BLACK, Color32::WHITE] {
            let c = contraste(t.encre, ecran.blend(t.fond));
            assert!(c >= 4.5, "sur {ecran:?} : {c:.2}:1");
        }
    }
}
