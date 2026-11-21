//! La logique de l'éditeur, sans fenêtre ni egui (ADR 0008) : les outils, les gestes qui
//! deviennent des annotations, la sélection, le déplacement, le cadre, l'historique. Tout ici se teste
//! sans écran ; la couche egui ne fait que lui passer des points, en pixels de l'image.

use ccraft_coeur::{
    Annotation, Cadre, Couleur, Document, FormeEtape, GRAIN_MIN_PIXELISATION, GenreMasque, Graisse,
    Origine, Point, PointPx, Rect, RectPx, Silhouette, Trace, ZoneMasque, lentille,
    trace_de_fleche,
};

use crate::langue::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outil {
    Selection,
    Fleche,
    Ligne,
    Rectangle,
    Ellipse,
    Crayon,
    Surligneur,
    Texte,
    Masque,
    /// Pose des étapes numérotées, chacune du numéro qui suit la précédente (issue #17).
    Numero,
    /// Voile l'image hors d'une zone, pour y mener l'œil (issue #44).
    Projecteur,
    /// Agrandit un détail de l'image dans une lentille (issue #44).
    Loupe,
    /// Ne dessine rien sur l'image : il règle ce qui l'entoure (issue #18).
    Cadre,
}

impl Outil {
    pub const TOUS: [Outil; 13] = [
        Outil::Selection,
        Outil::Fleche,
        Outil::Ligne,
        Outil::Rectangle,
        Outil::Ellipse,
        Outil::Crayon,
        Outil::Surligneur,
        Outil::Texte,
        Outil::Masque,
        Outil::Numero,
        Outil::Projecteur,
        Outil::Loupe,
        Outil::Cadre,
    ];

    pub fn nom(self) -> &'static str {
        let o = &tr().outils;
        match self {
            Outil::Selection => o.selection,
            Outil::Fleche => o.fleche,
            Outil::Ligne => o.ligne,
            Outil::Rectangle => o.rectangle,
            Outil::Ellipse => o.ellipse,
            Outil::Crayon => o.crayon,
            Outil::Surligneur => o.surligneur,
            Outil::Texte => o.texte,
            Outil::Masque => o.masque,
            Outil::Numero => o.numero,
            Outil::Projecteur => o.projecteur,
            Outil::Loupe => o.loupe,
            Outil::Cadre => o.cadre,
        }
    }

    /// La touche qui choisit l'outil : une lettre, que les claviers AZERTY et QWERTY
    /// donnent sans touche de modification.
    pub fn touche(self) -> char {
        match self {
            Outil::Selection => 'v',
            Outil::Fleche => 'f',
            Outil::Ligne => 'l',
            Outil::Rectangle => 'r',
            Outil::Ellipse => 'e',
            Outil::Crayon => 'c',
            Outil::Surligneur => 's',
            Outil::Texte => 't',
            Outil::Masque => 'm',
            Outil::Numero => 'n',
            // P comme projecteur — et comme spotlight.
            Outil::Projecteur => 'p',
            // G comme grossir : L est à la ligne, et Z garde le zoom pour plus tard.
            Outil::Loupe => 'g',
            // B comme bordure — et la lettre de l'outil « fond » de CleanShot X.
            Outil::Cadre => 'b',
        }
    }

    pub fn de_la_touche(touche: char) -> Option<Outil> {
        let touche = touche.to_ascii_lowercase();
        Outil::TOUS.into_iter().find(|o| o.touche() == touche)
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
            ..
        } => {
            *taille = reglages.taille_de_texte();
            if contour.is_some() {
                *contour = Some(lisere(*couleur, *taille));
            }
        }
        Annotation::Masque { motif, .. } => match motif {
            GenreMasque::Mosaique { grain, .. } => *grain = reglages.grain_de_mosaique(),
            GenreMasque::Pixelisation { grain } => *grain = reglages.grain_de_pixelisation(),
            GenreMasque::Aplat { .. } => {}
        },
        Annotation::Etape { taille, .. } => *taille = reglages.taille_d_etape(),
        Annotation::Loupe { grossissement, .. } => *grossissement = reglages.grossissement(),
        Annotation::Projecteur { .. } => {}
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
    // La boîte se mesure sans pointe : celle d'un texte encadré, sous laquelle on la pose.
    if style == StyleTexte::Bulle && matches!(annotation, Annotation::Texte { pointe: None, .. }) {
        let boite = annotation.boite();
        if let Annotation::Texte { pointe, taille, .. } = annotation {
            *pointe = boite.map(|b| pointe_sous(b, *taille));
        }
    }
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
fn position_de_bulle(pointe: Point, taille: f32, (largeur, hauteur): (u32, u32)) -> Point {
    let (dx, dy) = (taille * 1.4, taille * 2.6);
    let x = if pointe.x + dx + taille * 6.0 > largeur as f32 {
        pointe.x - dx - taille * 6.0
    } else {
        pointe.x + dx
    };
    let y = if pointe.y - dy < 0.0 {
        pointe.y + taille * 1.6
    } else {
        pointe.y - dy
    };
    au_dixieme(Point::new(x.max(0.0), y.min(hauteur as f32)))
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

/// Ce que l'utilisateur a choisi dans la barre d'outils.
///
/// Les tailles sont en points d'écran ; `echelle` — les pixels de l'image par point —
/// les convertit. Une capture Retina compte deux pixels par point : sans elle, un trait
/// « moyen » y paraîtrait deux fois plus fin que sur une capture ordinaire.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    pub style_de_texte: StyleTexte,
    /// La forme d'un projecteur, et celle d'une loupe (issue #44).
    pub forme_du_projecteur: Silhouette,
    pub forme_de_la_loupe: Silhouette,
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
            style_de_texte: StyleTexte::Contour,
            forme_du_projecteur: Silhouette::Rectangle,
            // Rectangulaire : le détail d'une notice est une ligne, un bouton, un champ —
            // une ellipse aplatie en rognerait les coins.
            forme_de_la_loupe: Silhouette::Rectangle,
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

    fn trait_(&self) -> Trace {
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
    fn taille_d_etape(&self) -> f32 {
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
    /// L'indice du texte qu'il remplace, quand on modifie un texte existant.
    remplace: Option<usize>,
}

impl TexteEnCours {
    /// Sa taille, en pixels de l'image.
    pub fn taille(&self) -> f32 {
        self.taille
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
    annotations: Vec<Annotation>,
    cadre: Option<Cadre>,
    suivant_choisi: Option<u32>,
    origine: Origine,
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
}

impl Edition {
    pub fn nouvelle(document: Document) -> Self {
        let graine = document.annotations.len() as u32 + 1;
        Edition {
            enregistre: Etat {
                annotations: document.annotations.clone(),
                cadre: document.cadre.clone(),
                suivant_choisi: None,
                origine: document.origine.clone(),
            },
            document,
            historique: Historique::default(),
            selection: Vec::new(),
            geste: None,
            texte: None,
            graine,
            suivant_choisi: None,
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

    pub fn est_modifie(&self) -> bool {
        self.document.annotations != self.enregistre.annotations
            || self.document.cadre != self.enregistre.cadre
            || self.document.origine != self.enregistre.origine
    }

    /// Le document devient `assemble` — une capture accolée à celle-ci (ADR 0036) : son
    /// image d'origine et ses annotations. Il s'annule comme une annotation. Ce qui était en
    /// cours — un geste, une sélection — est abandonné : ses indices ne désignent plus rien.
    /// Le texte en saisie doit avoir été validé avant. Rend vrai si le document a changé.
    pub fn assembler(&mut self, assemble: Document) -> bool {
        let avant = self.etat();
        self.document.origine = assemble.origine;
        self.document.annotations = assemble.annotations;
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
            Some(geste) => {
                if let Some(a) = self.annotation_du_geste(geste, reglages) {
                    inserer(&mut apercu.annotations, a);
                }
            }
            None => {}
        }
        if let Some(texte) = &self.texte {
            if let Some(i) = texte.remplace {
                apercu.annotations.remove(i);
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

    /// Le bouton s'enfonce en `point`. `tolerance` : la distance, en pixels de l'image, à
    /// laquelle un clic touche encore une annotation. Un lasso ouvert prend l'appui comme un
    /// sommet, quel que soit l'outil.
    pub fn appuyer(&mut self, outil: Outil, point: Point, tolerance: f32, reglages: &Reglages) {
        let point = au_dixieme(point);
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
        self.geste = match outil {
            Outil::Selection => match self.toucher(point, tolerance) {
                // Saisir une annotation choisie emporte toutes les autres avec elle.
                Some(indice) => {
                    if !self.selection.contains(&indice) {
                        self.selection = vec![indice];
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
                None => {
                    self.selection.clear();
                    Some(zone_commencee(outil, reglages.zone_de_selection, point))
                }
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
            Outil::Numero => {
                self.selection.clear();
                Some(Geste::Pose { centre: point })
            }
            Outil::Fleche
            | Outil::Ligne
            | Outil::Rectangle
            | Outil::Ellipse
            | Outil::Projecteur
            | Outil::Loupe => {
                self.selection.clear();
                Some(Geste::Trace {
                    outil,
                    de: point,
                    vers: point,
                })
            }
        };
    }

    pub fn glisser(&mut self, point: Point) {
        let point = au_dixieme(point);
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
            Some(Geste::Deplacement { actuel, .. } | Geste::Courbure { actuel, .. }) => {
                *actuel = point
            }
            Some(Geste::Pose { centre }) => *centre = point,
            None => {}
        }
    }

    /// Le bouton se relâche. Rend vrai si le document a changé. Un lasso reste ouvert : le
    /// relâché, au bout d'un glissé, y pose un sommet.
    pub fn relacher(&mut self, reglages: &Reglages) -> bool {
        let Some(geste) = self.geste.take() else {
            return false;
        };
        match geste {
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
            outil: Outil::Selection,
            forme,
            points,
            ..
        } = &geste
        {
            self.choisir_dans(*forme, points);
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
        self.modifier(|annotations| inserer(annotations, annotation));
        // La suivante suit celle-ci : le numéro choisi n'a servi qu'une fois.
        if etape {
            self.suivant_choisi = None;
        }
    }

    /// L'étape que poserait un clic en `centre` : le numéro suivant, les réglages. Son centre
    /// reste dans l'image, pour qu'elle ne disparaisse pas au-delà du bord.
    fn etape_en(&self, centre: Point, reglages: &Reglages) -> Annotation {
        let (largeur, hauteur) = self.dimensions();
        Annotation::Etape {
            numero: self.numero_suivant(),
            centre: Point::new(
                centre.x.clamp(0.0, largeur as f32),
                centre.y.clamp(0.0, hauteur as f32),
            ),
            taille: reglages.taille_d_etape(),
            forme: reglages.forme,
            couleur: reglages.couleur,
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
                            }
                        } else {
                            Annotation::Ligne { de, vers, trace }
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
                            }
                        } else {
                            Annotation::Ellipse {
                                zone,
                                trace,
                                fond: None,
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
                        let zone = zone_de_loupe(de, vers, self.dimensions())?;
                        let grossissement = reglages.grossissement();
                        Some(Annotation::Loupe {
                            zone,
                            centre: centre_de_naissance(zone, grossissement, self.dimensions()),
                            grossissement,
                            forme: reglages.forme_de_la_loupe,
                            trace: reglages.trait_de_loupe(),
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
                    }
                })
            }
            Geste::Pose { centre } => Some(self.etape_en(*centre, reglages)),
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
            .find(|(_, a)| touche(a, point, tolerance))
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
        self.selection = indice
            .filter(|i| *i < self.document.annotations.len())
            .into_iter()
            .collect();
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
    }

    pub fn supprimer_selection(&mut self) -> bool {
        let indices = std::mem::take(&mut self.selection);
        if indices.is_empty() {
            return false;
        }
        self.modifier(|annotations| {
            for &i in indices.iter().rev() {
                annotations.remove(i);
            }
        });
        true
    }

    /// Donne la couleur des réglages aux annotations choisies. Rend vrai si l'une a changé.
    pub fn colorer_selection(&mut self, couleur: Couleur) -> bool {
        self.retoucher_selection(|a| match a {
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
            // Le voile n'a pas de couleur à choisir : il assombrit.
            Annotation::Masque { .. } | Annotation::Projecteur { .. } => {}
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
                *milieu = match (courbe, *milieu) {
                    (false, _) => None,
                    (true, Some(m)) => Some(m),
                    (true, None) => Some(milieu_par_defaut(*de, *vers)),
                };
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
        if retouchees == self.document.annotations {
            return false;
        }
        self.modifier(|annotations| *annotations = retouchees);
        true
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
                position_de_bulle(position, taille, self.dimensions()),
                Some(position),
            )
        } else {
            (position, None)
        };
        self.texte = Some(TexteEnCours {
            position,
            contenu: String::new(),
            taille,
            couleur: reglages.couleur,
            style: reglages.style_de_texte,
            pointe,
            remplace: None,
        });
    }

    /// Reprend le texte d'indice `indice` pour le modifier.
    pub fn modifier_texte(&mut self, indice: usize) {
        if let Some(
            annotation @ Annotation::Texte {
                position,
                texte,
                taille,
                couleur,
                pointe,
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
                    self.modifier(|annotations| {
                        annotations.remove(i);
                    });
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
        if self.document.annotations == avant.annotations
            && self.document.cadre == avant.cadre
            && self.document.origine == avant.origine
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
            annotations: self.document.annotations.clone(),
            cadre: self.document.cadre.clone(),
            suivant_choisi: self.suivant_choisi,
            origine: self.document.origine.clone(),
        }
    }

    /// Remet l'état `etat`, et rend celui qu'il remplace.
    fn retrouver(&mut self, etat: Etat) -> Etat {
        Etat {
            annotations: std::mem::replace(&mut self.document.annotations, etat.annotations),
            cadre: std::mem::replace(&mut self.document.cadre, etat.cadre),
            suivant_choisi: std::mem::replace(&mut self.suivant_choisi, etat.suivant_choisi),
            origine: std::mem::replace(&mut self.document.origine, etat.origine),
        }
    }

    fn oublier_le_geste(&mut self) {
        self.selection.clear();
        self.geste = None;
        self.texte = None;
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
        Annotation::Rectangle { zone, .. } => coins(*zone),
        Annotation::Ellipse { zone, .. } => extremites(*zone),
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
        Annotation::Projecteur { zone, .. } => {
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
        Annotation::Ligne { de, vers, trace } => {
            distance_au_segment(p, *de, *vers) <= trace.epaisseur / 2.0 + tolerance
        }
        Annotation::Fleche {
            de,
            vers,
            trace,
            milieu,
            ..
        } => trace_de_fleche(*de, *vers, *milieu)
            .windows(2)
            .any(|s| distance_au_segment(p, s[0], s[1]) <= trace.epaisseur * 2.0 + tolerance),
        Annotation::Crayon { points, trace } | Annotation::Surligneur { points, trace } => points
            .windows(2)
            .any(|s| distance_au_segment(p, s[0], s[1]) <= trace.epaisseur / 2.0 + tolerance),
        Annotation::Rectangle { zone, trace, fond } => {
            let marge = trace.map_or(0.0, |t| t.epaisseur / 2.0) + tolerance;
            let dehors = !dans(p, *zone, marge);
            if fond.is_some() {
                return !dehors;
            }
            !dehors && !dans(p, *zone, -marge)
        }
        Annotation::Ellipse { zone, trace, fond } => {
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
        } => {
            let lentille = lentille(*zone, *centre, *grossissement);
            let marge = trace.epaisseur / 2.0 + tolerance;
            match forme {
                Silhouette::Rectangle => dans(p, lentille, marge),
                Silhouette::Ellipse => ecart_a_l_ellipse(p, lentille) <= marge,
            }
        }
    }
}

/// Ajoute une annotation au document. Un projecteur va en tête : le voile commun se pose à
/// la place du premier, et ce qui vient après lui — les flèches, les bulles — reste vif.
fn inserer(annotations: &mut Vec<Annotation>, annotation: Annotation) {
    if matches!(annotation, Annotation::Projecteur { .. }) {
        annotations.insert(0, annotation);
    } else {
        annotations.push(annotation);
    }
}

/// Le centre d'une lentille qui naît : sur le détail qu'elle agrandit — on la tire ensuite
/// où elle ne cache rien —, mais ramenée dans l'image quand elle y tient : ce qui en
/// déborderait serait coupé.
fn centre_de_naissance(zone: RectPx, grossissement: u32, (largeur, hauteur): (u32, u32)) -> Point {
    let centre = Point::new(
        zone.x as f32 + zone.largeur as f32 / 2.0,
        zone.y as f32 + zone.hauteur as f32 / 2.0,
    );
    let l = lentille(zone, centre, grossissement);
    let rentrer = |debut: f32, cote: f32, limite: f32| {
        if cote > limite {
            0.0
        } else if debut < 0.0 {
            -debut
        } else {
            (limite - debut - cote).min(0.0)
        }
    };
    Point::new(
        centre.x + rentrer(l.x, l.largeur, largeur as f32),
        centre.y + rentrer(l.y, l.hauteur, hauteur as f32),
    )
}

/// La zone d'une loupe tracée de `de` à `vers` : les pixels entiers qu'elle couvre, rognée à
/// l'image. Rien sous deux pixels de côté : une lentille n'agrandit pas un point.
fn zone_de_loupe(de: Point, vers: Point, (largeur, hauteur): (u32, u32)) -> Option<RectPx> {
    let borne = |v: f32, max: u32| (v.max(0.0) as u32).min(max);
    let (x0, x1) = (
        borne(de.x.min(vers.x).floor(), largeur),
        borne(de.x.max(vers.x).ceil(), largeur),
    );
    let (y0, y1) = (
        borne(de.y.min(vers.y).floor(), hauteur),
        borne(de.y.max(vers.y).ceil(), hauteur),
    );
    (x1 - x0 >= 2 && y1 - y0 >= 2).then_some(RectPx {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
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

        // Saisie ailleurs que sur sa poignée, la flèche se déplace, milieu compris.
        e.selectionner(Some(0));
        e.appuyer(Outil::Selection, p(10.0, 100.0), 4.0, &Reglages::default());
        e.glisser(p(15.0, 105.0));
        assert!(e.relacher(&Reglages::default()));
        assert_eq!(milieu_de(&e, 0), Some(p(65.0, 85.0)));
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
            ..reglages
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
}
