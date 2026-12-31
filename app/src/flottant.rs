//! Les contrôles de l'application (issues #83, #87 et #89, ADR 0058, 0065 et 0067) : ceux qu'on a
//! sous la main pendant qu'on capture et qu'on annote — la barre de l'éditeur, ses réglages, la
//! barre de la sélection —, et les boutons des autres fenêtres.
//!
//! Leur forme est la même sous les trois systèmes. Un bouton est une icône au trait, d'un seul
//! gris, sans fond : c'est la capture qui porte la couleur. Seul ce qui est choisi a un fond, d'un
//! bleu plein. Une seule action est pleine par barre, et s'écrit en toutes lettres. Ce qui se pose
//! sur la toile ou sur l'écran figé a un panneau, opaque, sous une ombre.

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shadow, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
    WidgetInfo, epaint::RectShape,
};

use crate::apparence::{self, Jetons, melange};
use crate::composants;
use crate::icones::{self, Icone};

/// Le côté d'un bouton d'icône, et celui de son icône.
pub const COTE: f32 = 34.0;
pub const ICONE: f32 = 24.0;
pub const ARRONDI: u8 = 9;
/// Entre deux boutons d'un même groupe.
pub const ECART: f32 = 2.0;
/// Entre deux groupes, leur filet au milieu.
pub const ENTRE_GROUPES: f32 = 15.0;
/// L'air de part et d'autre d'un échantillon plus large que haut : un style de flèche.
const AIR_D_UN_ECHANTILLON: f32 = 6.0;
/// Ce qu'un menu ajoute à un bouton : son chevron.
const CHEVRON: f32 = 10.0;
/// Ce que le panneau et l'état laissent entre eux et les bords de la fenêtre.
pub const MARGE: f32 = 12.0;
/// Un panneau : l'air autour de ses boutons, et ses coins.
pub const AIR_DU_PANNEAU: f32 = 5.0;
pub const ARRONDI_DU_PANNEAU: u8 = 13;
pub const HAUTEUR_DU_PANNEAU: f32 = COTE + 2.0 * AIR_DU_PANNEAU;
/// Sur l'écran figé, entre le panneau des outils et celui de leurs réglages.
pub const ENTRE_PANNEAUX: f32 = 8.0;
pub const HAUTEUR_DES_DEUX: f32 = 2.0 * HAUTEUR_DU_PANNEAU + ENTRE_PANNEAUX;
/// Un bouton de la rangée d'état, une pastille de texte, et la rangée elle-même.
pub const HAUTEUR_PASTILLE: f32 = 28.0;
pub const HAUTEUR_ETAT: f32 = 44.0;
pub const ARRONDI_PASTILLE: u8 = 10;
/// Le côté d'une poignée, et l'écart entre son centre et le bord qu'elle tire.
pub const POIGNEE: f32 = 12.0;
pub const RETRAIT_DE_LA_POIGNEE: f32 = 7.0;
/// Entre une zone et les contrôles qui se tiennent contre elle : ses poignées, et un peu d'air.
pub const ECART_DE_LA_ZONE: f32 = RETRAIT_DE_LA_POIGNEE + POIGNEE;

// --- La place, sur l'écran figé ----------------------------------------------------------------

/// Le choix du côté ne dépend ni de l'outil ni de la sélection d'annotations.
/// Les dimensions sont celles de l'écran actif en points logiques.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BordDeBarre {
    Dessous,
    Dessus,
    Gauche,
    Droite,
    Haut,
    Bas,
}

pub const LARGEUR_LATERALE: f32 = 204.0;

pub fn bord_de_barre(utile: Rect, zone: Rect, inverse: bool) -> BordDeBarre {
    use BordDeBarre::*;
    if !zone.is_positive() || !zone.is_finite() {
        return Haut;
    }
    let bas = utile.bottom() - zone.bottom() >= ECART_DE_LA_ZONE + HAUTEUR_DES_DEUX;
    let haut = zone.top() - utile.top() >= ECART_DE_LA_ZONE + HAUTEUR_DES_DEUX;
    let gauche = zone.left() - utile.left() - ECART_DE_LA_ZONE;
    let droite = utile.right() - zone.right() - ECART_DE_LA_ZONE;
    if (zone.height() > zone.width() || !(bas || haut))
        && gauche.max(droite) >= LARGEUR_LATERALE
        && utile.height() >= 190.0
    {
        let a_droite = droite >= gauche;
        if a_droite ^ (inverse && gauche.min(droite) >= LARGEUR_LATERALE) {
            Droite
        } else {
            Gauche
        }
    } else if bas {
        Dessous
    } else if haut {
        Dessus
    } else if inverse {
        Bas
    } else {
        Haut
    }
}

impl BordDeBarre {
    pub fn lateral(self) -> bool {
        matches!(self, Self::Droite | Self::Gauche)
    }
    pub fn place(self, utile: Rect, zone: Rect, taille: Vec2) -> Rect {
        let taille = taille.min(utile.size());
        let x = match self {
            Self::Droite => zone.right() + ECART_DE_LA_ZONE,
            Self::Gauche => zone.left() - ECART_DE_LA_ZONE - taille.x,
            _ if zone.is_positive() => zone.center().x - taille.x / 2.0,
            _ => utile.center().x - taille.x / 2.0,
        };
        let y = match self {
            Self::Dessus => zone.top() - ECART_DE_LA_ZONE - taille.y,
            Self::Dessous => zone.bottom() + ECART_DE_LA_ZONE,
            Self::Gauche | Self::Droite => zone.center().y - taille.y / 2.0,
            Self::Haut => utile.top(),
            Self::Bas => utile.bottom() - taille.y,
        };
        let coin = egui::pos2(x.round(), y.round())
            .min(utile.max - taille)
            .max(utile.min);
        Rect::from_min_size(coin, taille)
    }
}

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

/// Un panneau : un dégradé de haut en bas.
const PANNEAU: [Color32; 2] = [
    Color32::from_rgb(0x26, 0x2d, 0x45),
    Color32::from_rgb(0x1e, 0x24, 0x38),
];
/// Le fond d'une fenêtre, du haut gauche au bas droit.
const FENETRE: [Color32; 3] = [
    Color32::from_rgb(0x1d, 0x23, 0x38),
    Color32::from_rgb(0x13, 0x17, 0x26),
    Color32::from_rgb(0x10, 0x13, 0x1f),
];
/// Son bord, sur l'écran figé : plus clair, il se voit aussi sur un écran noir.
const BORD: Color32 = Color32::from_rgb(0x64, 0x6a, 0x84);
/// Le bord noir d'un panneau posé sur la toile : il le découpe d'une capture claire.
const BORD_SUR_LA_TOILE: Color32 = Color32::from_black_alpha(150);
/// Les filets qui séparent des groupes.
const FILET: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);
/// Le filet de lumière, en haut de ce qui est en relief.
const LUMIERE: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 30);
/// Le seul bouton plein, en dégradé lui aussi.
const PRINCIPAL: [Color32; 2] = [
    Color32::from_rgb(0x3b, 0x93, 0xff),
    Color32::from_rgb(0x14, 0x68, 0xee),
];
const HALO: Color32 = Color32::from_rgb(0x0b, 0x4b, 0xbd);

/// Les teintes des listes — un projet, une rubrique, une action : le bleu de ce qu'on prend, le
/// violet de ce qu'on écrit, la sarcelle et la menthe de ce qu'on range, le gris du reste.
pub const BLEU: Color32 = Color32::from_rgb(0x7c, 0xc4, 0xff);
pub const VIOLET: Color32 = Color32::from_rgb(0xc7, 0xa8, 0xff);
pub const SARCELLE: Color32 = Color32::from_rgb(0x6f, 0xe0, 0xd6);
pub const MENTHE: Color32 = Color32::from_rgb(0x7b, 0xe3, 0xb4);
pub const GRIS: Color32 = Color32::from_rgb(0xb4, 0xbd, 0xd3);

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
    /// Transparent au repos, un voile au survol, plein s'il est choisi.
    pub fond: Color32,
    pub bord: Stroke,
    pub encre: Color32,
}

/// Un bouton : son encre seule au repos, un voile au survol, un bleu plein s'il est choisi. Le
/// bleu s'écarte assez du fond pour se voir sans distinguer les couleurs.
pub fn teinte(e: Etat) -> Teinte {
    let j = Jetons::NUIT;
    let elan = 0.08 * e.survol + 0.06 * e.presse;
    let (fond, encre) = if e.eteint {
        (Color32::TRANSPARENT, j.texte_eteint)
    } else if e.choisi {
        (melange(j.choisi, Color32::BLACK, elan), j.texte)
    } else {
        let voile = (255.0 * elan).round() as u8;
        let encre = melange(j.icone, j.texte, e.survol);
        (Color32::from_white_alpha(voile), encre)
    };
    Teinte {
        fond,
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

/// Le fond d'une fenêtre : la nuit, un peu plus claire en haut à gauche. Ce qui encadre la toile
/// et les grilles — la tête, les colonnes — se pose dessus sans fond à soi.
pub fn poser_la_fenetre(peintre: &Painter, fenetre: Rect) {
    const PAS: u32 = 12;
    let [haut, milieu, bas] = FENETRE;
    let mut maillage = egui::Mesh::default();
    for y in 0..=PAS {
        for x in 0..=PAS {
            let p = Vec2::new(x as f32, y as f32) / PAS as f32;
            let t = Vec2::new(p.x / 1.2, p.y / 0.9).length();
            let couleur = if t < 0.6 {
                melange(haut, milieu, t / 0.6)
            } else {
                melange(milieu, bas, ((t - 0.6) / 0.4).min(1.0))
            };
            maillage.colored_vertex(fenetre.min + p * fenetre.size(), couleur);
            if x < PAS && y < PAS {
                let ici = y * (PAS + 1) + x;
                let dessous = ici + PAS + 1;
                maillage.add_triangle(ici, ici + 1, dessous);
                maillage.add_triangle(ici + 1, dessous, dessous + 1);
            }
        }
    }
    peintre.add(maillage);
}

/// Pose la toile, ou la grille de la bibliothèque, dans le fond de la fenêtre : plus sombre, son
/// coin arrondi en haut à gauche — là où la tête rencontre la colonne, si `colonne` —, un filet
/// au bord.
pub fn poser_la_toile(peintre: &Painter, toile: Rect, colonne: bool) {
    let coins = CornerRadius {
        nw: if colonne { 12 } else { 0 },
        ..CornerRadius::ZERO
    };
    // Deux points de plus à droite et en bas : leur bord est celui de la fenêtre.
    let cadre = Rect::from_min_max(toile.min, toile.max + Vec2::splat(2.0));
    let filet = Stroke::new(1.0, Color32::from_white_alpha(18));
    let peintre = peintre.with_clip_rect(toile);
    peintre.rect(cadre, coins, Jetons::NUIT.toile, filet, StrokeKind::Inside);
}

/// Pose un panneau. `sur_l_ecran` : sur l'écran figé, dont on ne sait pas la couleur, une grande
/// ombre le soulève et un bord clair le cerne ; sur la toile, une ombre courte et un filet de
/// lumière suffisent.
pub fn poser_le_panneau(peintre: &Painter, cadre: Rect, rayon: u8, sur_l_ecran: bool) {
    let coins = CornerRadius::same(rayon);
    let ombre = |offset, blur, noir| {
        let ombre = Shadow {
            offset,
            blur,
            spread: 0,
            color: Color32::from_black_alpha(noir),
        };
        peintre.add(ombre.as_shape(cadre, coins));
    };
    if sur_l_ecran {
        ombre([0, 14], 44, 150);
        ombre([0, 2], 12, 90);
    } else {
        ombre([0, 8], 24, 130);
    }
    peintre.add(degrade(peintre.ctx(), cadre, rayon, PANNEAU));
    let (bord, cote) = if sur_l_ecran {
        (BORD, StrokeKind::Inside)
    } else {
        (BORD_SUR_LA_TOILE, StrokeKind::Outside)
    };
    peintre.rect_stroke(cadre, coins, Stroke::new(1.0, bord), cote);
    if !sur_l_ecran {
        eclairer(peintre, cadre, rayon, LUMIERE);
    }
}

/// Un filet de lumière en haut de `cadre`, entre ses coins.
fn eclairer(peintre: &Painter, cadre: Rect, rayon: u8, couleur: Color32) {
    let x = cadre.x_range().shrink(f32::from(rayon) * 0.6);
    peintre.hline(x, cadre.top() + 0.5, Stroke::new(1.0, couleur));
}

/// Pose le fond de l'action principale : plein, en dégradé bleu.
fn poser_le_principal(peintre: &Painter, cadre: Rect, e: Etat) {
    if e.eteint {
        let fond = Color32::from_white_alpha(13);
        peintre.rect_filled(cadre, CornerRadius::same(ARRONDI), fond);
        return;
    }
    poser_le_plein(peintre, cadre, ARRONDI, e.survol, e.presse);
}

/// Le halo de ce qui est mis en avant dans une fenêtre : l'action principale de l'accueil.
pub fn poser_le_halo(peintre: &Painter, cadre: Rect, rayon: u8) {
    let halo = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: HALO.gamma_multiply(0.4),
    };
    peintre.add(halo.as_shape(cadre, CornerRadius::same(rayon)));
}

/// Le bleu d'une action principale, dans `cadre` : celle d'une barre, ou le bouton par défaut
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
    eclairer(peintre, cadre, rayon, Color32::from_white_alpha(72));
}

/// L'icône de ce que nomme une rangée — une rubrique, un projet, une action —, sur un carré à
/// peine teinté de sa `couleur`. Ce n'est pas un bouton ; la rangée qui la porte l'est.
pub fn badge(peintre: &Painter, cadre: Rect, icone: Icone, couleur: Color32) {
    let rayon = CornerRadius::same((cadre.width() * 0.27).round() as u8);
    peintre.rect_filled(cadre, rayon, fond_du_badge(couleur));
    let cote = if cadre.width() >= 40.0 { 24.0 } else { 20.0 };
    let carre = Rect::from_center_size(cadre.center(), Vec2::splat(cote));
    icones::dessiner(peintre, carre, icone, couleur, Jetons::NUIT.chrome);
}

fn fond_du_badge(couleur: Color32) -> Color32 {
    couleur.gamma_multiply(0.17)
}

/// Le fond et le bord d'un contrôle.
pub fn poser(peintre: &Painter, cadre: Rect, rayon: u8, t: &Teinte) {
    let coins = CornerRadius::same(rayon);
    peintre.rect(cadre, coins, t.fond, t.bord, StrokeKind::Inside);
}

/// La couleur sur laquelle se lit ce qu'un bouton porte, son voile compris.
fn dessous(t: &Teinte) -> Color32 {
    apparence::pose_sur(PANNEAU[1], t.fond)
}

/// Une pastille de texte, posée sur l'écran figé : elle laisse voir ce qu'elle couvre. Les
/// panneaux, eux, sont opaques : à demi transparents, ils prenaient la teinte du voile et s'y
/// perdaient (issue #87).
pub fn pastille_sur_l_ecran() -> Teinte {
    Teinte {
        fond: Jetons::NUIT.chrome.gamma_multiply(0.82),
        bord: Stroke::new(1.0, BORD),
        encre: Jetons::NUIT.texte,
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
        CornerRadius::same(5),
        Color32::from_white_alpha(34),
        Stroke::NONE,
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
/// L'icône de l'action principale : plus petite, à côté de son nom.
const ICONE_DU_PRINCIPAL: f32 = 20.0;

/// La largeur d'un bouton d'icône : un carré, ou ce que demande un échantillon plus large.
pub fn largeur(icone: Icone) -> f32 {
    COTE.max(icones::taille(icone).x + 2.0 * AIR_D_UN_ECHANTILLON)
}

fn police_du_principal() -> FontId {
    apparence::gras(apparence::mesures().texte)
}

/// La largeur de l'action principale, son nom et sa touche écrits.
pub fn largeur_du_principal(ctx: &egui::Context, nom: &str, raccourci: Option<&str>) -> f32 {
    let nom = ecrire(ctx, nom, police_du_principal()).size().x;
    let touche = raccourci.map_or(0.0, |t| AIR_DU_PRINCIPAL + largeur_de_la_touche(ctx, t));
    (4.0 * AIR_DU_PRINCIPAL + ICONE_DU_PRINCIPAL + nom + touche).ceil()
}

/// L'action principale d'une barre qui se peint elle-même, hors des contrôles d'egui.
pub fn dessiner_le_principal(
    peintre: &Painter,
    cadre: Rect,
    icone: Icone,
    nom: &str,
    raccourci: Option<&str>,
    survol: f32,
) {
    poser_le_plein(peintre, cadre, ARRONDI, survol, 0.0);
    let y = cadre.center().y;
    let gauche = egui::pos2(
        cadre.left() + AIR_DU_PRINCIPAL + 1.0,
        y - ICONE_DU_PRINCIPAL / 2.0,
    );
    let carre = Rect::from_min_size(gauche, Vec2::splat(ICONE_DU_PRINCIPAL));
    icones::dessiner(peintre, carre, icone, Color32::WHITE, PRINCIPAL[1]);
    ecrire_le_nom(
        peintre,
        carre.right() + AIR_DU_PRINCIPAL,
        y,
        nom,
        raccourci,
        Color32::WHITE,
    );
}

/// Le nom et la touche de l'action principale, à partir de `x`.
fn ecrire_le_nom(
    peintre: &Painter,
    x: f32,
    y: f32,
    nom: &str,
    raccourci: Option<&str>,
    encre: Color32,
) {
    let nom = ecrire(peintre.ctx(), nom, police_du_principal());
    let largeur = nom.size().x;
    peintre.galley(egui::pos2(x, y - nom.size().y / 2.0), nom, encre);
    if let Some(raccourci) = raccourci {
        let gauche = egui::pos2(x + largeur + AIR_DU_PRINCIPAL, y);
        touche(peintre, gauche, raccourci, encre);
    }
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
            largeur(self.icone)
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
        let mut t = teinte(etat);
        let mut cote = icones::taille(self.icone);
        if self.principal == Principal::Non {
            poser(ui.painter(), cadre, ARRONDI, &t);
            if etat.choisi && !etat.eteint {
                eclairer(ui.painter(), cadre, ARRONDI, Color32::from_white_alpha(46));
            }
        } else {
            poser_le_principal(ui.painter(), cadre, etat);
            cote = Vec2::splat(ICONE_DU_PRINCIPAL);
            if self.permis {
                t.encre = Color32::WHITE;
            }
        }
        let mut place = cadre;
        if ecrit {
            place.min.x += AIR_DU_PRINCIPAL + 1.0;
            place.max.x = place.min.x + ICONE_DU_PRINCIPAL;
            let (x, y) = (place.right() + AIR_DU_PRINCIPAL, cadre.center().y);
            ecrire_le_nom(ui.painter(), x, y, self.nom, self.raccourci, t.encre);
        }
        composants::dessiner_icone(ui, self.cle, place, cote, self.icone, t.encre, dessous(&t));
        composants::infobulle(reponse, self.detail.unwrap_or(self.nom), self.raccourci)
    }
}

/// Ce que montre le bouton d'un menu, avant son chevron.
pub enum Apercu<'a> {
    Profil(&'a str),
    Icone(Icone),
    Couleurs(&'a [Color32]),
    /// Une icône, et le nom de ce qui est en vigueur : un thème.
    Nom(Icone, &'a str),
    /// Le chevron seul.
    Chevron,
}

/// Le nom d'un menu, coupé s'il est long : on donne soi-même celui d'un thème.
fn nom_d_un_menu(ctx: &egui::Context, nom: &str) -> std::sync::Arc<egui::Galley> {
    let police = FontId::proportional(apparence::mesures().texte);
    composants::ligne_coupee(ctx, nom, police, Color32::PLACEHOLDER, 120.0)
}

fn nom_du_profil(ctx: &egui::Context, texte: &str) -> std::sync::Arc<egui::Galley> {
    composants::ligne_coupee(
        ctx,
        texte,
        apparence::gras(apparence::mesures().texte),
        Color32::PLACEHOLDER,
        108.0,
    )
}

/// La largeur du bouton d'un menu.
pub fn largeur_de_menu(ctx: &egui::Context, apercu: &Apercu) -> f32 {
    CHEVRON
        + match apercu {
            Apercu::Profil(texte) => (nom_du_profil(ctx, texte).size().x + 14.0).ceil(),
            Apercu::Icone(icone) => largeur(*icone),
            Apercu::Couleurs(_) => COTE,
            Apercu::Nom(_, nom) => (COTE + nom_d_un_menu(ctx, nom).size().x + 4.0).ceil(),
            Apercu::Chevron => 4.0,
        }
}

/// Le bouton d'un menu : ce qui est en vigueur — une icône, une pastille — et un chevron.
/// Menu ouvert, il reste comme survolé.
pub fn menu(ui: &mut Ui, apercu: Apercu, nom: &str) -> Response {
    let taille = Vec2::new(largeur_de_menu(ui.ctx(), &apercu), COTE);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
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
    let t = teinte(etat);
    poser(ui.painter(), cadre, ARRONDI, &t);
    let place = cadre.with_max_x(cadre.right() - CHEVRON);
    let icone = |icone, place, taille| {
        let carre = composants::cadre_d_icone(ui, place, taille);
        icones::dessiner(ui.painter(), carre, icone, t.encre, dessous(&t));
    };
    match apercu {
        Apercu::Profil(texte) => {
            let nom = nom_du_profil(ui.ctx(), texte);
            ui.painter()
                .galley(place.center() - nom.size() / 2.0, nom, t.encre);
        }
        Apercu::Chevron => {}
        Apercu::Icone(i) => icone(i, place, icones::taille(i)),
        Apercu::Nom(i, texte) => {
            let devant = Rect::from_min_size(place.min, Vec2::splat(COTE));
            icone(i, devant, Vec2::splat(20.0));
            let galee = nom_d_un_menu(ui.ctx(), texte);
            let coin = devant.right_center() - Vec2::new(1.0, galee.size().y / 2.0);
            ui.painter().galley(coin, galee, t.encre);
        }
        Apercu::Couleurs(couleurs) => {
            let rayon = 9.0 - etat.presse;
            composants::disque(ui, place.center(), rayon, couleurs);
            // Un encadré noir se perdrait sur la nuit.
            let anneau = Stroke::new(1.5, Color32::from_white_alpha(70));
            ui.painter()
                .circle_stroke(place.center(), rayon + 1.0, anneau);
        }
    }
    let c = egui::pos2(cadre.right() - CHEVRON / 2.0 - 3.0, cadre.center().y + 0.5);
    chevron(ui.painter(), c, Jetons::NUIT.texte_second);
    composants::infobulle(reponse, nom, None)
}

/// Un petit bouton d'icône de la rangée d'état : une bascule de la toile. Enclenché, il a un
/// fond clair, pas le bleu de l'outil en main : ce n'est pas lui qu'on cherche des yeux.
pub fn bascule(
    ui: &mut Ui,
    icone: Icone,
    nom: &str,
    raccourci: Option<&str>,
    oui: bool,
) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(HAUTEUR_PASTILLE), Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, true, oui, nom));
    if ui.is_rect_visible(cadre) {
        let survol = composants::survol(ui, &reponse, true);
        let t = discret(oui, survol, composants::enfoncement(ui, &reponse, true));
        poser(ui.painter(), cadre, 7, &t);
        let carre = Rect::from_center_size(cadre.center(), Vec2::splat(20.0));
        icones::dessiner(ui.painter(), carre, icone, t.encre, dessous(&t));
    }
    composants::infobulle(reponse, nom, raccourci)
}

/// La teinte de ce qui se tient sur la rangée d'état.
fn discret(oui: bool, survol: f32, presse: f32) -> Teinte {
    let j = Jetons::NUIT;
    let voile = if oui { 0.11 } else { 0.0 } + 0.06 * survol + 0.05 * presse;
    let repos = if oui { j.texte } else { j.texte_second };
    Teinte {
        fond: Color32::from_white_alpha((255.0 * voile).round() as u8),
        bord: Stroke::NONE,
        encre: melange(repos, j.texte, survol),
    }
}

/// Un bouton de texte de la rangée d'état : l'échelle.
pub fn bouton_texte(ui: &mut Ui, texte: &str) -> Response {
    let police = FontId::proportional(apparence::mesures().etat);
    let galee = ecrire(ui.ctx(), texte, police);
    let taille = Vec2::new(galee.size().x + 2.0 * 8.0, HAUTEUR_PASTILLE);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, true, texte));
    if ui.is_rect_visible(cadre) {
        let survol = composants::survol(ui, &reponse, true);
        let t = discret(false, survol, composants::enfoncement(ui, &reponse, true));
        poser(ui.painter(), cadre, 7, &t);
        let coin = cadre.center() - galee.size() / 2.0;
        ui.painter().galley(coin, galee, Jetons::NUIT.icone);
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

    /// Ce qui porte un bouton : la barre de la fenêtre, et le panneau flottant.
    fn fonds() -> impl Iterator<Item = Color32> {
        FENETRE.into_iter().chain(PANNEAU)
    }

    /// Une icône et un texte se lisent sur leur bouton à 4,5:1 : au repos, survolé, pressé et
    /// choisi. Aucun bouton n'a de contour, et un outil au repos n'a pas de fond (issue #89).
    #[test]
    fn les_teintes_se_lisent_et_le_repos_n_a_pas_de_fond() {
        for etat in etats() {
            let t = teinte(etat);
            assert!(t.bord.is_empty(), "{etat:?}");
            for fond in fonds() {
                let c = contraste(t.encre, fond.blend(t.fond));
                assert!(c >= 4.5, "{etat:?} sur {fond:?} : {c:.2}:1");
            }
        }
        assert_eq!(teinte(Etat::default()).fond, Color32::TRANSPARENT);
        // L'action principale écrit en blanc sur son bleu, comme un bouton par défaut de macOS.
        for bleu in PRINCIPAL {
            assert!(contraste(Jetons::NUIT.texte, bleu) >= 3.0);
        }
    }

    /// L'outil en main seul est plein, d'un bleu qui s'écarte de ce qui le porte à 3:1 au moins :
    /// son choix se voit sans distinguer les couleurs.
    #[test]
    fn l_outil_en_main_se_voit() {
        let choisi = teinte(Etat {
            choisi: true,
            ..Etat::default()
        });
        assert_eq!(choisi.fond.a(), 255);
        for fond in fonds() {
            let c = contraste(choisi.fond, fond);
            assert!(c >= 3.0, "sur {fond:?} : {c:.2}:1");
        }
    }

    /// Les teintes des listes se lisent sur le fond de leur badge, à 4,5:1.
    #[test]
    fn les_badges_se_lisent() {
        for couleur in [BLEU, VIOLET, SARCELLE, MENTHE, GRIS] {
            for fond in fonds() {
                let c = contraste(couleur, fond.blend(fond_du_badge(couleur)));
                assert!(c >= 4.5, "{couleur:?} sur {fond:?} : {c:.2}:1");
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
        for ecran in [Color32::BLACK, Color32::WHITE] {
            let c = contraste(t.encre, ecran.blend(t.fond));
            assert!(c >= 4.5, "sur {ecran:?} : {c:.2}:1");
        }
    }
}

#[cfg(test)]
mod tests_de_placement {
    use super::*;
    use BordDeBarre::*;
    use egui::{pos2, vec2};
    #[test]
    fn les_poignees_restent_libres_aux_quatre_bords_et_a_toute_densite() {
        for echelle in [1.0, 1.5, 2.0] {
            let ecran = Rect::from_min_size(pos2(40.0, 25.0), vec2(1280.0, 720.0));
            let utile = ecran.shrink(MARGE).with_min_y(ecran.top() + 48.0);
            for (p, taille, attendu) in [
                ((0., 0.), (330., 165.), Dessous),
                ((950., 555.), (330., 165.), Dessus),
                ((0., 1.), (320., 719.), Droite),
                ((960., 1.), (320., 719.), Gauche),
                ((480., 0.), (320., 719.), Droite),
                ((0., 0.), (1280., 720.), Haut),
            ] {
                let px = |x: f32| (x * echelle).round() / echelle;
                let zone = Rect::from_min_size(
                    ecran.min + vec2(px(p.0), px(p.1)),
                    vec2(px(taille.0), px(taille.1)),
                );
                let bord = bord_de_barre(utile, zone, false);
                assert_eq!(bord, attendu);
                for inverse in [false, true] {
                    let cote = bord_de_barre(utile, zone, inverse);
                    let dimensions = if cote.lateral() {
                        vec2(LARGEUR_LATERALE, 620.0)
                    } else {
                        vec2(580.0, HAUTEUR_DES_DEUX)
                    };
                    let barre = cote.place(utile, zone, dimensions);
                    assert!(utile.contains_rect(barre));
                    if attendu == Haut {
                        assert_eq!(cote, if inverse { Bas } else { Haut });
                    } else {
                        assert!(!barre.intersects(zone));
                        for (centre, _) in poignees(zone, false) {
                            assert!(
                                !barre.intersects(Rect::from_center_size(
                                    centre,
                                    Vec2::splat(POIGNEE)
                                ))
                            );
                        }
                        if p.0 == 480.0 && inverse {
                            assert_eq!(cote, Gauche);
                        }
                    }
                }
            }
        }
    }
}
