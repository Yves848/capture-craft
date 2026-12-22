//! La logique de l'éditeur, sans fenêtre ni egui (ADR 0008) : les outils, les gestes qui
//! deviennent des annotations, la sélection, le déplacement, le cadre, l'historique. Tout ici se teste
//! sans écran ; la couche egui ne fait que lui passer des points, en pixels de l'image.

use ccraft_coeur::{
    Alignement, Annotation, Cadre, Couleur, Dessin, Document, FormeDeBulle, FormeEtape,
    GRAIN_MIN_PIXELISATION, GenreMasque, Graisse, Lien, OPACITE_PLEINE, Origine, Point, PointPx,
    ProfilDeFleche, Queue, Rect, RectPx, Reperes, Silhouette, Trace, ZoneMasque, lentille,
    trace_de_fleche,
};

use crate::capture::geometrie;
use crate::langue::tr;
use crate::mise_en_page::{self, Aimant, Axe, Bord, Gabarit, Poignee, Prise, Rappel, Reference};
use crate::styles::{Styles, outil_de, porte_une_ombre};

pub use ccraft_coeur::Outil;
pub mod objets;

pub fn nom_outil(outil: Outil) -> &'static str {
    let o = &tr().outils;
    match outil {
        Outil::Selection => o.selection,
        Outil::Fleche => o.fleche,
        Outil::Ligne => o.ligne,
        Outil::Rectangle => o.rectangle,
        Outil::Ellipse => o.ellipse,
        Outil::Crayon => o.crayon,
        Outil::Surligneur => o.surligneur,
        Outil::Texte => o.texte,
        Outil::Bulle => o.bulle,
        Outil::Masque => o.masque,
        Outil::Numero => o.numero,
        Outil::Projecteur => o.projecteur,
        Outil::Loupe => o.loupe,
        Outil::Tampon => o.tampon,
        Outil::Cadre => o.cadre,
        Outil::Rogner => o.rogner,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taille {
    Fine,
    Moyenne,
    Grande,
}

impl Taille {
    pub const TOUTES: [Taille; 3] = [Taille::Fine, Taille::Moyenne, Taille::Grande];

    pub fn nom(self) -> &'static str {
        let traits = &tr().outils.traits;
        match self {
            Taille::Fine => traits[0],
            Taille::Moyenne => traits[1],
            Taille::Grande => traits[2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Mosaique,
    Aplat,
    /// Lit ce qu'elle couvre : elle brouille, elle ne détruit pas (ADR 0022).
    Pixelisation,
}

/// La forme d'une zone qu'on trace : celle d'un masque, ou celle qui choisit plusieurs
/// annotations d'un coup (issue #20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormeDeZone {
    Rectangle,
    Ellipse,
    /// Un polygone, sommet par sommet : un clic pose un sommet, un double-clic, Entrée ou
    /// un clic sur le premier sommet le referment.
    Lasso,
    /// Un tracé à main levée, refermé au relâché.
    Libre,
}

impl FormeDeZone {
    pub const TOUTES: [FormeDeZone; 4] = [
        FormeDeZone::Rectangle,
        FormeDeZone::Ellipse,
        FormeDeZone::Lasso,
        FormeDeZone::Libre,
    ];
}

/// Le style d'un texte (issue #43) : un liseré autour des lettres, rien, ou un fond plein
/// aux coins arrondis, de la couleur choisie, sous des lettres de l'encre qui s'y lit — et ce
/// fond qui pointe, la bulle (issue #44).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleTexte {
    Contour,
    Simple,
    Encadre,
    Bulle,
}

impl StyleTexte {
    pub const TOUS: [StyleTexte; 4] = [
        StyleTexte::Contour,
        StyleTexte::Simple,
        StyleTexte::Encadre,
        StyleTexte::Bulle,
    ];

    /// Le style d'un texte du document — `None` pour une autre annotation. Un fond prime sur
    /// un liseré : c'est lui qui se voit ; une pointe en fait une bulle.
    pub fn de(annotation: &Annotation) -> Option<StyleTexte> {
        match annotation {
            Annotation::Texte {
                pointe: Some(_), ..
            } => Some(StyleTexte::Bulle),
            Annotation::Texte { fond: Some(_), .. } => Some(StyleTexte::Encadre),
            Annotation::Texte {
                contour: Some(_), ..
            } => Some(StyleTexte::Contour),
            Annotation::Texte { .. } => Some(StyleTexte::Simple),
            _ => None,
        }
    }
}

/// Ce dont un texte est habillé, tel que la barre le montre : la forme et la queue de sa
/// bulle, son bord, son ombre, l'alignement de ses lignes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Habit {
    pub forme: FormeDeBulle,
    pub queue: Queue,
    pub bord: bool,
    pub ombre: bool,
    pub alignement: Alignement,
}

impl Habit {
    pub fn des(reglages: &Reglages) -> Habit {
        Habit {
            forme: reglages.forme_de_bulle,
            queue: reglages.queue,
            bord: reglages.bord,
            ombre: reglages.ombre,
            alignement: reglages.alignement,
        }
    }

    fn du(annotation: &Annotation) -> Option<Habit> {
        match annotation {
            Annotation::Texte {
                forme,
                queue,
                bord,
                ombre,
                alignement,
                ..
            } => Some(Habit {
                forme: forme.unwrap_or(FormeDeBulle::Arrondie),
                queue: queue.unwrap_or(Queue::Pointe),
                bord: bord.is_some(),
                ombre: *ombre,
                alignement: *alignement,
            }),
            _ => None,
        }
    }
}

/// La couleur choisie pour un texte : celle de son fond s'il en a un, sinon celle de ses
/// lettres.
fn couleur_choisie(annotation: &Annotation) -> Option<Couleur> {
    match annotation {
        Annotation::Texte { couleur, fond, .. } => Some(fond.unwrap_or(*couleur)),
        _ => None,
    }
}

/// Donne la taille des réglages à une annotation, selon sa sorte. Un projecteur n'y est pas :
/// sa taille est celle du voile commun.
fn dimensionner(a: &mut Annotation, reglages: &Reglages) {
    match a {
        Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. } => trace.epaisseur = reglages.trait_().epaisseur,
        Annotation::Surligneur { trace, .. } => {
            trace.epaisseur = reglages.trait_de_surligneur().epaisseur;
        }
        Annotation::Rectangle { trace, .. } | Annotation::Ellipse { trace, .. } => {
            if let Some(t) = trace {
                t.epaisseur = reglages.trait_().epaisseur;
            }
        }
        Annotation::Texte {
            taille,
            contour,
            couleur,
            fond,
            bord,
            ..
        } => {
            *taille = reglages.taille_de_texte();
            if contour.is_some() {
                *contour = Some(lisere(*couleur, *taille));
            }
            if let (Some(_), Some(f)) = (&bord, fond) {
                *bord = Some(lisere(*f, *taille));
            }
        }
        Annotation::Masque { motif, .. } => match motif {
            GenreMasque::Mosaique { grain, .. } => *grain = reglages.grain_de_mosaique(),
            GenreMasque::Pixelisation { grain } => *grain = reglages.grain_de_pixelisation(),
            GenreMasque::Aplat { .. } => {}
        },
        Annotation::Etape { taille, .. } => *taille = reglages.taille_d_etape(),
        Annotation::Loupe { grossissement, .. } => *grossissement = reglages.grossissement(),
        // Un tampon a la taille qu'on lui donne en le tirant.
        Annotation::Projecteur { .. } | Annotation::Tampon { .. } => {}
    }
}

/// Donne au texte la couleur choisie et le style : les lettres, le liseré et le fond qui en
/// découlent. Une bulle garde sa pointe ; un texte qui le devient en reçoit une, sous lui.
fn styler_texte(annotation: &mut Annotation, choisie: Couleur, style: StyleTexte) {
    if let Annotation::Texte {
        couleur,
        contour,
        fond,
        taille,
        pointe,
        ..
    } = annotation
    {
        (*couleur, *contour, *fond) = match style {
            StyleTexte::Contour => (choisie, Some(lisere(choisie, *taille)), None),
            StyleTexte::Simple => (choisie, None, None),
            StyleTexte::Encadre | StyleTexte::Bulle => {
                (choisie.encre_lisible(), None, Some(choisie))
            }
        };
        if style != StyleTexte::Bulle {
            *pointe = None;
        }
    }
    // Ce qui ne vit qu'avec un fond s'en va avec lui ; la queue, avec la pointe. Le bord
    // prend l'encre du fond, comme les lettres. L'ombre reste : sans fond, elle tombe sous les
    // lettres (version 7, ADR 0046).
    if let Annotation::Texte {
        fond,
        pointe,
        forme,
        queue,
        bord,
        taille,
        ..
    } = annotation
    {
        match fond {
            None => {
                *forme = None;
                *bord = None;
            }
            Some(f) => {
                if bord.is_some() {
                    *bord = Some(lisere(*f, *taille));
                }
            }
        }
        if pointe.is_none() || fond.is_none() {
            *queue = None;
        }
    }
    // La boîte se mesure sans pointe : celle d'un texte encadré, sous laquelle on la pose.
    if style == StyleTexte::Bulle && matches!(annotation, Annotation::Texte { pointe: None, .. }) {
        let boite = annotation.boite();
        if let Annotation::Texte { pointe, taille, .. } = annotation {
            *pointe = boite.map(|b| pointe_sous(b, *taille));
        }
    }
}

/// Habille un texte qui a un fond de la bulle des réglages : sa forme, sa queue s'il pointe,
/// son bord, son ombre. La forme arrondie et la queue en pointe sont celles de la version 4 :
/// elles ne s'écrivent pas.
fn habiller(annotation: &mut Annotation, reglages: &Reglages) {
    if let Annotation::Texte {
        fond: Some(f),
        pointe,
        forme,
        queue,
        bord,
        ombre,
        taille,
        ..
    } = annotation
    {
        *forme =
            (reglages.forme_de_bulle != FormeDeBulle::Arrondie).then_some(reglages.forme_de_bulle);
        *queue = (pointe.is_some() && reglages.queue != Queue::Pointe).then_some(reglages.queue);
        *bord = reglages.bord.then(|| lisere(*f, *taille));
        *ombre = reglages.ombre;
    }
}

/// Donne la couleur `couleur` à une annotation, selon sa sorte.
fn colorer(a: &mut Annotation, couleur: Couleur) {
    match a {
        Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. }
        | Annotation::Surligneur { trace, .. } => trace.couleur = couleur,
        Annotation::Rectangle { trace, .. } | Annotation::Ellipse { trace, .. } => {
            if let Some(t) = trace {
                t.couleur = couleur;
            }
        }
        Annotation::Texte { .. } => {
            if let Some(style) = StyleTexte::de(a) {
                styler_texte(a, couleur, style);
            }
        }
        Annotation::Etape { couleur: c, .. } => *c = couleur,
        Annotation::Loupe { trace, .. } => trace.couleur = couleur,
        // Le voile n'a pas de couleur à choisir : il assombrit. Un tampon a les siennes.
        Annotation::Masque { .. } | Annotation::Projecteur { .. } | Annotation::Tampon { .. } => {}
    }
}

/// Donne à une annotation le style `reglages` de son outil : sa couleur, sa taille, ses
/// variantes, son ombre. Elle reste de sa sorte : une bulle reste une bulle, et un texte ne
/// le devient pas — un style de texte « bulle » l'encadre. Le voile d'un projecteur, commun
/// à tous, est à l'appelant.
fn donner_le_style(a: &mut Annotation, reglages: &Reglages) {
    match a {
        Annotation::Texte { pointe, .. } => {
            let style = match (pointe.is_some(), reglages.style_de_texte) {
                (true, _) => StyleTexte::Bulle,
                (false, StyleTexte::Bulle) => StyleTexte::Encadre,
                (false, style) => style,
            };
            dimensionner(a, reglages);
            styler_texte(a, reglages.couleur, style);
            habiller(a, reglages);
            if let Annotation::Texte { alignement, .. } = a {
                *alignement = reglages.alignement;
            }
        }
        _ => {
            colorer(a, reglages.couleur);
            dimensionner(a, reglages);
        }
    }
    match a {
        Annotation::Fleche {
            de,
            vers,
            milieu,
            double,
            profil,
            ..
        } => {
            *profil = reglages.profil;
            *milieu = courbure(reglages.courbe, *milieu, *de, *vers);
            *double = reglages.double;
        }
        Annotation::Etape { forme, .. } => *forme = reglages.forme,
        Annotation::Projecteur { forme, .. } => *forme = reglages.forme_du_projecteur,
        Annotation::Loupe { forme, lien, .. } => {
            *forme = reglages.forme_de_la_loupe;
            *lien = reglages.lien_de_loupe;
        }
        Annotation::Tampon { opacite, .. } => *opacite = reglages.opacite_du_tampon,
        _ => {}
    }
    a.ombrer(reglages.ombre);
}

/// La pointe que reçoit une bulle sans en avoir : sous son fond, un peu à gauche, à la
/// distance d'une ligne et demie.
fn pointe_sous(fond: Rect, taille: f32) -> Point {
    au_dixieme(Point::new(
        fond.x + fond.largeur * 0.25,
        fond.y + fond.hauteur + taille * 1.6,
    ))
}

/// La position d'un texte de bulle qui pointe en `pointe` : en haut à droite d'elle, pour que
/// la bulle n'en couvre pas la cible. Elle passe de l'autre côté quand elle sortirait de
/// l'image.
fn position_de_bulle(pointe: Point, taille: f32, gardee: RectPx) -> Point {
    let g = rect_de(&gardee);
    let (dx, dy) = (taille * 1.4, taille * 2.6);
    let x = if pointe.x + dx + taille * 6.0 > g.x + g.largeur {
        pointe.x - dx - taille * 6.0
    } else {
        pointe.x + dx
    };
    let y = if pointe.y - dy < g.y {
        pointe.y + taille * 1.6
    } else {
        pointe.y - dy
    };
    au_dixieme(Point::new(x.max(g.x), y.min(g.y + g.hauteur)))
}

/// Le milieu d'une flèche qu'on courbe ou qu'on redresse : aucun, droite ; courbe, celui
/// qu'elle a déjà, ou à défaut celui d'une flèche courbe tracée de `de` à `vers`.
fn courbure(courbe: bool, milieu: Option<Point>, de: Point, vers: Point) -> Option<Point> {
    match (courbe, milieu) {
        (false, _) => None,
        (true, Some(m)) => Some(m),
        (true, None) => Some(milieu_par_defaut(de, vers)),
    }
}

/// Le milieu que prend une flèche courbe tracée de `de` à `vers` : la corde, poussée sur sa
/// gauche d'un cinquième de sa longueur — une flèche tracée vers la droite s'arque vers le
/// haut. Sa poignée la plie ensuite à volonté.
fn milieu_par_defaut(de: Point, vers: Point) -> Point {
    let (dx, dy) = (vers.x - de.x, vers.y - de.y);
    au_dixieme(Point::new(
        (de.x + vers.x) / 2.0 + dy * 0.2,
        (de.y + vers.y) / 2.0 - dx * 0.2,
    ))
}

/// La poignée d'une annotation : le milieu d'une flèche courbe, qu'on tire pour la plier ;
/// la pointe d'une bulle, qu'on mène à ce qu'elle désigne.
pub fn poignee(annotation: &Annotation) -> Option<Point> {
    match annotation {
        Annotation::Fleche { milieu, .. } => *milieu,
        Annotation::Texte { pointe, .. } => *pointe,
        _ => None,
    }
}

/// Pose la poignée d'une annotation en `point`.
fn poser_la_poignee(annotation: &mut Annotation, point: Point) {
    match annotation {
        Annotation::Fleche { milieu, .. } => *milieu = Some(point),
        Annotation::Texte {
            pointe: pointe @ Some(_),
            ..
        } => *pointe = Some(point),
        _ => {}
    }
}

/// Le rayon dans lequel un appui saisit une poignée, en tolérances de clic.
const PRISE_DE_LA_POIGNEE: f32 = 1.5;

/// Ce qui sépare la poignée de rotation du haut de son gabarit, en tolérances de clic.
pub const ECART_DE_LA_ROTATION: f32 = 4.0;

/// Les poignées de la sélection `selection` dans `document` — celui qu'on voit, pendant un
/// geste.
pub fn poignees_de(document: &Document, selection: &[usize], ecart: f32) -> Vec<Poignee> {
    match selection {
        [] => Vec::new(),
        [i] => document
            .annotations
            .get(*i)
            .map(|a| mise_en_page::poignees(a, ecart))
            .unwrap_or_default(),
        _ => gabarit_de(document, selection)
            .map(|g| mise_en_page::poignees_d_etirement(&g))
            .unwrap_or_default(),
    }
}

/// Le gabarit de la sélection `selection` dans `document`.
pub fn gabarit_de(document: &Document, selection: &[usize]) -> Option<Gabarit> {
    match selection {
        [] => None,
        [i] => mise_en_page::gabarit(document.annotations.get(*i)?),
        _ => mise_en_page::gabarit_du_groupe(
            &selection
                .iter()
                .filter_map(|&i| document.annotations.get(i))
                .collect::<Vec<_>>(),
        ),
    }
}

/// Les couleurs des annotations, et leur nom dans la langue de l'interface.
pub fn palette() -> [(&'static str, Couleur); 7] {
    let c = &tr().couleurs;
    [
        (c.rouge, Couleur::opaque(0xe5, 0x48, 0x4d)),
        (c.orange, Couleur::opaque(0xf7, 0x6b, 0x15)),
        (c.jaune, Couleur::opaque(0xff, 0xd6, 0x0a)),
        (c.vert, Couleur::opaque(0x30, 0xa4, 0x6c)),
        (c.bleu, Couleur::opaque(0x00, 0x90, 0xff)),
        (c.noir, Couleur::opaque(0x11, 0x11, 0x11)),
        (c.blanc, Couleur::opaque(0xff, 0xff, 0xff)),
    ]
}

const GRIS_MOSAIQUE: Couleur = Couleur::opaque(0x5a, 0x60, 0x70);
/// La teinte du voile des projecteurs : celle des notes de bas de page d'une notice, pas un
/// noir d'encre.
const VOILE_DES_PROJECTEURS: Couleur = Couleur::opaque(0x0b, 0x0d, 0x12);
const NOIR_APLAT: Couleur = Couleur::opaque(0, 0, 0);
/// Le côté d'un tampon posé d'un clic, en points d'écran — voir [`Reglages`].
const COTE_DU_TAMPON: f32 = 96.0;
/// La part de l'image, sur chaque côté, que ne dépasse pas un tampon posé d'un clic.
const PART_MAX_DU_TAMPON: f32 = 0.6;
/// En deçà de ce glissé, en pixels de l'image, l'outil tampon a fait un clic.
const GLISSE_MIN_DU_TAMPON: f32 = 4.0;
/// En deçà, sur l'un ou l'autre côté, un glissé ne trace pas une zone à garder : un clic qui a
/// tremblé ôterait presque toute l'image. Les poignées vont plus petit.
const ROGNAGE_MIN_TRACE: f32 = 8.0;

/// Ce que l'utilisateur a choisi dans la barre d'outils.
///
/// Les tailles sont en points d'écran ; `echelle` — les pixels de l'image par point —
/// les convertit. Une capture Retina compte deux pixels par point : sans elle, un trait
/// « moyen » y paraîtrait deux fois plus fin que sur une capture ordinaire.
#[derive(Clone, Debug, PartialEq)]
pub struct Reglages {
    pub couleur: Couleur,
    pub taille: Taille,
    pub motif: Motif,
    /// La forme des étapes numérotées.
    pub forme: FormeEtape,
    /// La forme de la zone d'un masque, et celle qui choisit des annotations.
    pub zone_du_masque: FormeDeZone,
    pub zone_de_selection: FormeDeZone,
    /// Les styles de la flèche et du texte (issue #43).
    pub courbe: bool,
    pub double: bool,
    pub profil: ProfilDeFleche,
    pub style_de_texte: StyleTexte,
    /// La forme d'un projecteur, et celle d'une loupe (issue #44).
    pub forme_du_projecteur: Silhouette,
    pub forme_de_la_loupe: Silhouette,
    /// La bulle (issue #46) : sa forme, sa queue, son bord, son ombre. Ils valent pour tout
    /// texte qui a un fond ; la queue, pour celui qui pointe.
    pub forme_de_bulle: FormeDeBulle,
    pub queue: Queue,
    pub bord: bool,
    pub ombre: bool,
    /// L'alignement des lignes d'un texte.
    pub alignement: Alignement,
    /// Ce qui relie une loupe au détail qu'elle agrandit (issue #45) ; `None`, rien.
    pub lien_de_loupe: Option<Lien>,
    /// Le tampon en main, que l'outil tampon appose (issue #53) ; `None`, aucun de choisi.
    pub tampon: Option<Dessin>,
    /// L'opacité des tampons, en pourcents.
    pub opacite_du_tampon: u8,
    /// L'outil tampon trace la zone d'une capture à détourer, au lieu d'apposer.
    pub detourer: bool,
    pub echelle: f32,
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages {
            couleur: palette()[0].1,
            taille: Taille::Moyenne,
            motif: Motif::Mosaique,
            forme: FormeEtape::Cercle,
            zone_du_masque: FormeDeZone::Rectangle,
            zone_de_selection: FormeDeZone::Rectangle,
            courbe: false,
            double: false,
            profil: ProfilDeFleche::Classique,
            style_de_texte: StyleTexte::Contour,
            forme_du_projecteur: Silhouette::Rectangle,
            // Rectangulaire : le détail d'une notice est une ligne, un bouton, un champ —
            // une ellipse aplatie en rognerait les coins.
            forme_de_la_loupe: Silhouette::Rectangle,
            forme_de_bulle: FormeDeBulle::Arrondie,
            queue: Queue::Pointe,
            bord: false,
            ombre: false,
            alignement: Alignement::Gauche,
            // L'encadrement se fait seul : une lentille posée loin de son détail dit d'où elle
            // vient.
            lien_de_loupe: Some(Lien::Net),
            tampon: None,
            opacite_du_tampon: OPACITE_PLEINE,
            detourer: false,
            echelle: 1.0,
        }
    }
}

impl Reglages {
    fn par_taille(&self, fine: f32, moyenne: f32, grande: f32) -> f32 {
        let points = match self.taille {
            Taille::Fine => fine,
            Taille::Moyenne => moyenne,
            Taille::Grande => grande,
        };
        dixieme(points * self.echelle.max(0.25))
    }

    pub(crate) fn trait_(&self) -> Trace {
        Trace {
            couleur: self.couleur,
            epaisseur: self.par_taille(2.0, 4.0, 8.0),
        }
    }

    fn trait_de_surligneur(&self) -> Trace {
        Trace {
            couleur: self.couleur,
            epaisseur: self.par_taille(12.0, 20.0, 30.0),
        }
    }

    fn taille_de_texte(&self) -> f32 {
        self.par_taille(16.0, 24.0, 36.0)
    }

    /// La hauteur d'une étape numérotée : ses chiffres ont alors à peu près la hauteur des
    /// lettres d'un texte de la même taille.
    pub(crate) fn taille_d_etape(&self) -> f32 {
        self.par_taille(22.0, 30.0, 42.0)
    }

    /// Le voile des projecteurs : un gris bleuté presque noir, plus ou moins dense selon la
    /// taille — léger, moyen, fort.
    fn voile(&self) -> Couleur {
        let a = match self.taille {
            Taille::Fine => 0x70,
            Taille::Moyenne => 0x9c,
            Taille::Grande => 0xc8,
        };
        Couleur {
            a,
            ..VOILE_DES_PROJECTEURS
        }
    }

    /// Le grossissement d'une loupe, selon la taille : ×2, ×3, ×4.
    fn grossissement(&self) -> u32 {
        match self.taille {
            Taille::Fine => 2,
            Taille::Moyenne => 3,
            Taille::Grande => 4,
        }
    }

    /// Le trait d'une loupe : un filet de la couleur choisie, net sur toute image.
    fn trait_de_loupe(&self) -> Trace {
        Trace {
            couleur: self.couleur,
            epaisseur: dixieme(3.0 * self.echelle.max(0.25)),
        }
    }

    fn motif_de_masque(&self, graine: u32) -> GenreMasque {
        match self.motif {
            Motif::Mosaique => GenreMasque::Mosaique {
                couleur: GRIS_MOSAIQUE,
                grain: self.grain_de_mosaique(),
                graine,
            },
            Motif::Aplat => GenreMasque::Aplat {
                couleur: NOIR_APLAT,
            },
            Motif::Pixelisation => GenreMasque::Pixelisation {
                grain: self.grain_de_pixelisation(),
            },
        }
    }

    fn grain_de_mosaique(&self) -> u32 {
        self.par_taille(4.0, 6.0, 10.0).round().max(2.0) as u32
    }

    /// Plus gros que celui de la mosaïque : une pixelisation lit ce qu'elle couvre, et des
    /// pavés de la hauteur d'une lettre la laisseraient presque lire.
    fn grain_de_pixelisation(&self) -> u32 {
        (self.par_taille(8.0, 12.0, 18.0).round() as u32).max(GRAIN_MIN_PIXELISATION)
    }

    /// La taille d'un tampon posé d'un clic, en pixels de l'image. Un dessin vectoriel prend
    /// la surface d'un carré de [`COTE_DU_TAMPON`] points : une coche est carrée,
    /// « CONFIDENTIEL » s'allonge sans grossir. Une image se pose à sa taille d'écran : celle
    /// que dit sa densité, 1× sans densité. Ni l'un ni l'autre ne dépassent
    /// [`PART_MAX_DU_TAMPON`] de l'image, de chaque côté.
    fn taille_du_tampon(&self, dessin: &Dessin, gardee: RectPx) -> Option<(f32, f32)> {
        let (l, h) = dessin.dimensions().ok()?;
        let echelle = self.echelle.max(0.25);
        let (tl, th) = match dessin {
            Dessin::Image(_) => {
                let densite = dessin
                    .densite()
                    .map_or(1.0, |d| (d.ppp() / crate::plateforme::PPP_DE_BASE) as f32)
                    .max(0.25);
                (l / densite * echelle, h / densite * echelle)
            }
            Dessin::Vecteur(_) => {
                let r = (l / h).sqrt();
                let cote = COTE_DU_TAMPON * echelle;
                (cote * r, cote / r)
            }
        };
        let k = (gardee.largeur as f32 * PART_MAX_DU_TAMPON / tl)
            .min(gardee.hauteur as f32 * PART_MAX_DU_TAMPON / th)
            .min(1.0);
        Some((dixieme(tl * k).max(1.0), dixieme(th * k).max(1.0)))
    }
}

/// Le milieu tiré de `depart` à `actuel` : il bouge comme le pointeur, sans sauter sous lui.
fn courbe(avant: Point, depart: Point, actuel: Point) -> Point {
    au_dixieme(Point::new(
        avant.x + actuel.x - depart.x,
        avant.y + actuel.y - depart.y,
    ))
}

/// Une mesure au dixième de pixel : la souris n'est pas plus précise, et le document se
/// lit mieux avec `883.1` qu'avec `883.03796`.
fn dixieme(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

fn au_dixieme(p: Point) -> Point {
    Point::new(dixieme(p.x), dixieme(p.y))
}

/// Le liseré d'un texte : clair autour d'un texte sombre, sombre autour d'un texte clair —
/// la règle qui donne leur encre aux chiffres d'une étape.
fn lisere(couleur: Couleur, taille: f32) -> Trace {
    Trace {
        couleur: couleur.encre_lisible(),
        epaisseur: dixieme((taille * 0.08).max(1.0)),
    }
}

/// Un geste de la souris en cours, en pixels de l'image.
#[derive(Clone, Debug, PartialEq)]
enum Geste {
    /// D'un point à un autre : flèche, ligne, rectangle, ellipse.
    Trace {
        outil: Outil,
        de: Point,
        vers: Point,
    },
    /// À main levée : crayon, surligneur.
    MainLevee { outil: Outil, points: Vec<Point> },
    /// Une étape numérotée qu'on pose : elle suit le pointeur jusqu'au relâché.
    Pose { centre: Point },
    /// Le milieu d'une flèche courbe, tiré par sa poignée : `avant`, le milieu au début du
    /// geste ; il suit le pointeur de `depart` à `actuel`.
    Courbure {
        indice: usize,
        depart: Point,
        actuel: Point,
        avant: Point,
    },
    /// Les annotations choisies, déplacées ensemble : `avant`, leur forme au début du geste.
    Deplacement {
        indices: Vec<usize>,
        depart: Point,
        actuel: Point,
        avant: Vec<Annotation>,
    },
    /// Une zone qu'on trace : celle d'un masque, ou celle qui choisit des annotations
    /// (`outil`). Rectangle et ellipse : les deux coins ; main levée : le tracé ; lasso : les
    /// sommets posés, et `survol` le pointeur, là où irait le suivant.
    Zone {
        outil: Outil,
        forme: FormeDeZone,
        points: Vec<Point>,
        survol: Option<Point>,
    },
    /// Une poignée d'étirement, ou le bout d'un trait, tirés jusqu'à `actuel` (issue #48) :
    /// `avant`, les annotations choisies au début du geste ; `gabarit`, ce qu'elles étirent.
    Etirement {
        indices: Vec<usize>,
        prise: Prise,
        gabarit: Gabarit,
        /// Où est la poignée tirée ; `decalage`, d'elle au pointeur qui l'a saisie.
        actuel: Point,
        decalage: (f32, f32),
        avant: Vec<Annotation>,
    },
    /// La poignée de rotation, tirée de `depart` à `actuel` autour de `centre` : `avant`, la
    /// rotation au début du geste.
    Rotation {
        indice: usize,
        centre: Point,
        depart: Point,
        actuel: Point,
        avant: f32,
    },
    /// Un repère qu'on pose depuis une règle, ou qu'on tire (issue #47) : horizontal ou
    /// vertical, son indice s'il existe déjà, et où il est.
    Repere {
        horizontal: bool,
        indice: Option<usize>,
        valeur: f32,
    },
    /// Ce qu'on garde de l'image (ADR 0059), tiré, déplacé ou retracé de `depart` à
    /// `actuel` : `avant`, la zone gardée au début du geste.
    Rognage {
        saisie: SaisieDuRognage,
        depart: Point,
        actuel: Point,
        avant: RectPx,
    },
}

/// Par quoi l'on tient la zone gardée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SaisieDuRognage {
    /// Une poignée : le côté qu'elle tire sur chaque axe, comme [`geometrie::etirer`].
    Poignee([i8; 2]),
    /// Le dedans : la zone se déplace.
    Dedans,
    /// Ailleurs : une autre zone se trace.
    Trace,
}

/// Un texte en cours de saisie. Il n'entre dans le document qu'une fois validé.
#[derive(Clone, Debug, PartialEq)]
pub struct TexteEnCours {
    pub position: Point,
    pub contenu: String,
    taille: f32,
    /// La couleur choisie : celle du fond d'un texte encadré, des lettres sinon.
    couleur: Couleur,
    style: StyleTexte,
    /// La pointe d'une bulle : là où l'on a cliqué pour la poser, ou celle qu'elle avait.
    pointe: Option<Point>,
    /// La mise en forme de la version 5 : l'alignement des lignes, la bulle, la rotation.
    alignement: Alignement,
    forme: Option<FormeDeBulle>,
    queue: Option<Queue>,
    bord: bool,
    ombre: bool,
    rotation: f32,
    /// L'indice du texte qu'il remplace, quand on modifie un texte existant.
    remplace: Option<usize>,
}

impl TexteEnCours {
    fn nouveau(
        position: Point,
        taille: f32,
        style: StyleTexte,
        pointe: Option<Point>,
        reglages: &Reglages,
    ) -> TexteEnCours {
        let encadre = matches!(style, StyleTexte::Encadre | StyleTexte::Bulle);
        TexteEnCours {
            position,
            contenu: String::new(),
            taille,
            couleur: reglages.couleur,
            style,
            pointe,
            remplace: None,
            alignement: reglages.alignement,
            forme: (encadre && reglages.forme_de_bulle != FormeDeBulle::Arrondie)
                .then_some(reglages.forme_de_bulle),
            queue: (style == StyleTexte::Bulle && reglages.queue != Queue::Pointe)
                .then_some(reglages.queue),
            bord: encadre && reglages.bord,
            ombre: reglages.ombre,
            rotation: 0.0,
        }
    }

    /// Sa taille, en pixels de l'image.
    pub fn taille(&self) -> f32 {
        self.taille
    }

    /// La pointe d'une bulle ; aucune pour un texte.
    pub fn pointe(&self) -> Option<Point> {
        self.pointe
    }

    fn annotation(&self) -> Option<Annotation> {
        let contenu = nettoyer(&self.contenu);
        (!contenu.trim().is_empty()).then(|| {
            let mut texte = Annotation::Texte {
                position: self.position,
                texte: contenu,
                taille: self.taille,
                couleur: self.couleur,
                graisse: Graisse::Grasse,
                contour: None,
                fond: None,
                pointe: self.pointe.filter(|_| self.style == StyleTexte::Bulle),
                alignement: self.alignement,
                forme: self.forme,
                queue: self.queue,
                bord: self.bord.then(|| lisere(self.couleur, self.taille)),
                ombre: self.ombre,
                rotation: self.rotation,
            };
            styler_texte(&mut texte, self.couleur, self.style);
            texte
        })
    }
}

/// Ce que le champ de saisie peut laisser passer et que le texte refuserait : une
/// tabulation, un retour chariot venu d'un copier-coller de Windows.
fn nettoyer(contenu: &str) -> String {
    contenu
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\t', " ")
}

/// Ce que l'historique rétablit et que l'enregistrement fixe : les annotations, le cadre, le
/// numéro suivant choisi à la main, et l'image d'origine. Annuler une étape posée sous un
/// numéro choisi rend ce numéro à la suivante : une étape posée au mauvais endroit se repose
/// sous le même numéro. L'origine change quand une capture s'accole à une autre (ADR 0036) :
/// annuler l'assemblage la rend, annotations comprises. Le nom d'une image collée, fixé au
/// premier enregistrement, passe à tout l'historique : annuler ne le défait pas. La
/// provenance ne change pas.
#[derive(Clone, Debug, PartialEq)]
struct Etat {
    objets: ccraft_coeur::Objets,
    annotations: Vec<Annotation>,
    cadre: Option<Cadre>,
    suivant_choisi: Option<u32>,
    origine: Origine,
    /// Les repères (issue #47) : ils s'enregistrent avec le document, et s'annulent.
    reperes: Option<Reperes>,
    /// Ce qu'on garde de l'image (ADR 0059).
    rognage: Option<RectPx>,
    illustration: Option<ccraft_coeur::illustration::Illustration>,
    cotes: Vec<ccraft_coeur::mesures::Cote>,
}

/// L'historique : chaque modification y dépose l'état d'avant.
#[derive(Default)]
struct Historique {
    passe: Vec<Etat>,
    futur: Vec<Etat>,
}

const HISTORIQUE_MAX: usize = 500;

/// Un document ouvert dans l'éditeur, et tout ce qu'on est en train d'y faire.
pub struct Edition {
    document: Document,
    /// Le document tel qu'enregistré : il est modifié si ses annotations ou son cadre en
    /// diffèrent. Le numéro suivant choisi ne s'enregistre pas, et n'y compte pas.
    enregistre: Etat,
    historique: Historique,
    /// Les annotations choisies, par indice croissant.
    selection: Vec<usize>,
    geste: Option<Geste>,
    texte: Option<TexteEnCours>,
    graine: u32,
    /// Le numéro de la prochaine étape, quand l'utilisateur l'a choisi ; sinon, il suit la
    /// dernière étape du document.
    suivant_choisi: Option<u32>,
    /// À quoi s'aimante ce qu'on déplace, étire ou trace ; `None`, à rien (issue #49).
    aimant: Option<Aimant>,
    /// Les lignes de rappel du geste en cours : là où il vient de s'aimanter.
    rappels: Vec<Rappel>,
    /// Le geste en cours ajoute à la sélection, au lieu de la remplacer (Maj).
    ajout: bool,
    /// La zone que l'outil tampon vient de tracer pour un détourage (issue #53), que la
    /// fenêtre n'a pas encore prise.
    a_detourer: Option<RectPx>,
}

impl Edition {
    pub fn nouvelle(document: Document) -> Self {
        let graine = document.annotations.len() as u32 + 1;
        Edition {
            enregistre: Etat {
                objets: document.objets.clone(),
                annotations: document.annotations.clone(),
                cadre: document.cadre.clone(),
                suivant_choisi: None,
                origine: document.origine.clone(),
                reperes: document.reperes.clone(),
                rognage: document.rognage,
                illustration: document.illustration.clone(),
                cotes: document.cotes.clone(),
            },
            document,
            historique: Historique::default(),
            selection: Vec::new(),
            geste: None,
            texte: None,
            graine,
            suivant_choisi: None,
            aimant: None,
            rappels: Vec::new(),
            ajout: false,
            a_detourer: None,
        }
    }

    /// Le document tel qu'il s'enregistre : sans geste ni texte en cours.
    pub fn document(&self) -> &Document {
        &self.document
    }

    #[cfg(test)]
    pub fn document_mut_hors_historique(&mut self) -> &mut Document {
        &mut self.document
    }

    pub fn coter(&mut self, cotes: Vec<ccraft_coeur::mesures::Cote>) -> bool {
        let avant = self.etat();
        self.oublier_le_geste();
        self.document.cotes = cotes;
        self.consigner(avant)
    }

    pub fn illustrer(
        &mut self,
        illustration: Option<ccraft_coeur::illustration::Illustration>,
    ) -> bool {
        let avant = self.etat();
        self.oublier_le_geste();
        self.document.illustration = illustration;
        self.consigner(avant)
    }

    pub fn est_modifie(&self) -> bool {
        !self.conforme_a_l_enregistrement(&self.document)
    }

    /// Une modification externe des masques doit aussi invalider une extraction
    /// lorsque l’éditeur contient des annotations non enregistrées.
    pub fn conforme_a_l_enregistrement(&self, document: &Document) -> bool {
        document.objets == self.enregistre.objets
            && document.annotations == self.enregistre.annotations
            && document.cadre == self.enregistre.cadre
            && document.origine == self.enregistre.origine
            && document.reperes == self.enregistre.reperes
            && document.rognage == self.enregistre.rognage
            && document.illustration == self.enregistre.illustration
            && document.cotes == self.enregistre.cotes
    }

    /// Le document devient `assemble` — une capture accolée à celle-ci (ADR 0036) : son
    /// image d'origine, ses annotations et son rognage, déjà appliqué (ADR 0059). Il s'annule comme une annotation. Ce qui était en
    /// cours — un geste, une sélection — est abandonné : ses indices ne désignent plus rien.
    /// Le texte en saisie doit avoir été validé avant. Rend vrai si le document a changé.
    pub fn assembler(&mut self, assemble: Document) -> bool {
        let avant = self.etat();
        self.document.origine = assemble.origine;
        self.document.annotations = assemble.annotations;
        self.document.objets = assemble.objets;
        self.document.rognage = assemble.rognage;
        self.document.illustration = assemble.illustration;
        self.document.cotes = assemble.cotes;
        self.oublier_le_geste();
        self.consigner(avant)
    }

    /// Donne le nom `fichier` à l'image d'origine que le document appelle `ancien`, dans le
    /// document et dans tout l'historique : le nom d'une image collée, choisi au premier
    /// enregistrement. Annuler un assemblage fait après ne doit pas faire revenir l'ancien
    /// nom, qui ne désigne aucun fichier.
    pub fn renommer_l_origine(&mut self, ancien: &str, fichier: &str) {
        let etats = self
            .historique
            .passe
            .iter_mut()
            .chain(&mut self.historique.futur)
            .chain(std::iter::once(&mut self.enregistre));
        for origine in etats
            .map(|e| &mut e.origine)
            .chain(std::iter::once(&mut self.document.origine))
        {
            if origine.fichier == ancien {
                origine.fichier = fichier.to_owned();
            }
        }
    }

    pub fn marquer_enregistre(&mut self) {
        self.enregistre = self.etat();
    }

    /// Le cadre du document.
    pub fn cadre(&self) -> Option<&Cadre> {
        self.document.cadre.as_ref()
    }

    /// Pose un cadre, ou le retire ; s'annule comme une annotation. Rend vrai si le document
    /// a changé.
    pub fn encadrer(&mut self, cadre: Option<Cadre>) -> bool {
        let avant = self.etat();
        self.document.cadre = cadre;
        self.consigner(avant)
    }

    /// Ne garde de l'image que `zone`, ramenée dans ses bords ; `None`, l'image entière
    /// (ADR 0059). S'annule comme une annotation. Rend vrai si le document a changé.
    pub fn rogner(&mut self, zone: Option<RectPx>) -> bool {
        let (largeur, hauteur) = self.dimensions();
        let entiere = RectPx {
            x: 0,
            y: 0,
            largeur,
            hauteur,
        };
        let gardee = match zone {
            None => None,
            Some(z) => match commune(z, entiere) {
                Some(z) => (z != entiere).then_some(z),
                None => return false,
            },
        };
        let avant = self.etat();
        self.document.rognage = gardee;
        self.consigner(avant)
    }

    /// Ce que saisirait un appui en `point`, sur la poignée `prise` s'il y en a une dessous :
    /// dedans, la zone se déplace ; ailleurs, une autre se trace. Une image entière n'a rien à
    /// déplacer.
    pub fn saisie_du_rognage(&self, prise: Option<[i8; 2]>, point: Point) -> SaisieDuRognage {
        match prise {
            Some(prise) => SaisieDuRognage::Poignee(prise),
            None if self.document.rognage.is_some()
                && est_dans(point, rect_de(&self.document.zone_gardee())) =>
            {
                SaisieDuRognage::Dedans
            }
            None => SaisieDuRognage::Trace,
        }
    }

    /// Saisit la zone gardée en `point`, comme le dit [`Edition::saisie_du_rognage`].
    pub fn saisir_le_rognage(&mut self, prise: Option<[i8; 2]>, point: Point) {
        self.tenir_le_rognage(self.saisie_du_rognage(prise, point), point);
    }

    /// Saisit la zone gardée pour la déplacer, d'où que parte le geste : Espace tenu, sur
    /// l'écran figé (issue #87). Faux si l'image est gardée entière : elle n'a nulle part où
    /// aller.
    pub fn saisir_la_zone(&mut self, point: Point) -> bool {
        let deplacable = self.document.rognage.is_some();
        if deplacable {
            self.tenir_le_rognage(SaisieDuRognage::Dedans, point);
        }
        deplacable
    }

    fn tenir_le_rognage(&mut self, saisie: SaisieDuRognage, point: Point) {
        let point = au_dixieme(point);
        self.rappels.clear();
        self.selection.clear();
        self.geste = Some(Geste::Rognage {
            saisie,
            depart: point,
            actuel: point,
            avant: self.document.zone_gardee(),
        });
    }

    /// Par quoi le geste en cours tient la zone gardée, si c'en est un.
    pub fn rognage_saisi(&self) -> Option<SaisieDuRognage> {
        match &self.geste {
            Some(Geste::Rognage { saisie, .. }) => Some(*saisie),
            _ => None,
        }
    }

    /// Pousse la zone gardée de (`dx`, `dy`) pixels, sans sortir de l'image : les flèches du
    /// clavier, quand l'outil « Recadrer » est en main.
    pub fn pousser_le_rognage(&mut self, dx: f32, dy: f32) -> bool {
        let (Some(zone), None) = (self.document.rognage, &self.geste) else {
            return false;
        };
        let (largeur, hauteur) = self.dimensions();
        let de = [dx.round() as i64, dy.round() as i64];
        self.rogner(Some(geometrie::deplacer(zone, de, [largeur, hauteur])))
    }

    /// Ce qu'on garde de l'image, le geste en cours compris.
    pub fn rognage_affiche(&self) -> RectPx {
        self.rognage_du_geste()
            .unwrap_or_else(|| self.document.zone_gardee())
    }

    /// La zone que donne le geste en cours, si c'en est un de rognage : `None` aussi pour un
    /// tracé trop petit pour en être un.
    fn rognage_du_geste(&self) -> Option<RectPx> {
        let Some(Geste::Rognage {
            saisie,
            depart,
            actuel,
            avant,
        }) = &self.geste
        else {
            return None;
        };
        let (largeur, hauteur) = self.dimensions();
        let image = [largeur, hauteur];
        let (dx, dy) = (actuel.x - depart.x, actuel.y - depart.y);
        let de = [dx.round() as i64, dy.round() as i64];
        match saisie {
            SaisieDuRognage::Poignee(prise) => Some(geometrie::etirer(*avant, *prise, de, image)),
            SaisieDuRognage::Dedans => Some(geometrie::deplacer(*avant, de, image)),
            SaisieDuRognage::Trace if dx.abs().min(dy.abs()) < ROGNAGE_MIN_TRACE => None,
            SaisieDuRognage::Trace => geometrie::selection_en_pixels(
                [depart.x, depart.y, actuel.x, actuel.y],
                [largeur as f32, hauteur as f32],
                image,
            ),
        }
    }

    /// Les annotations choisies, par indice croissant.
    pub fn selection(&self) -> &[usize] {
        &self.selection
    }

    pub fn texte_en_cours(&self) -> Option<&TexteEnCours> {
        self.texte.as_ref()
    }

    pub fn texte_en_cours_mut(&mut self) -> Option<&mut TexteEnCours> {
        self.texte.as_mut()
    }

    pub fn geste_en_cours(&self) -> bool {
        self.geste.is_some()
    }

    fn dimensions(&self) -> (u32, u32) {
        (self.document.origine.largeur, self.document.origine.hauteur)
    }

    /// Le document à afficher : avec le geste en cours et le texte en cours de saisie. Ce
    /// qui ne se rendrait pas en est retiré, et la raison rendue — un texte dont la police
    /// n'a pas un caractère.
    pub fn apercu(&self, reglages: &Reglages) -> (Document, Option<String>) {
        let mut apercu = self.document.clone();
        match &self.geste {
            Some(Geste::Courbure {
                indice,
                depart,
                actuel,
                avant,
            }) => {
                if let Some(a) = apercu.annotations.get_mut(*indice) {
                    poser_la_poignee(a, courbe(*avant, *depart, *actuel));
                }
            }
            Some(Geste::Deplacement {
                indices,
                depart,
                actuel,
                avant,
            }) => {
                let deplacees = deplacees(
                    avant,
                    actuel.x - depart.x,
                    actuel.y - depart.y,
                    self.dimensions(),
                );
                for (&i, a) in indices.iter().zip(deplacees) {
                    apercu.annotations[i] = a;
                }
            }
            Some(geste @ (Geste::Etirement { .. } | Geste::Rotation { .. })) => {
                for (i, a) in self.transformees(geste) {
                    apercu.annotations[i] = a;
                }
            }
            Some(Geste::Repere { .. }) => {}
            Some(Geste::Rognage { .. }) => apercu.rognage = self.rognage_du_geste(),
            Some(geste) => {
                if let Some(a) = self.annotation_du_geste(geste, reglages) {
                    objets::ajouter(&mut apercu, a);
                }
            }
            None => {}
        }
        apercu.reperes = self.reperes_affiches();
        if let Some(texte) = &self.texte {
            if let Some(i) = texte.remplace {
                objets::retirer(&mut apercu, &[i]);
            }
            if let Some(a) = texte.annotation() {
                let mut essai = apercu.clone();
                essai.annotations.push(a);
                match essai.valider() {
                    Ok(()) => apercu = essai,
                    Err(erreur) => return (apercu, Some(raison(&erreur.to_string()))),
                }
            }
        }
        (apercu, None)
    }

    // --- La souris ---------------------------------------------------------------------

    /// Le bouton s'enfonce en `point`, sans Maj.
    #[cfg(test)]
    pub fn appuyer(&mut self, outil: Outil, point: Point, tolerance: f32, reglages: &Reglages) {
        self.appuyer_avec(outil, point, tolerance, reglages, false);
    }

    /// Le bouton s'enfonce en `point` ; `ajout` (Maj) ajoute à la sélection ce que l'appui
    /// touche, ou l'en retire, au lieu de la remplacer. `tolerance` : la distance, en pixels
    /// de l'image, à laquelle un clic touche encore une annotation. Un lasso ouvert prend
    /// l'appui comme un sommet, quel que soit l'outil.
    pub fn appuyer_avec(
        &mut self,
        outil: Outil,
        point: Point,
        tolerance: f32,
        reglages: &Reglages,
        ajout: bool,
    ) {
        let point = au_dixieme(point);
        self.rappels.clear();
        self.ajout = ajout;
        if self.lasso_en_cours() {
            self.poser_sommet(outil, point, tolerance, reglages);
            return;
        }
        if outil == Outil::Selection
            && let Some((indice, milieu)) = self.poignee_choisie()
            && (point.x - milieu.x).hypot(point.y - milieu.y) <= tolerance * PRISE_DE_LA_POIGNEE
        {
            self.geste = Some(Geste::Courbure {
                indice,
                depart: point,
                actuel: point,
                avant: milieu,
            });
            return;
        }
        if outil == Outil::Selection
            && !ajout
            && let Some(poignee) = self.poignee_sous(point, tolerance)
        {
            self.geste = self.saisir(poignee, point);
            return;
        }
        self.geste = match outil {
            Outil::Selection => match self.toucher(point, tolerance) {
                // Maj : l'annotation touchée entre dans la sélection, ou en sort.
                Some(indice) if ajout && self.selection.contains(&indice) => {
                    self.basculer_dans_la_selection(indice);
                    None
                }
                // Saisir une annotation choisie emporte toutes les autres avec elle.
                Some(indice) => {
                    if ajout {
                        self.basculer_dans_la_selection(indice);
                    } else if !self.selection.contains(&indice) {
                        self.selectionner(Some(indice));
                    }
                    Some(Geste::Deplacement {
                        indices: self.selection.clone(),
                        depart: point,
                        actuel: point,
                        avant: self
                            .selection
                            .iter()
                            .map(|&i| self.document.annotations[i].clone())
                            .collect(),
                    })
                }
                None => match self.repere_sous(point, tolerance) {
                    // Un repère se reprend où il est, et se retire en le rendant à sa règle.
                    Some((horizontal, indice)) => Some(Geste::Repere {
                        horizontal,
                        indice: Some(indice),
                        valeur: if horizontal { point.y } else { point.x },
                    }),
                    None => {
                        if !ajout {
                            self.selection.clear();
                        }
                        Some(zone_commencee(outil, reglages.zone_de_selection, point))
                    }
                },
            },
            Outil::Masque => {
                self.selection.clear();
                Some(zone_commencee(outil, reglages.zone_du_masque, point))
            }
            Outil::Crayon | Outil::Surligneur => Some(Geste::MainLevee {
                outil,
                points: vec![point],
            }),
            Outil::Texte | Outil::Cadre => None,
            Outil::Rogner => {
                self.saisir_le_rognage(None, point);
                return;
            }
            // Le tampon trace la zone d'un détourage, ou s'appose ; sans tampon en main, il
            // n'a rien à faire.
            Outil::Tampon if reglages.detourer => {
                self.selection.clear();
                Some(zone_commencee(outil, FormeDeZone::Rectangle, point))
            }
            Outil::Tampon => reglages.tampon.as_ref().map(|_| {
                self.selection.clear();
                Geste::Trace {
                    outil,
                    de: point,
                    vers: point,
                }
            }),
            Outil::Numero => {
                self.selection.clear();
                Some(Geste::Pose { centre: point })
            }
            Outil::Fleche
            | Outil::Ligne
            | Outil::Rectangle
            | Outil::Ellipse
            | Outil::Projecteur
            | Outil::Loupe
            | Outil::Bulle => {
                self.selection.clear();
                // Le départ d'un tracé s'aimante comme son arrivée ; pas la cible d'une
                // bulle, qui désigne ce qui est sous elle.
                let de = if aimante_son_trace(outil) {
                    self.aimanter_le_point(point, &[]).0
                } else {
                    point
                };
                Some(Geste::Trace {
                    outil,
                    de,
                    vers: de,
                })
            }
        };
    }

    pub fn glisser(&mut self, point: Point) {
        let point = au_dixieme(point);
        self.rappels.clear();
        // Ce qui s'aimante se calcule avant de toucher au geste : les cibles lisent le
        // document.
        match &self.geste {
            Some(Geste::Trace { outil, .. }) if aimante_son_trace(*outil) => {
                let (p, rappels) = self.aimanter_le_point(point, &[]);
                self.rappels = rappels;
                if let Some(Geste::Trace { vers, .. }) = &mut self.geste {
                    *vers = p;
                }
                return;
            }
            Some(Geste::Deplacement {
                indices,
                depart,
                avant,
                ..
            }) => {
                let (dx, dy) = (point.x - depart.x, point.y - depart.y);
                let (cx, cy, rappels) = self.aimanter_le_deplacement(indices, avant, dx, dy);
                self.rappels = rappels;
                if let Some(Geste::Deplacement { actuel, .. }) = &mut self.geste {
                    *actuel = au_dixieme(Point::new(point.x + cx, point.y + cy));
                }
                return;
            }
            Some(Geste::Etirement {
                indices, decalage, ..
            }) => {
                // C'est la poignée qui s'aimante, pas le pointeur qui la tient.
                let tiree = Point::new(point.x + decalage.0, point.y + decalage.1);
                let (p, rappels) = self.aimanter_le_point(tiree, indices);
                self.rappels = rappels;
                if let Some(Geste::Etirement { actuel, .. }) = &mut self.geste {
                    *actuel = p;
                }
                return;
            }
            Some(Geste::Repere { horizontal, .. }) => {
                let horizontal = *horizontal;
                let p = self.aimanter_le_repere(point);
                if let Some(Geste::Repere { valeur, .. }) = &mut self.geste {
                    *valeur = if horizontal { p.y } else { p.x };
                }
                return;
            }
            _ => {}
        }
        match &mut self.geste {
            Some(Geste::Trace { vers, .. }) => *vers = point,
            Some(
                Geste::MainLevee { points, .. }
                | Geste::Zone {
                    forme: FormeDeZone::Libre,
                    points,
                    ..
                },
            ) => {
                // Un point par pixel parcouru au plus : la souris en donne bien plus, et un
                // trait de milliers de points ne dessine rien de mieux.
                if points
                    .last()
                    .is_none_or(|d| (d.x - point.x).hypot(d.y - point.y) >= 1.0)
                {
                    points.push(point);
                }
            }
            Some(Geste::Zone {
                forme: FormeDeZone::Lasso,
                survol,
                ..
            }) => *survol = Some(point),
            Some(Geste::Zone { points, .. }) => {
                if let Some(coin) = points.get_mut(1) {
                    *coin = point;
                }
            }
            Some(
                Geste::Deplacement { actuel, .. }
                | Geste::Courbure { actuel, .. }
                | Geste::Rotation { actuel, .. }
                | Geste::Rognage { actuel, .. },
            ) => *actuel = point,
            Some(Geste::Etirement { .. }) => {}
            Some(Geste::Pose { centre }) => *centre = point,
            Some(Geste::Repere { .. }) | None => {}
        }
    }

    /// Le bouton se relâche. Rend vrai si le document a changé. Un lasso reste ouvert : le
    /// relâché, au bout d'un glissé, y pose un sommet.
    pub fn relacher(&mut self, reglages: &Reglages) -> bool {
        self.rappels.clear();
        if matches!(self.geste, Some(Geste::Rognage { .. })) {
            let zone = self.rognage_du_geste();
            self.geste = None;
            return zone.is_some() && self.rogner(zone);
        }
        let Some(geste) = self.geste.take() else {
            return false;
        };
        match geste {
            geste @ (Geste::Etirement { .. } | Geste::Rotation { .. }) => {
                let transformees = self.transformees(&geste);
                if transformees
                    .iter()
                    .all(|(i, a)| self.document.annotations.get(*i) == Some(a))
                {
                    return false;
                }
                self.modifier(|annotations| {
                    for (i, a) in transformees {
                        annotations[i] = a;
                    }
                });
                true
            }
            Geste::Repere {
                horizontal,
                indice,
                valeur,
            } => self.poser_le_repere(horizontal, indice, valeur),
            Geste::Trace {
                outil: Outil::Bulle,
                de,
                vers,
            } => {
                // Un glissé pose la bulle où il s'arrête ; un clic, près de sa cible.
                let ou = ((vers.x - de.x).hypot(vers.y - de.y) >= 4.0).then_some(vers);
                self.commencer_bulle(de, ou, reglages);
                false
            }
            Geste::Courbure {
                indice,
                depart,
                actuel,
                avant,
            } => {
                if (actuel.x - depart.x).hypot(actuel.y - depart.y) < 0.5 {
                    return false;
                }
                self.modifier(|annotations| {
                    if let Some(a) = annotations.get_mut(indice) {
                        poser_la_poignee(a, courbe(avant, depart, actuel));
                    }
                });
                true
            }
            Geste::Deplacement {
                indices,
                depart,
                actuel,
                avant,
            } => {
                let (dx, dy) = (actuel.x - depart.x, actuel.y - depart.y);
                if dx.hypot(dy) < 0.5 {
                    return false;
                }
                let deplacees = deplacees(&avant, dx, dy, self.dimensions());
                self.modifier(|annotations| {
                    for (i, a) in indices.into_iter().zip(deplacees) {
                        annotations[i] = a;
                    }
                });
                true
            }
            Geste::Zone {
                outil,
                forme: FormeDeZone::Lasso,
                mut points,
                survol,
            } => {
                if let Some(fin) = survol
                    && points
                        .last()
                        .is_none_or(|d| (d.x - fin.x).hypot(d.y - fin.y) >= 1.0)
                {
                    points.push(fin);
                }
                self.geste = Some(Geste::Zone {
                    outil,
                    forme: FormeDeZone::Lasso,
                    points,
                    survol,
                });
                false
            }
            geste => self.achever(geste, reglages),
        }
    }

    /// Fait du geste achevé ce qu'il trace : une annotation, ou une sélection. Rend vrai si
    /// le document a changé.
    fn achever(&mut self, geste: Geste, reglages: &Reglages) -> bool {
        if let Geste::Zone {
            outil: Outil::Tampon,
            points,
            ..
        } = &geste
        {
            if let Some(ZoneMasque::Rectangle(zone)) =
                self.zone_de_masque(FormeDeZone::Rectangle, points)
            {
                // Dans ce qu'on voit de l'image : un tampon ne reprend pas ce qu'on a ôté.
                self.a_detourer = commune(zone, self.document.zone_gardee());
            }
            return false;
        }
        if let Geste::Zone {
            outil: Outil::Selection,
            forme,
            points,
            ..
        } = &geste
        {
            let avant = std::mem::take(&mut self.selection);
            self.choisir_dans(*forme, points);
            if self.ajout {
                self.selection.extend(avant);
                self.selection.sort_unstable();
                self.selection.dedup();
            }
            return false;
        }
        match self.annotation_du_geste(&geste, reglages) {
            Some(annotation) => {
                self.ajouter(annotation);
                true
            }
            None => false,
        }
    }

    // --- Le lasso ------------------------------------------------------------------------

    pub fn lasso_en_cours(&self) -> bool {
        matches!(
            self.geste,
            Some(Geste::Zone {
                forme: FormeDeZone::Lasso,
                ..
            })
        )
    }

    /// Un clic avec le lasso : il pose un sommet — le premier, s'il n'y a pas encore de
    /// lasso. Un clic sur le premier sommet, à `tolerance` près, le referme. Rend vrai si le
    /// document a changé.
    pub fn poser_sommet(
        &mut self,
        outil: Outil,
        point: Point,
        tolerance: f32,
        reglages: &Reglages,
    ) -> bool {
        let point = au_dixieme(point);
        match &mut self.geste {
            Some(Geste::Zone {
                forme: FormeDeZone::Lasso,
                points,
                survol,
                ..
            }) => {
                *survol = Some(point);
                let proche = |q: &Point| (q.x - point.x).hypot(q.y - point.y) <= tolerance;
                if points.len() >= 3 && points.first().is_some_and(proche) {
                    return self.fermer_lasso(reglages);
                }
                // Un double-clic pose deux fois le même sommet : le second n'en est pas un.
                if !points.last().is_some_and(proche) {
                    points.push(point);
                }
                false
            }
            _ => {
                if outil == Outil::Selection || outil == Outil::Masque {
                    self.selection.clear();
                    self.geste = Some(zone_commencee(outil, FormeDeZone::Lasso, point));
                }
                false
            }
        }
    }

    /// Le pointeur, au-dessus de l'image : un lasso ouvert le suit jusqu'au prochain sommet.
    pub fn survoler(&mut self, point: Point) {
        if let Some(Geste::Zone {
            forme: FormeDeZone::Lasso,
            survol,
            ..
        }) = &mut self.geste
        {
            *survol = Some(au_dixieme(point));
        }
    }

    /// Referme le lasso ouvert : il devient un masque, ou choisit ce qu'il entoure. Rend vrai
    /// si le document a changé.
    pub fn fermer_lasso(&mut self, reglages: &Reglages) -> bool {
        if !self.lasso_en_cours() {
            return false;
        }
        let geste = self.geste.take().expect("un lasso en cours");
        self.achever(geste, reglages)
    }

    /// Retire le dernier sommet du lasso ouvert ; sans sommet, le lasso est abandonné. Rend
    /// faux s'il n'y avait pas de lasso.
    pub fn retirer_dernier_sommet(&mut self) -> bool {
        let Some(Geste::Zone {
            forme: FormeDeZone::Lasso,
            points,
            ..
        }) = &mut self.geste
        else {
            return false;
        };
        points.pop();
        if points.is_empty() {
            self.geste = None;
        }
        true
    }

    /// La zone qu'on trace, pour que l'écran en dessine le bord : sa forme et ses points, en
    /// pixels de l'image — pour un lasso, ses sommets puis le pointeur.
    pub fn zone_en_cours(&self) -> Option<(FormeDeZone, Vec<Point>)> {
        let Some(Geste::Zone {
            forme,
            points,
            survol,
            ..
        }) = &self.geste
        else {
            return None;
        };
        let mut points = points.clone();
        if *forme == FormeDeZone::Lasso {
            points.extend(*survol);
        }
        Some((*forme, points))
    }

    /// Pose une étape numérotée en `centre`, d'un clic : elle prend le numéro suivant.
    pub fn poser_etape(&mut self, centre: Point, reglages: &Reglages) {
        self.selection.clear();
        let etape = self.etape_en(au_dixieme(centre), reglages);
        self.ajouter(etape);
    }

    fn ajouter(&mut self, annotation: Annotation) {
        if annotation.est_un_masque() {
            self.graine = self.graine.wrapping_add(1);
        }
        let etape = matches!(annotation, Annotation::Etape { .. });
        let avant = self.etat();
        if matches!(annotation, Annotation::Projecteur { .. }) {
            self.selection.iter_mut().for_each(|i| *i += 1);
        }
        objets::ajouter(&mut self.document, annotation);
        self.consigner(avant);
        // La suivante suit celle-ci : le numéro choisi n'a servi qu'une fois.
        if etape {
            self.suivant_choisi = None;
        }
    }

    /// Pose un masque rectangulaire sur chacune de `zones` — celles que le masquage assisté
    /// a proposées et qu'on a cochées (issue #62) —, en une seule modification de
    /// l'historique : Annuler les retire ensemble. Chacun est une annotation ordinaire, qui se
    /// choisit, se déplace et se supprime seule.
    ///
    /// Le motif est celui des réglages, la pixelisation exceptée : elle garde la teinte de ce
    /// qu'elle couvre, et ces masques doivent détruire ce qu'ils couvrent — une mosaïque la
    /// remplace. Une zone qui ne couvre aucun pixel de l'image ne pose rien. Rend le nombre de
    /// masques posés.
    pub fn masquer_les_zones(&mut self, zones: &[RectPx], reglages: &Reglages) -> usize {
        let (largeur, hauteur) = self.dimensions();
        let mut reglages = reglages.clone();
        if reglages.motif == Motif::Pixelisation {
            reglages.motif = Motif::Mosaique;
        }
        let mut masques = Vec::new();
        for &zone in zones {
            let zone = ZoneMasque::Rectangle(zone);
            if !zone.couvre_un_pixel(largeur, hauteur) {
                continue;
            }
            masques.push(Annotation::Masque {
                zone,
                motif: reglages.motif_de_masque(self.graine),
            });
            self.graine = self.graine.wrapping_add(1);
        }
        let n = masques.len();
        if n > 0 {
            // Le texte en saisie reste : les masques s'ajoutent après lui, sans déplacer
            // l'annotation qu'il remplace.
            self.geste = None;
            self.selection.clear();
            self.modifier(|annotations| annotations.extend(masques));
        }
        n
    }

    /// L'étape que poserait un clic en `centre` : le numéro suivant, les réglages. Son centre
    /// reste dans ce qu'on garde de l'image, pour qu'elle ne disparaisse pas au-delà du bord.
    fn etape_en(&self, centre: Point, reglages: &Reglages) -> Annotation {
        let g = rect_de(&self.document.zone_gardee());
        Annotation::Etape {
            numero: self.numero_suivant(),
            centre: Point::new(
                centre.x.clamp(g.x, g.x + g.largeur),
                centre.y.clamp(g.y, g.y + g.hauteur),
            ),
            taille: reglages.taille_d_etape(),
            forme: reglages.forme,
            couleur: reglages.couleur,
            ombre: reglages.ombre,
        }
    }

    /// Le voile des projecteurs déjà posés : tous les projecteurs d'un document partagent
    /// le même, et le cœur refuse deux voiles différents.
    fn voile_en_place(&self) -> Option<Couleur> {
        self.document.annotations.iter().find_map(|a| match a {
            Annotation::Projecteur { voile, .. } => Some(*voile),
            _ => None,
        })
    }

    // --- Les numéros ---------------------------------------------------------------------

    /// Le numéro de la prochaine étape : celui que l'utilisateur a choisi, sinon celui qui
    /// suit la dernière étape du document — la dernière posée, quel que soit son numéro —,
    /// sinon 1.
    pub fn numero_suivant(&self) -> u32 {
        self.suivant_choisi
            .unwrap_or_else(|| self.suivant_du_document())
    }

    fn suivant_du_document(&self) -> u32 {
        self.document
            .annotations
            .iter()
            .rev()
            .find_map(|a| match a {
                Annotation::Etape { numero, .. } => Some(numero.saturating_add(1)),
                _ => None,
            })
            .unwrap_or(1)
    }

    /// Choisit le numéro de la prochaine étape ; les suivantes continuent à partir de lui.
    pub fn choisir_numero_suivant(&mut self, numero: u32) {
        self.suivant_choisi = (numero != self.suivant_du_document()).then_some(numero);
    }

    /// Le numéro de l'étape choisie, si une seule annotation est choisie et que c'en est une.
    pub fn numero_de_la_selection(&self) -> Option<u32> {
        let &[i] = self.selection.as_slice() else {
            return None;
        };
        match self.document.annotations.get(i) {
            Some(Annotation::Etape { numero, .. }) => Some(*numero),
            _ => None,
        }
    }

    /// Change le numéro de l'étape choisie, seule. Rend vrai s'il a changé.
    pub fn renumeroter_selection(&mut self, nouveau: u32) -> bool {
        if self.numero_de_la_selection().is_none() {
            return false;
        }
        self.retoucher_selection(|a| {
            if let Annotation::Etape { numero, .. } = a {
                *numero = nouveau;
            }
        })
    }

    /// Abandonne le geste en cours, sans rien changer.
    pub fn abandonner_geste(&mut self) {
        self.geste = None;
    }

    /// Appose le tampon en main d'un clic, centré sur `centre`, à sa taille. Rend vrai si le
    /// document a changé : faux sans tampon en main.
    pub fn apposer(&mut self, centre: Point, reglages: &Reglages) -> bool {
        let centre = au_dixieme(centre);
        let Some(dessin) = reglages.tampon.as_ref() else {
            return false;
        };
        let Some(zone) = self.zone_du_tampon(dessin, centre, centre, reglages) else {
            return false;
        };
        self.selection.clear();
        self.ajouter(Annotation::Tampon {
            zone,
            dessin: dessin.clone(),
            opacite: reglages.opacite_du_tampon,
            rotation: 0.0,
            ombre: reglages.ombre,
        });
        true
    }

    /// La zone que l'outil tampon vient de tracer pour un détourage, une seule fois.
    pub fn prendre_la_zone_a_detourer(&mut self) -> Option<RectPx> {
        self.a_detourer.take()
    }

    /// Donne aux tampons choisis l'opacité `opacite`. Rend vrai si le document a changé.
    pub fn opacifier_les_tampons(&mut self, opacite: u8) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Tampon { opacite: o, .. } = a {
                *o = opacite;
            }
        })
    }

    /// L'opacité des tampons choisis, s'ils l'ont tous la même.
    pub fn opacite_des_tampons(&self) -> Option<u8> {
        let mut opacites =
            self.selection
                .iter()
                .filter_map(|&i| match self.document.annotations.get(i) {
                    Some(Annotation::Tampon { opacite, .. }) => Some(*opacite),
                    _ => None,
                });
        let premiere = opacites.next()?;
        opacites.all(|o| o == premiere).then_some(premiere)
    }

    /// La zone de masque que trace `points` : sur la grille des pixels, dans l'image, et qui
    /// en couvre au moins un — sinon, aucune.
    fn zone_de_masque(&self, forme: FormeDeZone, points: &[Point]) -> Option<ZoneMasque> {
        let (largeur, hauteur) = self.dimensions();
        let zone = match forme {
            FormeDeZone::Rectangle | FormeDeZone::Ellipse => {
                let [de, vers] = points else {
                    return None;
                };
                let borne = |v: f32, max: u32| v.clamp(0.0, max as f32);
                let x0 = borne(de.x.min(vers.x).floor(), largeur) as u32;
                let x1 = borne(de.x.max(vers.x).ceil(), largeur) as u32;
                let y0 = borne(de.y.min(vers.y).floor(), hauteur) as u32;
                let y1 = borne(de.y.max(vers.y).ceil(), hauteur) as u32;
                if x1 < x0 + 2 || y1 < y0 + 2 {
                    return None;
                }
                let r = RectPx {
                    x: x0,
                    y: y0,
                    largeur: x1 - x0,
                    hauteur: y1 - y0,
                };
                if forme == FormeDeZone::Rectangle {
                    ZoneMasque::Rectangle(r)
                } else {
                    ZoneMasque::Ellipse(r)
                }
            }
            FormeDeZone::Lasso | FormeDeZone::Libre => {
                let sommets = sommets_sur_la_grille(points, largeur, hauteur);
                if sommets.len() < 3 {
                    return None;
                }
                ZoneMasque::Contour(sommets)
            }
        };
        zone.couvre_un_pixel(largeur, hauteur).then_some(zone)
    }

    /// La zone d'un tampon apposé de `de` à `vers`. Un clic le centre sur `de`, à sa taille ;
    /// un glissé le tire depuis `de`, comme un rectangle, mais sans le déformer : le plus
    /// grand des deux côtés tirés l'emporte.
    fn zone_du_tampon(
        &self,
        dessin: &Dessin,
        de: Point,
        vers: Point,
        reglages: &Reglages,
    ) -> Option<Rect> {
        let (dx, dy) = (vers.x - de.x, vers.y - de.y);
        if dx.hypot(dy) < GLISSE_MIN_DU_TAMPON {
            let (l, h) = reglages.taille_du_tampon(dessin, self.document.zone_gardee())?;
            return Some(Rect {
                x: dixieme(de.x - l / 2.0),
                y: dixieme(de.y - h / 2.0),
                largeur: l,
                hauteur: h,
            });
        }
        let (l, h) = dessin.dimensions().ok()?;
        let r = l / h;
        let largeur = dx.abs().max(dy.abs() * r).max(2.0);
        let hauteur = (largeur / r).max(1.0);
        Some(Rect {
            x: dixieme(if dx < 0.0 { de.x - largeur } else { de.x }),
            y: dixieme(if dy < 0.0 { de.y - hauteur } else { de.y }),
            largeur: dixieme(largeur),
            hauteur: dixieme(hauteur),
        })
    }

    fn annotation_du_geste(&self, geste: &Geste, reglages: &Reglages) -> Option<Annotation> {
        match geste {
            Geste::Trace { outil, de, vers } => {
                let (de, vers) = (*de, *vers);
                match outil {
                    Outil::Fleche | Outil::Ligne => {
                        if (vers.x - de.x).hypot(vers.y - de.y) < 2.0 {
                            return None;
                        }
                        let trace = reglages.trait_();
                        Some(if *outil == Outil::Fleche {
                            Annotation::Fleche {
                                de,
                                vers,
                                trace,
                                milieu: reglages.courbe.then(|| milieu_par_defaut(de, vers)),
                                double: reglages.double,
                                profil: reglages.profil,
                                ombre: reglages.ombre,
                            }
                        } else {
                            Annotation::Ligne {
                                de,
                                vers,
                                trace,
                                ombre: reglages.ombre,
                            }
                        })
                    }
                    Outil::Rectangle | Outil::Ellipse => {
                        let zone = Rect {
                            x: de.x.min(vers.x),
                            y: de.y.min(vers.y),
                            largeur: (vers.x - de.x).abs(),
                            hauteur: (vers.y - de.y).abs(),
                        };
                        if zone.largeur < 2.0 || zone.hauteur < 2.0 {
                            return None;
                        }
                        let trace = Some(reglages.trait_());
                        Some(if *outil == Outil::Rectangle {
                            Annotation::Rectangle {
                                zone,
                                trace,
                                fond: None,
                                rotation: 0.0,
                                ombre: reglages.ombre,
                            }
                        } else {
                            Annotation::Ellipse {
                                zone,
                                trace,
                                fond: None,
                                rotation: 0.0,
                                ombre: reglages.ombre,
                            }
                        })
                    }
                    Outil::Projecteur => {
                        let zone = Rect {
                            x: de.x.min(vers.x),
                            y: de.y.min(vers.y),
                            largeur: (vers.x - de.x).abs(),
                            hauteur: (vers.y - de.y).abs(),
                        };
                        if zone.largeur < 2.0 || zone.hauteur < 2.0 {
                            return None;
                        }
                        Some(Annotation::Projecteur {
                            zone,
                            forme: reglages.forme_du_projecteur,
                            voile: self.voile_en_place().unwrap_or_else(|| reglages.voile()),
                        })
                    }
                    Outil::Loupe => {
                        let gardee = self.document.zone_gardee();
                        let zone = zone_de_loupe(de, vers, gardee)?;
                        let grossissement = reglages.grossissement();
                        let lien = reglages.lien_de_loupe;
                        // Reliée à son détail, la lentille naît à côté de lui : posée dessus,
                        // elle cacherait ce qui la relie.
                        let centre = match lien {
                            Some(_) => centre_a_l_ecart(zone, grossissement, gardee),
                            None => None,
                        }
                        .unwrap_or_else(|| centre_de_naissance(zone, grossissement, gardee));
                        Some(Annotation::Loupe {
                            zone,
                            centre,
                            grossissement,
                            forme: reglages.forme_de_la_loupe,
                            trace: reglages.trait_de_loupe(),
                            lien,
                        })
                    }
                    Outil::Tampon => {
                        let dessin = reglages.tampon.as_ref()?;
                        let zone = self.zone_du_tampon(dessin, de, vers, reglages)?;
                        Some(Annotation::Tampon {
                            zone,
                            dessin: dessin.clone(),
                            opacite: reglages.opacite_du_tampon,
                            rotation: 0.0,
                            ombre: reglages.ombre,
                        })
                    }
                    _ => None,
                }
            }
            Geste::MainLevee { outil, points } => {
                if points.len() < 2 {
                    return None;
                }
                let points = points.clone();
                Some(if *outil == Outil::Surligneur {
                    Annotation::Surligneur {
                        points,
                        trace: reglages.trait_de_surligneur(),
                    }
                } else {
                    Annotation::Crayon {
                        points,
                        trace: reglages.trait_(),
                        ombre: reglages.ombre,
                    }
                })
            }
            Geste::Pose { centre } => Some(self.etape_en(*centre, reglages)),
            Geste::Etirement { .. }
            | Geste::Rotation { .. }
            | Geste::Repere { .. }
            | Geste::Rognage { .. } => None,
            Geste::Zone {
                outil: Outil::Masque,
                forme,
                points,
                ..
            } => Some(Annotation::Masque {
                zone: self.zone_de_masque(*forme, points)?,
                motif: reglages.motif_de_masque(self.graine),
            }),
            Geste::Zone { .. } | Geste::Deplacement { .. } | Geste::Courbure { .. } => None,
        }
    }

    // --- La sélection ------------------------------------------------------------------

    /// L'annotation la plus haute que touche `point`, à `tolerance` pixels près.
    pub fn toucher(&self, point: Point, tolerance: f32) -> Option<usize> {
        self.document
            .annotations
            .iter()
            .enumerate()
            .rev()
            .find(|(i, a)| self.disponible(*i) && touche(a, point, tolerance))
            .map(|(i, _)| i)
    }

    /// La poignée de l'annotation choisie seule, avec son indice : le milieu d'une flèche
    /// courbe. Plusieurs annotations choisies n'en montrent aucune.
    pub fn poignee_choisie(&self) -> Option<(usize, Point)> {
        let [indice] = self.selection[..] else {
            return None;
        };
        poignee(self.document.annotations.get(indice)?).map(|p| (indice, p))
    }

    pub fn selectionner(&mut self, indice: Option<usize>) {
        self.selection = indice.filter(|i| self.disponible(*i)).into_iter().collect();
        self.etendre_selection();
    }

    /// Choisit les annotations que la zone tracée entoure : toutes celles dont chaque repère
    /// — les bouts d'un trait, les coins d'un cadre, les points d'un tracé — est dedans.
    fn choisir_dans(&mut self, forme: FormeDeZone, points: &[Point]) {
        let dedans: Box<dyn Fn(Point) -> bool> = match forme {
            FormeDeZone::Rectangle | FormeDeZone::Ellipse => {
                let [de, vers] = points else {
                    return;
                };
                let zone = Rect {
                    x: de.x.min(vers.x),
                    y: de.y.min(vers.y),
                    largeur: (vers.x - de.x).abs(),
                    hauteur: (vers.y - de.y).abs(),
                };
                if zone.largeur < 1.0 || zone.hauteur < 1.0 {
                    return;
                }
                if forme == FormeDeZone::Rectangle {
                    Box::new(move |q| dans(q, zone, 0.0))
                } else {
                    Box::new(move |q| ecart_a_l_ellipse(q, zone) <= 0.0)
                }
            }
            FormeDeZone::Lasso | FormeDeZone::Libre => {
                let points = points.to_vec();
                Box::new(move |q| dans_le_polygone(q, &points))
            }
        };
        self.selection = self
            .document
            .annotations
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let reperes = reperes(a);
                !reperes.is_empty() && reperes.into_iter().all(&dedans)
            })
            .map(|(i, _)| i)
            .collect();
        self.etendre_selection();
    }

    pub fn supprimer_selection(&mut self) -> bool {
        let indices = std::mem::take(&mut self.selection);
        if indices.is_empty() {
            return false;
        }
        let avant = self.etat();
        objets::retirer(&mut self.document, &indices);
        self.consigner(avant)
    }

    /// Donne la couleur des réglages aux annotations choisies. Rend vrai si l'une a changé.
    pub fn colorer_selection(&mut self, couleur: Couleur) -> bool {
        self.retoucher_selection(|a| colorer(a, couleur))
    }

    /// Pose ou retire l'ombre des annotations choisies qui peuvent en porter une, et du texte
    /// en saisie (issue #64).
    pub fn ombrer_selection(&mut self, oui: bool) -> bool {
        if let Some(t) = &mut self.texte {
            t.ombre = oui;
        }
        self.retoucher_selection(|a| {
            a.ombrer(oui);
        })
    }

    /// L'ombre des annotations choisies qui peuvent en porter une : vraie si toutes l'ont ;
    /// `None` si aucune ne le peut.
    pub fn ombre_des_choisies(&self) -> Option<bool> {
        let mut ombres = self
            .selection
            .iter()
            .filter_map(|&i| self.document.annotations.get(i))
            .filter(|a| porte_une_ombre(outil_de(a)))
            .map(Annotation::ombre)
            .peekable();
        ombres.peek()?;
        Some(ombres.all(|o| o))
    }

    /// Donne à chaque annotation choisie le style de son outil dans `styles` — sa couleur, sa
    /// taille, ses variantes, son ombre —, en une seule modification de l'historique : ce que
    /// fait le choix d'un thème (ADR 0046). Les masques n'y sont pas : passer un aplat en
    /// pixelisation l'affaiblirait sans le dire (ADR 0022).
    pub fn styler_la_selection(&mut self, styles: &Styles, base: &Reglages) -> bool {
        self.retoucher(|annotations, selection| {
            let mut voile = None;
            for &i in selection {
                let a = &mut annotations[i];
                if a.est_un_masque() {
                    continue;
                }
                let reglages = styles.reglages_de(outil_de(a), base);
                if matches!(a, Annotation::Projecteur { .. }) {
                    voile = Some(reglages.voile());
                }
                donner_le_style(a, &reglages);
            }
            // Tous les projecteurs n'ont qu'un voile.
            if let Some(voile) = voile {
                for a in annotations.iter_mut() {
                    if let Annotation::Projecteur { voile: v, .. } = a {
                        *v = voile;
                    }
                }
            }
        })
    }

    /// Donne la taille des réglages aux annotations choisies, à chacune selon sa sorte. La
    /// taille d'un projecteur est la densité du voile : elle change pour tous, puisqu'ils
    /// n'en ont qu'un.
    pub fn dimensionner_selection(&mut self, reglages: &Reglages) -> bool {
        let voile = reglages.voile();
        self.retoucher(|annotations, selection| {
            let projecteur_choisi = selection
                .iter()
                .any(|&i| matches!(annotations[i], Annotation::Projecteur { .. }));
            for &i in selection {
                dimensionner(&mut annotations[i], reglages);
            }
            if projecteur_choisi {
                for a in annotations.iter_mut() {
                    if let Annotation::Projecteur { voile: v, .. } = a {
                        *v = voile;
                    }
                }
            }
        })
    }

    /// Donne la forme des réglages aux projecteurs et aux loupes choisis.
    pub fn changer_silhouette_selection(&mut self, reglages: &Reglages) -> bool {
        self.retoucher_selection(|a| match a {
            Annotation::Projecteur { forme, .. } => *forme = reglages.forme_du_projecteur,
            Annotation::Loupe { forme, .. } => *forme = reglages.forme_de_la_loupe,
            _ => {}
        })
    }

    /// Courbe les flèches choisies, ou les redresse. Une flèche déjà courbe garde sa courbure.
    pub fn courber_selection(&mut self, courbe: bool) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Fleche {
                de, vers, milieu, ..
            } = a
            {
                *milieu = courbure(courbe, *milieu, *de, *vers);
            }
        })
    }

    /// Donne aux flèches choisies un style du menu (issue #75) : son profil, sa courbure —
    /// une flèche déjà courbe garde la sienne — et sa double pointe, en une seule
    /// modification, qu'une seule annulation défait.
    pub fn styler_les_fleches(
        &mut self,
        profil: ProfilDeFleche,
        courbe: bool,
        double: bool,
    ) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Fleche {
                de,
                vers,
                milieu,
                double: d,
                profil: p,
                ..
            } = a
            {
                *p = profil;
                *milieu = courbure(courbe, *milieu, *de, *vers);
                *d = double;
            }
        })
    }

    /// Donne ou retire leur seconde pointe aux flèches choisies.
    pub fn doubler_selection(&mut self, double: bool) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Fleche { double: d, .. } = a {
                *d = double;
            }
        })
    }

    /// Donne un style aux textes choisis, et au texte en saisie : chacun garde sa couleur.
    pub fn styler_les_textes(&mut self, style: StyleTexte) -> bool {
        if let Some(texte) = &mut self.texte {
            texte.style = style;
        }
        self.retoucher_selection(|a| {
            if let Some(choisie) = couleur_choisie(a) {
                styler_texte(a, choisie, style);
            }
        })
    }

    /// Le style des textes choisis, s'ils en ont tous le même ; à défaut, celui du texte en
    /// saisie.
    pub fn style_des_textes(&self) -> Option<StyleTexte> {
        if let Some(texte) = &self.texte {
            return Some(texte.style);
        }
        let mut styles = self
            .selection
            .iter()
            .filter_map(|&i| StyleTexte::de(self.document.annotations.get(i)?));
        let premier = styles.next()?;
        styles.all(|s| s == premier).then_some(premier)
    }

    /// Donne la forme des réglages aux étapes choisies.
    pub fn changer_forme_selection(&mut self, reglages: &Reglages) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Etape { forme, .. } = a {
                *forme = reglages.forme;
            }
        })
    }

    /// Donne le motif des réglages aux masques choisis.
    pub fn changer_motif_selection(&mut self, reglages: &Reglages) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Masque { motif, .. } = a {
                let graine = match motif {
                    GenreMasque::Mosaique { graine, .. } => *graine,
                    GenreMasque::Aplat { .. } | GenreMasque::Pixelisation { .. } => 1,
                };
                *motif = reglages.motif_de_masque(graine);
            }
        })
    }

    /// Retouche chacune des annotations choisies, en une seule modification de l'historique.
    fn retoucher_selection(&mut self, retouche: impl Fn(&mut Annotation)) -> bool {
        self.retoucher(|annotations, selection| {
            for &i in selection {
                retouche(&mut annotations[i]);
            }
        })
    }

    /// Retouche le document, la sélection en main, en une seule modification de
    /// l'historique.
    fn retoucher(&mut self, retouche: impl FnOnce(&mut [Annotation], &[usize])) -> bool {
        let mut retouchees = self.document.annotations.clone();
        retouche(&mut retouchees, &self.selection);
        if self
            .document
            .objets
            .iter()
            .any(|(&i, o)| o.verrouille && retouchees.get(i) != self.document.annotations.get(i))
        {
            return false;
        }
        if retouchees == self.document.annotations {
            return false;
        }
        self.modifier(|annotations| *annotations = retouchees);
        true
    }

    // --- La mise en page (issues #47, #48, #49) -------------------------------------------

    /// Les poignées de ce qui est choisi : celles de l'annotation seule — ses coins, ses
    /// côtés, sa rotation, ou les bouts d'un trait —, ou celles du gabarit d'un groupe.
    /// `ecart` : la distance de la poignée de rotation au haut du gabarit.
    pub fn poignees_choisies(&self, ecart: f32) -> Vec<Poignee> {
        poignees_de(&self.document, &self.selection, ecart)
    }

    /// Le gabarit de ce qui est choisi : le corps tourné d'une annotation seule, ou l'union
    /// des boîtes d'un groupe.
    pub fn gabarit_choisi(&self) -> Option<Gabarit> {
        gabarit_de(&self.document, &self.selection)
    }

    /// La poignée sous `point`, la plus proche, à la prise d'une poignée près.
    pub fn poignee_sous(&self, point: Point, tolerance: f32) -> Option<Poignee> {
        self.poignees_choisies(tolerance * ECART_DE_LA_ROTATION)
            .into_iter()
            .map(|p| ((p.point.x - point.x).hypot(p.point.y - point.y), p))
            .filter(|(d, _)| *d <= tolerance * PRISE_DE_LA_POIGNEE)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, p)| p)
    }

    /// Le geste que commence la poignée saisie en `point`.
    fn saisir(&self, poignee: Poignee, point: Point) -> Option<Geste> {
        let avant: Vec<Annotation> = self
            .selection
            .iter()
            .filter_map(|&i| self.document.annotations.get(i).cloned())
            .collect();
        let decalage = (poignee.point.x - point.x, poignee.point.y - point.y);
        match poignee.prise {
            Prise::Tourner => {
                let [indice] = self.selection[..] else {
                    return None;
                };
                let g = mise_en_page::gabarit(avant.first()?)?;
                Some(Geste::Rotation {
                    indice,
                    centre: g.rect.centre(),
                    depart: point,
                    actuel: point,
                    avant: g.angle,
                })
            }
            prise => Some(Geste::Etirement {
                indices: self.selection.clone(),
                prise,
                // Un trait n'a pas de gabarit : il se prend par ses bouts.
                gabarit: self.gabarit_choisi().unwrap_or(Gabarit {
                    rect: Rect {
                        x: 0.0,
                        y: 0.0,
                        largeur: 1.0,
                        hauteur: 1.0,
                    },
                    angle: 0.0,
                }),
                actuel: poignee.point,
                decalage,
                avant,
            }),
        }
    }

    /// Ce que fait l'étirement ou la rotation en cours : chaque annotation touchée, neuve,
    /// avec son indice.
    fn transformees(&self, geste: &Geste) -> Vec<(usize, Annotation)> {
        match geste {
            Geste::Etirement {
                indices,
                prise,
                gabarit,
                actuel,
                avant,
                ..
            } => {
                let dimensions = self.dimensions();
                let apres = match avant.as_slice() {
                    [seule] => vec![mise_en_page::etiree(
                        seule, gabarit, *prise, *actuel, dimensions,
                    )],
                    _ => mise_en_page::groupe_etire(avant, gabarit, *prise, *actuel, dimensions),
                };
                indices.iter().copied().zip(apres).collect()
            }
            Geste::Rotation {
                indice,
                centre,
                depart,
                actuel,
                avant,
            } => {
                let Some(mut a) = self.document.annotations.get(*indice).cloned() else {
                    return Vec::new();
                };
                let degres = mise_en_page::rotation_tiree(
                    *avant,
                    *centre,
                    *depart,
                    *actuel,
                    self.aimant.is_some(),
                );
                mise_en_page::tourner(&mut a, degres);
                vec![(*indice, a)]
            }
            _ => Vec::new(),
        }
    }

    /// Règle l'aimantation des gestes qui suivent ; `None` l'éteint (⌘ ou Ctrl tenu).
    pub fn regler_l_aimant(&mut self, aimant: Option<Aimant>) {
        self.aimant = aimant;
    }

    /// Les lignes de rappel du geste en cours.
    pub fn rappels(&self) -> &[Rappel] {
        &self.rappels
    }

    fn cibles(&self, exclues: &[usize], aimant: &Aimant) -> mise_en_page::Cibles {
        let mut exclues = exclues.to_vec();
        exclues.extend(
            self.document
                .objets
                .iter()
                .filter_map(|(&i, o)| o.cache.then_some(i)),
        );
        mise_en_page::cibles(
            &self.document.annotations,
            &exclues,
            self.document.reperes.as_ref(),
            rect_de(&self.document.zone_gardee()),
            aimant,
        )
    }

    /// Un point aimanté, et les rappels qui le disent.
    fn aimanter_le_point(&self, point: Point, exclues: &[usize]) -> (Point, Vec<Rappel>) {
        match &self.aimant {
            Some(a) => mise_en_page::aimanter_le_point(point, &self.cibles(exclues, a), a.seuil),
            None => (point, Vec::new()),
        }
    }

    /// La correction qui aimante des annotations déplacées de (`dx`, `dy`) : leur boîte
    /// commune s'aligne sur une cible.
    fn aimanter_le_deplacement(
        &self,
        indices: &[usize],
        avant: &[Annotation],
        dx: f32,
        dy: f32,
    ) -> (f32, f32, Vec<Rappel>) {
        let Some(a) = &self.aimant else {
            return (0.0, 0.0, Vec::new());
        };
        let Some(boite) = avant
            .iter()
            .filter_map(Annotation::boite)
            .reduce(mise_en_page::union)
        else {
            return (0.0, 0.0, Vec::new());
        };
        let deplacee = Rect {
            x: boite.x + dx,
            y: boite.y + dy,
            ..boite
        };
        mise_en_page::aimanter_la_boite(deplacee, &self.cibles(indices, a), a.seuil)
    }

    /// Un repère tiré s'aimante à la grille, à l'image, aux annotations — pas aux autres
    /// repères. Il se pose sur un pixel entier.
    fn aimanter_le_repere(&self, point: Point) -> Point {
        let p = match &self.aimant {
            Some(a) => {
                let sans_reperes = Aimant {
                    reperes: false,
                    ..*a
                };
                mise_en_page::aimanter_le_point(point, &self.cibles(&[], &sans_reperes), a.seuil).0
            }
            None => point,
        };
        Point::new(p.x.round(), p.y.round())
    }

    /// Choisit toutes les annotations.
    pub fn tout_choisir(&mut self) {
        self.geste = None;
        self.selection = (0..self.document.annotations.len())
            .filter(|&i| self.disponible(i))
            .collect();
    }

    /// Pousse ce qui est choisi de (`dx`, `dy`) pixels : les flèches du clavier.
    pub fn pousser(&mut self, dx: f32, dy: f32) -> bool {
        if self.selection.is_empty() || self.geste.is_some() {
            return false;
        }
        let avant: Vec<Annotation> = self
            .selection
            .iter()
            .map(|&i| self.document.annotations[i].clone())
            .collect();
        let apres = deplacees(&avant, dx, dy, self.dimensions());
        let indices = self.selection.clone();
        self.retoucher(|annotations, _| {
            for (i, a) in indices.into_iter().zip(apres) {
                annotations[i] = a;
            }
        })
    }

    /// Aligne ce qui est choisi sur `bord` de `reference`.
    pub fn aligner(&mut self, bord: Bord, reference: Reference) -> bool {
        let alignees = mise_en_page::aligner(
            &self.document,
            &self.selection,
            bord,
            reference,
            mise_en_page::Image {
                dimensions: self.dimensions(),
                gardee: rect_de(&self.document.zone_gardee()),
            },
            self.document.reperes.as_ref(),
        );
        self.remplacer(alignees)
    }

    /// Répartit ce qui est choisi le long d'`axe` : à vides égaux, ou à `ecart` pixels.
    pub fn repartir(&mut self, axe: Axe, ecart: Option<f32>, reference: Reference) -> bool {
        let reparties = mise_en_page::repartir(
            &self.document,
            &self.selection,
            axe,
            ecart,
            reference,
            mise_en_page::Image {
                dimensions: self.dimensions(),
                gardee: rect_de(&self.document.zone_gardee()),
            },
            self.document.reperes.as_ref(),
        );
        self.remplacer(reparties)
    }

    fn remplacer(&mut self, neuves: Vec<(usize, Annotation)>) -> bool {
        self.retoucher(|annotations, _| {
            for (i, a) in neuves {
                annotations[i] = a;
            }
        })
    }

    /// Les repères du document.
    pub fn reperes(&self) -> Option<&Reperes> {
        self.document.reperes.as_ref()
    }

    /// Les repères à montrer : ceux du document, avec celui qu'on pose ou qu'on tire — tant
    /// qu'il est dans l'image.
    pub fn reperes_affiches(&self) -> Option<Reperes> {
        let mut r = self.document.reperes.clone().unwrap_or_default();
        if let Some(Geste::Repere {
            horizontal,
            indice,
            valeur,
        }) = &self.geste
        {
            let dedans = self.repere_dedans(*horizontal, *valeur);
            let liste = if *horizontal {
                &mut r.horizontaux
            } else {
                &mut r.verticaux
            };
            match (indice, dedans) {
                (Some(i), true) => {
                    if let Some(v) = liste.get_mut(*i) {
                        *v = *valeur;
                    }
                }
                (Some(i), false) => {
                    if *i < liste.len() {
                        liste.remove(*i);
                    }
                }
                (None, true) => liste.push(*valeur),
                (None, false) => {}
            }
        }
        (!r.est_vide()).then_some(r)
    }

    /// Un repère posé là serait-il dans ce qu'on garde de l'image ? Hors d'elle, il retourne à
    /// sa règle.
    fn repere_dedans(&self, horizontal: bool, valeur: f32) -> bool {
        let g = rect_de(&self.document.zone_gardee());
        let (bord, cote) = if horizontal {
            (g.y, g.hauteur)
        } else {
            (g.x, g.largeur)
        };
        (bord..=bord + cote).contains(&valeur)
    }

    /// Commence un repère qu'on tire d'une règle : horizontal depuis celle du haut.
    pub fn commencer_un_repere(&mut self, horizontal: bool, valeur: f32) {
        self.rappels.clear();
        self.geste = Some(Geste::Repere {
            horizontal,
            indice: None,
            valeur: valeur.round(),
        });
    }

    /// Le repère que touche `point`, le plus proche : horizontal ou non, et son indice.
    pub fn repere_sous(&self, point: Point, tolerance: f32) -> Option<(bool, usize)> {
        let r = self.document.reperes.as_ref()?;
        let verticaux = r
            .verticaux
            .iter()
            .enumerate()
            .map(|(i, x)| ((point.x - x).abs(), false, i));
        let horizontaux = r
            .horizontaux
            .iter()
            .enumerate()
            .map(|(i, y)| ((point.y - y).abs(), true, i));
        verticaux
            .chain(horizontaux)
            .filter(|(d, _, _)| *d <= tolerance)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h, i)| (h, i))
    }

    /// Pose le repère tiré : dans l'image, il entre ou se déplace ; hors d'elle — rendu à sa
    /// règle —, il s'en va.
    fn poser_le_repere(&mut self, horizontal: bool, indice: Option<usize>, valeur: f32) -> bool {
        let dedans = self.repere_dedans(horizontal, valeur);
        let avant = self.etat();
        let mut r = self.document.reperes.clone().unwrap_or_default();
        let liste = if horizontal {
            &mut r.horizontaux
        } else {
            &mut r.verticaux
        };
        match (indice, dedans) {
            (Some(i), true) if i < liste.len() => liste[i] = valeur,
            (Some(i), false) if i < liste.len() => {
                liste.remove(i);
            }
            (None, true) if liste.len() < ccraft_coeur::REPERES_MAX => liste.push(valeur),
            _ => return false,
        }
        self.document.reperes = (!r.est_vide()).then_some(r);
        self.consigner(avant)
    }

    /// L'habit du texte en saisie, à défaut celui du premier texte choisi.
    pub fn habit_des_textes(&self) -> Option<Habit> {
        if let Some(t) = &self.texte {
            return Some(Habit {
                forme: t.forme.unwrap_or(FormeDeBulle::Arrondie),
                queue: t.queue.unwrap_or(Queue::Pointe),
                bord: t.bord,
                ombre: t.ombre,
                alignement: t.alignement,
            });
        }
        self.selection
            .iter()
            .find_map(|&i| Habit::du(self.document.annotations.get(i)?))
    }

    /// Ajoute l'annotation `indice` à la sélection, ou l'en retire (Maj et clic).
    pub fn basculer_dans_la_selection(&mut self, indice: usize) {
        if !self.disponible(indice) {
            return;
        }
        let membres = self.membres(indice);
        if self.selection.contains(&indice) {
            self.selection.retain(|i| membres.binary_search(i).is_err());
        } else {
            self.selection.extend(membres);
            self.selection.sort_unstable();
        }
    }

    /// Habille de la bulle des réglages les textes choisis qui ont un fond, et le texte en
    /// saisie : forme, queue, bord, ombre.
    pub fn habiller_les_bulles(&mut self, reglages: &Reglages) -> bool {
        if let Some(t) = &mut self.texte
            && matches!(t.style, StyleTexte::Encadre | StyleTexte::Bulle)
        {
            t.forme = (reglages.forme_de_bulle != FormeDeBulle::Arrondie)
                .then_some(reglages.forme_de_bulle);
            t.queue = (t.style == StyleTexte::Bulle && reglages.queue != Queue::Pointe)
                .then_some(reglages.queue);
            t.bord = reglages.bord;
            t.ombre = reglages.ombre;
        }
        self.retoucher_selection(|a| habiller(a, reglages))
    }

    /// Aligne les lignes des textes choisis, et du texte en saisie.
    pub fn aligner_les_textes(&mut self, alignement: Alignement) -> bool {
        if let Some(t) = &mut self.texte {
            t.alignement = alignement;
        }
        self.retoucher_selection(|a| {
            if let Annotation::Texte { alignement: al, .. } = a {
                *al = alignement;
            }
        })
    }

    /// Relie les loupes choisies à leur détail, ou les en détache.
    pub fn lier_les_loupes(&mut self, lien: Option<Lien>) -> bool {
        self.retoucher_selection(|a| {
            if let Annotation::Loupe { lien: l, .. } = a {
                *l = lien;
            }
        })
    }

    // --- Le texte ----------------------------------------------------------------------

    /// Commence un texte en `position`, ou reprend celui que touche ce point.
    pub fn commencer_texte(&mut self, position: Point, reglages: &Reglages, tolerance: f32) {
        let position = au_dixieme(position);
        if let Some(i) = self.toucher(position, tolerance)
            && matches!(self.document.annotations[i], Annotation::Texte { .. })
        {
            self.modifier_texte(i);
            return;
        }
        self.selection.clear();
        let taille = reglages.taille_de_texte();
        // Une bulle pointe là où l'on a cliqué, et s'écrit en haut à droite de ce point.
        let (position, pointe) = if reglages.style_de_texte == StyleTexte::Bulle {
            (
                position_de_bulle(position, taille, self.document.zone_gardee()),
                Some(position),
            )
        } else {
            (position, None)
        };
        self.texte = Some(TexteEnCours::nouveau(
            position,
            taille,
            reglages.style_de_texte,
            pointe,
            reglages,
        ));
    }

    /// Commence une bulle qui pointe `cible` (issue #46) : écrite en `ou` si l'on a glissé
    /// jusque-là, sinon près d'elle. Une bulle existante sous la cible se reprend.
    pub fn commencer_bulle(&mut self, cible: Point, ou: Option<Point>, reglages: &Reglages) {
        let cible = au_dixieme(cible);
        if ou.is_none()
            && let Some(i) = self.toucher(cible, 1.0)
            && matches!(self.document.annotations[i], Annotation::Texte { .. })
        {
            self.modifier_texte(i);
            return;
        }
        self.selection.clear();
        let taille = reglages.taille_de_texte();
        let position = match ou {
            Some(p) => au_dixieme(p),
            None => position_de_bulle(cible, taille, self.document.zone_gardee()),
        };
        self.texte = Some(TexteEnCours::nouveau(
            position,
            taille,
            StyleTexte::Bulle,
            Some(cible),
            reglages,
        ));
    }

    /// Reprend le texte d'indice `indice` pour le modifier.
    pub fn modifier_texte(&mut self, indice: usize) {
        if !self.disponible(indice) {
            return;
        }
        if let Some(
            annotation @ Annotation::Texte {
                position,
                texte,
                taille,
                couleur,
                pointe,
                alignement,
                forme,
                queue,
                bord,
                ombre,
                rotation,
                ..
            },
        ) = self.document.annotations.get(indice)
        {
            self.selection.clear();
            self.texte = Some(TexteEnCours {
                position: *position,
                contenu: texte.clone(),
                taille: *taille,
                couleur: couleur_choisie(annotation).unwrap_or(*couleur),
                style: StyleTexte::de(annotation).unwrap_or(StyleTexte::Contour),
                pointe: *pointe,
                remplace: Some(indice),
                alignement: *alignement,
                forme: *forme,
                queue: *queue,
                bord: bord.is_some(),
                ombre: *ombre,
                rotation: *rotation,
            });
        }
    }

    /// Fait entrer le texte en cours dans le document. Un texte vide n'y entre pas — et,
    /// s'il remplaçait un texte, le retire. Refuse, en le gardant en saisie, un texte que
    /// le cœur ne rendrait pas, avec sa raison.
    pub fn valider_texte(&mut self) -> Result<bool, String> {
        let Some(texte) = self.texte.as_ref() else {
            return Ok(false);
        };
        let remplace = texte.remplace;
        match texte.annotation() {
            None => {
                self.texte = None;
                if let Some(i) = remplace {
                    let avant = self.etat();
                    objets::retirer(&mut self.document, &[i]);
                    self.consigner(avant);
                    return Ok(true);
                }
                Ok(false)
            }
            Some(annotation) => {
                let mut essai = self.document.clone();
                match remplace {
                    Some(i) => essai.annotations[i] = annotation.clone(),
                    None => essai.annotations.push(annotation.clone()),
                }
                essai
                    .valider()
                    .map_err(|erreur| raison(&erreur.to_string()))?;
                self.texte = None;
                if essai.annotations == self.document.annotations {
                    return Ok(false);
                }
                self.modifier(|annotations| *annotations = essai.annotations);
                Ok(true)
            }
        }
    }

    pub fn abandonner_texte(&mut self) {
        self.texte = None;
    }

    // --- L'historique ------------------------------------------------------------------

    fn modifier(&mut self, changement: impl FnOnce(&mut Vec<Annotation>)) {
        let avant = self.etat();
        changement(&mut self.document.annotations);
        self.consigner(avant);
    }

    /// Dépose `avant` dans l'historique, si le document en diffère. Rend vrai dans ce cas.
    fn consigner(&mut self, avant: Etat) -> bool {
        if self.document.objets == avant.objets
            && self.document.annotations == avant.annotations
            && self.document.cadre == avant.cadre
            && self.document.origine == avant.origine
            && self.document.reperes == avant.reperes
            && self.document.rognage == avant.rognage
            && self.document.cotes == avant.cotes
            && self.document.illustration == avant.illustration
        {
            return false;
        }
        self.historique.passe.push(avant);
        if self.historique.passe.len() > HISTORIQUE_MAX {
            self.historique.passe.remove(0);
        }
        self.historique.futur.clear();
        true
    }

    pub fn peut_annuler(&self) -> bool {
        !self.historique.passe.is_empty()
    }

    pub fn peut_retablir(&self) -> bool {
        !self.historique.futur.is_empty()
    }

    pub fn annuler(&mut self) -> bool {
        let Some(avant) = self.historique.passe.pop() else {
            return false;
        };
        let maintenant = self.retrouver(avant);
        self.historique.futur.push(maintenant);
        self.oublier_le_geste();
        true
    }

    pub fn retablir(&mut self) -> bool {
        let Some(apres) = self.historique.futur.pop() else {
            return false;
        };
        let maintenant = self.retrouver(apres);
        self.historique.passe.push(maintenant);
        self.oublier_le_geste();
        true
    }

    fn etat(&self) -> Etat {
        Etat {
            objets: self.document.objets.clone(),
            annotations: self.document.annotations.clone(),
            cadre: self.document.cadre.clone(),
            suivant_choisi: self.suivant_choisi,
            origine: self.document.origine.clone(),
            reperes: self.document.reperes.clone(),
            rognage: self.document.rognage,
            illustration: self.document.illustration.clone(),
            cotes: self.document.cotes.clone(),
        }
    }

    /// Remet l'état `etat`, et rend celui qu'il remplace.
    fn retrouver(&mut self, etat: Etat) -> Etat {
        Etat {
            objets: std::mem::replace(&mut self.document.objets, etat.objets),
            annotations: std::mem::replace(&mut self.document.annotations, etat.annotations),
            cadre: std::mem::replace(&mut self.document.cadre, etat.cadre),
            suivant_choisi: std::mem::replace(&mut self.suivant_choisi, etat.suivant_choisi),
            origine: std::mem::replace(&mut self.document.origine, etat.origine),
            reperes: std::mem::replace(&mut self.document.reperes, etat.reperes),
            rognage: std::mem::replace(&mut self.document.rognage, etat.rognage),
            illustration: std::mem::replace(&mut self.document.illustration, etat.illustration),
            cotes: std::mem::replace(&mut self.document.cotes, etat.cotes),
        }
    }

    fn oublier_le_geste(&mut self) {
        self.selection.clear();
        self.geste = None;
        self.texte = None;
        self.rappels.clear();
    }
}

/// Le message d'une erreur du cœur, sans le numéro d'annotation qui n'a pas de sens pour
/// qui la saisit encore.
fn raison(message: &str) -> String {
    match message.split_once(") : ") {
        Some((avant, apres)) if avant.contains("annotation n°") => apres.to_owned(),
        _ => message.to_owned(),
    }
}

/// Les outils dont le tracé s'aimante : ceux qui posent une zone. Le bout d'une flèche ou
/// d'une ligne, la cible d'une bulle, désignent ce qui est sous eux — les en écarter les
/// ferait mentir.
fn aimante_son_trace(outil: Outil) -> bool {
    matches!(
        outil,
        Outil::Rectangle | Outil::Ellipse | Outil::Projecteur | Outil::Loupe
    )
}

/// Le geste qui commence une zone en `point`.
fn zone_commencee(outil: Outil, forme: FormeDeZone, point: Point) -> Geste {
    let (points, survol) = match forme {
        FormeDeZone::Rectangle | FormeDeZone::Ellipse => (vec![point, point], None),
        FormeDeZone::Libre => (vec![point], None),
        FormeDeZone::Lasso => (vec![point], Some(point)),
    };
    Geste::Zone {
        outil,
        forme,
        points,
        survol,
    }
}

/// Les sommets d'un contour de masque tracé par `points` : arrondis au coin de pixel le plus
/// proche, dans l'image, sans répétition ni sommet au milieu d'un côté droit — ils ne
/// changent rien aux pixels couverts, et grossiraient le document.
fn sommets_sur_la_grille(points: &[Point], largeur: u32, hauteur: u32) -> Vec<PointPx> {
    let sur_la_grille = |v: f32, max: u32| v.round().clamp(0.0, max as f32) as u32;
    let mut sommets: Vec<PointPx> = Vec::with_capacity(points.len());
    for p in points {
        let q = PointPx::new(sur_la_grille(p.x, largeur), sur_la_grille(p.y, hauteur));
        if sommets.last() != Some(&q) {
            sommets.push(q);
        }
    }
    while sommets.len() > 1 && sommets.first() == sommets.last() {
        sommets.pop();
    }
    // Un sommet entre deux autres, sur le segment qui les joint et dans le même sens : un
    // aller-retour, lui, se garde — il couvre les centres de pixel qu'il touche.
    let mut i = 0;
    while sommets.len() > 3 && i < sommets.len() {
        let n = sommets.len();
        let (a, b, c) = (sommets[(i + n - 1) % n], sommets[i], sommets[(i + 1) % n]);
        let (abx, aby) = (
            i64::from(b.x) - i64::from(a.x),
            i64::from(b.y) - i64::from(a.y),
        );
        let (bcx, bcy) = (
            i64::from(c.x) - i64::from(b.x),
            i64::from(c.y) - i64::from(b.y),
        );
        if abx * bcy - aby * bcx == 0 && abx * bcx + aby * bcy > 0 {
            sommets.remove(i);
        } else {
            i += 1;
        }
    }
    sommets
}

/// Les points qui doivent être dans une zone pour qu'elle choisisse l'annotation : de quoi
/// dire qu'elle l'entoure, sans compter l'épaisseur du trait.
fn reperes(annotation: &Annotation) -> Vec<Point> {
    let coins = |r: Rect| {
        vec![
            Point::new(r.x, r.y),
            Point::new(r.x + r.largeur, r.y),
            Point::new(r.x + r.largeur, r.y + r.hauteur),
            Point::new(r.x, r.y + r.hauteur),
        ]
    };
    // Les quatre points où l'ellipse touche son rectangle.
    let extremites = |r: Rect| {
        let (cx, cy) = (r.x + r.largeur / 2.0, r.y + r.hauteur / 2.0);
        vec![
            Point::new(cx, r.y),
            Point::new(r.x + r.largeur, cy),
            Point::new(cx, r.y + r.hauteur),
            Point::new(r.x, cy),
        ]
    };
    match annotation {
        Annotation::Ligne { de, vers, .. } => vec![*de, *vers],
        Annotation::Fleche {
            de, vers, milieu, ..
        } => trace_de_fleche(*de, *vers, *milieu),
        Annotation::Rectangle { zone, rotation, .. }
        | Annotation::Tampon { zone, rotation, .. } => zone.coins_tournes(*rotation).to_vec(),
        Annotation::Ellipse { zone, rotation, .. } => {
            let c = zone.centre();
            extremites(*zone)
                .into_iter()
                .map(|p| p.tourne(c, *rotation))
                .collect()
        }
        Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => points.clone(),
        Annotation::Masque { zone, .. } => match zone {
            ZoneMasque::Rectangle(r) => coins(rect_de(r)),
            ZoneMasque::Ellipse(r) => extremites(rect_de(r)),
            ZoneMasque::Contour(sommets) => sommets
                .iter()
                .map(|s| Point::new(s.x as f32, s.y as f32))
                .collect(),
        },
        Annotation::Texte { .. } | Annotation::Etape { .. } => {
            annotation.boite().map(coins).unwrap_or_default()
        }
        Annotation::Projecteur { zone, forme, .. } => match forme {
            Silhouette::Rectangle => coins(*zone),
            Silhouette::Ellipse => extremites(*zone),
        },
        Annotation::Loupe {
            zone,
            centre,
            grossissement,
            forme,
            ..
        } => {
            let lentille = lentille(*zone, *centre, *grossissement);
            match forme {
                Silhouette::Rectangle => coins(lentille),
                Silhouette::Ellipse => extremites(lentille),
            }
        }
    }
}

/// Des annotations déplacées ensemble de (`dx`, `dy`) pixels. Quand il y a des masques
/// parmi elles, le déplacement se fait en pixels entiers, et s'arrête au bord de l'image pour
/// le premier masque qui l'atteint : le groupe ne se déforme pas.
pub fn deplacees(
    annotations: &[Annotation],
    dx: f32,
    dy: f32,
    (largeur, hauteur): (u32, u32),
) -> Vec<Annotation> {
    let masques: Vec<RectPx> = annotations
        .iter()
        .filter_map(|a| match a {
            Annotation::Masque { zone, .. } => Some(zone.englobant()),
            _ => None,
        })
        .collect();
    let (dx, dy) = if masques.is_empty() {
        (dx, dy)
    } else {
        let borne = |d: f32, debuts: &mut dyn Iterator<Item = (u32, u32)>, limite: u32| {
            let (mut min, mut max) = (f64::NEG_INFINITY, f64::INFINITY);
            // Un masque plus grand que l'image ne contraint pas les autres : il se cale
            // seul contre le bord.
            for (debut, cote) in debuts.filter(|&(_, cote)| cote <= limite) {
                min = min.max(-f64::from(debut));
                max = max.min(f64::from(limite) - f64::from(debut) - f64::from(cote));
            }
            let d = f64::from(d).round();
            (if min <= max { d.clamp(min, max) } else { d }) as f32
        };
        (
            borne(dx, &mut masques.iter().map(|r| (r.x, r.largeur)), largeur),
            borne(dy, &mut masques.iter().map(|r| (r.y, r.hauteur)), hauteur),
        )
    };
    annotations
        .iter()
        .map(|a| deplacee(a, dx, dy, (largeur, hauteur)))
        .collect()
}

/// Une annotation déplacée de (`dx`, `dy`) pixels. Un masque reste sur la grille des pixels,
/// et dans l'image : il ne doit jamais cesser de couvrir quelque chose.
pub fn deplacee(
    annotation: &Annotation,
    dx: f32,
    dy: f32,
    (largeur, hauteur): (u32, u32),
) -> Annotation {
    let decale = |p: Point| Point::new(p.x + dx, p.y + dy);
    let mut a = annotation.clone();
    match &mut a {
        Annotation::Ligne { de, vers, .. } => {
            *de = decale(*de);
            *vers = decale(*vers);
        }
        Annotation::Fleche {
            de, vers, milieu, ..
        } => {
            *de = decale(*de);
            *vers = decale(*vers);
            if let Some(m) = milieu {
                *m = decale(*m);
            }
        }
        Annotation::Rectangle { zone, .. } | Annotation::Ellipse { zone, .. } => {
            zone.x += dx;
            zone.y += dy;
        }
        Annotation::Crayon { points, .. } | Annotation::Surligneur { points, .. } => {
            for p in points {
                *p = decale(*p);
            }
        }
        Annotation::Masque { zone, .. } => {
            *zone = zone_deplacee(zone, dx, dy, (largeur, hauteur));
        }
        // Une bulle part avec sa pointe : on la mène ensuite par sa poignée.
        Annotation::Texte {
            position, pointe, ..
        } => {
            *position = decale(*position);
            if let Some(p) = pointe {
                *p = decale(*p);
            }
        }
        Annotation::Etape { centre, .. } => *centre = decale(*centre),
        Annotation::Projecteur { zone, .. } | Annotation::Tampon { zone, .. } => {
            zone.x += dx;
            zone.y += dy;
        }
        // La lentille se déplace ; ce qu'elle agrandit reste où il est, sur l'image.
        Annotation::Loupe { centre, .. } => *centre = decale(*centre),
    }
    a
}

/// Une zone de masque déplacée de (`dx`, `dy`) pixels, arrondis : elle reste sur la grille
/// des pixels, et entière dans l'image tant qu'elle y tient — un masque ne doit jamais cesser
/// de couvrir quelque chose. Un masque plus grand que l'image s'y cale sur le bord haut gauche ;
/// s'il ne couvrait plus rien ainsi, il ne bouge pas.
fn zone_deplacee(
    zone: &ZoneMasque,
    dx: f32,
    dy: f32,
    (largeur, hauteur): (u32, u32),
) -> ZoneMasque {
    let englobant = zone.englobant();
    let decalage = |coin: u32, cote: u32, d: f32, limite: u32| -> i64 {
        let voulu = (coin as f64 + f64::from(d)).round() as i64;
        voulu.clamp(0, i64::from(limite.saturating_sub(cote))) - i64::from(coin)
    };
    let ddx = decalage(englobant.x, englobant.largeur, dx, largeur);
    let ddy = decalage(englobant.y, englobant.hauteur, dy, hauteur);
    let bouge = |v: u32, d: i64| (i64::from(v) + d).clamp(0, i64::from(u32::MAX)) as u32;
    let rect = |r: &RectPx| RectPx {
        x: bouge(r.x, ddx),
        y: bouge(r.y, ddy),
        ..*r
    };
    let deplacee = match zone {
        ZoneMasque::Rectangle(r) => ZoneMasque::Rectangle(rect(r)),
        ZoneMasque::Ellipse(r) => ZoneMasque::Ellipse(rect(r)),
        ZoneMasque::Contour(sommets) => ZoneMasque::Contour(
            sommets
                .iter()
                .map(|p| PointPx::new(bouge(p.x, ddx), bouge(p.y, ddy)))
                .collect(),
        ),
    };
    if deplacee.couvre_un_pixel(largeur, hauteur) {
        deplacee
    } else {
        zone.clone()
    }
}

/// `point` touche-t-il ce que l'annotation dessine, à `tolerance` près ? Un rectangle ou
/// une ellipse sans fond ne se touche que par son contour : cliquer à l'intérieur doit
/// pouvoir atteindre ce qu'il entoure.
fn touche(annotation: &Annotation, p: Point, tolerance: f32) -> bool {
    match annotation {
        Annotation::Ligne {
            de, vers, trace, ..
        } => distance_au_segment(p, *de, *vers) <= trace.epaisseur / 2.0 + tolerance,
        Annotation::Fleche {
            de,
            vers,
            trace,
            milieu,
            ..
        } => trace_de_fleche(*de, *vers, *milieu)
            .windows(2)
            .any(|s| distance_au_segment(p, s[0], s[1]) <= trace.epaisseur * 2.0 + tolerance),
        Annotation::Crayon { points, trace, .. } | Annotation::Surligneur { points, trace } => {
            points
                .windows(2)
                .any(|s| distance_au_segment(p, s[0], s[1]) <= trace.epaisseur / 2.0 + tolerance)
        }
        Annotation::Rectangle {
            zone,
            trace,
            fond,
            rotation,
            ..
        } => {
            // Tourné, on le touche dans son repère.
            let p = p.tourne(zone.centre(), -*rotation);
            let marge = trace.map_or(0.0, |t| t.epaisseur / 2.0) + tolerance;
            let dehors = !dans(p, *zone, marge);
            if fond.is_some() {
                return !dehors;
            }
            !dehors && !dans(p, *zone, -marge)
        }
        Annotation::Ellipse {
            zone,
            trace,
            fond,
            rotation,
            ..
        } => {
            let p = p.tourne(zone.centre(), -*rotation);
            let marge = trace.map_or(0.0, |t| t.epaisseur / 2.0) + tolerance;
            let ecart = ecart_a_l_ellipse(p, *zone);
            if fond.is_some() {
                return ecart <= marge;
            }
            ecart.abs() <= marge
        }
        Annotation::Masque { zone, .. } => match zone {
            ZoneMasque::Rectangle(r) => dans(p, rect_de(r), tolerance),
            ZoneMasque::Ellipse(r) => ecart_a_l_ellipse(p, rect_de(r)) <= tolerance,
            ZoneMasque::Contour(sommets) => {
                let sommets: Vec<Point> = sommets
                    .iter()
                    .map(|s| Point::new(s.x as f32, s.y as f32))
                    .collect();
                dans_le_polygone(p, &sommets)
                    || cotes(&sommets).any(|(a, b)| distance_au_segment(p, a, b) <= tolerance)
            }
        },
        // Un tampon se prend partout dans sa zone, même là où il est transparent : on le
        // vise comme on le voit, d'un bloc.
        Annotation::Tampon { zone, rotation, .. } => {
            dans(p.tourne(zone.centre(), -*rotation), *zone, tolerance)
        }
        // Un texte tourné se touche dans son corps ; sa queue suit sa pointe.
        Annotation::Texte { rotation, .. } if *rotation != 0.0 => annotation
            .corps()
            .is_some_and(|(corps, angle)| dans(p.tourne(corps.centre(), -angle), corps, tolerance)),
        Annotation::Texte { .. } | Annotation::Etape { .. } => {
            annotation.boite().is_some_and(|b| dans(p, b, tolerance))
        }
        // Un projecteur ne se voit qu'à son bord : on le prend là, et l'on atteint, dedans,
        // ce qu'il éclaire.
        Annotation::Projecteur { zone, forme, .. } => {
            let marge = tolerance + 3.0;
            match forme {
                Silhouette::Rectangle => dans(p, *zone, marge) && !dans(p, *zone, -marge),
                Silhouette::Ellipse => ecart_a_l_ellipse(p, *zone).abs() <= marge,
            }
        }
        Annotation::Loupe {
            zone,
            centre,
            grossissement,
            forme,
            trace,
            lien,
        } => {
            let lentille = lentille(*zone, *centre, *grossissement);
            let marge = trace.epaisseur / 2.0 + tolerance;
            let sur_la_lentille = match forme {
                Silhouette::Rectangle => dans(p, lentille, marge),
                Silhouette::Ellipse => ecart_a_l_ellipse(p, lentille) <= marge,
            };
            // Reliée, elle se prend aussi par le cadre de son détail : on le voit, et l'on
            // atteint encore, dedans, ce qu'il cerne.
            let detail = rect_de(zone);
            let marge = trace.epaisseur + tolerance;
            sur_la_lentille
                || (lien.is_some() && dans(p, detail, marge) && !dans(p, detail, -tolerance))
        }
    }
}

/// Le centre d'une lentille qui naît : sur le détail qu'elle agrandit — on la tire ensuite
/// où elle ne cache rien —, mais ramenée dans l'image quand elle y tient : ce qui en
/// déborderait serait coupé.
fn centre_de_naissance(zone: RectPx, grossissement: u32, gardee: RectPx) -> Point {
    let centre = Point::new(
        zone.x as f32 + zone.largeur as f32 / 2.0,
        zone.y as f32 + zone.hauteur as f32 / 2.0,
    );
    let l = lentille(zone, centre, grossissement);
    let g = rect_de(&gardee);
    let rentrer = |debut: f32, cote: f32, bord: f32, limite: f32| {
        if cote > limite {
            0.0
        } else if debut < bord {
            bord - debut
        } else {
            (bord + limite - debut - cote).min(0.0)
        }
    };
    Point::new(
        centre.x + rentrer(l.x, l.largeur, g.x, g.largeur),
        centre.y + rentrer(l.y, l.hauteur, g.y, g.hauteur),
    )
}

/// Le centre d'une lentille qui naît reliée à son détail : à côté de lui — à droite, à
/// gauche, dessous, dessus, le premier côté où elle tient dans l'image —, séparée de lui
/// d'un quart de son petit côté. `None` si elle ne tient d'aucun côté.
fn centre_a_l_ecart(zone: RectPx, grossissement: u32, gardee: RectPx) -> Option<Point> {
    let z = rect_de(&zone);
    let c = z.centre();
    let l = lentille(zone, c, grossissement);
    let ecart = (l.largeur.min(l.hauteur) * 0.25).max(12.0);
    let g = rect_de(&gardee);
    let rentre = |v: f32, demi: f32, bord: f32, cote: f32| {
        v.clamp(bord + demi, (bord + cote - demi).max(bord + demi))
    };
    [
        Point::new(
            z.x + z.largeur + ecart + l.largeur / 2.0,
            rentre(c.y, l.hauteur / 2.0, g.y, g.hauteur),
        ),
        Point::new(
            z.x - ecart - l.largeur / 2.0,
            rentre(c.y, l.hauteur / 2.0, g.y, g.hauteur),
        ),
        Point::new(
            rentre(c.x, l.largeur / 2.0, g.x, g.largeur),
            z.y + z.hauteur + ecart + l.hauteur / 2.0,
        ),
        Point::new(
            rentre(c.x, l.largeur / 2.0, g.x, g.largeur),
            z.y - ecart - l.hauteur / 2.0,
        ),
    ]
    .into_iter()
    .map(au_dixieme)
    .find(|&p| {
        let r = lentille(zone, p, grossissement);
        r.x >= g.x
            && r.y >= g.y
            && r.x + r.largeur <= g.x + g.largeur
            && r.y + r.hauteur <= g.y + g.hauteur
    })
}

/// La zone d'une loupe tracée de `de` à `vers` : les pixels entiers qu'elle couvre, rognée à
/// ce qu'on garde de l'image. Rien sous deux pixels de côté : une lentille n'agrandit pas un
/// point.
fn zone_de_loupe(de: Point, vers: Point, gardee: RectPx) -> Option<RectPx> {
    let borne = |v: f32, bord: u32, cote: u32| (v.max(0.0) as u32).clamp(bord, bord + cote);
    let (x0, x1) = (
        borne(de.x.min(vers.x).floor(), gardee.x, gardee.largeur),
        borne(de.x.max(vers.x).ceil(), gardee.x, gardee.largeur),
    );
    let (y0, y1) = (
        borne(de.y.min(vers.y).floor(), gardee.y, gardee.hauteur),
        borne(de.y.max(vers.y).ceil(), gardee.y, gardee.hauteur),
    );
    (x1 - x0 >= 2 && y1 - y0 >= 2).then_some(RectPx {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    })
}

fn est_dans(p: Point, r: Rect) -> bool {
    (r.x..=r.x + r.largeur).contains(&p.x) && (r.y..=r.y + r.hauteur).contains(&p.y)
}

/// Ce que `a` et `b` ont en commun, s'ils se recouvrent.
fn commune(a: RectPx, b: RectPx) -> Option<RectPx> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let fin = |debut: u32, cote: u32| debut.saturating_add(cote);
    let droite = fin(a.x, a.largeur).min(fin(b.x, b.largeur));
    let bas = fin(a.y, a.hauteur).min(fin(b.y, b.hauteur));
    (droite > x && bas > y).then(|| RectPx {
        x,
        y,
        largeur: droite - x,
        hauteur: bas - y,
    })
}

fn rect_de(r: &RectPx) -> Rect {
    Rect {
        x: r.x as f32,
        y: r.y as f32,
        largeur: r.largeur as f32,
        hauteur: r.hauteur as f32,
    }
}

/// La distance de `p` au bord de l'ellipse inscrite dans `zone`, le long du rayon qui passe
/// par lui : négative dedans, positive dehors.
fn ecart_a_l_ellipse(p: Point, zone: Rect) -> f32 {
    let (rx, ry) = (zone.largeur / 2.0, zone.hauteur / 2.0);
    let (cx, cy) = (zone.x + rx, zone.y + ry);
    let (ex, ey) = (p.x - cx, p.y - cy);
    let rho = ex.hypot(ey);
    let d = (ex / rx).hypot(ey / ry);
    // `rho / d` : le rayon de l'ellipse dans la direction du point.
    if d > 0.0 { rho - rho / d } else { -rx.min(ry) }
}

/// Les côtés du polygone fermé de `sommets`.
fn cotes(sommets: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    sommets
        .iter()
        .zip(sommets.iter().cycle().skip(1))
        .map(|(a, b)| (*a, *b))
}

/// `p` est-il dans le polygone fermé de `sommets`, selon l'enroulement non nul — la règle
/// du cœur pour les contours de masque ?
fn dans_le_polygone(p: Point, sommets: &[Point]) -> bool {
    if sommets.len() < 3 {
        return false;
    }
    let mut enroulement = 0;
    for (a, b) in cotes(sommets) {
        let produit = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if a.y <= p.y && b.y > p.y && produit > 0.0 {
            enroulement += 1;
        } else if a.y > p.y && b.y <= p.y && produit < 0.0 {
            enroulement -= 1;
        }
    }
    enroulement != 0
}

/// `p` est-il dans `zone` agrandie de `marge` de chaque côté — rétrécie si elle est
/// négative ?
fn dans(p: Point, zone: Rect, marge: f32) -> bool {
    p.x >= zone.x - marge
        && p.x <= zone.x + zone.largeur + marge
        && p.y >= zone.y - marge
        && p.y <= zone.y + zone.hauteur + marge
}

fn distance_au_segment(p: Point, a: Point, b: Point) -> f32 {
    let (abx, aby) = (b.x - a.x, b.y - a.y);
    let longueur2 = abx * abx + aby * aby;
    let t = if longueur2 > 0.0 {
        (((p.x - a.x) * abx + (p.y - a.y) * aby) / longueur2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.x - (a.x + t * abx)).hypot(p.y - (a.y + t * aby))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{ImageRvba, encoder_png};

    fn document(largeur: u32, hauteur: u32) -> Document {
        let png = encoder_png(
            &ImageRvba::new(
                largeur,
                hauteur,
                [200; 4].repeat((largeur * hauteur) as usize),
            )
            .unwrap(),
        )
        .unwrap();
        Document::nouveau("capture.png", &png).unwrap().0
    }

    fn p(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }

    fn tracer(edition: &mut Edition, outil: Outil, de: Point, vers: Point) -> bool {
        let reglages = Reglages::default();
        edition.appuyer(outil, de, 4.0, &reglages);
        edition.glisser(vers);
        edition.relacher(&reglages)
    }

    // --- Le rognage (issue #83, ADR 0059) --------------------------------------------------

    /// Un document de 400 × 300, dont on garde 200 × 100 en (100, 50).
    fn rogne(annotations: Vec<Annotation>) -> Edition {
        let mut d = document(400, 300);
        d.annotations = annotations;
        d.rognage = Some(zone(100, 50, 200, 100));
        Edition::nouvelle(d)
    }

    /// Rogner s'annule comme une annotation, et rend le document modifié. Garder l'image
    /// entière n'est pas un rognage : le document n'en porte pas.
    #[test]
    fn rogner_s_annule_et_garder_tout_n_est_pas_rogner() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(!e.rogner(Some(zone(0, 0, 400, 300))), "l'image entière");
        assert!(!e.est_modifie());
        assert!(e.rogner(Some(zone(10, 20, 100, 80))));
        assert!(!e.rogner(Some(zone(10, 20, 100, 80))), "déjà fait");
        assert!(e.est_modifie());
        e.document().valider().unwrap();
        assert!(e.annuler());
        assert_eq!(e.document().rognage, None);
        assert!(!e.est_modifie());
        assert!(e.retablir());
        assert_eq!(e.document().rognage, Some(zone(10, 20, 100, 80)));
        assert!(e.rogner(Some(zone(0, 0, 400, 300))));
        assert_eq!(e.document().rognage, None);
        // Une zone qui déborde de l'image y est ramenée : le document reste lisible.
        assert!(e.rogner(Some(zone(350, 250, 100, 100))));
        assert_eq!(e.document().rognage, Some(zone(350, 250, 50, 50)));
        assert!(!e.rogner(Some(zone(500, 10, 10, 10))), "hors de l'image");
    }

    /// Les gestes de l'outil : une poignée tire son bord, un glissé dans la zone la déplace,
    /// un glissé ailleurs — ou sur une image entière — en trace une autre. La zone se voit
    /// pendant le geste, et le document n'en change qu'au relâché.
    #[test]
    fn le_rognage_se_tire_se_deplace_et_se_retrace() {
        let r = Reglages::default();
        let mut e = Edition::nouvelle(document(400, 300));
        // Le bord gauche de l'image entière, tiré de 100 pixels.
        e.saisir_le_rognage(Some([-1, 0]), p(-5.0, 150.0));
        e.glisser(p(95.0, 170.0));
        assert_eq!(e.rognage_affiche(), zone(100, 0, 300, 300));
        assert_eq!(e.document().rognage, None);
        assert!(e.relacher(&r));
        assert_eq!(e.document().rognage, Some(zone(100, 0, 300, 300)));
        // Le coin bas droit.
        e.saisir_le_rognage(Some([1, 1]), p(400.0, 300.0));
        e.glisser(p(300.0, 100.0));
        assert!(e.relacher(&r));
        assert_eq!(e.document().rognage, Some(zone(100, 0, 200, 100)));
        // Dedans : la zone suit, et s'arrête au bord de l'image.
        assert!(tracer(
            &mut e,
            Outil::Rogner,
            p(150.0, 50.0),
            p(160.0, 90.0)
        ));
        assert_eq!(e.document().rognage, Some(zone(110, 40, 200, 100)));
        assert!(tracer(
            &mut e,
            Outil::Rogner,
            p(150.0, 50.0),
            p(-900.0, 50.0)
        ));
        assert_eq!(e.document().rognage, Some(zone(0, 40, 200, 100)));
        // Dehors : une autre zone, où qu'on la tire.
        assert!(tracer(
            &mut e,
            Outil::Rogner,
            p(390.0, 290.0),
            p(250.0, 200.0)
        ));
        assert_eq!(e.document().rognage, Some(zone(250, 200, 140, 90)));
        // Un clic, un tremblement : rien ne change.
        assert!(!tracer(&mut e, Outil::Rogner, p(10.0, 10.0), p(11.0, 10.0)));
        assert_eq!(e.document().rognage, Some(zone(250, 200, 140, 90)));
        // Sur une image entière, un glissé trace : il n'y a rien à déplacer.
        assert!(e.rogner(None));
        assert!(tracer(
            &mut e,
            Outil::Rogner,
            p(50.0, 60.0),
            p(150.0, 100.0)
        ));
        assert_eq!(e.document().rognage, Some(zone(50, 60, 100, 40)));
        // Un geste abandonné ne laisse rien.
        e.saisir_le_rognage(Some([1, 0]), p(150.0, 80.0));
        e.glisser(p(250.0, 80.0));
        e.abandonner_geste();
        assert_eq!(e.rognage_affiche(), zone(50, 60, 100, 40));
        assert!(e.document().annotations.is_empty());
    }

    /// Les bords de l'image, pour aligner, répartir et aimanter, sont ceux de ce qu'on garde.
    #[test]
    fn les_bords_de_l_image_sont_ceux_de_ce_qu_on_garde() {
        let mut e = rogne(vec![rectangle_plein(150.0, 60.0, 20.0, 20.0)]);
        e.tout_choisir();
        assert!(e.aligner(Bord::Gauche, Reference::Image));
        assert_eq!(zone_de(&e, 0).0.x, 100.0);
        assert!(e.aligner(Bord::Droite, Reference::Selection));
        assert_eq!(zone_de(&e, 0).0.x, 280.0);
        assert!(e.aligner(Bord::CentreV, Reference::Image));
        assert_eq!(zone_de(&e, 0).0.y, 90.0);
        assert!(e.repartir(Axe::Horizontal, None, Reference::Image));
        assert_eq!(zone_de(&e, 0).0.x, 190.0);
        // L'aimant : le bord gauche de ce qu'on garde prend, celui de l'image non.
        let mut e = rogne(vec![rectangle_plein(150.0, 60.0, 20.0, 20.0)]);
        e.regler_l_aimant(Some(aimant(None)));
        assert!(tracer(
            &mut e,
            Outil::Selection,
            p(160.0, 70.0),
            p(112.0, 70.0)
        ));
        assert_eq!(zone_de(&e, 0).0.x, 100.0);
    }

    /// La grille part du coin de ce qu'on garde, comme on la voit : pas de celui de l'image
    /// d'origine, qui n'est plus à l'écran.
    #[test]
    fn la_grille_part_du_coin_de_ce_qu_on_garde() {
        let mut d = document(400, 300);
        d.annotations = vec![rectangle_plein(150.0, 60.0, 20.0, 20.0)];
        d.rognage = Some(zone(103, 51, 200, 100));
        let mut e = Edition::nouvelle(d);
        e.regler_l_aimant(Some(Aimant {
            reperes: false,
            image: false,
            objets: false,
            ..aimant(Some(40.0))
        }));
        assert!(tracer(
            &mut e,
            Outil::Selection,
            p(160.0, 70.0),
            p(155.0, 98.0)
        ));
        // 103 + 40, 51 + 40 : le coin du rectangle tombe sur la grille qu'on voit.
        let z = zone_de(&e, 0).0;
        assert_eq!((z.x, z.y), (143.0, 91.0));
    }

    /// Ce qu'on pose naît dans ce qu'on voit de l'image : une étape, une bulle et une
    /// lentille hors de la zone gardée ne se verraient pas, et une loupe y montrerait ce
    /// qu'on vient d'ôter.
    #[test]
    fn ce_qui_nait_reste_dans_ce_qu_on_garde() {
        let r = Reglages::default();
        let mut e = rogne(Vec::new());
        e.appuyer(Outil::Numero, p(150.0, 80.0), 4.0, &r);
        e.glisser(p(10.0, 290.0));
        assert!(e.relacher(&r));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Etape { centre, .. } if centre == p(100.0, 150.0)
        ));
        // Une bulle pointée près du bord droit s'écrit à gauche de sa cible, et dessous quand
        // le haut manque.
        let mut e = rogne(Vec::new());
        e.commencer_bulle(p(290.0, 55.0), None, &r);
        let position = e.texte_en_cours().unwrap().position;
        assert!(
            position.x < 290.0 && position.x >= 100.0 && position.y > 55.0,
            "{position:?}"
        );
        // Une loupe tracée au-delà du bord s'y arrête, et sa lentille tient dans ce qu'on garde.
        let mut e = rogne(Vec::new());
        assert!(tracer(
            &mut e,
            Outil::Loupe,
            p(280.0, 130.0),
            p(330.0, 170.0)
        ));
        let Annotation::Loupe {
            zone: detail,
            centre,
            grossissement,
            ..
        } = &e.document().annotations[0]
        else {
            panic!("pas de loupe");
        };
        assert_eq!(*detail, zone(280, 130, 20, 20));
        let l = lentille(*detail, *centre, *grossissement);
        assert!(
            l.x >= 100.0 && l.y >= 50.0 && l.x + l.largeur <= 300.0 && l.y + l.hauteur <= 150.0,
            "{l:?}"
        );
        // Un masque, lui, court jusqu'au bord de l'image d'origine : il couvre aussi ce que
        // le document garde sans le montrer.
        let mut e = rogne(Vec::new());
        assert!(tracer(
            &mut e,
            Outil::Masque,
            p(280.0, 130.0),
            p(330.0, 170.0)
        ));
        assert!(matches!(
            &e.document().annotations[0],
            Annotation::Masque { zone: ZoneMasque::Rectangle(z), .. } if *z == zone(280, 130, 50, 40)
        ));
    }

    /// Accoler rend une image neuve, où le rognage est déjà appliqué (ADR 0059) ; l'annuler
    /// le rend.
    #[test]
    fn un_assemblage_consomme_le_rognage() {
        let mut e = rogne(Vec::new());
        assert!(e.assembler(document(200, 160)));
        assert_eq!(e.document().rognage, None);
        e.document().valider().unwrap();
        assert!(e.annuler());
        assert_eq!(e.document().rognage, Some(zone(100, 50, 200, 100)));
    }

    // --- L'assemblage de captures (issue #37, ADR 0036) ------------------------------------

    /// Un assemblage change l'image d'origine : il s'annule et se rétablit comme une
    /// annotation, origine comprise, et rend le document modifié — même quand la pièce
    /// n'apporte aucune annotation et que celles de la capture ne bougent pas.
    #[test]
    fn annuler_un_assemblage_rend_l_image_d_origine() {
        let mut e = Edition::nouvelle(document(40, 30));
        assert!(tracer(&mut e, Outil::Fleche, p(4.0, 4.0), p(30.0, 20.0)));
        e.marquer_enregistre();
        let avant = e.document().clone();
        let mut assemble = document(70, 30);
        assemble.annotations = avant.annotations.clone();
        e.selectionner(Some(0));

        assert!(e.assembler(assemble.clone()));
        assert_eq!(e.document().origine, assemble.origine);
        assert!(e.selection().is_empty(), "la sélection est abandonnée");
        assert!(e.est_modifie());
        assert!(e.annuler());
        assert_eq!(*e.document(), avant);
        assert!(!e.est_modifie());
        assert!(e.retablir());
        assert_eq!(e.document().origine, assemble.origine);
        assert_eq!(e.document().annotations, assemble.annotations);
        e.marquer_enregistre();
        assert!(!e.est_modifie());
        assert!(e.annuler());
        assert!(e.est_modifie(), "l'image enregistrée est l'assemblage");
    }

    /// Le nom choisi pour une image collée vaut pour tout l'historique : annuler un
    /// assemblage fait avant le premier enregistrement ne fait pas revenir l'ancien nom, qui
    /// ne désigne aucun fichier.
    #[test]
    fn le_nom_d_une_image_collee_passe_a_tout_l_historique() {
        let mut e = Edition::nouvelle(document(40, 30));
        assert!(e.assembler(document(40, 50)));
        e.renommer_l_origine("capture.png", "erreur 404.png");
        assert_eq!(e.document().origine.fichier, "erreur 404.png");
        assert!(e.annuler());
        assert_eq!(e.document().origine.fichier, "erreur 404.png");
        assert_eq!(e.document().origine.hauteur, 30);
        assert!(!e.est_modifie());
        assert!(e.retablir());
        assert_eq!(e.document().origine.fichier, "erreur 404.png");
        assert_eq!(e.document().origine.hauteur, 50);
    }

    // --- Les styles de la flèche et du texte (issue #43) -----------------------------------

    fn milieu_de(e: &Edition, i: usize) -> Option<Point> {
        match &e.document().annotations[i] {
            Annotation::Fleche { milieu, .. } => *milieu,
            autre => panic!("pas une flèche : {autre:?}"),
        }
    }

    fn tracer_avec(e: &mut Edition, reglages: &Reglages, outil: Outil, de: Point, vers: Point) {
        e.appuyer(outil, de, 4.0, reglages);
        e.glisser(vers);
        assert!(e.relacher(reglages));
    }

    #[test]
    fn une_fleche_se_trace_dans_le_style_choisi() {
        let mut e = Edition::nouvelle(document(400, 300));
        let courbe = Reglages {
            courbe: true,
            ..Reglages::default()
        };
        tracer_avec(
            &mut e,
            &courbe,
            Outil::Fleche,
            p(10.0, 100.0),
            p(110.0, 100.0),
        );
        // Tracée vers la droite, elle s'arque vers le haut d'un cinquième de sa longueur.
        assert_eq!(milieu_de(&e, 0), Some(p(60.0, 80.0)));
        let double = Reglages {
            double: true,
            ..Reglages::default()
        };
        tracer_avec(
            &mut e,
            &double,
            Outil::Fleche,
            p(10.0, 200.0),
            p(110.0, 200.0),
        );
        assert!(matches!(
            e.document().annotations[1],
            Annotation::Fleche {
                milieu: None,
                double: true,
                ..
            }
        ));
        tracer(&mut e, Outil::Fleche, p(10.0, 250.0), p(110.0, 250.0));
        assert!(matches!(
            e.document().annotations[2],
            Annotation::Fleche {
                milieu: None,
                double: false,
                ..
            }
        ));
        // Une ligne ne prend pas le style de la flèche.
        tracer_avec(
            &mut e,
            &courbe,
            Outil::Ligne,
            p(10.0, 280.0),
            p(110.0, 280.0),
        );
        assert!(matches!(
            e.document().annotations[3],
            Annotation::Ligne { .. }
        ));
    }

    #[test]
    fn la_poignee_plie_la_fleche_sans_sauter_et_s_annule() {
        let mut e = Edition::nouvelle(document(400, 300));
        let courbe = Reglages {
            courbe: true,
            ..Reglages::default()
        };
        tracer_avec(
            &mut e,
            &courbe,
            Outil::Fleche,
            p(10.0, 100.0),
            p(110.0, 100.0),
        );
        e.selectionner(Some(0));
        assert_eq!(e.poignee_choisie(), Some((0, p(60.0, 80.0))));
        // Saisie à un pixel de son centre, elle bouge comme le pointeur : elle ne saute pas
        // sous lui.
        e.appuyer(Outil::Selection, p(61.0, 81.0), 4.0, &Reglages::default());
        e.glisser(p(61.0, 51.0));
        let (apercu, _) = e.apercu(&Reglages::default());
        assert!(matches!(
            apercu.annotations[0],
            Annotation::Fleche { milieu: Some(m), .. } if m == p(60.0, 50.0)
        ));
        assert_eq!(
            milieu_de(&e, 0),
            Some(p(60.0, 80.0)),
            "pas avant le relâché"
        );
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(milieu_de(&e, 0), Some(p(60.0, 50.0)));
        // Les bouts n'ont pas bougé.
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Fleche { de, vers, .. } if de == p(10.0, 100.0) && vers == p(110.0, 100.0)
        ));
        assert!(e.annuler());
        assert_eq!(milieu_de(&e, 0), Some(p(60.0, 80.0)));

        // Saisie par son corps — ni par sa poignée, ni par ses bouts, qui l'étirent —, la
        // flèche se déplace, milieu compris. Le point (35, 85) est sur sa courbe.
        e.selectionner(Some(0));
        e.appuyer(Outil::Selection, p(35.0, 85.0), 4.0, &Reglages::default());
        e.glisser(p(40.0, 90.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(milieu_de(&e, 0), Some(p(65.0, 85.0)));

        // Saisie par un bout, elle s'étire : ce bout suit le pointeur, l'autre et le milieu
        // restent (issue #48).
        e.appuyer(Outil::Selection, p(15.0, 105.0), 4.0, &Reglages::default());
        e.glisser(p(15.0, 145.0));
        assert!(e.relacher(&Reglages::default()));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Fleche { de, vers, milieu: Some(m), .. }
                if de == p(15.0, 145.0) && vers == p(115.0, 105.0) && m == p(65.0, 85.0)
        ));
    }

    #[test]
    fn seule_une_fleche_courbe_choisie_seule_a_une_poignee() {
        let mut e = Edition::nouvelle(document(400, 300));
        let courbe = Reglages {
            courbe: true,
            ..Reglages::default()
        };
        tracer(&mut e, Outil::Fleche, p(10.0, 100.0), p(110.0, 100.0));
        tracer_avec(
            &mut e,
            &courbe,
            Outil::Fleche,
            p(10.0, 200.0),
            p(110.0, 200.0),
        );
        e.selectionner(Some(0));
        assert_eq!(e.poignee_choisie(), None, "une flèche droite");
        e.selectionner(Some(1));
        assert!(e.poignee_choisie().is_some());
        // Deux choisies : aucune poignée, un appui au milieu de l'une les déplace.
        e.selection = vec![0, 1];
        assert_eq!(e.poignee_choisie(), None);
        e.appuyer(Outil::Selection, p(60.0, 180.0), 4.0, &Reglages::default());
        e.glisser(p(60.0, 190.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(milieu_de(&e, 1), Some(p(60.0, 190.0)));
        assert_eq!(milieu_de(&e, 0), None);
    }

    #[test]
    fn une_fleche_courbe_se_touche_et_se_choisit_par_sa_courbe() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.document.annotations.push(Annotation::Fleche {
            de: p(10.0, 200.0),
            vers: p(210.0, 200.0),
            trace: Trace {
                couleur: palette()[0].1,
                epaisseur: 4.0,
            },
            milieu: Some(p(110.0, 100.0)),
            double: false,
            profil: Default::default(),
            ombre: false,
        });
        // Touchée sur sa courbe, pas sur sa corde.
        assert_eq!(e.toucher(p(110.0, 101.0), 3.0), Some(0));
        assert_eq!(e.toucher(p(110.0, 199.0), 3.0), None);
        // Une zone qui tient ses deux bouts mais pas sa courbe ne la choisit pas.
        let zone = |e: &mut Edition, de: Point, vers: Point| {
            e.selectionner(None);
            e.appuyer(Outil::Selection, de, 3.0, &Reglages::default());
            e.glisser(vers);
            e.relacher(&Reglages::default());
            e.selection().to_vec()
        };
        assert!(zone(&mut e, p(5.0, 150.0), p(215.0, 205.0)).is_empty());
        assert_eq!(zone(&mut e, p(5.0, 95.0), p(215.0, 205.0)), vec![0]);
    }

    #[test]
    fn les_bascules_courbent_et_doublent_les_fleches_choisies() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Fleche, p(10.0, 100.0), p(110.0, 100.0));
        e.selectionner(Some(0));
        assert!(e.courber_selection(true));
        assert_eq!(milieu_de(&e, 0), Some(p(60.0, 80.0)));
        // Déjà courbe, elle garde sa courbure.
        if let Annotation::Fleche { milieu, .. } = &mut e.document.annotations[0] {
            *milieu = Some(p(60.0, 40.0));
        }
        assert!(!e.courber_selection(true));
        assert_eq!(milieu_de(&e, 0), Some(p(60.0, 40.0)));
        assert!(e.courber_selection(false));
        assert_eq!(milieu_de(&e, 0), None);
        assert!(e.doubler_selection(true));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Fleche { double: true, .. }
        ));
        assert!(e.annuler());
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Fleche { double: false, .. }
        ));
    }

    fn texte_de(e: &Edition, i: usize) -> (Couleur, Option<Trace>, Option<Couleur>) {
        match &e.document().annotations[i] {
            Annotation::Texte {
                couleur,
                contour,
                fond,
                ..
            } => (*couleur, *contour, *fond),
            autre => panic!("pas un texte : {autre:?}"),
        }
    }

    #[test]
    fn chaque_style_de_texte_garde_la_couleur_choisie() {
        let rouge = palette()[0].1;
        let bleu = palette()[4].1;
        let mut e = Edition::nouvelle(document(400, 300));
        let encadre = Reglages {
            style_de_texte: StyleTexte::Encadre,
            ..Reglages::default()
        };
        e.commencer_texte(p(20.0, 20.0), &encadre, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Ok".into();
        assert_eq!(e.valider_texte(), Ok(true));
        // Le fond de la couleur choisie, les lettres de l'encre qui s'y lit.
        assert_eq!(texte_de(&e, 0), (rouge.encre_lisible(), None, Some(rouge)));
        e.selectionner(Some(0));
        assert!(e.colorer_selection(bleu));
        assert_eq!(texte_de(&e, 0), (bleu.encre_lisible(), None, Some(bleu)));
        assert_eq!(e.style_des_textes(), Some(StyleTexte::Encadre));
        assert!(e.styler_les_textes(StyleTexte::Contour));
        let (couleur, contour, fond) = texte_de(&e, 0);
        assert_eq!((couleur, fond), (bleu, None));
        assert_eq!(contour.unwrap().couleur, bleu.encre_lisible());
        assert!(e.styler_les_textes(StyleTexte::Simple));
        assert_eq!(texte_de(&e, 0), (bleu, None, None));
        assert!(e.styler_les_textes(StyleTexte::Encadre));
        assert_eq!(texte_de(&e, 0), (bleu.encre_lisible(), None, Some(bleu)));
    }

    /// Rouvrir un texte encadré pour le corriger ne lui fait perdre ni son fond ni sa
    /// couleur : il revient tel quel, ses lettres seules changées.
    #[test]
    fn un_texte_encadre_rouvert_reste_encadre() {
        let rouge = palette()[0].1;
        let mut e = Edition::nouvelle(document(400, 300));
        let encadre = Reglages {
            style_de_texte: StyleTexte::Encadre,
            ..Reglages::default()
        };
        e.commencer_texte(p(20.0, 20.0), &encadre, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Ok".into();
        assert_eq!(e.valider_texte(), Ok(true));
        e.modifier_texte(0);
        assert_eq!(e.style_des_textes(), Some(StyleTexte::Encadre));
        e.texte_en_cours_mut().unwrap().contenu = "Okay".into();
        assert_eq!(e.valider_texte(), Ok(true));
        assert_eq!(texte_de(&e, 0), (rouge.encre_lisible(), None, Some(rouge)));
        // Un texte en saisie prend le style choisi dans la barre.
        e.modifier_texte(0);
        e.styler_les_textes(StyleTexte::Simple);
        assert_eq!(e.valider_texte(), Ok(true));
        assert_eq!(texte_de(&e, 0), (rouge, None, None));
    }

    #[test]
    fn un_geste_devient_l_annotation_de_son_outil() {
        let mut e = Edition::nouvelle(document(400, 300));
        for outil in [
            Outil::Fleche,
            Outil::Ligne,
            Outil::Rectangle,
            Outil::Ellipse,
            Outil::Masque,
            Outil::Crayon,
            Outil::Surligneur,
        ] {
            assert!(
                tracer(&mut e, outil, p(50.0, 60.0), p(150.0, 120.0)),
                "{outil:?}"
            );
        }
        let noms: Vec<_> = e.document().annotations.iter().map(|a| a.nom()).collect();
        assert_eq!(
            noms,
            [
                "fleche",
                "ligne",
                "rectangle",
                "ellipse",
                "masque",
                "crayon",
                "surligneur"
            ]
        );
        assert_eq!(
            e.document().annotations[0],
            Annotation::Fleche {
                de: p(50.0, 60.0),
                vers: p(150.0, 120.0),
                trace: Reglages::default().trait_(),
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
            }
        );
        // Un rectangle tracé de bas en haut et de droite à gauche a la même zone.
        assert!(tracer(
            &mut e,
            Outil::Rectangle,
            p(150.0, 120.0),
            p(50.0, 60.0)
        ));
        assert_eq!(
            e.document().annotations.last(),
            e.document().annotations.get(2)
        );
        assert!(e.document().valider().is_ok());
    }

    #[test]
    fn un_clic_sans_mouvement_ne_dessine_rien() {
        let mut e = Edition::nouvelle(document(400, 300));
        for outil in [
            Outil::Fleche,
            Outil::Rectangle,
            Outil::Masque,
            Outil::Crayon,
        ] {
            assert!(
                !tracer(&mut e, outil, p(50.0, 60.0), p(50.5, 60.5)),
                "{outil:?}"
            );
        }
        assert!(e.document().annotations.is_empty());
        assert!(!e.est_modifie());
    }

    #[test]
    fn un_masque_reste_sur_la_grille_et_dans_l_image() {
        let mut e = Edition::nouvelle(document(100, 80));
        assert!(tracer(
            &mut e,
            Outil::Masque,
            p(-20.0, 10.4),
            p(30.2, 200.0)
        ));
        let Annotation::Masque { zone, .. } = &e.document().annotations[0] else {
            panic!("pas un masque");
        };
        assert_eq!(
            *zone,
            ZoneMasque::Rectangle(RectPx {
                x: 0,
                y: 10,
                largeur: 31,
                hauteur: 70
            })
        );
        // Un masque tracé entièrement hors de l'image n'existe pas : il ne couvrirait rien.
        assert!(!tracer(
            &mut e,
            Outil::Masque,
            p(120.0, 10.0),
            p(200.0, 50.0)
        ));
    }

    // --- Le masquage assisté (issue #62) ------------------------------------------------

    fn zone(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    /// Les zones cochées deviennent des masques ordinaires, d'un seul pas d'historique : un
    /// Annuler les retire toutes, un Rétablir les rend.
    #[test]
    fn les_zones_cochees_se_masquent_et_s_annulent_ensemble() {
        let mut e = Edition::nouvelle(document(200, 100));
        let zones = [zone(10, 10, 40, 12), zone(60, 50, 30, 12)];
        assert_eq!(e.masquer_les_zones(&zones, &Reglages::default()), 2);
        let posees: Vec<&ZoneMasque> = e
            .document()
            .annotations
            .iter()
            .map(|a| match a {
                Annotation::Masque { zone, motif } => {
                    assert!(motif.detruit(), "{motif:?}");
                    zone
                }
                autre => panic!("pas un masque : {autre:?}"),
            })
            .collect();
        assert_eq!(
            posees,
            [
                &ZoneMasque::Rectangle(zones[0]),
                &ZoneMasque::Rectangle(zones[1])
            ]
        );
        assert!(e.est_modifie());
        assert!(e.annuler());
        assert!(e.document().annotations.is_empty());
        assert!(!e.peut_annuler());
        assert!(e.retablir());
        assert_eq!(e.document().annotations.len(), 2);
        // Chacun se supprime seul.
        e.selectionner(Some(0));
        assert!(e.supprimer_selection());
        assert_eq!(e.document().annotations.len(), 1);
    }

    /// Le motif choisi, sauf la pixelisation, qui ne détruit pas : une mosaïque la remplace.
    /// Deux mosaïques posées ensemble n'ont pas le même tirage.
    #[test]
    fn le_masquage_assiste_pose_un_aplat_ou_une_mosaique_jamais_une_pixelisation() {
        let zones = [zone(10, 10, 40, 12), zone(60, 50, 30, 12)];
        let motifs = |motif: Motif| {
            let mut e = Edition::nouvelle(document(200, 100));
            let reglages = Reglages {
                motif,
                ..Reglages::default()
            };
            e.masquer_les_zones(&zones, &reglages);
            e.document()
                .annotations
                .iter()
                .map(|a| match a {
                    Annotation::Masque { motif, .. } => *motif,
                    autre => panic!("pas un masque : {autre:?}"),
                })
                .collect::<Vec<_>>()
        };
        assert!(
            motifs(Motif::Aplat)
                .iter()
                .all(|m| matches!(m, GenreMasque::Aplat { .. }))
        );
        for motif in [Motif::Mosaique, Motif::Pixelisation] {
            let poses = motifs(motif);
            let graines: Vec<u32> = poses
                .iter()
                .map(|m| match m {
                    GenreMasque::Mosaique { graine, .. } => *graine,
                    autre => panic!("{motif:?} a posé {autre:?}"),
                })
                .collect();
            assert_ne!(graines[0], graines[1], "{motif:?}");
        }
    }

    /// Rien à poser, rien dans l'historique : une liste vide, une zone hors de l'image.
    #[test]
    fn une_zone_hors_de_l_image_ne_pose_rien() {
        let mut e = Edition::nouvelle(document(200, 100));
        assert_eq!(e.masquer_les_zones(&[], &Reglages::default()), 0);
        assert_eq!(
            e.masquer_les_zones(&[zone(300, 10, 20, 10)], &Reglages::default()),
            0
        );
        assert!(!e.peut_annuler());
        assert!(!e.est_modifie());
    }

    /// Un texte en cours de saisie n'est pas perdu : les masques se posent à côté de lui.
    #[test]
    fn masquer_ne_perd_pas_le_texte_en_saisie() {
        let mut e = Edition::nouvelle(document(200, 100));
        e.commencer_texte(p(20.0, 20.0), &Reglages::default(), 4.0);
        e.texte_en_cours_mut().unwrap().contenu = "note".into();
        assert_eq!(
            e.masquer_les_zones(&[zone(100, 50, 30, 12)], &Reglages::default()),
            1
        );
        assert_eq!(e.valider_texte(), Ok(true));
        assert_eq!(e.document().annotations.len(), 2);
    }

    // --- Les zones de masque et de sélection (issue #20) ----------------------------------

    fn reglages_de_zone(forme: FormeDeZone) -> Reglages {
        Reglages {
            zone_du_masque: forme,
            zone_de_selection: forme,
            ..Reglages::default()
        }
    }

    /// Un glissé de `points[0]` à `points[n]`, passant par les autres.
    fn glisser_par(e: &mut Edition, outil: Outil, points: &[Point], reglages: &Reglages) -> bool {
        e.appuyer(outil, points[0], 4.0, reglages);
        for &q in &points[1..] {
            e.glisser(q);
        }
        e.relacher(reglages)
    }

    fn zone_du_masque(e: &Edition, indice: usize) -> ZoneMasque {
        match &e.document().annotations[indice] {
            Annotation::Masque { zone, .. } => zone.clone(),
            autre => panic!("pas un masque : {autre:?}"),
        }
    }

    fn sommets(points: &[[u32; 2]]) -> ZoneMasque {
        ZoneMasque::Contour(points.iter().map(|&q| q.into()).collect())
    }

    #[test]
    fn un_masque_prend_la_forme_de_sa_zone() {
        let mut e = Edition::nouvelle(document(200, 100));
        let ellipse = reglages_de_zone(FormeDeZone::Ellipse);
        assert!(glisser_par(
            &mut e,
            Outil::Masque,
            &[p(10.4, 20.0), p(60.2, 70.0)],
            &ellipse
        ));
        assert_eq!(
            zone_du_masque(&e, 0),
            ZoneMasque::Ellipse(RectPx {
                x: 10,
                y: 20,
                largeur: 51,
                hauteur: 50
            })
        );
        // À main levée : le tracé, sur la grille, refermé.
        let libre = reglages_de_zone(FormeDeZone::Libre);
        assert!(glisser_par(
            &mut e,
            Outil::Masque,
            &[
                p(100.2, 10.0),
                p(140.0, 12.4),
                p(150.0, 50.0),
                p(110.0, 60.0)
            ],
            &libre
        ));
        assert_eq!(
            zone_du_masque(&e, 1),
            sommets(&[[100, 10], [140, 12], [150, 50], [110, 60]])
        );
        assert!(e.document().valider().is_ok());
    }

    #[test]
    fn le_lasso_pose_un_sommet_par_clic_et_se_referme() {
        let lasso = reglages_de_zone(FormeDeZone::Lasso);
        let mut e = Edition::nouvelle(document(200, 100));
        for q in [p(10.0, 10.0), p(80.0, 12.0), p(60.0, 70.0)] {
            assert!(!e.poser_sommet(Outil::Masque, q, 3.0, &lasso));
            assert!(e.lasso_en_cours());
        }
        // Un double-clic pose deux fois le même point : un seul sommet.
        e.poser_sommet(Outil::Masque, p(20.0, 60.0), 3.0, &lasso);
        e.poser_sommet(Outil::Masque, p(20.5, 60.0), 3.0, &lasso);
        // Le pointeur suit le lasso, mais n'entre pas dans l'aperçu : seul le bord le montre.
        e.survoler(p(5.0, 40.0));
        assert_eq!(
            e.zone_en_cours(),
            Some((
                FormeDeZone::Lasso,
                vec![
                    p(10.0, 10.0),
                    p(80.0, 12.0),
                    p(60.0, 70.0),
                    p(20.0, 60.0),
                    p(5.0, 40.0)
                ]
            ))
        );
        let (apercu, _) = e.apercu(&lasso);
        assert_eq!(apercu.annotations.len(), 1);
        // Un clic sur le premier sommet le referme.
        assert!(e.poser_sommet(Outil::Masque, p(11.0, 9.0), 3.0, &lasso));
        assert!(!e.lasso_en_cours());
        assert_eq!(
            zone_du_masque(&e, 0),
            sommets(&[[10, 10], [80, 12], [60, 70], [20, 60]])
        );

        // Entrée le referme aussi ; et l'effacement retire le dernier sommet.
        for q in [
            p(100.0, 10.0),
            p(150.0, 10.0),
            p(190.0, 90.0),
            p(120.0, 80.0),
        ] {
            e.poser_sommet(Outil::Masque, q, 3.0, &lasso);
        }
        assert!(e.retirer_dernier_sommet());
        assert!(e.fermer_lasso(&lasso));
        assert_eq!(
            zone_du_masque(&e, 1),
            sommets(&[[100, 10], [150, 10], [190, 90]])
        );
        assert!(!e.fermer_lasso(&lasso), "plus de lasso ouvert");
        assert!(!e.retirer_dernier_sommet(), "plus de lasso ouvert");
    }

    #[test]
    fn un_lasso_de_moins_de_trois_sommets_ou_abandonne_ne_pose_rien() {
        let lasso = reglages_de_zone(FormeDeZone::Lasso);
        let mut e = Edition::nouvelle(document(200, 100));
        e.poser_sommet(Outil::Masque, p(10.0, 10.0), 3.0, &lasso);
        e.poser_sommet(Outil::Masque, p(80.0, 12.0), 3.0, &lasso);
        assert!(!e.fermer_lasso(&lasso));
        // Effacer tous les sommets l'abandonne.
        e.poser_sommet(Outil::Masque, p(10.0, 10.0), 3.0, &lasso);
        assert!(e.retirer_dernier_sommet());
        assert!(!e.lasso_en_cours());
        // Échap l'abandonne.
        for q in [p(10.0, 10.0), p(80.0, 12.0), p(60.0, 70.0)] {
            e.poser_sommet(Outil::Masque, q, 3.0, &lasso);
        }
        e.abandonner_geste();
        assert!(!e.fermer_lasso(&lasso));
        assert!(e.document().annotations.is_empty());
        assert!(!e.est_modifie());
    }

    /// Un lasso commencé prend tous les appuis comme des sommets — un glissé pose le sien au
    /// départ et un autre au relâché —, même avec un autre outil en main.
    #[test]
    fn un_lasso_ouvert_prend_les_appuis_et_les_glisses() {
        let lasso = reglages_de_zone(FormeDeZone::Lasso);
        let mut e = Edition::nouvelle(document(200, 100));
        tracer(&mut e, Outil::Fleche, p(5.0, 5.0), p(40.0, 40.0));
        assert!(!glisser_par(
            &mut e,
            Outil::Masque,
            &[p(10.0, 10.0), p(50.0, 30.0), p(80.0, 12.0)],
            &lasso
        ));
        assert!(e.lasso_en_cours());
        // Un appui sur la flèche, l'outil de sélection en main : un sommet, pas un choix.
        e.appuyer(Outil::Selection, p(20.0, 20.0), 4.0, &lasso);
        assert!(!e.relacher(&lasso));
        assert!(e.selection().is_empty());
        assert!(e.fermer_lasso(&lasso));
        assert_eq!(
            zone_du_masque(&e, 1),
            sommets(&[[10, 10], [80, 12], [20, 20]])
        );
    }

    #[test]
    fn une_zone_qui_ne_couvre_aucun_pixel_ne_pose_pas_de_masque() {
        let mut e = Edition::nouvelle(document(100, 80));
        let libre = reglages_de_zone(FormeDeZone::Libre);
        // Hors de l'image, ramené sur son bord : un trait de largeur nulle, au-delà des
        // centres de pixel.
        assert!(!glisser_par(
            &mut e,
            Outil::Masque,
            &[p(120.0, 10.0), p(160.0, 20.0), p(130.0, 50.0)],
            &libre
        ));
        // Un aller-retour sur une ligne : aucune surface.
        assert!(!glisser_par(
            &mut e,
            Outil::Masque,
            &[p(10.0, 10.0), p(40.0, 10.0), p(20.0, 10.0)],
            &libre
        ));
        let ellipse = reglages_de_zone(FormeDeZone::Ellipse);
        assert!(!glisser_par(
            &mut e,
            Outil::Masque,
            &[p(10.0, 10.0), p(11.0, 40.0)],
            &ellipse
        ));
        assert!(e.document().annotations.is_empty());
    }

    #[test]
    fn les_sommets_se_posent_sur_la_grille_sans_rien_de_superflu() {
        let q = |x: f32, y: f32| p(x, y);
        // Arrondis, bornés à l'image, sans répétition, sans le retour au point de départ.
        assert_eq!(
            sommets_sur_la_grille(
                &[
                    q(-3.0, 2.4),
                    q(0.2, 2.0),
                    q(10.6, 1.5),
                    q(10.6, 30.0),
                    q(-1.0, 2.0)
                ],
                20,
                20
            ),
            [
                PointPx::new(0, 2),
                PointPx::new(11, 2),
                PointPx::new(11, 20)
            ]
        );
        // Un sommet au milieu d'un côté droit disparaît ; la pointe d'un aller-retour reste.
        assert_eq!(
            sommets_sur_la_grille(
                &[
                    q(0.0, 0.0),
                    q(5.0, 0.0),
                    q(10.0, 0.0),
                    q(10.0, 10.0),
                    q(10.0, 4.0),
                    q(10.0, 6.0)
                ],
                20,
                20
            ),
            [
                PointPx::new(0, 0),
                PointPx::new(10, 0),
                PointPx::new(10, 10),
                PointPx::new(10, 4),
                PointPx::new(10, 6)
            ]
        );
    }

    fn fleche(de: Point, vers: Point) -> Annotation {
        Annotation::Fleche {
            de,
            vers,
            trace: Reglages::default().trait_(),
            milieu: None,
            double: false,
            profil: Default::default(),
            ombre: false,
        }
    }

    /// La sélection trace une zone hors des annotations, et choisit celles qu'elle entoure
    /// entièrement ; un clic garde son effet : il choisit celle qu'il touche, ou rien.
    #[test]
    fn une_zone_de_selection_choisit_ce_qu_elle_entoure() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.document_mut_hors_historique().annotations = vec![
            fleche(p(50.0, 50.0), p(100.0, 80.0)),
            fleche(p(60.0, 150.0), p(110.0, 160.0)),
            // À cheval sur le bord des zones tracées plus bas.
            fleche(p(150.0, 60.0), p(260.0, 60.0)),
        ];
        e.marquer_enregistre();
        let rectangle = reglages_de_zone(FormeDeZone::Rectangle);
        assert!(!glisser_par(
            &mut e,
            Outil::Selection,
            &[p(20.0, 20.0), p(200.0, 200.0)],
            &rectangle
        ));
        assert_eq!(e.selection(), [0, 1]);
        let ellipse = reglages_de_zone(FormeDeZone::Ellipse);
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(30.0, 30.0), p(130.0, 110.0)],
            &ellipse,
        );
        assert_eq!(e.selection(), [0]);
        let libre = reglages_de_zone(FormeDeZone::Libre);
        glisser_par(
            &mut e,
            Outil::Selection,
            &[
                p(40.0, 130.0),
                p(200.0, 130.0),
                p(200.0, 190.0),
                p(40.0, 190.0),
            ],
            &libre,
        );
        assert_eq!(e.selection(), [1]);
        // Le lasso de la sélection : un glissé hors des annotations le commence, des clics le
        // continuent.
        let lasso = reglages_de_zone(FormeDeZone::Lasso);
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(140.0, 40.0), p(300.0, 40.0)],
            &lasso,
        );
        e.poser_sommet(Outil::Selection, p(300.0, 90.0), 3.0, &lasso);
        e.poser_sommet(Outil::Selection, p(140.0, 90.0), 3.0, &lasso);
        assert!(!e.fermer_lasso(&lasso), "le document ne change pas");
        assert_eq!(e.selection(), [2]);
        // Un clic hors des annotations ne choisit rien.
        e.selectionner(e.toucher(p(300.0, 250.0), 3.0));
        assert!(e.selection().is_empty());
        assert!(!e.est_modifie());
    }

    #[test]
    fn les_annotations_choisies_se_deplacent_se_retouchent_et_s_effacent_ensemble() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.document_mut_hors_historique().annotations = vec![
            fleche(p(50.0, 50.0), p(100.0, 80.0)),
            fleche(p(60.0, 150.0), p(110.0, 160.0)),
            fleche(p(300.0, 250.0), p(350.0, 260.0)),
        ];
        let rectangle = reglages_de_zone(FormeDeZone::Rectangle);
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(20.0, 20.0), p(200.0, 200.0)],
            &rectangle,
        );
        assert_eq!(e.selection(), [0, 1]);
        // Saisir l'une des deux les emporte toutes deux.
        assert!(glisser_par(
            &mut e,
            Outil::Selection,
            &[p(75.0, 65.0), p(85.0, 60.0)],
            &rectangle
        ));
        assert_eq!(e.selection(), [0, 1]);
        let annotations = &e.document().annotations;
        assert_eq!(annotations[0], fleche(p(60.0, 45.0), p(110.0, 75.0)));
        assert_eq!(annotations[1], fleche(p(70.0, 145.0), p(120.0, 155.0)));
        assert_eq!(annotations[2], fleche(p(300.0, 250.0), p(350.0, 260.0)));
        // Une couleur pour toutes, en un seul pas d'historique.
        assert!(e.colorer_selection(palette()[4].1));
        assert!(e.document().annotations[..2].iter().all(
            |a| matches!(a, Annotation::Fleche { trace, .. } if trace.couleur == palette()[4].1)
        ));
        assert!(e.annuler());
        assert_eq!(
            e.document().annotations[0],
            fleche(p(60.0, 45.0), p(110.0, 75.0))
        );
        // Effacées ensemble ; un annuler les rend toutes deux.
        e.selectionner(Some(0));
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(20.0, 20.0), p(200.0, 200.0)],
            &rectangle,
        );
        assert!(e.supprimer_selection());
        assert_eq!(
            e.document().annotations,
            [fleche(p(300.0, 250.0), p(350.0, 260.0))]
        );
        assert!(e.annuler());
        assert_eq!(e.document().annotations.len(), 3);
        // Saisir une annotation qui n'est pas choisie ne choisit qu'elle.
        e.selectionner(None);
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(20.0, 20.0), p(200.0, 200.0)],
            &rectangle,
        );
        glisser_par(
            &mut e,
            Outil::Selection,
            &[p(325.0, 255.0), p(326.0, 255.0)],
            &rectangle,
        );
        assert_eq!(e.selection(), [2]);
    }

    /// Un groupe qui porte des masques bouge en pixels entiers, et s'arrête au bord pour le
    /// premier masque qui l'atteint : rien ne glisse par rapport au reste.
    #[test]
    fn un_groupe_qui_porte_un_masque_s_arrete_au_bord_sans_se_deformer() {
        let masque = |x: u32| Annotation::Masque {
            zone: ZoneMasque::Ellipse(RectPx {
                x,
                y: 10,
                largeur: 20,
                hauteur: 20,
            }),
            motif: GenreMasque::Aplat {
                couleur: NOIR_APLAT,
            },
        };
        let groupe = [masque(10), masque(50), fleche(p(5.0, 50.0), p(30.0, 60.0))];
        let deplace = deplacees(&groupe, -30.5, 3.5, (100, 80));
        // Le premier masque touche le bord gauche après 10 pixels : tous s'arrêtent là.
        assert_eq!(deplace[0], masque(0).a_la_hauteur(14));
        assert_eq!(deplace[1], masque(40).a_la_hauteur(14));
        assert_eq!(deplace[2], fleche(p(-5.0, 54.0), p(20.0, 64.0)));
        // Sans masque, le déplacement est libre, sans arrondi.
        let deplace = deplacees(&groupe[2..], -30.5, 3.5, (100, 80));
        assert_eq!(deplace[0], fleche(p(-25.5, 53.5), p(-0.5, 63.5)));
    }

    trait ALaHauteur {
        fn a_la_hauteur(self, y: u32) -> Self;
    }

    impl ALaHauteur for Annotation {
        fn a_la_hauteur(mut self, y: u32) -> Self {
            if let Annotation::Masque {
                zone: ZoneMasque::Ellipse(r),
                ..
            } = &mut self
            {
                r.y = y;
            }
            self
        }
    }

    #[test]
    fn la_pixelisation_se_choisit_et_se_regle_comme_un_motif() {
        let mut e = Edition::nouvelle(document(200, 100));
        let reglages = Reglages {
            motif: Motif::Pixelisation,
            ..Reglages::default()
        };
        assert!(glisser_par(
            &mut e,
            Outil::Masque,
            &[p(10.0, 10.0), p(60.0, 60.0)],
            &reglages
        ));
        let grain = |e: &Edition| match &e.document().annotations[0] {
            Annotation::Masque {
                motif: GenreMasque::Pixelisation { grain },
                ..
            } => *grain,
            autre => panic!("{autre:?}"),
        };
        assert_eq!(grain(&e), 12);
        e.selectionner(Some(0));
        let gros = Reglages {
            taille: Taille::Grande,
            ..reglages.clone()
        };
        assert!(e.dimensionner_selection(&gros));
        assert_eq!(grain(&e), 18);
        // Le grain ne descend jamais sous le minimum du format, même petit et sans Retina.
        let fin = Reglages {
            taille: Taille::Fine,
            echelle: 0.25,
            ..reglages
        };
        assert!(e.dimensionner_selection(&fin));
        assert_eq!(grain(&e), GRAIN_MIN_PIXELISATION);
        assert!(e.changer_motif_selection(&Reglages::default()));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Masque {
                motif: GenreMasque::Mosaique { .. },
                ..
            }
        ));
        assert!(e.document().valider().is_ok());
    }

    #[test]
    fn deux_masques_n_ont_pas_la_meme_mosaique() {
        let mut e = Edition::nouvelle(document(200, 100));
        tracer(&mut e, Outil::Masque, p(10.0, 10.0), p(50.0, 50.0));
        tracer(&mut e, Outil::Masque, p(60.0, 10.0), p(100.0, 50.0));
        let graines: Vec<_> = e
            .document()
            .annotations
            .iter()
            .map(|a| match a {
                Annotation::Masque {
                    motif: GenreMasque::Mosaique { graine, .. },
                    ..
                } => *graine,
                autre => panic!("{autre:?}"),
            })
            .collect();
        assert_ne!(graines[0], graines[1]);
    }

    #[test]
    fn le_crayon_garde_un_point_par_pixel_parcouru() {
        let mut e = Edition::nouvelle(document(200, 100));
        e.appuyer(Outil::Crayon, p(10.0, 10.0), 4.0, &Reglages::default());
        for i in 1..=100 {
            e.glisser(p(10.0 + i as f32 * 0.1, 10.0));
        }
        e.glisser(p(30.0, 10.0));
        assert!(e.relacher(&Reglages::default()));
        let Annotation::Crayon { points, .. } = &e.document().annotations[0] else {
            panic!();
        };
        assert_eq!(points.len(), 12, "{points:?}");
    }

    #[test]
    fn l_echelle_grossit_les_traits_et_le_texte() {
        let retina = Reglages {
            echelle: 2.0,
            ..Reglages::default()
        };
        assert_eq!(
            retina.trait_().epaisseur,
            2.0 * Reglages::default().trait_().epaisseur
        );
        assert_eq!(
            retina.taille_de_texte(),
            2.0 * Reglages::default().taille_de_texte()
        );
    }

    #[test]
    fn un_clic_touche_l_annotation_la_plus_haute_et_pas_l_interieur_d_un_cadre() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Rectangle, p(50.0, 50.0), p(250.0, 200.0));
        tracer(&mut e, Outil::Fleche, p(100.0, 100.0), p(200.0, 100.0));
        tracer(&mut e, Outil::Masque, p(300.0, 50.0), p(350.0, 90.0));
        assert_eq!(e.toucher(p(150.0, 101.0), 3.0), Some(1), "sur la flèche");
        assert_eq!(
            e.toucher(p(51.0, 120.0), 3.0),
            Some(0),
            "sur le bord du cadre"
        );
        assert_eq!(
            e.toucher(p(150.0, 160.0), 3.0),
            None,
            "dans le cadre, loin du bord"
        );
        assert_eq!(e.toucher(p(320.0, 70.0), 3.0), Some(2), "dans le masque");
        assert_eq!(e.toucher(p(380.0, 250.0), 3.0), None);
    }

    #[test]
    fn une_ellipse_se_touche_par_son_contour() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Ellipse, p(100.0, 100.0), p(300.0, 200.0));
        assert_eq!(e.toucher(p(100.0, 150.0), 3.0), Some(0), "bord gauche");
        assert_eq!(e.toucher(p(200.0, 201.0), 3.0), Some(0), "bord bas");
        assert_eq!(e.toucher(p(200.0, 150.0), 3.0), None, "centre");
        assert_eq!(
            e.toucher(p(105.0, 105.0), 3.0),
            None,
            "coin de la boîte, hors du trait"
        );
    }

    #[test]
    fn deplacer_une_annotation_se_fait_d_un_seul_geste_et_s_annule() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        assert!(tracer(
            &mut e,
            Outil::Selection,
            p(150.0, 100.0),
            p(170.0, 130.0)
        ));
        assert_eq!(
            e.document().annotations[0],
            Annotation::Ligne {
                de: p(120.0, 130.0),
                vers: p(220.0, 130.0),
                trace: Reglages::default().trait_(),
                ombre: false,
            }
        );
        assert_eq!(e.selection(), [0]);
        assert!(e.annuler());
        assert!(e.annuler());
        assert!(e.document().annotations.is_empty());
        assert!(!e.annuler());
        assert!(e.retablir());
        assert!(e.retablir());
        assert_eq!(e.document().annotations.len(), 1);
    }

    #[test]
    fn pendant_un_deplacement_l_apercu_montre_l_annotation_deplacee() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        e.appuyer(Outil::Selection, p(150.0, 100.0), 3.0, &Reglages::default());
        e.glisser(p(150.0, 150.0));
        let (apercu, erreur) = e.apercu(&Reglages::default());
        assert_eq!(erreur, None);
        assert!(
            matches!(apercu.annotations[0], Annotation::Ligne { de, .. } if de == p(100.0, 150.0))
        );
        // Le document, lui, n'a pas bougé tant que le bouton n'est pas relâché.
        assert!(
            matches!(e.document().annotations[0], Annotation::Ligne { de, .. } if de == p(100.0, 100.0))
        );
    }

    /// Un masque déplacé reste sur la grille des pixels, entier dans l'image : poussé contre
    /// un bord, il s'y arrête, quelle que soit sa forme.
    #[test]
    fn un_masque_deplace_ne_sort_pas_de_l_image() {
        let aplat = GenreMasque::Aplat {
            couleur: NOIR_APLAT,
        };
        let carre = RectPx {
            x: 10,
            y: 10,
            largeur: 20,
            hauteur: 20,
        };
        for zone in [
            ZoneMasque::Rectangle(carre),
            ZoneMasque::Ellipse(carre),
            ZoneMasque::Contour(vec![
                PointPx::new(10, 10),
                PointPx::new(30, 18),
                PointPx::new(14, 30),
            ]),
        ] {
            let masque = Annotation::Masque {
                zone: zone.clone(),
                motif: aplat,
            };
            let coin = |dx: f32, dy: f32| {
                let Annotation::Masque { zone, .. } = deplacee(&masque, dx, dy, (100, 80)) else {
                    panic!();
                };
                let r = zone.englobant();
                (r.x, r.y)
            };
            assert_eq!(coin(-50.4, 500.0), (0, 60), "{zone:?}");
            assert_eq!(coin(500.0, -50.4), (80, 0), "{zone:?}");
            assert_eq!(coin(3.6, -2.4), (14, 8), "{zone:?}");
        }
        // Plus grand que l'image, il se cale sur son coin haut gauche.
        let geant = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 5,
                y: 5,
                largeur: 300,
                hauteur: 20,
            }),
            motif: aplat,
        };
        let Annotation::Masque { zone, .. } = deplacee(&geant, 40.0, 3.0, (100, 80)) else {
            panic!();
        };
        assert_eq!((zone.englobant().x, zone.englobant().y), (0, 8));
    }

    #[test]
    fn supprimer_retire_la_selection_et_s_annule() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        tracer(&mut e, Outil::Ligne, p(100.0, 200.0), p(200.0, 200.0));
        assert!(!e.supprimer_selection(), "rien de choisi");
        e.selectionner(e.toucher(p(150.0, 200.0), 3.0));
        assert!(e.supprimer_selection());
        assert_eq!(e.document().annotations.len(), 1);
        assert!(
            matches!(e.document().annotations[0], Annotation::Ligne { de, .. } if de.y == 100.0)
        );
        assert!(e.annuler());
        assert_eq!(e.document().annotations.len(), 2);
    }

    #[test]
    fn la_couleur_et_la_taille_s_appliquent_a_la_selection() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Rectangle, p(50.0, 50.0), p(150.0, 150.0));
        assert!(!e.colorer_selection(palette()[4].1), "rien de choisi");
        e.selectionner(Some(0));
        assert!(e.colorer_selection(palette()[4].1));
        assert!(
            !e.colorer_selection(palette()[4].1),
            "déjà de cette couleur"
        );
        let reglages = Reglages {
            taille: Taille::Grande,
            ..Reglages::default()
        };
        assert!(e.dimensionner_selection(&reglages));
        let Annotation::Rectangle { trace: Some(t), .. } = &e.document().annotations[0] else {
            panic!();
        };
        assert_eq!((t.couleur, t.epaisseur), (palette()[4].1, 8.0));
        assert!(e.annuler() && e.annuler());
        assert_eq!(
            e.document().annotations[0],
            Annotation::Rectangle {
                zone: Rect {
                    x: 50.0,
                    y: 50.0,
                    largeur: 100.0,
                    hauteur: 100.0
                },
                trace: Some(Reglages::default().trait_()),
                fond: None,
                rotation: 0.0,
                ombre: false,
            }
        );
    }

    #[test]
    fn un_texte_se_saisit_puis_se_valide() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages::default();
        e.commencer_texte(p(20.0, 30.0), &reglages, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Étape 1\tà\r\nvérifier".into();
        let (apercu, erreur) = e.apercu(&reglages);
        assert_eq!(erreur, None);
        assert_eq!(
            apercu.annotations.len(),
            1,
            "l'aperçu montre le texte en saisie"
        );
        assert!(
            e.document().annotations.is_empty(),
            "le document ne l'a pas encore"
        );
        assert_eq!(e.valider_texte(), Ok(true));
        assert!(e.texte_en_cours().is_none());
        let Annotation::Texte {
            texte,
            taille,
            contour,
            ..
        } = &e.document().annotations[0]
        else {
            panic!();
        };
        assert_eq!(texte, "Étape 1 à\nvérifier");
        assert_eq!(*taille, 24.0);
        assert_eq!(contour.unwrap().couleur, Couleur::opaque(0xff, 0xff, 0xff));
    }

    #[test]
    fn un_texte_que_la_police_n_ecrit_pas_reste_en_saisie_avec_sa_raison() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages::default();
        e.commencer_texte(p(20.0, 30.0), &reglages, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "ok 😀".into();
        let (apercu, erreur) = e.apercu(&reglages);
        assert!(apercu.annotations.is_empty());
        let erreur = erreur.expect("une raison");
        assert!(erreur.contains("U+1F600"), "{erreur}");
        assert!(!erreur.contains("annotation n°"), "{erreur}");
        let refus = e.valider_texte().unwrap_err();
        assert!(refus.contains("U+1F600"), "{refus}");
        assert!(e.texte_en_cours().is_some(), "la saisie continue");
        assert!(e.document().annotations.is_empty());
    }

    #[test]
    fn un_texte_existant_se_reprend_et_s_efface_s_il_est_vide() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages::default();
        e.commencer_texte(p(20.0, 30.0), &reglages, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Bonjour".into();
        e.valider_texte().unwrap();
        tracer(&mut e, Outil::Ligne, p(100.0, 200.0), p(200.0, 200.0));

        // Un clic de l'outil texte sur le texte le reprend, au lieu d'en commencer un autre.
        e.commencer_texte(p(30.0, 40.0), &reglages, 3.0);
        assert_eq!(e.texte_en_cours().unwrap().contenu, "Bonjour");
        let (apercu, _) = e.apercu(&reglages);
        assert_eq!(
            apercu.annotations.len(),
            2,
            "le texte repris n'apparaît pas deux fois"
        );
        e.texte_en_cours_mut().unwrap().contenu = "Bonsoir".into();
        assert_eq!(e.valider_texte(), Ok(true));
        assert_eq!(e.document().annotations.len(), 2);
        assert!(
            matches!(&e.document().annotations[0], Annotation::Texte { texte, .. } if texte == "Bonsoir")
        );

        e.modifier_texte(0);
        e.texte_en_cours_mut().unwrap().contenu = "  ".into();
        assert_eq!(e.valider_texte(), Ok(true));
        assert_eq!(e.document().annotations.len(), 1);
        assert!(e.annuler());
        assert!(
            matches!(&e.document().annotations[0], Annotation::Texte { texte, .. } if texte == "Bonsoir")
        );
    }

    #[test]
    fn le_document_n_est_modifie_que_s_il_differe_de_l_enregistre() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(!e.est_modifie());
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        assert!(e.est_modifie());
        e.marquer_enregistre();
        assert!(!e.est_modifie());
        e.annuler();
        assert!(e.est_modifie(), "annuler après l'enregistrement modifie");
        e.retablir();
        assert!(!e.est_modifie(), "rétablir revient à l'enregistré");
    }

    #[test]
    fn les_cotations_et_illustrations_se_retablissent_independamment() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(e.illustrer(Some(Default::default())));
        assert!(e.annuler());
        assert_eq!(e.document().illustration, None);
        assert!(e.retablir());
        assert!(e.document().illustration.is_some());
    }

    #[test]
    fn les_cotations_conservees_s_annulent_et_se_rouvrent() {
        use ccraft_coeur::mesures::{Axe, Cote};
        let mut e = Edition::nouvelle(document(400, 300));
        let c = Cote {
            axe: Axe::Horizontal,
            a: [10, 30],
            b: [34, 30],
            c: [10, 45],
            libelle: "Marge".into(),
            echelle: Some(2.),
        };
        assert!(e.coter(vec![c.clone()]));
        assert!(e.est_modifie());
        assert!(e.annuler());
        assert!(e.document().cotes.is_empty());
        assert!(!e.est_modifie());
        assert!(e.retablir());
        assert_eq!(e.document().cotes, vec![c]);
        e.marquer_enregistre();
        assert!(!e.est_modifie());
    }

    /// Le cadre se pose, s'annule et se rétablit comme une annotation, et il compte pour
    /// « non enregistré ».
    #[test]
    fn le_cadre_s_annule_et_compte_pour_une_modification() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        e.marquer_enregistre();
        let cadre = Cadre {
            marge: 12,
            ..Cadre::default()
        };
        assert!(e.encadrer(Some(cadre.clone())));
        assert!(
            !e.encadrer(Some(cadre.clone())),
            "le même cadre ne change rien"
        );
        assert!(e.est_modifie());
        assert_eq!(e.document().version(), 2);
        e.document().valider().unwrap();
        assert!(e.annuler());
        assert_eq!(e.cadre(), None);
        assert_eq!(e.document().version(), 1);
        assert_eq!(
            e.document().annotations.len(),
            1,
            "annuler le cadre garde la ligne"
        );
        assert!(!e.est_modifie());
        assert!(e.retablir());
        assert_eq!(e.cadre(), Some(&cadre));
        e.document().valider().unwrap();
        e.marquer_enregistre();
        assert!(!e.est_modifie());
        // Une annotation tracée ensuite s'annule seule, le cadre reste.
        tracer(&mut e, Outil::Fleche, p(10.0, 10.0), p(60.0, 60.0));
        assert!(e.annuler());
        assert_eq!(e.cadre(), Some(&cadre));
    }

    #[test]
    fn l_outil_cadre_ne_dessine_rien_sur_l_image() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(!tracer(
            &mut e,
            Outil::Cadre,
            p(10.0, 10.0),
            p(200.0, 200.0)
        ));
        assert!(e.document().annotations.is_empty());
    }

    #[test]
    fn le_document_garde_des_mesures_au_dixieme() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages {
            echelle: 1.333_333,
            ..Reglages::default()
        };
        e.appuyer(Outil::Fleche, p(10.034, 20.0499), 3.0, &Reglages::default());
        e.glisser(p(110.0, 120.96));
        assert!(e.relacher(&reglages));
        let Annotation::Fleche {
            de, vers, trace, ..
        } = &e.document().annotations[0]
        else {
            panic!();
        };
        assert_eq!((*de, *vers), (p(10.0, 20.0), p(110.0, 121.0)));
        assert_eq!(trace.epaisseur, 5.3);
    }

    // --- Les étapes numérotées (issue #17) ----------------------------------------------

    fn numeros(e: &Edition) -> Vec<u32> {
        e.document()
            .annotations
            .iter()
            .filter_map(|a| match a {
                Annotation::Etape { numero, .. } => Some(*numero),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn chaque_etape_posee_prend_le_numero_qui_suit() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages {
            forme: FormeEtape::Carre,
            couleur: palette()[4].1,
            ..Reglages::default()
        };
        assert_eq!(e.numero_suivant(), 1);
        e.poser_etape(p(50.04, 60.0), &reglages);
        e.poser_etape(p(150.0, 60.0), &reglages);
        // Posée d'un geste : elle suit le pointeur, et se pose au relâché.
        e.appuyer(Outil::Numero, p(10.0, 10.0), 4.0, &Reglages::default());
        e.glisser(p(250.0, 80.0));
        let (apercu, _) = e.apercu(&reglages);
        assert!(matches!(
            apercu.annotations.last(),
            Some(Annotation::Etape { numero: 3, centre, .. }) if *centre == p(250.0, 80.0)
        ));
        assert!(e.relacher(&reglages));
        assert_eq!(numeros(&e), [1, 2, 3]);
        assert_eq!(e.numero_suivant(), 4);
        assert_eq!(
            e.document().annotations[0],
            Annotation::Etape {
                numero: 1,
                centre: p(50.0, 60.0),
                taille: 30.0,
                forme: FormeEtape::Carre,
                couleur: palette()[4].1,
                ombre: false,
            }
        );
        assert!(e.document().valider().is_ok());
    }

    /// L'issue #17 : chaque nouvelle étape prend le numéro de la dernière plus un, quelle que
    /// soit la numérotation choisie.
    #[test]
    fn le_numero_choisi_vaut_pour_la_suivante_et_la_suite_continue_apres_lui() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages::default();
        e.poser_etape(p(10.0, 10.0), &reglages);
        e.choisir_numero_suivant(10);
        assert_eq!(e.numero_suivant(), 10);
        e.poser_etape(p(20.0, 10.0), &reglages);
        e.poser_etape(p(30.0, 10.0), &reglages);
        e.choisir_numero_suivant(1);
        e.poser_etape(p(40.0, 10.0), &reglages);
        e.poser_etape(p(50.0, 10.0), &reglages);
        assert_eq!(numeros(&e), [1, 10, 11, 1, 2]);
        assert_eq!(e.numero_suivant(), 3);
        // Les autres annotations ne comptent pas.
        tracer(&mut e, Outil::Ligne, p(100.0, 100.0), p(200.0, 100.0));
        assert_eq!(e.numero_suivant(), 3);
    }

    /// Une étape posée au mauvais endroit, annulée, se repose sous le même numéro — y compris
    /// quand ce numéro avait été choisi.
    #[test]
    fn annuler_une_etape_rend_son_numero_a_la_suivante() {
        let mut e = Edition::nouvelle(document(400, 300));
        let reglages = Reglages::default();
        e.poser_etape(p(10.0, 10.0), &reglages);
        e.poser_etape(p(20.0, 10.0), &reglages);
        assert!(e.annuler());
        assert_eq!(e.numero_suivant(), 2);
        e.choisir_numero_suivant(10);
        e.poser_etape(p(20.0, 10.0), &reglages);
        assert_eq!(e.numero_suivant(), 11);
        assert!(e.annuler());
        assert_eq!(e.numero_suivant(), 10);
        assert!(e.retablir());
        assert_eq!(numeros(&e), [1, 10]);
        assert_eq!(e.numero_suivant(), 11);
        // Choisir un numéro ne touche pas au document : rien à enregistrer, rien à annuler.
        e.marquer_enregistre();
        e.choisir_numero_suivant(40);
        assert!(!e.est_modifie());
        assert_eq!(e.numero_suivant(), 40);
    }

    #[test]
    fn un_document_rouvert_continue_apres_sa_derniere_etape() {
        let mut doc = document(400, 300);
        for numero in [4, 2] {
            doc.annotations.push(Annotation::Etape {
                numero,
                centre: p(50.0, 50.0),
                taille: 30.0,
                forme: FormeEtape::Cercle,
                couleur: palette()[0].1,
                ombre: false,
            });
        }
        let mut e = Edition::nouvelle(doc);
        // La dernière posée, pas la plus grande.
        assert_eq!(e.numero_suivant(), 3);
        // Supprimée, elle ne compte plus.
        e.selectionner(Some(1));
        assert!(e.supprimer_selection());
        assert_eq!(e.numero_suivant(), 5);
    }

    #[test]
    fn une_etape_choisie_se_renumerote_se_recolore_se_redimensionne_et_change_de_forme() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.poser_etape(p(100.0, 100.0), &Reglages::default());
        tracer(&mut e, Outil::Ligne, p(10.0, 200.0), p(200.0, 200.0));
        assert_eq!(e.numero_de_la_selection(), None);
        e.selectionner(e.toucher(p(110.0, 105.0), 3.0));
        assert_eq!(e.numero_de_la_selection(), Some(1));
        assert!(e.renumeroter_selection(7));
        assert!(!e.renumeroter_selection(7));
        assert_eq!(
            e.numero_suivant(),
            8,
            "la suivante suit l'étape renumérotée"
        );
        let reglages = Reglages {
            forme: FormeEtape::Carre,
            taille: Taille::Grande,
            ..Reglages::default()
        };
        assert!(e.colorer_selection(palette()[2].1));
        assert!(e.dimensionner_selection(&reglages));
        assert!(e.changer_forme_selection(&reglages));
        assert_eq!(
            e.document().annotations[0],
            Annotation::Etape {
                numero: 7,
                centre: p(100.0, 100.0),
                taille: 42.0,
                forme: FormeEtape::Carre,
                couleur: palette()[2].1,
                ombre: false,
            }
        );
        // Elle se déplace d'un geste, comme les autres.
        assert!(tracer(
            &mut e,
            Outil::Selection,
            p(100.0, 100.0),
            p(130.0, 90.0)
        ));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Etape { centre, .. } if centre == p(130.0, 90.0)
        ));
    }

    #[test]
    fn une_etape_posee_hors_de_l_image_y_est_ramenee() {
        let mut e = Edition::nouvelle(document(100, 80));
        e.appuyer(Outil::Numero, p(50.0, 50.0), 4.0, &Reglages::default());
        e.glisser(p(-40.0, 300.0));
        assert!(e.relacher(&Reglages::default()));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Etape { centre, .. } if centre == p(0.0, 80.0)
        ));
    }

    #[test]
    fn chaque_outil_a_sa_touche() {
        for outil in Outil::TOUS {
            assert_eq!(Outil::de_la_touche(outil.touche()), Some(outil));
            assert_eq!(
                Outil::de_la_touche(outil.touche().to_ascii_uppercase()),
                Some(outil)
            );
        }
        assert_eq!(Outil::de_la_touche('z'), None);
    }

    // --- Le projecteur, la loupe, la bulle (issue #44) ------------------------------------

    fn voile_de(a: &Annotation) -> Couleur {
        match a {
            Annotation::Projecteur { voile, .. } => *voile,
            autre => panic!("pas un projecteur : {autre:?}"),
        }
    }

    /// Un projecteur va en tête — dans l'aperçu comme dans le document : le voile se pose
    /// avant tout le reste, et ce qui était déjà dessiné reste vif. Le second prend le voile
    /// du premier, la taille fût-elle changée : le cœur refuse deux voiles différents. La
    /// taille d'un projecteur choisi change le voile de tous.
    #[test]
    fn les_projecteurs_vont_en_tete_et_partagent_un_voile() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Fleche, p(10.0, 10.0), p(100.0, 10.0));
        e.appuyer(Outil::Projecteur, p(20.0, 20.0), 4.0, &Reglages::default());
        e.glisser(p(120.0, 80.0));
        let (apercu, _) = e.apercu(&Reglages::default());
        assert!(matches!(
            apercu.annotations[0],
            Annotation::Projecteur { .. }
        ));
        assert!(e.relacher(&Reglages::default()));
        assert!(matches!(
            e.document().annotations[..],
            [Annotation::Projecteur { .. }, Annotation::Fleche { .. }]
        ));
        let dense = Reglages {
            taille: Taille::Grande,
            ..Reglages::default()
        };
        tracer_avec(
            &mut e,
            &dense,
            Outil::Projecteur,
            p(200.0, 100.0),
            p(300.0, 200.0),
        );
        let annotations = &e.document().annotations;
        assert_eq!(voile_de(&annotations[0]), voile_de(&annotations[1]));
        assert_eq!(voile_de(&annotations[0]), Reglages::default().voile());
        assert_eq!(e.document().valider(), Ok(()));

        e.selectionner(Some(1));
        assert!(e.dimensionner_selection(&dense));
        let annotations = &e.document().annotations;
        assert_eq!(voile_de(&annotations[0]), dense.voile());
        assert_eq!(voile_de(&annotations[1]), dense.voile());
        assert_eq!(e.document().valider(), Ok(()));
    }

    /// Une loupe naît sur le détail qu'elle agrandit, en pixels entiers ; on la tire
    /// ailleurs, et le détail reste où il est. Sa taille est son grossissement. Près d'un
    /// bord, la lentille naît rentrée dans l'image, où elle n'est pas coupée ; un tracé qui
    /// déborde de l'image est rogné, et la loupe reste lisible par le cœur.
    #[test]
    fn une_loupe_nait_sur_son_detail_et_s_en_detache_en_glissant() {
        let loupe = |e: &Edition, i: usize| match &e.document().annotations[i] {
            Annotation::Loupe {
                zone,
                centre,
                grossissement,
                ..
            } => (*zone, *centre, *grossissement),
            autre => panic!("pas une loupe : {autre:?}"),
        };
        let rect = |x, y, largeur, hauteur| RectPx {
            x,
            y,
            largeur,
            hauteur,
        };
        // Sans lien : reliée, elle naît à côté (`une_loupe_reliee_nait_a_cote_de_son_detail`).
        let sans_lien = Reglages {
            lien_de_loupe: None,
            ..Reglages::default()
        };
        let tracer = |e: &mut Edition, outil, de, vers| tracer_avec(e, &sans_lien, outil, de, vers);
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Loupe, p(100.4, 120.6), p(130.2, 150.0));
        let (zone, centre, grossissement) = loupe(&e, 0);
        assert_eq!(zone, rect(100, 120, 31, 30));
        assert_eq!(centre, p(115.5, 135.0));
        assert_eq!(grossissement, 3);

        e.selectionner(Some(0));
        e.appuyer(Outil::Selection, centre, 4.0, &Reglages::default());
        e.glisser(p(215.5, 185.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(loupe(&e, 0), (zone, p(215.5, 185.0), 3));

        let grande = Reglages {
            taille: Taille::Grande,
            ..Reglages::default()
        };
        assert!(e.dimensionner_selection(&grande));
        assert_eq!(loupe(&e, 0).2, 4);

        // Dans le coin : 90 × 90 pixels de lentille, poussés de 28 vers l'intérieur.
        tracer(&mut e, Outil::Loupe, p(2.0, 2.0), p(32.0, 32.0));
        assert_eq!(loupe(&e, 1), (rect(2, 2, 30, 30), p(45.0, 45.0), 3));
        // Au-delà du bord : la zone rognée, la lentille rentrée.
        tracer(&mut e, Outil::Loupe, p(380.0, 280.0), p(450.0, 350.0));
        assert_eq!(loupe(&e, 2), (rect(380, 280, 20, 20), p(370.0, 270.0), 3));
        assert_eq!(e.document().valider(), Ok(()));
    }

    // --- La mise en page (issues #45 à #49) -------------------------------------------------

    fn rectangle_plein(x: f32, y: f32, largeur: f32, hauteur: f32) -> Annotation {
        Annotation::Rectangle {
            zone: Rect {
                x,
                y,
                largeur,
                hauteur,
            },
            trace: None,
            fond: Some(Couleur::opaque(0, 0, 0)),
            rotation: 0.0,
            ombre: false,
        }
    }

    #[test]
    fn le_groupe_compte_pour_une_boite_et_se_deplace_sans_se_deformer() {
        let mut e = avec(vec![
            rectangle_plein(10., 40., 20., 20.),
            rectangle_plein(40., 60., 10., 10.),
            rectangle_plein(65., 10., 20., 20.),
            rectangle_plein(170., 80., 10., 10.),
        ]);
        e.selectionner(Some(0));
        e.basculer_dans_la_selection(1);
        assert!(e.grouper(true));
        e.selectionner(Some(1));
        assert_eq!(e.selection(), [0, 1]);
        assert!(e.pousser(10., 2.));
        assert_eq!((zone_de(&e, 0).0.x, zone_de(&e, 1).0.x), (20., 50.));
        e.basculer_dans_la_selection(0);
        assert!(e.selection().is_empty());
        e.choisir_objets();
        assert!(e.aligner(Bord::Haut, Reference::Selection));
        assert_eq!((zone_de(&e, 0).0.y, zone_de(&e, 1).0.y), (10., 30.));
        assert!(e.repartir(Axe::Horizontal, None, Reference::Selection));
        assert_eq!(zone_de(&e, 2).0.x, 105.);
        let conserve = e.document().clone();
        assert!(e.annuler());
        assert_eq!(zone_de(&e, 2).0.x, 65.);
        assert!(e.retablir());
        assert_eq!(e.document(), &conserve);
        let mut e = Edition::nouvelle(Document::lire(&conserve.ecrire()).unwrap());
        e.selectionner(Some(0));
        assert_eq!(e.selection(), [0, 1]);
        assert!(e.grouper(false));
        assert!(e.document().objets.is_empty());
        assert_eq!(e.document().version(), 1);
    }

    #[test]
    fn objets_verrouilles_caches_et_masques_ne_sont_pas_des_cibles_du_panneau() {
        use objets::Propriete::*;
        let mut e = avec(vec![
            rectangle_plein(10., 10., 20., 20.),
            rectangle_plein(40., 10., 20., 20.),
        ]);
        assert_eq!(
            e.masquer_les_zones(&[zone(75, 12, 8, 8)], &Reglages::default()),
            1
        );
        e.choisir_objets();
        assert_eq!(e.selection(), [0, 1]);
        assert!(e.grouper(true));
        for modif in [Nom("non".into()), Cache(true), Verrouille(true)] {
            assert!(!e.modifier_objet(2, modif));
        }
        assert!(!e.modifier_objet(1, Nom("a".repeat(97))));
        assert!(e.modifier_objet(0, Verrouille(true)));
        assert!(e.selection().is_empty());
        assert!(!e.modifier_objet(1, Cache(true)));
        assert_eq!(e.toucher(p(17., 17.), 0.), None);
        e.selectionner(Some(1));
        assert!(!e.supprimer_selection());
        assert_eq!(e.document().annotations_visibles().len(), 3);
        assert!(e.modifier_objet(1, Verrouille(false)));
        assert!(e.modifier_objet(1, Cache(true)));
        assert_eq!(e.toucher(p(17., 17.), 0.), None);
        e.choisir_objets();
        assert!(e.selection().is_empty());
        let d = Document::lire(&e.document().ecrire()).unwrap();
        assert_eq!(d.annotations_visibles().as_ref(), &d.annotations[2..]);
        assert!(e.annuler());
        assert_eq!(e.toucher(p(17., 17.), 0.), Some(0));
        assert!(e.retablir());
        assert_eq!(e.document(), &d);
    }

    #[test]
    fn le_rang_change_les_noms_suivent_les_masques_et_les_verrous_restent() {
        use objets::{Plan::*, Propriete::*};
        let mut e = avec(
            (0..5)
                .map(|i| rectangle_plein(10. + 30. * i as f32, 10., 10., 10.))
                .collect(),
        );
        for i in 0..5 {
            assert!(e.modifier_objet(i, Nom(i.to_string())));
        }
        assert!(e.modifier_objet(2, Verrouille(true)));
        e.selectionner(Some(0));
        e.basculer_dans_la_selection(3);
        let noms = |e: &Edition| {
            e.document()
                .objets
                .values()
                .map(|o| o.nom.as_str())
                .collect::<String>()
        };
        assert!(e.ordonner(Monter));
        assert_eq!(noms(&e), "10243");
        assert!(e.ordonner(Descendre));
        assert_eq!(noms(&e), "01234");
        assert!(e.ordonner(Premier));
        assert_eq!(noms(&e), "14203");
        assert_eq!(e.selection(), [3, 4]);
        assert_eq!(zone_de(&e, 3).0.x, 10.);
        assert!(e.ordonner(Dernier));
        assert_eq!(noms(&e), "03214");
        assert!(e.supprimer_selection());
        assert_eq!(noms(&e), "214");
        assert!(e.document().objets[&0].verrouille);
        assert!(tracer(
            &mut e,
            Outil::Projecteur,
            p(120., 60.),
            p(180., 100.)
        ));
        assert_eq!(e.document().objets[&1].nom, "2");
        assert!(!e.document().objets.contains_key(&0));
        assert_eq!(
            Document::lire(&e.document().ecrire()).unwrap(),
            *e.document()
        );
    }

    #[test]
    fn la_correction_de_texte_et_sa_taille_respectent_le_verrou_et_l_historique() {
        use objets::Propriete;
        let modele = Document::lire(include_str!("../../essai/capture.json")).unwrap();
        let mut e = avec(vec![modele.annotations[21].clone()]);
        e.selectionner(Some(0));
        let avant = e.document().clone();
        assert!(!e.corriger_texte(0, "  "));
        assert!(e.corriger_texte(0, "Correction"));
        assert!(e.taille_du_texte_selectionne(2.));
        assert!(e.annuler() && e.annuler());
        assert_eq!(e.document(), &avant);
        assert!(e.modifier_objet(0, Propriete::Verrouille(true)));
        assert!(!e.corriger_texte(0, "Nouvelle correction"));
        e.modifier_texte(0);
        assert!(e.texte_en_cours().is_none());
    }

    fn zone_de(e: &Edition, i: usize) -> (Rect, f32) {
        match &e.document().annotations[i] {
            Annotation::Rectangle { zone, rotation, .. }
            | Annotation::Ellipse { zone, rotation, .. } => (*zone, *rotation),
            autre => panic!("pas un rectangle : {autre:?}"),
        }
    }

    fn avec(annotations: Vec<Annotation>) -> Edition {
        let mut e = Edition::nouvelle(document(400, 300));
        e.document_mut_hors_historique().annotations = annotations;
        e
    }

    /// Une lentille reliée à son détail naît à côté de lui, dans l'image : posée dessus, elle
    /// cacherait le lien. Près du bord droit, elle passe à gauche.
    #[test]
    fn une_loupe_reliee_nait_a_cote_de_son_detail() {
        let mut e = Edition::nouvelle(document(400, 300));
        tracer(&mut e, Outil::Loupe, p(100.0, 120.0), p(130.0, 150.0));
        tracer(&mut e, Outil::Loupe, p(360.0, 120.0), p(390.0, 150.0));
        for (i, a_droite) in [(0, true), (1, false)] {
            let Annotation::Loupe {
                zone,
                centre,
                grossissement,
                lien,
                ..
            } = &e.document().annotations[i]
            else {
                panic!("pas une loupe");
            };
            assert_eq!(*lien, Some(Lien::Net));
            let l = lentille(*zone, *centre, *grossissement);
            let detail = rect_de(zone);
            assert!(
                l.x >= 0.0 && l.y >= 0.0 && l.x + l.largeur <= 400.0 && l.y + l.hauteur <= 300.0
            );
            if a_droite {
                assert!(l.x >= detail.x + detail.largeur, "{l:?} {detail:?}");
            } else {
                assert!(l.x + l.largeur <= detail.x, "{l:?} {detail:?}");
            }
        }
        assert_eq!(e.document().version(), 5);
        assert_eq!(e.document().valider(), Ok(()));
        // Le lien se change, et se retire : la loupe redevient celle de la version 4.
        e.selectionner(Some(0));
        assert!(e.lier_les_loupes(Some(Lien::Eclair)));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Loupe {
                lien: Some(Lien::Eclair),
                ..
            }
        ));
        e.selectionner(None);
        e.tout_choisir();
        assert!(e.lier_les_loupes(None));
        assert_eq!(e.document().version(), 4);
    }

    /// Un rectangle choisi a huit poignées d'étirement et une de rotation. Un coin tiré
    /// l'étire depuis le coin opposé, qui ne bouge pas ; un côté, sur un seul axe. Chaque
    /// geste s'annule.
    #[test]
    fn les_poignees_etirent_un_rectangle_depuis_le_cote_oppose() {
        let mut e = avec(vec![rectangle_plein(10.0, 10.0, 50.0, 30.0)]);
        e.selectionner(Some(0));
        let poignees = e.poignees_choisies(16.0);
        assert_eq!(poignees.len(), 9);
        assert!(poignees.iter().any(|q| q.prise == Prise::Tourner));
        // Le coin bas droit.
        e.appuyer(Outil::Selection, p(60.5, 40.5), 4.0, &Reglages::default());
        e.glisser(p(80.5, 70.5));
        let (apercu, _) = e.apercu(&Reglages::default());
        assert!(matches!(
            apercu.annotations[0],
            Annotation::Rectangle { zone, .. } if zone.largeur == 70.0
        ));
        assert_eq!(zone_de(&e, 0).0.largeur, 50.0, "pas avant le relâché");
        assert!(e.relacher(&Reglages::default()));
        let (zone, _) = zone_de(&e, 0);
        assert_eq!(
            (zone.x, zone.y, zone.largeur, zone.hauteur),
            (10.0, 10.0, 70.0, 60.0)
        );
        // Le côté gauche, tiré au-delà du droit : il ne le traverse pas.
        e.appuyer(Outil::Selection, p(10.0, 40.0), 4.0, &Reglages::default());
        e.glisser(p(200.0, 10.0));
        assert!(e.relacher(&Reglages::default()));
        let (zone, _) = zone_de(&e, 0);
        assert_eq!((zone.x, zone.y, zone.hauteur), (78.0, 10.0, 60.0));
        assert_eq!(zone.largeur, 2.0);
        assert!(e.annuler());
        assert!(e.annuler());
        assert_eq!(zone_de(&e, 0).0.largeur, 50.0);
    }

    /// La poignée de rotation tourne autour du centre ; un rectangle tourné s'étire dans son
    /// propre repère : sa poignée « droite », tournée d'un quart de tour, est en bas.
    #[test]
    fn un_rectangle_tourne_et_s_etire_dans_son_repere() {
        let mut e = avec(vec![rectangle_plein(10.0, 10.0, 50.0, 30.0)]);
        e.selectionner(Some(0));
        // Centre (35, 25) ; la poignée de rotation, 16 pixels au-dessus du haut.
        e.appuyer(Outil::Selection, p(35.0, -6.0), 4.0, &Reglages::default());
        e.glisser(p(66.0, 25.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(
            zone_de(&e, 0),
            (
                Rect {
                    x: 10.0,
                    y: 10.0,
                    largeur: 50.0,
                    hauteur: 30.0
                },
                90.0
            )
        );
        assert_eq!(e.document().version(), 5);
        // Tourné d'un quart, son côté droit est en bas, en (35, 50).
        e.appuyer(Outil::Selection, p(35.0, 50.0), 4.0, &Reglages::default());
        e.glisser(p(35.0, 60.0));
        assert!(e.relacher(&Reglages::default()));
        let (zone, rotation) = zone_de(&e, 0);
        assert_eq!(rotation, 90.0);
        assert_eq!((zone.largeur, zone.hauteur), (60.0, 30.0));
        // Le côté opposé — en haut, à l'écran — n'a pas bougé.
        assert_eq!(zone.centre(), p(35.0, 30.0));
        // L'aimant pose la rotation sur les multiples de 15° qu'elle frôle.
        e.regler_l_aimant(Some(aimant(None)));
        let g = e.gabarit_choisi().unwrap();
        let prise = mise_en_page::point_de_rotation(&g, 16.0);
        e.appuyer(Outil::Selection, prise, 4.0, &Reglages::default());
        // Presque un huitième de tour de plus.
        let c = g.rect.centre();
        e.glisser(prise.tourne(c, 43.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(zone_de(&e, 0).1, 135.0);
        // Il se touche dans son repère : au bout de son grand côté, tourné, à l'écran.
        assert_eq!(e.toucher(p(35.0, 0.0).tourne(c, 45.0), 1.0), Some(0));
    }

    /// Un texte s'agrandit par un coin, lettres comprises, sans que le coin opposé bouge.
    #[test]
    fn un_texte_s_agrandit_par_son_coin() {
        let mut e = Edition::nouvelle(document(400, 300));
        let encadre = Reglages {
            style_de_texte: StyleTexte::Encadre,
            ..Reglages::default()
        };
        e.commencer_texte(p(50.0, 50.0), &encadre, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Ici".into();
        assert_eq!(e.valider_texte(), Ok(true));
        e.selectionner(Some(0));
        let avant = e.gabarit_choisi().unwrap();
        let coin = avant.point(1.0, 1.0);
        e.appuyer(Outil::Selection, coin, 4.0, &Reglages::default());
        e.glisser(p(coin.x + avant.rect.largeur * 0.5, coin.y));
        assert!(e.relacher(&Reglages::default()));
        let apres = e.gabarit_choisi().unwrap();
        let Annotation::Texte { taille, .. } = e.document().annotations[0] else {
            panic!()
        };
        assert!((taille / 24.0 - 1.5).abs() < 0.02, "{taille}");
        let (a, b) = (avant.point(-1.0, -1.0), apres.point(-1.0, -1.0));
        assert!(
            (a.x - b.x).abs() < 0.2 && (a.y - b.y).abs() < 0.2,
            "{a:?} {b:?}"
        );
    }

    /// Plusieurs annotations choisies montrent les poignées de leur gabarit commun, et s'y
    /// étirent ensemble.
    #[test]
    fn un_groupe_s_etire_ensemble() {
        let mut e = avec(vec![
            rectangle_plein(10.0, 10.0, 20.0, 20.0),
            rectangle_plein(50.0, 10.0, 20.0, 20.0),
        ]);
        e.tout_choisir();
        assert_eq!(e.selection(), &[0, 1]);
        assert_eq!(
            e.poignees_choisies(16.0).len(),
            8,
            "pas de rotation pour un groupe"
        );
        // Le côté droit du groupe, de 70 à 130 : il double sa largeur.
        e.appuyer(Outil::Selection, p(70.0, 20.0), 4.0, &Reglages::default());
        e.glisser(p(130.0, 20.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(
            zone_de(&e, 0).0,
            Rect {
                x: 10.0,
                y: 10.0,
                largeur: 40.0,
                hauteur: 20.0
            }
        );
        assert_eq!(
            zone_de(&e, 1).0,
            Rect {
                x: 90.0,
                y: 10.0,
                largeur: 40.0,
                hauteur: 20.0
            }
        );
    }

    /// Maj et clic ajoute une annotation à la sélection, ou l'en retire.
    #[test]
    fn maj_ajoute_a_la_selection_ou_en_retire() {
        let mut e = avec(vec![
            rectangle_plein(10.0, 10.0, 20.0, 20.0),
            rectangle_plein(50.0, 10.0, 20.0, 20.0),
        ]);
        e.appuyer_avec(
            Outil::Selection,
            p(20.0, 20.0),
            2.0,
            &Reglages::default(),
            false,
        );
        e.relacher(&Reglages::default());
        e.appuyer_avec(
            Outil::Selection,
            p(60.0, 20.0),
            2.0,
            &Reglages::default(),
            true,
        );
        e.relacher(&Reglages::default());
        assert_eq!(e.selection(), &[0, 1]);
        e.appuyer_avec(
            Outil::Selection,
            p(20.0, 20.0),
            2.0,
            &Reglages::default(),
            true,
        );
        assert!(!e.relacher(&Reglages::default()));
        assert_eq!(e.selection(), &[1]);
        // Un clic avec Maj, sans glisser, passe par la bascule : elle ajoute, puis retire.
        e.basculer_dans_la_selection(0);
        assert_eq!(e.selection(), &[0, 1]);
        e.basculer_dans_la_selection(1);
        assert_eq!(e.selection(), &[0]);
        e.basculer_dans_la_selection(1);
        assert_eq!(e.selection(), &[0, 1]);
        // Les flèches poussent la sélection, en un geste chacune.
        assert!(e.pousser(1.0, -10.0));
        assert_eq!(
            zone_de(&e, 1).0,
            Rect {
                x: 51.0,
                y: 0.0,
                largeur: 20.0,
                hauteur: 20.0
            }
        );
        assert!(e.annuler());
        assert_eq!(zone_de(&e, 1).0.x, 50.0);
    }

    /// Aligner : sur la sélection, sur l'image, sur le repère le plus proche. Répartir : à
    /// vides égaux entre les extrêmes, d'un bord à l'autre de l'image, ou à un écart donné.
    #[test]
    fn aligner_et_repartir() {
        let trois = || {
            avec(vec![
                rectangle_plein(10.0, 10.0, 20.0, 20.0),
                rectangle_plein(100.0, 40.0, 40.0, 10.0),
                rectangle_plein(50.0, 80.0, 10.0, 30.0),
            ])
        };
        let xs = |e: &Edition| (0..3).map(|i| zone_de(e, i).0.x).collect::<Vec<_>>();
        let mut e = trois();
        e.tout_choisir();
        assert!(e.aligner(Bord::Gauche, Reference::Selection));
        assert_eq!(xs(&e), [10.0, 10.0, 10.0]);
        assert!(!e.aligner(Bord::Gauche, Reference::Selection), "déjà fait");
        assert!(e.aligner(Bord::CentreH, Reference::Image));
        assert_eq!(xs(&e), [190.0, 180.0, 195.0]);
        assert!(e.aligner(Bord::Bas, Reference::Selection));
        assert!((0..3).all(|i| {
            let z = zone_de(&e, i).0;
            z.y + z.hauteur == 110.0
        }));
        // Sans repère, rien ; avec, sur le plus proche.
        assert!(!e.aligner(Bord::Gauche, Reference::Reperes));
        e.document_mut_hors_historique().reperes = Some(Reperes {
            verticaux: vec![5.0, 300.0],
            horizontaux: Vec::new(),
        });
        assert!(e.aligner(Bord::Droite, Reference::Reperes));
        assert!((0..3).all(|i| {
            let z = zone_de(&e, i).0;
            z.x + z.largeur == 300.0
        }));

        // Répartir à vides égaux : les extrêmes restent, le milieu se place.
        let mut e = trois();
        e.tout_choisir();
        assert!(e.repartir(Axe::Horizontal, None, Reference::Selection));
        // De 10 à 140, 70 de largeurs : deux vides de 30 ; celui du milieu passe de 50 à 60.
        assert_eq!(xs(&e), [10.0, 100.0, 60.0]);
        assert!(
            !e.repartir(Axe::Horizontal, None, Reference::Selection),
            "déjà fait"
        );
        let mut e = trois();
        e.tout_choisir();
        assert!(e.repartir(Axe::Horizontal, Some(5.0), Reference::Selection));
        assert_eq!(xs(&e), [10.0, 50.0, 35.0]);
        // D'un bord à l'autre de l'image : quatre vides égaux de (400 − 70) / 4.
        let mut e = trois();
        e.tout_choisir();
        assert!(e.repartir(Axe::Horizontal, None, Reference::Image));
        assert_eq!(xs(&e), [82.5, 277.5, 185.0]);
        // Deux annotations ne se répartissent pas entre elles à vides égaux.
        let mut e = trois();
        e.selectionner(Some(0));
        e.basculer_dans_la_selection(1);
        assert!(!e.repartir(Axe::Vertical, None, Reference::Selection));
    }

    fn aimant(grille: Option<f32>) -> Aimant {
        Aimant {
            grille,
            reperes: true,
            image: true,
            objets: true,
            seuil: 3.0,
        }
    }

    /// Ce qu'on déplace s'aimante à la grille, aux repères, aux autres annotations, et le dit
    /// d'une ligne de rappel ; sans aimant — ⌘ tenu —, il va où va le pointeur.
    #[test]
    fn l_aimant_pose_ce_qu_on_deplace_sur_une_cible() {
        let mut e = avec(vec![
            rectangle_plein(12.0, 100.0, 20.0, 20.0),
            rectangle_plein(200.0, 213.0, 20.0, 20.0),
        ]);
        e.regler_l_aimant(Some(aimant(Some(10.0))));
        e.selectionner(Some(0));
        // De 12 à 27,3 : les bords tombent à 2,7 de la grille ; le gauche se pose sur 30.
        e.appuyer(Outil::Selection, p(20.0, 110.0), 2.0, &Reglages::default());
        e.glisser(p(35.3, 110.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(zone_de(&e, 0).0.x, 30.0);
        // Un repère en x = 150 : le bord droit s'y pose, et une ligne de rappel le montre.
        e.regler_l_aimant(Some(aimant(None)));
        e.document_mut_hors_historique().reperes = Some(Reperes {
            verticaux: vec![150.0],
            horizontaux: Vec::new(),
        });
        // De 30 à 128,2 : le bord droit tombe à 1,8 du repère.
        e.appuyer(Outil::Selection, p(40.0, 110.0), 2.0, &Reglages::default());
        e.glisser(p(138.2, 110.0));
        assert!(
            e.rappels()
                .iter()
                .any(|r| r.verticale && r.position == 150.0)
        );
        assert!(e.relacher(&Reglages::default()));
        assert!(e.rappels().is_empty());
        assert_eq!(zone_de(&e, 0).0.x, 130.0);
        // Le bas d'une autre annotation, en y = 233 : le bas s'y pose.
        e.appuyer(Outil::Selection, p(140.0, 110.0), 2.0, &Reglages::default());
        e.glisser(p(140.0, 221.5));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(zone_de(&e, 0).0.y, 213.0);
        // Sans aimant, au pixel près.
        e.regler_l_aimant(None);
        e.appuyer(Outil::Selection, p(140.0, 220.0), 2.0, &Reglages::default());
        e.glisser(p(141.3, 220.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(zone_de(&e, 0).0.x, 131.3);
    }

    /// Au tracé, seules les zones s'aimantent — rectangle, ellipse, projecteur, loupe. Le
    /// bout d'une flèche désigne ce qui est sous lui : aimanté, il mentirait.
    #[test]
    fn seules_les_zones_s_aimantent_au_trace() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.regler_l_aimant(Some(aimant(Some(10.0))));
        tracer(&mut e, Outil::Rectangle, p(12.0, 13.0), p(57.0, 58.0));
        assert_eq!(
            zone_de(&e, 0).0,
            Rect {
                x: 10.0,
                y: 10.0,
                largeur: 50.0,
                hauteur: 50.0
            }
        );
        tracer(&mut e, Outil::Fleche, p(12.0, 13.0), p(57.0, 58.0));
        assert!(matches!(
            e.document().annotations[1],
            Annotation::Fleche { de, vers, .. } if de == p(12.0, 13.0) && vers == p(57.0, 58.0)
        ));
    }

    /// Un repère se tire d'une règle, se reprend sur l'image, se retire en le rendant à sa
    /// règle ; chaque geste s'annule, et le document le garde (version 5).
    #[test]
    fn les_reperes_se_posent_se_tirent_et_se_retirent() {
        let mut e = Edition::nouvelle(document(400, 300));
        e.commencer_un_repere(true, -8.0);
        e.glisser(p(100.0, -2.0));
        assert_eq!(e.reperes_affiches(), None, "hors de l'image, pas encore");
        e.glisser(p(100.0, 40.4));
        assert_eq!(e.reperes_affiches().unwrap().horizontaux, [40.0]);
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(e.reperes().unwrap().horizontaux, [40.0]);
        assert!(e.est_modifie());
        assert_eq!(e.document().version(), 5);
        assert_eq!(e.repere_sous(p(250.0, 41.0), 2.0), Some((true, 0)));
        // Repris sur l'image, à l'outil de sélection.
        e.appuyer(Outil::Selection, p(250.0, 41.0), 2.0, &Reglages::default());
        e.glisser(p(250.0, 80.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(e.reperes().unwrap().horizontaux, [80.0]);
        // Rendu à sa règle : il s'en va.
        e.appuyer(Outil::Selection, p(250.0, 80.0), 2.0, &Reglages::default());
        e.glisser(p(250.0, -10.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(e.reperes(), None);
        assert_eq!(e.document().version(), 1);
        assert!(e.annuler());
        assert_eq!(e.reperes().unwrap().horizontaux, [80.0]);
        // Le document les écrit et les relit.
        let relu = Document::lire(&e.document().ecrire()).unwrap();
        assert_eq!(relu.reperes, e.document().reperes);
        // Un repère vertical vient de la règle de gauche.
        e.commencer_un_repere(false, -5.0);
        e.glisser(p(120.6, 10.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(e.reperes().unwrap().verticaux, [121.0]);
    }

    /// L'outil bulle : on appuie sur la cible, on relâche où la bulle s'écrit. Elle porte la
    /// forme, la queue, le bord et l'ombre des réglages ; un texte qui perd son fond les perd
    /// aussi, et le document reste valide à chaque pas.
    #[test]
    fn la_bulle_se_tire_de_sa_cible_a_sa_place_et_s_habille() {
        let mut e = Edition::nouvelle(document(400, 300));
        let bd = Reglages {
            forme_de_bulle: FormeDeBulle::Nuage,
            queue: Queue::Pensee,
            bord: true,
            ombre: true,
            alignement: Alignement::Centre,
            ..Reglages::default()
        };
        e.appuyer(Outil::Bulle, p(100.0, 150.0), 4.0, &bd);
        e.glisser(p(200.0, 60.0));
        assert!(!e.relacher(&bd), "rien avant d'avoir écrit");
        e.texte_en_cours_mut().unwrap().contenu = "Pensez-y\nici".into();
        assert_eq!(e.valider_texte(), Ok(true));
        let a = e.document().annotations[0].clone();
        assert!(matches!(
            a,
            Annotation::Texte {
                position,
                pointe: Some(pointe),
                fond: Some(_),
                forme: Some(FormeDeBulle::Nuage),
                queue: Some(Queue::Pensee),
                bord: Some(_),
                ombre: true,
                alignement: Alignement::Centre,
                ..
            } if position == p(200.0, 60.0) && pointe == p(100.0, 150.0)
        ));
        assert_eq!(e.document().version(), 5);
        assert_eq!(e.document().valider(), Ok(()));
        // Un clic, sans glisser, la pose près de sa cible.
        e.commencer_bulle(p(300.0, 250.0), None, &bd);
        e.texte_en_cours_mut().unwrap().contenu = "Là".into();
        assert_eq!(e.valider_texte(), Ok(true));
        e.selectionner(Some(1));
        assert_eq!(
            e.habit_des_textes(),
            Some(Habit {
                forme: FormeDeBulle::Nuage,
                queue: Queue::Pensee,
                bord: true,
                ombre: true,
                alignement: Alignement::Centre,
            })
        );
        // Encadré : plus de pointe, plus de queue ; la forme, le bord et l'ombre restent.
        assert!(e.styler_les_textes(StyleTexte::Encadre));
        assert!(matches!(
            e.document().annotations[1],
            Annotation::Texte {
                pointe: None,
                queue: None,
                forme: Some(FormeDeBulle::Nuage),
                bord: Some(_),
                ombre: true,
                ..
            }
        ));
        assert_eq!(e.document().valider(), Ok(()));
        // Simple : sans fond, la forme et le bord s'en vont avec lui ; l'ombre reste, et tombe
        // sous les lettres — ce que dit la version 7 (ADR 0046).
        assert!(e.styler_les_textes(StyleTexte::Simple));
        assert!(matches!(
            e.document().annotations[1],
            Annotation::Texte {
                fond: None,
                forme: None,
                bord: None,
                ombre: true,
                ..
            }
        ));
        assert_eq!(e.document().version(), 7);
        assert_eq!(e.document().valider(), Ok(()));
        // Les réglages de la barre rhabillent la bulle choisie.
        e.selectionner(Some(0));
        let simple = Reglages {
            forme_de_bulle: FormeDeBulle::Cri,
            queue: Queue::Trait,
            ..Reglages::default()
        };
        assert!(e.habiller_les_bulles(&simple));
        assert!(matches!(
            e.document().annotations[0],
            Annotation::Texte {
                forme: Some(FormeDeBulle::Cri),
                queue: Some(Queue::Trait),
                bord: None,
                ombre: false,
                ..
            }
        ));
        assert!(e.aligner_les_textes(Alignement::Droite));
        assert_eq!(e.document().valider(), Ok(()));
    }

    fn bulle_de(e: &Edition, i: usize) -> (Point, Option<Point>) {
        match &e.document().annotations[i] {
            Annotation::Texte {
                position, pointe, ..
            } => (*position, *pointe),
            autre => panic!("pas un texte : {autre:?}"),
        }
    }

    /// Une bulle pointe là où l'on clique et s'écrit en haut à droite, sans cacher ce
    /// qu'elle désigne. Sa pointe est sa poignée ; déplacée, elle part avec sa pointe. Un
    /// texte qui cesse d'être une bulle perd sa pointe ; qui le devient en reçoit une, sous
    /// lui.
    #[test]
    fn une_bulle_pointe_ou_l_on_clique_et_se_mene_par_sa_pointe() {
        let mut e = Edition::nouvelle(document(400, 300));
        let bulle = Reglages {
            style_de_texte: StyleTexte::Bulle,
            ..Reglages::default()
        };
        e.commencer_texte(p(100.0, 150.0), &bulle, 3.0);
        e.texte_en_cours_mut().unwrap().contenu = "Ici".into();
        assert_eq!(e.valider_texte(), Ok(true));
        let (position, pointe) = bulle_de(&e, 0);
        assert_eq!(pointe, Some(p(100.0, 150.0)));
        assert!(position.x > 100.0 && position.y < 150.0, "{position:?}");
        assert_eq!(e.style_des_textes(), None);
        e.selectionner(Some(0));
        assert_eq!(e.style_des_textes(), Some(StyleTexte::Bulle));
        assert_eq!(e.document().valider(), Ok(()));

        assert_eq!(e.poignee_choisie(), Some((0, p(100.0, 150.0))));
        e.appuyer(Outil::Selection, p(100.0, 150.0), 4.0, &Reglages::default());
        e.glisser(p(60.0, 170.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(bulle_de(&e, 0), (position, Some(p(60.0, 170.0))));

        let dans_le_texte = p(position.x + 6.0, position.y + 6.0);
        e.appuyer(Outil::Selection, dans_le_texte, 4.0, &Reglages::default());
        e.glisser(p(dans_le_texte.x + 10.0, dans_le_texte.y));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(
            bulle_de(&e, 0),
            (p(position.x + 10.0, position.y), Some(p(70.0, 170.0)))
        );

        assert!(e.styler_les_textes(StyleTexte::Encadre));
        assert_eq!(bulle_de(&e, 0).1, None);
        assert!(e.styler_les_textes(StyleTexte::Bulle));
        let boite = e.document().annotations[0].boite().unwrap();
        let (_, pointe) = bulle_de(&e, 0);
        let pointe = pointe.expect("une bulle a une pointe");
        // Sous le fond : la boîte, qui la compte, s'arrête à elle.
        assert_eq!(pointe.y, boite.y + boite.hauteur);
        assert_eq!(e.document().valider(), Ok(()));
    }

    // --- Les tampons (issue #53, ADR 0042) -------------------------------------------------

    fn rect(x: f32, y: f32, largeur: f32, hauteur: f32) -> Rect {
        Rect {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    /// Une image de `l` × `h` pixels, sans densité, en tampon.
    fn tampon_image(l: u32, h: u32) -> Dessin {
        let image = ImageRvba::new(l, h, [30, 60, 90, 255].repeat((l * h) as usize)).unwrap();
        Dessin::Image(ccraft_coeur::ImageDeTampon::depuis_image(&image).unwrap())
    }

    fn avec_tampon(dessin: Dessin) -> Reglages {
        Reglages {
            tampon: Some(dessin),
            ..Reglages::default()
        }
    }

    fn zone_et_opacite(e: &Edition, i: usize) -> (Rect, u8) {
        match &e.document().annotations[i] {
            Annotation::Tampon { zone, opacite, .. } => (*zone, *opacite),
            autre => panic!("pas un tampon : {autre:?}"),
        }
    }

    /// D'un clic, une image se pose à sa taille, centrée sur le clic ; un dessin vectoriel
    /// prend la surface d'un carré de `COTE_DU_TAMPON` points et garde ses proportions.
    /// Sans tampon en main, le clic ne pose rien.
    #[test]
    fn un_clic_appose_le_tampon_a_sa_taille_centre_sur_le_clic() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(!e.apposer(p(200.0, 150.0), &Reglages::default()));
        assert!(e.document().annotations.is_empty());

        assert!(e.apposer(p(200.0, 150.0), &avec_tampon(tampon_image(40, 20))));
        assert_eq!(zone_et_opacite(&e, 0).0, rect(180.0, 140.0, 40.0, 20.0));

        let encreur = ccraft_coeur::encreur("OK", Couleur::opaque(0, 0, 0)).unwrap();
        let (l, h) = Dessin::Vecteur(encreur.clone()).dimensions().unwrap();
        assert!(e.apposer(p(200.0, 150.0), &avec_tampon(Dessin::Vecteur(encreur))));
        let (zone, opacite) = zone_et_opacite(&e, 1);
        assert_eq!(opacite, OPACITE_PLEINE);
        let surface = zone.largeur * zone.hauteur;
        assert!(
            (surface - COTE_DU_TAMPON * COTE_DU_TAMPON).abs() < 40.0,
            "{zone:?}"
        );
        assert!(
            (zone.largeur / zone.hauteur - l / h).abs() < 0.01,
            "{zone:?}"
        );
        assert!((zone.centre().x - 200.0).abs() < 0.1 && (zone.centre().y - 150.0).abs() < 0.1);
        assert_eq!(e.document().valider(), Ok(()));
    }

    /// Une image plus grande que la capture ne la couvre pas : elle se réduit à 60 % de
    /// l'image sur son côté le plus serré, sans se déformer.
    #[test]
    fn un_grand_tampon_se_reduit_a_la_capture() {
        let mut e = Edition::nouvelle(document(100, 50));
        assert!(e.apposer(p(50.0, 25.0), &avec_tampon(tampon_image(400, 100))));
        let (zone, _) = zone_et_opacite(&e, 0);
        assert_eq!((zone.largeur, zone.hauteur), (60.0, 15.0));
    }

    /// Un glissé donne au tampon sa largeur, ou sa hauteur, et l'autre côté suit ses
    /// proportions — dans les quatre sens. Un glissé trop court pose le tampon à sa taille.
    #[test]
    fn un_glisse_garde_les_proportions_du_tampon() {
        let mut e = Edition::nouvelle(document(400, 300));
        let r = avec_tampon(tampon_image(40, 20));
        tracer_avec(&mut e, &r, Outil::Tampon, p(10.0, 10.0), p(110.0, 20.0));
        assert_eq!(zone_et_opacite(&e, 0).0, rect(10.0, 10.0, 100.0, 50.0));
        tracer_avec(&mut e, &r, Outil::Tampon, p(210.0, 210.0), p(200.0, 150.0));
        assert_eq!(zone_et_opacite(&e, 1).0, rect(90.0, 150.0, 120.0, 60.0));
        tracer_avec(&mut e, &r, Outil::Tampon, p(300.0, 100.0), p(301.0, 101.0));
        assert_eq!(zone_et_opacite(&e, 2).0, rect(280.0, 90.0, 40.0, 20.0));
        // Sans tampon en main, le glissé ne trace rien.
        e.appuyer(Outil::Tampon, p(10.0, 10.0), 4.0, &Reglages::default());
        e.glisser(p(80.0, 80.0));
        assert!(!e.relacher(&Reglages::default()));
        assert_eq!(e.document().annotations.len(), 3);
    }

    /// Détourer trace une zone, la rend une seule fois à l'éditeur, et ne change pas le
    /// document — même avec un tampon en main.
    #[test]
    fn le_detourage_trace_une_zone_sans_toucher_au_document() {
        let mut e = Edition::nouvelle(document(400, 300));
        let r = Reglages {
            detourer: true,
            ..avec_tampon(tampon_image(4, 4))
        };
        e.appuyer(Outil::Tampon, p(10.2, 12.0), 4.0, &r);
        e.glisser(p(50.0, 40.0));
        assert!(e.zone_en_cours().is_some(), "le bord de la zone se dessine");
        assert!(!e.relacher(&r));
        assert!(e.document().annotations.is_empty());
        assert!(!e.est_modifie());
        assert_eq!(
            e.prendre_la_zone_a_detourer(),
            Some(RectPx {
                x: 10,
                y: 12,
                largeur: 40,
                hauteur: 28
            })
        );
        assert_eq!(e.prendre_la_zone_a_detourer(), None);
    }

    /// L'opacité se règle sur les tampons choisis, s'annule, et se lit quand ils l'ont tous
    /// la même. Une sélection sans tampon n'en a pas.
    #[test]
    fn l_opacite_se_regle_sur_les_tampons_choisis() {
        let mut e = Edition::nouvelle(document(400, 300));
        let r = avec_tampon(tampon_image(20, 20));
        assert!(e.apposer(p(50.0, 50.0), &r));
        assert!(e.apposer(p(150.0, 50.0), &r));
        assert!(tracer(
            &mut e,
            Outil::Fleche,
            p(4.0, 200.0),
            p(300.0, 200.0)
        ));
        e.selectionner(Some(2));
        assert_eq!(e.opacite_des_tampons(), None);
        assert!(!e.opacifier_les_tampons(50));

        e.selectionner(Some(0));
        e.basculer_dans_la_selection(1);
        assert_eq!(e.opacite_des_tampons(), Some(OPACITE_PLEINE));
        assert!(e.opacifier_les_tampons(50));
        assert_eq!(e.opacite_des_tampons(), Some(50));
        assert_eq!(zone_et_opacite(&e, 1).1, 50);
        assert!(e.annuler());
        assert_eq!(zone_et_opacite(&e, 0).1, OPACITE_PLEINE);
        assert_eq!(e.document().valider(), Ok(()));
    }

    /// Tiré par un coin, un tampon garde ses proportions, le coin opposé immobile ; tiré
    /// par un côté, il s'étire — on peut vouloir l'élargir.
    #[test]
    fn un_tampon_tire_par_un_coin_garde_ses_proportions() {
        let mut e = Edition::nouvelle(document(400, 300));
        assert!(e.apposer(p(140.0, 120.0), &avec_tampon(tampon_image(80, 40))));
        e.selectionner(Some(0));
        let r = Reglages::default();
        e.appuyer(Outil::Selection, p(180.0, 140.0), 4.0, &r);
        e.glisser(p(260.0, 150.0));
        assert!(e.relacher(&r));
        let (zone, _) = zone_et_opacite(&e, 0);
        assert_eq!((zone.x, zone.y), (100.0, 100.0), "{zone:?}");
        assert!((zone.largeur / zone.hauteur - 2.0).abs() < 0.01, "{zone:?}");
        assert!(zone.largeur > 80.0, "{zone:?}");

        let avant = zone;
        e.appuyer(
            Outil::Selection,
            p(avant.x + avant.largeur, avant.y + avant.hauteur / 2.0),
            4.0,
            &r,
        );
        e.glisser(p(
            avant.x + avant.largeur + 30.0,
            avant.y + avant.hauteur / 2.0,
        ));
        assert!(e.relacher(&r));
        let (zone, _) = zone_et_opacite(&e, 0);
        assert_eq!(zone.hauteur, avant.hauteur);
        assert!(
            (zone.largeur - avant.largeur - 30.0).abs() < 0.2,
            "{zone:?}"
        );
    }
}
