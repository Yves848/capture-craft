//! La sélection : une fenêtre par écran, plein cadre, sur l'image figée de cet écran. On y
//! trace une zone, on y choisit une fenêtre ou l'écran ; `Échap` annule, depuis n'importe
//! laquelle.
//!
//! **Neuf modes**, partagés par toutes les fenêtres de sélection (spécification, § 3 et
//! § 6 : un seul raccourci global, le mode se choisit dans la sélection). Une lettre fait
//! passer à chacun, la même ramène à la zone, et la barre des modes la montre sur son
//! bouton (ADR 0046) :
//!
//! - **zone**, par défaut : on trace un rectangle. ⇧ tenue pendant le tracé en fait un carré ;
//!   la barre fixe un rapport — 16:9… — ou une taille en pixels, qu'un clic pose (issue #59) ;
//! - **fenêtre** (issue #9) : la fenêtre sous le pointeur s'éclaire, un clic la prend.
//!   `Espace` y fait passer — le geste de ⇧⌘4 puis Espace sous macOS —, et `W` aussi ; pendant
//!   un tracé ou sur une zone posée, `Espace` tenue la déplace (issue #87) ;
//! - **écran** (issue #59) : l'écran sous le pointeur s'éclaire, un clic le prend, `Entrée`
//!   aussi. `F` y fait passer, comme dans le tout-en-un de CleanShot X ;
//! - **texte** (issue #35) : on trace une zone, qui devient du texte dans le presse-papiers.
//!   `T` y fait passer. ⇧ tenue au moment de lâcher met le texte sur une seule ligne : le
//!   second raccourci de CleanShot X, ici dans le même geste.
//!
//! **GIF** (G) et **vidéo** (V) enregistrent la zone (issue #317, ADR 0086). Elle reste posée au
//! relâché : on la reprend, on règle la cadence et la largeur, ou le son du bureau (S), puis
//! `Entrée` ou *Enregistrer* rend l'écran et commence.
//!
//! En **multizone** (Z), chaque relâchement ajoute une zone. Seule la validation
//! détache le montage, sans titre de fenêtre ni pixels entre les rectangles.
//!
//! **Dans les modes simples, ce que pose la souris part au relâché ; ce que pose le clavier attend `Entrée`**
//! (issue #59, ADR 0046). Un tracé, un clic sur une fenêtre ou sur un écran, une taille
//! imposée se prennent au relâché, comme sous ⇧⌘4. `L` pose la dernière zone capturée, sur
//! l'écran où elle l'a été : elle reste, les flèches la déplacent d'un pixel — de dix avec
//! ⇧ —, et `Entrée` la prend ; un clic dedans aussi, et un glisser dedans la déplace avant de
//! la prendre au relâché. Ses huit poignées l'étirent et la laissent posée (issue #83) : un
//! rapport imposé n'en garde que les coins, une taille imposée aucune. La chaîne garde cette
//! zone, et la contrainte de la barre, le temps que vit l'application.
//!
//! Une **barre des modes**, en haut de l'écran du pointeur ou contre la zone posée, les montre et
//! se clique ; en mode zone, elle porte aussi le menu des proportions. La **consigne** du mode est une pastille
//! en bas, qui s'efface devant le geste. Les deux ont la forme de l'éditeur, sous les trois
//! systèmes (`flottant.rs`, ADR 0058).
//!
//! **La couleur sous le pointeur** (issue #66) : en zone et en texte, une loupe suit le
//! pointeur, et écrit dessous la couleur du pixel qu'elle cerne, `#rrvvbb` — l'écriture des
//! couleurs du document et de la configuration. `C` la copie, comme Snipaste et PixPin :
//! rien ne se capture, la sélection se ferme. Elle se lit dans l'image figée entière, pas
//! dans la texture, que la carte graphique peut avoir reçue réduite. Sans loupe — en mode
//! fenêtre ou écran, sur la barre —, `C` ne fait rien : on ne copie pas une couleur qu'on n'a
//! pas vue.
//!
//! **Plusieurs écrans** (issue #23) : la sélection commence sur l'écran où est le pointeur
//! au moment du raccourci — sa fenêtre prend le clavier, et la barre des modes y paraît
//! dès la première image —, et elle suit le pointeur d'un écran à l'autre. Sous macOS, la
//! fenêtre où il entre passe au premier plan : AppKit ne règle le curseur que dans celle-là,
//! et sans les mouvements du pointeur, que les autres reçoivent par une zone de suivi
//! (`plateforme::poser_au_dessus_de_tout`), l'écran où l'on voulait capturer restait inerte.
//! Ailleurs, le clavier reste à la fenêtre qui l'a : une touche agit donc sur l'état commun,
//! pas sur l'écran qui la reçoit — `Entrée` prend l'écran du pointeur, ou la zone posée là
//! où elle est.
//!
//! Une fenêtre se découpe dans l'image figée de l'écran, comme une zone : ce qu'on voit
//! éclairé est ce qu'on obtient, menus ouverts et fenêtres posées devant compris
//! (ADR 0013). Une zone, comme une fenêtre, s'arrête au bord de l'écran où on la choisit :
//! la composer sur deux écrans de densités différentes demanderait de rééchantillonner l'un
//! des deux, et l'image serait floue d'un côté.
//!
//! Ces fenêtres sont « différées » : eframe les dessine à part, à leurs propres événements.
//! Une fenêtre « immédiate » se dessine dans la passe de la fenêtre principale ; or celle-ci
//! est cachée pendant la capture, et eframe 0.37, quand il la réveille sur une minuterie, ne
//! sait pas y créer de fenêtre fille — il s'arrête net (« the user callback was never
//! called »). Une fenêtre différée est créée ailleurs, là où il a la boucle d'événements.

mod multizone;

use std::collections::{BTreeMap, btree_map::Entry};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ccraft_coeur::{Couleur, ImageRvba, Origine, RectPx};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, Pos2, Rect, Stroke, StrokeKind, TextureOptions,
    Vec2, ViewportBuilder, ViewportId,
};

use crate::apparence;
use crate::capture::geometrie::{
    densite_de_la_capture, deplacer, etirer, fenetre_sous, reduire, selection_en_pixels,
    zone_au_rapport, zone_dans_l_image, zone_de_taille,
};
use crate::capture::nos_fenetres::Ephemere;
use crate::capture::{Ecran, Fenetre, Placement};
use crate::enregistrement::{self, Format};
use crate::flottant::{self, Prise, curseur_de_la_prise, prise_sous};
use crate::icones::{self, Icone};
use crate::langue::tr;
use crate::plateforme;

/// Une fenêtre à l'écran au moment du raccourci, vue depuis un écran figé.
#[derive(Clone, Debug, PartialEq)]
pub struct FenetreVue {
    /// Ce qu'elle occupe dans l'image de l'écran, rogné à ses bords.
    pub zone: RectPx,
    /// Son rang dans la liste des fenêtres de la préparation : d'où vient la provenance.
    pub rang: usize,
    pub application: Option<String>,
}

static OUVERTURES: AtomicU64 = AtomicU64::new(0);

/// Un écran figé : l'écran, son image, les fenêtres qu'il montrait, et ce qu'on y fait.
#[derive(Clone)]
pub struct EcranFige {
    pub ecran: Ecran,
    /// Partagée entre la chaîne, qui y découpe la zone, et la fenêtre qui la montre.
    pub image: Arc<ImageRvba>,
    /// De la plus en avant à la plus en arrière, comme le système les liste.
    pub fenetres: Vec<FenetreVue>,
    /// Ce qui distingue ses fenêtres de celles des autres sélections.
    ouverture: u64,
    texture: Option<egui::TextureHandle>,
    /// Où le bouton a été enfoncé, et sur quoi.
    appui: Option<Appui>,
}

#[derive(Clone, Copy, Debug)]
enum Appui {
    /// Le début d'une zone.
    Zone(Pos2),
    /// Dans la zone posée, qu'on déplace : d'où, où elle était, et si elle reste posée au
    /// relâché — Espace tenu (issue #87) — plutôt que de se prendre.
    Deplacer(Pos2, RectPx, bool),
    /// Sur une poignée de la zone posée, qu'on étire : d'où, où elle était, et par où.
    Etirer(Pos2, RectPx, Prise),
    /// Une taille imposée, qui suit le pointeur jusqu'au relâché.
    Taille,
    /// Sur une fenêtre, par son indice dans [`EcranFige::fenetres`] ; `None` sur le bureau.
    Fenetre(Option<usize>),
    /// Sur l'écran, en mode écran.
    Ecran,
    /// Sur la barre des modes ou sur son menu : ce qui est sous le pointeur, `None` entre
    /// deux.
    Barre(Option<Element>),
}

impl EcranFige {
    /// `fenetres` : celles de tout le système, dans le repère de [`Ecran::cadre`]. Seules
    /// celles qui paraissent sur cet écran sont gardées.
    ///
    /// L'image reçoit la densité de l'écran, que garde toute zone qu'on y découpe : une
    /// capture d'un écran Rétina s'affichera ailleurs à sa taille (ADR 0028).
    pub fn new(ecran: Ecran, image: ImageRvba, fenetres: &[Fenetre]) -> Self {
        let taille = [image.largeur(), image.hauteur()];
        let image = image.avec_densite(densite_de_la_capture(
            taille,
            ecran.cadre,
            ecran.unite_par_point,
            crate::plateforme::PPP_DE_BASE,
        ));
        let vues = match ecran.cadre {
            Some(cadre_ecran) => fenetres
                .iter()
                .enumerate()
                .filter_map(|(rang, f)| {
                    let zone = zone_dans_l_image(f.cadre, taille, cadre_ecran)?;
                    // Une bande de quelques pixels n'est pas une fenêtre qu'on vise.
                    (zone.largeur >= 8 && zone.hauteur >= 8).then(|| FenetreVue {
                        zone,
                        rang,
                        application: f.application.clone(),
                    })
                })
                .collect(),
            None => Vec::new(),
        };
        EcranFige {
            ecran,
            image: Arc::new(image),
            fenetres: vues,
            ouverture: OUVERTURES.fetch_add(1, Ordering::Relaxed),
            texture: None,
            appui: None,
        }
    }

    /// Le sien, jamais celui de la sélection d'avant : eframe garde une fenêtre montrée deux
    /// passes de suite, et le raccourci peut revenir à la passe qui suit la fermeture. Sous
    /// Hyprland, la fenêtre gardée est dans un espace déjà fermé : elle ne paraîtrait plus, et
    /// plus aucune capture ne partirait.
    pub fn identifiant(&self) -> ViewportId {
        ViewportId::from_hash_of(("selection", self.ouverture))
    }

    /// Le titre de la fenêtre : c'est par lui que macOS la retrouve, pour la passer au-dessus
    /// de la barre des menus.
    pub fn titre(&self) -> String {
        Ephemere::Selection.titre(self.ecran.rang)
    }

    pub fn constructeur(&self) -> ViewportBuilder {
        let base = ViewportBuilder::default()
            .with_title(self.titre())
            .with_app_id(plateforme::APPLICATION)
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_has_shadow(false)
            .with_always_on_top();
        match self.ecran.placement {
            Placement::Geometrie { origine, taille } => {
                base.with_position(origine).with_inner_size(taille)
            }
            // Le plein écran se dit aussi à part : sans lui, egui demande pour cette fenêtre une
            // ombre qui la décale d'une ligne sous Windows (issue #84).
            Placement::Moniteur(rang) => base.with_monitor(rang).with_fullscreen(true),
        }
    }

    /// Sa texture, si sa fenêtre l'a déjà montrée.
    pub fn texture(&self) -> Option<egui::TextureHandle> {
        self.texture.clone()
    }

    /// La taille de son image, en pixels.
    fn taille(&self) -> [u32; 2] {
        [self.image.largeur(), self.image.hauteur()]
    }
}

/// Ce qu'on capture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Zone,
    Fenetre,
    /// L'écran entier sous le pointeur (issue #59).
    Ecran,
    Texte,
    Defilement,
    Mesures,
    Multizone,
    /// Enregistrer la zone, en GIF animé ou en vidéo (issue #317).
    Gif,
    Video,
}

impl Mode {
    /// Dans l'ordre de la barre des modes.
    const TOUS: [Mode; 9] = [
        Mode::Zone,
        Mode::Fenetre,
        Mode::Ecran,
        Mode::Texte,
        Mode::Defilement,
        Mode::Mesures,
        Mode::Multizone,
        Mode::Gif,
        Mode::Video,
    ];

    /// Le mode où mène sa touche : y passer, ou, si l'on y est déjà, revenir à la zone.
    fn bascule(self, vers: Mode) -> Mode {
        if self == vers { Mode::Zone } else { vers }
    }

    /// Une zone se trace : en mode zone comme en mode texte.
    fn trace(self) -> bool {
        matches!(
            self,
            Mode::Zone | Mode::Texte | Mode::Defilement | Mode::Mesures | Mode::Gif | Mode::Video
        )
    }

    /// Ce qu'on enregistre dans ce mode. Sa zone reste posée au relâché : on y règle
    /// l'enregistrement, puis on le lance.
    fn format(self) -> Option<Format> {
        match self {
            Mode::Gif => Some(Format::Gif),
            Mode::Video => Some(Format::Mp4),
            _ => None,
        }
    }

    /// La lettre qui y mène, que montre son bouton (ADR 0046) : `F` l'écran, comme chez
    /// CleanShot X ; `W` la fenêtre, qu'`Espace` ouvre aussi ; `T` le texte. La zone n'en a
    /// pas : chaque lettre y ramène.
    fn touche(self) -> Option<Key> {
        match self {
            Mode::Zone => None,
            Mode::Fenetre => Some(Key::W),
            Mode::Ecran => Some(Key::F),
            Mode::Texte => Some(Key::T),
            Mode::Defilement => Some(Key::D),
            Mode::Mesures => Some(Key::M),
            Mode::Multizone => Some(Key::Z),
            Mode::Gif => Some(Key::G),
            Mode::Video => Some(Key::V),
        }
    }
}

/// Ce qui contraint un tracé en mode zone (issue #59) : rien, un rapport largeur sur
/// hauteur, ou une taille en pixels de l'image, qu'un clic pose. Elle se choisit dans la
/// barre, et la chaîne la garde d'une sélection à l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Contrainte {
    #[default]
    Libre,
    Rapport(u32, u32),
    Taille(u32, u32),
}

impl Contrainte {
    /// Ce que le menu des proportions offre, dans son ordre ; la taille se tape dessous.
    const OFFERTES: [Contrainte; 6] = [
        Contrainte::Libre,
        Contrainte::Rapport(1, 1),
        Contrainte::Rapport(4, 3),
        Contrainte::Rapport(3, 2),
        Contrainte::Rapport(16, 10),
        Contrainte::Rapport(16, 9),
    ];

    fn libelle(self) -> String {
        match self {
            Contrainte::Libre => tr().selection.libre.to_owned(),
            Contrainte::Rapport(l, h) => format!("{l}:{h}"),
            Contrainte::Taille(l, h) => format!("{l} × {h}"),
        }
    }
}

/// Ce qui s'est passé dans une fenêtre de sélection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Rien,
    Annulee,
    /// Une zone tracée, en pixels de l'image de l'écran.
    Choisie(RectPx),
    Defilement(RectPx),
    Mesures(RectPx),
    Montage,
    /// Une fenêtre choisie : ce qu'elle occupe dans l'image, et son rang dans la liste des
    /// fenêtres de la préparation.
    Fenetre {
        zone: RectPx,
        rang: usize,
    },
    /// L'écran entier (issue #59).
    Ecran,
    /// Une zone à lire (issue #35), en pixels de l'image de l'écran ; son texte sur une seule
    /// ligne si ⇧ était tenue en lâchant.
    Texte {
        zone: RectPx,
        sur_une_ligne: bool,
    },
    /// La couleur du pixel sous le pointeur, que `C` copie (issue #66) : rien ne se capture.
    Couleur(Couleur),
    /// Une zone à enregistrer, écran revenu (issue #317).
    Enregistrer {
        zone: RectPx,
        format: Format,
    },
}

impl Action {
    /// Une capture : une zone, une fenêtre ou un écran — pas un texte à lire, ni une couleur.
    pub fn capture(&self) -> bool {
        matches!(
            self,
            Action::Choisie(_) | Action::Fenetre { .. } | Action::Ecran | Action::Montage
        )
    }
}

/// Ce que donne une zone prise dans ce mode : une capture, ou du texte à lire.
fn prendre(mode: Mode, zone: RectPx, maj: bool) -> Action {
    if let Some(format) = mode.format() {
        Action::Enregistrer { zone, format }
    } else if mode == Mode::Mesures {
        Action::Mesures(zone)
    } else if mode == Mode::Defilement {
        Action::Defilement(zone)
    } else if mode == Mode::Texte {
        Action::Texte {
            zone,
            sur_une_ligne: maj,
        }
    } else {
        Action::Choisie(zone)
    }
}

/// La dernière zone capturée (issue #59) : de quel écran — son nom, son cadre, la taille de
/// son image —, et où. La chaîne la garde d'une sélection à l'autre, le temps que vit
/// l'application ; `L` la repose sur le même écran.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerniereZone {
    // Réservée au projet de montage. Ne pas copier le titre dans les autres
    // formats qui mémorisent seulement des coordonnées.
    #[serde(skip)]
    pub(crate) fenetre: Option<(String, String)>,
    nom: String,
    cadre: Option<[f64; 4]>,
    image: [u32; 2],
    zone: RectPx,
}

/// D'où viennent les captures de la session, par l'empreinte de leur image d'origine. En
/// mémoire seulement : aucun document ne le garde. `None` : la même image est venue de deux
/// endroits, et rien ne dit duquel vient celle qu'on a.
static PRISES: Mutex<BTreeMap<String, Option<DerniereZone>>> = Mutex::new(BTreeMap::new());

/// Une nouvelle prise demandée d'une capture qu'on a : où elle a été prise, si on le sait, et la
/// taille de son image, qu'un tracé refait à la main rejoint.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reprise {
    pub zone: Option<DerniereZone>,
    pub taille: Option<[u32; 2]>,
}

impl Reprise {
    pub fn de(zone: Option<DerniereZone>, origine: &Origine) -> Reprise {
        Reprise {
            zone,
            taille: Some([origine.largeur, origine.hauteur]),
        }
    }
}

impl DerniereZone {
    /// Retient que la capture de cette image d'origine vient d'ici.
    pub fn retenir(self, origine: &Origine) {
        match verrou(&PRISES).entry(origine.sha256.clone()) {
            Entry::Vacant(place) => {
                place.insert(Some(self));
            }
            Entry::Occupied(mut place) => {
                if place.get().as_ref() != Some(&self) {
                    place.insert(None);
                }
            }
        }
    }

    /// D'où vient la capture de cette image d'origine, si elle a été prise dans cette session.
    pub fn connue(origine: &Origine) -> Option<DerniereZone> {
        verrou(&PRISES).get(&origine.sha256).cloned().flatten()
    }

    pub fn de(fige: &EcranFige, zone: RectPx) -> DerniereZone {
        DerniereZone {
            fenetre: None,
            nom: fige.ecran.nom.clone(),
            cadre: fige.ecran.cadre,
            image: fige.taille(),
            zone,
        }
    }

    /// Une fenêtre identifiée suit son déplacement. Un titre ambigu, une
    /// fenêtre à cheval sur deux écrans ou une autre taille imposent un choix.
    pub(crate) fn retrouver_prise(
        &self,
        ecrans: &[EcranFige],
        fenetres: &[Fenetre],
    ) -> Option<(usize, RectPx, Option<usize>)> {
        let Some((app, titre)) = &self.fenetre else {
            return self.retrouver(ecrans).map(|(i, r)| (i, r, None));
        };
        if app.trim().is_empty() || titre.trim().is_empty() {
            return None;
        }
        let mut candidats = fenetres.iter().enumerate().filter(|(_, f)| {
            f.application.as_ref() == Some(app) && f.titre.as_ref() == Some(titre)
        });
        let (rang, _) = candidats.next()?;
        if candidats.next().is_some() {
            return None;
        }
        let mut vues = ecrans.iter().enumerate().flat_map(|(i, e)| {
            e.fenetres
                .iter()
                .filter(move |v| v.rang == rang)
                .map(move |v| (i, v.zone))
        });
        let (i, r) = vues.next()?;
        (vues.next().is_none() && r.largeur == self.zone.largeur && r.hauteur == self.zone.hauteur)
            .then_some((i, r, Some(rang)))
    }

    /// Ce que devient la dernière zone après cette décision, prise sur ces écrans : une zone
    /// tracée, ou lue, la remplace ; une fenêtre, l'écran entier, une annulation la laissent.
    pub fn apres(
        derniere: Option<DerniereZone>,
        decision: Option<(usize, Action)>,
        ecrans: &[EcranFige],
    ) -> Option<DerniereZone> {
        match decision {
            Some((
                indice,
                Action::Choisie(zone)
                | Action::Texte { zone, .. }
                | Action::Enregistrer { zone, .. },
            )) => ecrans
                .get(indice)
                .map(|fige| DerniereZone::de(fige, zone))
                .or(derniere),
            _ => derniere,
        }
    }

    /// L'indice de son écran parmi `ecrans`, et elle. `None` si cet écran n'est plus là, ou
    /// n'a plus la même taille : reprise ailleurs, la zone ne montrerait plus la même chose.
    pub fn retrouver(&self, ecrans: &[EcranFige]) -> Option<(usize, RectPx)> {
        let z = self.zone;
        if z.largeur == 0
            || z.hauteur == 0
            || z.x.checked_add(z.largeur)? > self.image[0]
            || z.y.checked_add(z.hauteur)? > self.image[1]
        {
            return None;
        }
        let mut correspondances = ecrans.iter().enumerate().filter(|(_, f)| {
            f.ecran.nom == self.nom && f.ecran.cadre == self.cadre && f.taille() == self.image
        });
        let (indice, _) = correspondances.next()?;
        correspondances.next().is_none().then_some((indice, z))
    }
}

/// Ce que les fenêtres de sélection partagent : le mode, l'écran où est le pointeur, ce que
/// la barre a fixé, la zone posée, et la décision que la chaîne attend.
#[derive(Default)]
pub struct Commun {
    multi: multizone::Session,
    pub mode: Mode,
    /// Ce qu'une fenêtre de sélection a décidé, et sur quel écran ; la chaîne le prend.
    pub issue: Option<(usize, Action)>,
    /// La capture décidée l'a été ⌃ ou Ctrl tenue : elle va au presse-papiers seulement, et
    /// ne se range pas (issue #73, ADR 0053). Posé avec [`Commun::issue`], à chaque décision.
    pub presse_papiers: bool,
    /// Ce qui contraint le tracé en mode zone ; la chaîne la reprend d'une sélection à
    /// l'autre.
    pub contrainte: Contrainte,
    /// La taille de l'image qu'on reprend : un tracé qui en est tout près la rejoint.
    pub taille_visee: Option<[u32; 2]>,
    /// La dernière zone capturée, sur l'écran de cet indice : ce que pose `L`.
    pub derniere: Option<(usize, RectPx)>,
    /// La zone posée au clavier, qui attend `Entrée` : sur quel écran, et où.
    posee: Option<(usize, RectPx)>,
    /// `L` alors qu'il n'y a pas de dernière zone : la barre le dit, jusqu'au geste suivant.
    sans_derniere: bool,
    /// Le menu ouvert sous la barre.
    menu_ouvert: Option<Volet>,
    /// Ce qu'on a réglé pour un GIF et pour une vidéo ; la chaîne le reprend d'une sélection à
    /// l'autre.
    pub enregistrement: enregistrement::Preferences,
    /// Le profil n'enregistre pas l'écran : la consigne le dit, et rien ne se lance.
    pub enregistrement_refuse: bool,
    /// La zone posée ne laisse aucune place au panneau de l'enregistrement, qui serait filmé :
    /// Linux n'en exclut aucune fenêtre.
    sans_panneau: bool,
    /// Ce qu'on tape dans les champs de la taille : la largeur, la hauteur.
    saisie: [String; 2],
    /// La taille de l'image de chaque écran : où une zone posée peut aller.
    images: Vec<[u32; 2]>,
    /// L'écran où le pointeur a été vu en dernier — au départ, celui où il était au moment
    /// du raccourci : seul celui-là montre la barre des modes.
    ecran_du_pointeur: usize,
    /// La fenêtre où entre le pointeur passe au premier plan : sous macOS seulement
    /// ([`plateforme::LE_PREMIER_PLAN_SUIT_LE_POINTEUR`]).
    premier_plan_suit_le_pointeur: bool,
    /// Les fenêtres à repeindre quand ce qu'elles montrent change.
    identifiants: Vec<ViewportId>,
}

impl Commun {
    pub fn regler_multizone(&mut self, controle: bool, tampon: crate::configuration::Tampon) {
        self.multi.controle = controle;
        self.multi.tampon = Some(tampon);
    }

    pub fn retour_montage(&mut self, collecte: bool) {
        self.multi.controle = true;
        self.multi.retour = Some(if collecte {
            tr().montage.ajouter
        } else {
            tr().montage.comparer
        });
    }

    pub fn zones_montage(&self) -> Vec<ccraft_coeur::multizone::Zone> {
        self.multi.zones()
    }

    pub fn montage(&mut self) -> Option<ImageRvba> {
        self.multi.sortie.take()
    }

    /// La loupe se montre où une zone se trace. Celle d'un enregistrement une fois posée, on le
    /// règle : la loupe cacherait la barre, qui dit si le son sera pris.
    fn montre_la_loupe(&self, enfoncee: bool) -> bool {
        self.mode.trace() && (enfoncee || self.mode.format().is_none() || self.posee.is_none())
    }

    /// Toutes les fenêtres se repeignent : un écran ne se repeint pas de lui-même quand une
    /// autre fenêtre change ce qu'il montre — la barre, la zone posée.
    fn repeindre_tout(&self, ctx: &egui::Context) {
        for &id in &self.identifiants {
            ctx.request_repaint_of(id);
        }
    }

    fn changer_de_mode(&mut self, ctx: &egui::Context, mode: Mode) {
        self.mode = mode;
        if !mode.trace() {
            self.posee = None;
        }
        self.sans_derniere = false;
        self.fermer_le_menu(ctx);
        self.repeindre_tout(ctx);
    }

    /// Ouvre le menu des proportions, ses champs remplis de la taille imposée, ou à défaut
    /// de celle de la dernière zone.
    fn ouvrir_le_menu(&mut self) {
        self.menu_ouvert = Some(Volet::Proportions);
        let taille = match self.contrainte {
            Contrainte::Taille(l, h) => Some([l, h]),
            _ if self.saisie.iter().all(String::is_empty) => {
                self.derniere.map(|(_, z)| [z.largeur, z.hauteur])
            }
            _ => None,
        };
        if let Some(taille) = taille {
            self.saisie = taille.map(|v| v.to_string());
        }
    }

    fn fermer_le_menu(&mut self, ctx: &egui::Context) {
        if self.menu_ouvert.take().is_some() {
            // Un champ qui garderait le clavier avalerait les lettres de la sélection.
            ctx.memory_mut(|m| (0..2).for_each(|i| m.surrender_focus(id_champ(i))));
        }
    }

    /// Impose la taille tapée, si c'en est une.
    fn imposer(&mut self, ctx: &egui::Context) {
        if let Some([l, h]) = taille_saisie(&self.saisie) {
            self.contrainte = Contrainte::Taille(l, h);
            self.fermer_le_menu(ctx);
            self.repeindre_tout(ctx);
        }
    }

    /// Ce que dit la barre, à droite des modes ; `ctrl` nomme la touche du presse-papiers,
    /// ⌃ sous macOS, Ctrl ailleurs.
    fn consigne(&self, ctrl: &str) -> String {
        let s = &tr().selection;
        if self.mode.format().is_some() && self.enregistrement_refuse {
            s.enregistrement_refuse.to_owned()
        } else if self.sans_derniere {
            s.sans_derniere.to_owned()
        } else if self.posee.is_some() && self.mode.format().is_some() {
            if self.sans_panneau {
                s.consigne_sans_panneau.to_owned()
            } else {
                s.consigne_enregistrer.to_owned()
            }
        } else if self.posee.is_some() && self.mode.trace() {
            s.consigne_posee.to_owned()
        } else {
            match self.mode {
                Mode::Zone if matches!(self.contrainte, Contrainte::Taille(..)) => {
                    (s.consigne_taille)(ctrl)
                }
                Mode::Zone => (s.consigne_zone)(ctrl),
                Mode::Fenetre => (s.consigne_fenetre)(ctrl),
                Mode::Ecran => (s.consigne_ecran)(ctrl),
                Mode::Texte => s.consigne_texte.to_owned(),
                Mode::Defilement => tr().defilement.aide.into(),
                Mode::Mesures => tr().mesures.aide.into(),
                Mode::Multizone => tr().multizone.aide.into(),
                Mode::Gif => s.consigne_gif.to_owned(),
                Mode::Video => s.consigne_video.to_owned(),
            }
        }
    }
}

/// Une taille tapée dans les deux champs : deux nombres entiers, ni l'un ni l'autre nul.
fn taille_saisie(saisie: &[String; 2]) -> Option<[u32; 2]> {
    let l: u32 = saisie[0].parse().ok()?;
    let h: u32 = saisie[1].parse().ok()?;
    (l > 0 && h > 0).then_some([l, h])
}

fn id_champ(i: usize) -> egui::Id {
    egui::Id::unique(("selection-taille", i))
}

/// L'état commun, partagé entre les fenêtres de sélection et la chaîne.
pub type Partage = Arc<Mutex<Commun>>;

/// L'état commun des fenêtres de sélection de ces écrans ; `ecran_du_pointeur` est l'indice
/// de l'écran où était le pointeur au moment du raccourci.
pub fn partage(ecrans: &[EcranFige], ecran_du_pointeur: usize) -> Partage {
    Arc::new(Mutex::new(Commun {
        multi: multizone::Session::nouvelle(ecrans),
        identifiants: ecrans.iter().map(EcranFige::identifiant).collect(),
        images: ecrans.iter().map(EcranFige::taille).collect(),
        ecran_du_pointeur,
        premier_plan_suit_le_pointeur: plateforme::LE_PREMIER_PLAN_SUIT_LE_POINTEUR,
        ..Commun::default()
    }))
}

/// Un verrou, même empoisonné : une fenêtre qui a paniqué ne doit pas bloquer les autres.
pub fn verrou<T>(partage: &Mutex<T>) -> MutexGuard<'_, T> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Montre la fenêtre de sélection de l'écran `indice` pour cette passe. Une décision est
/// rangée dans l'état commun, avec l'écran qu'elle concerne, et la fenêtre principale est
/// réveillée pour la lire.
pub fn montrer(ctx: &egui::Context, indice: usize, fige: &Arc<Mutex<EcranFige>>, commun: &Partage) {
    let (identifiant, constructeur) = {
        let f = verrou(fige);
        (f.identifiant(), f.constructeur())
    };
    let (fige, commun) = (Arc::clone(fige), Arc::clone(commun));
    ctx.show_viewport_deferred(identifiant, constructeur, move |ui, _| {
        let (ecran, action) = vue(ui, indice, &mut verrou(&fige), &commun);
        if !matches!(action, Action::Rien) {
            verrou(&commun).issue.get_or_insert((ecran, action));
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    });
}

/// Ce qui se clique sur la barre des modes et sur son menu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Element {
    Mode(Mode),
    /// Un bouton qui ouvre un menu.
    Menu(Volet),
    Choix(Contrainte),
    /// Les images par seconde d'un GIF, et sa largeur au plus ; `None` : celle de la zone.
    Cadence(u32),
    Largeur(Option<u32>),
    /// Le son du bureau, pris ou non.
    Son,
    /// Commencer l'enregistrement.
    Lancer,
    /// Un des champs de la taille : egui y gère le clic.
    Champ,
    Imposer,
}

/// Un menu de la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Volet {
    Proportions,
    Cadence,
    Largeur,
}

/// Un réglage du mode en cours, après les modes.
struct Reglage {
    element: Element,
    place: Rect,
    libelle: String,
}

/// La barre des modes, telle qu'elle se pose en haut d'un écran ; et en bas, la pastille de
/// la consigne (issue #83, ADR 0058).
struct Barre {
    cadre: Rect,
    modes: [(Mode, Rect); Mode::TOUS.len()],
    compact: bool,
    /// Les proportions en mode zone ; ce qui règle et lance un enregistrement.
    reglages: Vec<Reglage>,
    /// La pastille de la consigne. Elle ne se clique pas : on capture aussi ce qu'elle
    /// couvre, et elle s'efface quand le pointeur s'en approche.
    pastille: Rect,
    consigne: Pos2,
    texte: Arc<egui::Galley>,
}

impl Barre {
    fn place(&self, element: Element) -> Option<Rect> {
        self.reglages
            .iter()
            .find(|r| r.element == element)
            .map(|r| r.place)
    }
}

/// Ce qui règle le mode en cours, et ce que chaque bouton en dit.
fn reglages(c: &Commun) -> Vec<(Element, String)> {
    let s = &tr().selection;
    let mut tous = match c.mode {
        Mode::Zone => vec![(Element::Menu(Volet::Proportions), c.contrainte.libelle())],
        Mode::Gif => vec![
            (
                Element::Menu(Volet::Cadence),
                (s.images_par_seconde)(c.enregistrement.cadence_du_gif),
            ),
            (
                Element::Menu(Volet::Largeur),
                largeur_du_gif(c.enregistrement.largeur_du_gif),
            ),
        ],
        Mode::Video => vec![(
            Element::Son,
            (s.son_du_bureau)(c.enregistrement.son).to_owned(),
        )],
        _ => Vec::new(),
    };
    if c.mode.format().is_some() && c.posee.is_some() && !c.enregistrement_refuse {
        tous.push((Element::Lancer, s.enregistrer.to_owned()));
    }
    tous
}

fn largeur_du_gif(largeur: Option<u32>) -> String {
    let s = &tr().selection;
    largeur.map_or_else(
        || s.largeur_de_la_zone.to_owned(),
        |l| (s.largeur_au_plus)(l),
    )
}

/// L'icône d'un bouton qui bascule, à côté de son nom.
const ICONE_DE_BASCULE: f32 = 20.0;

/// La touche du son, que montre son bouton.
const TOUCHE_DU_SON: Key = Key::S;

fn largeur_du_reglage(ctx: &egui::Context, element: Element, libelle: &str) -> f32 {
    let texte = largeur_texte(ctx, libelle, apparence::mesures().texte);
    match element {
        Element::Lancer => {
            flottant::largeur_du_principal(ctx, libelle, Some(tr().commun.touche_entree))
        }
        Element::Son => {
            // La même largeur, pris ou non : la barre ne bouge pas sous le pointeur.
            let texte = [false, true]
                .map(|pris| (tr().selection.son_du_bureau)(pris))
                .map(|l| largeur_texte(ctx, l, apparence::mesures().texte))
                .into_iter()
                .fold(0.0, f32::max);
            let [avant, entre, apres] = AIR_DU_MODE;
            let touche = flottant::largeur_de_la_touche(ctx, TOUCHE_DU_SON.symbol_or_name());
            avant + ICONE_DE_BASCULE + entre + texte + entre + touche + apres
        }
        _ => 10.0 + texte + 6.0 + 8.0 + 10.0,
    }
}

/// Le haut de la barre. L'encoche d'un MacBook descend à 38 points au plus, au milieu de
/// l'écran : plus haut, elle cacherait des boutons.
pub(crate) const HAUT_DE_LA_BARRE: f32 = 48.0;
/// Ce que la pastille de la consigne laisse sous elle.
pub(crate) const BAS_DE_LA_CONSIGNE: f32 = 42.0;
/// Ce que la barre et la consigne laissent au moins entre elles et chaque bord de l'écran.
const MARGE_BARRE: f32 = 12.0;
/// De combien l'étiquette d'une zone est au-dessus d'elle, ses poignées entre les deux.
const ETIQUETTE_AU_DESSUS: f32 = 38.0;
/// Sur le bouton d'un mode : l'air à ses deux bouts, et entre son icône, son nom et sa touche.
const AIR_DU_MODE: [f32; 3] = [8.0, 7.0, 11.0];
/// La hauteur d'une ligne du menu des proportions.
const LIGNE_MENU: f32 = 26.0;

/// La touche qui fait d'une capture une capture pour le presse-papiers seulement, telle que
/// la nomme le système : ⌃ sous macOS — le geste de ⇧⌘4 —, Ctrl ailleurs.
fn touche_du_presse_papiers(ctx: &egui::Context) -> String {
    ctx.format_modifiers(egui::Modifiers::CTRL)
}

fn libelle(mode: Mode) -> &'static str {
    match mode {
        Mode::Zone => tr().selection.zone,
        Mode::Fenetre => tr().selection.fenetre,
        Mode::Ecran => tr().selection.ecran,
        Mode::Texte => tr().selection.texte,
        Mode::Defilement => tr().defilement.titre,
        Mode::Mesures => tr().mesures.titre,
        Mode::Multizone => tr().multizone.titre,
        Mode::Gif => tr().selection.gif,
        Mode::Video => tr().selection.video,
    }
}

fn largeur_texte(ctx: &egui::Context, texte: &str, taille: f32) -> f32 {
    ctx.fonts_mut(|f| {
        f.layout_no_wrap(
            texte.to_owned(),
            FontId::proportional(taille),
            Color32::WHITE,
        )
        .size()
        .x
    })
}

/// Où se posent la barre des modes et la consigne : en haut et en bas de l'écran, centrées,
/// sous les trois systèmes ; une zone posée en `zone`, la barre se tient contre elle (issue
/// #87).
fn barre(ctx: &egui::Context, cadre: Rect, c: &Commun, zone: Option<Rect>) -> Barre {
    let m = apparence::mesures();
    let [avant, entre, apres] = AIR_DU_MODE;
    let bouton = |mode: Mode| {
        let touche = mode.touche().map_or(0.0, |t| {
            entre + flottant::largeur_de_la_touche(ctx, t.symbol_or_name())
        });
        let nom = largeur_texte(ctx, libelle(mode), m.texte);
        avant + flottant::ICONE + entre + nom + touche + apres
    };
    let reglages: Vec<_> = reglages(c)
        .into_iter()
        .map(|(e, libelle)| (e, largeur_du_reglage(ctx, e, &libelle), libelle))
        .collect();
    // Leur largeur, le filet qui les sépare des modes compris.
    let reserve = reglages
        .iter()
        .map(|(_, l, _)| l + flottant::ECART)
        .sum::<f32>()
        + if reglages.is_empty() {
            0.0
        } else {
            flottant::ENTRE_GROUPES - flottant::ECART
        };
    let modes: f32 = Mode::TOUS.iter().map(|m| bouton(*m)).sum::<f32>()
        + flottant::ECART * (Mode::TOUS.len() - 1) as f32;
    let largeur_complete = modes + reserve + 2.0 * flottant::AIR_DU_PANNEAU;
    let utile = Rect::from_min_max(
        egui::pos2(cadre.left() + MARGE_BARRE, cadre.top() + HAUT_DE_LA_BARRE),
        egui::pos2(cadre.right() - MARGE_BARRE, cadre.bottom() - MARGE_BARRE),
    );
    // Les boutons conservent leur surface de clic. Quand le texte
    // et les touches ne tiennent plus, les icônes passent au premier plan.
    // Les réglages occupent une seconde rangée si nécessaire.
    let compact = largeur_complete > utile.width();
    // Sur l'écran le plus étroit, les modes eux-mêmes passent à la ligne.
    let pas = flottant::COTE + flottant::ECART;
    let place = utile.width() - 2.0 * flottant::AIR_DU_PANNEAU + flottant::ECART;
    let par_rangee = if compact {
        ((place / pas) as usize).clamp(1, Mode::TOUS.len())
    } else {
        Mode::TOUS.len()
    };
    let rangees = Mode::TOUS.len().div_ceil(par_rangee);
    let largeur_modes = if compact {
        par_rangee as f32 * pas - flottant::ECART
    } else {
        modes
    };
    let retour = compact
        && largeur_modes + reserve + 2. * flottant::AIR_DU_PANNEAU > utile.width()
        && !reglages.is_empty();
    let largeur = 2. * flottant::AIR_DU_PANNEAU
        + if retour {
            largeur_modes.max(reserve)
        } else {
            largeur_modes + reserve
        };
    let supplement = (rangees - 1 + usize::from(retour)) as f32 * pas;
    // Au-dessus d'elle, la zone a l'étiquette de sa taille.
    let mut zone = zone.unwrap_or(Rect::NOTHING);
    zone.min.y -= ETIQUETTE_AU_DESSUS - flottant::ECART_DE_LA_ZONE;
    let taille = Vec2::new(largeur, flottant::HAUTEUR_DU_PANNEAU + supplement);
    let cadre_barre = flottant::contre_la_zone(utile, zone, taille);
    let dedans = cadre_barre.shrink(flottant::AIR_DU_PANNEAU);
    let mut x = dedans.left();
    let mut modes = Mode::TOUS.map(|m| (m, Rect::NOTHING));
    for (i, (mode, r)) in modes.iter_mut().enumerate() {
        if i > 0 && i % par_rangee == 0 {
            x = dedans.left();
        }
        let l = if compact {
            flottant::COTE
        } else {
            bouton(*mode)
        };
        let y = dedans.top() + (i / par_rangee) as f32 * pas;
        *r = Rect::from_min_size(egui::pos2(x, y), Vec2::new(l, flottant::COTE));
        x += l + flottant::ECART;
    }
    let mut x = dedans.right() - (reserve - flottant::ENTRE_GROUPES);
    let reglages = reglages
        .into_iter()
        .map(|(element, l, libelle)| {
            let coin = egui::pos2(x, dedans.top() + supplement);
            x += l + flottant::ECART;
            Reglage {
                element,
                place: Rect::from_min_size(coin, Vec2::new(l, flottant::COTE)),
                libelle,
            }
        })
        .collect();
    // Trop longue pour l'écran, la consigne passe à la ligne : elle ne se perd pas.
    const RETRAIT: f32 = 14.0;
    let mut tache = egui::text::LayoutJob::simple(
        c.consigne(&touche_du_presse_papiers(ctx)),
        FontId::proportional(m.texte),
        apparence::jetons().texte,
        (cadre.width() - 2.0 * (MARGE_BARRE + RETRAIT)).max(0.0),
    );
    tache.halign = egui::Align::Center;
    let texte = ctx.fonts_mut(|f| f.layout_job(tache));
    let taille = Vec2::new(
        texte.size().x + 2.0 * RETRAIT,
        (texte.size().y + 14.0).max(flottant::HAUTEUR_PASTILLE),
    );
    let utile = utile.with_max_y(cadre.bottom() - BAS_DE_LA_CONSIGNE);
    let pastille = flottant::place_de_la_pastille(utile, cadre_barre, zone, taille);
    Barre {
        cadre: cadre_barre,
        modes,
        compact,
        reglages,
        consigne: egui::pos2(
            pastille.center().x,
            pastille.center().y - texte.size().y / 2.0,
        ),
        pastille,
        texte,
    }
}

/// Un menu ouvert depuis son bouton : ses choix, celui qui vaut marqué ; et sous les
/// proportions, la taille à taper.
struct Menu {
    cadre: Rect,
    choix: Vec<Choix>,
    taille: Option<Taille>,
}

struct Choix {
    element: Element,
    libelle: String,
    en_cours: bool,
    place: Rect,
}

/// Où se tape une taille.
struct Taille {
    champs: [Rect; 2],
    /// Le signe « × » entre les deux champs.
    fois: Pos2,
    imposer: Rect,
}

/// Ce qu'un menu propose, et ce qui y vaut.
fn choix(volet: Volet, c: &Commun) -> Vec<(Element, String, bool)> {
    match volet {
        Volet::Proportions => Contrainte::OFFERTES
            .map(|k| (Element::Choix(k), k.libelle(), k == c.contrainte))
            .to_vec(),
        Volet::Cadence => enregistrement::CADENCES_DU_GIF
            .map(|n| {
                let texte = (tr().selection.images_par_seconde)(n);
                (
                    Element::Cadence(n),
                    texte,
                    n == c.enregistrement.cadence_du_gif,
                )
            })
            .to_vec(),
        Volet::Largeur => enregistrement::LARGEURS_DU_GIF
            .map(Some)
            .into_iter()
            .chain([None])
            .map(|l| {
                let vaut = l == c.enregistrement.largeur_du_gif;
                (Element::Largeur(l), largeur_du_gif(l), vaut)
            })
            .collect(),
    }
}

/// Où se pose le menu `volet` : sous la barre, aligné sur son bouton ; au-dessus si le bas de
/// `ecran` manque. `None` : la barre n'a pas ce bouton.
fn menu(ctx: &egui::Context, ecran: Rect, barre: &Barre, volet: Volet, c: &Commun) -> Option<Menu> {
    let bouton = barre.place(Element::Menu(volet))?;
    let m = apparence::mesures();
    let choix = choix(volet, c);
    let taille = volet == Volet::Proportions;
    let champ = 64.0;
    let imposer = 10.0 + largeur_texte(ctx, tr().selection.imposer, m.texte) + 10.0;
    let ligne = choix
        .iter()
        .map(|(_, libelle, _)| largeur_texte(ctx, libelle, m.texte) + 28.0)
        .fold(bouton.width() + 8.0, f32::max);
    let largeur = if taille {
        ligne.max(8.0 + champ + 18.0 + champ + 8.0 + imposer + 8.0)
    } else {
        ligne
    };
    let lignes = 4.0 + choix.len() as f32 * LIGNE_MENU;
    let hauteur = lignes + if taille { 9.0 + 26.0 + 8.0 } else { 2.0 };
    let dessous = barre.cadre.bottom() + 8.0;
    let haut = if dessous + hauteur > ecran.bottom() {
        barre.cadre.top() - 8.0 - hauteur
    } else {
        dessous
    };
    let gauche = (bouton.left() - 4.0).min(ecran.right() - largeur);
    let cadre = Rect::from_min_size(egui::pos2(gauche, haut), Vec2::new(largeur, hauteur));
    let choix = choix
        .into_iter()
        .enumerate()
        .map(|(i, (element, libelle, en_cours))| Choix {
            element,
            libelle,
            en_cours,
            place: Rect::from_min_size(
                egui::pos2(
                    cadre.left() + 4.0,
                    cadre.top() + 4.0 + i as f32 * LIGNE_MENU,
                ),
                Vec2::new(largeur - 8.0, LIGNE_MENU - 2.0),
            ),
        })
        .collect();
    let taille = taille.then(|| {
        let y = cadre.top() + lignes + 9.0;
        let champs = [0.0, champ + 18.0].map(|dx| {
            Rect::from_min_size(
                egui::pos2(cadre.left() + 8.0 + dx, y),
                Vec2::new(champ, 26.0),
            )
        });
        Taille {
            fois: egui::pos2(champs[0].right() + 9.0, champs[0].center().y),
            imposer: Rect::from_min_max(
                egui::pos2(champs[1].right() + 8.0, y),
                egui::pos2(cadre.right() - 8.0, y + 26.0),
            ),
            champs,
        }
    });
    Some(Menu {
        cadre,
        choix,
        taille,
    })
}

/// Ce qui se clique sous `p`, sur le menu ouvert puis sur la barre.
fn element_sous(p: Pos2, barre: Option<&Barre>, menu: Option<&Menu>) -> Option<Element> {
    if let Some(m) = menu {
        if let Some(choix) = m.choix.iter().find(|c| c.place.contains(p)) {
            return Some(choix.element);
        }
        if let Some(t) = &m.taille {
            if t.imposer.contains(p) {
                return Some(Element::Imposer);
            }
            if t.champs.iter().any(|r| r.contains(p)) {
                return Some(Element::Champ);
            }
        }
        if m.cadre.contains(p) {
            return None;
        }
    }
    let b = barre?;
    if let Some((m, _)) = b.modes.iter().find(|(_, r)| r.contains(p)) {
        return Some(Element::Mode(*m));
    }
    b.reglages
        .iter()
        .find(|r| r.place.contains(p))
        .map(|r| r.element)
}

/// Ce que la passe lit du clavier et du pointeur.
struct Entree {
    pointeur: Option<Pos2>,
    pressee: bool,
    enfoncee: bool,
    relachee: bool,
    maj: bool,
    /// ⌃ ou Ctrl tenue : maintenant, au relâché du bouton ou avec `Entrée`. La capture que
    /// prend ce geste va au presse-papiers seulement (issue #73).
    ctrl: bool,
    echap: bool,
    /// `Entrée`, et si ⇧ l'accompagnait.
    valider: Option<bool>,
    vers: Option<Mode>,
    /// Espace vient d'être pressée, ou se répète : elle passe à la fenêtre, sauf s'il y a une
    /// zone à déplacer.
    espace: bool,
    /// Espace est tenue : la zone suit le pointeur (issue #87).
    espace_tenue: bool,
    /// De combien le pointeur a bougé depuis la passe d'avant.
    mouvement: Vec2,
    derniere: bool,
    /// `S` : prendre le son du bureau, ou non, en mode vidéo.
    son: bool,
    /// `C` : copier la couleur sous la loupe (issue #66). ⌘C et Ctrl+C arrivent en
    /// `Event::Copy`, pas en touche : seul C copie.
    copier: bool,
    /// Le déplacement que demandent les flèches, en pixels : un par appui, dix avec ⇧ ;
    /// une flèche tenue se répète.
    fleche: [i64; 2],
}

impl Entree {
    /// `clavier` : faux quand un champ de la taille a le clavier — ce qu'on y tape n'est pas
    /// un geste de la sélection.
    fn lire(i: &egui::InputState, clavier: bool) -> Entree {
        let presse = |k: Key| clavier && i.key_pressed(k);
        // ⇧ se lit sur chaque appui, pas sur l'état des touches en fin de passe : une frappe
        // vive, ⇧ comprise, tient dans une seule passe, et ⇧ y est déjà relâchée.
        let mut fleche = [0, 0];
        let mut valider = None;
        // ⌃ se lit de même sur le relâché et sur `Entrée` : c'est leur geste qui compte.
        let mut ctrl = i.modifiers.ctrl;
        for e in &i.events {
            if let egui::Event::PointerButton {
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers,
                ..
            } = e
            {
                ctrl |= modifiers.ctrl;
            }
        }
        for e in i.events.iter().filter(|_| clavier) {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = e
            {
                let pas = if modifiers.shift { 10 } else { 1 };
                match key {
                    Key::ArrowRight => fleche[0] += pas,
                    Key::ArrowLeft => fleche[0] -= pas,
                    Key::ArrowDown => fleche[1] += pas,
                    Key::ArrowUp => fleche[1] -= pas,
                    Key::Enter => {
                        valider = Some(modifiers.shift);
                        ctrl |= modifiers.ctrl;
                    }
                    _ => {}
                }
            }
        }
        let vers = Mode::TOUS
            .into_iter()
            .find(|m| m.touche().is_some_and(presse));
        Entree {
            pointeur: i.pointer.latest_pos(),
            pressee: i.pointer.primary_pressed(),
            enfoncee: i.pointer.primary_down(),
            relachee: i.pointer.primary_released(),
            maj: i.modifiers.shift,
            ctrl,
            echap: presse(Key::Escape),
            valider,
            vers,
            espace: presse(Key::Space),
            espace_tenue: clavier && i.key_down(Key::Space),
            mouvement: i.pointer.delta(),
            derniere: presse(Key::L),
            // Elle bascule : la répétition d'une touche tenue la déferait aussitôt.
            son: clavier
                && i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::Key {
                            key: TOUCHE_DU_SON,
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                }),
            copier: presse(Key::C),
            fleche,
        }
    }
}

/// La texture de l'image figée d'un écran. Une image plus grande que ce que la carte graphique
/// accepte ferait échouer sa création : on montre une réduction. La découpe, elle, se fait
/// toujours dans l'image entière.
pub(crate) fn texture(ctx: &egui::Context, nom: &str, image: &ImageRvba) -> egui::TextureHandle {
    let cote_maximal = ctx.input(|i| i.max_texture_side);
    let reduite;
    let source = if image.largeur().max(image.hauteur()) as usize > cote_maximal {
        reduite = reduire(image, cote_maximal as u32);
        &reduite
    } else {
        image
    };
    ctx.load_texture(
        nom,
        egui::ColorImage::from_rgba_unmultiplied(
            [source.largeur() as usize, source.hauteur() as usize],
            source.octets(),
        ),
        TextureOptions::NEAREST,
    )
}

/// Une fenêtre de sélection : l'image figée de l'écran, plein cadre, la zone, la fenêtre ou
/// l'écran qu'on vise, et la barre des modes. Rend ce qui a été décidé, et l'indice de
/// l'écran que cela concerne : celui de cette fenêtre pour un geste de la souris, celui du
/// pointeur ou de la zone posée pour une touche.
pub fn vue(
    ui: &mut egui::Ui,
    indice: usize,
    fige: &mut EcranFige,
    commun: &Mutex<Commun>,
) -> (usize, Action) {
    let ctx = ui.ctx().clone();
    let cadre = ui.max_rect();

    if fige.texture.is_none() {
        let nom = format!("ecran-{}", fige.ecran.rang);
        fige.texture = Some(texture(&ctx, &nom, &fige.image));
    }

    let taille_image = fige.taille();
    let vue = [cadre.width(), cadre.height()];
    let clavier = ctx.memory(|m| m.focused().is_none());
    let entree = ui.input(|i| Entree::lire(i, clavier));
    let dedans = entree.pointeur.filter(|p| cadre.contains(*p));
    let en_pixels = |a: Pos2, b: Pos2| {
        let (d, f) = (a - cadre.min, b - cadre.min);
        selection_en_pixels([d.x, d.y, f.x, f.y], vue, taille_image)
    };
    let (ex, ey) = (
        taille_image[0] as f32 / vue[0].max(1.0),
        taille_image[1] as f32 / vue[1].max(1.0),
    );
    let vers_image = |p: Pos2| [(p.x - cadre.min.x) * ex, (p.y - cadre.min.y) * ey];
    let vers_vue = |z: RectPx| {
        Rect::from_min_size(
            cadre.min + Vec2::new(z.x as f32 / ex, z.y as f32 / ey),
            Vec2::new(z.largeur as f32 / ex, z.hauteur as f32 / ey),
        )
    };
    let chemin = |depart: Pos2, p: Pos2| {
        let (a, b) = (vers_image(depart), vers_image(p));
        [(b[0] - a[0]).round() as i64, (b[1] - a[1]).round() as i64]
    };
    let deplacee =
        |depart: Pos2, zone: RectPx, p: Pos2| deplacer(zone, chemin(depart, p), taille_image);

    // L'état commun, tenu toute la passe : les fenêtres de sélection se dessinent l'une
    // après l'autre, jamais en même temps.
    let mut c = verrou(commun);
    if dedans.is_some() && c.ecran_du_pointeur != indice {
        c.ecran_du_pointeur = indice;
        // L'écran quitté doit retirer sa barre : il ne se repeint pas de lui-même.
        c.repeindre_tout(&ctx);
    }
    // Le pointeur est sur cet écran : sa fenêtre passe au premier plan, pour le curseur et
    // le clavier.
    if c.premier_plan_suit_le_pointeur
        && dedans.is_some()
        && ctx.input(|i| i.viewport().focused) == Some(false)
    {
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
    let montre_la_barre = c.ecran_du_pointeur == indice;
    if c.mode == Mode::Multizone {
        return multizone::vue(ui, indice, fige, &mut c, &entree);
    }
    // La barre et le menu tels qu'on les voyait : c'est sur eux que tombe un clic. Ils se
    // reposent après les gestes de cette passe, pour être dessinés tels qu'ils sont devenus.
    // Contre une zone posée, la barre serait en travers pendant qu'on la déplace ou qu'on
    // l'étire : elle s'efface le temps du geste.
    let poser = |c: &Commun, appui: Option<Appui>| {
        let posee = c.posee.filter(|(ecran, _)| *ecran == indice);
        let en_travers = matches!(appui, Some(Appui::Deplacer(..) | Appui::Etirer(..)));
        let la_barre = (montre_la_barre && !en_travers)
            .then(|| barre(&ctx, cadre, c, posee.map(|(_, z)| vers_vue(z))));
        let le_menu = la_barre
            .as_ref()
            .zip(c.menu_ouvert)
            .and_then(|(b, volet)| menu(&ctx, cadre, b, volet, c));
        (la_barre, le_menu)
    };
    c.sans_panneau = cfg!(target_os = "linux")
        && c.images.len() == 1
        && c.posee.is_some_and(|(_, z)| {
            enregistrement::commandes::place(cadre, vers_vue(z), false).is_none()
        });
    let (la_barre, le_menu) = poser(&c, fige.appui);
    let element = |p: Pos2| element_sous(p, la_barre.as_ref(), le_menu.as_ref());
    let sur_la_barre = |p: Pos2| {
        la_barre.as_ref().is_some_and(|b| b.cadre.contains(p))
            || le_menu.as_ref().is_some_and(|m| m.cadre.contains(p))
    };
    let fenetre_visee = || {
        let zones: Vec<RectPx> = fige.fenetres.iter().map(|f| f.zone).collect();
        dedans.and_then(|p| fenetre_sous(vers_image(p), &zones))
    };
    // ⇧ fait un carré en mode zone ; en mode texte, elle dit « sur une ligne ».
    let rapport = match (c.mode, c.contrainte) {
        (Mode::Zone, _) if entree.maj => Some([1, 1]),
        (Mode::Zone, Contrainte::Rapport(l, h)) => Some([l, h]),
        _ => None,
    };
    let taille = match (c.mode, c.contrainte) {
        (Mode::Zone, Contrainte::Taille(l, h)) => Some([l, h]),
        _ => None,
    };
    let taille_visee = c.taille_visee;
    let zone_tracee = |debut: Pos2, fin: Pos2| match rapport {
        Some(r) => zone_au_rapport(vers_image(debut), vers_image(fin), r, taille_image),
        None => en_pixels(debut, fin).map(|z| match taille_visee {
            Some(visee) => aimanter(z, visee, [fin.x < debut.x, fin.y < debut.y], taille_image),
            None => z,
        }),
    };
    // La zone posée, étirée par une poignée : un rapport imposé tient, depuis le coin d'en
    // face.
    let etiree = |depart: Pos2, zone: RectPx, prise: Prise, p: Pos2| {
        let de = chemin(depart, p);
        let Some(r) = rapport else {
            return etirer(zone, prise, de, taille_image);
        };
        let (gauche, haut) = (zone.x as f32, zone.y as f32);
        let (droite, bas) = (gauche + zone.largeur as f32, haut + zone.hauteur as f32);
        let axe = |sens: i8, a: f32, b: f32, d: i64| {
            if sens < 0 {
                (b, a + d as f32)
            } else {
                (a, b + d as f32)
            }
        };
        let (x, vers_x) = axe(prise[0], gauche, droite, de[0]);
        let (y, vers_y) = axe(prise[1], haut, bas, de[1]);
        zone_au_rapport([x, y], [vers_x, vers_y], r, taille_image).unwrap_or(zone)
    };
    let fantome = |p: Pos2| taille.and_then(|t| zone_de_taille(vers_image(p), t, taille_image));

    // La loupe se montre, et sa couleur se copie, là où une zone se trace, sur l'écran et
    // hors de la barre et du menu.
    let sous_la_loupe = dedans.filter(|p| c.montre_la_loupe(entree.enfoncee) && !sur_la_barre(*p));

    // Espace tenue pendant le tracé, la zone suit le pointeur sans changer de taille : c'est le
    // geste de ⇧⌘4 sous macOS (issue #87). Son début va avec lui.
    let trace_en_cours = matches!(fige.appui, Some(Appui::Zone(_))) && entree.enfoncee;
    if let Some(Appui::Zone(debut)) = &mut fige.appui
        && entree.espace_tenue
        && !entree.pressee
    {
        *debut += entree.mouvement;
    }
    // Une zone est là, tracée ou posée : Espace la déplace, et ne la fait pas perdre en passant
    // à la fenêtre — W y mène toujours.
    let espace_deplace = trace_en_cours || (c.mode.trace() && c.posee.is_some());
    let vers = (entree.vers).or((entree.espace && !espace_deplace).then_some(Mode::Fenetre));

    let rien = (indice, Action::Rien);
    let mut decision = rien;
    if entree.echap {
        if c.menu_ouvert.is_some() {
            c.fermer_le_menu(&ctx);
            c.repeindre_tout(&ctx);
        } else {
            decision = (indice, Action::Annulee);
        }
    } else if entree.son && c.mode == Mode::Video {
        c.enregistrement.son = !c.enregistrement.son;
        c.repeindre_tout(&ctx);
    } else if entree.copier
        && let Some(p) = sous_la_loupe
    {
        decision = (indice, Action::Couleur(couleur_sous(&fige.image, cadre, p)));
    } else if let Some(vers) = vers {
        fige.appui = None;
        let mode = c.mode.bascule(vers);
        c.changer_de_mode(&ctx, mode);
    } else if entree.derniere {
        fige.appui = None;
        c.fermer_le_menu(&ctx);
        match c.derniere {
            Some(derniere) => {
                c.posee = Some(derniere);
                c.sans_derniere = false;
                if !c.mode.trace() {
                    c.mode = Mode::Zone;
                }
            }
            None => c.sans_derniere = true,
        }
        c.repeindre_tout(&ctx);
    } else {
        if entree.fleche != [0, 0]
            && c.mode.trace()
            && let Some((ecran, zone)) = c.posee
        {
            let image = c.images.get(ecran).copied().unwrap_or(taille_image);
            c.posee = Some((ecran, deplacer(zone, entree.fleche, image)));
            c.repeindre_tout(&ctx);
        }
        if let Some(maj) = entree.valider {
            decision = match (c.mode, c.posee) {
                (mode, Some(_)) if mode.format().is_some() && c.enregistrement_refuse => rien,
                (mode, Some((ecran, zone))) if mode.trace() => {
                    c.posee = None;
                    (ecran, prendre(mode, zone, maj))
                }
                (Mode::Ecran, _) => (c.ecran_du_pointeur, Action::Ecran),
                (Mode::Zone, None) => dedans
                    .and_then(fantome)
                    .map_or(rien, |z| (indice, Action::Choisie(z))),
                _ => rien,
            };
        }
        if entree.pressee {
            fige.appui = match entree.pointeur {
                Some(p) if sur_la_barre(p) => Some(Appui::Barre(element(p))),
                // Un clic hors du menu le ferme, et ne trace rien.
                Some(_) if c.menu_ouvert.is_some() => {
                    c.fermer_le_menu(&ctx);
                    c.repeindre_tout(&ctx);
                    None
                }
                Some(p) if c.mode.trace() => match c.posee {
                    Some((ecran, zone)) if ecran == indice && entree.espace_tenue => {
                        Some(Appui::Deplacer(p, zone, true))
                    }
                    Some((ecran, zone))
                        if ecran == indice
                            && let Some(prise) = prise_sous(
                                p,
                                &poignees(vers_vue(zone), cadre, c.mode, c.contrainte),
                            ) =>
                    {
                        Some(Appui::Etirer(p, zone, prise))
                    }
                    Some((ecran, zone)) if ecran == indice && vers_vue(zone).contains(p) => {
                        // Celle qu'on va enregistrer reste posée : un clic ne la lance pas.
                        Some(Appui::Deplacer(p, zone, c.mode.format().is_some()))
                    }
                    _ => {
                        // Un nouveau tracé remplace la zone posée, sur quelque écran
                        // qu'elle soit.
                        if c.posee.take().is_some() || c.sans_derniere {
                            c.sans_derniere = false;
                            c.repeindre_tout(&ctx);
                        }
                        Some(if taille.is_some() {
                            Appui::Taille
                        } else {
                            Appui::Zone(p)
                        })
                    }
                },
                Some(_) if c.mode == Mode::Fenetre => Some(Appui::Fenetre(fenetre_visee())),
                Some(_) => Some(Appui::Ecran),
                None => None,
            };
        }
        // Pas `else` : un tap du pavé tactile, appui et relâché, peut tenir dans une passe.
        if entree.relachee {
            match (fige.appui.take(), entree.pointeur) {
                (Some(Appui::Barre(Some(choisi))), Some(p)) if element(p) == Some(choisi) => {
                    match choisi {
                        Element::Mode(mode) => {
                            if mode != c.mode {
                                c.changer_de_mode(&ctx, mode);
                            }
                        }
                        Element::Menu(volet) => {
                            let ouvert = c.menu_ouvert == Some(volet);
                            c.fermer_le_menu(&ctx);
                            match volet {
                                _ if ouvert => {}
                                Volet::Proportions => c.ouvrir_le_menu(),
                                _ => c.menu_ouvert = Some(volet),
                            }
                            c.repeindre_tout(&ctx);
                        }
                        Element::Choix(contrainte) => {
                            c.contrainte = contrainte;
                            c.fermer_le_menu(&ctx);
                            c.repeindre_tout(&ctx);
                        }
                        Element::Cadence(cadence) => {
                            c.enregistrement.cadence_du_gif = cadence;
                            c.fermer_le_menu(&ctx);
                            c.repeindre_tout(&ctx);
                        }
                        Element::Largeur(largeur) => {
                            c.enregistrement.largeur_du_gif = largeur;
                            c.fermer_le_menu(&ctx);
                            c.repeindre_tout(&ctx);
                        }
                        Element::Son => {
                            c.enregistrement.son = !c.enregistrement.son;
                            c.repeindre_tout(&ctx);
                        }
                        Element::Lancer => {
                            if let Some((ecran, zone)) = c.posee.take() {
                                decision = (ecran, prendre(c.mode, zone, false));
                            }
                        }
                        Element::Imposer => c.imposer(&ctx),
                        Element::Champ => {}
                    }
                }
                (Some(Appui::Zone(debut)), Some(fin)) => match zone_tracee(debut, fin) {
                    Some(zone) if c.mode.format().is_some() => {
                        c.posee = Some((indice, zone));
                        c.repeindre_tout(&ctx);
                    }
                    Some(zone) => {
                        decision = (indice, prendre(c.mode, zone, entree.maj));
                    }
                    None => {}
                },
                (Some(Appui::Deplacer(depart, zone, true)), Some(p)) => {
                    c.posee = Some((indice, deplacee(depart, zone, p)));
                    c.repeindre_tout(&ctx);
                }
                (Some(Appui::Deplacer(depart, zone, false)), Some(p)) => {
                    c.posee = None;
                    decision = (
                        indice,
                        prendre(c.mode, deplacee(depart, zone, p), entree.maj),
                    );
                }
                // Étirée, elle reste posée : `Entrée`, ou un clic dedans, la prend.
                (Some(Appui::Etirer(depart, zone, prise)), Some(p)) => {
                    c.posee = Some((indice, etiree(depart, zone, prise, p)));
                    c.repeindre_tout(&ctx);
                }
                (Some(Appui::Taille), Some(p)) => {
                    if let Some(zone) = fantome(p) {
                        decision = (indice, Action::Choisie(zone));
                    }
                }
                // Un clic, pas un glisser d'une fenêtre à l'autre.
                (Some(Appui::Fenetre(Some(appuyee))), Some(_))
                    if fenetre_visee() == Some(appuyee) =>
                {
                    let f = &fige.fenetres[appuyee];
                    decision = (
                        indice,
                        Action::Fenetre {
                            zone: f.zone,
                            rang: f.rang,
                        },
                    );
                }
                (Some(Appui::Ecran), Some(p)) if cadre.contains(p) => {
                    decision = (indice, Action::Ecran);
                }
                _ => {}
            }
        }
    }

    // Une capture décidée ⌃ tenue va au presse-papiers seulement ; toute autre décision —
    // un texte, une couleur, une annulation — efface ce que la précédente avait dit.
    if decision.1 != Action::Rien {
        c.presse_papiers = entree.ctrl && decision.1.capture();
    }

    let (la_barre, le_menu) = poser(&c, fige.appui);
    let sur_la_barre = |p: Pos2| {
        la_barre.as_ref().is_some_and(|b| b.cadre.contains(p))
            || le_menu.as_ref().is_some_and(|m| m.cadre.contains(p))
    };
    // Ce qui cerne la zone est de l'accent du système (ADR 0065).
    let accent = apparence::accent();
    // Ce que dit l'étiquette de ce qu'on vise quand ⌃ est tenue : la capture n'ira qu'au
    // presse-papiers. Le mode texte va déjà au presse-papiers, sans capture : rien à dire.
    let pour_le_presse_papiers = |texte: String| {
        let capture = !c.mode.trace() || c.mode == Mode::Zone;
        if entree.ctrl && capture {
            format!(
                "{texte}{}{}",
                tr().commun.separateur,
                tr().selection.presse_papiers_seulement
            )
        } else {
            texte
        }
    };
    let peintre = ui.painter().clone();
    let voile_leger = Color32::from_black_alpha(36);
    let voile = Color32::from_black_alpha(143);
    let trait_clair = Stroke::new(1.0, Color32::WHITE);
    let hors_de = |zone: Rect, couleur: Color32| {
        for bande in [
            Rect::from_min_max(cadre.min, Pos2::new(cadre.max.x, zone.min.y)),
            Rect::from_min_max(Pos2::new(cadre.min.x, zone.max.y), cadre.max),
            Rect::from_min_max(
                Pos2::new(cadre.min.x, zone.min.y),
                Pos2::new(zone.min.x, zone.max.y),
            ),
            Rect::from_min_max(
                Pos2::new(zone.max.x, zone.min.y),
                Pos2::new(cadre.max.x, zone.max.y),
            ),
        ] {
            peintre.rect_filled(bande, 0.0, couleur);
        }
    };
    let pointeur_libre = dedans.filter(|p| !sur_la_barre(*p));
    // La zone posée, si elle est sur cet écran et qu'on ne vient pas de la prendre.
    let ici = c
        .posee
        .filter(|(ecran, _)| *ecran == indice)
        .map(|(_, z)| z);
    if let Some(texture) = &fige.texture {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        peintre.image(texture.id(), cadre, tout, Color32::WHITE);

        match c.mode {
            _ if c.mode.trace() => {
                // Ce qu'on montre : le tracé en cours, la zone posée qu'on déplace ou qui
                // attend, ou la taille imposée sous le pointeur ; et si elle attend.
                let (montree, posee) = match (fige.appui, entree.pointeur, entree.enfoncee) {
                    (Some(Appui::Zone(debut)), Some(fin), true) => (zone_tracee(debut, fin), false),
                    (Some(Appui::Deplacer(depart, zone, _)), Some(p), true) => {
                        (Some(deplacee(depart, zone, p)), true)
                    }
                    (Some(Appui::Etirer(depart, zone, prise)), Some(p), true) => {
                        (Some(etiree(depart, zone, prise, p)), true)
                    }
                    _ => match ici {
                        Some(zone) => (Some(zone), true),
                        None => (pointeur_libre.and_then(fantome), false),
                    },
                };
                match montree {
                    Some(z) => {
                        let zone = vers_vue(z).intersect(cadre);
                        hors_de(zone, voile);
                        flottant::cerner(&peintre, zone, accent, true);
                        if posee {
                            for (centre, _) in poignees(zone, cadre, c.mode, c.contrainte) {
                                flottant::poignee(&peintre, centre, flottant::POIGNEE, accent);
                            }
                        }
                        let mut texte = format!("{} × {}", z.largeur, z.hauteur);
                        // Une taille imposée que l'écran ne contient pas : on le dit, plutôt
                        // que de prendre en silence une image plus petite que demandée.
                        if let Some([l, h]) = taille.filter(|_| !posee)
                            && (z.largeur < l || z.hauteur < h)
                        {
                            texte = format!(
                                "{texte}{}{}",
                                tr().commun.separateur,
                                (tr().selection.taille_rognee)(l, h)
                            );
                        }
                        etiquette_au_dessus(&peintre, cadre, zone, &pour_le_presse_papiers(texte));
                    }
                    None => {
                        peintre.rect_filled(cadre, 0.0, voile_leger);
                        if let Some(p) = pointeur_libre {
                            peintre.hline(cadre.x_range(), p.y, trait_clair);
                            peintre.vline(p.x, cadre.y_range(), trait_clair);
                        }
                    }
                }
            }
            Mode::Fenetre => match fenetre_visee().filter(|_| pointeur_libre.is_some()) {
                Some(i) => {
                    let f = &fige.fenetres[i];
                    let zone = vers_vue(f.zone).intersect(cadre);
                    hors_de(zone, voile);
                    peintre.rect_filled(zone, 0.0, accent.gamma_multiply(0.22));
                    peintre.rect_stroke(zone, 0.0, Stroke::new(2.0, accent), StrokeKind::Inside);
                    let dimensions = format!("{} × {}", f.zone.largeur, f.zone.hauteur);
                    let texte = match &f.application {
                        Some(a) => format!("{a} · {dimensions}"),
                        None => dimensions,
                    };
                    etiquette_au_dessus(&peintre, cadre, zone, &pour_le_presse_papiers(texte));
                }
                None => {
                    peintre.rect_filled(cadre, 0.0, voile_leger);
                }
            },
            // L'écran sous le pointeur s'éclaire tout entier, comme une fenêtre.
            _ => match pointeur_libre {
                Some(_) => {
                    peintre.rect_filled(cadre, 0.0, accent.gamma_multiply(0.18));
                    peintre.rect_stroke(cadre, 0.0, Stroke::new(3.0, accent), StrokeKind::Inside);
                    etiquette(
                        &peintre,
                        cadre.left_top() + Vec2::new(16.0, 16.0),
                        &pour_le_presse_papiers(format!(
                            "{} · {} × {}",
                            fige.ecran.nom, taille_image[0], taille_image[1]
                        )),
                    );
                }
                None => {
                    peintre.rect_filled(cadre, 0.0, voile_leger);
                }
            },
        }
    }
    if let Some(b) = &la_barre {
        dessiner_la_barre(ui, b, &c, entree.pointeur);
        // La consigne se lit avant le geste : pendant, et sous le pointeur, elle laisse voir
        // l'écran qu'elle couvre.
        let au_travail = entree.enfoncee
            || entree
                .pointeur
                .is_some_and(|p| b.pastille.expand(24.0).contains(p));
        if !au_travail && c.mode != Mode::Multizone {
            let t = flottant::pastille_sur_l_ecran();
            flottant::poser(&peintre, b.pastille, flottant::ARRONDI_PASTILLE, &t);
            peintre.galley(b.consigne, Arc::clone(&b.texte), t.encre);
        }
    }
    // Par-dessus la barre : sa couleur ne s'y cache pas quand le pointeur est juste au-dessus
    // d'elle (issue #66). Sous le menu des proportions, qu'elle ne doit pas masquer. Sur la
    // barre et sur le menu, il n'y a pas de loupe.
    if let (Some(texture), Some(p)) = (
        &fige.texture,
        pointeur_libre.filter(|_| c.montre_la_loupe(entree.enfoncee)),
    ) {
        let couleur = couleur_sous(&fige.image, cadre, p);
        loupe(&peintre, texture.id(), cadre, p, taille_image, couleur);
    }
    if let Some(m) = &le_menu {
        let imposee = matches!(c.contrainte, Contrainte::Taille(..));
        if dessiner_le_menu(ui, m, imposee, &mut c.saisie, entree.pointeur) {
            c.imposer(&ctx);
        }
    }
    // Sur le menu, ses champs règlent eux-mêmes le curseur.
    let sur_le_menu = entree
        .pointeur
        .is_some_and(|p| le_menu.as_ref().is_some_and(|m| m.cadre.contains(p)));
    if !sur_le_menu {
        let prise_visee = |p: Pos2| match fige.appui {
            Some(Appui::Etirer(_, _, prise)) => Some(prise),
            Some(_) => None,
            None => ici
                .filter(|_| c.mode.trace())
                .and_then(|z| prise_sous(p, &poignees(vers_vue(z), cadre, c.mode, c.contrainte))),
        };
        let sur_la_posee = |p: Pos2| ici.is_some_and(|z| vers_vue(z).contains(p));
        ctx.set_cursor_icon(match (c.mode, pointeur_libre) {
            (_, None) => CursorIcon::Default,
            (_, Some(_)) if matches!(fige.appui, Some(Appui::Deplacer(..))) => CursorIcon::Grabbing,
            (_, Some(p))
                if !entree.espace_tenue
                    && let Some(prise) = prise_visee(p) =>
            {
                curseur_de_la_prise(prise)
            }
            (mode, Some(p))
                if mode.trace() && (sur_la_posee(p) || (ici.is_some() && entree.espace_tenue)) =>
            {
                CursorIcon::Grab
            }
            (Mode::Texte, Some(_)) => CursorIcon::Text,
            (Mode::Fenetre | Mode::Ecran, Some(_)) => CursorIcon::PointingHand,
            (_, Some(_)) => CursorIcon::Crosshair,
        });
    }
    decision
}

/// Les poignées de la zone posée, ramenées dans l'écran quand elle en touche le bord. Un
/// rapport imposé ne laisse que les coins ; une taille imposée, aucune.
fn poignees(zone: Rect, cadre: Rect, mode: Mode, contrainte: Contrainte) -> Vec<(Pos2, Prise)> {
    let coins_seuls = match (mode, contrainte) {
        (Mode::Zone, Contrainte::Taille(..)) => return Vec::new(),
        (Mode::Zone, Contrainte::Rapport(..)) => true,
        _ => false,
    };
    flottant::ramener(flottant::poignees(zone, coins_seuls), cadre)
}

/// À combien de pixels de la taille visée un tracé la rejoint.
const AIMANT: u32 = 10;

/// Reprise à la main, une zone d'un pixel de trop ne se compare plus à la première : tout près
/// de la taille visée, le tracé la prend. `vers` : il va vers la gauche, vers le haut ; le coin
/// d'où il part ne bouge pas.
fn aimanter(zone: RectPx, visee: [u32; 2], vers: [bool; 2], image: [u32; 2]) -> RectPx {
    let coin = [zone.x, zone.y];
    let cotes = [zone.largeur, zone.hauteur];
    let mut place = coin;
    for i in 0..2 {
        if cotes[i].abs_diff(visee[i]) > AIMANT {
            return zone;
        }
        if vers[i] {
            let Some(debut) = (coin[i] + cotes[i]).checked_sub(visee[i]) else {
                return zone;
            };
            place[i] = debut;
        }
        if place[i] + visee[i] > image[i] {
            return zone;
        }
    }
    RectPx {
        x: place[0],
        y: place[1],
        largeur: visee[0],
        hauteur: visee[1],
    }
}

/// Une étiquette posée au-dessus du coin haut-gauche de `zone`, ou dedans s'il n'y a pas la
/// place.
fn etiquette_au_dessus(peintre: &egui::Painter, cadre: Rect, zone: Rect, texte: &str) {
    // Au-dessus des poignées de la zone posée.
    let au_dessus = zone.left_top() + Vec2::new(0.0, -ETIQUETTE_AU_DESSUS);
    let position = if au_dessus.y < cadre.top() + 4.0 {
        zone.left_top() + Vec2::new(6.0, 6.0)
    } else {
        au_dessus
    };
    etiquette(peintre, position, texte);
}

fn etiquette(peintre: &egui::Painter, position: Pos2, texte: &str) {
    let galee =
        peintre.layout_no_wrap(texte.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let fond = Rect::from_min_size(position, galee.size()).expand2(Vec2::new(8.0, 4.0));
    peintre.rect_filled(fond, 6.0, Color32::from_black_alpha(200));
    peintre.galley(position, galee, Color32::WHITE);
}

/// La barre des modes, sur son panneau : un bouton par mode, son icône, son nom et la touche qui
/// y mène, celui du mode en cours plein ; puis ce qui règle ce mode.
fn dessiner_la_barre(ui: &egui::Ui, b: &Barre, c: &Commun, pointeur: Option<Pos2>) {
    let mode = c.mode;
    let ctx = ui.ctx();
    let peintre = ui.painter();
    let m = apparence::mesures();
    let survol_anime = |cle: &str, r: Rect| {
        let survole = pointeur.is_some_and(|p| r.contains(p));
        let t = ctx.animate_bool_with_time(
            egui::Id::unique(("barre-des-modes", cle)),
            survole,
            apparence::duree(0.18),
        );
        crate::composants::relancer(ctx, survole, t);
        t
    };
    let fond = |r: Rect, choisi: bool, survol: f32| {
        let etat = flottant::Etat {
            choisi,
            survol,
            ..Default::default()
        };
        let t = flottant::teinte(etat);
        flottant::poser(peintre, r, flottant::ARRONDI, &t);
        t
    };
    flottant::poser_le_panneau(peintre, b.cadre, flottant::ARRONDI_DU_PANNEAU, true);
    let [avant, entre, _] = AIR_DU_MODE;
    for &(mode_ici, r) in &b.modes {
        let survol = survol_anime(libelle(mode_ici), r);
        let icone = match mode_ici {
            Mode::Zone => Icone::Viseur,
            Mode::Fenetre => Icone::Fenetre,
            Mode::Ecran => Icone::Ecran,
            Mode::Texte => Icone::Texte,
            Mode::Defilement => Icone::Images,
            Mode::Mesures => Icone::Regles,
            Mode::Multizone => Icone::Grille,
            Mode::Gif => Icone::Gif,
            Mode::Video => Icone::Video,
        };
        let t = fond(r, mode_ici == mode, survol);
        if b.compact {
            icones::dessiner(
                peintre,
                Rect::from_center_size(r.center(), Vec2::splat(flottant::ICONE)),
                icone,
                t.encre,
                t.fond,
            );
            if pointeur.is_some_and(|p| r.contains(p)) {
                let s = mode_ici.touche().map_or_else(
                    || libelle(mode_ici).to_owned(),
                    |t| format!("{} · {}", libelle(mode_ici), t.symbol_or_name()),
                );
                let texte = peintre.layout_no_wrap(
                    s,
                    FontId::proportional(m.texte),
                    apparence::jetons().texte,
                );
                let centre = egui::pos2(
                    r.center().x.clamp(
                        b.cadre.left() + texte.size().x.min(b.cadre.width()) / 2.,
                        b.cadre.right() - texte.size().x.min(b.cadre.width()) / 2.,
                    ),
                    b.cadre.bottom() + 18.,
                );
                let rect = Rect::from_center_size(centre, texte.size());
                flottant::poser_le_panneau(
                    peintre,
                    rect.expand2(Vec2::new(8., 4.)),
                    flottant::ARRONDI,
                    true,
                );
                peintre.galley(rect.min, texte, apparence::jetons().texte);
            }
            continue;
        }
        let carre = Rect::from_min_size(
            egui::pos2(r.left() + avant, r.center().y - flottant::ICONE / 2.0),
            Vec2::splat(flottant::ICONE),
        );
        icones::dessiner(peintre, carre, icone, t.encre, t.fond);
        let texte = peintre.text(
            egui::pos2(carre.right() + entre, r.center().y),
            Align2::LEFT_CENTER,
            libelle(mode_ici),
            FontId::proportional(m.texte),
            t.encre,
        );
        // La lettre qui y mène, sur une touche.
        if let Some(touche) = mode_ici.touche() {
            let gauche = egui::pos2(texte.right() + entre, r.center().y);
            flottant::touche(peintre, gauche, touche.symbol_or_name(), t.encre);
        }
    }
    if let Some(premier) = b.reglages.first() {
        let x = premier.place.left() - flottant::ENTRE_GROUPES / 2.0;
        flottant::filet(peintre, x, premier.place.y_range());
    }
    for Reglage {
        element,
        place: r,
        libelle,
    } in &b.reglages
    {
        let survol = survol_anime(libelle, *r);
        let y = r.center().y;
        match element {
            Element::Lancer => {
                let touche = Some(tr().commun.touche_entree);
                flottant::dessiner_le_principal(
                    peintre,
                    *r,
                    Icone::EnregistrerLEcran,
                    libelle,
                    touche,
                    survol,
                );
            }
            Element::Son => {
                let pris = c.enregistrement.son;
                // Pris, un voile et des ondes ; le bleu reste au mode et à ce qui commence.
                let t = flottant::teinte(flottant::Etat {
                    survol: if pris { 1.0 } else { survol },
                    presse: if pris { 0.6 + 0.4 * survol } else { 0.0 },
                    ..Default::default()
                });
                flottant::poser(peintre, *r, flottant::ARRONDI, &t);
                let carre = Rect::from_min_size(
                    egui::pos2(r.left() + avant, y - ICONE_DE_BASCULE / 2.0),
                    Vec2::splat(ICONE_DE_BASCULE),
                );
                let icone = if pris { Icone::Son } else { Icone::SonCoupe };
                icones::dessiner(peintre, carre, icone, t.encre, t.fond);
                peintre.text(
                    egui::pos2(carre.right() + entre, y),
                    Align2::LEFT_CENTER,
                    libelle,
                    FontId::proportional(m.texte),
                    t.encre,
                );
                let touche = TOUCHE_DU_SON.symbol_or_name();
                let gauche =
                    r.right() - AIR_DU_MODE[2] - flottant::largeur_de_la_touche(ui.ctx(), touche);
                flottant::touche(peintre, egui::pos2(gauche, y), touche, t.encre);
            }
            _ => {
                let ouvert = c.menu_ouvert.is_some_and(|v| Element::Menu(v) == *element);
                let t = fond(*r, ouvert, survol);
                peintre.text(
                    egui::pos2(r.left() + 10.0, y),
                    Align2::LEFT_CENTER,
                    libelle,
                    FontId::proportional(m.texte),
                    t.encre,
                );
                flottant::chevron(peintre, egui::pos2(r.right() - 14.0, y + 0.5), t.encre);
            }
        }
    }
}

/// Un menu : ses choix, celui qui vaut sur une pastille ; sous les proportions, les deux champs
/// de la taille et le bouton qui l'impose, plein si elle est `imposee`. Rend vrai quand on a
/// validé un champ par `Entrée` : la taille tapée doit s'imposer.
fn dessiner_le_menu(
    ui: &mut egui::Ui,
    menu: &Menu,
    imposee: bool,
    saisie: &mut [String; 2],
    pointeur: Option<Pos2>,
) -> bool {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let peintre = ui.painter().clone();
    flottant::poser_le_panneau(&peintre, menu.cadre, flottant::ARRONDI_PASTILLE, true);
    let survole = |r: Rect| pointeur.is_some_and(|p| r.contains(p));
    // Une ligne du menu : nue au repos, le bouton flottant dès qu'on la vise ou qu'elle vaut.
    let ligne = |r: Rect, choisi: bool, toujours: bool| {
        let survol = if survole(r) { 1.0 } else { 0.0 };
        if choisi || toujours || survol > 0.0 {
            let etat = flottant::Etat {
                choisi,
                survol,
                ..Default::default()
            };
            let t = flottant::teinte(etat);
            flottant::poser(&peintre, r, 6, &t);
        }
    };
    for choix in &menu.choix {
        let r = choix.place;
        ligne(r, choix.en_cours, false);
        peintre.text(
            egui::pos2(r.left() + 10.0, r.center().y),
            Align2::LEFT_CENTER,
            &choix.libelle,
            FontId::proportional(m.texte),
            j.texte,
        );
    }
    let Some(taille) = &menu.taille else {
        return false;
    };
    let separation = taille.champs[0].top() - 6.0;
    peintre.hline(
        (menu.cadre.left() + 8.0)..=(menu.cadre.right() - 8.0),
        separation,
        Stroke::new(1.0, j.filet),
    );
    let mut valide = false;
    ui.scope(|ui| {
        let indices = [tr().selection.largeur, tr().selection.hauteur];
        for (i, (r, indice)) in taille.champs.iter().zip(indices).enumerate() {
            let reponse = ui.put(
                *r,
                egui::TextEdit::singleline(&mut saisie[i])
                    .id(id_champ(i))
                    .hint_text(indice)
                    .font(FontId::proportional(m.texte))
                    .align(Align2::CENTER_CENTER)
                    .desired_width(f32::INFINITY)
                    .char_limit(5),
            );
            saisie[i].retain(|c| c.is_ascii_digit());
            if reponse.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                valide = true;
            }
        }
    });
    peintre.text(
        taille.fois,
        Align2::CENTER_CENTER,
        "×",
        FontId::proportional(m.texte),
        j.texte_second,
    );
    ligne(taille.imposer, imposee, true);
    peintre.text(
        taille.imposer.center(),
        Align2::CENTER_CENTER,
        tr().selection.imposer,
        FontId::proportional(m.texte),
        j.texte,
    );
    valide
}

/// Le pixel de l'image sous le pointeur : celui que la loupe cerne en son milieu. Le bord
/// droit et le bas du cadre comptent encore comme l'écran (`Rect::contains`) : ils donnent
/// la dernière colonne et la dernière ligne, pas un pixel hors de l'image.
fn pixel_sous(pointeur: Pos2, cadre: Rect, taille_image: [u32; 2]) -> [u32; 2] {
    let axe = |p: f32, debut: f32, etendue: f32, taille: u32| {
        let i = ((p - debut) / etendue.max(1.0) * taille as f32).floor();
        // `as` sature, et rend 0 pour NaN.
        (i as u32).min(taille.saturating_sub(1))
    };
    [
        axe(pointeur.x, cadre.min.x, cadre.width(), taille_image[0]),
        axe(pointeur.y, cadre.min.y, cadre.height(), taille_image[1]),
    ]
}

/// La couleur du pixel sous le pointeur, lue dans l'image figée entière (issue #66). Un
/// écran est opaque : son opacité n'y est pas.
fn couleur_sous(image: &ImageRvba, cadre: Rect, pointeur: Pos2) -> Couleur {
    let [x, y] = pixel_sous(pointeur, cadre, [image.largeur(), image.hauteur()]);
    let [r, v, b, _] = image.pixel(x, y);
    Couleur::opaque(r, v, b)
}

/// Un agrandissement ×8 des pixels sous le pointeur, dessiné avec la texture déjà chargée,
/// et dessous, la couleur de celui du milieu (issue #66). La loupe avance d'un pixel
/// entier : le pixel du milieu, cerné, est exactement celui dont la couleur s'écrit — sans
/// quoi la croix tomberait entre deux pixels, et l'on ne saurait pas lequel est copié.
fn loupe(
    peintre: &egui::Painter,
    texture: egui::TextureId,
    cadre: Rect,
    pointeur: Pos2,
    taille_image: [u32; 2],
    couleur: Couleur,
) {
    const PIXELS_VUS: f32 = 21.0;
    const COTE: f32 = 168.0;
    const ECART: f32 = 6.0;
    const BANDE: f32 = 28.0;
    let (l, h) = (taille_image[0] as f32, taille_image[1] as f32);
    let [px, py] = pixel_sous(pointeur, cadre, taille_image);
    let centre = Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
    let demi = PIXELS_VUS / 2.0;
    let uv = Rect::from_min_max(
        Pos2::new((centre.x - demi) / l, (centre.y - demi) / h),
        Pos2::new((centre.x + demi) / l, (centre.y + demi) / h),
    );
    // La loupe et sa bande tiennent ensemble dans l'écran.
    let hauteur = COTE + ECART + BANDE;
    let mut coin = pointeur + Vec2::new(24.0, 24.0);
    if coin.x + COTE > cadre.max.x {
        coin.x = pointeur.x - 24.0 - COTE;
    }
    if coin.y + hauteur > cadre.max.y {
        coin.y = pointeur.y - 24.0 - hauteur;
    }
    let zone = Rect::from_min_size(coin, Vec2::splat(COTE));
    let vue = zone.shrink(1.0);
    peintre.rect_filled(zone, 6.0, Color32::BLACK);
    peintre.image(texture, vue, uv, Color32::WHITE);
    peintre.rect_stroke(
        zone,
        6.0,
        Stroke::new(2.0, Color32::WHITE),
        StrokeKind::Outside,
    );
    // La croix s'arrête au pixel du milieu, qu'elle cerne sans le couvrir : c'est sa
    // couleur qu'on lit.
    let milieu = zone.center();
    let cerne = Rect::from_center_size(milieu, Vec2::splat(vue.width() / PIXELS_VUS));
    let trait_fin = Stroke::new(1.0, Color32::from_rgb(255, 80, 80));
    peintre.hline(zone.left()..=cerne.left(), milieu.y, trait_fin);
    peintre.hline(cerne.right()..=zone.right(), milieu.y, trait_fin);
    peintre.vline(milieu.x, zone.top()..=cerne.top(), trait_fin);
    peintre.vline(milieu.x, cerne.bottom()..=zone.bottom(), trait_fin);
    peintre.rect_stroke(
        cerne,
        0.0,
        Stroke::new(1.0, Color32::BLACK),
        StrokeKind::Outside,
    );
    peintre.rect_stroke(
        cerne.expand(1.0),
        0.0,
        Stroke::new(1.0, Color32::WHITE),
        StrokeKind::Outside,
    );

    let bande = Rect::from_min_size(
        zone.left_bottom() + Vec2::new(0.0, ECART),
        Vec2::new(COTE, BANDE),
    );
    peintre.rect_filled(bande, 6.0, Color32::from_black_alpha(200));
    let pastille = Rect::from_center_size(
        Pos2::new(bande.left() + 15.0, bande.center().y),
        Vec2::splat(14.0),
    );
    let teinte = Color32::from_rgb(couleur.r, couleur.v, couleur.b);
    peintre.rect_filled(pastille, 3.0, teinte);
    peintre.rect_stroke(
        pastille,
        3.0,
        Stroke::new(1.0, Color32::from_white_alpha(170)),
        StrokeKind::Outside,
    );
    peintre.text(
        Pos2::new(pastille.right() + 7.0, bande.center().y),
        Align2::LEFT_CENTER,
        couleur.to_string(),
        FontId::monospace(13.0),
        Color32::WHITE,
    );
    peintre.text(
        Pos2::new(bande.right() - 8.0, bande.center().y),
        Align2::RIGHT_CENTER,
        tr().selection.copier_la_couleur,
        FontId::proportional(apparence::mesures().petit),
        Color32::from_white_alpha(170),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::factice::mire;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};

    const PROPORTIONS: Element = Element::Menu(Volet::Proportions);
    const ECRAN: Rect = Rect {
        min: Pos2::ZERO,
        max: Pos2::new(1280.0, 720.0),
    };

    fn rect(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    /// eframe garde une fenêtre montrée deux passes de suite : une sélection demandée dès la
    /// précédente fermée reprendrait les siennes, que Hyprland a laissées dans un espace fermé
    /// (issue #82).
    #[test]
    fn chaque_selection_a_ses_propres_fenetres() {
        let (avant, apres) = (ecran(), ecran());
        assert_ne!(avant.identifiant(), apres.identifiant());
        assert_eq!(avant.identifiant(), avant.clone().identifiant());
    }

    /// L'écran A de la capture factice, 1280 × 720 points à la densité 1, et deux fenêtres :
    /// une petite, devant, sur une grande qui passe sous la barre des modes.
    fn ecran() -> EcranFige {
        let ecran = Ecran {
            rang: 0,
            nom: "A".into(),
            cadre: Some([0.0, 0.0, 1280.0, 720.0]),
            zone_utile: None,
            unite_par_point: 1.0,
            placement: Placement::Geometrie {
                origine: [0.0, 0.0],
                taille: [1280.0, 720.0],
            },
        };
        let fenetres = [
            Fenetre {
                application: Some("Notes".into()),
                titre: None,
                cadre: [400.0, 200.0, 200.0, 100.0],
            },
            Fenetre {
                application: Some("Mire".into()),
                titre: None,
                cadre: [100.0, 40.0, 1000.0, 640.0],
            },
            // Ailleurs : sur un autre écran.
            Fenetre {
                application: Some("Loin".into()),
                titre: None,
                cadre: [3000.0, 0.0, 100.0, 100.0],
            },
        ];
        EcranFige::new(ecran, mire(1280, 720, [70, 110, 180]), &fenetres)
    }

    /// Le second écran d'un banc à deux écrans : le même, à droite du premier.
    fn ecran_b() -> EcranFige {
        let mut b = ecran();
        b.ecran.rang = 1;
        b.ecran.nom = "B".into();
        b.ecran.cadre = Some([1280.0, 0.0, 1280.0, 720.0]);
        b
    }

    /// Un point de la barre qui n'est sur aucun bouton : entre les deux premiers.
    fn entre_deux_boutons(b: &Barre) -> Pos2 {
        (b.modes[0].1.right_center() + b.modes[1].1.left_center().to_vec2()) / 2.0
    }

    /// Une fenêtre de sélection et son état commun, qu'on fait vivre passe après passe.
    struct Banc {
        ctx: egui::Context,
        fige: EcranFige,
        commun: Partage,
        /// Ce que le système dit de la fenêtre : au premier plan, ou non, ou rien.
        au_premier_plan: Option<bool>,
        /// La fenêtre a demandé le premier plan à la dernière passe.
        premier_plan_demande: bool,
        /// Les textes dessinés à la dernière passe.
        textes: Vec<String>,
    }

    /// Une image dont chaque pixel dit où il est : rouge, la colonne ; vert, la ligne ; bleu,
    /// leurs bits de poids fort. Une couleur lue désigne un seul pixel.
    fn image_codee(largeur: u32, hauteur: u32) -> ImageRvba {
        let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
        for y in 0..hauteur {
            for x in 0..largeur {
                let fort = ((x >> 8) << 4 | (y >> 8)) as u8;
                octets.extend_from_slice(&[x as u8, y as u8, fort, 255]);
            }
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    /// L'écran de [`ecran`], 1280 × 720 points, son image codée à `densite` pixels par point.
    fn ecran_code(densite: u32) -> EcranFige {
        let mut fige = ecran();
        fige.ecran.unite_par_point = f64::from(densite);
        EcranFige::new(fige.ecran, image_codee(1280 * densite, 720 * densite), &[])
    }

    fn couleur_du_pixel(fige: &EcranFige, x: u32, y: u32) -> Couleur {
        let [r, v, b, _] = fige.image.pixel(x, y);
        Couleur::opaque(r, v, b)
    }

    impl Banc {
        fn new() -> Banc {
            Banc::sur(ecran())
        }

        fn sur(fige: EcranFige) -> Banc {
            let commun = partage(std::slice::from_ref(&fige), 0);
            Banc {
                ctx: egui::Context::default(),
                fige,
                commun,
                au_premier_plan: None,
                premier_plan_demande: false,
                textes: Vec::new(),
            }
        }

        /// Un banc à deux écrans, le pointeur sur `ecran_du_pointeur` au départ. La fenêtre
        /// de chacun se joue avec le même écran figé : ce qui compte ici est l'état commun.
        fn a_deux_ecrans(ecran_du_pointeur: usize) -> Banc {
            let mut banc = Banc::new();
            banc.commun = partage(&[banc.fige.clone(), ecran_b()], ecran_du_pointeur);
            banc
        }

        /// Une passe, avec ces événements ; rend ce que la fenêtre a décidé.
        fn passe(&mut self, evenements: Vec<Event>) -> Action {
            self.passe_sur(0, evenements)
        }

        /// Une passe de la fenêtre de l'écran `indice`.
        fn passe_sur(&mut self, indice: usize, evenements: Vec<Event>) -> Action {
            self.passe_complete(indice, evenements, Modifiers::NONE)
        }

        /// Une passe, ces touches de modification tenues.
        fn passe_complete(
            &mut self,
            indice: usize,
            evenements: Vec<Event>,
            modifiers: Modifiers,
        ) -> Action {
            self.passe_et_ecran(indice, evenements, modifiers).1
        }

        /// Une passe ; rend la décision, et l'écran qu'elle concerne.
        fn passe_et_ecran(
            &mut self,
            indice: usize,
            evenements: Vec<Event>,
            modifiers: Modifiers,
        ) -> (usize, Action) {
            let mut evenements = evenements;
            evenements.insert(0, Event::ModifiersChanged(modifiers));
            let mut entree = RawInput {
                screen_rect: Some(ECRAN),
                events: evenements,
                ..RawInput::default()
            };
            entree
                .viewports
                .entry(ViewportId::ROOT)
                .or_default()
                .focused = self.au_premier_plan;
            let mut decision = (usize::MAX, Action::Rien);
            let (fige, commun) = (&mut self.fige, &self.commun);
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                assert_eq!(ui.max_rect().size(), Vec2::new(1280.0, 720.0));
                decision = vue(ui, indice, fige, commun);
            });
            sortie.textures_delta.clear();
            self.premier_plan_demande =
                sortie
                    .viewport_output
                    .get(&ViewportId::ROOT)
                    .is_some_and(|v| {
                        v.commands
                            .iter()
                            .any(|c| matches!(c, egui::ViewportCommand::Focus))
                    });
            fn textes(forme: &egui::Shape, vers: &mut Vec<String>) {
                match forme {
                    egui::Shape::Text(t) => vers.push(t.galley.text().to_owned()),
                    egui::Shape::Vec(formes) => formes.iter().for_each(|f| textes(f, vers)),
                    _ => {}
                }
            }
            self.textes.clear();
            for c in &sortie.shapes {
                textes(&c.shape, &mut self.textes);
            }
            decision
        }

        fn montre_la_barre(&self) -> bool {
            let consigne = verrou(&self.commun).consigne(&touche_du_presse_papiers(&self.ctx));
            self.textes.iter().any(|t| *t == consigne)
        }

        fn touche(&mut self, touche: Key) -> Action {
            self.touche_sur(0, touche, Modifiers::NONE).1
        }

        /// Une touche, pressée dans la fenêtre de l'écran `indice`, ces modificateurs tenus.
        fn touche_sur(
            &mut self,
            indice: usize,
            touche: Key,
            modifiers: Modifiers,
        ) -> (usize, Action) {
            self.passe_et_ecran(
                indice,
                vec![Event::Key {
                    key: touche,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                modifiers,
            )
        }

        fn bouton(pos: Pos2, enfonce: bool) -> Event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: enfonce,
                modifiers: Modifiers::NONE,
            }
        }

        /// Un clic, sans bouger, en trois passes : survol, appui, relâche.
        fn clic(&mut self, pos: Pos2) -> Action {
            self.passe(vec![Event::PointerMoved(pos)]);
            let appui = self.passe(vec![Banc::bouton(pos, true)]);
            assert_eq!(appui, Action::Rien);
            self.passe(vec![Banc::bouton(pos, false)])
        }

        /// Un glisser de `de` à `a`, ces modificateurs tenus tout du long ; rend ce que
        /// décide le relâché.
        fn glisser(&mut self, de: Pos2, a: Pos2, modifiers: Modifiers) -> Action {
            self.passe_complete(0, vec![Event::PointerMoved(de)], modifiers);
            let appui = self.passe_complete(0, vec![Banc::bouton(de, true)], modifiers);
            assert_eq!(appui, Action::Rien);
            let pendant = self.passe_complete(0, vec![Event::PointerMoved(a)], modifiers);
            assert_eq!(pendant, Action::Rien);
            self.passe_complete(0, vec![Banc::bouton(a, false)], modifiers)
        }

        fn mode(&self) -> Mode {
            verrou(&self.commun).mode
        }

        /// La barre telle que la vue la pose, dans l'état présent.
        fn barre(&mut self) -> Barre {
            // Les polices ne sont là qu'après une première passe.
            self.passe(Vec::new());
            let c = verrou(&self.commun);
            let zone = c.posee.map(|(_, z)| {
                Rect::from_min_size(
                    Pos2::new(z.x as f32, z.y as f32),
                    Vec2::new(z.largeur as f32, z.hauteur as f32),
                )
            });
            barre(&self.ctx, ECRAN, &c, zone)
        }

        /// Le menu des proportions, tel que la vue le pose.
        fn menu(&mut self) -> Menu {
            let b = self.barre();
            let c = verrou(&self.commun);
            let volet = c.menu_ouvert.unwrap_or(Volet::Proportions);
            menu(&self.ctx, ECRAN, &b, volet, &c).expect("le bouton de ce menu")
        }

        fn posee(&self) -> Option<(usize, RectPx)> {
            verrou(&self.commun).posee
        }
    }

    #[test]
    fn seules_les_fenetres_de_l_ecran_sont_gardees() {
        let fige = ecran();
        let noms: Vec<_> = fige
            .fenetres
            .iter()
            .map(|f| (f.application.as_deref().unwrap(), f.rang))
            .collect();
        assert_eq!(noms, [("Notes", 0), ("Mire", 1)]);
    }

    /// Le geste de l'issue #9 : Espace, comme sous macOS, fait passer à la fenêtre, et W
    /// aussi (issue #59) ; la même touche ramène à la zone.
    #[test]
    fn espace_ou_w_basculent_entre_zone_et_fenetre() {
        let mut banc = Banc::new();
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::W);
        assert_eq!(banc.mode(), Mode::Fenetre);
        banc.touche(Key::W);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::Space);
        assert_eq!(banc.mode(), Mode::Fenetre);
        banc.touche(Key::Space);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    /// L'issue #59, tranchée par Yves : F est l'écran entier, comme chez CleanShot X, et ne
    /// mène plus à la fenêtre ; la même touche ramène à la zone.
    #[test]
    fn f_passe_a_l_ecran_entier_et_plus_a_la_fenetre() {
        let mut banc = Banc::new();
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Ecran);
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::W);
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Ecran);
    }

    /// L'issue #35 : T fait passer au texte, d'où la même touche ramène à la zone ; W et T
    /// mènent l'une à l'autre sans repasser par la zone.
    #[test]
    fn t_passe_au_texte_et_y_ramene_a_la_zone() {
        let mut banc = Banc::new();
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Texte);
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::T);
        banc.touche(Key::W);
        assert_eq!(banc.mode(), Mode::Fenetre);
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Texte);
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
    }

    /// En mode texte, un tracé donne sa zone à lire, avec ses sauts de ligne ; ⇧ tenue en
    /// lâchant la met sur une ligne — sans faire un carré de la zone, comme en mode zone. Un
    /// clic sans tracé ne lit rien.
    #[test]
    fn en_mode_texte_un_trace_se_lit_et_maj_le_met_sur_une_ligne() {
        for (modifiers, sur_une_ligne) in [(Modifiers::NONE, false), (Modifiers::SHIFT, true)] {
            let mut banc = Banc::new();
            banc.touche(Key::T);
            assert_eq!(banc.clic(Pos2::new(150.0, 150.0)), Action::Rien);
            banc.passe(vec![Event::PointerMoved(Pos2::new(10.0, 20.0))]);
            banc.passe(vec![Banc::bouton(Pos2::new(10.0, 20.0), true)]);
            banc.passe(vec![Event::PointerMoved(Pos2::new(110.0, 70.0))]);
            let action = banc.passe_complete(
                0,
                vec![Banc::bouton(Pos2::new(110.0, 70.0), false)],
                modifiers,
            );
            assert_eq!(
                action,
                Action::Texte {
                    zone: rect(10, 20, 100, 50),
                    sur_une_ligne
                }
            );
        }
    }

    /// La barre porte les six modes, dans l'ordre, l'écran en troisième, et chacun se
    /// clique.
    #[test]
    fn la_barre_des_modes_porte_l_ecran_et_le_texte() {
        let mut banc = Banc::new();
        let b = banc.barre();
        assert_eq!(b.modes.map(|(m, _)| m), Mode::TOUS);
        assert_eq!(b.modes[2].0, Mode::Ecran);
        for i in 1..Mode::TOUS.len() {
            assert!(b.modes[i].1.left() > b.modes[i - 1].1.right());
            assert!(b.cadre.contains_rect(b.modes[i].1));
        }
        assert_eq!(banc.clic(b.modes[2].1.center()), Action::Rien);
        assert_eq!(banc.mode(), Mode::Ecran);
        // La barre a changé : le bouton des proportions n'est qu'en mode zone.
        let b = banc.barre();
        assert!(b.reglages.is_empty());
        assert_eq!(banc.clic(b.modes[3].1.center()), Action::Rien);
        assert_eq!(banc.mode(), Mode::Texte);
        let b = banc.barre();
        assert_eq!(banc.clic(b.modes[4].1.center()), Action::Rien);
        assert_eq!(banc.mode(), Mode::Defilement);
        let z = RectPx {
            x: 30,
            y: 50,
            largeur: 300,
            hauteur: 420,
        };
        assert_eq!(prendre(banc.mode(), z, false), Action::Defilement(z));
        let b = banc.barre();
        assert_eq!(banc.clic(b.modes[5].1.center()), Action::Rien);
        assert_eq!(prendre(banc.mode(), z, false), Action::Mesures(z));
    }

    /// L'issue #317 : la zone tracée en mode GIF reste posée, et ne s'enregistre que sur Entrée
    /// ou par le bouton. Un clic dedans, un nouveau tracé ou une poignée la règlent.
    #[test]
    fn une_zone_a_enregistrer_reste_posee_jusqu_a_ce_qu_on_lance() {
        for (touche, mode, format) in [
            (Key::G, Mode::Gif, Format::Gif),
            (Key::V, Mode::Video, Format::Mp4),
        ] {
            let mut banc = Banc::new();
            banc.touche(touche);
            assert_eq!(banc.mode(), mode);
            // Rien de posé : rien à lancer.
            assert_eq!(banc.touche(Key::Enter), Action::Rien);
            assert_eq!(banc.barre().place(Element::Lancer), None);
            let trace = |banc: &mut Banc, x: f32| {
                let de = Pos2::new(x, 200.0);
                banc.glisser(de, de + Vec2::new(300.0, 180.0), Modifiers::NONE)
            };
            assert_eq!(trace(&mut banc, 100.0), Action::Rien);
            assert_eq!(banc.posee(), Some((0, rect(100, 200, 300, 180))));
            assert_eq!(banc.clic(Pos2::new(250.0, 300.0)), Action::Rien);
            assert_eq!(banc.posee(), Some((0, rect(100, 200, 300, 180))));
            assert_eq!(trace(&mut banc, 600.0), Action::Rien);
            let zone = rect(600, 200, 300, 180);
            assert_eq!(banc.posee(), Some((0, zone)));
            let lance = Action::Enregistrer { zone, format };
            let bouton = banc.barre().place(Element::Lancer).unwrap();
            assert_eq!(banc.clic(bouton.center()), lance);
            // Prise, elle n'est plus posée : la sélection se ferme.
            assert_eq!(banc.posee(), None);
            assert_eq!(trace(&mut banc, 600.0), Action::Rien);
            assert_eq!(banc.touche(Key::Enter), lance);
        }
    }

    /// La zone tracée, la barre se pose sous le pointeur : la loupe y cacherait si le son sera
    /// pris. Elle revient le temps d'ajuster la zone.
    #[test]
    fn la_loupe_laisse_lire_les_reglages_d_un_enregistrement() {
        for touche in [Key::G, Key::V] {
            let mut banc = Banc::sur(ecran_code(1));
            let en_couleur = |banc: &Banc| banc.textes.iter().any(|t| t.starts_with('#'));
            let (de, a) = (Pos2::new(300.0, 200.0), Pos2::new(700.0, 450.0));
            banc.touche(touche);
            banc.passe(vec![Event::PointerMoved(de)]);
            assert!(en_couleur(&banc), "{:?}", banc.textes);
            banc.glisser(de, a, Modifiers::NONE);
            banc.passe(vec![]);
            assert!(!en_couleur(&banc), "{:?}", banc.textes);
            assert_eq!(banc.touche(Key::C), Action::Rien);

            banc.passe(vec![Banc::bouton(a, true)]);
            banc.passe(vec![Event::PointerMoved(a + Vec2::new(20.0, 10.0))]);
            assert!(en_couleur(&banc), "{:?}", banc.textes);
        }
    }

    /// La cadence et la largeur d'un GIF se choisissent dans la barre, et le son d'une vidéo se
    /// voit avant de commencer.
    #[test]
    fn la_barre_regle_l_enregistrement() {
        let mut banc = Banc::new();
        banc.touche(Key::G);
        assert_eq!(banc.barre().place(PROPORTIONS), None);
        for (volet, voulu) in [
            (Volet::Cadence, Element::Cadence(5)),
            (Volet::Largeur, Element::Largeur(None)),
        ] {
            let bouton = banc.barre().place(Element::Menu(volet)).unwrap();
            assert_eq!(banc.clic(bouton.center()), Action::Rien);
            let m = banc.menu();
            assert!(ECRAN.contains_rect(m.cadre));
            assert!(m.taille.is_none());
            assert_eq!(m.choix.iter().filter(|c| c.en_cours).count(), 1);
            let choix = m.choix.iter().find(|c| c.element == voulu).unwrap();
            assert_eq!(banc.clic(choix.place.center()), Action::Rien);
            assert_eq!(verrou(&banc.commun).menu_ouvert, None);
        }
        let pris = verrou(&banc.commun).enregistrement;
        assert_eq!((pris.cadence_du_gif, pris.largeur_du_gif), (5, None));

        banc.touche(Key::V);
        assert!(!verrou(&banc.commun).enregistrement.son);
        // L'état se lit, et la barre ne bouge pas quand il change.
        let dit = |banc: &Banc, pris: bool| {
            let voulu = (tr().selection.son_du_bureau)(pris);
            banc.textes.iter().any(|t| t == voulu)
        };
        assert!(dit(&banc, false) && !dit(&banc, true), "{:?}", banc.textes);
        let son = banc.barre().place(Element::Son).unwrap();
        assert_eq!(banc.clic(son.center()), Action::Rien);
        assert!(verrou(&banc.commun).enregistrement.son);
        banc.passe(vec![]);
        assert!(dit(&banc, true) && !dit(&banc, false), "{:?}", banc.textes);
        assert_eq!(banc.barre().place(Element::Son), Some(son));
        banc.touche(TOUCHE_DU_SON);
        assert!(!verrou(&banc.commun).enregistrement.son);
        // Hors du mode vidéo, S ne règle rien.
        banc.touche(Key::G);
        banc.touche(TOUCHE_DU_SON);
        assert!(!verrou(&banc.commun).enregistrement.son);
    }

    /// Une touche tenue se répète : le son ne bascule qu'une fois par appui, sinon son dernier état
    /// tient au hasard.
    #[test]
    fn une_touche_tenue_ne_bascule_le_son_qu_une_fois() {
        let mut banc = Banc::new();
        banc.touche(Key::V);
        let appui = |banc: &mut Banc, pressed| {
            banc.passe(vec![Event::Key {
                key: TOUCHE_DU_SON,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
            verrou(&banc.commun).enregistrement.son
        };
        for _ in 0..4 {
            assert!(appui(&mut banc, true));
        }
        assert!(appui(&mut banc, false));
        assert!(!appui(&mut banc, true));
    }

    /// Sous le profil Confidentiel, rien ne s'enregistre, et la consigne le dit d'emblée.
    #[test]
    fn un_profil_confidentiel_n_enregistre_pas() {
        let mut banc = Banc::new();
        verrou(&banc.commun).enregistrement_refuse = true;
        banc.touche(Key::V);
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(
            (banc.textes.iter()).any(|t| t == tr().selection.enregistrement_refuse),
            "{:?}",
            banc.textes
        );
        let de = Pos2::new(100.0, 200.0);
        let action = banc.glisser(de, de + Vec2::new(300.0, 180.0), Modifiers::NONE);
        assert_eq!(action, Action::Rien);
        assert_eq!(banc.touche(Key::Enter), Action::Rien);
        assert_eq!(banc.barre().place(Element::Lancer), None);
    }

    /// Chaque bouton montre la lettre qui y mène : W, F, T ; la zone, aucune.
    #[test]
    fn la_barre_montre_la_lettre_de_chaque_mode() {
        let mut banc = Banc::new();
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        for lettre in ["W", "F", "T", "D", "M", "Z", "G", "V"] {
            assert!(
                banc.textes.iter().any(|t| t == lettre),
                "{lettre} : {:?}",
                banc.textes
            );
        }
    }

    /// Sur un écran étroit, la consigne passe à la ligne plutôt que d'être rognée ou tue ; la
    /// barre, qui ne la porte plus, garde ses modes et le bouton des proportions.
    #[test]
    fn les_neuf_modes_restent_accessibles_sur_un_ecran_etroit() {
        let mut banc = Banc::new();
        banc.passe(vec![]);
        for largeur in [290., 390., 580., 760.] {
            let ecran = Rect::from_min_size(Pos2::ZERO, Vec2::new(largeur, 720.));
            let b = barre(&banc.ctx, ecran, &verrou(&banc.commun), None);
            assert!(ecran.contains_rect(b.cadre));
            for (_, r) in b.modes {
                assert!(b.cadre.contains_rect(r));
                assert!(!r.intersects(b.place(PROPORTIONS).unwrap()));
            }
        }
    }

    #[test]
    fn sur_un_ecran_etroit_la_consigne_passe_a_la_ligne() {
        let mut banc = Banc::new();
        let large = banc.barre();
        assert_eq!(large.texte.rows.len(), 1);
        let etroit =
            Rect::from_min_size(Pos2::ZERO, Vec2::new(large.pastille.width() - 60.0, 720.0));
        let b = barre(&banc.ctx, etroit, &verrou(&banc.commun), None);
        assert_eq!(b.texte.text(), large.texte.text());
        assert!(b.texte.rows.len() > 1);
        for r in [b.cadre, b.pastille] {
            assert!(etroit.contains_rect(r), "{r:?} hors de {etroit:?}");
        }
        for (_, r) in b.modes {
            assert!(b.cadre.contains_rect(r));
        }
        assert!(b.cadre.contains_rect(b.place(PROPORTIONS).unwrap()));
    }

    /// Un clic en mode fenêtre prend la fenêtre qu'on voit sous le pointeur — la grande,
    /// hors de la petite posée devant elle —, entière, et pas une zone vide.
    #[test]
    fn un_clic_prend_la_fenetre_sous_le_pointeur() {
        let mut banc = Banc::new();
        banc.touche(Key::W);
        let action = banc.clic(Pos2::new(150.0, 150.0));
        assert_eq!(
            action,
            Action::Fenetre {
                zone: rect(100, 40, 1000, 640),
                rang: 1
            }
        );
        // Sur la petite, c'est elle.
        let action = banc.clic(Pos2::new(450.0, 250.0));
        assert!(
            matches!(action, Action::Fenetre { rang: 0, .. }),
            "{action:?}"
        );
        // Sur le bureau, rien.
        assert_eq!(banc.clic(Pos2::new(1200.0, 700.0)), Action::Rien);
    }

    /// L'issue #59 : en mode écran, un clic n'importe où prend l'écran entier — sur une
    /// fenêtre comme sur le bureau —, mais pas sur la barre.
    #[test]
    fn en_mode_ecran_un_clic_prend_l_ecran() {
        let mut banc = Banc::new();
        banc.touche(Key::F);
        assert_eq!(banc.clic(Pos2::new(450.0, 250.0)), Action::Ecran);
        assert_eq!(banc.clic(Pos2::new(1200.0, 20.0)), Action::Ecran);
        let b = banc.barre();
        assert_eq!(banc.clic(entre_deux_boutons(&b)), Action::Rien);
        // La consigne, elle, ne se clique pas : on prend l'écran à travers.
        assert_eq!(banc.clic(b.pastille.center()), Action::Ecran);
    }

    /// `Entrée`, en mode écran, prend l'écran du pointeur, même reçue par la fenêtre d'un
    /// autre écran : sous Windows, le clavier reste à celle qui l'avait.
    #[test]
    fn en_mode_ecran_entree_prend_l_ecran_du_pointeur() {
        let mut banc = Banc::a_deux_ecrans(1);
        banc.touche_sur(0, Key::F, Modifiers::NONE);
        assert_eq!(
            banc.touche_sur(0, Key::Enter, Modifiers::NONE),
            (1, Action::Ecran)
        );
    }

    // --- Le presse-papiers seulement : ⌃ ou Ctrl tenue (issue #73, ADR 0053) -------------

    fn presse_papiers(banc: &Banc) -> bool {
        verrou(&banc.commun).presse_papiers
    }

    /// Une zone tracée ⌃ tenue va au presse-papiers seulement ; tracée sans, elle se range —
    /// la décision suivante efface la précédente.
    #[test]
    fn une_zone_tracee_ctrl_tenue_va_au_presse_papiers() {
        let mut banc = Banc::new();
        let (de, a) = (Pos2::new(10.0, 20.0), Pos2::new(110.0, 70.0));
        let prise = banc.glisser(de, a, Modifiers::CTRL);
        assert_eq!(prise, Action::Choisie(rect(10, 20, 100, 50)));
        assert!(presse_papiers(&banc));
        assert_eq!(banc.glisser(de, a, Modifiers::NONE), prise);
        assert!(!presse_papiers(&banc), "sans ⌃, la capture se range");
    }

    /// Le geste compte au relâché : ⌃ pressée en cours de tracé suffit — c'est ainsi que
    /// ⇧⌘4 l'apprend —, et ⌃ que seul l'événement du relâché porte aussi.
    #[test]
    fn ctrl_compte_au_relache() {
        let mut banc = Banc::new();
        let (de, a) = (Pos2::new(10.0, 20.0), Pos2::new(110.0, 70.0));
        banc.passe(vec![Event::PointerMoved(de)]);
        banc.passe(vec![Banc::bouton(de, true)]);
        banc.passe(vec![Event::PointerMoved(a)]);
        let relache = Event::PointerButton {
            pos: a,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::CTRL,
        };
        assert_eq!(
            banc.passe(vec![relache]),
            Action::Choisie(rect(10, 20, 100, 50))
        );
        assert!(presse_papiers(&banc));
    }

    /// À `Entrée` de même : ⌃ que seul l'événement de la touche porte compte — ⌃ et Entrée
    /// tapées dans la même passe, l'état des touches ne la montre déjà plus.
    #[test]
    fn ctrl_compte_a_entree() {
        let mut banc = Banc::new();
        banc.touche(Key::F);
        let entree = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        };
        assert_eq!(
            banc.passe_complete(0, vec![entree], Modifiers::NONE),
            Action::Ecran
        );
        assert!(presse_papiers(&banc));
    }

    /// Une fenêtre cliquée, un écran cliqué, l'écran pris à `Entrée` : ⌃ tenue, chacun va
    /// au presse-papiers seulement.
    #[test]
    fn une_fenetre_ou_un_ecran_ctrl_tenue_vont_au_presse_papiers() {
        let mut banc = Banc::new();
        banc.touche(Key::W);
        let p = Pos2::new(150.0, 150.0);
        banc.passe_complete(0, vec![Event::PointerMoved(p)], Modifiers::CTRL);
        banc.passe_complete(0, vec![Banc::bouton(p, true)], Modifiers::CTRL);
        let fenetre = banc.passe_complete(0, vec![Banc::bouton(p, false)], Modifiers::CTRL);
        assert!(
            matches!(fenetre, Action::Fenetre { rang: 1, .. }),
            "{fenetre:?}"
        );
        assert!(presse_papiers(&banc));

        banc.touche(Key::F);
        assert_eq!(banc.clic(p), Action::Ecran);
        assert!(!presse_papiers(&banc));
        assert_eq!(
            banc.touche_sur(0, Key::Enter, Modifiers::CTRL).1,
            Action::Ecran
        );
        assert!(presse_papiers(&banc));
    }

    /// Le mode texte ne capture pas : ⌃ n'y change rien, et l'étiquette n'en dit rien.
    #[test]
    fn le_texte_ignore_ctrl() {
        let mut banc = Banc::new();
        banc.touche(Key::T);
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(110.0, 70.0),
            Modifiers::CTRL,
        );
        assert!(matches!(action, Action::Texte { .. }), "{action:?}");
        assert!(!presse_papiers(&banc));
    }

    /// Pendant le tracé, ⌃ tenue, l'étiquette de la zone dit où ira la capture ; sans ⌃,
    /// elle n'en dit rien.
    #[test]
    fn l_etiquette_dit_le_presse_papiers_quand_ctrl_est_tenue() {
        let seulement = tr().selection.presse_papiers_seulement;
        let mut banc = Banc::new();
        let (de, a) = (Pos2::new(10.0, 20.0), Pos2::new(110.0, 70.0));
        banc.passe(vec![Event::PointerMoved(de)]);
        banc.passe(vec![Banc::bouton(de, true)]);
        banc.passe(vec![Event::PointerMoved(a)]);
        assert!(
            banc.textes.iter().any(|t| t == "100 × 50"),
            "{:?}",
            banc.textes
        );
        banc.passe_complete(0, vec![Event::PointerMoved(a)], Modifiers::CTRL);
        let attendue = format!("100 × 50{}{seulement}", tr().commun.separateur);
        assert!(
            banc.textes.iter().any(|t| *t == attendue),
            "{:?}",
            banc.textes
        );
    }

    /// La barre nomme la touche du presse-papiers dans la consigne de chaque mode qui capture,
    /// et elle tient encore sur un écran de 1280 points.
    #[test]
    fn la_consigne_nomme_la_touche_du_presse_papiers() {
        let mut banc = Banc::new();
        // Après une passe : sous macOS, nommer ⌃ lit les polices, qu'egui n'a pas avant.
        banc.barre();
        let ctrl = touche_du_presse_papiers(&banc.ctx);
        for touche in [None, Some(Key::W), Some(Key::F)] {
            if let Some(touche) = touche {
                banc.touche(touche);
            }
            let b = banc.barre();
            assert!(
                b.texte.text().contains(&ctrl),
                "{:?} : {}",
                banc.mode(),
                b.texte.text()
            );
        }
    }

    /// Un tap du pavé tactile : l'appui et le relâché arrivent dans la même passe. Il prend
    /// la fenêtre comme un clic, et change de mode sur la barre comme un clic.
    #[test]
    fn un_tap_dans_une_seule_passe_compte_comme_un_clic() {
        let mut banc = Banc::new();
        banc.touche(Key::W);
        let ici = Pos2::new(450.0, 250.0);
        banc.passe(vec![Event::PointerMoved(ici)]);
        let action = banc.passe(vec![Banc::bouton(ici, true), Banc::bouton(ici, false)]);
        assert!(
            matches!(action, Action::Fenetre { rang: 0, .. }),
            "{action:?}"
        );

        let zone = banc.barre().modes[0].1.center();
        banc.passe(vec![Event::PointerMoved(zone)]);
        banc.passe(vec![Banc::bouton(zone, true), Banc::bouton(zone, false)]);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    /// En mode zone, un clic sans tracé ne prend rien ; un tracé prend sa zone, au relâché
    /// — sans attendre `Entrée` : ce que pose la souris part au relâché (ADR 0046).
    #[test]
    fn en_mode_zone_un_trace_prend_sa_zone_au_relache() {
        let mut banc = Banc::new();
        assert_eq!(banc.clic(Pos2::new(150.0, 150.0)), Action::Rien);
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(110.0, 70.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Choisie(rect(10, 20, 100, 50)));
    }

    /// ⇧ pendant le tracé fait un carré (issue #59).
    #[test]
    fn maj_pendant_le_trace_fait_un_carre() {
        let mut banc = Banc::new();
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(110.0, 70.0),
            Modifiers::SHIFT,
        );
        assert_eq!(action, Action::Choisie(rect(10, 20, 100, 100)));
    }

    /// Un rapport fixé dans la barre tient le tracé : 16:9 au pixel près.
    #[test]
    fn un_rapport_fixe_tient_le_trace() {
        let mut banc = Banc::new();
        verrou(&banc.commun).contrainte = Contrainte::Rapport(16, 9);
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(170.0, 40.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Choisie(rect(10, 20, 160, 90)));
    }

    /// Une taille imposée suit le pointeur, et un clic la prend, centrée sur lui ; la barre
    /// le dit.
    #[test]
    fn une_taille_imposee_se_prend_d_un_clic() {
        let mut banc = Banc::new();
        verrou(&banc.commun).contrainte = Contrainte::Taille(200, 100);
        assert_eq!(
            banc.clic(Pos2::new(400.0, 300.0)),
            Action::Choisie(rect(300, 250, 200, 100))
        );
        banc.passe(vec![Event::PointerMoved(Pos2::new(400.0, 300.0))]);
        assert!(
            banc.textes
                .iter()
                .any(|t| *t
                    == (tr().selection.consigne_taille)(&touche_du_presse_papiers(&banc.ctx))),
            "{:?}",
            banc.textes
        );
        assert!(
            banc.textes.iter().any(|t| t == "200 × 100"),
            "{:?}",
            banc.textes
        );
    }

    /// 97.2, 103.2 : reprendre à la main une capture de 200 × 100, à quelques pixels près, donne
    /// une image de 200 × 100, depuis le coin d'où part le tracé. Plus loin, il reste libre.
    #[test]
    fn un_trace_proche_de_la_taille_visee_la_prend() {
        let mut banc = Banc::new();
        verrou(&banc.commun).taille_visee = Some([200, 100]);
        let mut tracer = |de: [f32; 2], a: [f32; 2]| {
            let [de, a] = [de, a].map(|[x, y]| Pos2::new(x, y));
            banc.glisser(de, a, Modifiers::NONE)
        };
        assert_eq!(
            tracer([300.0, 300.0], [503.0, 397.0]),
            Action::Choisie(rect(300, 300, 200, 100))
        );
        assert_eq!(
            tracer([300.0, 300.0], [97.0, 206.0]),
            Action::Choisie(rect(100, 200, 200, 100))
        );
        assert_eq!(
            tracer([300.0, 300.0], [503.0, 380.0]),
            Action::Choisie(rect(300, 300, 203, 80))
        );
        // Contre le bord, elle n'en sort pas : la taille visée n'y tient plus.
        assert_eq!(
            tracer([1085.0, 300.0], [1280.0, 400.0]),
            Action::Choisie(rect(1085, 300, 195, 100))
        );
    }

    /// 97.2, 103.2 : la zone d'une capture se retrouve par son image, pas par la dernière
    /// sélection ; la même image venue de deux endroits ne dit plus rien.
    #[test]
    fn une_capture_de_la_session_retrouve_sa_zone() {
        let fige = Banc::new().fige;
        let origine = |sha256: &str| Origine {
            fichier: "a.png".into(),
            sha256: sha256.into(),
            largeur: 100,
            hauteur: 50,
        };
        let zone = |x| DerniereZone::de(&fige, rect(x, 20, 100, 50));
        let (a, b) = (origine("selection-a"), origine("selection-b"));
        zone(10).retenir(&a);
        zone(400).retenir(&b);
        assert_eq!(DerniereZone::connue(&a), Some(zone(10)));
        zone(10).retenir(&a);
        assert_eq!(
            DerniereZone::connue(&a),
            Some(zone(10)),
            "reprise au même endroit"
        );
        zone(30).retenir(&a);
        assert_eq!(DerniereZone::connue(&a), None);
        assert_eq!(DerniereZone::connue(&b), Some(zone(400)));
    }

    /// Une taille imposée plus grande que l'écran se rogne à lui ; l'étiquette le dit, au
    /// lieu de prendre en silence une image plus petite que demandée.
    #[test]
    fn une_taille_trop_grande_le_dit() {
        let mut banc = Banc::new();
        verrou(&banc.commun).contrainte = Contrainte::Taille(1920, 1080);
        banc.passe(vec![Event::PointerMoved(Pos2::new(400.0, 300.0))]);
        let attendu = (tr().selection.taille_rognee)(1920, 1080);
        assert!(
            banc.textes
                .iter()
                .any(|t| t.contains(&attendu) && t.starts_with("1280 × 720")),
            "{:?}",
            banc.textes
        );
    }

    /// `L` pose la dernière zone, qui attend : les flèches la déplacent d'un pixel, de dix
    /// avec ⇧, et `Entrée` la prend — rien ne part avant.
    #[test]
    fn l_pose_la_derniere_zone_que_les_fleches_deplacent_et_qu_entree_prend() {
        let mut banc = Banc::new();
        verrou(&banc.commun).derniere = Some((0, rect(10, 20, 100, 50)));
        assert_eq!(banc.touche(Key::L), Action::Rien);
        assert_eq!(banc.posee(), Some((0, rect(10, 20, 100, 50))));
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
        assert_eq!(banc.touche(Key::ArrowRight), Action::Rien);
        assert_eq!(
            banc.touche_sur(0, Key::ArrowDown, Modifiers::SHIFT).1,
            Action::Rien
        );
        assert_eq!(banc.touche(Key::ArrowLeft), Action::Rien);
        assert_eq!(banc.touche(Key::ArrowLeft), Action::Rien);
        assert_eq!(banc.posee(), Some((0, rect(9, 30, 100, 50))));
        banc.passe(vec![Event::PointerMoved(Pos2::new(900.0, 500.0))]);
        assert_eq!(
            banc.touche(Key::Enter),
            Action::Choisie(rect(9, 30, 100, 50))
        );
    }

    /// Une frappe vive : ⇧ pressée, la touche, ⇧ relâchée, dans la même passe. ⇧ compte
    /// pour la touche — dix pixels pour une flèche, une seule ligne pour `Entrée` en mode
    /// texte —, même relâchée en fin de passe. Vu sous Xvfb : ⇧+↓ ne déplaçait que d'un pixel.
    #[test]
    fn maj_compte_pour_la_touche_qu_elle_accompagne() {
        let vive = |touche: Key| {
            let appui = |pressed| Event::Key {
                key: touche,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::SHIFT,
            };
            vec![
                Event::ModifiersChanged(Modifiers::SHIFT),
                appui(true),
                appui(false),
                Event::ModifiersChanged(Modifiers::NONE),
            ]
        };
        let mut banc = Banc::new();
        verrou(&banc.commun).derniere = Some((0, rect(10, 20, 100, 50)));
        banc.touche(Key::L);
        banc.passe(vive(Key::ArrowDown));
        assert_eq!(banc.posee(), Some((0, rect(10, 30, 100, 50))));
        banc.touche(Key::T);
        assert_eq!(
            banc.passe(vive(Key::Enter)),
            Action::Texte {
                zone: rect(10, 30, 100, 50),
                sur_une_ligne: true
            }
        );
    }

    /// `L` ramène du mode fenêtre ou écran à la zone ; en mode texte, la zone posée se lit.
    #[test]
    fn l_ramene_a_la_zone_et_se_lit_en_mode_texte() {
        let mut banc = Banc::new();
        verrou(&banc.commun).derniere = Some((0, rect(10, 20, 100, 50)));
        banc.touche(Key::W);
        banc.touche(Key::L);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::T);
        assert_eq!(banc.posee(), Some((0, rect(10, 20, 100, 50))));
        assert_eq!(
            banc.touche(Key::Enter),
            Action::Texte {
                zone: rect(10, 20, 100, 50),
                sur_une_ligne: false
            }
        );
    }

    /// Un clic dans la zone posée la prend ; un glisser dedans la déplace, et la prend au
    /// relâché ; un tracé ailleurs la remplace.
    #[test]
    fn la_souris_prend_la_zone_posee_ou_la_remplace() {
        let posee = rect(100, 100, 200, 100);
        let mut banc = Banc::new();
        verrou(&banc.commun).derniere = Some((0, posee));
        banc.touche(Key::L);
        assert_eq!(banc.clic(Pos2::new(200.0, 150.0)), Action::Choisie(posee));
        assert_eq!(banc.posee(), None);

        banc.touche(Key::L);
        let action = banc.glisser(
            Pos2::new(200.0, 150.0),
            Pos2::new(230.0, 160.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Choisie(rect(130, 110, 200, 100)));

        banc.touche(Key::L);
        let action = banc.glisser(
            Pos2::new(600.0, 300.0),
            Pos2::new(650.0, 340.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Choisie(rect(600, 300, 50, 40)));
        assert_eq!(banc.posee(), None);
    }

    /// Les poignées de la zone posée l'étirent, et elle reste posée : rien ne part avant
    /// `Entrée` (issue #83). Le coin bas droit tire les deux bords, le côté gauche le sien
    /// seul, et un bord ne dépasse ni l'écran ni le bord d'en face.
    #[test]
    fn les_poignees_etirent_la_zone_posee_sans_la_prendre() {
        let posee = rect(300, 200, 200, 100);
        let mut banc = Banc::new();
        verrou(&banc.commun).derniere = Some((0, posee));
        banc.touche(Key::L);
        let hors = 7.0;
        let coin = Pos2::new(500.0 + hors, 300.0 + hors);
        assert_eq!(
            banc.glisser(coin, coin + Vec2::new(40.0, 25.0), Modifiers::NONE),
            Action::Rien
        );
        assert_eq!(banc.posee(), Some((0, rect(300, 200, 240, 125))));
        let gauche = Pos2::new(300.0 - hors, 262.5);
        assert_eq!(
            banc.glisser(gauche, gauche + Vec2::new(-50.0, 30.0), Modifiers::NONE),
            Action::Rien
        );
        assert_eq!(banc.posee(), Some((0, rect(250, 200, 290, 125))));
        // Au-delà du bord d'en face, il reste un pixel ; au-delà de l'écran, son bord.
        let droite = Pos2::new(540.0 + hors, 262.5);
        banc.glisser(droite, Pos2::new(20.0, 262.5), Modifiers::NONE);
        assert_eq!(banc.posee(), Some((0, rect(250, 200, 1, 125))));
        let droite = Pos2::new(251.0 + hors, 262.5);
        banc.glisser(droite, Pos2::new(1279.0, 262.5), Modifiers::NONE);
        banc.glisser(
            Pos2::new(1272.0 + hors, 262.5),
            Pos2::new(1400.0, 262.5),
            Modifiers::NONE,
        );
        assert_eq!(banc.posee(), Some((0, rect(250, 200, 1030, 125))));
        assert_eq!(
            banc.touche(Key::Enter),
            Action::Choisie(rect(250, 200, 1030, 125))
        );
    }

    fn espace(pressed: bool) -> Event {
        Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    /// Le geste de ⇧⌘4 (issue #87) : Espace tenu pendant le tracé, la zone suit le pointeur
    /// sans changer de taille ; relâché, le tracé reprend. Le mode ne change pas.
    #[test]
    fn espace_pendant_le_trace_deplace_la_zone() {
        for touche in [None, Some(Key::T)] {
            let mut banc = Banc::new();
            if let Some(t) = touche {
                banc.touche(t);
            }
            let mode = banc.mode();
            let aller = |x: f32, y: f32| vec![Event::PointerMoved(Pos2::new(x, y))];
            banc.passe(aller(300.0, 200.0));
            banc.passe(vec![Banc::bouton(Pos2::new(300.0, 200.0), true)]);
            banc.passe(aller(400.0, 260.0));
            banc.passe(vec![espace(true)]);
            // Tenue, la touche se répète.
            banc.passe(vec![espace(true)]);
            banc.passe(aller(450.0, 290.0));
            banc.passe(aller(500.0, 300.0));
            banc.passe(vec![espace(false)]);
            assert_eq!(banc.mode(), mode);
            banc.passe(aller(520.0, 310.0));
            let action = banc.passe(vec![Banc::bouton(Pos2::new(520.0, 310.0), false)]);
            let attendue = rect(400, 240, 120, 70);
            match action {
                Action::Choisie(z) | Action::Texte { zone: z, .. } => assert_eq!(z, attendue),
                autre => panic!("{autre:?}"),
            }
        }
    }

    /// Espace tenu, un glisser déplace la zone posée d'où qu'il parte, et elle reste posée :
    /// sans Espace, le relâché la prendrait, ou en tracerait une autre. Espace ne fait plus
    /// perdre la zone posée en passant à la fenêtre.
    #[test]
    fn espace_deplace_la_zone_posee_et_la_laisse_posee() {
        let posee = rect(300, 200, 200, 100);
        for de in [Pos2::new(350.0, 250.0), Pos2::new(900.0, 500.0)] {
            let mut banc = Banc::new();
            verrou(&banc.commun).derniere = Some((0, posee));
            banc.touche(Key::L);
            banc.passe(vec![espace(true)]);
            assert_eq!(banc.mode(), Mode::Zone);
            let action = banc.glisser(de, de + Vec2::new(40.0, -30.0), Modifiers::NONE);
            banc.passe(vec![espace(false)]);
            assert_eq!(action, Action::Rien, "depuis {de:?}");
            let attendue = rect(340, 170, 200, 100);
            assert_eq!(banc.posee(), Some((0, attendue)));
            assert_eq!(banc.touche(Key::Enter), Action::Choisie(attendue));
        }
    }

    /// L'issue #87 : une zone posée, la barre des modes se tient contre elle ; sans zone, en
    /// haut de l'écran. Son menu reste dans l'écran.
    #[test]
    fn la_barre_des_modes_se_tient_contre_la_zone_posee() {
        for zone in [
            rect(500, 200, 200, 100),
            rect(500, 560, 200, 120),
            rect(0, 300, 60, 60),
        ] {
            let mut banc = Banc::new();
            verrou(&banc.commun).derniere = Some((0, zone));
            banc.touche(Key::L);
            let b = banc.barre();
            let (haut, bas) = (zone.y as f32, (zone.y + zone.hauteur) as f32);
            let ecart = (b.cadre.top() - bas).max(haut - b.cadre.bottom());
            assert!((0.0..=60.0).contains(&ecart), "{:?} pour {zone:?}", b.cadre);
            assert!(ECRAN.contains_rect(b.cadre), "{:?}", b.cadre);
            assert!(!b.pastille.intersects(b.cadre), "{:?}", b.pastille);
            let m = banc.menu();
            assert!(ECRAN.contains_rect(m.cadre), "{:?}", m.cadre);
        }
    }

    /// La consigne laisse voir l'écran qu'elle couvre : elle s'efface quand le pointeur s'en
    /// approche et pendant un tracé, et une zone se trace à travers elle.
    #[test]
    fn la_consigne_s_efface_devant_le_geste() {
        let mut banc = Banc::new();
        let b = banc.barre();
        banc.passe(vec![Event::PointerMoved(Pos2::new(300.0, 300.0))]);
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
        let dessus = b.pastille.center();
        banc.passe(vec![Event::PointerMoved(dessus)]);
        assert!(!banc.montre_la_barre(), "{:?}", banc.textes);
        banc.passe(vec![Event::PointerMoved(Pos2::new(300.0, 300.0))]);
        banc.passe(vec![Banc::bouton(Pos2::new(300.0, 300.0), true)]);
        banc.passe(vec![Event::PointerMoved(Pos2::new(350.0, 350.0))]);
        assert!(!banc.montre_la_barre(), "{:?}", banc.textes);
        banc.passe(vec![Banc::bouton(Pos2::new(350.0, 350.0), false)]);
        assert!(matches!(
            banc.glisser(dessus, dessus + Vec2::new(30.0, 20.0), Modifiers::NONE),
            Action::Choisie(_)
        ));
    }

    /// Un rapport imposé tient quand un coin s'étire : le coin d'en face ne bouge pas.
    #[test]
    fn un_coin_etire_garde_le_rapport_impose() {
        let mut banc = Banc::new();
        {
            let mut c = verrou(&banc.commun);
            c.derniere = Some((0, rect(300, 200, 160, 90)));
            c.contrainte = Contrainte::Rapport(16, 9);
        }
        banc.touche(Key::L);
        let coin = Pos2::new(460.0 + 7.0, 290.0 + 7.0);
        banc.glisser(coin, coin + Vec2::new(160.0, 20.0), Modifiers::NONE);
        let (_, z) = banc.posee().expect("la zone reste posée");
        assert_eq!((z.x, z.y), (300, 200));
        assert!(z.largeur > 160, "{z:?}");
        let rapport = z.largeur as f32 / z.hauteur as f32;
        assert!((rapport - 16.0 / 9.0).abs() < 0.02, "{z:?}");
    }

    /// Les modes se tiennent en haut de l'écran sous les trois systèmes, sous l'encoche d'un
    /// MacBook ; la consigne, en bas, dans sa pastille (issue #83).
    #[test]
    fn les_modes_sont_en_haut_et_la_consigne_en_bas() {
        let mut banc = Banc::new();
        let b = banc.barre();
        assert!(b.cadre.top() >= 40.0, "sous l'encoche : {:?}", b.cadre);
        assert!(b.cadre.bottom() < 110.0, "{:?}", b.cadre);
        assert!((b.cadre.center().x - 640.0).abs() < 1.0, "{:?}", b.cadre);
        assert!(b.consigne.y > 600.0, "{:?}", b.consigne);
    }

    /// `L` sans zone à reprendre ne pose rien, et le dit dans la barre.
    #[test]
    fn l_sans_derniere_zone_le_dit() {
        let mut banc = Banc::new();
        assert_eq!(banc.touche(Key::L), Action::Rien);
        assert_eq!(banc.posee(), None);
        assert!(
            banc.textes
                .iter()
                .any(|t| t == tr().selection.sans_derniere),
            "{:?}",
            banc.textes
        );
        assert_eq!(banc.touche(Key::Enter), Action::Rien);
    }

    /// Sur deux écrans, la zone posée est sur le sien ; les flèches et `Entrée`, reçues par
    /// la fenêtre qui a le clavier, la déplacent et la prennent là où elle est.
    #[test]
    fn la_zone_posee_se_prend_sur_son_ecran_depuis_celui_qui_a_le_clavier() {
        let mut banc = Banc::a_deux_ecrans(0);
        verrou(&banc.commun).derniere = Some((1, rect(10, 20, 100, 50)));
        banc.touche_sur(0, Key::L, Modifiers::NONE);
        banc.touche_sur(0, Key::ArrowRight, Modifiers::NONE);
        assert_eq!(
            banc.touche_sur(0, Key::Enter, Modifiers::NONE),
            (1, Action::Choisie(rect(11, 20, 100, 50)))
        );
    }

    /// La dernière zone se retrouve sur le même écran, et sur lui seul : un écran qui a
    /// changé de taille ou de place ne la reçoit pas.
    #[test]
    fn montage_une_fenetre_identifiable_se_deplace_une_ambiguite_redemande_la_zone() {
        let mut e = ecran();
        let mut z = DerniereZone::de(&e, e.fenetres[0].zone);
        z.fenetre = Some(("Notes".into(), "Billet".into()));
        let f = Fenetre {
            application: Some("Notes".into()),
            titre: Some("Billet".into()),
            cadre: [510., 200., 200., 100.],
        };
        e.fenetres[0].zone.x = 510;
        let ecrans = [e];
        assert_eq!(
            z.retrouver_prise(&ecrans, std::slice::from_ref(&f)),
            Some((0, ecrans[0].fenetres[0].zone, Some(0)))
        );
        assert!(z.retrouver_prise(&ecrans, &[f.clone(), f]).is_none());
        assert!(z.retrouver_prise(&ecrans, &[]).is_none());
    }

    #[test]
    fn la_derniere_zone_se_retrouve_sur_son_ecran() {
        let zone = rect(10, 20, 100, 50);
        let derniere = DerniereZone::de(&ecran_b(), zone);
        assert_eq!(derniere.retrouver(&[ecran(), ecran_b()]), Some((1, zone)));
        assert_eq!(derniere.retrouver(&[ecran()]), None);
        let texte = serde_json::to_string(&derniere).unwrap();
        let mut relue: DerniereZone = serde_json::from_str(&texte).unwrap();
        assert_eq!(relue.retrouver(&[ecran_b()]), Some((0, zone)));
        assert_eq!(relue.retrouver(&[ecran_b(), ecran_b()]), None);
        relue.zone.x = u32::MAX;
        assert_eq!(relue.retrouver(&[ecran_b()]), None);
        let mut deplace = ecran_b();
        deplace.ecran.cadre = Some([0.0, 720.0, 1280.0, 720.0]);
        assert_eq!(derniere.retrouver(&[ecran(), deplace]), None);
    }

    /// Une zone tracée ou lue devient la dernière zone, sur son écran ; une fenêtre, l'écran
    /// entier ou une annulation ne la changent pas — `L` reprend une zone, pas une fenêtre.
    #[test]
    fn seule_une_zone_tracee_ou_lue_devient_la_derniere() {
        let ecrans = [ecran(), ecran_b()];
        let avant = Some(DerniereZone::de(&ecrans[0], rect(1, 2, 3, 4)));
        let zone = rect(10, 20, 100, 50);
        for decision in [
            Action::Fenetre { zone, rang: 0 },
            Action::Ecran,
            Action::Annulee,
            Action::Rien,
        ] {
            assert_eq!(
                DerniereZone::apres(avant.clone(), Some((1, decision)), &ecrans),
                avant,
                "{decision:?}"
            );
        }
        assert_eq!(DerniereZone::apres(avant.clone(), None, &ecrans), avant);
        for decision in [
            Action::Choisie(zone),
            Action::Texte {
                zone,
                sur_une_ligne: true,
            },
        ] {
            assert_eq!(
                DerniereZone::apres(avant.clone(), Some((1, decision)), &ecrans),
                Some(DerniereZone::de(&ecrans[1], zone)),
                "{decision:?}"
            );
        }
    }

    /// Le menu des proportions s'ouvre par son bouton, et un rapport s'y choisit ; le bouton
    /// le montre ensuite.
    #[test]
    fn le_menu_des_proportions_fixe_un_rapport() {
        let mut banc = Banc::new();
        let bouton = banc.barre().place(PROPORTIONS).unwrap();
        assert_eq!(banc.clic(bouton.center()), Action::Rien);
        assert_eq!(verrou(&banc.commun).menu_ouvert, Some(Volet::Proportions));
        let m = banc.menu();
        let seize_neuviemes = m.choix[5].place;
        let k = m.choix[5].element;
        assert_eq!(k, Element::Choix(Contrainte::Rapport(16, 9)));
        assert_eq!(banc.clic(seize_neuviemes.center()), Action::Rien);
        assert_eq!(verrou(&banc.commun).contrainte, Contrainte::Rapport(16, 9));
        assert_eq!(verrou(&banc.commun).menu_ouvert, None);
        assert_eq!(banc.barre().reglages[0].libelle, "16:9");
        // Et le tracé le suit.
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(170.0, 40.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Choisie(rect(10, 20, 160, 90)));
    }

    /// `Échap` ferme le menu sans annuler la capture ; le suivant l'annule.
    #[test]
    fn echap_ferme_le_menu_sans_annuler() {
        let mut banc = Banc::new();
        let bouton = banc.barre().place(PROPORTIONS).unwrap();
        banc.clic(bouton.center());
        assert_eq!(banc.touche(Key::Escape), Action::Rien);
        assert_eq!(verrou(&banc.commun).menu_ouvert, None);
        assert_eq!(banc.touche(Key::Escape), Action::Annulee);
    }

    /// Un clic hors du menu le ferme, et ne trace rien : le relâché ne prend pas de zone.
    #[test]
    fn un_clic_hors_du_menu_le_ferme_sans_rien_prendre() {
        let mut banc = Banc::new();
        let bouton = banc.barre().place(PROPORTIONS).unwrap();
        banc.clic(bouton.center());
        let action = banc.glisser(
            Pos2::new(10.0, 20.0),
            Pos2::new(110.0, 70.0),
            Modifiers::NONE,
        );
        assert_eq!(action, Action::Rien);
        assert_eq!(verrou(&banc.commun).menu_ouvert, None);
    }

    /// La taille se tape dans les deux champs du menu, et s'impose par son bouton ou par
    /// `Entrée`. Tant qu'un champ a le clavier, les touches sont à lui : une lettre n'y change
    /// pas de mode, une flèche n'y déplace pas la zone posée, et `Entrée` y impose la taille —
    /// elle ne prend pas la zone posée.
    #[test]
    fn la_taille_tapee_s_impose() {
        // Ce qu'envoie un vrai clavier : la touche, puis le caractère qu'elle tape.
        let appui = |key: Key, modifiers: Modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        // Les champs s'ouvrent sur la taille de la dernière zone : tout choisir, puis taper.
        let tout_choisir = || vec![appui(Key::A, Modifiers::COMMAND)];
        for par_entree in [false, true] {
            let mut banc = Banc::new();
            let derniere = rect(10, 20, 100, 50);
            verrou(&banc.commun).derniere = Some((0, derniere));
            banc.touche(Key::L);
            assert_eq!(banc.posee(), Some((0, derniere)));
            let bouton = banc.barre().place(PROPORTIONS).unwrap();
            banc.clic(bouton.center());
            let m = banc.menu();
            assert_eq!(verrou(&banc.commun).saisie, ["100", "50"]);
            banc.clic(m.taille.as_ref().unwrap().champs[0].center());
            banc.passe(tout_choisir());
            banc.passe(vec![Event::Text("12".into())]);
            banc.passe(vec![
                appui(Key::F, Modifiers::NONE),
                Event::Text("f".into()),
            ]);
            banc.passe(vec![appui(Key::ArrowRight, Modifiers::NONE)]);
            banc.passe(vec![Event::Text("80".into())]);
            assert_eq!(banc.mode(), Mode::Zone, "F tapé dans un champ");
            assert_eq!(
                banc.posee(),
                Some((0, derniere)),
                "une flèche tapée dans un champ"
            );
            banc.clic(m.taille.as_ref().unwrap().champs[1].center());
            banc.passe(tout_choisir());
            banc.passe(vec![Event::Text("720".into())]);
            assert_eq!(verrou(&banc.commun).saisie, ["1280", "720"]);
            let action = if par_entree {
                banc.touche(Key::Enter)
            } else {
                banc.clic(m.taille.as_ref().unwrap().imposer.center())
            };
            assert_eq!(action, Action::Rien, "Entrée tapée dans un champ");
            assert_eq!(
                verrou(&banc.commun).contrainte,
                Contrainte::Taille(1280, 720)
            );
            assert_eq!(verrou(&banc.commun).menu_ouvert, None);
            assert_eq!(banc.posee(), Some((0, derniere)));
        }
    }

    /// La barre des modes se clique, et un clic sur elle ne capture rien de ce qu'elle
    /// couvre — ici, la grande fenêtre.
    #[test]
    fn la_barre_des_modes_change_de_mode_sans_rien_capturer() {
        let mut banc = Banc::new();
        let b = banc.barre();
        let zones: Vec<_> = banc.fige.fenetres.iter().map(|f| f.zone).collect();
        assert_eq!(
            fenetre_sous([b.cadre.center().x, b.cadre.center().y], &zones),
            Some(1),
            "la barre doit couvrir une fenêtre pour que le test dise quelque chose"
        );
        let fenetre = b.modes[1].1.center();
        assert_eq!(banc.clic(fenetre), Action::Rien);
        assert_eq!(banc.mode(), Mode::Fenetre);
        let b = banc.barre();
        let zone = b.modes[0].1.center();
        assert_eq!(banc.clic(zone), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
        // Entre deux de ses boutons : rien ne change, et rien ne se capture.
        let b = banc.barre();
        assert_eq!(banc.clic(entre_deux_boutons(&b)), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    /// L'issue #23 : sur deux écrans, la barre des modes paraît d'emblée sur celui où était
    /// le pointeur au moment du raccourci — avant qu'il ait bougé —, et pas sur le premier.
    #[test]
    fn la_barre_des_modes_parait_d_abord_sur_l_ecran_du_pointeur() {
        let mut banc = Banc::a_deux_ecrans(1);
        banc.passe_sur(0, Vec::new());
        assert!(!banc.montre_la_barre(), "{:?}", banc.textes);
        banc.passe_sur(1, Vec::new());
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
        // Le pointeur passe sur le premier écran : la barre le suit.
        banc.passe_sur(0, vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
    }

    /// L'écran que le pointeur quitte retire sa barre : il est repeint, faute de quoi il la
    /// garderait jusqu'à son prochain événement.
    #[test]
    fn l_ecran_que_le_pointeur_quitte_est_repeint() {
        let mut banc = Banc::a_deux_ecrans(0);
        let quitte = banc.fige.identifiant();
        // Ce qu'eframe reçoit pour repeindre une fenêtre : egui oublie en fin de passe les
        // fenêtres qu'il n'a pas montrées, et leurs demandes avec.
        let repeintes = Arc::new(Mutex::new(Vec::new()));
        let vers = Arc::clone(&repeintes);
        banc.ctx
            .set_request_repaint_callback(move |r| verrou(&vers).push(r.viewport_id));
        banc.passe_sur(1, Vec::new());
        assert!(!verrou(&repeintes).contains(&quitte));
        banc.passe_sur(1, vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(verrou(&repeintes).contains(&quitte));
    }

    /// Sous macOS, la fenêtre de l'écran où est le pointeur passe au premier plan : AppKit
    /// n'y règle le curseur, et n'y envoie le clavier, qu'à elle (issue #23).
    #[test]
    fn la_fenetre_ou_est_le_pointeur_passe_au_premier_plan() {
        let mut banc = Banc::new();
        verrou(&banc.commun).premier_plan_suit_le_pointeur = true;
        banc.au_premier_plan = Some(false);
        // Le pointeur hors de la fenêtre : rien.
        banc.passe(vec![Event::PointerGone]);
        assert!(!banc.premier_plan_demande);
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(banc.premier_plan_demande);
        // Déjà au premier plan : on ne le redemande pas.
        banc.au_premier_plan = Some(true);
        banc.passe(vec![Event::PointerMoved(Pos2::new(650.0, 360.0))]);
        assert!(!banc.premier_plan_demande);
    }

    /// Ailleurs que sous macOS, la fenêtre sous le pointeur reçoit pointeur et curseur sans
    /// être au premier plan, et y passer coûterait sous Windows un faux appui sur `Alt`.
    #[test]
    fn ailleurs_le_premier_plan_ne_suit_pas_le_pointeur() {
        let mut banc = Banc::new();
        assert_eq!(
            verrou(&banc.commun).premier_plan_suit_le_pointeur,
            cfg!(target_os = "macos")
        );
        verrou(&banc.commun).premier_plan_suit_le_pointeur = false;
        banc.au_premier_plan = Some(false);
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(!banc.premier_plan_demande);
    }

    /// L'issue #66 : la loupe écrit la couleur du pixel sous le pointeur, et C la copie, sans
    /// rien capturer. Sur un écran de densité 2, c'est un pixel de l'image entière, pas un
    /// point de l'écran : le point (100,7 ; 150,2) tombe sur le pixel (201, 300).
    #[test]
    fn la_loupe_ecrit_la_couleur_sous_le_pointeur_et_c_la_copie() {
        for (densite, pixel) in [(1, [100, 150]), (2, [201, 300])] {
            let mut banc = Banc::sur(ecran_code(densite));
            let attendue = couleur_du_pixel(&banc.fige, pixel[0], pixel[1]);
            banc.passe(vec![Event::PointerMoved(Pos2::new(100.7, 150.2))]);
            assert!(
                banc.textes.contains(&attendue.to_string()),
                "densité {densite} : {attendue} attendue dans {:?}",
                banc.textes
            );
            assert!(
                banc.textes
                    .iter()
                    .any(|t| t == tr().selection.copier_la_couleur)
            );
            assert_eq!(
                banc.touche(Key::C),
                Action::Couleur(attendue),
                "densité {densite}"
            );
            assert_eq!(banc.mode(), Mode::Zone);
        }
        // En mode texte aussi, où une zone se trace de même.
        let mut banc = Banc::sur(ecran_code(1));
        banc.touche(Key::T);
        banc.passe(vec![Event::PointerMoved(Pos2::new(300.0, 200.0))]);
        assert_eq!(
            banc.touche(Key::C),
            Action::Couleur(couleur_du_pixel(&banc.fige, 300, 200))
        );
    }

    /// La loupe et sa couleur se peignent par-dessus la barre des modes : le pointeur juste
    /// au-dessus d'elle, la loupe descend sur la barre, et c'est elle qu'on doit lire.
    #[test]
    fn la_couleur_se_peint_par_dessus_la_barre() {
        let mut banc = Banc::sur(ecran_code(1));
        let b = banc.barre();
        let ici = Pos2::new(b.cadre.center().x, b.cadre.top() - 20.0);
        banc.passe(vec![Event::PointerMoved(ici)]);
        let couleur = couleur_du_pixel(&banc.fige, ici.x as u32, ici.y as u32).to_string();
        let rang = |texte: &str| {
            banc.textes
                .iter()
                .position(|t| t == texte)
                .unwrap_or_else(|| panic!("« {texte} » absent de {:?}", banc.textes))
        };
        assert!(
            rang(&couleur) > rang(libelle(Mode::Texte)),
            "{:?}",
            banc.textes
        );
    }

    /// Le bas et la droite de l'écran sont encore l'écran : le dernier pixel, pas une
    /// lecture hors de l'image — qui ferait tomber la sélection.
    #[test]
    fn au_bord_de_l_ecran_c_copie_le_dernier_pixel() {
        for densite in [1, 2] {
            let mut banc = Banc::sur(ecran_code(densite));
            let dernier = couleur_du_pixel(&banc.fige, 1280 * densite - 1, 720 * densite - 1);
            banc.passe(vec![Event::PointerMoved(Pos2::new(1280.0, 720.0))]);
            assert_eq!(
                banc.touche(Key::C),
                Action::Couleur(dernier),
                "densité {densite}"
            );
        }
    }

    /// Sans loupe, pas de couleur : C ne fait rien en mode fenêtre ou écran, sur la barre des
    /// modes,
    /// ni pointeur hors de l'écran — et la sélection reste ouverte, dans son mode.
    #[test]
    fn sans_loupe_c_ne_copie_rien() {
        let mut banc = Banc::new();
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        banc.touche(Key::W);
        assert_eq!(banc.touche(Key::C), Action::Rien);
        assert_eq!(banc.mode(), Mode::Fenetre);
        assert!(
            !banc.textes.iter().any(|t| t.starts_with('#')),
            "{:?}",
            banc.textes
        );

        banc.touche(Key::W);
        banc.touche(Key::F);
        assert_eq!(banc.touche(Key::C), Action::Rien);
        assert_eq!(banc.mode(), Mode::Ecran);
        banc.touche(Key::F);
        let b = banc.barre();
        banc.passe(vec![Event::PointerMoved(entre_deux_boutons(&b))]);
        assert_eq!(banc.touche(Key::C), Action::Rien);

        banc.passe(vec![Event::PointerGone]);
        assert_eq!(banc.touche(Key::C), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    #[test]
    fn multizone_garde_les_traces_et_valide_uniquement_a_entree() {
        let mut b = Banc::sur(ecran_code(1));
        b.touche(Key::Z);
        assert_eq!(b.mode(), Mode::Multizone);
        assert_eq!(b.touche(Key::Enter), Action::Rien);
        for x in [100., 800.] {
            assert_eq!(
                b.glisser(
                    Pos2::new(x, 200.),
                    Pos2::new(x + 100., 240.),
                    Modifiers::NONE
                ),
                Action::Rien
            );
        }
        b.touche(Key::ArrowRight);
        b.touche_sur(0, Key::ArrowDown, Modifiers::ALT);
        b.touche(Key::Delete);
        b.touche_sur(0, Key::Z, Modifiers::CTRL);
        b.touche_sur(0, Key::PageUp, Modifiers::CTRL);
        assert_eq!(
            b.touche_sur(0, Key::Enter, Modifiers::CTRL).1,
            Action::Montage
        );
        assert!(presse_papiers(&b));
        let im = verrou(&b.commun).montage().unwrap();
        assert_eq!((im.largeur(), im.hauteur()), (100, 93));
        assert_eq!(im.pixel(0, 0), b.fige.image.pixel(801, 200));
        assert_eq!(im.pixel(0, 53), b.fige.image.pixel(100, 200));
    }

    #[test]
    fn multizone_deplace_et_etire_chaque_zone_sans_la_prendre() {
        let mut b = Banc::sur(ecran_code(1));
        b.touche(Key::Z);
        let glisser =
            |b: &mut Banc, x, y, u, v| b.glisser(Pos2::new(x, y), Pos2::new(u, v), Modifiers::NONE);
        glisser(&mut b, 100., 140., 220., 200.);
        glisser(&mut b, 160., 170., 200., 200.);
        glisser(&mut b, 260., 230., 280., 240.);
        assert_eq!(b.touche(Key::Enter), Action::Montage);
        assert!(!presse_papiers(&b));
        let im = verrou(&b.commun).montage().unwrap();
        assert_eq!((im.largeur(), im.hauteur()), (140, 70));
        assert_eq!(im.pixel(0, 0), b.fige.image.pixel(140, 170));
    }

    #[test]
    fn multizone_deux_ecrans_au_clavier_ou_annulation_sans_sortie() {
        let mut b = Banc::a_deux_ecrans(0);
        let bouton = b.barre().modes[6].1.center();
        b.clic(bouton);
        assert_eq!(b.mode(), Mode::Multizone);
        b.touche(Key::N);
        b.touche(Key::E);
        b.touche(Key::N);
        assert_eq!(
            b.touche_sur(1, Key::Enter, Modifiers::NONE).1,
            Action::Montage
        );
        assert_eq!(verrou(&b.commun).montage().unwrap().hauteur(), 300);
        let mut b = Banc::new();
        b.touche(Key::Z);
        b.touche(Key::N);
        assert_eq!(b.touche(Key::Escape), Action::Annulee);
        assert!(verrou(&b.commun).montage().is_none());
    }

    #[test]
    fn echap_annule_dans_chaque_mode() {
        let mut banc = Banc::new();
        assert_eq!(banc.touche(Key::Escape), Action::Annulee);
        for lettre in [Key::W, Key::F, Key::T] {
            banc.touche(lettre);
            assert_eq!(banc.touche(Key::Escape), Action::Annulee);
        }
    }
}
