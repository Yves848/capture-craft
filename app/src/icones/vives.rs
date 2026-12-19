//! Les icônes vives (issue #87, ADR 0062) : celles des boutons flottants, pendant qu'on
//! capture et qu'on annote. Là où le reste de l'application montre un trait d'une seule
//! encre, elles sont de petits objets pleins, en plusieurs couleurs — un crayon orange et sa
//! gomme rose, un dossier jaune, un tampon.
//!
//! Même grille de 20 unités que leurs sœurs, même `t` : au survol, chacune fait le geste de
//! son outil. Chaque icône a sa [`Vive`], que prend aussi son bouton ; les réglages — une
//! épaisseur, un style de flèche — gardent leur dessin, dans la couleur de leur outil.
//!
//! Une couleur a deux emplois. Son **plein** remplit, et il est le même partout. Son **trait**
//! cerne et dessine : il a une valeur par thème, parce que c'est lui qu'on doit distinguer du
//! bouton — le jaune d'un crayon ne se voit pas sur du blanc, son contour si. Les tests du bas
//! tiennent ce contraste.

use std::f32::consts::{PI, TAU};

use eframe::egui::{Color32, Mesh, Painter, Rect, Shape};

use super::{Icone, P, Pinceau, arc, arc_ovale, decaler, deux, lerp, ovale_et_queue, tourner, un};
use crate::apparence::{Jetons, melange};

/// Les huit couleurs du jeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vive {
    Rouge,
    Orange,
    Jaune,
    Vert,
    Turquoise,
    Bleu,
    Violet,
    Rose,
}

use Vive::*;

impl Vive {
    #[cfg(test)]
    pub const TOUTES: [Vive; 8] = [Rouge, Orange, Jaune, Vert, Turquoise, Bleu, Violet, Rose];

    /// Ce qui remplit, quel que soit le thème.
    pub const fn plein(self) -> Color32 {
        match self {
            Rouge => Color32::from_rgb(0xff, 0x4b, 0x57),
            Orange => Color32::from_rgb(0xff, 0x8c, 0x1f),
            Jaune => Color32::from_rgb(0xff, 0xc8, 0x1a),
            Vert => Color32::from_rgb(0x2c, 0xc2, 0x68),
            Turquoise => Color32::from_rgb(0x16, 0xc2, 0xcb),
            Bleu => Color32::from_rgb(0x36, 0x93, 0xff),
            Violet => Color32::from_rgb(0x97, 0x68, 0xff),
            Rose => Color32::from_rgb(0xff, 0x5c, 0xab),
        }
    }

    /// Ce qui cerne et dessine : foncé sur un chrome clair, clair sur un chrome sombre.
    pub const fn trait_(self, sombre: bool) -> Color32 {
        match (self, sombre) {
            (Rouge, false) => Color32::from_rgb(0xc4, 0x16, 0x2c),
            (Orange, false) => Color32::from_rgb(0xb3, 0x4a, 0x00),
            (Jaune, false) => Color32::from_rgb(0x94, 0x5f, 0x00),
            (Vert, false) => Color32::from_rgb(0x0d, 0x75, 0x3a),
            (Turquoise, false) => Color32::from_rgb(0x05, 0x70, 0x7a),
            (Bleu, false) => Color32::from_rgb(0x0a, 0x58, 0xc8),
            (Violet, false) => Color32::from_rgb(0x62, 0x30, 0xd0),
            (Rose, false) => Color32::from_rgb(0xb3, 0x17, 0x6b),
            (Rouge, true) => Color32::from_rgb(0xff, 0x8d, 0x94),
            (Orange, true) => Color32::from_rgb(0xff, 0xa9, 0x57),
            (Jaune, true) => Color32::from_rgb(0xff, 0xd8, 0x57),
            (Vert, true) => Color32::from_rgb(0x5f, 0xe0, 0x92),
            (Turquoise, true) => Color32::from_rgb(0x52, 0xdd, 0xe3),
            (Bleu, true) => Color32::from_rgb(0x7d, 0xbd, 0xff),
            (Violet, true) => Color32::from_rgb(0xbf, 0xa4, 0xff),
            (Rose, true) => Color32::from_rgb(0xff, 0x94, 0xc8),
        }
    }

    /// La couleur d'une icône, et de son bouton. Dans la barre, deux outils voisins n'ont
    /// pas la même.
    pub const fn de(icone: Icone) -> Vive {
        match icone {
            Icone::Fleche
            | Icone::FlechePleine
            | Icone::FlecheEffilee
            | Icone::FlecheElegante
            | Icone::FlecheEnArc
            | Icone::FlecheEnArcDouble
            | Icone::FlecheCourbe
            | Icone::DoublePointe
            | Icone::Numero
            | Icone::EtapeRonde
            | Icone::EtapeCarree
            | Icone::TailleEtape(..)
            | Icone::Supprimer
            | Icone::Epingle
            | Icone::Fermer
            | Icone::Alerte => Rouge,
            Icone::Crayon
            | Icone::Annuler
            | Icone::Retablir
            | Icone::Cadre
            | Icone::SansCadre
            | Icone::Filet
            | Icone::Ombre
            | Icone::Dechire
            | Icone::Relief
            | Icone::Creux
            | Icone::PassePartout
            | Icone::Coins
            | Icone::FondBlanc
            | Icone::Cote(_)
            | Icone::Fond => Orange,
            Icone::Surligneur | Icone::Projecteur | Icone::Voile(_) | Icone::Ouvrir => Jaune,
            Icone::Rectangle
            | Icone::Rogner
            | Icone::Enregistrer
            | Icone::Image
            | Icone::Coche
            | Icone::Ecran => Vert,
            Icone::Ellipse
            | Icone::Loupe
            | Icone::Grossissement(_)
            | Icone::Lien(_)
            | Icone::Viseur
            | Icone::Tiroir
            | Icone::Aligner(_)
            | Icone::Repartir(_)
            | Icone::Reference(_) => Turquoise,
            Icone::Selection
            | Icone::ZoneRectangle
            | Icone::ZoneEllipse
            | Icone::ZoneLasso
            | Icone::ZoneLibre
            | Icone::Texte
            | Icone::TexteContour
            | Icone::TexteSimple
            | Icone::TexteEncadre
            | Icone::TexteBulle
            | Icone::TailleTexte(_)
            | Icone::AlignementTexte(_)
            | Icone::Copier
            | Icone::CopierEtFermer
            | Icone::Chercher
            | Icone::Glisser
            | Icone::Moins
            | Icone::Plus
            | Icone::Reglages => Bleu,
            Icone::Ligne
            | Icone::Epaisseur(_)
            | Icone::Masque
            | Icone::MasquageAssiste
            | Icone::Grain(_)
            | Icone::Aplat
            | Icone::Pixelisation
            | Icone::Exporter
            | Icone::Fenetre => Violet,
            Icone::Phylactere
            | Icone::FormeDeBulle(_)
            | Icone::Queue(_)
            | Icone::Habillage(_)
            | Icone::Tampon
            | Icone::Opacite(_)
            | Icone::Theme => Rose,
        }
    }
}

/// Avec quoi une icône se peint, selon le bouton qui la porte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Boite {
    /// En couleurs, sur le chrome du thème.
    Couleurs { sombre: bool },
    /// D'une encre sur un fond : l'action principale, pleine de l'accent ; un bouton éteint.
    /// Les pleins y sont l'encre, à demi fondue.
    Encre { encre: Color32, fond: Color32 },
}

impl Boite {
    pub fn vive(j: &Jetons) -> Boite {
        Boite::Couleurs { sombre: j.sombre }
    }

    fn trait_(self, c: Vive) -> Color32 {
        match self {
            Boite::Couleurs { sombre } => c.trait_(sombre),
            Boite::Encre { encre, .. } => encre,
        }
    }

    /// Le haut et le bas d'un remplissage : l'objet prend la lumière d'en haut.
    fn plein(self, c: Vive) -> [Color32; 2] {
        match self {
            Boite::Couleurs { .. } => [
                melange(c.plein(), Color32::WHITE, 0.22),
                melange(c.plein(), Color32::BLACK, 0.08),
            ],
            Boite::Encre { encre, fond } => [melange(fond, encre, 0.45); 2],
        }
    }

    /// Un remplissage pâle : l'intérieur d'une forme dont le bord compte.
    fn pale(self, c: Vive) -> [Color32; 2] {
        match self {
            Boite::Couleurs { sombre: false } => [melange(Color32::WHITE, c.plein(), 0.42); 2],
            Boite::Couleurs { sombre: true } => [melange(Color32::BLACK, c.plein(), 0.62); 2],
            Boite::Encre { encre, fond } => [melange(fond, encre, 0.22); 2],
        }
    }

    /// Le papier d'une feuille, la page d'une fenêtre.
    fn papier(self) -> [Color32; 2] {
        match self {
            Boite::Couleurs { .. } => [Color32::WHITE, Color32::from_rgb(0xe9, 0xee, 0xf6)],
            Boite::Encre { encre, .. } => [encre; 2],
        }
    }

    /// Ce qui s'écrit sur un plein, ou sur un papier d'encre.
    fn blanc(self) -> Color32 {
        match self {
            Boite::Couleurs { .. } => Color32::WHITE,
            Boite::Encre { fond, .. } => fond,
        }
    }

    /// Ce qui se creuse dans une forme pleine de son trait : le numéro d'une étape.
    fn sur_le_trait(self) -> Color32 {
        match self {
            Boite::Couleurs { sombre: false } => Color32::WHITE,
            Boite::Couleurs { sombre: true } => Color32::from_rgb(0x1a, 0x1a, 0x20),
            Boite::Encre { fond, .. } => fond,
        }
    }

    /// Un métal : la virole du crayon, l'aiguille, le pied de l'écran.
    fn metal(self) -> Color32 {
        match self {
            Boite::Couleurs { sombre: false } => Color32::from_rgb(0x5c, 0x66, 0x78),
            Boite::Couleurs { sombre: true } => Color32::from_rgb(0xb4, 0xbe, 0xd0),
            Boite::Encre { encre, .. } => encre,
        }
    }
}

/// Dessine `icone` dans `cadre`, en couleurs. `fond` est celui du bouton : ce qu'une icône
/// creuse le montre.
pub fn dessiner(peintre: &Painter, cadre: Rect, icone: Icone, boite: Boite, fond: Color32, t: f32) {
    let t = t.clamp(0.0, 1.0);
    let couleur = Vive::de(icone);
    let p = &Pinceau {
        peintre,
        origine: cadre.min,
        k: cadre.width() / 20.0,
        couleur: boite.trait_(couleur),
    };
    let b = boite;
    match icone {
        Icone::Selection => selection(p, b, t),
        Icone::Fleche => {
            let pointe = (lerp(16.0, 17.6, t), lerp(4.0, 2.4, t));
            p.objet(
                &fleche((3.4, 16.6), pointe, 1.5, 4.6, 7.4),
                b.plein(Rouge),
                1.1,
            );
        }
        Icone::Ligne => ligne(p, b, t),
        Icone::Rectangle => rectangle(p, b, t),
        Icone::Ellipse => ellipse(p, b, t),
        Icone::Crayon => crayon(p, b, t),
        Icone::Surligneur => surligneur(p, b, t),
        Icone::Texte => texte(p, b, t),
        Icone::Phylactere => phylactere(p, b, t),
        Icone::Masque => masque(p, b, t),
        Icone::MasquageAssiste => masquage_assiste(p, b, t),
        Icone::Numero => numero(p, b, t),
        Icone::Projecteur => projecteur(p, b, t),
        Icone::Loupe => loupe(p, b, t),
        Icone::Tampon => tampon(p, b, t),
        Icone::Cadre => cadre_(p, b, t),
        Icone::Rogner => rogner(p, b, t),
        Icone::Annuler => demi_tour(p, b, t, false),
        Icone::Retablir => demi_tour(p, b, t, true),
        Icone::Ouvrir => ouvrir(p, b, t),
        Icone::Enregistrer => bac(p, b, t, false),
        Icone::Exporter => bac(p, b, t, true),
        Icone::Copier => copier(p, b, t, false),
        Icone::CopierEtFermer => copier(p, b, t, true),
        Icone::Supprimer => supprimer(p, b, t),
        Icone::Theme => theme(p, b, t),
        Icone::Tiroir => tiroir(p, b, t),
        Icone::Epingle => epingle(p, b, t),
        Icone::Fermer => fermer(p, b, t),
        Icone::Viseur => viseur(p, b, t),
        Icone::Fenetre => fenetre(p, b, t),
        Icone::Ecran => ecran(p, b, t),
        Icone::Image => image(p, b, t),
        Icone::Coche => p.tube(&[(4.0, 10.6), (8.2, 14.8), (16.0, 5.8)], b.plein(Vert)[1]),
        Icone::Fond => fond_degrade(p, b),
        Icone::ZoneRectangle => zone(
            p,
            b,
            icone,
            &[(3.4, 4.6), (16.6, 4.6), (16.6, 15.4), (3.4, 15.4)],
        ),
        Icone::ZoneEllipse => zone(p, b, icone, &arc((10.0, 10.0), 6.8, 0.0, TAU, 48)),
        // Ce qui se creuse dans leur plein n'est pas le bouton : un numéro, un T.
        Icone::EtapeRonde | Icone::EtapeCarree | Icone::TexteEncadre | Icone::TexteBulle => {
            super::dessiner(peintre, cadre, icone, p.couleur, b.sur_le_trait(), t)
        }
        _ => super::dessiner(peintre, cadre, icone, p.couleur, fond, t),
    }
}

// --- Les formes pleines ---------------------------------------------------------------------

impl Pinceau<'_> {
    fn avec(&self, couleur: Color32) -> Pinceau<'_> {
        Pinceau {
            peintre: self.peintre,
            origine: self.origine,
            k: self.k,
            couleur,
        }
    }

    /// Remplit `points` du dégradé `[haut, bas]`, celui de toute la grille : deux formes
    /// voisines s'y raccordent. Le polygone se voit tout entier de `pivot`. Ses bords ne sont
    /// pas lissés : un contour les couvre.
    fn remplir(&self, points: &[P], pivot: P, [haut, bas]: [Color32; 2]) {
        let mut maillage = Mesh::default();
        for &q in std::iter::once(&pivot).chain(points) {
            let teinte = melange(haut, bas, ((q.1 - 2.0) / 16.0).clamp(0.0, 1.0));
            maillage.colored_vertex(self.pt(q), teinte);
        }
        let n = points.len() as u32;
        for i in 0..n {
            maillage.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        self.peintre.add(Shape::mesh(maillage));
    }

    /// Le contour fermé de `points`, angles ronds.
    fn cerner(&self, points: &[P], epaisseur: f32) {
        if points.len() > 16 {
            return self.courbe_fermee(points, epaisseur);
        }
        let mut tour = points.to_vec();
        tour.extend(points.first());
        self.trait_(&tour, epaisseur);
    }

    /// Un objet : un plein et son contour. Il se voit tout entier de son premier point.
    fn objet(&self, points: &[P], plein: [Color32; 2], contour: f32) {
        self.remplir(points, points[0], plein);
        self.cerner(points, contour);
    }

    fn boite(&self, de: P, a: P, rayon: f32, plein: [Color32; 2], contour: f32) {
        self.objet(&arrondi(de, a, rayon), plein, contour);
    }

    fn rond(&self, centre: P, rayon: f32, plein: [Color32; 2], contour: f32) {
        self.objet(&arc(centre, rayon, 0.0, TAU, 32)[..32], plein, contour);
    }

    /// Un trait épais cerné de sa couleur : `coeur` est ce qu'il a au milieu.
    fn tube(&self, points: &[P], coeur: Color32) {
        self.trait_(points, 3.4);
        self.trait_de(points, 1.5, coeur);
    }
}

/// Un rectangle aux coins ronds, en points.
fn arrondi((x0, y0): P, (x1, y1): P, r: f32) -> Vec<P> {
    [
        ((x1 - r, y0 + r), -PI / 2.0),
        ((x1 - r, y1 - r), 0.0),
        ((x0 + r, y1 - r), PI / 2.0),
        ((x0 + r, y0 + r), PI),
    ]
    .into_iter()
    .flat_map(|(c, de)| arc(c, r, de, de + PI / 2.0, 5))
    .collect()
}

/// Une flèche pleine, sa pointe d'abord : un fût de demi-largeur `fut`, effilé vers la queue,
/// une tête longue de `longue` et large de deux fois `tete`.
fn fleche(de: P, vers: P, fut: f32, tete: f32, longue: f32) -> Vec<P> {
    let (dx, dy) = (vers.0 - de.0, vers.1 - de.1);
    let longueur = dx.hypot(dy);
    let (ux, uy) = (dx / longueur, dy / longueur);
    let en = |s: f32, n: f32| (vers.0 - ux * s - uy * n, vers.1 - uy * s + ux * n);
    vec![
        vers,
        en(longue, tete),
        en(longue - 1.0, fut),
        en(longueur, fut * 0.6),
        en(longueur, -fut * 0.6),
        en(longue - 1.0, -fut),
        en(longue, -tete),
    ]
}

/// Un outil tenu en biais, sa pointe en bas à gauche : le point à la distance `s` de
/// `pointe` le long du manche, à `n` de son axe.
fn manche(pointe: P) -> impl Fn(f32, f32) -> P {
    let d = std::f32::consts::FRAC_1_SQRT_2;
    move |s, n| (pointe.0 + d * (s + n), pointe.1 + d * (n - s))
}

// --- Les outils -----------------------------------------------------------------------------

/// Le pointeur, qui clique : il s'enfonce d'un rien, et trois éclats jaillissent de sa pointe.
fn selection(p: &Pinceau, b: Boite, t: f32) {
    let d = 1.0 * t;
    let pointeur = decaler(
        &[
            (4.8, 3.0),
            (4.8, 15.8),
            (8.1, 12.9),
            (10.4, 17.6),
            (13.2, 16.2),
            (10.9, 11.8),
            (15.2, 11.4),
        ],
        (d, d),
    );
    p.objet(&pointeur, b.plein(Bleu), 1.4);
    if t > 0.01 {
        for angle in [PI, 1.25 * PI, 1.5 * PI] {
            let en = |r: f32| (5.8 + r * angle.cos(), 4.0 + r * angle.sin());
            p.trait_de(
                &[en(2.0), en(2.0 + 1.2 * t)],
                1.3,
                b.trait_(Orange).gamma_multiply(t),
            );
        }
    }
}

/// La ligne, et ses deux poignées blanches, qui grossissent.
fn ligne(p: &Pinceau, b: Boite, t: f32) {
    let (de, a) = ((4.6, 15.4), (15.4, 4.6));
    p.tube(&[de, a], b.plein(Violet)[0]);
    for bout in [de, a] {
        p.rond(bout, 2.2 + 0.8 * t, b.papier(), 1.3);
    }
}

/// Le rectangle, tiré par son coin.
fn rectangle(p: &Pinceau, b: Boite, t: f32) {
    let coin = (lerp(16.6, 17.4, t), lerp(15.2, 16.2, t));
    p.boite((2.8, 4.4), coin, 2.0, b.pale(Vert), 2.2);
    if t > 0.01 {
        p.rond(coin, 0.4 + 1.3 * t, b.papier(), 1.1);
    }
}

/// L'ellipse, qui pivote d'un cran.
fn ellipse(p: &Pinceau, b: Boite, t: f32) {
    let points = tourner(&arc_ovale((10.0, 10.0), 7.4, 5.4), (10.0, 10.0), -0.32 * t);
    p.remplir(&points, (10.0, 10.0), b.pale(Turquoise));
    p.cerner(&points, 2.2);
}

/// Le crayon : sa mine, son bois, son corps orange, sa virole, sa gomme rose. Au survol, il
/// se soulève et laisse un trait bleu.
fn crayon(p: &Pinceau, b: Boite, t: f32) {
    let en = manche((2.9 + 0.4 * t, 17.1 - 1.0 * t));
    let l = 2.4;
    let bois = match b {
        Boite::Couleurs { .. } => [Color32::from_rgb(0xff, 0xe2, 0xb8); 2],
        Boite::Encre { .. } => b.pale(Orange),
    };
    let tranche = |de: f32, a: f32| [en(de, -l), en(a, -l), en(a, l), en(de, l)];
    let (cone, virole, gomme) = (5.0, 13.4, 15.0);
    p.remplir(
        &[en(0.0, 0.0), en(cone, -l), en(cone, l)],
        en(0.0, 0.0),
        bois,
    );
    p.remplir(&tranche(cone, virole), en(cone, -l), b.plein(Orange));
    p.remplir(&tranche(virole, gomme), en(virole, -l), [b.metal(); 2]);
    p.remplir(&tranche(gomme, 17.8), en(gomme, -l), b.plein(Rose));
    p.cerner(
        &[
            en(0.0, 0.0),
            en(cone, -l),
            en(17.8, -l),
            en(17.8, l),
            en(cone, l),
        ],
        1.2,
    );
    p.trait_(&[en(cone, -l), en(cone, l)], 0.9);
    p.polygone(&[en(-0.3, 0.0), en(1.9, -0.9), en(1.9, 0.9)], p.couleur);
    if t > 0.01 {
        let onde: Vec<P> = (0..=24)
            .map(|i| {
                let x = 11.0 * t * i as f32 / 24.0;
                (4.6 + x, 18.0 - 0.8 * (x * 1.5).sin())
            })
            .collect();
        p.courbe(&onde, 1.5, b.trait_(Bleu));
    }
}

/// Le surligneur : sa pointe biseautée, son corps jaune, et la bande qu'il étend sous lui.
fn surligneur(p: &Pinceau, b: Boite, t: f32) {
    let etendue = lerp(0.5, 1.0, t);
    p.rect_plein(
        (2.4, 15.6),
        (2.4 + 15.2 * etendue, 18.8),
        0.9,
        b.plein(Jaune)[1],
    );
    let en = manche((4.4, 14.9));
    let l = 3.0;
    let tranche = |de: f32, a: f32| [en(de, -l), en(a, -l), en(a, l), en(de, l)];
    let biseau = [en(0.4, -1.5), en(3.4, -1.9), en(3.4, 1.9), en(1.6, 1.5)];
    p.objet(&biseau, b.plein(Orange), 1.0);
    p.objet(&tranche(3.4, 6.0), b.papier(), 1.2);
    p.objet(&tranche(6.0, 14.6), b.plein(Jaune), 1.2);
}

/// Le T, plein ; au survol il s'écarte, et le curseur de saisie paraît.
fn texte(p: &Pinceau, b: Boite, t: f32) {
    let dx = -1.4 * t;
    let (barre, jambage) = (
        ((3.8 + dx, 3.2), (16.2 + dx, 7.0)),
        ((7.9 + dx, 3.2), (12.1 + dx, 16.8)),
    );
    let contour = |((x0, y0), (x1, y1)): (P, P)| {
        p.rect_plein((x0 - 0.7, y0 - 0.7), (x1 + 0.7, y1 + 0.7), 1.2, p.couleur)
    };
    contour(barre);
    contour(jambage);
    for ((x0, y0), (x1, y1)) in [barre, jambage] {
        let coins = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        p.remplir(&coins, coins[0], b.plein(Bleu));
    }
    if t > 0.01 {
        p.trait_de(
            &[(17.6, 8.6), (17.6, 17.2)],
            1.6,
            b.trait_(Rouge).gamma_multiply(t),
        );
    }
}

/// La bulle et ses trois points, qui s'écrivent l'un après l'autre.
fn phylactere(p: &Pinceau, b: Boite, t: f32) {
    let points = ovale_et_queue((10.4, 8.6), 7.6, 5.9, (3.6, 17.8));
    p.remplir(&points, (10.4, 8.6), b.plein(Rose));
    p.cerner(&points, 1.3);
    for (n, x) in [6.7, 10.4, 14.1].into_iter().enumerate() {
        let ecrit = (t * 3.0 - n as f32).clamp(0.0, 1.0);
        p.disque((x, 8.6 - 0.5 * ecrit), 1.05 + 0.5 * ecrit, b.blanc());
    }
}

/// Une mosaïque de `n` carreaux de côté, entre `de` et `a` : chacun sa couleur, qui devient
/// celle du suivant au survol.
fn mosaique(p: &Pinceau, b: Boite, t: f32, de: P, a: P, (n, m): (usize, usize)) {
    const SUITE: [(Vive, usize); 7] = [
        (Violet, 0),
        (Bleu, 0),
        (Rose, 0),
        (Violet, 1),
        (Turquoise, 0),
        (Bleu, 1),
        (Rose, 1),
    ];
    let teinte = |i: usize| {
        let (c, pale) = SUITE[i % SUITE.len()];
        if pale == 1 {
            b.pale(c)[0]
        } else {
            b.plein(c)[0]
        }
    };
    let (l, h) = ((a.0 - de.0) / n as f32, (a.1 - de.1) / m as f32);
    for i in 0..n * m {
        let coin = (de.0 + (i % n) as f32 * l, de.1 + (i / n) as f32 * h);
        p.rect_plein(
            coin,
            (coin.0 + l, coin.1 + h),
            0.0,
            melange(teinte(i), teinte(i + 2), t),
        );
    }
}

fn masque(p: &Pinceau, b: Boite, t: f32) {
    mosaique(p, b, t, (3.2, 3.2), (16.8, 16.8), (3, 3));
    p.cerner(&arrondi((2.9, 2.9), (17.1, 17.1), 1.6), 1.6);
}

/// Deux lignes de texte, un mot sous la mosaïque, et l'étincelle de ce que l'outil propose.
fn masquage_assiste(p: &Pinceau, b: Boite, t: f32) {
    p.trait_de(&[(3.0, 5.6), (10.2, 5.6)], 2.0, b.metal());
    p.trait_de(&[(3.0, 13.4), (4.8, 13.4)], 2.0, b.metal());
    mosaique(p, b, t, (7.2, 9.8), (17.2, 17.0), (3, 2));
    p.cerner(&arrondi((7.0, 9.6), (17.4, 17.2), 0.9), 1.1);
    let r = 3.6 + 0.5 * t;
    let e = 0.32 * r;
    let (x, y) = (14.6, 4.9);
    let pointes: Vec<P> = [
        (0.0, -r),
        (e, -e),
        (r, 0.0),
        (e, e),
        (0.0, r),
        (-e, e),
        (-r, 0.0),
        (-e, -e),
    ]
    .iter()
    .map(|(dx, dy)| (x + dx, y + dy))
    .collect();
    p.remplir(&pointes, (x, y), b.plein(Jaune));
    p.avec(b.trait_(Jaune)).cerner(&pointes, 0.9);
}

/// L'étape : une pastille rouge, son numéro, qui cède la place au suivant.
fn numero(p: &Pinceau, b: Boite, t: f32) {
    p.rond((10.0, 10.0), 7.7, b.plein(Rouge), 1.4);
    let monte = 1.2 * t;
    let (a, z) = (
        (1.5 - 2.0 * t).clamp(0.0, 1.0),
        (2.0 * t - 0.5).clamp(0.0, 1.0),
    );
    // Deux passes décalées d'un rien : le chiffre est gras.
    for dx in [-0.25, 0.25] {
        if a > 0.0 {
            un(
                p,
                (10.0 + dx, 10.0 - monte),
                7.6,
                b.blanc().gamma_multiply(a),
            );
        }
        if z > 0.0 {
            deux(
                p,
                (10.0 + dx, 11.2 - monte),
                7.6,
                b.blanc().gamma_multiply(z),
            );
        }
    }
}

/// Le projecteur : une image dans la nuit, et la tache de lumière qui s'y promène.
fn projecteur(p: &Pinceau, b: Boite, t: f32) {
    let nuit = match b {
        Boite::Couleurs { .. } => [
            Color32::from_rgb(0x3b, 0x37, 0x6e),
            Color32::from_rgb(0x1f, 0x1d, 0x45),
        ],
        Boite::Encre { .. } => b.pale(Jaune),
    };
    p.boite((2.2, 3.4), (17.8, 16.6), 2.2, nuit, 1.5);
    let centre = (8.2 + 3.6 * t, 10.2 - 0.6 * t);
    p.disque(centre, 4.9, melange(nuit[0], b.plein(Jaune)[0], 0.35));
    p.disque(centre, 3.7 + 0.4 * t, b.plein(Jaune)[0]);
}

/// La loupe : sa monture, son verre, son manche ; au survol, le verre et son signe grandissent.
fn loupe(p: &Pinceau, b: Boite, t: f32) {
    let centre = (8.4, 8.4);
    let rayon = 5.6 + 0.5 * t;
    let bord = centre.0 + (rayon + 0.4) * std::f32::consts::FRAC_1_SQRT_2;
    let orange = p.avec(b.trait_(Orange));
    orange.tube(
        &[(bord + 1.0, bord + 1.0), (16.6, 16.6)],
        b.plein(Orange)[0],
    );
    p.rond(centre, rayon, b.pale(Turquoise), 2.0);
    let bras = 2.2 + 0.7 * t;
    p.trait_(
        &[(centre.0 - bras, centre.1), (centre.0 + bras, centre.1)],
        1.7,
    );
    p.trait_(
        &[(centre.0, centre.1 - bras), (centre.0, centre.1 + bras)],
        1.7,
    );
}

/// Le tampon : sa poignée, son pied, l'encre qu'il laisse ; il descend, elle se marque.
fn tampon(p: &Pinceau, b: Boite, t: f32) {
    let d = 1.5 * t;
    p.trait_de(
        &[(4.4, 17.4), (15.6, 17.4)],
        2.0,
        melange(b.pale(Rouge)[0], b.trait_(Rouge), 0.35 + 0.65 * t),
    );
    p.objet(
        &decaler(
            &[(8.5, 6.0), (11.5, 6.0), (12.8, 10.8), (7.2, 10.8)],
            (0.0, d),
        ),
        b.plein(Rose),
        1.2,
    );
    p.rond((10.0, 4.7 + d), 3.0, b.plein(Rose), 1.2);
    p.boite((3.4, 10.4 + d), (16.6, 14.2 + d), 1.2, b.plein(Orange), 1.2);
}

/// Le tableau dans son cadre, qui s'élargit : un ciel, un soleil, une colline.
fn cadre_(p: &Pinceau, b: Boite, t: f32) {
    let e = 0.8 * t;
    p.boite(
        (2.6 - e, 2.6 - e),
        (17.4 + e, 17.4 + e),
        1.6,
        b.plein(Orange),
        1.2,
    );
    paysage(p, b, (5.6, 5.6), (14.4, 14.4), 0.0);
    p.cerner(&[(5.6, 5.6), (14.4, 5.6), (14.4, 14.4), (5.6, 14.4)], 1.0);
}

/// Un ciel, un soleil levé de `leve`, une colline, entre `de` et `a`.
fn paysage(p: &Pinceau, b: Boite, de: P, a: P, leve: f32) {
    let (l, h) = (a.0 - de.0, a.1 - de.1);
    let en = |x: f32, y: f32| (de.0 + x * l, de.1 + y * h);
    p.remplir(&[de, (a.0, de.1), a, (de.0, a.1)], de, b.pale(Bleu));
    p.disque(en(0.7, 0.34 - leve), 0.14 * h, b.plein(Jaune)[1]);
    let colline = [
        en(0.0, 1.0),
        en(0.0, 0.74),
        en(0.34, 0.42),
        en(0.66, 0.8),
        en(0.8, 0.68),
        en(1.0, 0.86),
        en(1.0, 1.0),
    ];
    p.remplir(&colline, en(0.5, 1.0), b.plein(Vert));
}

/// Les deux équerres du recadreur, qui se referment sur l'image.
fn rogner(p: &Pinceau, b: Boite, t: f32) {
    let e = 1.0 * t;
    let (bas, haut) = (5.8 + e, 14.2 - e);
    p.rect_plein((bas, bas), (haut, haut), 0.0, b.pale(Vert)[0]);
    let coeur = b.plein(Vert)[0];
    p.tube(&[(bas, 2.6), (bas, haut), (17.4, haut)], coeur);
    p.tube(&[(2.6, bas), (haut, bas), (haut, 17.4)], coeur);
}

// --- Le fichier et l'historique -------------------------------------------------------------

/// Le demi-tour d'annuler, ou celui de rétablir, qui tourne dans son sens.
fn demi_tour(p: &Pinceau, b: Boite, t: f32, retablir: bool) {
    let mut corps = vec![(7.0, 7.6), (11.8, 7.6)];
    corps.extend(arc((11.8, 11.8), 4.2, -PI / 2.0, PI / 2.0, 20));
    corps.push((6.8, 16.0));
    let pointe = vec![(2.8, 7.6), (8.0, 3.2), (8.0, 12.0)];
    let placer = |points: &[P]| {
        let sens = if retablir { 1.0 } else { -1.0 };
        let vus: Vec<P> = points
            .iter()
            .map(|&(x, y)| if retablir { (20.0 - x, y) } else { (x, y) })
            .collect();
        tourner(&vus, (10.0, 10.5), 0.22 * t * sens)
    };
    let corps = placer(&corps);
    p.courbe(&corps, 3.6, p.couleur);
    p.courbe(&corps, 1.6, b.plein(Orange)[1]);
    p.objet(&placer(&pointe), b.plein(Orange), 1.2);
}

/// Le dossier, sa feuille, et son rabat qui s'ouvre.
fn ouvrir(p: &Pinceau, b: Boite, t: f32) {
    let dos = [
        (2.4, 16.0),
        (2.4, 4.2),
        (7.8, 4.2),
        (9.4, 6.2),
        (16.4, 6.2),
        (16.4, 16.0),
    ];
    p.remplir(&dos, (9.4, 15.0), b.plein(Orange));
    p.cerner(&dos, 1.2);
    p.rect_plein((4.4, 7.4 - 0.8 * t), (14.6, 13.0), 0.4, b.papier()[0]);
    let o = 1.8 * t;
    p.objet(
        &[
            (2.4, 16.4),
            (4.6 + 0.4 * t, 9.4 + o),
            (18.2, 9.4 + o),
            (16.2, 16.4),
        ],
        b.plein(Jaune),
        1.2,
    );
}

/// Le bac, et la flèche qui y entre (enregistrer) ou qui en sort (exporter).
fn bac(p: &Pinceau, b: Boite, t: f32, sortir: bool) {
    let bleu = p.avec(b.trait_(Bleu));
    bleu.tube(
        &[(3.2, 12.4), (3.2, 16.6), (16.8, 16.6), (16.8, 12.4)],
        b.plein(Bleu)[0],
    );
    let (de, vers, d, couleur) = if sortir {
        ((10.0, 12.8), (10.0, 2.6), -1.4 * t, Violet)
    } else {
        ((10.0, 2.2), (10.0, 12.2), 1.2 * t, Vert)
    };
    let fleche = decaler(&fleche(de, vers, 1.6, 4.2, 5.6), (0.0, d));
    p.objet(&fleche, b.plein(couleur), 1.1);
}

/// Deux feuilles, celle de devant qui glisse ; `fermer` : une croix sur la seconde.
fn copier(p: &Pinceau, b: Boite, t: f32, fermer: bool) {
    let (a, d) = (-0.5 * t, 0.7 * t);
    p.boite(
        (2.8 + a, 2.6 + a),
        (12.4 + a, 13.4 + a),
        1.8,
        b.plein(Bleu),
        1.3,
    );
    let (x, y) = (7.4 + d, 6.4 + d);
    p.boite((x, y), (x + 9.6, y + 10.8), 1.8, b.papier(), 1.3);
    let ecrit = match b {
        Boite::Couleurs { .. } => b.plein(Bleu)[1],
        Boite::Encre { fond, .. } => fond,
    };
    let lignes: &[(f32, f32)] = if fermer {
        &[(3.0, 6.6), (5.4, 3.4)]
    } else {
        &[(3.0, 6.6), (5.4, 6.6), (7.8, 4.6)]
    };
    for &(h, l) in lignes {
        p.trait_de(&[(x + 2.8, y + h), (x + l, y + h)], 1.2, ecrit);
    }
    if fermer {
        let c = (14.6, 14.6);
        let (plein, croix) = match b {
            Boite::Couleurs { .. } => (b.plein(Rouge), Color32::WHITE),
            Boite::Encre { encre, fond } => ([fond; 2], encre),
        };
        p.avec(b.trait_(Rouge)).rond(c, 3.9, plein, 1.1);
        let r = 1.5;
        p.trait_de(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 1.3, croix);
        p.trait_de(&[(c.0 + r, c.1 - r), (c.0 - r, c.1 + r)], 1.3, croix);
    }
}

/// La corbeille, dont le couvercle se soulève.
fn supprimer(p: &Pinceau, b: Boite, t: f32) {
    p.objet(
        &[(4.6, 7.4), (15.4, 7.4), (14.3, 17.6), (5.7, 17.6)],
        b.plein(Rouge),
        1.3,
    );
    for (haut, bas) in [(8.2, 8.5), (11.8, 11.5)] {
        p.trait_de(&[(haut, 10.0), (bas, 15.0)], 1.4, b.blanc());
    }
    let place = |points: &[P]| tourner(&decaler(points, (0.0, -0.4 * t)), (3.4, 6.2), -0.2 * t);
    p.trait_(
        &place(&[(7.6, 5.0), (7.6, 3.4), (12.4, 3.4), (12.4, 5.0)]),
        1.5,
    );
    p.objet(
        &place(&[(3.4, 5.0), (16.6, 5.0), (16.6, 7.2), (3.4, 7.2)]),
        b.plein(Rouge),
        1.2,
    );
}

/// La palette du peintre, ses couleurs, le trou du pouce.
fn theme(p: &Pinceau, b: Boite, t: f32) {
    let points = arc_ovale((10.0, 10.0), 8.2, 7.0);
    p.remplir(&points, (10.0, 10.0), b.papier());
    p.cerner(&points, 1.4);
    let r = 1.7 + 0.35 * t;
    for (c, couleur) in [
        ((5.4, 10.4), Rouge),
        ((7.4, 6.4), Jaune),
        ((11.8, 5.8), Vert),
        ((15.0, 8.8), Bleu),
    ] {
        let teinte = match b {
            Boite::Couleurs { .. } => couleur.plein(),
            Boite::Encre { fond, .. } => fond,
        };
        p.disque(c, r, teinte);
    }
    p.disque((11.6, 13.2), 1.7, p.couleur);
}

/// La fenêtre et son tiroir, qui s'ouvre d'un cran, deux captures dedans.
fn tiroir(p: &Pinceau, b: Boite, t: f32) {
    let points = arrondi((2.4, 3.6), (17.6, 16.4), 1.8);
    p.remplir(&points, (10.0, 10.0), b.papier());
    let bord = 8.0 + 1.6 * t;
    let volet = [(2.8, 3.8), (bord, 3.8), (bord, 16.2), (2.8, 16.2)];
    p.remplir(&volet, volet[0], b.plein(Turquoise));
    for y in [6.0, 10.6] {
        p.rect_plein((4.2, y), (bord - 1.4, y + 3.2), 0.4, b.blanc());
    }
    p.trait_(&[(bord, 3.6), (bord, 16.4)], 1.2);
    p.cerner(&points, 1.4);
}

/// La punaise, sa tête rouge et son aiguille ; elle s'enfonce.
fn epingle(p: &Pinceau, b: Boite, t: f32) {
    let d = 1.5 * t;
    p.trait_de(&[(10.0, 12.0 + d), (10.0, 18.4)], 1.7, b.metal());
    p.objet(
        &decaler(
            &[(7.8, 4.6), (12.2, 4.6), (12.4, 8.6), (7.6, 8.6)],
            (0.0, d),
        ),
        b.plein(Rouge),
        1.2,
    );
    p.objet(
        &decaler(
            &[(7.4, 8.4), (12.6, 8.4), (15.6, 12.2), (4.4, 12.2)],
            (0.0, d),
        ),
        b.plein(Rouge),
        1.2,
    );
    p.boite((6.2, 2.2 + d), (13.8, 4.8 + d), 1.0, b.plein(Rouge), 1.2);
}

/// Une pastille rouge et sa croix, qui tourne d'un quart de tour.
fn fermer(p: &Pinceau, b: Boite, t: f32) {
    p.rond((10.0, 10.0), 7.7, b.plein(Rouge), 1.4);
    for branche in [[(7.0, 7.0), (13.0, 13.0)], [(13.0, 7.0), (7.0, 13.0)]] {
        p.trait_de(
            &tourner(&branche, (10.0, 10.0), PI / 4.0 * t),
            2.0,
            b.blanc(),
        );
    }
}

// --- Les modes de capture -------------------------------------------------------------------

/// Les quatre coins du viseur, qui se resserrent sur la zone.
fn viseur(p: &Pinceau, b: Boite, t: f32) {
    let r = 1.0 * t;
    let (de, a, bras) = (2.8 + r, 17.2 - r, 3.6);
    p.rect_plein(
        (de + 1.8, de + 1.8),
        (a - 1.8, a - 1.8),
        1.4,
        b.pale(Turquoise)[0],
    );
    for (x, sx) in [(de, 1.0), (a, -1.0)] {
        for (y, sy) in [(de, 1.0), (a, -1.0)] {
            p.trait_(&[(x + sx * bras, y), (x, y), (x, y + sy * bras)], 2.4);
        }
    }
    p.disque((10.0, 10.0), 1.8 + 0.6 * t, b.plein(Rouge)[1]);
}

/// La fenêtre, sa barre de titre et ses trois boutons ; au survol, le cadre de la sélection
/// se pose autour d'elle.
fn fenetre(p: &Pinceau, b: Boite, t: f32) {
    let (de, a) = ((2.9, 3.9), (17.1, 16.1));
    let points = arrondi(de, a, 1.8);
    p.remplir(&points, (10.0, 10.0), b.papier());
    let barre = [
        (de.0 + 0.3, de.1),
        (a.0 - 0.3, de.1),
        (a.0 - 0.3, 8.2),
        (de.0 + 0.3, 8.2),
    ];
    p.remplir(&barre, barre[0], b.plein(Violet));
    for (x, c) in [(5.5, Rouge), (8.0, Jaune), (10.5, Vert)] {
        let teinte = match b {
            Boite::Couleurs { .. } => c.plein(),
            Boite::Encre { fond, .. } => fond,
        };
        p.disque((x, 6.1), 1.0, teinte);
    }
    p.cerner(&points, 1.4);
    if t > 0.01 {
        let e = 1.6 * t;
        p.rect_trait(
            (de.0 - e, de.1 - e),
            (a.0 + e, a.1 + e),
            2.0 + e,
            1.1,
            b.trait_(Orange).gamma_multiply(t),
        );
    }
}

/// L'écran sur son pied ; au survol, il s'allume.
fn ecran(p: &Pinceau, b: Boite, t: f32) {
    p.trait_de(&[(10.0, 14.0), (10.0, 17.2)], 2.6, b.metal());
    p.trait_de(&[(6.4, 17.4), (13.6, 17.4)], 2.0, b.metal());
    let allume = b.plein(Vert).map(|c| melange(c, b.papier()[0], 0.45 * t));
    p.boite((2.2, 2.8), (17.8, 13.8), 1.6, allume, 1.6);
    let reflet = [(5.0, 10.4), (9.2, 5.4)];
    p.trait_de(&reflet, 1.3, b.blanc());
    p.trait_de(
        &decaler(&[(5.0, 10.4), (7.4, 7.5)], (3.2, 0.6)),
        1.3,
        b.blanc(),
    );
}

// --- Les réglages ---------------------------------------------------------------------------

/// L'image entière, son soleil qui se lève.
fn image(p: &Pinceau, b: Boite, t: f32) {
    paysage(p, b, (2.8, 4.0), (17.2, 16.0), 0.06 * t);
    p.cerner(&arrondi((2.6, 3.8), (17.4, 16.2), 1.0), 1.5);
}

/// Une capture posée sur un fond dégradé, d'un coin à l'autre.
fn fond_degrade(p: &Pinceau, b: Boite) {
    let (de, a) = ((2.6, 2.6), (17.4, 17.4));
    let points = arrondi(de, a, 2.2);
    p.remplir(
        &points,
        (10.0, 10.0),
        [b.plein(Violet)[0], b.plein(Rose)[1]],
    );
    p.cerner(&points, 1.3);
    p.boite((6.2, 6.6), (13.8, 13.4), 0.8, b.papier(), 1.0);
}

/// Une zone à tracer : son pointillé, sur l'aire qu'il prend.
fn zone(p: &Pinceau, b: Boite, icone: Icone, points: &[P]) {
    p.remplir(points, (10.0, 10.0), b.pale(Vive::de(icone)));
    p.pointilles(points, true);
}

#[cfg(test)]
mod tests {
    use eframe::egui::epaint::ColorMode;
    use eframe::egui::{Context, Pos2, RawInput, Vec2};

    use super::super::tests::TOUTES;
    use super::*;

    const CADRE: Rect = Rect {
        min: Pos2::new(100.0, 100.0),
        max: Pos2::new(120.0, 120.0),
    };

    const CLAIRE: Boite = Boite::Couleurs { sombre: false };
    const SOMBRE: Boite = Boite::Couleurs { sombre: true };

    /// Celles qu'un bouton flottant montre, et qui ont leur dessin ici : les outils, les modes
    /// de capture, le fichier, l'historique et les sorties.
    const DESSINEES: [Icone; 32] = [
        Icone::Selection,
        Icone::Fleche,
        Icone::Ligne,
        Icone::Rectangle,
        Icone::Ellipse,
        Icone::Crayon,
        Icone::Surligneur,
        Icone::Texte,
        Icone::Phylactere,
        Icone::Masque,
        Icone::MasquageAssiste,
        Icone::Numero,
        Icone::Projecteur,
        Icone::Loupe,
        Icone::Tampon,
        Icone::Cadre,
        Icone::Rogner,
        Icone::Annuler,
        Icone::Retablir,
        Icone::Ouvrir,
        Icone::Enregistrer,
        Icone::Exporter,
        Icone::Copier,
        Icone::CopierEtFermer,
        Icone::Supprimer,
        Icone::Theme,
        Icone::Tiroir,
        Icone::Epingle,
        Icone::Fermer,
        Icone::Viseur,
        Icone::Fenetre,
        Icone::Ecran,
    ];

    fn formes(icone: Icone, boite: Boite, t: f32) -> Vec<Shape> {
        let ctx = Context::default();
        let mut sortie = ctx.run_ui(RawInput::default(), |ui| {
            dessiner(ui.painter(), CADRE, icone, boite, Color32::GRAY, t);
        });
        sortie.textures_delta.clear();
        sortie.shapes.into_iter().map(|c| c.shape).collect()
    }

    /// Les couleurs saturées que posent ces formes, chacune une fois.
    fn teintes(formes: &[Shape]) -> Vec<[u8; 3]> {
        let mut vues = Vec::new();
        let mut voir = |c: Color32| {
            let [r, g, b, a] = c.to_array();
            let vive = r.max(g).max(b) - r.min(g).min(b) > 60;
            if a == 255 && vive && !vues.contains(&[r, g, b]) {
                vues.push([r, g, b]);
            }
        };
        for forme in formes {
            match forme {
                Shape::Mesh(m) => m.vertices.iter().for_each(|v| voir(v.color)),
                Shape::Circle(c) => voir(c.fill),
                Shape::Rect(r) => {
                    voir(r.fill);
                    voir(r.stroke.color);
                }
                Shape::LineSegment { stroke, .. } => voir(stroke.color),
                Shape::Path(chemin) => {
                    voir(chemin.fill);
                    if let ColorMode::Solid(c) = chemin.stroke.color {
                        voir(c);
                    }
                }
                _ => {}
            }
        }
        vues
    }

    #[test]
    fn chaque_icone_vive_reste_dans_son_carre_tout_au_long_de_son_geste() {
        let mut echecs = Vec::new();
        for icone in TOUTES {
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let formes = formes(icone, CLAIRE, t);
                assert!(!formes.is_empty(), "{icone:?} ne dessine rien");
                let etendue = formes
                    .iter()
                    .map(Shape::visual_bounding_rect)
                    .fold(Rect::NOTHING, Rect::union);
                if !CADRE.expand(0.01).contains_rect(etendue) {
                    let e = etendue.translate(-CADRE.min.to_vec2());
                    echecs.push(format!("{icone:?} à t = {t} déborde : {e:?}"));
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// L'issue #87 : de vraies icônes, en plusieurs couleurs, et non plus le trait d'une seule
    /// encre ; et chacune garde son geste (issue #7).
    #[test]
    fn chaque_icone_dessinee_a_plusieurs_couleurs_et_fait_son_geste() {
        for icone in DESSINEES {
            for boite in [CLAIRE, SOMBRE] {
                let repos = formes(icone, boite, 0.0);
                let vues = teintes(&repos);
                assert!(vues.len() >= 2, "{icone:?} n'a que {vues:?}");
                assert_ne!(
                    repos,
                    formes(icone, boite, 1.0),
                    "{icone:?} ne bouge pas au survol"
                );
            }
        }
    }

    /// D'une encre, une icône n'en pose pas d'autre : un bouton éteint ne reste pas coloré.
    #[test]
    fn d_une_encre_aucune_couleur_ne_reste() {
        let eteinte = Boite::Encre {
            encre: Color32::from_gray(120),
            fond: Color32::from_gray(240),
        };
        for icone in TOUTES {
            for t in [0.0, 1.0] {
                let vues = teintes(&formes(icone, eteinte, t));
                assert!(vues.is_empty(), "{icone:?} garde {vues:?}");
            }
        }
    }

    /// La planche du jeu, pour la regarder : chaque icône, au repos et au bout de son geste.
    /// `CAPTURE_CRAFT_PLANCHE=chemin.ppm cargo test -p ccraft-app planche -- --ignored`
    #[test]
    #[ignore = "écrit une image, pour l'œil"]
    fn planche() {
        let Ok(chemin) = std::env::var("CAPTURE_CRAFT_PLANCHE") else {
            return;
        };
        const CASE: f32 = 34.0;
        const DENSITE: f32 = 3.0;
        const COLONNES: usize = 16;
        let vues: Vec<(Icone, f32)> = DESSINEES
            .iter()
            .flat_map(|&i| [(i, 0.0), (i, 1.0)])
            .chain(
                TOUTES
                    .iter()
                    .filter(|i| !DESSINEES.contains(i))
                    .map(|&i| (i, 0.0)),
            )
            .collect();
        let lignes = vues.len().div_ceil(COLONNES);
        let taille = Vec2::new(COLONNES as f32 * CASE, 2.0 * lignes as f32 * CASE);
        let ctx = Context::default();
        ctx.set_pixels_per_point(DENSITE);
        let mut sortie = ctx.run_ui(RawInput::default(), |ui| {
            let peintre = ui.ctx().layer_painter(eframe::egui::LayerId::background());
            for (moitie, sombre) in [false, true].into_iter().enumerate() {
                let j = Jetons::releves(crate::apparence::Systeme::MacOs, sombre);
                for (n, &(icone, t)) in vues.iter().enumerate() {
                    let coin = Vec2::new(
                        (n % COLONNES) as f32 * CASE,
                        (n / COLONNES + moitie * lignes) as f32 * CASE,
                    );
                    let case = Rect::from_min_size(coin.to_pos2(), Vec2::splat(CASE));
                    let fond = crate::flottant::teinte(
                        &j,
                        Vive::de(icone),
                        crate::flottant::Etat::default(),
                    );
                    peintre.rect_filled(case, 0.0, j.toile);
                    crate::flottant::poser(&peintre, case.shrink(1.0), 8, &fond);
                    let carre = Rect::from_center_size(case.center(), Vec2::splat(23.0));
                    dessiner(&peintre, carre, icone, Boite::vive(&j), fond.fond, t);
                }
            }
        });
        sortie.textures_delta.clear();
        let (l, h) = ((taille.x * DENSITE) as usize, (taille.y * DENSITE) as usize);
        let mut pixels = vec![0.0f32; l * h * 3];
        super::super::remplir_les_triangles(&ctx, sortie.shapes, DENSITE, (l, h), |i, c| {
            for (k, v) in [c[0], c[1], c[2]].into_iter().enumerate() {
                let q = &mut pixels[i * 3 + k];
                *q = v + *q * (1.0 - c[3]);
            }
        });
        let mut octets = format!("P6\n{l} {h}\n255\n").into_bytes();
        octets.extend(
            pixels
                .iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8),
        );
        std::fs::write(chemin, octets).unwrap();
    }

    #[test]
    fn un_reglage_garde_son_dessin_dans_la_couleur_de_son_outil() {
        let vues = teintes(&formes(Icone::Epaisseur(1), CLAIRE, 0.0));
        let [r, g, b, _] = Vive::de(Icone::Ligne).trait_(false).to_array();
        assert_eq!(vues, [[r, g, b]]);
    }
}
