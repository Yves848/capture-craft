//! Les icônes de l'application (issue #89, ADR 0067). Ce qui nomme une action, un outil ou une
//! chose vient d'un jeu publié, au trait et calé sur les pixels ([`masques`]). Ce qui montre un
//! style — une épaisseur, une pointe de flèche, une forme de bulle — est un échantillon de ce qu'on
//! obtiendra : il se dessine ici, sur une grille de 20 unités, au trait de 1,5 unité, bouts et
//! angles ronds.

pub mod masques;

use std::f32::consts::{PI, TAU};

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Ce que l'interface sait dessiner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icone {
    Selection,
    Fleche,
    Ligne,
    Rectangle,
    Ellipse,
    Crayon,
    Surligneur,
    Texte,
    Masque,
    /// L'outil des étapes numérotées : un cercle et son numéro, qui passe au suivant.
    Numero,
    /// L'outil projecteur (issue #44) : une image voilée, percée d'une tache de lumière.
    Projecteur,
    /// L'outil loupe (issue #44) : un détail, et la lentille qui l'agrandit.
    Loupe,
    Ouvrir,
    Enregistrer,
    Annuler,
    Retablir,
    Copier,
    CopierEtFermer,
    Exporter,
    Supprimer,
    /// Une épaisseur de trait : 0, 1 ou 2, de la plus fine à la plus épaisse.
    Epaisseur(u8),
    /// Une taille de texte : 0, 1 ou 2, de la plus petite à la plus grande.
    TailleTexte(u8),
    /// Un grain de mosaïque : 0, 1 ou 2, du plus fin au plus gros.
    Grain(u8),
    Aplat,
    /// La pixelisation : des carreaux qui gardent la forme floue de ce qu'ils couvrent.
    Pixelisation,
    /// Les formes d'une zone de masque ou de sélection, en pointillé : ce sont des choix,
    /// elles ne font pas de geste.
    ZoneRectangle,
    ZoneEllipse,
    /// Un polygone, sommet par sommet.
    ZoneLasso,
    /// Un tracé à main levée, refermé.
    ZoneLibre,
    /// Une étape en disque, ou en carré aux coins arrondis : la pastille pleine, son numéro
    /// en creux.
    EtapeRonde,
    EtapeCarree,
    /// Une taille d'étape : 0, 1 ou 2, de la plus petite à la plus grande ; carrée ou ronde.
    TailleEtape(u8, bool),
    /// Un de moins, un de plus : le numéro de l'étape suivante.
    Moins,
    Plus,
    Image,
    /// Plusieurs images l'une sur l'autre : toute la bibliothèque.
    Images,
    /// Un projet de la bibliothèque.
    Dossier,
    /// Ce qui n'est dans aucun projet.
    Archive,
    /// Les bascules de la toile : les règles, la grille, l'aimant.
    Regles,
    Grille,
    Aimant,
    Coche,
    Alerte,
    /// Les quatre coins d'un viseur : capturer une zone.
    Viseur,
    /// Une fenêtre et sa barre de titre : capturer une fenêtre.
    Fenetre,
    /// Un écran sur son pied : capturer l'écran entier (issue #59).
    Ecran,
    /// Une punaise : épingler l'image au-dessus de tout (issue #36).
    Epingle,
    Fermer,
    /// Une loupe : le champ de recherche de la bibliothèque. Elle ne désigne pas une action,
    /// elle ne fait pas de geste.
    Chercher,
    /// L'outil cadre (issue #18) : un tableau dans son cadre.
    Cadre,
    /// L'outil « recadrer » (issue #83) : les deux équerres d'un recadreur, qui se referment au
    /// survol.
    Rogner,
    /// Les styles de cadre, dans la barre de réglages. Ils ne font pas de geste : ce sont
    /// des choix, pas des actions.
    SansCadre,
    Filet,
    Ombre,
    Dechire,
    Relief,
    PassePartout,
    /// Les coins arrondis d'un cadre.
    Coins,
    /// Un fond blanc sous le cadre, plutôt que transparent.
    FondBlanc,
    /// Un relief en creux.
    Creux,
    /// Un côté déchiré : 0 haut, 1 droite, 2 bas, 3 gauche.
    Cote(u8),
    /// Une fenêtre et son tiroir, à gauche : la bibliothèque dans l'éditeur.
    Tiroir,
    /// Trois curseurs : les réglages. Au survol, ils glissent.
    Reglages,
    /// Les styles de la flèche (issues #43 et #75) — classique, Standard, Fancy, Curved,
    /// Double —, et ses bascules : courbe, à double pointe. Ce sont des choix, ils ne font
    /// pas de geste.
    FlechePleine,
    FlecheEffilee,
    FlecheElegante,
    FlecheEnArc,
    FlecheEnArcDouble,
    FlecheCourbe,
    DoublePointe,
    /// Les styles du texte : à liseré, simple, encadré, en bulle.
    TexteContour,
    TexteSimple,
    TexteEncadre,
    TexteBulle,
    /// La densité du voile des projecteurs : 0, 1 ou 2, du plus léger au plus dense.
    Voile(u8),
    /// Le grossissement d'une loupe : 0, 1 ou 2 — ×2, ×3, ×4.
    Grossissement(u8),
    /// Le style de cadre « fond » (issue #44) : la capture posée sur un dégradé.
    Fond,
    /// L'outil bulle (issue #46) : une bulle de bande dessinée.
    Phylactere,
    /// Les réglages de la bulle : sa forme (0 arrondie, 1 rectangle, 2 ovale, 3 nuage,
    /// 4 cri), sa queue (0 pointe, 1 courbe, 2 pensée, 3 trait), son habillage (0 bord,
    /// 1 ombre), et l'alignement des lignes d'un texte (0 gauche, 1 centre, 2 droite).
    FormeDeBulle(u8),
    Queue(u8),
    Habillage(u8),
    AlignementTexte(u8),
    /// Ce qui relie une loupe à son détail (issue #45) : 0 rien, puis net, pointillé,
    /// faisceau, bulle, éclair.
    Lien(u8),
    /// Aligner (issue #49) : 0 gauches, 1 centres, 2 droites, 3 hauts, 4 milieux, 5 bas.
    Aligner(u8),
    /// Répartir : 0 à l'horizontale, 1 à la verticale.
    Repartir(u8),
    /// Par rapport à quoi : 0 la sélection, 1 l'image, 2 les repères.
    Reference(u8),
    /// L'outil tampon (issue #53) : un tampon encreur, son empreinte dessous. Au survol, il
    /// s'abaisse, et l'empreinte fonce.
    Tampon,
    /// L'opacité d'un tampon : 0 pleine, 1 aux trois quarts, 2 à moitié, 3 au quart.
    Opacite(u8),
    /// Le thème : une palette de peintre, ses couleurs et le trou du pouce (issue #64).
    Theme,
    /// Le masquage assisté (issue #62) : une ligne de texte dont un mot est sous une
    /// mosaïque, et l'étincelle de ce que l'outil propose de lui-même. Au survol, l'étincelle
    /// grandit et la mosaïque change de teinte.
    MasquageAssiste,
    /// L'enregistrement de l'écran (issue #317) : ses deux formats, le son du bureau, pris ou
    /// non, ce qui le lance et l'arrête ; et la lecture de ce qu'il a donné.
    Gif,
    Video,
    Son,
    SonCoupe,
    EnregistrerLEcran,
    Arreter,
    Lire,
}

/// L'épaisseur du trait, en unités de la grille.
const TRAIT: f32 = 1.5;

/// Ce que prend `icone` là où rien n'impose sa taille, en points : 24 pour une icône du jeu, 20 pour
/// un échantillon ; celui d'une flèche est plus large que haut, comme elle.
pub fn taille(icone: Icone) -> Vec2 {
    if masques::existe(icone) {
        Vec2::splat(24.0)
    } else {
        grille(icone)
    }
}

/// La grille d'un échantillon, en unités.
fn grille(icone: Icone) -> Vec2 {
    match icone {
        Icone::FlechePleine
        | Icone::FlecheEffilee
        | Icone::FlecheElegante
        | Icone::FlecheEnArc
        | Icone::FlecheEnArcDouble => Vec2::new(LARGE, 20.0),
        _ => Vec2::splat(20.0),
    }
}

/// La largeur de la grille d'un style de flèche.
const LARGE: f32 = 34.0;

/// Dessine `icone` au milieu de `cadre`, de `couleur`. `fond` est la couleur sur laquelle elle est
/// posée : un échantillon dont une partie en cache une autre la peint avec.
pub fn dessiner(peintre: &Painter, cadre: Rect, icone: Icone, couleur: Color32, fond: Color32) {
    if masques::dessiner(peintre, cadre, icone, couleur) {
        return;
    }
    let grille = grille(icone);
    let k = (cadre.width() / grille.x).min(cadre.height() / grille.y);
    // Sur un pixel entier : un trait droit y tient, sans baver sur ses voisins.
    let ppp = peintre.ctx().pixels_per_point();
    let coin = cadre.center() - grille * k / 2.0;
    let origine = Pos2::new((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
    let p = Pinceau {
        peintre,
        origine,
        k,
        couleur,
    };
    match icone {
        Icone::Epaisseur(n) => epaisseur(&p, n),
        Icone::TailleTexte(n) => taille_de_texte(&p, n),
        Icone::Grain(n) => grain(&p, n),
        Icone::Aplat => aplat(&p),
        Icone::Pixelisation => pixelisation(&p),
        Icone::ZoneRectangle => {
            p.pointilles(&[(3.4, 4.6), (16.6, 4.6), (16.6, 15.4), (3.4, 15.4)], true)
        }
        Icone::ZoneEllipse => p.pointilles(&arc((10.0, 10.0), 6.8, 0.0, TAU, 48), false),
        Icone::ZoneLasso => zone_lasso(&p),
        Icone::ZoneLibre => zone_libre(&p),
        Icone::EtapeRonde => pastille(&p, false, fond),
        Icone::EtapeCarree => pastille(&p, true, fond),
        Icone::TailleEtape(n, carree) => taille_d_etape(&p, n, carree),
        Icone::SansCadre => sans_cadre(&p),
        Icone::Filet => filet(&p),
        Icone::Ombre => ombre(&p, fond),
        Icone::Dechire => dechire(&p),
        Icone::Relief => relief(&p, false),
        Icone::Creux => relief(&p, true),
        Icone::PassePartout => passe_partout(&p, fond),
        Icone::Coins => coins(&p),
        Icone::FondBlanc => fond_blanc(&p),
        Icone::Cote(n) => cote(&p, n),
        Icone::FlechePleine => fleche_pleine(&p),
        Icone::FlecheEffilee => fleche_effilee(&p),
        Icone::FlecheElegante => fleche_elegante(&p),
        Icone::FlecheEnArc => fleche_en_arc(&p, false),
        Icone::FlecheEnArcDouble => fleche_en_arc(&p, true),
        Icone::FlecheCourbe => fleche_courbe(&p),
        Icone::DoublePointe => double_pointe(&p),
        Icone::TexteContour => lettre_t(&p, Some(fond), false),
        Icone::TexteSimple => lettre_t(&p, None, false),
        Icone::TexteEncadre => lettre_t(&p, Some(fond), true),
        Icone::TexteBulle => bulle(&p, fond),
        Icone::Voile(n) => voile(&p, n, fond),
        Icone::Grossissement(n) => grossissement(&p, n),
        Icone::Fond => fond_degrade(&p, fond),
        Icone::FormeDeBulle(n) => forme_de_bulle(&p, n),
        Icone::Queue(n) => queue(&p, n),
        Icone::Habillage(n) => habillage(&p, n, fond),
        Icone::Lien(n) => lien(&p, n, fond),
        Icone::Reference(n) => reference(&p, n),
        Icone::Opacite(n) => opacite(&p, n),
        // Celles-là ont leur masque.
        _ => {}
    }
}

/// Une opacité : un carré plein, d'autant plus pâle qu'il est transparent, dans son filet.
fn opacite(p: &Pinceau, n: u8) {
    let alpha = [1.0, 0.7, 0.45, 0.2][n.min(3) as usize];
    p.rect_plein((3.6, 3.6), (16.4, 16.4), 2.0, p.estompee(alpha));
    p.rect((3.6, 3.6), (16.4, 16.4), 2.0, None);
}

type P = (f32, f32);

// --- La bulle, la loupe liée, la mise en page (issues #45 à #49) ---------------------------

/// Les formes d'une bulle, au trait.
fn forme_de_bulle(p: &Pinceau, n: u8) {
    match n {
        0 => p.rect((3.0, 4.2), (17.0, 15.8), 3.6, None),
        1 => p.rect((3.0, 4.2), (17.0, 15.8), 0.4, None),
        2 => p.courbe_fermee(&arc_ovale((10.0, 10.0), 7.4, 5.6), TRAIT),
        3 => {
            // Des festons autour d'un ovale : un arc vers l'extérieur d'un point au suivant,
            // chacun tracé seul. D'une seule ligne fermée, chaque creux ferait une pointe
            // d'onglet hors de l'icône.
            let (c, rx, ry, n) = ((10.0, 10.2), 5.9, 4.2, 7);
            let sur = |i: usize| {
                let a = i as f32 / n as f32 * TAU;
                (c.0 + rx * a.cos(), c.1 + ry * a.sin())
            };
            let eloignement = |q: P| ((q.0 - c.0) / rx).powi(2) + ((q.1 - c.1) / ry).powi(2);
            for i in 0..n {
                let (a, b) = (sur(i), sur(i + 1));
                let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let r = (b.0 - a.0).hypot(b.1 - a.1) / 2.0;
                let depart = (a.1 - m.1).atan2(a.0 - m.0);
                let quart = depart + PI / 2.0;
                let dehors =
                    eloignement((m.0 + r * quart.cos(), m.1 + r * quart.sin())) > eloignement(m);
                let sens = if dehors { PI } else { -PI };
                p.courbe(&arc(m, r, depart, depart + sens, 10), 1.3, p.couleur);
            }
        }
        _ => {
            // Un éclat : une étoile aux pointes inégales, comme tracée à la main — régulière,
            // elle se lirait comme une roue dentée.
            const POINTES: [f32; 9] = [1.0, 0.78, 0.95, 0.72, 1.0, 0.84, 0.9, 0.75, 0.97];
            let n = POINTES.len();
            let points: Vec<P> = (0..n * 2)
                .map(|i| {
                    let a = i as f32 / (n * 2) as f32 * TAU - PI / 2.0;
                    let (rx, ry) = if i % 2 == 0 {
                        (8.4 * POINTES[i / 2], 7.6 * POINTES[i / 2])
                    } else {
                        (4.4, 3.6)
                    };
                    (10.0 + rx * a.cos(), 10.0 + ry * a.sin())
                })
                .collect();
            p.courbe_fermee(&points, 1.3);
        }
    }
}

fn arc_ovale(c: P, rx: f32, ry: f32) -> Vec<P> {
    (0..48)
        .map(|i| {
            let a = i as f32 / 48.0 * TAU;
            (c.0 + rx * a.cos(), c.1 + ry * a.sin())
        })
        .collect()
}

/// Les queues d'une bulle : un fond en haut, et ce qui en part vers le bas à gauche.
fn queue(p: &Pinceau, n: u8) {
    p.rect_plein((5.0, 2.6), (17.4, 10.4), 2.6, p.estompee(0.45));
    match n {
        0 => p.polygone(&[(6.6, 10.2), (10.8, 10.2), (3.4, 17.6)], p.couleur),
        1 => {
            let gauche: Vec<P> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    (lerp(6.6, 3.2, t) + 2.2 * t * (1.0 - t), lerp(10.2, 17.6, t))
                })
                .collect();
            let droite: Vec<P> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    (
                        lerp(3.2, 10.8, t) + 2.2 * t * (1.0 - t),
                        lerp(17.6, 10.2, t),
                    )
                })
                .collect();
            p.courbe(&gauche, TRAIT, p.couleur);
            p.courbe(&droite, TRAIT, p.couleur);
        }
        2 => {
            p.disque((7.0, 13.0), 1.8, p.couleur);
            p.disque((4.6, 15.8), 1.2, p.couleur);
            p.disque((3.0, 17.8), 0.8, p.couleur);
        }
        _ => p.trait_(&[(8.4, 10.6), (3.4, 17.4)], TRAIT),
    }
}

/// L'habillage d'une bulle : un bord épais, ou une ombre portée.
fn habillage(p: &Pinceau, n: u8, fond: Color32) {
    if n == 0 {
        p.rect_plein((3.0, 4.2), (17.0, 15.8), 3.4, p.estompee(0.35));
        p.rect_trait((3.0, 4.2), (17.0, 15.8), 3.4, 2.4, p.couleur);
    } else {
        p.rect_plein((5.6, 6.8), (18.0, 17.6), 3.2, p.estompee(0.45));
        p.rect((2.6, 3.4), (15.4, 14.6), 3.2, Some(fond));
    }
}

/// Ce qui relie une loupe à son détail : le détail en bas à gauche, la lentille en haut à
/// droite, et entre eux le lien.
fn lien(p: &Pinceau, n: u8, fond: Color32) {
    // Le détail en bas à gauche, la lentille en haut à droite, assez loin l'un de l'autre
    // pour que ce qui les relie se voie à la taille d'un bouton.
    let (centre, rayon) = ((14.0, 6.0), 3.8);
    let (d0, d1) = ((2.4, 14.0), (6.0, 17.6));
    // Le travers de l'axe détail–lentille, qui va vers le haut à droite : les deux traits
    // partent des coins du détail et touchent la lentille de part et d'autre.
    let (tx, ty) = (
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
    );
    let haut = [(d0.0, d0.1), (centre.0 - rayon * tx, centre.1 - rayon * ty)];
    let bas = [(d1.0, d1.1), (centre.0 + rayon * tx, centre.1 + rayon * ty)];
    // Le bord de la lentille vers le détail, à `degres` de part et d'autre de l'axe.
    let vers_le_detail = |degres: f32| {
        let a = (135.0 + degres).to_radians();
        (centre.0 + rayon * a.cos(), centre.1 + rayon * a.sin())
    };
    match n {
        1 => {
            p.trait_de(&haut, 1.1, p.couleur);
            p.trait_de(&bas, 1.1, p.couleur);
        }
        2 => {
            p.pointilles(&haut, false);
            p.pointilles(&bas, false);
        }
        3 => {
            p.polygone(&[haut[0], haut[1], bas[1], bas[0]], p.estompee(0.45));
            p.trait_de(&haut, 0.9, p.couleur);
            p.trait_de(&bas, 0.9, p.couleur);
        }
        4 => p.polygone(
            &[
                (d1.0 + 0.3, d0.1 - 0.3),
                vers_le_detail(-48.0),
                vers_le_detail(48.0),
            ],
            p.couleur,
        ),
        5 => p.trait_(
            &[
                (d1.0 + 0.2, d0.1 - 0.2),
                (10.8, 12.4),
                (7.8, 9.8),
                vers_le_detail(0.0),
            ],
            1.5,
        ),
        _ => {}
    }
    p.rect(d0, d1, 0.6, Some(fond));
    p.disque(centre, rayon, fond);
    p.cercle(centre, rayon, p.couleur);
}

/// Par rapport à quoi : la sélection (deux pavés dans un cadre pointillé), l'image, les
/// repères (deux lignes croisées).
fn reference(p: &Pinceau, n: u8) {
    match n {
        0 => {
            p.pointilles(&[(3.0, 3.0), (17.0, 3.0), (17.0, 17.0), (3.0, 17.0)], true);
            p.rect_plein((5.6, 6.0), (10.4, 10.8), 0.6, p.couleur);
            p.rect_plein((11.0, 11.0), (14.4, 14.4), 0.6, p.couleur);
        }
        1 => {
            p.rect((3.0, 4.0), (17.0, 16.0), 1.6, None);
            p.trait_(
                &[
                    (5.4, 13.6),
                    (8.6, 9.8),
                    (11.0, 12.2),
                    (12.8, 10.4),
                    (14.8, 13.6),
                ],
                1.2,
            );
        }
        _ => {
            p.pointilles(&[(7.0, 2.6), (7.0, 17.4)], false);
            p.pointilles(&[(2.6, 12.0), (17.4, 12.0)], false);
            p.disque((7.0, 12.0), 1.4, p.couleur);
        }
    }
}

struct Pinceau<'a> {
    peintre: &'a Painter,
    origine: Pos2,
    /// Points d'écran par unité de la grille.
    k: f32,
    couleur: Color32,
}

impl Pinceau<'_> {
    fn pt(&self, (x, y): P) -> Pos2 {
        self.origine + Vec2::new(x, y) * self.k
    }

    fn trait_couleur(&self, epaisseur: f32, couleur: Color32) -> Stroke {
        Stroke::new(epaisseur * self.k, couleur)
    }

    /// Un trait brisé, bouts et angles ronds : chaque segment, et un disque à chaque sommet.
    fn trait_(&self, points: &[P], epaisseur: f32) {
        self.trait_de(points, epaisseur, self.couleur);
    }

    fn trait_de(&self, points: &[P], epaisseur: f32, couleur: Color32) {
        let trait_ = self.trait_couleur(epaisseur, couleur);
        for paire in points.windows(2) {
            self.peintre
                .line_segment([self.pt(paire[0]), self.pt(paire[1])], trait_);
        }
        for &sommet in points {
            self.peintre
                .circle_filled(self.pt(sommet), epaisseur * self.k / 2.0, couleur);
        }
    }

    /// Une courbe fermée, faite de nombreux points : les angles y sont doux.
    fn courbe_fermee(&self, points: &[P], epaisseur: f32) {
        let points = points.iter().map(|&q| self.pt(q)).collect();
        self.peintre.add(Shape::closed_line(
            points,
            self.trait_couleur(epaisseur, self.couleur),
        ));
    }

    /// Une courbe ouverte, faite de nombreux points, bouts ronds.
    fn courbe(&self, points: &[P], epaisseur: f32, couleur: Color32) {
        if points.len() < 2 {
            return;
        }
        let ecran: Vec<Pos2> = points.iter().map(|&q| self.pt(q)).collect();
        let rayon = epaisseur * self.k / 2.0;
        self.peintre.circle_filled(ecran[0], rayon, couleur);
        self.peintre
            .circle_filled(ecran[ecran.len() - 1], rayon, couleur);
        self.peintre
            .add(Shape::line(ecran, self.trait_couleur(epaisseur, couleur)));
    }

    fn rect(&self, (x0, y0): P, (x1, y1): P, arrondi: f32, fond: Option<Color32>) {
        let r = Rect::from_min_max(self.pt((x0, y0)), self.pt((x1, y1)));
        let arrondi = CornerRadius::same((arrondi * self.k).round().clamp(0.0, 255.0) as u8);
        if let Some(fond) = fond {
            self.peintre.rect_filled(r, arrondi, fond);
        }
        self.peintre.rect_stroke(
            r,
            arrondi,
            self.trait_couleur(TRAIT, self.couleur),
            StrokeKind::Middle,
        );
    }

    /// Un cadre d'un trait d'épaisseur et de couleur données.
    fn rect_trait(&self, (x0, y0): P, (x1, y1): P, arrondi: f32, epaisseur: f32, couleur: Color32) {
        let r = Rect::from_min_max(self.pt((x0, y0)), self.pt((x1, y1)));
        let arrondi = CornerRadius::same((arrondi * self.k).round().clamp(0.0, 255.0) as u8);
        self.peintre.rect_stroke(
            r,
            arrondi,
            self.trait_couleur(epaisseur, couleur),
            StrokeKind::Middle,
        );
    }

    fn rect_plein(&self, (x0, y0): P, (x1, y1): P, arrondi: f32, couleur: Color32) {
        let r = Rect::from_min_max(self.pt((x0, y0)), self.pt((x1, y1)));
        let arrondi = CornerRadius::same((arrondi * self.k).round().clamp(0.0, 255.0) as u8);
        self.peintre.rect_filled(r, arrondi, couleur);
    }

    fn disque(&self, centre: P, rayon: f32, couleur: Color32) {
        self.peintre
            .circle_filled(self.pt(centre), rayon * self.k, couleur);
    }

    fn cercle(&self, centre: P, rayon: f32, couleur: Color32) {
        self.peintre.circle_stroke(
            self.pt(centre),
            rayon * self.k,
            self.trait_couleur(TRAIT, couleur),
        );
    }

    fn polygone(&self, points: &[P], couleur: Color32) {
        let points = points.iter().map(|&q| self.pt(q)).collect();
        self.peintre
            .add(Shape::convex_polygon(points, couleur, Stroke::NONE));
    }

    /// Un trait pointillé le long de `points`, refermé si `ferme` : des tirets de 2 unités,
    /// des vides de 1,6, comme le bord d'une sélection.
    fn pointilles(&self, points: &[P], ferme: bool) {
        const TIRET: f32 = 2.0;
        const VIDE: f32 = 1.6;
        let mut chemin = points.to_vec();
        if ferme && let Some(&premier) = points.first() {
            chemin.push(premier);
        }
        let trait_ = self.trait_couleur(TRAIT * 0.85, self.couleur);
        // La position dans le motif tiret-vide, reportée d'un segment au suivant.
        let mut phase = 0.0;
        for paire in chemin.windows(2) {
            let ((x0, y0), (x1, y1)) = (paire[0], paire[1]);
            let longueur = (x1 - x0).hypot(y1 - y0);
            let mut fait = 0.0;
            while fait < longueur {
                let dans_le_tiret = phase < TIRET;
                let reste = if dans_le_tiret {
                    TIRET - phase
                } else {
                    TIRET + VIDE - phase
                };
                let pas = reste.min(longueur - fait);
                if dans_le_tiret {
                    let (a, b) = (fait / longueur, (fait + pas) / longueur);
                    self.peintre.line_segment(
                        [
                            self.pt((lerp(x0, x1, a), lerp(y0, y1, a))),
                            self.pt((lerp(x0, x1, b), lerp(y0, y1, b))),
                        ],
                        trait_,
                    );
                }
                fait += pas;
                phase = (phase + pas) % (TIRET + VIDE);
            }
        }
    }

    fn estompee(&self, alpha: f32) -> Color32 {
        self.couleur.gamma_multiply(alpha.clamp(0.0, 1.0))
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn arc(centre: P, rayon: f32, de: f32, a: f32, pas: usize) -> Vec<P> {
    (0..=pas)
        .map(|i| {
            let angle = lerp(de, a, i as f32 / pas as f32);
            (
                centre.0 + rayon * angle.cos(),
                centre.1 + rayon * angle.sin(),
            )
        })
        .collect()
}

// --- Les outils -----------------------------------------------------------------------------

/// La flèche courbe : elle monte en arc, et sa pointe suit la courbe à son bout.
fn fleche_courbe(p: &Pinceau) {
    let (de, c, vers) = ((4.0, 15.5), (5.0, 5.0), (15.8, 6.0));
    let point = |t: f32| {
        let (u, v) = (1.0 - t, t);
        (
            u * u * de.0 + 2.0 * u * v * c.0 + v * v * vers.0,
            u * u * de.1 + 2.0 * u * v * c.1 + v * v * vers.1,
        )
    };
    let points: Vec<P> = (0..=16).map(|i| point(i as f32 / 16.0)).collect();
    p.courbe(&points, TRAIT, p.couleur);
    // La tangente au bout va du contrôle à `vers`.
    let (dx, dy) = (vers.0 - c.0, vers.1 - c.1);
    let longueur = dx.hypot(dy);
    let (ux, uy) = (dx / longueur, dy / longueur);
    let (bras, ecart) = (4.2, 3.2);
    let base = (vers.0 - ux * bras, vers.1 - uy * bras);
    p.trait_(
        &[
            (base.0 - uy * ecart, base.1 + ux * ecart),
            vers,
            (base.0 + uy * ecart, base.1 - ux * ecart),
        ],
        TRAIT,
    );
}

/// Le style classique : un fût régulier, une pointe pleine.
fn fleche_pleine(p: &Pinceau) {
    p.trait_(&[(4.0, 10.0), (22.0, 10.0)], 2.0);
    p.polygone(&[(21.0, 4.5), (31.0, 10.0), (21.0, 15.5)], p.couleur);
}

/// Le style « Standard » de CleanShot : un fût effilé, une pointe pleine et large.
fn fleche_effilee(p: &Pinceau) {
    p.polygone(&[(3.0, 10.0), (21.0, 7.2), (21.0, 12.8)], p.couleur);
    p.polygone(&[(20.0, 3.5), (32.0, 10.0), (20.0, 16.5)], p.couleur);
}

/// La flèche élégante, le style « Fancy » de CleanShot : un fût effilé jusqu'à presque rien,
/// une pointe aux ailes recourbées, creusée jusqu'à son encoche — en deux triangles, qu'un
/// polygone convexe ne dessinerait pas.
fn fleche_elegante(p: &Pinceau) {
    p.polygone(&[(3.0, 10.0), (23.0, 8.7), (23.0, 11.3)], p.couleur);
    let (sommet, encoche) = ((32.0, 10.0), (22.4, 10.0));
    p.polygone(&[sommet, (19.4, 3.8), encoche], p.couleur);
    p.polygone(&[sommet, encoche, (19.4, 16.2)], p.couleur);
}

/// Les styles « Curved » et « Double » de CleanShot : un arc, et à son bout — aux deux si
/// `double` — une pointe ouverte en chevron, à angle droit, qui suit la tangente.
fn fleche_en_arc(p: &Pinceau, double: bool) {
    let (de, c, vers) = ((5.0, 13.5), (17.0, 1.0), (29.0, 13.5));
    let point = |t: f32| {
        let (u, v) = (1.0 - t, t);
        (
            u * u * de.0 + 2.0 * u * v * c.0 + v * v * vers.0,
            u * u * de.1 + 2.0 * u * v * c.1 + v * v * vers.1,
        )
    };
    let points: Vec<P> = (0..=16).map(|i| point(i as f32 / 16.0)).collect();
    p.courbe(&points, TRAIT, p.couleur);
    // La tangente en un bout va du contrôle à ce bout.
    let chevron = |bout: P| {
        let (dx, dy) = (bout.0 - c.0, bout.1 - c.1);
        let longueur = dx.hypot(dy);
        let (ux, uy) = (dx / longueur, dy / longueur);
        let bras = 3.4;
        let base = (bout.0 - ux * bras, bout.1 - uy * bras);
        p.trait_(
            &[
                (base.0 - uy * bras, base.1 + ux * bras),
                bout,
                (base.0 + uy * bras, base.1 - ux * bras),
            ],
            TRAIT,
        );
    };
    chevron(vers);
    if double {
        chevron(de);
    }
}

/// La flèche à double pointe : une pointe à chaque bout.
fn double_pointe(p: &Pinceau) {
    let (a, b) = ((4.5, 15.5), (15.5, 4.5));
    let bras = 5.0;
    p.trait_(&[a, b], TRAIT);
    p.trait_(&[(b.0 - bras, b.1), b, (b.0, b.1 + bras)], TRAIT);
    p.trait_(&[(a.0 + bras, a.1), a, (a.0, a.1 - bras)], TRAIT);
}

/// Un T, le style d'un texte : simple ; évidé, son liseré seul (`creux` : la couleur du
/// fond, qui l'évide) ; ou en creux dans une pastille pleine, `encadre`.
fn lettre_t(p: &Pinceau, creux: Option<Color32>, encadre: bool) {
    if encadre {
        p.rect_plein((2.6, 3.0), (17.4, 17.0), 3.0, p.couleur);
        let fond = creux.unwrap_or(Color32::TRANSPARENT);
        p.trait_de(&[(6.2, 6.8), (13.8, 6.8)], TRAIT, fond);
        p.trait_de(&[(10.0, 6.8), (10.0, 13.6)], TRAIT, fond);
        return;
    }
    let (barre, jambage) = ([(5.0, 5.0), (15.0, 5.0)], [(10.0, 5.0), (10.0, 15.2)]);
    match creux {
        None => {
            p.trait_(&barre, TRAIT);
            p.trait_(&jambage, TRAIT);
        }
        Some(fond) => {
            p.trait_(&barre, 4.2);
            p.trait_(&jambage, 4.2);
            p.trait_de(&barre, 1.6, fond);
            p.trait_de(&jambage, 1.6, fond);
        }
    }
}

/// Une bulle : un texte encadré dont le fond pointe, en bas à gauche, vers ce qu'il désigne.
fn bulle(p: &Pinceau, fond: Color32) {
    p.rect_plein((2.6, 2.6), (17.4, 13.4), 3.0, p.couleur);
    p.polygone(&[(5.2, 12.6), (10.0, 12.6), (4.4, 17.6)], p.couleur);
    p.trait_de(&[(6.6, 5.8), (13.4, 5.8)], TRAIT, fond);
    p.trait_de(&[(10.0, 5.8), (10.0, 10.6)], TRAIT, fond);
}

/// La densité du voile : un carré de plus en plus sombre, percé d'une tache claire.
fn voile(p: &Pinceau, n: u8, fond: Color32) {
    let densite = [0.3, 0.55, 0.85][n.min(2) as usize];
    p.rect_plein((3.4, 3.4), (16.6, 16.6), 2.0, p.estompee(densite));
    p.disque((10.0, 10.0), 3.4, fond);
    p.cercle((10.0, 10.0), 3.4, p.couleur);
}

/// Le grossissement : une lentille, et dedans un carreau d'autant plus grand qu'elle
/// agrandit.
fn grossissement(p: &Pinceau, n: u8) {
    p.cercle((10.0, 10.0), 6.8, p.couleur);
    let demi = [1.4, 2.4, 3.4][n.min(2) as usize];
    p.rect_plein(
        (10.0 - demi, 10.0 - demi),
        (10.0 + demi, 10.0 + demi),
        0.5,
        p.couleur,
    );
}

/// Le chiffre 1, haut de `h` unités, centré en `(x, y)`.
fn un(p: &Pinceau, (x, y): P, h: f32, couleur: Color32) {
    let (haut, bas) = (y - h / 2.0, y + h / 2.0);
    let dx = 0.25 * h;
    p.trait_de(
        &[
            (x - dx, haut + 0.28 * h),
            (x + 0.12 * h, haut),
            (x + 0.12 * h, bas),
        ],
        TRAIT,
        couleur,
    );
}

// --- Le fichier et l'historique -------------------------------------------------------------

// --- Les réglages et les messages -----------------------------------------------------------

/// Un trait horizontal de l'épaisseur dite : ce qu'il montre est ce qu'on obtient.
fn epaisseur(p: &Pinceau, n: u8) {
    let e = match n {
        0 => 1.4,
        1 => 2.8,
        _ => 4.8,
    };
    p.trait_(&[(4.6, 10.0), (15.4, 10.0)], e);
}

/// Un T, posé sur la ligne de base, à la hauteur dite : ce qu'il montre est ce qu'on obtient.
fn taille_de_texte(p: &Pinceau, n: u8) {
    let hauteur = match n {
        0 => 7.0,
        1 => 10.0,
        _ => 13.0,
    };
    let (base, demi) = (16.4, hauteur * 0.42);
    let haut = base - hauteur;
    p.trait_(&[(10.0 - demi, haut), (10.0 + demi, haut)], TRAIT);
    p.trait_(&[(10.0, haut), (10.0, base)], TRAIT);
}

/// Une mosaïque en damier, de quatre carreaux de côté pour le grain fin à deux pour le gros,
/// dans le cadre du masque.
fn grain(p: &Pinceau, n: u8) {
    let carreaux = match n {
        0 => 4,
        1 => 3,
        _ => 2,
    };
    let (x0, cote) = (3.6, 12.8 / carreaux as f32);
    for i in 0..carreaux * carreaux {
        let (cx, cy) = ((i % carreaux) as f32, (i / carreaux) as f32);
        let alpha = if (i % carreaux + i / carreaux) % 2 == 0 {
            0.85
        } else {
            0.25
        };
        let debut = (x0 + cx * cote, x0 + cy * cote);
        p.rect_plein(
            debut,
            (debut.0 + cote, debut.1 + cote),
            0.0,
            p.estompee(alpha),
        );
    }
    p.rect((3.6, 3.6), (16.4, 16.4), 1.6, None);
}

/// La pastille d'une étape, pleine de l'encre, et son numéro creusé dans la couleur du fond :
/// ce qu'elle montre est ce qu'on obtient.
fn pastille(p: &Pinceau, carree: bool, fond: Color32) {
    if carree {
        p.rect_plein((3.0, 3.0), (17.0, 17.0), 3.2, p.couleur);
    } else {
        p.disque((10.0, 10.0), 7.2, p.couleur);
    }
    un(p, (10.0, 10.0), 7.0, fond);
}

/// Une pastille pleine, de la taille dite : ce qu'elle montre est ce qu'on obtient.
fn taille_d_etape(p: &Pinceau, n: u8, carree: bool) {
    let r = match n {
        0 => 3.6,
        1 => 5.4,
        _ => 7.4,
    };
    if carree {
        p.rect_plein(
            (10.0 - r, 10.0 - r),
            (10.0 + r, 10.0 + r),
            r * 0.44,
            p.couleur,
        );
    } else {
        p.disque((10.0, 10.0), r, p.couleur);
    }
}

/// La pixelisation : seize carreaux dont les teintes gardent une forme floue — un disque
/// clair au centre, qui s'estompe vers les coins. Ce qu'elle couvre se devine encore.
fn pixelisation(p: &Pinceau) {
    const TEINTES: [f32; 16] = [
        0.20, 0.42, 0.48, 0.24, //
        0.44, 0.90, 0.82, 0.46, //
        0.40, 0.78, 0.94, 0.50, //
        0.18, 0.36, 0.44, 0.22,
    ];
    let (x0, cote) = (3.6, 12.8 / 4.0);
    for (i, &alpha) in TEINTES.iter().enumerate() {
        let (cx, cy) = ((i % 4) as f32, (i / 4) as f32);
        let debut = (x0 + cx * cote, x0 + cy * cote);
        p.rect_plein(
            debut,
            (debut.0 + cote, debut.1 + cote),
            0.0,
            p.estompee(alpha),
        );
    }
    p.rect((3.6, 3.6), (16.4, 16.4), 1.6, None);
}

/// Le lasso : un polygone pointillé, et ses sommets, posés un à un.
fn zone_lasso(p: &Pinceau) {
    let sommets = [
        (4.0, 6.0),
        (11.6, 3.6),
        (16.4, 9.0),
        (12.4, 16.2),
        (5.2, 13.6),
    ];
    p.pointilles(&sommets, true);
    for sommet in sommets {
        p.disque(sommet, 1.3, p.couleur);
    }
}

/// La main levée : une boucle pointillée aux bords irréguliers.
fn zone_libre(p: &Pinceau) {
    let points: Vec<P> = (0..=60)
        .map(|i| {
            let a = i as f32 / 60.0 * TAU;
            let r = 6.0 + 0.9 * (3.0 * a).sin() + 0.5 * (5.0 * a + 1.0).cos();
            (10.0 + r * a.cos(), 10.0 + 0.92 * r * a.sin())
        })
        .collect();
    p.pointilles(&points, false);
}

/// L'aplat est noir dans l'image : l'icône aussi, dans les deux thèmes, cernée de l'encre
/// pour se détacher d'un fond sombre.
fn aplat(p: &Pinceau) {
    p.rect((3.6, 3.6), (16.4, 16.4), 1.6, Some(Color32::BLACK));
}

// --- Le cadre ------------------------------------------------------------------------------

/// Une image sans cadre : barrée.
fn sans_cadre(p: &Pinceau) {
    p.rect((4.6, 4.6), (15.4, 15.4), 1.4, None);
    p.trait_(&[(3.4, 16.6), (16.6, 3.4)], TRAIT);
}

/// Un filet : un trait plus épais autour d'une image pâle.
fn filet(p: &Pinceau) {
    p.rect_plein((5.4, 5.4), (14.6, 14.6), 0.8, p.estompee(0.35));
    p.rect_trait((4.0, 4.0), (16.0, 16.0), 2.0, 2.2, p.couleur);
}

/// Une carte posée au-dessus de son ombre.
fn ombre(p: &Pinceau, fond: Color32) {
    p.rect_plein((6.2, 6.8), (17.4, 17.6), 2.4, p.estompee(0.4));
    p.rect((3.0, 3.0), (14.2, 14.2), 2.0, Some(fond));
}

/// Une feuille au bas arraché.
fn dechire(p: &Pinceau) {
    p.trait_(
        &[
            (4.0, 12.6),
            (4.0, 4.0),
            (16.0, 4.0),
            (16.0, 12.6),
            (14.0, 15.4),
            (12.0, 12.4),
            (10.0, 15.4),
            (8.0, 12.4),
            (6.0, 15.4),
            (4.0, 12.6),
        ],
        TRAIT,
    );
}

/// Un cadre en biseau : quatre bandes autour d'une image, l'ombre en bas et à droite s'il
/// est saillant, en haut et à gauche s'il est en creux.
fn relief(p: &Pinceau, creux: bool) {
    let (a, b, c, d) = (3.4, 16.6, 7.6, 12.4);
    let ombre = p.estompee(0.45);
    let (premiere, seconde) = if creux {
        (
            [(a, a), (b, a), (d, c), (c, c)],
            [(a, a), (c, c), (c, d), (a, b)],
        )
    } else {
        (
            [(a, b), (c, d), (d, d), (b, b)],
            [(b, a), (b, b), (d, d), (d, c)],
        )
    };
    p.polygone(&premiere, ombre);
    p.polygone(&seconde, ombre);
    p.rect((a, a), (b, b), 0.6, None);
    p.rect((c, c), (d, d), 0.4, None);
    for (de, vers) in [
        ((a, a), (c, c)),
        ((b, a), (d, c)),
        ((a, b), (c, d)),
        ((b, b), (d, d)),
    ] {
        p.trait_(&[de, vers], 1.1);
    }
}

/// Une large marge colorée, l'image posée au milieu.
fn passe_partout(p: &Pinceau, fond: Color32) {
    p.rect_plein((3.0, 3.0), (17.0, 17.0), 1.6, p.estompee(0.4));
    p.rect((6.8, 6.8), (13.2, 13.2), 0.6, Some(fond));
}

/// Une capture posée sur un fond dégradé : trois bandes en biais, de la plus claire à la
/// plus dense, sous une image claire. Les bandes s'arrêtent en chanfrein avant le coin
/// arrondi, sans en déborder.
fn fond_degrade(p: &Pinceau, fond: Color32) {
    p.rect_plein((2.6, 2.6), (17.4, 17.4), 2.6, p.estompee(0.25));
    let coin = [(17.4, 14.8), (14.8, 17.4)];
    p.polygone(
        &[(17.4, 6.2), coin[0], coin[1], (6.2, 17.4)],
        p.estompee(0.3),
    );
    p.polygone(
        &[(17.4, 11.8), coin[0], coin[1], (11.8, 17.4)],
        p.estompee(0.4),
    );
    p.rect((6.4, 6.4), (13.6, 13.6), 1.0, Some(fond));
}

/// Un coin arrondi.
fn coins(p: &Pinceau) {
    let mut points = vec![(4.2, 16.4)];
    points.extend(arc((10.2, 10.2), 6.0, PI, 1.5 * PI, 12));
    points.push((16.4, 4.2));
    p.courbe(&points, TRAIT, p.couleur);
}

/// Un fond blanc sous une image : blanc quel que soit le thème, c'est la couleur qu'on
/// choisit.
fn fond_blanc(p: &Pinceau) {
    p.rect((3.4, 3.4), (16.6, 16.6), 1.6, Some(Color32::WHITE));
    p.rect_trait((7.4, 7.4), (12.6, 12.6), 0.4, 1.1, p.couleur);
}

/// Une feuille dont un côté, `n` — haut, droite, bas, gauche —, est arraché.
fn cote(p: &Pinceau, n: u8) {
    let (a, b) = (4.4, 15.6);
    // Le tour de la feuille dans le sens des aiguilles d'une montre, à partir du coin d'où
    // part le côté arraché : celui-ci est le premier des quatre.
    let coins = [(a, a), (b, a), (b, b), (a, b)];
    let depart = n as usize % 4;
    let mut points = Vec::new();
    for k in 0..4 {
        let (de, vers) = (coins[(depart + k) % 4], coins[(depart + k + 1) % 4]);
        points.push(de);
        if k == 0 {
            // Les dents, vers l'intérieur de la feuille.
            let (dx, dy) = (vers.0 - de.0, vers.1 - de.1);
            let (nx, ny) = (-dy / 11.2, dx / 11.2);
            for i in 1..6 {
                let f = i as f32 / 6.0;
                let creux = if i % 2 == 1 { 2.0 } else { 0.0 };
                points.push((de.0 + dx * f + nx * creux, de.1 + dy * f + ny * creux));
            }
        }
    }
    points.push(coins[depart]);
    p.trait_(&points, TRAIT);
}

/// L'icône dessinée, rastérisée en masque d'encre : un carré de `points` points à la densité
/// `densite`, un octet d'alpha par pixel, ligne après ligne. Ce que l'icône peint de son fond
/// — le numéro en creux d'une étape — reste vide. De quoi mesurer une icône dans un test.
///
/// egui découpe l'icône en triangles, l'anticrénelage compris (des franges dont l'alpha
/// s'éteint) ; il suffit de les remplir, pixel par pixel, au centre de chacun.
#[cfg(test)]
fn rasteriser(icone: Icone, points: f32, densite: f32) -> (usize, Vec<u8>) {
    use eframe::egui::{self, LayerId, epaint::Primitive};
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(densite);
    let cadre = Rect::from_min_size(Pos2::ZERO, Vec2::splat(points));
    let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
        let peintre = ui.ctx().layer_painter(LayerId::background());
        // L'encre en noir, le fond en blanc : la luminance dira, à la fin, lequel des deux
        // couvre chaque pixel.
        dessiner(&peintre, cadre, icone, Color32::BLACK, Color32::WHITE);
    });
    // L'atlas des polices, qu'aucun écran ne recevra.
    sortie.textures_delta.clear();
    let cote = (points * densite).round() as usize;
    // Rouge et alpha, prémultipliés : le rouge d'un pixel est la part de fond blanc qui le
    // couvre.
    let mut rouge = vec![0.0f32; cote * cote];
    let mut alpha = vec![0.0f32; cote * cote];
    // Les petits disques, egui les prend dans une texture, qu'on ne lit pas ici : sans cela,
    // ils seraient des carrés.
    ctx.tessellation_options_mut(|o| o.prerasterized_discs = false);
    for primitive in ctx.tessellate(sortie.shapes, densite) {
        let Primitive::Mesh(maillage) = primitive.primitive else {
            continue;
        };
        for triangle in maillage.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| maillage.vertices[i as usize]);
            let [pa, pb, pc] = [a.pos, b.pos, c.pos].map(|p| p * densite);
            let aire = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
            if aire.abs() < 1e-6 {
                continue;
            }
            let x0 = pa.x.min(pb.x).min(pc.x).floor().max(0.0) as usize;
            let y0 = pa.y.min(pb.y).min(pc.y).floor().max(0.0) as usize;
            let x1 = (pa.x.max(pb.x).max(pc.x).ceil() as usize).min(cote);
            let y1 = (pa.y.max(pb.y).max(pc.y).ceil() as usize).min(cote);
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let wa = ((pb.x - p.x) * (pc.y - p.y) - (pb.y - p.y) * (pc.x - p.x)) / aire;
                    let wb = ((pc.x - p.x) * (pa.y - p.y) - (pc.y - p.y) * (pa.x - p.x)) / aire;
                    let wc = 1.0 - wa - wb;
                    if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                        continue;
                    }
                    let canal = |f: fn(Color32) -> u8| {
                        (wa * f(a.color) as f32 + wb * f(b.color) as f32 + wc * f(c.color) as f32)
                            / 255.0
                    };
                    let (r, al) = (canal(|c| c.r()), canal(|c| c.a()));
                    let i = y * cote + x;
                    rouge[i] = r + rouge[i] * (1.0 - al);
                    alpha[i] = al + alpha[i] * (1.0 - al);
                }
            }
        }
    }
    let encre = alpha
        .iter()
        .zip(&rouge)
        .map(|(a, r)| ((a - r).clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();
    (cote, encre)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    /// Toutes les icônes, une par variante.
    pub(crate) const TOUTES: [Icone; 134] = [
        Icone::Selection,
        Icone::Fleche,
        Icone::Ligne,
        Icone::Rectangle,
        Icone::Ellipse,
        Icone::Crayon,
        Icone::Surligneur,
        Icone::Texte,
        Icone::Masque,
        Icone::Numero,
        Icone::EtapeRonde,
        Icone::EtapeCarree,
        Icone::TailleEtape(0, false),
        Icone::TailleEtape(1, false),
        Icone::TailleEtape(2, false),
        Icone::TailleEtape(0, true),
        Icone::TailleEtape(1, true),
        Icone::TailleEtape(2, true),
        Icone::Moins,
        Icone::Plus,
        Icone::Ouvrir,
        Icone::Enregistrer,
        Icone::Annuler,
        Icone::Retablir,
        Icone::Copier,
        Icone::CopierEtFermer,
        Icone::Exporter,
        Icone::Supprimer,
        Icone::Epaisseur(0),
        Icone::Epaisseur(1),
        Icone::Epaisseur(2),
        Icone::TailleTexte(0),
        Icone::TailleTexte(1),
        Icone::TailleTexte(2),
        Icone::Grain(0),
        Icone::Grain(1),
        Icone::Grain(2),
        Icone::Aplat,
        Icone::Pixelisation,
        Icone::ZoneRectangle,
        Icone::ZoneEllipse,
        Icone::ZoneLasso,
        Icone::ZoneLibre,
        Icone::Image,
        Icone::Images,
        Icone::Dossier,
        Icone::Archive,
        Icone::Regles,
        Icone::Grille,
        Icone::Aimant,
        Icone::Coche,
        Icone::Alerte,
        Icone::Viseur,
        Icone::Fenetre,
        Icone::Ecran,
        Icone::Epingle,
        Icone::Fermer,
        Icone::Chercher,
        Icone::Cadre,
        Icone::Rogner,
        Icone::SansCadre,
        Icone::Filet,
        Icone::Ombre,
        Icone::Dechire,
        Icone::Relief,
        Icone::PassePartout,
        Icone::Coins,
        Icone::FondBlanc,
        Icone::Creux,
        Icone::Cote(0),
        Icone::Cote(1),
        Icone::Cote(2),
        Icone::Cote(3),
        Icone::Tiroir,
        Icone::Reglages,
        Icone::FlechePleine,
        Icone::FlecheEffilee,
        Icone::FlecheElegante,
        Icone::FlecheEnArc,
        Icone::FlecheEnArcDouble,
        Icone::FlecheCourbe,
        Icone::DoublePointe,
        Icone::TexteContour,
        Icone::TexteSimple,
        Icone::TexteEncadre,
        Icone::TexteBulle,
        Icone::Projecteur,
        Icone::Loupe,
        Icone::Voile(0),
        Icone::Voile(1),
        Icone::Voile(2),
        Icone::Grossissement(0),
        Icone::Grossissement(1),
        Icone::Grossissement(2),
        Icone::Fond,
        Icone::Phylactere,
        Icone::FormeDeBulle(0),
        Icone::FormeDeBulle(1),
        Icone::FormeDeBulle(2),
        Icone::FormeDeBulle(3),
        Icone::FormeDeBulle(4),
        Icone::Queue(0),
        Icone::Queue(1),
        Icone::Queue(2),
        Icone::Queue(3),
        Icone::Habillage(0),
        Icone::Habillage(1),
        Icone::AlignementTexte(0),
        Icone::AlignementTexte(1),
        Icone::AlignementTexte(2),
        Icone::Lien(0),
        Icone::Lien(1),
        Icone::Lien(2),
        Icone::Lien(3),
        Icone::Lien(4),
        Icone::Lien(5),
        Icone::Aligner(0),
        Icone::Aligner(1),
        Icone::Aligner(2),
        Icone::Aligner(3),
        Icone::Aligner(4),
        Icone::Aligner(5),
        Icone::Repartir(0),
        Icone::Repartir(1),
        Icone::Reference(0),
        Icone::Reference(1),
        Icone::Reference(2),
        Icone::Tampon,
        Icone::Opacite(0),
        Icone::Opacite(1),
        Icone::Opacite(2),
        Icone::Opacite(3),
        Icone::Theme,
        Icone::MasquageAssiste,
    ];

    /// Ce que l'icône dessine dans un carré de 20 points — un rectangle, pour une flèche.
    fn formes(icone: Icone, cadre: Rect) -> Vec<Shape> {
        let ctx = Context::default();
        let mut sortie = ctx.run_ui(RawInput::default(), |ui| {
            dessiner(ui.painter(), cadre, icone, Color32::WHITE, Color32::BLACK);
        });
        // L'atlas des polices, qu'aucun écran ne recevra ici.
        sortie.textures_delta.clear();
        sortie.shapes.into_iter().map(|c| c.shape).collect()
    }

    /// Une icône qui déborde de son cadre mord sur sa voisine dans la barre : chacune y reste,
    /// son trait compris, et aucune n'est vide.
    #[test]
    fn chaque_icone_se_dessine_dans_son_cadre() {
        for icone in TOUTES {
            let cadre = Rect::from_min_size(Pos2::new(100.0, 100.0), taille(icone));
            let formes = formes(icone, cadre);
            assert!(!formes.is_empty(), "{icone:?} ne dessine rien");
            let etendue = formes
                .iter()
                .map(Shape::visual_bounding_rect)
                .fold(Rect::NOTHING, Rect::union);
            assert!(
                cadre.expand(0.01).contains_rect(etendue),
                "{icone:?} déborde de son cadre : {etendue:?}"
            );
        }
    }

    /// La part d'encre d'un masque, de 0 à 1.
    fn encre(masque: &[u8]) -> f32 {
        masque.iter().map(|&a| a as f32 / 255.0).sum::<f32>() / masque.len() as f32
    }

    #[test]
    fn le_masque_d_une_icone_a_de_l_encre_au_milieu_et_rien_aux_coins() {
        let (cote, masque) = rasteriser(Icone::Epaisseur(2), 18.0, 2.0);
        assert_eq!(cote, 36);
        assert_eq!(masque.len(), 36 * 36);
        assert!(masque.iter().any(|&a| a > 240), "aucun pixel plein");
        for (x, y) in [(0, 0), (35, 0), (0, 35), (35, 35)] {
            assert_eq!(masque[y * cote + x], 0, "coin ({x}, {y}) encré");
        }
        // L'encre est centrée dans le carré, et le traverse : à l'échelle, pas tassée dans
        // un coin.
        let (mut somme, mut x_moyen, mut y_moyen) = (0.0, 0.0, 0.0);
        let (mut gauche, mut droite) = (cote, 0);
        for (i, &a) in masque.iter().enumerate() {
            let (x, y) = (i % cote, i / cote);
            let a = a as f32;
            somme += a;
            x_moyen += a * x as f32;
            y_moyen += a * y as f32;
            if a > 128.0 {
                gauche = gauche.min(x);
                droite = droite.max(x);
            }
        }
        let centre = (cote as f32 - 1.0) / 2.0;
        assert!(
            (x_moyen / somme - centre).abs() < 2.0,
            "encre décentrée en x"
        );
        assert!(
            (y_moyen / somme - centre).abs() < 2.0,
            "encre décentrée en y"
        );
        assert!(
            droite - gauche > cote / 2,
            "le trait ne traverse pas le carré"
        );
        // Le trait le plus épais porte plus d'encre que le plus fin.
        let (_, fin) = rasteriser(Icone::Epaisseur(0), 18.0, 2.0);
        assert!(encre(&masque) > encre(&fin) * 1.5);
    }

    /// egui peint ses petits disques depuis une texture, que le masque ne lit pas : ils y
    /// seraient des carrés, et chaque bout de trait avec eux.
    #[test]
    fn un_disque_reste_rond_dans_son_masque() {
        // Un disque de rayon 3,6 au milieu de 20 pixels : le pixel (6, 6) est à 4,9 du centre,
        // dehors, mais dans le carré qui contient le disque.
        let (cote, masque) = rasteriser(Icone::TailleEtape(0, false), 20.0, 1.0);
        assert_eq!(masque[6 * cote + 6], 0, "le disque a des coins");
        assert!(masque[cote / 2 * cote + cote / 2] > 240);
    }

    #[test]
    fn ce_qu_une_icone_peint_de_son_fond_reste_vide_dans_son_masque() {
        // L'étape ronde : un disque plein, son numéro en creux, peint de la couleur du fond.
        // Un masque qui le remplirait ferait d'elle un disque muet.
        let (cote, masque) = rasteriser(Icone::EtapeRonde, 20.0, 2.0);
        let milieu = cote / 2;
        let creux = (milieu - 6..milieu + 6)
            .flat_map(|y| (milieu - 6..milieu + 6).map(move |x| (x, y)))
            .filter(|&(x, y)| masque[y * cote + x] < 60)
            .count();
        assert!(
            creux > 10,
            "le numéro de l'étape n'est pas en creux ({creux} pixels)"
        );
        assert!(encre(&masque) > 0.2, "le disque manque");
    }
}
