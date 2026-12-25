//! La fenêtre de l'éditeur : ce qui dépend d'egui (ADR 0008). Elle lit la souris et le
//! clavier, les passe à [`Edition`], et affiche l'image que rend le cœur — elle n'ajoute que
//! le cadre de la sélection et le champ de saisie du texte.
//!
//! Elle s'ouvre depuis la chaîne (issue #8) — « Annoter » sur la vignette, ou le menu —,
//! dans une fenêtre à elle : [`Appli::fenetre`] la décrit, [`Appli::afficher`] la dessine
//! et dit si elle reste ouverte.
//!
//! La bibliothèque y tient dans un tiroir, à gauche sous les barres — issue #15 : le
//! gestionnaire de la fenêtre de la bibliothèque, en [`crate::gestionnaire::Forme::Tiroir`].
//! Un clic y ouvre une capture par le même chemin qu'« Ouvrir » : ce qui n'est pas
//! enregistré n'est jamais perdu sans qu'on l'ait dit.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use ccraft_coeur::{
    Alignement, Annotation, Configuration, Cote, Document, Emprise, FormeDeBulle, FormeEtape,
    ImageRvba, Lien, NOM_MAX_DE_THEME, OPACITE_PLEINE, Point, ProfilDeFleche, Queue, RectPx,
    Silhouette, SortieDeLImage, THEME_PAR_DEFAUT, THEMES_MAX, Theme, meme_nom,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Event, Frame, Id, Key, KeyboardShortcut,
    Layout, Margin, Modifiers, Order, Pos2, Rect, RichText, Sense, Shadow, Stroke, StrokeKind,
    TextEdit, TextureFilter, TextureOptions, TextureWrapMode, UiBuilder, Vec2, emath,
};

use crate::apparence;
use crate::appkit;
use crate::cadres::{self, ReglagesCadre, Style, palette_du_cadre};
use crate::chrome::{self, Apercu, Element, Evenement, Genre, Groupe, Menu, Reglage, Section};
use crate::composants::{self, Message, Reponse};
use crate::configuration::{self, Partage, Tampon};
use crate::dialogues::{self, Dialogue, Place};
use crate::styles::{self, Styles, refus_du_nom};

/// La clé du bouton Copier de l'éditeur, qui confirme la copie d'une coche.
const COPIE: &str = "copier-editeur";

// Les clés des groupes du chrome de l'éditeur (ADR 0024).
const DEBUT: &str = "debut";
const HISTORIQUE: &str = "historique";
const OUTILS: &str = "outils";
const EXPORTER: &str = "exporter";
const COPIER: &str = "copier";
const AUTRES_SORTIES: &str = "autres-sorties";
const MENU_SORTIES: &str = "menu-sorties";
const SUPPRIMER: &str = "supprimer";
const ZONE: &str = "zone";
const COULEUR: &str = "couleur";
const FORME_ETAPE: &str = "forme-etape";
const MOTIF: &str = "motif";
const TAILLE: &str = "taille";
const NUMERO: &str = "numero";
const STYLE: &str = "style";
const COULEUR_DU_CADRE: &str = "couleur-du-cadre";
const TAILLE_DU_CADRE: &str = "taille-du-cadre";
const BASCULES_DU_CADRE: &str = "bascules-du-cadre";
const COTES: &str = "cotes";
const FLECHE: &str = "fleche";
const STYLE_DE_FLECHE: &str = "style-de-fleche";

/// Un style de flèche du menu : un profil, une courbure et une double pointe, donnés d'un
/// seul geste (issue #75, ADR 0055). Les bascules les changent ensuite un à un.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AllureDeFleche {
    profil: ProfilDeFleche,
    courbe: bool,
    double: bool,
    icone: Icone,
}

impl AllureDeFleche {
    /// Ce style est-il celui de cette flèche ?
    fn est_celui_de(&self, annotation: &Annotation) -> bool {
        matches!(annotation, Annotation::Fleche { profil, milieu, double, .. }
            if *profil == self.profil && milieu.is_some() == self.courbe && *double == self.double)
    }
}

/// La flèche classique de Capture-Craft, puis les quatre styles de CleanShot : Standard,
/// Fancy, Curved, Double. Le profil ouvert de la 0.13 n'y est plus : il se lit et se dessine
/// encore, mais le chevron le remplace.
const STYLES_DE_FLECHE: [AllureDeFleche; 5] = [
    AllureDeFleche {
        profil: ProfilDeFleche::Classique,
        courbe: false,
        double: false,
        icone: Icone::FlechePleine,
    },
    AllureDeFleche {
        profil: ProfilDeFleche::Effile,
        courbe: false,
        double: false,
        icone: Icone::FlecheEffilee,
    },
    AllureDeFleche {
        profil: ProfilDeFleche::Elegant,
        courbe: false,
        double: false,
        icone: Icone::FlecheElegante,
    },
    AllureDeFleche {
        profil: ProfilDeFleche::Chevron,
        courbe: true,
        double: false,
        icone: Icone::FlecheEnArc,
    },
    AllureDeFleche {
        profil: ProfilDeFleche::Chevron,
        courbe: true,
        double: true,
        icone: Icone::FlecheEnArcDouble,
    },
];
const STYLE_DE_TEXTE: &str = "style-de-texte";
const SILHOUETTE: &str = "silhouette";
const DEGRADE_DU_CADRE: &str = "degrade-du-cadre";
const FORME_DE_BULLE: &str = "forme-de-bulle";
const QUEUE: &str = "queue";
const HABILLAGE: &str = "habillage";
const ALIGNEMENT: &str = "alignement";
const LIEN: &str = "lien";
const ALIGNER: &str = "aligner";
const REPARTIR: &str = "repartir";
const REFERENCE: &str = "reference";
const ECART: &str = "ecart";
const MENU_COULEUR: &str = "menu-couleur";
const MENU_STYLE: &str = "menu-style";
const MENU_TAILLE: &str = "menu-taille";
const MENU_DISPOSITION: &str = "menu-disposition";
const OPACITE: &str = "opacite";
const OMBRE: &str = "ombre";
const MENU_THEME: &str = "menu-theme";
const THEMES: &str = "themes";
const GESTES_DU_THEME: &str = "gestes-du-theme";
/// Les réglages de la barre qui font le style d'un outil : ce qu'on y choisit va au style des
/// outils réglés (ADR 0046). La forme d'une zone, le numéro d'une étape n'en sont pas ; ni le
/// choix d'un outil ou d'un thème, qui changent les réglages sans rien choisir.
const CLES_DU_STYLE: [&str; 15] = [
    COULEUR,
    TAILLE,
    FORME_ETAPE,
    MOTIF,
    FLECHE,
    STYLE_DE_FLECHE,
    STYLE_DE_TEXTE,
    SILHOUETTE,
    FORME_DE_BULLE,
    QUEUE,
    HABILLAGE,
    ALIGNEMENT,
    LIEN,
    OPACITE,
    OMBRE,
];
const MASQUAGE_ASSISTE: &str = "masquage-assiste";
const ROGNAGE: &str = "rognage";

/// Les opacités d'un tampon que propose la barre, en pourcents, dans l'ordre de
/// `Icone::Opacite`.
const OPACITES: [u8; 4] = [OPACITE_PLEINE, 75, 50, 25];

/// La mise en page de la toile (issues #47, #49) : ce qu'on y montre, ce qui aimante, et
/// par rapport à quoi s'alignent les annotations choisies. Elle vaut pour la session.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Disposition {
    regles: bool,
    grille: bool,
    /// Le pas de la grille, en pixels de l'image.
    pas: u32,
    aimant: bool,
    reference: Reference,
    /// L'écart d'une répartition, en pixels ; à zéro, des vides égaux.
    ecart: u32,
}

impl Default for Disposition {
    fn default() -> Self {
        Disposition {
            regles: false,
            grille: false,
            pas: 20,
            aimant: true,
            reference: Reference::Selection,
            ecart: 0,
        }
    }
}

/// L'épaisseur des règles, en points d'écran.
const EPAISSEUR_DES_REGLES: f32 = 18.0;
/// La couleur des repères, et celle des lignes de rappel de l'aimant.
const COULEUR_DES_REPERES: Color32 = Color32::from_rgb(0x1f, 0xb6, 0xd6);
const COULEUR_DES_RAPPELS: Color32 = Color32::from_rgb(0xff, 0x3d, 0x9a);
use crate::dalles::Dalles;
use crate::fichiers::{self, Ouvert};
use crate::flottant;
use crate::gestionnaire::{
    Gestionnaire, LARGEUR_DU_TIROIR, LARGEUR_DU_TIROIR_MAX, LARGEUR_DU_TIROIR_MIN, Requete,
};
use crate::icones::{self, Icone};
use crate::langue::tr;
use crate::masquage_assiste::{self, Masquage};
use crate::mise_en_page::{Aimant, Axe, Bord, Prise, Reference};
use crate::modele::{
    ECART_DE_LA_ROTATION, Edition, FormeDeZone, Habit, Motif, Outil, Reglages, SaisieDuRognage,
    StyleTexte, Taille, gabarit_de, palette, poignee, poignees_de,
};
use crate::plateforme;
use crate::rendu::Rendeur;
use crate::tampons::{self, Demande, Issue};
use crate::textes;
use crate::volante::Volante;
use crate::vue::{self, Commande, Geometrie, Placement, Vue};

mod espaces;
pub(crate) mod partage;
mod profils;
mod retenue;
mod studio;
pub mod sur_l_ecran;
pub(crate) use profils::nom_du_profil;
use profils::{AUTRES_OUTILS, PERSONNALISER, PROFILS};

/// La texture de la capture : lissée quand l'image est réduite, pixel pour pixel quand elle
/// est agrandie — comme `ccraft reperer --zone` : zoomé, on voit où s'arrête un masque
/// (issue #56).
const TEXTURE_DE_LA_CAPTURE: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: None,
};

/// L'air entre le haut de la toile et les réglages de l'outil.
const HAUT_DES_REGLAGES: f32 = 14.0;

/// Ce que l'outil « Recadrer » pose sur la part de l'image qu'on ne garde pas : le voile de la
/// sélection d'une zone.
const VOILE_DU_ROGNAGE: Color32 = Color32::from_black_alpha(143);

/// Une capture ouverte dans la fenêtre.
struct Capture {
    ouvert: Ouvert,
    /// Le fichier qu'on a ouvert, s'il en vient d'un.
    depuis: Option<PathBuf>,
    edition: Edition,
    texture: Option<Dalles>,
    /// Le dernier aperçu demandé au fil de rendu.
    demande: Option<Document>,
    /// Les rendus antérieurs à ce numéro appartiennent à une autre capture.
    premiere_generation: u64,
    affichee: u64,
    erreur_apercu: Option<String>,
    /// Où l'image d'origine est affichée, et combien de points d'écran fait un pixel de
    /// l'image. Avec un cadre, l'image affichée est plus grande : ce rectangle n'en est que
    /// la part qui vient de l'origine, celle où pointent les annotations.
    cadre: Option<(Rect, f32)>,
    /// Où ce qu'on garde de l'origine se pose dans l'image affichée, et si celle-ci a un
    /// cadre — d'après le rendu affiché, pas le dernier demandé.
    emprise: Emprise,
    encadree: bool,
    /// Ce que le rendu affiché garde de l'origine (ADR 0059) : toute, sans rognage.
    gardee: RectPx,
    /// Ce qu'on gardait en prenant l'outil « Recadrer » : Échap le rend.
    rognage_d_avant: Option<RectPx>,
    /// La taille de l'image d'origine du rendu affiché : un assemblage la change avant que
    /// son rendu arrive, et le pointeur doit se rapporter à l'image qu'on voit.
    origine_affichee: (u32, u32),
    /// La part visible de l'image affichée, cadre compris : les bords où une image déposée
    /// s'accole (ADR 0036).
    image_a_l_ecran: Option<Rect>,
    /// Ce que la toile en montre : son zoom, et quelle part (issue #56).
    vue: Vue,
    /// Ce que le clavier et la barre d'état demandent à la vue, que la toile applique.
    commandes: Vec<Commande>,
    /// Un glisser à Espace tenu est en cours : il déplace l'image, il ne trace rien.
    main: bool,
    /// Une capture faite pour le presse-papiers seulement (issue #73), que rien n'a encore
    /// écrite. `None` une fois enregistrée dans la bibliothèque.
    volante: Option<EnMemoire>,
    /// Ne peut que devenir plus restrictif au cours de cette capture.
    confidentielle: bool,
    prise: Option<crate::selection::DerniereZone>,
    /// Une prise défilante, multizone ou actualisée que rien n'a encore écrite : la quitter la
    /// perd, même sans annotation.
    nouvelle_revision: bool,
    /// Ce que les pages y ont lu : les rouvrir ne relit que ce qui a changé.
    lecture_des_pages: crate::defilement::LectureDesPages,
}

/// Une capture faite pour le presse-papiers seulement, ouverte dans l'éditeur (issue #73,
/// ADR 0053) : l'instant qui la nommera si on l'enregistre, et le document dont l'image est
/// au presse-papiers. En partant sans l'avoir enregistrée, l'éditeur copie l'image annotée
/// — sauf si elle y est déjà.
struct EnMemoire {
    quand: ccraft_coeur::Horodatage,
    copiee: Document,
}

impl Capture {
    fn nouvelle(ouvert: Ouvert, depuis: Option<PathBuf>, premiere_generation: u64) -> Self {
        let origine = &ouvert.document.origine;
        let gardee = ouvert.document.zone_gardee();
        let rognage_d_avant = ouvert.document.rognage;
        let emprise = Emprise::sans_cadre(gardee.largeur, gardee.hauteur);
        let origine_affichee = (origine.largeur, origine.hauteur);
        Capture {
            edition: Edition::nouvelle(ouvert.document.clone()),
            ouvert,
            depuis,
            texture: None,
            demande: None,
            premiere_generation,
            affichee: 0,
            erreur_apercu: None,
            cadre: None,
            emprise,
            encadree: false,
            gardee,
            rognage_d_avant,
            origine_affichee,
            image_a_l_ecran: None,
            vue: Vue::default(),
            commandes: Vec::new(),
            main: false,
            volante: None,
            confidentielle: false,
            prise: None,
            nouvelle_revision: false,
            lecture_des_pages: Default::default(),
        }
    }

    /// D'où elle a été prise, si on le sait.
    fn zone(&self) -> Option<crate::selection::DerniereZone> {
        let origine = &self.edition.document().origine;
        (self.prise.clone()).or_else(|| crate::selection::DerniereZone::connue(origine))
    }

    /// La capture elle-même se perdrait, pas seulement ses annotations.
    fn nulle_part(&self) -> bool {
        self.nouvelle_revision && self.ouvert.chemin.is_none()
    }

    /// Ce qu'on perdrait à la quitter : des modifications non enregistrées — ou, pour une
    /// capture faite pour le presse-papiers, une image annotée qui n'y est pas encore.
    fn a_perdre(&self) -> bool {
        if self.nulle_part() {
            return true;
        }
        match &self.volante {
            Some(volante) => volante.copiee != *self.edition.document(),
            None => self.edition.est_modifie(),
        }
    }

    /// L'image visible de la bibliothèque qu'elle est : celle de son document, ou, pour
    /// une image sans document, le fichier ouvert.
    fn visible(&self) -> Option<&Path> {
        self.ouvert.visible.as_deref().or(self.depuis.as_deref())
    }
}

/// Copie l'image annotée : par le presse-papiers du système, qui dit s'il la refuse.
#[cfg(not(test))]
fn copier_l_image(ctx: &egui::Context, image: &ImageRvba, nom: &str) -> Result<(), String> {
    plateforme::copier_image(ctx, image, None, nom)
}

#[cfg(test)]
thread_local! {
    /// L'essai demande que la copie soit refusée, comme un presse-papiers occupé.
    static COPIE_REFUSEE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sous test, par celui d'egui, sur les trois systèmes : les essais lisent ce qu'il reçoit,
/// et n'écrasent pas le presse-papiers de la machine — celui du Mac, où ils tournent aussi.
#[cfg(test)]
fn copier_l_image(ctx: &egui::Context, image: &ImageRvba, _nom: &str) -> Result<(), String> {
    if COPIE_REFUSEE.get() {
        return Err("presse-papiers occupé".into());
    }
    plateforme::copier_image_d_essai(ctx, image);
    Ok(())
}

/// Le titre de l'éditeur sans capture. Il diffère de celui de la fenêtre principale,
/// « Capture-Craft » : un glisser depuis le tiroir retrouve sa fenêtre par son titre.
/// Le titre de l'éditeur sans capture ouverte.
fn titre_sans_capture() -> String {
    textes::titre_de_fenetre(tr().editeur.nom)
}

/// Où l'éditeur se souvient, le temps que l'application tourne, du tiroir ouvert ou fermé.
fn id_du_tiroir() -> Id {
    Id::unique("tiroir-de-la-bibliotheque-ouvert")
}

enum Source {
    Fichier(PathBuf),
    Image(ImageRvba),
    /// Une capture faite pour le presse-papiers seulement (issue #73) : en mémoire.
    Volante(Arc<Volante>),
    Actualisee(Box<crate::actualisation::Prise>),
    Mesures(Box<crate::actualisation::Prise>),
}

/// Ce qui attend une réponse à « enregistrer les modifications ? ».
enum EnAttente {
    Fermer,
    Ouvrir(Source),
}

/// Ce que fera la réponse au dialogue de fichiers (A-23).
enum SuiteDuDialogue {
    Ouvrir,
    Comparer,
    /// Placer l'image collée, l'enregistrer, puis faire ce qui attendait qu'elle le soit.
    Enregistrer(Option<EnAttente>),
    /// Écrire cette image, aplatie quand on l'a demandée, au filigrane de ce tampon.
    Exporter(ImageRvba, Tampon, u64),
}

pub struct Appli {
    poste: espaces::Poste,
    contexte: egui::Context,
    controle_en_cours: Arc<std::sync::Mutex<()>>,
    /// La fenêtre où il se dessine : la sienne, ou celle de l'écran figé.
    fenetre: egui::ViewportId,
    /// Sur l'écran figé (ADR 0060) : sans fenêtre à lui, sans fichier et sans bibliothèque.
    session: Option<sur_l_ecran::Session>,
    rendeur: Rendeur,
    capture: Option<Capture>,
    outil: Outil,
    /// Les réglages de l'outil en main : son style, et ce qui n'est à aucun outil.
    reglages: Reglages,
    /// Le style de chaque outil (issue #64, ADR 0046) : celui du thème en cours, et ce que la
    /// barre y a changé depuis.
    styles: Styles,
    profils: ccraft_coeur::Profils,
    personnalisation: Option<profils::Personnalisation>,
    apercu_partage: Option<partage::Verification>,
    comparaison: Option<crate::comparaison::Comparaison>,
    illustration: Option<crate::illustration::Atelier>,
    maquette: Option<crate::maquette::Atelier>,
    pagination: Option<crate::defilement::Pagination>,
    mesures: Option<crate::mesures::Inspecteur>,
    pub(crate) recette: Option<crate::recette::Atelier>,
    synthese: Option<crate::synthese::Atelier>,
    relecture: Option<Box<crate::relecture::Atelier>>,
    diffusion: Option<Box<crate::diffusion::Atelier>>,
    extraction: Option<crate::extraction::Atelier>,
    studio: Option<crate::studio::Atelier>,
    pub(crate) montage: Option<crate::montage::Atelier>,
    pub(crate) actualisation: Option<crate::actualisation::Actualisation>,
    choix_du_depot: Option<(PathBuf, Option<Cote>)>,
    pub(crate) recapturer: bool,
    /// Le thème en cours, tel que la configuration le donnait à sa dernière lecture : ce que
    /// « Enregistrer dans » remplace, et à quoi les styles se comparent.
    theme: Theme,
    /// Les thèmes de la configuration, lus à sa génération `generation_des_themes`.
    themes: Vec<Theme>,
    generation_des_themes: u64,
    /// Le dialogue « Nouveau thème… », ouvert : le nom qu'on y tape.
    nouveau_theme: Option<String>,
    /// Le dernier style de cadre choisi, et ses réglages : ce que le cadre d'un document
    /// ne dit pas — la couleur d'un autre style — en vient.
    reglages_cadre: ReglagesCadre,
    /// Le damier qui dit, sous une image encadrée, où elle est transparente.
    damier: Option<egui::TextureHandle>,
    message: Option<Message>,
    en_attente: Option<EnAttente>,
    /// Ce qui s'ouvrira dès que l'éditeur sera libre : une prise en mémoire dont l'enregistrement
    /// qui la précédait ne s'est pas fait, ou une capture demandée pendant une composition.
    a_reprendre: Option<Source>,
    /// Ce qu'on a demandé, et que la question de l'atelier ouvert fait attendre.
    apres_l_atelier: Option<EnAttente>,
    /// Le dialogue de fichiers ouvert.
    dialogue: Option<Dialogue<SuiteDuDialogue>>,
    /// Ce qu'on a demandé pendant qu'un dialogue était ouvert : fait une fois qu'on y a
    /// répondu. Sa réponse vaut pour la capture qui l'a demandé, qui ne change donc pas d'ici
    /// là.
    apres_le_dialogue: Option<EnAttente>,
    fermeture_permise: bool,
    titre: String,
    donner_le_focus_au_texte: bool,
    /// Où est la toile, pour y poser le bandeau des messages.
    zone_toile: Option<Rect>,
    /// La fenêtre doit se fermer : sa fermeture a été demandée, et rien n'est à perdre.
    fermer: bool,
    /// L'image visible de la bibliothèque que le dernier enregistrement a réécrite : la
    /// vignette qui la montre la relit.
    visible_reecrite: Option<PathBuf>,
    garde_catalogue: Option<crate::catalogue::Verrou>,
    /// Le tiroir de la bibliothèque, ou ce qui l'empêche : pas de dossier Images.
    tiroir: Result<Gestionnaire, String>,
    /// La racine de la bibliothèque, où s'enregistre une capture faite pour le presse-papiers
    /// (issue #73) — dans le projet en cours.
    racine: Result<PathBuf, String>,
    /// En partant d'une capture faite pour le presse-papiers, la copie de son image annotée a
    /// échoué : la question d'enregistrer se pose, comme pour toute modification.
    copie_refusee: bool,
    tiroir_ouvert: bool,
    /// Le tiroir a demandé la fenêtre de la bibliothèque : la chaîne l'ouvre.
    bibliotheque_demandee: bool,
    /// Le filigrane que portent la copie, l'export et l'image visible (ADR 0020).
    configuration: Partage,
    disposition: Disposition,
    /// Le tiroir des tampons, à droite, ouvert avec l'outil tampon (issue #53).
    tampons: tampons::Tiroir,
    /// Le dialogue du détourage, ouvert sur la zone que l'outil tampon a tracée.
    detourage: Option<tampons::Detourage>,
    /// Le masquage assisté de la capture ouverte, son panneau à droite (issue #62).
    masquage: Option<Masquage>,
}

impl Appli {
    /// L'éditeur, vide. L'apparence doit déjà être installée sur `ctx`. `racine` : celle de
    /// la bibliothèque, que montre le tiroir ; `configuration` : le filigrane.
    pub fn new(
        ctx: &egui::Context,
        a_ouvrir: Option<PathBuf>,
        racine: Result<PathBuf, String>,
        configuration: Partage,
    ) -> Self {
        let fenetre = Appli::identifiant();
        let tiroir = racine
            .as_ref()
            .ok()
            .map(|racine| Gestionnaire::en_tiroir(ctx, racine, fenetre, configuration.clone()));
        let mut appli = Appli::dans(ctx, fenetre, racine, tiroir, configuration);
        if let Some(chemin) = a_ouvrir {
            appli.charger(Source::Fichier(chemin));
        }
        appli
    }

    /// L'éditeur vide, dessiné dans `fenetre` : c'est elle que réveillent ses autres fils.
    fn dans(
        ctx: &egui::Context,
        fenetre: egui::ViewportId,
        racine: Result<PathBuf, String>,
        tiroir: Option<Gestionnaire>,
        configuration: Partage,
    ) -> Self {
        // L'éditeur s'ouvre sur le thème en cours.
        let (theme, themes, generation_des_themes) = lire_les_themes(&configuration);
        let profils = configuration.profils();
        let styles = Styles::du_theme(
            profils.liste[profils.actif]
                .styles
                .as_ref()
                .unwrap_or(&theme),
        );
        Appli {
            poste: espaces::Poste::ouvrir(&configuration),
            contexte: ctx.clone(),
            controle_en_cours: Arc::default(),
            fenetre,
            session: None,
            rendeur: Rendeur::lancer(ctx.clone(), fenetre),
            capture: None,
            outil: Outil::Fleche,
            reglages: styles.reglages_de(Outil::Fleche, &Reglages::default()),
            styles,
            profils,
            personnalisation: None,
            apercu_partage: None,
            comparaison: None,
            illustration: None,
            maquette: None,
            pagination: None,
            mesures: None,
            recette: None,
            synthese: None,
            relecture: None,
            diffusion: None,
            extraction: None,
            studio: None,
            montage: None,
            actualisation: None,
            choix_du_depot: None,
            recapturer: false,
            theme,
            themes,
            generation_des_themes,
            nouveau_theme: None,
            reglages_cadre: ReglagesCadre::default(),
            damier: None,
            message: None,
            en_attente: None,
            a_reprendre: None,
            apres_l_atelier: None,
            dialogue: None,
            apres_le_dialogue: None,
            fermeture_permise: false,
            titre: String::new(),
            donner_le_focus_au_texte: false,
            zone_toile: None,
            fermer: false,
            visible_reecrite: None,
            garde_catalogue: None,
            tiroir: match (tiroir, &racine) {
                (Some(tiroir), _) => Ok(tiroir),
                (None, racine) => Err(racine.clone().err().unwrap_or_default()),
            },
            racine,
            copie_refusee: false,
            tiroir_ouvert: ctx.data(|d| d.get_temp(id_du_tiroir())).unwrap_or(true),
            bibliotheque_demandee: false,
            configuration,
            disposition: Disposition::default(),
            tampons: tampons::Tiroir::default(),
            detourage: None,
            masquage: None,
        }
    }

    /// L'identifiant de la fenêtre de l'éditeur.
    pub fn identifiant() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("editeur")
    }

    /// La fenêtre de l'éditeur, à sa création.
    pub fn fenetre() -> egui::ViewportBuilder {
        let fenetre = egui::ViewportBuilder::default()
            .with_title(titre_sans_capture())
            .with_app_id(crate::plateforme::APPLICATION)
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([apparence::mesures().largeur_min_editeur, 420.0])
            .with_drag_and_drop(true);
        apparence::barre_de_titre(fenetre)
    }

    /// Ouvre un fichier — en demandant d'abord d'enregistrer ce qui doit l'être.
    pub fn ouvrir_fichier(&mut self, chemin: &Path) {
        self.ouvrir(Source::Fichier(chemin.to_path_buf()));
    }

    /// Une prise défilante ou multizone à vérifier dans l’éditeur avant toute sortie.
    pub(crate) fn ouvrir_prise_en_memoire(&mut self, p: crate::actualisation::Prise) {
        self.ouvrir(Source::Actualisee(Box::new(p)));
    }
    pub(crate) fn ouvrir_mesures(&mut self, p: crate::actualisation::Prise) {
        self.ouvrir(Source::Mesures(Box::new(p)));
    }
    fn mesurer(&mut self, direct: bool) {
        if let Some(c) = &self.capture {
            match crate::mesures::Inspecteur::nouveau(
                c.edition.document(),
                &c.ouvert.origine,
                self.confidentielle(),
                &self.configuration,
                direct,
            ) {
                Some(a) => self.mesures = Some(a),
                None => self.signaler(tr().maquette.illisible.to_owned()),
            }
        }
    }
    pub fn ouvrir_la_volante(&mut self, volante: Arc<Volante>) {
        self.ouvrir(Source::Volante(volante));
    }

    /// Des modifications attendent d'être enregistrées.
    #[cfg(test)]
    pub fn est_modifie(&self) -> bool {
        self.capture
            .as_ref()
            .is_some_and(|c| c.edition.est_modifie())
    }

    /// Ce qu'on perdrait à quitter la capture ouverte ([`Capture::a_perdre`]).
    fn a_perdre(&self) -> bool {
        match (&self.capture, &self.session) {
            (Some(c), Some(session)) => self.a_perdre_sur_l_ecran(session, c),
            (Some(c), None) => c.a_perdre(),
            (None, _) => false,
        }
    }

    /// Demande la fermeture, comme le bouton de la fenêtre : la question d'enregistrer est
    /// posée s'il le faut.
    pub fn demander_la_fermeture(&mut self) {
        if let Some(a) = &mut self.montage {
            a.demander_fermeture();
            return;
        }
        if self.dialogue_ouvert() {
            self.apres_le_dialogue = Some(EnAttente::Fermer);
        } else if self.studio.as_mut().is_some_and(|a| a.retenir()) {
            // Le Studio dit ce qui se perdrait, et reprend la fermeture une fois refermé.
        } else if !self.abandonne_l_atelier() && self.atelier_retient() {
            self.apres_l_atelier = Some(EnAttente::Fermer);
        } else if self.a_perdre() {
            self.en_attente = Some(EnAttente::Fermer);
        } else {
            self.fermer = true;
        }
    }

    /// La fermeture demandée attend une réponse : à la question d'enregistrer, ou à un
    /// dialogue de fichiers.
    pub fn attend_une_reponse(&self) -> bool {
        if let Some(a) = &self.montage {
            return a.attend_une_reponse();
        }
        if self.studio.as_ref().is_some_and(|a| a.retenu()) || self.atelier_retient_la_fermeture() {
            return true;
        }
        let au_dialogue = self.dialogue.as_ref().and_then(|d| match &d.suite {
            SuiteDuDialogue::Enregistrer(ensuite) => ensuite.as_ref(),
            SuiteDuDialogue::Ouvrir | SuiteDuDialogue::Comparer | SuiteDuDialogue::Exporter(..) => {
                None
            }
        });
        // Ce qu'on a demandé en dernier l'emporte.
        let attendu = self.apres_le_dialogue.as_ref().or(au_dialogue);
        matches!(
            attendu.or(self.en_attente.as_ref()),
            Some(EnAttente::Fermer)
        )
    }

    /// L'image visible de la bibliothèque ouverte ici : la fenêtre de la bibliothèque ne la
    /// déplace pas d'un projet à l'autre (issue #68).
    pub fn visible_ouverte(&self) -> Option<PathBuf> {
        self.capture
            .as_ref()
            .and_then(Capture::visible)
            .map(Path::to_path_buf)
    }

    /// L'image visible de la bibliothèque réécrite depuis la dernière fois.
    pub fn visible_reecrite(&mut self) -> Option<PathBuf> {
        self.visible_reecrite.take()
    }

    /// Le tiroir a demandé la fenêtre de la bibliothèque depuis la dernière fois.
    pub fn bibliotheque_demandee(&mut self) -> bool {
        std::mem::take(&mut self.bibliotheque_demandee)
    }

    /// Le tiroir relit la bibliothèque : une capture y est entrée sans passer par lui.
    pub fn relire_la_bibliotheque(&mut self) {
        if let Ok(tiroir) = &mut self.tiroir {
            tiroir.relire();
        }
    }

    /// Ce qui empêche de lire le texte des captures : le tiroir le dit, comme la fenêtre de
    /// la bibliothèque (issue #63).
    pub fn texte_illisible(&mut self, echec: Option<&str>) {
        if let Ok(tiroir) = &mut self.tiroir {
            tiroir.texte_illisible(echec);
        }
    }

    fn dire(&mut self, texte: impl Into<String>) {
        self.message = Some(Message {
            texte: texte.into(),
            erreur: false,
            depuis: Instant::now(),
        });
    }

    fn signaler(&mut self, texte: impl Into<String>) {
        self.message = Some(Message {
            texte: texte.into(),
            erreur: true,
            depuis: Instant::now(),
        });
    }

    // --- Ouvrir, enregistrer, exporter, copier -----------------------------------------

    fn ouvrir(&mut self, source: Source) {
        // Ce qu'on demande en dernier l'emporte.
        self.a_reprendre = None;
        if self.dialogue_ouvert() {
            self.apres_le_dialogue = Some(EnAttente::Ouvrir(source));
        } else if let Some(a) = &mut self.studio
            && a.modifie()
        {
            a.faire_attendre();
            self.a_reprendre = Some(source);
        } else if self.atelier_retient() {
            self.apres_l_atelier = Some(EnAttente::Ouvrir(source));
        } else if self.a_perdre() {
            self.en_attente = Some(EnAttente::Ouvrir(source));
        } else {
            self.charger(source);
        }
    }

    fn charger(&mut self, source: Source) {
        let mut en_memoire = None;
        let direct = matches!(&source, Source::Mesures(_));
        let mut revision = None;
        let (ouvert, depuis) = match source {
            Source::Fichier(chemin) => (fichiers::ouvrir(&chemin), Some(chemin)),
            Source::Image(image) => (fichiers::depuis_image(&image, &horodatage()), None),
            Source::Actualisee(p) | Source::Mesures(p) => {
                revision = Some((p.zone, p.prive));
                (fichiers::depuis_document(&p.document, &p.png), None)
            }
            Source::Volante(volante) => {
                en_memoire = Some(EnMemoire {
                    quand: volante.quand,
                    copiee: volante.document.clone(),
                });
                (
                    fichiers::depuis_document(&volante.document, &volante.png),
                    None,
                )
            }
        };
        match ouvert {
            Ok(ouvert) => {
                let mut texte = if en_memoire.is_some() {
                    tr().editeur.volante_ouverte.to_owned()
                } else {
                    (tr().editeur.ouvert)(ouvert.nom())
                };
                if !ouvert.avertissements.is_empty() {
                    texte = format!(
                        "{texte} — {}",
                        ouvert.avertissements.join(tr().commun.separateur)
                    );
                }
                if !ouvert.document.annotations.is_empty() {
                    let n = ouvert.document.annotations.len();
                    texte = format!("{texte} — {}", (tr().editeur.reprises)(n));
                }
                let mut capture =
                    Capture::nouvelle(ouvert, depuis, self.rendeur.prochaine_generation());
                capture.volante = en_memoire;
                self.poste.nouveau_document();
                if let Some((zone, prive)) = revision {
                    capture.prise = zone;
                    capture.confidentielle = prive;
                    // Celle de Mesurer sert à lire des mesures : sans annotation, rien à perdre.
                    capture.nouvelle_revision = !direct;
                }
                self.illustration = None;
                self.maquette = None;
                self.pagination = None;
                self.mesures = None;
                self.recette = None;
                self.synthese = None;
                self.relecture = None;
                self.diffusion = None;
                self.extraction = None;
                self.studio = None;
                self.garde_catalogue = None;
                if !capture.confidentielle
                    && !self.configuration.profils().confidentiel()
                    && let (Ok(r), Some(v)) = (&self.racine, capture.visible())
                    && let Ok(f) = crate::catalogue::Fichiers::de(r, v)
                {
                    self.garde_catalogue = crate::catalogue::garder(r, &f).ok();
                }
                self.capture = Some(capture);
                self.dire(texte);
                self.proteger_la_capture();
                if direct {
                    self.mesurer(true);
                }
            }
            Err(erreur) => self.signaler((tr().editeur.impossible_d_ouvrir)(&erreur)),
        }
    }

    fn dialogue_ouvrir(&mut self) {
        let demande = dialogues::Demande::ouvrir(
            tr().editeur.ouvrir_une_capture,
            tr().editeur.capture_ou_document,
            &["png", "json"],
        )
        .depuis(self.capture.as_ref().and_then(|c| c.ouvert.dossier()));
        self.demander(demande, SuiteDuDialogue::Ouvrir);
    }

    /// Un dialogue de fichiers est ouvert : le sien, ou celui du tiroir des tampons.
    fn dialogue_ouvert(&self) -> bool {
        self.dialogue.is_some() || self.tampons.importe()
    }

    /// Demande un dialogue de fichiers : il s'ouvre à la fin de la passe. Un seul à la fois,
    /// et pas sur la question d'enregistrer.
    fn demander(&mut self, demande: dialogues::Demande, suite: SuiteDuDialogue) {
        if !self.dialogue_ouvert() && self.en_attente.is_none() {
            self.dialogue = Some(Dialogue::nouveau(demande, suite));
        }
    }

    /// Ouvre le dialogue demandé, et fait ce que sa réponse permet ; puis ce qu'on a demandé
    /// pendant qu'il était ouvert.
    fn suivre_le_dialogue(&mut self, ctx: &egui::Context) {
        if let Some((suite, choisi)) = dialogues::suivre(&mut self.dialogue, ctx, Place::Fenetre) {
            ctx.request_repaint();
            if let Some(chemin) = choisi {
                match suite {
                    SuiteDuDialogue::Ouvrir => self.ouvrir(Source::Fichier(chemin)),
                    SuiteDuDialogue::Comparer => self.comparer_au_fichier(&chemin),
                    SuiteDuDialogue::Enregistrer(ensuite) => {
                        // Une capture demandée entre-temps s'ouvre : on ne ferme plus.
                        let ensuite = ensuite.filter(|_| self.apres_le_dialogue.is_none());
                        self.placer_et_enregistrer(&chemin, ensuite)
                    }
                    SuiteDuDialogue::Exporter(image, tampon, generation) => {
                        if self.configuration.generation() != generation {
                            self.signaler(tr().partage.revoir);
                            self.ouvrir_apercu(partage::But::Exporter);
                        } else {
                            self.ecrire_l_export(&chemin, &image, &tampon);
                        }
                    }
                }
            } else if let SuiteDuDialogue::Enregistrer(ensuite) = suite
                && self.apres_le_dialogue.is_none()
            {
                self.remettre(ensuite);
            }
        }
        if self.dialogue_ouvert() {
            return;
        }
        match self.apres_le_dialogue.take() {
            Some(EnAttente::Fermer) => self.demander_la_fermeture(),
            Some(EnAttente::Ouvrir(source)) => self.ouvrir(source),
            None => return,
        }
        ctx.request_repaint();
    }

    /// Enregistre l'image collée en `image`, le fichier choisi, puis fait `ensuite`.
    fn placer_et_enregistrer(&mut self, image: &Path, ensuite: Option<EnAttente>) {
        let Some(capture) = &mut self.capture else {
            return;
        };
        let ancien = capture.edition.document().origine.fichier.clone();
        match fichiers::placer(&mut capture.ouvert, image) {
            Ok(nom) => capture.edition.renommer_l_origine(&ancien, &nom),
            Err(erreur) => {
                self.signaler((tr().editeur.impossible_d_enregistrer)(&erreur));
                self.remettre(ensuite);
                return;
            }
        }
        if !self.enregistrer_puis(ensuite)
            && let Some(capture) = &mut self.capture
        {
            // Rien n'est écrit là : elle n'a toujours pas de fichier, et la prochaine demande
            // redit où. Gardé, cet endroit la ferait passer pour enregistrée.
            capture.ouvert.chemin = None;
        }
    }

    /// L'enregistrement qui devait précéder `ensuite` ne s'est pas fait. Fermer ou ouvrir un
    /// fichier se redemande ; une prise en mémoire n'est nulle part ailleurs, et se garde.
    fn remettre(&mut self, ensuite: Option<EnAttente>) {
        if let Some(EnAttente::Ouvrir(source)) = ensuite
            && !matches!(source, Source::Fichier(_))
        {
            self.a_reprendre = Some(source);
            self.contexte.request_repaint();
        }
    }

    /// Enregistre le document. Rend vrai s'il l'est déjà, faux s'il ne l'est pas, ou pas
    /// encore. Une capture faite pour le presse-papiers entre dans la bibliothèque, dans le
    /// projet en cours, comme une capture rangée (issue #73) ; une image collée demande où.
    fn enregistrer(&mut self) -> bool {
        self.enregistrer_puis(None)
    }

    /// Enregistre, puis fait `ensuite` — tout de suite, ou une fois qu'on a dit où. Un échec,
    /// ou un dialogue annulé, y renonce, sauf pour une prise en mémoire ([`Self::remettre`]).
    fn enregistrer_puis(&mut self, ensuite: Option<EnAttente>) -> bool {
        if self.confidentielle() {
            self.ouvrir_apercu(partage::But::Exporter);
            self.remettre(ensuite);
            return false;
        }
        // Sur l'écran figé, ranger finit la session : c'est la chaîne qui écrit.
        if self.session.is_some() {
            self.finir(sur_l_ecran::Issue::Ranger);
            return false;
        }
        let projet = self.configuration.projet();
        let Some(capture) = &mut self.capture else {
            return false;
        };
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler((tr().editeur.texte_en_cours_ne_s_ecrit_pas)(&raison));
            self.remettre(ensuite);
            return false;
        }
        if capture.ouvert.chemin.is_none()
            && let Some(volante) = &capture.volante
        {
            let application = capture
                .edition
                .document()
                .provenance
                .as_ref()
                .and_then(|p| p.application.clone());
            let place = self.racine.clone().and_then(|racine| {
                crate::bibliotheque::Bibliotheque::a(racine)
                    .dans_le_projet(projet.as_deref())
                    .reserver(volante.quand, application.as_deref())
            });
            let ancien = capture.edition.document().origine.fichier.clone();
            match place.and_then(|p| fichiers::placer_dans_la_bibliotheque(&mut capture.ouvert, &p))
            {
                Ok(nom) => capture.edition.renommer_l_origine(&ancien, &nom),
                Err(erreur) => {
                    self.signaler((tr().editeur.impossible_d_enregistrer)(&erreur));
                    self.remettre(ensuite);
                    return false;
                }
            }
        }
        if capture.ouvert.chemin.is_none() {
            let demande = dialogues::Demande::enregistrer(
                tr().editeur.enregistrer_la_capture,
                capture.ouvert.nom(),
                tr().commun.image_png,
            );
            self.demander(demande, SuiteDuDialogue::Enregistrer(ensuite));
            return false;
        }
        let enregistree = self.ecrire_le_document();
        if enregistree {
            self.poursuivre(ensuite);
        } else {
            self.remettre(ensuite);
        }
        enregistree
    }

    /// Écrit le document à sa place, et dit ce qu'il en est. Rend vrai s'il est écrit.
    fn ecrire_le_document(&mut self) -> bool {
        let Some(capture) = &mut self.capture else {
            return false;
        };
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        if !capture.confidentielle
            && !self.configuration.profils().confidentiel()
            && let (Ok(r), Some(v)) = (&self.racine, capture.visible())
            && v.is_file()
            && let Ok(f) = crate::catalogue::Fichiers::de(r, v)
        {
            let _ = crate::catalogue::observer(r, &f, false);
        }
        match fichiers::enregistrer(&mut capture.ouvert, capture.edition.document(), &tampon) {
            Ok(chemin) => {
                capture.edition.marquer_enregistre();
                // Enregistrée, elle est une capture de la bibliothèque comme une autre.
                capture.volante = None;
                if let Some(visible) = capture.ouvert.visible.clone() {
                    let nom = visible
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    if !capture.confidentielle
                        && !self.configuration.profils().confidentiel()
                        && let Ok(r) = &self.racine
                        && let Ok(f) = crate::catalogue::Fichiers::de(r, &visible)
                    {
                        if self.garde_catalogue.is_none() {
                            self.garde_catalogue = crate::catalogue::garder(r, &f).ok();
                        }
                        let _ = crate::catalogue::observer(r, &f, false);
                    }
                    self.visible_reecrite = Some(visible);
                    // Son aperçu, dans le tiroir, doit montrer ce qu'on vient d'y ajouter.
                    self.relire_la_bibliotheque();
                    let texte = configuration::avec_note(
                        tr().editeur.enregistre_dans_la_bibliotheque,
                        &tampon,
                        &(tr().commun.deux_points)("", &nom),
                    );
                    if tampon.alerte() {
                        self.signaler(texte);
                    } else {
                        self.dire(texte);
                    }
                    return true;
                }
                let nom = chemin
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.dire((tr().editeur.enregistre_a_cote)(&nom));
                true
            }
            Err(erreur) => {
                self.signaler((tr().editeur.impossible_d_enregistrer)(&erreur));
                false
            }
        }
    }

    /// L'image aplatie du document enregistrable — sans geste ni texte en cours —, avec le
    /// filigrane de `tampon` sur la capture, sous le cadre.
    fn aplatie(&mut self, tampon: &Tampon) -> Option<ImageRvba> {
        let capture = self.capture.as_mut()?;
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler((tr().editeur.texte_en_cours_ne_s_ecrit_pas)(&raison));
            return None;
        }
        match tampon.aplatir(&capture.ouvert.origine, capture.edition.document()) {
            Ok(image) => Some(image),
            Err(erreur) => {
                self.signaler((tr().editeur.rendu_echoue)(&erreur.to_string()));
                None
            }
        }
    }

    fn exporter(&mut self) {
        if self.dialogue_ouvert() {
            return;
        }
        if self.controler_la_sortie(partage::But::Exporter) {
            return;
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let Some(image) = self.aplatie(&tampon) else {
            return;
        };
        self.exporter_le_rendu(image, tampon);
    }

    fn exporter_le_rendu(&mut self, image: ImageRvba, tampon: Tampon) {
        let Some(capture) = &self.capture else { return };
        let demande = dialogues::Demande::enregistrer(
            tr().editeur.exporter_l_image_annotee,
            &capture.ouvert.nom_d_export(),
            tr().commun.image_png,
        )
        .depuis(capture.ouvert.dossier());
        self.demander(
            demande,
            SuiteDuDialogue::Exporter(image, tampon, self.configuration.generation()),
        );
    }

    fn ecrire_l_export(&mut self, chemin: &Path, image: &ImageRvba, tampon: &Tampon) {
        match fichiers::exporter(chemin, image) {
            Ok(()) => {
                let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
                let texte = configuration::avec_note(
                    tr().editeur.exporte,
                    tampon,
                    &(tr().commun.deux_points)("", &nom),
                );
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
            }
            Err(erreur) => self.signaler((tr().editeur.impossible_d_exporter)(&erreur)),
        }
    }

    /// Copie l'image annotée. Rend vrai si elle l'est ; un échec se dit.
    fn copier(&mut self, ctx: &egui::Context) -> bool {
        if self.controler_la_sortie(partage::But::Copier) {
            return false;
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Copie);
        let Some(image) = self.aplatie(&tampon) else {
            return false;
        };
        self.copier_le_rendu(ctx, &image, &tampon)
    }

    fn copier_le_rendu(&mut self, ctx: &egui::Context, image: &ImageRvba, tampon: &Tampon) -> bool {
        let Some(capture) = &mut self.capture else {
            return false;
        };
        let nom = capture.ouvert.nom_d_export();
        let copie = if capture.confidentielle {
            plateforme::copier_image_en_memoire(ctx, image)
        } else {
            copier_l_image(ctx, image, &nom)
        };
        match copie {
            Ok(()) => {
                // Le presse-papiers porte ce document : partir ne le recopie pas.
                if let Some(volante) = &mut capture.volante {
                    volante.copiee = capture.edition.document().clone();
                }
                composants::confirmer(ctx, composants::cle(COPIE));
                let texte = configuration::avec_note(
                    tr().editeur.image_annotee_copiee,
                    tampon,
                    tr().editeur.colle_la,
                );
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
                true
            }
            Err(erreur) => {
                self.signaler((tr().commun.impossible_de_copier)(&erreur));
                false
            }
        }
    }

    fn choisir_outil(&mut self, outil: Outil) {
        if outil == Outil::Rogner
            && self.outil != Outil::Rogner
            && let Some(c) = &mut self.capture
        {
            c.rognage_d_avant = c.edition.document().rognage;
            // Les huit poignées d'un coup d'œil, même si l'on regardait un détail.
            c.commandes.push(Commande::Ajuster);
        }
        self.outil = outil;
        // L'outil pris, son style : la sélection et le cadre n'en ont pas, et gardent celui
        // d'avant.
        self.styles.porter_sur(outil, &mut self.reglages);
        // Le tracé d'un détourage appartient à l'outil tampon ; le prendre relit ses tampons,
        // qu'on a pu déposer dans leur dossier.
        if outil == Outil::Tampon {
            self.tampons.relire();
        } else {
            self.reglages.detourer = false;
        }
        if let Some(capture) = &mut self.capture {
            // Un lasso ouvert appartient à l'outil qui l'a commencé.
            capture.edition.abandonner_geste();
            if outil != Outil::Selection {
                capture.edition.selectionner(None);
            }
            if !matches!(outil, Outil::Texte | Outil::Bulle)
                && let Err(raison) = capture.edition.valider_texte()
            {
                capture.edition.abandonner_texte();
                self.signaler((tr().editeur.texte_abandonne)(&raison));
            }
        }
    }

    /// Échap avec l'outil « Recadrer » : abandonne le geste en cours ; sans geste, rend ce
    /// qu'on gardait en prenant l'outil, et le quitte.
    fn renoncer_au_rognage(&mut self) {
        let Some(c) = &mut self.capture else {
            return;
        };
        if c.edition.geste_en_cours() {
            c.edition.abandonner_geste();
            return;
        }
        c.edition.rogner(c.rognage_d_avant);
        self.choisir_outil(Outil::Selection);
    }

    // --- Les thèmes (issue #64, ADR 0046) ------------------------------------------------

    /// Prend `theme` : le style de chaque outil, celui de l'outil en main, et celui des
    /// annotations choisies, sauf des masques — en une étape de l'historique. La configuration
    /// retient le thème où l'éditeur s'ouvrira.
    fn choisir_le_theme(&mut self, theme: Theme) {
        self.styles = Styles::du_theme(&theme);
        self.styles.porter_sur(self.outil, &mut self.reglages);
        if let Some(c) = &mut self.capture {
            c.edition.styler_la_selection(&self.styles, &self.reglages);
        }
        let nom = (!meme_nom(&theme.nom, THEME_PAR_DEFAUT)).then(|| theme.nom.clone());
        self.theme = theme;
        if self.configuration.configuration().theme != nom {
            self.ecrire_les_themes(|c| c.theme = nom);
        }
        self.memoriser_le_style();
    }

    /// Enregistre les styles de l'éditeur dans le thème en cours.
    fn enregistrer_le_theme(&mut self) {
        let theme = self.styles.vers_theme(&self.theme.nom);
        let nom = theme.nom.clone();
        if nom == THEME_PAR_DEFAUT || !self.themes.iter().any(|t| t.nom == nom) {
            return;
        }
        let ecrit = self.ecrire_les_themes(|c| {
            if let Some(t) = c.themes.iter_mut().find(|t| t.nom == nom) {
                *t = theme;
            }
        });
        if ecrit {
            self.dire((tr().themes.enregistre)(&nom));
        }
    }

    /// Ouvre le dialogue « Nouveau thème… », un nom libre proposé — ou dit pourquoi aucun
    /// thème ne peut s'ajouter.
    fn ouvrir_le_nouveau_theme(&mut self) {
        let t = &tr().themes;
        if let Some(illisible) = self.configuration.illisible() {
            self.signaler((t.configuration_illisible)(&illisible));
            return;
        }
        if self.themes.len() >= THEMES_MAX {
            self.signaler((t.trop_de_themes)(THEMES_MAX));
            return;
        }
        let propose = (1..)
            .map(t.nom_propose)
            .find(|nom| refus_du_nom(nom, &self.themes, None).is_none())
            .expect("un nom libre finit par se trouver");
        self.nouveau_theme = Some(propose);
    }

    /// Crée le thème `nom` des styles de l'éditeur, et en fait le thème en cours.
    fn creer_le_theme(&mut self, nom: String) {
        if let Some(refus) = refus_du_nom(&nom, &self.themes, None) {
            self.signaler(refus);
            return;
        }
        let theme = self.styles.vers_theme(&nom);
        let ecrit = self.ecrire_les_themes(|c| {
            c.themes.push(theme);
            c.theme = Some(nom.clone());
        });
        if ecrit {
            self.dire((tr().themes.enregistre)(&nom));
        }
    }

    /// Écrit dans la configuration ce que `changer` fait de ses thèmes, puis les relit. Une
    /// configuration qui ne se lit pas ne s'écrit pas d'ici : le fichier serait remplacé par
    /// les réglages par défaut et un thème, sans qu'on l'ait voulu. Rend vrai si c'est écrit.
    fn ecrire_les_themes(&mut self, changer: impl FnOnce(&mut Configuration)) -> bool {
        let t = &tr().themes;
        if let Some(illisible) = self.configuration.illisible() {
            self.signaler((t.configuration_illisible)(&illisible));
            return false;
        }
        let mut configuration = self.configuration.configuration();
        changer(&mut configuration);
        let ecrit = self
            .configuration
            .appliquer(configuration)
            .and_then(|()| self.configuration.enregistrer().map(|_| ()));
        let (theme, themes, generation) = lire_les_themes(&self.configuration);
        (self.theme, self.themes, self.generation_des_themes) = (theme, themes, generation);
        match ecrit {
            Ok(()) => true,
            Err(raison) => {
                self.signaler((t.pas_enregistre)(&raison));
                false
            }
        }
    }

    /// Suit les thèmes qu'une autre fenêtre a changés — les réglages les renomment et les
    /// retirent. Le thème en cours renommé garde les styles de l'éditeur, et ce qu'on y a
    /// changé ; retiré, ou remplacé, l'éditeur prend celui qui le remplace.
    fn suivre_les_themes(&mut self) {
        if self.configuration.generation() == self.generation_des_themes {
            return;
        }
        let (theme, themes, generation) = lire_les_themes(&self.configuration);
        self.suivre_les_profils();
        self.themes = themes;
        self.generation_des_themes = generation;
        if theme == self.theme {
            return;
        }
        if !theme.memes_styles(&self.theme)
            && self.profils.liste[self.profils.actif].styles.is_none()
        {
            self.styles = Styles::du_theme(&theme);
            self.styles.porter_sur(self.outil, &mut self.reglages);
        }
        self.theme = theme;
    }

    /// Le dialogue « Nouveau thème… » : un nom, que le cœur accepterait.
    fn dialogue_du_nouveau_theme(&mut self, ctx: &egui::Context) {
        let Some(nom) = &mut self.nouveau_theme else {
            return;
        };
        let t = &tr().themes;
        let j = apparence::jetons();
        let m = apparence::mesures();
        let refus = refus_du_nom(nom.trim(), &self.themes, None);
        let mut issue = None;
        let cadre = Frame::new()
            .fill(j.fenetre)
            .stroke(Stroke::new(1.0, j.filet))
            .corner_radius(CornerRadius::same(m.arrondi_fenetre))
            .shadow(apparence::ombre_de_fenetre(m))
            .inner_margin(Margin::same(20));
        let modal = egui::Modal::new(Id::unique("dialogue-du-nouveau-theme"))
            .frame(cadre)
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(
                    RichText::new(t.titre_du_nouveau_theme)
                        .font(apparence::gras(m.titre))
                        .color(j.texte),
                );
                ui.add_space(8.0);
                ui.label(RichText::new(t.explication_du_nouveau_theme).color(j.texte_second));
                ui.add_space(12.0);
                let champ = ui.add(
                    TextEdit::singleline(nom)
                        .id_salt("nom-du-theme")
                        .char_limit(NOM_MAX_DE_THEME)
                        .hint_text(t.nom)
                        .desired_width(f32::INFINITY),
                );
                // Entrée rend le focus : le lire avant de le reprendre, sans quoi le champ ne
                // l'aurait jamais perdu.
                let entree = champ.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if !entree && ui.memory(|memoire| memoire.focused().is_none()) {
                    champ.request_focus();
                }
                if let Some(refus) = &refus {
                    ui.add_space(6.0);
                    composants::echec(ui, refus);
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    for reponse in composants::ordre_des_reponses(m.dialogue) {
                        match reponse {
                            Reponse::Principale => {
                                let permis = refus.is_none();
                                if composants::bouton_principal(
                                    ui, None, t.creer, permis, None, None,
                                )
                                .clicked()
                                {
                                    issue = Some(true);
                                }
                            }
                            Reponse::Annuler => {
                                if composants::bouton_secondaire(ui, tr().commun.annuler).clicked()
                                {
                                    issue = Some(false);
                                }
                            }
                            Reponse::Autre => {}
                        }
                    }
                });
                if entree && refus.is_none() {
                    issue = Some(true);
                }
            });
        if issue.is_none() && modal.should_close() {
            issue = Some(false);
        }
        match issue {
            Some(true) => {
                let nom = nom.trim().to_owned();
                self.nouveau_theme = None;
                self.creer_le_theme(nom);
            }
            Some(false) => self.nouveau_theme = None,
            None => {}
        }
    }

    fn annuler(&mut self) {
        if let Some(c) = &mut self.capture
            && !c.edition.annuler()
        {
            self.dire(tr().editeur.rien_a_annuler);
        }
        self.accorder_l_origine();
    }

    fn retablir(&mut self) {
        if let Some(c) = &mut self.capture
            && !c.edition.retablir()
        {
            self.dire(tr().editeur.rien_a_retablir);
        }
        self.accorder_l_origine();
    }

    /// Après une annulation qui traverse un assemblage, l'image d'origine redevient celle
    /// que désigne le document.
    fn accorder_l_origine(&mut self) {
        let Some(c) = &mut self.capture else {
            return;
        };
        let origine = c.edition.document().origine.clone();
        if let Err(erreur) = c.ouvert.accorder(&origine) {
            self.signaler((tr().editeur.rendu_echoue)(&erreur));
        }
    }

    /// Accole la capture du fichier `chemin` au côté `cote` de celle qu'on édite (ADR 0036).
    /// Rend vrai si c'est fait.
    fn accoler(&mut self, chemin: &Path, cote: Cote) -> bool {
        let Some(capture) = &mut self.capture else {
            return false;
        };
        let nom = chemin
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler((tr().editeur.texte_en_cours_ne_s_ecrit_pas)(&raison));
            return false;
        }
        capture.edition.abandonner_geste();
        let accole =
            match capture
                .ouvert
                .preparer_l_accolement(capture.edition.document(), chemin, cote)
            {
                Ok(accole) => accole,
                Err(erreur) => {
                    self.signaler((tr().editeur.impossible_d_accoler)(&nom, &erreur));
                    return false;
                }
            };
        let mut texte = (tr().editeur.accolee)(&accole.nom, cote);
        if accole.cadre_ecarte {
            texte.push_str(tr().editeur.cadre_de_la_piece_ecarte);
        }
        if accole.densites_differentes {
            texte.push_str(tr().editeur.densite_de_la_piece);
        }
        if accole.voile_change {
            texte.push_str(tr().editeur.voile_de_la_piece);
        }
        if accole.annotations_aplaties {
            texte.push_str(tr().editeur.annotations_fixees);
        }
        for avertissement in &accole.avertissements {
            texte = format!("{texte}{}{avertissement}", tr().commun.separateur);
        }
        let alerte = accole.cadre_ecarte
            || accole.densites_differentes
            || accole.voile_change
            || accole.annotations_aplaties;
        texte.push_str(tr().editeur.annuler_la_retire);
        let document = accole.document.clone();
        capture.ouvert.adopter(accole);
        capture.edition.assembler(document);
        // Ce qu'on gardait l'était d'une autre image.
        capture.rognage_d_avant = None;
        // L'image a changé : on la montre entière.
        capture.commandes.push(Commande::Ajuster);
        if alerte {
            self.signaler(texte);
        } else {
            self.dire(texte);
        }
        true
    }

    fn supprimer(&mut self) {
        if let Some(c) = &mut self.capture {
            c.edition.supprimer_selection();
        }
    }

    // --- Clavier, fichiers déposés, fermeture --------------------------------------------

    fn clavier(&mut self, ctx: &egui::Context) {
        if egui::Popup::is_any_open(ctx) {
            return;
        }
        if self.apercu_au_clavier(ctx) {
            return;
        }
        self.profil_au_clavier(ctx);
        // Le tiroir s'ouvre et se ferme même depuis un champ : `⌘B` n'y écrit rien.
        let commande = |touche| KeyboardShortcut::new(Modifiers::COMMAND, touche);
        let (basculer, chercher) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&commande(Key::B)),
                i.consume_shortcut(&commande(Key::F)),
            )
        });
        if basculer {
            self.basculer_le_tiroir(ctx);
        }
        if chercher && let Ok(tiroir) = &mut self.tiroir {
            tiroir.chercher();
            if !self.tiroir_ouvert {
                self.basculer_le_tiroir(ctx);
            }
        }
        // Le zoom de la toile (issue #56), même depuis un champ : `⌘=` et `⌘-` — `Ctrl` hors
        // de macOS — n'y écrivent rien, et ni l'un ni l'autre ne demande Maj en AZERTY. `⌘+`
        // — Maj et `=` en QWERTY, le pavé numérique — rapproche aussi.
        let (plus, moins) = ctx.input_mut(|i| {
            (
                i.count_and_consume_key(Modifiers::COMMAND, Key::Equals)
                    + i.count_and_consume_key(Modifiers::COMMAND, Key::Plus),
                i.count_and_consume_key(Modifiers::COMMAND, Key::Minus),
            )
        });
        if let Some(c) = &mut self.capture {
            c.commandes
                .extend(std::iter::repeat_n(Commande::Plus, plus));
            c.commandes
                .extend(std::iter::repeat_n(Commande::Moins, moins));
        }
        let saisie = ctx.egui_wants_keyboard_input();
        let evenements = ctx.input(|i| i.events.clone());
        for evenement in evenements {
            match evenement {
                Event::PasteImage(image) if !saisie => {
                    let octets: Vec<u8> = image
                        .pixels
                        .iter()
                        .flat_map(|c| c.to_srgba_unmultiplied())
                        .collect();
                    match ImageRvba::new(image.size[0] as u32, image.size[1] as u32, octets) {
                        Ok(image) => self.ouvrir(Source::Image(image)),
                        Err(erreur) => self
                            .signaler((tr().editeur.image_collee_illisible)(&erreur.to_string())),
                    }
                }
                Event::Paste(_) if !saisie => {
                    self.signaler(tr().editeur.presse_papiers_sans_image);
                }
                Event::Copy if !saisie => {
                    self.copier(ctx);
                }
                Event::Text(texte) if !saisie => {
                    if let Some(outil) = texte.chars().next().and_then(Outil::de_la_touche) {
                        self.choisir_outil(outil);
                    }
                }
                Event::Key {
                    key: Key::Delete | Key::Backspace,
                    pressed: true,
                    ..
                } if !saisie => self.effacer(),
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } if !saisie => {
                    if self.outil == Outil::Rogner {
                        self.choisir_outil(Outil::Selection);
                    } else if let Some(c) = &mut self.capture {
                        c.edition.fermer_lasso(&self.reglages);
                    }
                }
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } if !saisie => {
                    self.reglages.detourer = false;
                    if self.outil == Outil::Rogner {
                        self.renoncer_au_rognage();
                    } else if let Some(c) = &mut self.capture {
                        c.edition.abandonner_geste();
                        c.edition.selectionner(None);
                    }
                }
                _ => {}
            }
        }
        if saisie {
            return;
        }
        // La mise en page de la toile (issue #47) : les règles, la grille.
        let (regles, grille) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&commande(Key::R)),
                i.consume_shortcut(&commande(Key::G)),
            )
        });
        if regles {
            self.disposition.regles = !self.disposition.regles;
        }
        if grille {
            self.disposition.grille = !self.disposition.grille;
        }
        self.pousser_et_choisir(ctx);
        self.historique_au_clavier(ctx);
        let (enregistrer, ouvrir, exporter) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&commande(Key::S)),
                i.consume_shortcut(&commande(Key::O)),
                i.consume_shortcut(&commande(Key::E)),
            )
        });
        if enregistrer {
            self.enregistrer();
        }
        if ouvrir {
            self.dialogue_ouvrir();
        }
        if exporter {
            self.exporter();
        }
    }

    /// Effacement : pendant un lasso, il retire le dernier sommet posé ; sinon, ce qui est
    /// choisi.
    fn effacer(&mut self) {
        let sommet = self
            .capture
            .as_mut()
            .is_some_and(|c| c.edition.retirer_dernier_sommet());
        if !sommet {
            self.supprimer();
        }
    }

    /// Tout choisir, et les flèches qui poussent ce qui est choisi (issue #47) — d'un pixel,
    /// de dix avec Maj.
    fn pousser_et_choisir(&mut self, ctx: &egui::Context) {
        let commande = |touche| KeyboardShortcut::new(Modifiers::COMMAND, touche);
        let (tout, pousse) = ctx.input_mut(|i| {
            let mut pousse = (0.0, 0.0);
            for e in &i.events {
                if let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = e
                {
                    if modifiers.command || modifiers.alt || modifiers.ctrl {
                        continue;
                    }
                    let pas = if modifiers.shift { 10.0 } else { 1.0 };
                    match key {
                        Key::ArrowLeft => pousse.0 -= pas,
                        Key::ArrowRight => pousse.0 += pas,
                        Key::ArrowUp => pousse.1 -= pas,
                        Key::ArrowDown => pousse.1 += pas,
                        _ => {}
                    }
                }
            }
            (i.consume_shortcut(&commande(Key::A)), pousse)
        });
        if tout {
            // Par `choisir_outil` : un lasso ouvert par un autre outil s'abandonne.
            self.choisir_outil(Outil::Selection);
            if let Some(c) = &mut self.capture {
                c.edition.tout_choisir();
            }
        }
        if pousse != (0.0, 0.0)
            && let Some(c) = &mut self.capture
        {
            if self.outil == Outil::Rogner {
                c.edition.pousser_le_rognage(pousse.0, pousse.1);
            } else {
                c.edition.pousser(pousse.0, pousse.1);
            }
        }
    }

    /// Annuler et rétablir, au clavier.
    fn historique_au_clavier(&mut self, ctx: &egui::Context) {
        let commande = |touche| KeyboardShortcut::new(Modifiers::COMMAND, touche);
        let (retablir, annuler) = ctx.input_mut(|i| {
            let retablir = i.consume_shortcut(&KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::Z,
            )) || i.consume_shortcut(&commande(Key::Y));
            (retablir, i.consume_shortcut(&commande(Key::Z)))
        });
        if retablir {
            self.retablir();
        }
        if annuler {
            self.annuler();
        }
    }

    /// Un fichier lâché sur la fenêtre : près d'un bord de la capture, il s'y accole
    /// (ADR 0036) ; ailleurs, il s'ouvre. Où il est lâché, le système le dit — sans quoi il
    /// s'ouvre, plutôt que de s'accoler à un bord deviné.
    fn fichiers_deposes(&mut self, ctx: &egui::Context) {
        let depose = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        let Some(chemin) = depose.filter(|c| !c.as_os_str().is_empty()) else {
            return;
        };
        let cote = self.cote_sous_le_pointeur(ctx);
        if self.capture.is_some() {
            self.choix_du_depot = Some((chemin, cote));
        } else {
            self.ouvrir(Source::Fichier(chemin));
        }
    }

    fn choisir_le_depot(&mut self, ctx: &egui::Context) {
        let Some((chemin, cote)) = self.choix_du_depot.take() else {
            return;
        };
        let t = &tr().comparaison;
        let choix = composants::dialogue_dessine(
            ctx,
            Id::unique("choix-depot"),
            t.depot,
            &chemin.file_name().unwrap_or_default().to_string_lossy(),
            [
                if cote.is_some() {
                    t.assembler
                } else {
                    t.ouvrir
                },
                t.comparer,
                tr().commun.annuler,
            ],
        );
        match choix {
            Some(Reponse::Principale) => {
                if let Some(cote) = cote {
                    self.accoler(&chemin, cote);
                } else {
                    self.ouvrir(Source::Fichier(chemin));
                }
            }
            Some(Reponse::Autre) => self.comparer_au_fichier(&chemin),
            Some(Reponse::Annuler) => {}
            None => self.choix_du_depot = Some((chemin, cote)),
        }
    }

    fn comparer_au_fichier(&mut self, chemin: &Path) {
        match crate::comparaison::Source::fichier(chemin, &self.configuration) {
            Ok(b) => self.comparer_a(b),
            Err(e) => self.signaler(e),
        }
    }

    pub(crate) fn proteger_la_comparaison(&mut self) {
        if let Some(v) = &mut self.comparaison {
            v.proteger();
        }
    }

    pub(crate) fn demande_de_prise(&mut self) -> Option<crate::selection::Reprise> {
        if let Some(a) = &mut self.recette {
            return a.demande_de_prise();
        }
        if let Some(a) = &mut self.montage {
            return a.demande_de_prise();
        }
        if let Some(a) = &mut self.actualisation {
            return a.demande_de_prise();
        }
        if std::mem::take(&mut self.recapturer) {
            return Some(self.capture.as_ref().map_or_else(Default::default, |c| {
                crate::selection::Reprise::de(c.zone(), &c.edition.document().origine)
            }));
        }
        self.comparaison.as_mut()?.demande_de_prise()
    }

    pub(crate) fn comparer_a(&mut self, b: crate::comparaison::Source) {
        if let Some(c) = &mut self.comparaison {
            c.remplacer_apres(b);
            return;
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let Some(image) = self.aplatie(&tampon) else {
            return;
        };
        let Some(c) = &self.capture else { return };
        let a = crate::comparaison::Source::nouvelle(
            image,
            c.ouvert.nom().to_owned(),
            Some(c.edition.document().clone()),
        );
        self.comparaison = Some(crate::comparaison::Comparaison::nouvelle(
            a,
            b,
            &self.configuration,
        ));
        self.contexte.request_repaint_of(self.fenetre);
    }

    /// Le côté de la capture où un fichier lâché maintenant s'accolerait.
    fn cote_sous_le_pointeur(&self, ctx: &egui::Context) -> Option<Cote> {
        let capture = self.capture.as_ref()?;
        let image = capture.image_a_l_ecran?;
        let toile = self.zone_toile?;
        cote_du_depot(plateforme::pointeur_dans_la_fenetre(ctx)?, image, toile)
    }

    fn fermeture(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if let Some(a) = &mut self.montage {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            a.demander_fermeture();
            return;
        }
        if !self.fermeture_permise
            && (self.a_perdre()
                || self.dialogue_ouvert()
                || self.studio_retient()
                || self.atelier_ouvert().is_some_and(|(perdrait, _)| perdrait))
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.demander_la_fermeture();
        } else {
            self.fermer = true;
        }
    }

    fn confirmation(&mut self, ctx: &egui::Context) {
        if self.en_attente.is_none()
            && !self.dialogue_ouvert()
            && self.apercu_partage.is_none()
            && let Some(source) = self.a_reprendre.take()
        {
            self.ouvrir(source);
        }
        // L'import d'un tampon peut être ouvert : la question attend qu'on y ait répondu.
        if self.en_attente.is_none() || self.dialogue_ouvert() {
            return;
        }
        if self.confidentielle() {
            let t = &tr().partage;
            let choix = composants::dialogue_dessine(
                ctx,
                Id::unique("fermer-confidentiel"),
                t.fermeture,
                if self.deja_enregistree() {
                    t.existant
                } else {
                    t.memoire
                },
                [tr().editeur.exporter_en_png, t.ignorer, tr().commun.annuler],
            );
            if let Some(choix) = choix {
                let suite = self.en_attente.take();
                match choix {
                    Reponse::Annuler => {}
                    Reponse::Autre => self.poursuivre(suite),
                    Reponse::Principale => {
                        self.ouvrir_apercu(partage::But::Exporter);
                        self.remettre(suite);
                    }
                }
            }
            return;
        }
        // Une capture faite pour le presse-papiers (issue #73) : en partir copie son image
        // annotée, sans rien demander. Si la copie échoue, la question d'enregistrer se pose :
        // l'annotation ne se perd pas sans qu'on l'ait choisi.
        let volante = self.capture.as_ref().is_some_and(|c| c.volante.is_some());
        if volante && !self.copie_refusee {
            if self.controler_la_sortie(partage::But::Poursuivre) {
                return;
            }
            if self.copier(ctx) {
                let en_attente = self.en_attente.take();
                self.poursuivre(en_attente);
                return;
            }
            self.copie_refusee = true;
        }
        let Some(en_attente) = &self.en_attente else {
            return;
        };
        let e = &tr().editeur;
        let ce_qui_se_perd = self.capture.as_ref().map(|c| {
            let dire = if c.nulle_part() {
                e.capture_non_enregistree
            } else {
                e.annotations_non_enregistrees
            };
            dire(c.ouvert.nom())
        });
        let question = match en_attente {
            EnAttente::Fermer => e.enregistrer_avant_de_fermer,
            EnAttente::Ouvrir(_) => e.enregistrer_avant_d_ouvrir,
        };
        let c = &tr().commun;
        // Sur l'écran figé, l'alerte du système passerait sous la fenêtre : egui la dessine.
        let poser = if self.session.is_some() {
            composants::dialogue_dessine
        } else {
            composants::dialogue
        };
        let choix = poser(
            ctx,
            Id::unique("confirmation"),
            question,
            &ce_qui_se_perd.unwrap_or_default(),
            [c.enregistrer, c.ne_pas_enregistrer, c.annuler],
        );
        let Some(choix) = choix else {
            return;
        };
        let en_attente = self.en_attente.take();
        self.copie_refusee = false;
        match choix {
            Reponse::Annuler => {}
            Reponse::Autre => self.poursuivre(en_attente),
            Reponse::Principale => {
                self.enregistrer_puis(en_attente);
            }
        }
    }

    /// Ce que la réponse permet : fermer, ou ouvrir l'autre capture.
    fn poursuivre(&mut self, en_attente: Option<EnAttente>) {
        match en_attente {
            Some(EnAttente::Fermer) => {
                self.fermeture_permise = true;
                self.fermer = true;
            }
            Some(EnAttente::Ouvrir(source)) => self.charger(source),
            None => {}
        }
    }

    // --- Les barres (ADR 0024) ----------------------------------------------------------

    /// La barre de l'éditeur (ADR 0067) : le tiroir et l'ouverture d'un fichier, les outils,
    /// l'historique et la sortie de l'image ; et, sous elle, les réglages de l'outil — ou de ce
    /// qui est choisi (ADR 0041).
    fn barre(&self, ctx: &egui::Context) -> chrome::Controles {
        let cmd = |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let ouverte = self.capture.is_some();
        let e = &tr().editeur;
        let nom_du_tiroir = if self.tiroir_ouvert {
            e.masquer_la_bibliotheque
        } else {
            e.afficher_la_bibliotheque
        };
        let mut barre = chrome::Controles {
            // Au plus près du bord : la place du bouton de la barre latérale sous macOS et GNOME.
            debut: vec![
                Element::Groupe(Groupe::new(
                    DEBUT,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Tiroir, nom_du_tiroir)
                            .raccourci(Some(cmd(Key::B))),
                        chrome::Article::new(Icone::Ouvrir, e.ouvrir_une_capture_menu)
                            .raccourci(Some(cmd(Key::O))),
                    ],
                )),
                self.selecteur_de_profil(),
            ],
            outils: self.barre_du_profil(usize::MAX, ctx.content_rect().width() >= 1150.0),
            reglages: self.reglages_et_theme(),
            sorties: vec![
                Element::Groupe(self.groupe_de_l_historique(ctx)),
                Element::Groupe(Groupe::new(
                    EXPORTER,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Exporter, e.exporter_en_png)
                            .permis(ouverte)
                            .raccourci(Some(cmd(Key::E))),
                    ],
                )),
                Element::Principal {
                    cle: COPIER,
                    icone: Icone::Copier,
                    texte: tr().commun.copier.into(),
                    detail: tr().commun.copier_l_image.into(),
                    raccourci: Some(cmd(Key::C)),
                    permis: ouverte,
                    confirmation: Some(COPIE),
                },
                // Ce qu'on fait d'autre de l'image, moins souvent : accolé à Copier.
                Element::Menu(Menu {
                    cle: MENU_SORTIES,
                    nom: e.autres_sorties.into(),
                    apercu: Apercu::Chevron,
                    sections: vec![Section::sans_titre(Reglage::Liste(Groupe::new(
                        AUTRES_SORTIES,
                        Genre::Actions,
                        vec![
                            chrome::Article::new(Icone::Enregistrer, tr().commun.enregistrer)
                                .permis(ouverte)
                                .raccourci(Some(cmd(Key::S)))
                                .aide(e.enregistrer_le_document),
                            chrome::Article::new(
                                Icone::CopierEtFermer,
                                tr().commun.copier_et_fermer,
                            )
                            .permis(ouverte)
                            .aide(e.copier_et_fermer_detail),
                            partage::article(ctx).permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().comparaison.autre)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Copier, tr().comparaison.coller)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Selection, tr().comparaison.reprendre)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().actualisation.actualiser)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().illustration.titre)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().maquette.titre)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().defilement.pages)
                                .permis(ouverte),
                            chrome::Article::new(Icone::Regles, tr().mesures.titre).permis(ouverte),
                            chrome::Article::new(Icone::Images, tr().studio.titre).permis(ouverte),
                            chrome::Article::new(Icone::Selection, tr().extraction.titre)
                                .permis(ouverte && !self.confidentielle()),
                            chrome::Article::new(Icone::Images, tr().recette.titre)
                                .permis(ouverte && !self.confidentielle()),
                            chrome::Article::new(Icone::Selection, tr().synthese.titre)
                                .permis(ouverte && !self.confidentielle()),
                            chrome::Article::new(Icone::Images, tr().relecture.titre)
                                .permis(ouverte && !self.confidentielle()),
                            chrome::Article::new(Icone::Images, tr().diffusion.titre)
                                .permis(ouverte && !self.confidentielle()),
                            chrome::Article::new(Icone::Images, tr().montage.titre),
                        ],
                    )))],
                }),
            ],
        };
        // Le nom d'un profil peut être long. Garder les outils à découvert en
        // plaçant l'export PNG dans le menu voisin si la fenêtre est étroite.
        if chrome::largeur_de_la_barre(ctx, &barre, chrome::Forme::SansNom)
            > ctx.content_rect().width()
                - if cfg!(target_os = "macos") {
                    110.0
                } else {
                    100.0
                }
        {
            let export = barre.sorties.remove(1);
            if let (Element::Groupe(g), Some(Element::Menu(m))) = (export, barre.sorties.last_mut())
            {
                m.sections.push(Section::sans_titre(Reglage::Liste(g)));
            }
        }
        barre
    }

    /// Ces outils, celui en main choisi, un filet entre les familles.
    fn groupe_des_outils(&self, outils: impl IntoIterator<Item = Outil>) -> Groupe {
        let outils: Vec<Outil> = outils.into_iter().collect();
        let articles = outils
            .iter()
            .map(|&outil| {
                chrome::Article::new(icone_de(outil), crate::modele::nom_outil(outil))
                    .actif(self.outil == outil)
                    .raccourci(Some(outil.touche().to_ascii_uppercase().to_string()))
            })
            .collect();
        let familles = outils
            .iter()
            .enumerate()
            .filter(|(_, outil)| outil.ouvre_une_famille())
            .map(|(rang, _)| rang)
            .collect();
        Groupe::new(OUTILS, Genre::Exclusif, articles)
            .coupe_avant(familles)
            .repliable(tr().menus.outil)
    }

    fn groupe_de_l_historique(&self, ctx: &egui::Context) -> Groupe {
        let touche = |avec, touche| Some(ctx.format_shortcut(&KeyboardShortcut::new(avec, touche)));
        let (annulable, retablissable) = self.capture.as_ref().map_or((false, false), |c| {
            (c.edition.peut_annuler(), c.edition.peut_retablir())
        });
        let e = &tr().editeur;
        Groupe::new(
            HISTORIQUE,
            Genre::Actions,
            vec![
                chrome::Article::new(Icone::Annuler, e.annuler)
                    .permis(annulable)
                    .raccourci(touche(Modifiers::COMMAND, Key::Z)),
                chrome::Article::new(Icone::Retablir, e.retablir)
                    .permis(retablissable)
                    .raccourci(touche(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)),
            ],
        )
    }

    /// Les réglages de l'outil, puis le thème, qui les donne tous à la fois ; ce qu'on fait de ce
    /// qui est choisi — le disposer, le supprimer — vient après.
    fn reglages_et_theme(&self) -> Vec<Element> {
        let mut reglages = self.reglages_de_la_barre();
        let rang = reglages
            .iter()
            .position(|e| matches!(e, Element::Menu(m) if m.cle == MENU_DISPOSITION))
            .unwrap_or(reglages.len());
        reglages.insert(rang, Element::Menu(self.menu_des_themes()));
        reglages
    }

    /// Les annotations choisies, copiées : les menus de la barre les décrivent.
    fn choisies(&self) -> Vec<Annotation> {
        self.capture
            .as_ref()
            .map(|c| {
                c.edition
                    .selection()
                    .iter()
                    .filter_map(|&i| c.edition.document().annotations.get(i).cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Les bascules de la flèche telles que la barre les montre, (courbe, double pointe) :
    /// celles des flèches choisies quand le choix n'est fait que de flèches — vraies si
    /// toutes le sont —, celles des réglages pour l'outil flèche. `None` sans flèche en jeu.
    fn bascules_de_fleche(&self, choisies: &[Annotation]) -> Option<(bool, bool)> {
        if choisies.is_empty() {
            return (self.outil == Outil::Fleche)
                .then_some((self.reglages.courbe, self.reglages.double));
        }
        let fleches = choisies
            .iter()
            .map(|a| match a {
                Annotation::Fleche { milieu, double, .. } => Some((milieu.is_some(), *double)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        Some((fleches.iter().all(|f| f.0), fleches.iter().all(|f| f.1)))
    }

    /// Le style de texte que la barre montre : celui du texte en saisie ou des textes
    /// choisis, à défaut celui des réglages.
    fn style_de_texte_montre(&self) -> StyleTexte {
        let par_defaut = if self.outil == Outil::Bulle {
            StyleTexte::Bulle
        } else {
            self.reglages.style_de_texte
        };
        self.capture
            .as_ref()
            .and_then(|c| c.edition.style_des_textes())
            .unwrap_or(par_defaut)
    }

    /// L'habit que la barre montre : celui du texte en saisie ou du texte choisi, à défaut
    /// celui des réglages.
    fn habit_montre(&self) -> Habit {
        self.capture
            .as_ref()
            .and_then(|c| c.edition.habit_des_textes())
            .unwrap_or_else(|| Habit::des(&self.reglages))
    }

    /// L'ombre que la barre montre, quand ce qu'on règle peut en porter une hors d'une bulle —
    /// la bulle a la sienne, avec son bord : celle des annotations choisies, vraie si toutes
    /// l'ont ; celle du texte en saisie ; à défaut celle des réglages. `None` sans rien
    /// d'ombrable : un masque, un projecteur, une loupe, le surligneur.
    fn ombre_montree(&self, reglable: Reglable, choisies: &[Annotation]) -> Option<bool> {
        if reglable == Reglable::Texte
            && matches!(
                self.style_de_texte_montre(),
                StyleTexte::Encadre | StyleTexte::Bulle
            )
        {
            return None;
        }
        if !choisies.is_empty() {
            return self.capture.as_ref()?.edition.ombre_des_choisies();
        }
        if !styles::porte_une_ombre(self.outil) {
            return None;
        }
        let en_saisie = self
            .capture
            .as_ref()
            .and_then(|c| c.edition.habit_des_textes())
            .map(|habit| habit.ombre);
        Some(en_saisie.unwrap_or(self.reglages.ombre))
    }

    /// Le menu des thèmes (issue #64, ADR 0046) : le thème fourni et ceux de la configuration,
    /// le thème en cours coché ; enregistrer les styles dans le thème en cours, en créer un.
    fn menu_des_themes(&self) -> Menu {
        let t = &tr().themes;
        let fourni = Theme::capture_craft();
        let themes = std::iter::once(&fourni)
            .chain(&self.themes)
            .map(|theme| {
                chrome::Article::new(Icone::Theme, theme.nom.clone())
                    .actif(theme.nom == self.theme.nom)
            })
            .collect();
        // Le thème fourni ne s'écrit pas ; un thème que les styles n'ont pas quitté n'a rien
        // à recevoir.
        let a_enregistrer = self.theme.nom != THEME_PAR_DEFAUT
            && self.styles.vers_theme(&self.theme.nom) != self.theme;
        let gestes = vec![
            chrome::Article::new(Icone::Enregistrer, (t.enregistrer_dans)(&self.theme.nom))
                .permis(a_enregistrer),
            chrome::Article::new(Icone::Plus, t.nouveau_theme),
        ];
        Menu {
            cle: MENU_THEME,
            nom: t.theme.into(),
            apercu: Apercu::Nom(Icone::Theme, self.theme.nom.clone()),
            sections: vec![
                Section::new(
                    t.themes,
                    Reglage::Liste(Groupe::new(THEMES, Genre::Exclusif, themes)),
                ),
                Section::sans_titre(Reglage::Liste(Groupe::new(
                    GESTES_DU_THEME,
                    Genre::Actions,
                    gestes,
                ))),
            ],
        }
    }

    /// Le lien que la barre montre : celui des loupes choisies si elles l'ont toutes, à
    /// défaut celui des réglages.
    fn lien_montre(&self, choisies: &[Annotation]) -> Option<Lien> {
        let mut liens = choisies.iter().filter_map(|a| match a {
            Annotation::Loupe { lien, .. } => Some(*lien),
            _ => None,
        });
        match liens.next() {
            Some(premier) if liens.all(|l| l == premier) => premier,
            _ => self.reglages.lien_de_loupe,
        }
    }

    /// Le menu de la disposition d'une sélection : aligner, répartir, l'écart, et par
    /// rapport à quoi.
    fn menu_de_disposition(&self, n: usize) -> Menu {
        let mep = &tr().mise_en_page;
        let b = &tr().menus;
        let d = self.disposition;
        let reperes = self
            .capture
            .as_ref()
            .and_then(|c| c.edition.reperes())
            .map_or((0, 0), |r| (r.verticaux.len(), r.horizontaux.len()));
        let aligner_permis = |bord: Bord| match d.reference {
            Reference::Reperes => {
                if matches!(bord, Bord::Gauche | Bord::CentreH | Bord::Droite) {
                    reperes.0 > 0
                } else {
                    reperes.1 > 0
                }
            }
            _ => n >= 1,
        };
        let repartir_permis = |axe: Axe| match (d.ecart, d.reference) {
            (e, _) if e > 0 => n >= 2,
            (_, Reference::Selection) => n >= 3,
            (_, Reference::Image) => n >= 1,
            (_, Reference::Reperes) => {
                let r = if axe == Axe::Horizontal {
                    reperes.0
                } else {
                    reperes.1
                };
                n >= 1 && r >= 2
            }
        };
        Menu {
            cle: MENU_DISPOSITION,
            nom: b.disposition.into(),
            apercu: Apercu::Icone(Icone::Aligner(0)),
            sections: vec![
                Section::new(
                    b.aligner,
                    Reglage::Groupe(Groupe::new(
                        ALIGNER,
                        Genre::Actions,
                        Bord::TOUS
                            .iter()
                            .enumerate()
                            .map(|(i, &bord)| {
                                chrome::Article::new(Icone::Aligner(i as u8), mep.aligner[i])
                                    .permis(aligner_permis(bord))
                            })
                            .collect(),
                    )),
                ),
                Section::new(
                    b.repartir,
                    Reglage::Groupe(Groupe::new(
                        REPARTIR,
                        Genre::Actions,
                        [Axe::Horizontal, Axe::Vertical]
                            .iter()
                            .enumerate()
                            .map(|(i, &axe)| {
                                chrome::Article::new(Icone::Repartir(i as u8), mep.repartir[i])
                                    .permis(repartir_permis(axe))
                            })
                            .collect(),
                    )),
                ),
                Section::sans_titre(Reglage::Compteur {
                    cle: ECART,
                    etiquette: mep.ecart.into(),
                    valeur: d.ecart,
                    aide: mep.aide_de_l_ecart.into(),
                }),
                Section::new(
                    b.par_rapport_a,
                    Reglage::Groupe(Groupe::new(
                        REFERENCE,
                        Genre::Exclusif,
                        Reference::TOUTES
                            .iter()
                            .enumerate()
                            .map(|(i, &r)| {
                                chrome::Article::new(Icone::Reference(i as u8), mep.references[i])
                                    .actif(r == d.reference)
                            })
                            .collect(),
                    )),
                ),
            ],
        }
    }

    /// Les réglages de l'outil — ou de ce qui est choisi —, en menus de la barre (ADR 0041) :
    /// la couleur, le style ; pour une sélection, sa disposition et la corbeille.
    fn reglages_de_la_barre(&self) -> Vec<Element> {
        let choisies = self.choisies();
        if self.outil == Outil::Cadre && choisies.is_empty() {
            return self.menus_du_cadre();
        }
        if self.outil == Outil::Rogner {
            let e = &tr().editeur;
            let rogne = self
                .capture
                .as_ref()
                .is_some_and(|c| c.edition.document().rognage.is_some());
            return vec![Element::Groupe(Groupe::new(
                ROGNAGE,
                Genre::Actions,
                vec![
                    chrome::Article::new(Icone::Image, e.garder_toute_l_image).permis(rogne),
                    chrome::Article::new(Icone::Coche, e.finir_de_recadrer)
                        .permis(self.capture.is_some())
                        .raccourci(Some(tr().commun.touche_entree.into())),
                ],
            ))];
        }
        let b = &tr().menus;
        let o = &tr().outils;
        let reglable = Reglable::de(self.outil, &choisies);
        let mut couleur = None;
        let style;
        // La forme de la zone : celle d'un masque à tracer, ou celle qui choisit des
        // annotations. Un masque déjà posé garde la sienne.
        let zone = (choisies.is_empty() && matches!(self.outil, Outil::Masque | Outil::Selection))
            .then(|| {
                let actuelle = if self.outil == Outil::Masque {
                    self.reglages.zone_du_masque
                } else {
                    self.reglages.zone_de_selection
                };
                let articles = FormeDeZone::TOUTES
                    .iter()
                    .map(|&forme| {
                        let (icone, nom) = match (forme, self.outil) {
                            (FormeDeZone::Rectangle, Outil::Masque) => {
                                (Icone::ZoneRectangle, o.masque_rectangulaire)
                            }
                            (FormeDeZone::Rectangle, _) => {
                                (Icone::ZoneRectangle, o.choisir_dans_un_rectangle)
                            }
                            (FormeDeZone::Ellipse, Outil::Masque) => {
                                (Icone::ZoneEllipse, o.masque_en_ellipse)
                            }
                            (FormeDeZone::Ellipse, _) => {
                                (Icone::ZoneEllipse, o.choisir_dans_une_ellipse)
                            }
                            (FormeDeZone::Lasso, _) => (Icone::ZoneLasso, o.lasso),
                            (FormeDeZone::Libre, _) => (Icone::ZoneLibre, o.main_levee),
                        };
                        chrome::Article::new(icone, nom).actif(actuelle == forme)
                    })
                    .collect();
                Section::new(
                    b.zone,
                    Reglage::Groupe(Groupe::new(ZONE, Genre::Exclusif, articles)),
                )
            });
        if reglable == Reglable::Selection {
            style = zone.into_iter().collect();
        } else {
            if !matches!(
                reglable,
                Reglable::Masque | Reglable::Projecteur | Reglable::Tampon
            ) {
                let mut valeurs = choisies.iter().filter_map(espaces::couleur_selection);
                let actuelle = if choisies.is_empty() {
                    Some(self.reglages.couleur)
                } else {
                    valeurs.next().filter(|v| valeurs.all(|autre| autre == *v))
                };
                couleur = Some(Section::sans_titre(Reglage::Couleurs {
                    cle: COULEUR,
                    couleurs: palette()
                        .iter()
                        .map(|(nom, c)| ((*nom).to_owned(), vec![Color32::from_rgb(c.r, c.v, c.b)]))
                        .collect(),
                    choisie: palette().iter().position(|(_, c)| Some(*c) == actuelle),
                }));
            }
            style = self.sections_de_style(reglable, &choisies, zone);
        }
        let mut elements = Vec::new();
        if !style.is_empty() {
            elements.push(Element::Menu(Menu {
                cle: MENU_STYLE,
                nom: b.style.into(),
                apercu: apercu_du_style(&style),
                sections: style,
            }));
        }
        if let Some(section) = couleur {
            let c = self.reglages.couleur;
            elements.push(Element::Menu(Menu {
                cle: MENU_COULEUR,
                nom: b.couleur.into(),
                apercu: Apercu::Couleurs(vec![Color32::from_rgb(c.r, c.v, c.b)]),
                sections: vec![section],
            }));
        }
        // La sélection, rien de choisi, ne règle que la forme de sa zone ; un tampon n'a pas
        // de taille à choisir.
        if !matches!(reglable, Reglable::Selection | Reglable::Tampon) {
            elements.extend(self.menu_des_tailles(reglable).map(Element::Menu));
        }
        // Le masquage assisté, avec l'outil masque, rien de choisi (issue #62).
        if self.outil == Outil::Masque && choisies.is_empty() {
            let t = &tr().masquage_assiste;
            let en_lecture = self.masquage.as_ref().is_some_and(Masquage::en_lecture);
            elements.push(Element::Groupe(Groupe::new(
                MASQUAGE_ASSISTE,
                Genre::Actions,
                vec![
                    chrome::Article::new(Icone::MasquageAssiste, t.bouton)
                        .permis(self.capture.is_some() && !en_lecture)
                        .actif(self.masquage.is_some()),
                ],
            )));
        }
        if !choisies.is_empty() {
            let supprimer = if cfg!(target_os = "macos") {
                "⌫"
            } else {
                tr().commun.touche_suppr
            };
            let nom = if choisies.len() > 1 {
                tr().editeur.supprimer_les_annotations
            } else {
                tr().editeur.supprimer_l_annotation
            };
            elements.push(Element::Menu(self.menu_de_disposition(choisies.len())));
            elements.push(Element::Groupe(Groupe::new(
                SUPPRIMER,
                Genre::Actions,
                vec![chrome::Article::new(Icone::Supprimer, nom).raccourci(Some(supprimer.into()))],
            )));
        }
        elements
    }

    /// Les sections du menu du style d'un outil, ou de ce qui est choisi : la forme de ce
    /// qu'il dessine, puis le numéro d'une étape. `zone` : la forme d'un masque à tracer.
    fn sections_de_style(
        &self,
        reglable: Reglable,
        choisies: &[Annotation],
        zone: Option<Section>,
    ) -> Vec<Section> {
        let b = &tr().menus;
        let o = &tr().outils;
        let mut style = Vec::new();
        if reglable == Reglable::Tampon {
            // Celle des tampons choisis s'ils l'ont tous la même ; à défaut, celle de l'outil.
            let montree = self
                .capture
                .as_ref()
                .filter(|_| !choisies.is_empty())
                .and_then(|c| c.edition.opacite_des_tampons())
                .unwrap_or(self.reglages.opacite_du_tampon);
            style.push(Section::new(
                b.opacite,
                Reglage::Groupe(Groupe::new(
                    OPACITE,
                    Genre::Exclusif,
                    OPACITES
                        .iter()
                        .enumerate()
                        .map(|(i, &opacite)| {
                            chrome::Article::new(Icone::Opacite(i as u8), o.opacites[i])
                                .actif(opacite == montree)
                        })
                        .collect(),
                )),
            ));
        }
        if let Some((courbe, double)) = self.bascules_de_fleche(choisies) {
            // Le style des flèches choisies, s'il est le même pour toutes, sinon aucun ; celui
            // des réglages pour l'outil. Une flèche que les bascules ont changée n'en a pas.
            style.push(Section::new(
                b.style,
                Reglage::Groupe(Groupe::new(
                    STYLE_DE_FLECHE,
                    Genre::Exclusif,
                    STYLES_DE_FLECHE
                        .iter()
                        .zip(o.styles_de_fleche)
                        .map(|(style, nom)| {
                            let actif = if choisies.is_empty() {
                                self.reglages.profil == style.profil
                                    && self.reglages.courbe == style.courbe
                                    && self.reglages.double == style.double
                            } else {
                                choisies.iter().all(|a| style.est_celui_de(a))
                            };
                            chrome::Article::new(style.icone, nom).actif(actif)
                        })
                        .collect(),
                )),
            ));
            style.push(Section::new(
                b.options,
                Reglage::Groupe(Groupe::new(
                    FLECHE,
                    Genre::Bascules,
                    vec![
                        chrome::Article::new(Icone::FlecheCourbe, o.fleche_courbe).actif(courbe),
                        chrome::Article::new(Icone::DoublePointe, o.double_pointe).actif(double),
                    ],
                )),
            ));
        }
        if reglable == Reglable::Texte {
            let montre = self.style_de_texte_montre();
            // L'outil bulle est un style à lui seul : il n'en propose pas d'autre.
            if !(self.outil == Outil::Bulle && choisies.is_empty()) {
                style.push(Section::new(
                    b.style,
                    Reglage::Groupe(Groupe::new(
                        STYLE_DE_TEXTE,
                        Genre::Exclusif,
                        StyleTexte::TOUS
                            .iter()
                            .zip(o.styles_de_texte)
                            .map(|(&style, nom)| {
                                chrome::Article::new(icone_du_style_de_texte(style), nom)
                                    .actif(style == montre)
                            })
                            .collect(),
                    )),
                ));
            }
            let habit = self.habit_montre();
            if matches!(montre, StyleTexte::Encadre | StyleTexte::Bulle) {
                style.push(Section::new(
                    b.forme,
                    Reglage::Groupe(Groupe::new(
                        FORME_DE_BULLE,
                        Genre::Exclusif,
                        FormeDeBulle::TOUTES
                            .iter()
                            .enumerate()
                            .map(|(i, &forme)| {
                                chrome::Article::new(
                                    Icone::FormeDeBulle(i as u8),
                                    o.formes_de_bulle[i],
                                )
                                .actif(forme == habit.forme)
                            })
                            .collect(),
                    )),
                ));
            }
            if montre == StyleTexte::Bulle {
                style.push(Section::new(
                    b.queue,
                    Reglage::Groupe(Groupe::new(
                        QUEUE,
                        Genre::Exclusif,
                        Queue::TOUTES
                            .iter()
                            .enumerate()
                            .map(|(i, &queue)| {
                                chrome::Article::new(Icone::Queue(i as u8), o.queues[i])
                                    .actif(queue == habit.queue)
                            })
                            .collect(),
                    )),
                ));
            }
            if matches!(montre, StyleTexte::Encadre | StyleTexte::Bulle) {
                style.push(Section::new(
                    b.bord_et_ombre,
                    Reglage::Groupe(Groupe::new(
                        HABILLAGE,
                        Genre::Bascules,
                        vec![
                            chrome::Article::new(Icone::Habillage(0), o.bord_de_bulle)
                                .actif(habit.bord),
                            chrome::Article::new(Icone::Habillage(1), o.ombre_portee)
                                .actif(habit.ombre),
                        ],
                    )),
                ));
            }
        }
        if let Some((actuelle, noms)) = self.silhouette_montree(reglable, choisies) {
            style.push(Section::new(
                b.forme,
                Reglage::Groupe(Groupe::new(
                    SILHOUETTE,
                    Genre::Exclusif,
                    Silhouette::TOUTES
                        .iter()
                        .zip(noms)
                        .map(|(&forme, nom)| {
                            let icone = match forme {
                                Silhouette::Rectangle => Icone::ZoneRectangle,
                                Silhouette::Ellipse => Icone::ZoneEllipse,
                            };
                            chrome::Article::new(icone, nom).actif(forme == actuelle)
                        })
                        .collect(),
                )),
            ));
        }
        if reglable == Reglable::Loupe {
            let montre = self.lien_montre(choisies);
            let liens = std::iter::once(None).chain(Lien::TOUS.into_iter().map(Some));
            style.push(Section::new(
                b.lien,
                Reglage::Groupe(Groupe::new(
                    LIEN,
                    Genre::Exclusif,
                    liens
                        .enumerate()
                        .map(|(i, lien)| {
                            chrome::Article::new(Icone::Lien(i as u8), o.liens[i])
                                .actif(lien == montre)
                        })
                        .collect(),
                )),
            ));
        }
        if reglable == Reglable::Etape {
            style.push(Section::new(
                b.forme,
                Reglage::Groupe(Groupe::new(
                    FORME_ETAPE,
                    Genre::Exclusif,
                    formes_d_etape()
                        .iter()
                        .map(|&(forme, icone, nom)| {
                            chrome::Article::new(icone, nom).actif(self.reglages.forme == forme)
                        })
                        .collect(),
                )),
            ));
        }
        if reglable == Reglable::Masque {
            // L'effet d'abord : c'est lui que montre le bouton du menu.
            style.push(Section::new(
                b.effet,
                Reglage::Groupe(Groupe::new(
                    MOTIF,
                    Genre::Exclusif,
                    motifs()
                        .iter()
                        .map(|&(motif, icone, nom)| {
                            chrome::Article::new(icone, nom).actif(self.reglages.motif == motif)
                        })
                        .collect(),
                )),
            ));
        }
        if let Some(ombre) = self.ombre_montree(reglable, choisies) {
            style.push(Section::new(
                b.ombre,
                Reglage::Groupe(Groupe::new(
                    OMBRE,
                    Genre::Bascules,
                    vec![chrome::Article::new(Icone::Habillage(1), o.ombre_portee).actif(ombre)],
                )),
            ));
        }
        style.extend(zone);
        // Le numéro : celui de la prochaine étape, ou celui de l'étape choisie. Il tient au
        // document ouvert : sans capture, il n'y en a pas.
        if reglable == Reglable::Etape
            && let Some(c) = &self.capture
        {
            let choisie = c.edition.numero_de_la_selection();
            let (etiquette, aide) = match choisie {
                Some(_) => (o.numero, o.aide_du_numero),
                None => (o.suivant, o.aide_du_suivant),
            };
            style.push(Section::sans_titre(Reglage::Compteur {
                cle: NUMERO,
                etiquette: etiquette.into(),
                valeur: choisie.unwrap_or_else(|| c.edition.numero_suivant()),
                aide: aide.into(),
            }));
        }
        style
    }

    /// Le menu des tailles : l'épaisseur d'un trait, la taille d'un texte ou d'une étape, le
    /// grain d'un masque, le voile d'un projecteur, le grossissement d'une loupe — et pour un
    /// texte, l'alignement de ses lignes, qui fait avec la taille un menu du texte.
    fn menu_des_tailles(&self, reglable: Reglable) -> Option<Menu> {
        let b = &tr().menus;
        let o = &tr().outils;
        let mut sections = Vec::new();
        // L'aplat n'a pas de taille : il couvre, d'un noir uni.
        if !(reglable == Reglable::Masque && self.reglages.motif == Motif::Aplat) {
            let carree = self.reglages.forme == FormeEtape::Carre;
            sections.push(Section::new(
                reglable.titre_des_tailles(),
                Reglage::Groupe(Groupe::new(
                    TAILLE,
                    Genre::Exclusif,
                    Taille::TOUTES
                        .into_iter()
                        .enumerate()
                        .map(|(n, taille)| {
                            let (icone, nom) = reglable.taille(n as u8, taille, carree);
                            chrome::Article::new(icone, nom).actif(self.reglages.taille == taille)
                        })
                        .collect(),
                )),
            ));
        }
        if reglable == Reglable::Texte {
            let habit = self.habit_montre();
            sections.push(Section::new(
                b.alignement,
                Reglage::Groupe(Groupe::new(
                    ALIGNEMENT,
                    Genre::Exclusif,
                    Alignement::TOUS
                        .iter()
                        .enumerate()
                        .map(|(i, &a)| {
                            chrome::Article::new(Icone::AlignementTexte(i as u8), o.alignements[i])
                                .actif(a == habit.alignement)
                        })
                        .collect(),
                )),
            ));
        }
        if sections.is_empty() {
            return None;
        }
        Some(Menu {
            cle: MENU_TAILLE,
            nom: if reglable == Reglable::Texte {
                b.texte
            } else {
                b.taille
            }
            .into(),
            apercu: apercu_du_style(&sections),
            sections,
        })
    }

    /// La forme qu'un projecteur ou une loupe montre dans la barre, et les noms de ses
    /// boutons : celle des annotations choisies si elles l'ont toutes, à défaut celle des
    /// réglages. `None` sans projecteur ni loupe en jeu.
    fn silhouette_montree(
        &self,
        reglable: Reglable,
        choisies: &[Annotation],
    ) -> Option<(Silhouette, [&'static str; 2])> {
        let o = &tr().outils;
        let (reglee, noms) = match reglable {
            Reglable::Projecteur => (self.reglages.forme_du_projecteur, o.formes_du_projecteur),
            Reglable::Loupe => (self.reglages.forme_de_la_loupe, o.formes_de_la_loupe),
            _ => return None,
        };
        let mut formes = choisies.iter().filter_map(|a| match a {
            Annotation::Projecteur { forme, .. } | Annotation::Loupe { forme, .. } => Some(*forme),
            _ => None,
        });
        let commune = formes
            .next()
            .filter(|premiere| formes.all(|f| f == *premiere));
        Some((commune.unwrap_or(reglee), noms))
    }

    /// Les réglages du cadre en vigueur : ceux du document, pas les derniers choisis —
    /// après une annulation, ou à l'ouverture d'un document encadré, la barre dit ce
    /// qu'on voit.
    fn reglages_du_cadre_actuels(&self) -> ReglagesCadre {
        match &self.capture {
            Some(c) => ReglagesCadre::reconnaitre(
                c.edition.cadre(),
                self.reglages.echelle,
                &self.reglages_cadre,
            ),
            None => self.reglages_cadre.clone(),
        }
    }

    /// Les menus du cadre (issue #18) : sa couleur, s'il en a une, et son style — ce qui agit
    /// sur lui, et rien d'autre.
    fn menus_du_cadre(&self) -> Vec<Element> {
        let b = &tr().menus;
        let actuels = self.reglages_du_cadre_actuels();
        let options = actuels.style.options();
        let en_couleurs = |c: &[ccraft_coeur::Couleur]| -> Vec<Color32> {
            c.iter().map(|c| Color32::from_rgb(c.r, c.v, c.b)).collect()
        };
        let mut couleur = Vec::new();
        if options.degrade {
            couleur.push(Section::new(
                b.degrades,
                Reglage::Couleurs {
                    cle: DEGRADE_DU_CADRE,
                    couleurs: cadres::degrades()
                        .iter()
                        .map(|(nom, couleurs)| ((*nom).to_owned(), en_couleurs(couleurs)))
                        .collect(),
                    choisie: actuels.degrade_choisi(),
                },
            ));
        }
        if options.couleur {
            couleur.push(Section::new(
                b.couleurs,
                Reglage::Couleurs {
                    cle: COULEUR_DU_CADRE,
                    couleurs: palette_du_cadre()
                        .iter()
                        .map(|(nom, c)| ((*nom).to_owned(), en_couleurs(&[*c])))
                        .collect(),
                    choisie: palette_du_cadre()
                        .iter()
                        .position(|(_, c)| *c == actuels.couleur),
                },
            ));
        }
        let mut style = vec![Section::new(
            b.style,
            Reglage::Groupe(Groupe::new(
                STYLE,
                Genre::Exclusif,
                Style::TOUS
                    .iter()
                    .map(|&style| {
                        chrome::Article::new(icone_du_style(style), style.description())
                            .actif(actuels.style == style)
                    })
                    .collect(),
            )),
        )];
        let mut taille = Vec::new();
        if options.taille {
            taille.push(Section::new(
                b.taille,
                Reglage::Groupe(Groupe::new(
                    TAILLE_DU_CADRE,
                    Genre::Exclusif,
                    Taille::TOUTES
                        .into_iter()
                        .enumerate()
                        .map(|(n, taille)| {
                            chrome::Article::new(Icone::Epaisseur(n as u8), actuels.style.taille(n))
                                .actif(actuels.taille == taille)
                        })
                        .collect(),
                )),
            ));
        }
        let bascules = bascules_du_cadre(&options);
        if !bascules.is_empty() {
            style.push(Section::new(
                b.options,
                Reglage::Groupe(Groupe::new(
                    BASCULES_DU_CADRE,
                    Genre::Bascules,
                    bascules
                        .iter()
                        .map(|b| {
                            let (icone, nom) = b.icone_et_nom();
                            chrome::Article::new(icone, nom).actif(b.lire(&actuels))
                        })
                        .collect(),
                )),
            ));
        }
        if options.cotes {
            style.push(Section::new(
                b.bords_dechires,
                Reglage::Groupe(Groupe::new(
                    COTES,
                    Genre::Bascules,
                    tr().outils
                        .cotes_dechires
                        .iter()
                        .enumerate()
                        .map(|(n, nom)| {
                            chrome::Article::new(Icone::Cote(n as u8), *nom).actif(actuels.cotes[n])
                        })
                        .collect(),
                )),
            ));
        }
        let mut menus = Vec::new();
        if !couleur.is_empty() {
            let montree = if options.degrade {
                en_couleurs(&actuels.degrade.couleurs)
            } else {
                en_couleurs(&[actuels.couleur])
            };
            menus.push(Element::Menu(Menu {
                cle: MENU_COULEUR,
                nom: b.couleur.into(),
                apercu: Apercu::Couleurs(montree),
                sections: couleur,
            }));
        }
        menus.push(Element::Menu(Menu {
            cle: MENU_STYLE,
            nom: b.style.into(),
            apercu: Apercu::Icone(icone_du_style(actuels.style)),
            sections: style,
        }));
        if !taille.is_empty() {
            menus.push(Element::Menu(Menu {
                cle: MENU_TAILLE,
                nom: b.taille.into(),
                apercu: apercu_du_style(&taille),
                sections: taille,
            }));
        }
        menus
    }

    /// Fait ce que le chrome a reçu.
    /// Ce que la barre a reçu. Un choix de style va aussi au style des outils qu'il règle —
    /// ceux des annotations choisies, ou l'outil en main —, champ par champ (ADR 0046).
    fn appliquer(&mut self, ctx: &egui::Context, evenements: Vec<Evenement>) {
        for evenement in evenements {
            let du_style =
                matches!(&evenement, Evenement::Clic { cle, .. } if CLES_DU_STYLE.contains(cle));
            let avant = du_style.then(|| (self.reglages.clone(), self.outils_regles()));
            self.appliquer_un(ctx, evenement);
            if let Some((avant, outils)) = avant
                && self.reglages != avant
            {
                self.styles.retenir(&outils, &avant, &self.reglages);
                self.memoriser_le_style();
                // Ce qu'on a changé sur d'autres outils ne change pas celui en main.
                self.styles.porter_sur(self.outil, &mut self.reglages);
            }
        }
    }

    /// Les outils dont la barre règle le style : ceux des annotations choisies ; à défaut,
    /// celui du texte en saisie — une bulle reprise par l'outil texte reste une bulle —, ou
    /// l'outil en main.
    fn outils_regles(&self) -> Vec<Outil> {
        let mut outils = Vec::new();
        for a in self.choisies() {
            let outil = styles::outil_de(&a);
            if !outils.contains(&outil) {
                outils.push(outil);
            }
        }
        if outils.is_empty() {
            let bulle_en_saisie = self
                .capture
                .as_ref()
                .and_then(|c| c.edition.texte_en_cours())
                .is_some_and(|t| t.pointe().is_some());
            outils.push(if bulle_en_saisie {
                Outil::Bulle
            } else {
                self.outil
            });
        }
        outils
    }

    fn appliquer_un(&mut self, ctx: &egui::Context, evenement: Evenement) {
        match evenement {
            Evenement::Clic {
                cle: DEBUT,
                index: 0,
            } => self.basculer_le_tiroir(ctx),
            Evenement::Clic { cle: DEBUT, .. } => self.dialogue_ouvrir(),
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 0,
            } => {
                self.enregistrer();
            }
            Evenement::Clic {
                cle: HISTORIQUE,
                index: 0,
            } => self.annuler(),
            Evenement::Clic {
                cle: HISTORIQUE, ..
            } => self.retablir(),
            Evenement::Clic {
                cle: PROFILS,
                index,
            } => self.activer_le_profil(index),
            Evenement::Clic {
                cle: PERSONNALISER, ..
            } => self.personnaliser(),
            Evenement::Clic {
                cle: OUTILS | AUTRES_OUTILS,
                index,
            } => {
                let outil = if matches!(evenement, Evenement::Clic { cle: OUTILS, .. }) {
                    self.outils_du_profil().nth(index)
                } else {
                    Outil::TOUS
                        .get(index)
                        .copied()
                        .filter(|o| self.session.is_none() || *o != Outil::Rogner)
                };
                if let Some(outil) = outil {
                    self.choisir_outil(outil);
                }
            }
            Evenement::Clic { cle: EXPORTER, .. } => self.exporter(),
            Evenement::Clic {
                cle: OPACITE,
                index,
            } => {
                if let Some(&opacite) = OPACITES.get(index) {
                    self.reglages.opacite_du_tampon = opacite;
                    if let Some(c) = &mut self.capture {
                        c.edition.opacifier_les_tampons(opacite);
                    }
                }
            }
            Evenement::Clic { cle: OMBRE, .. } => {
                let choisies = self.choisies();
                let reglable = Reglable::de(self.outil, &choisies);
                if let Some(ombre) = self.ombre_montree(reglable, &choisies) {
                    self.reglages.ombre = !ombre;
                    if let Some(c) = &mut self.capture {
                        c.edition.ombrer_selection(!ombre);
                    }
                }
            }
            Evenement::Clic { cle: THEMES, index } => {
                let theme = match index {
                    0 => Some(Theme::capture_craft()),
                    n => self.themes.get(n - 1).cloned(),
                };
                if let Some(theme) = theme {
                    self.choisir_le_theme(theme);
                }
            }
            Evenement::Clic {
                cle: GESTES_DU_THEME,
                index: 0,
            } => self.enregistrer_le_theme(),
            Evenement::Clic {
                cle: GESTES_DU_THEME,
                ..
            } => self.ouvrir_le_nouveau_theme(),
            Evenement::Clic { cle: COPIER, .. } => {
                self.copier(ctx);
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 2,
            }
            | Evenement::Clic {
                cle: partage::APERCU,
                ..
            } => self.ouvrir_apercu(partage::But::Apercu),
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 3,
            } => {
                self.demander(
                    dialogues::Demande::ouvrir(
                        tr().comparaison.autre,
                        tr().editeur.capture_ou_document,
                        &["png", "json"],
                    ),
                    SuiteDuDialogue::Comparer,
                );
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 4,
            } => match plateforme::lire_le_presse_papiers() {
                Ok(plateforme::DuPressePapiers::Fichier(p)) => self.comparer_au_fichier(&p),
                Ok(plateforme::DuPressePapiers::Image(image)) => self.comparer_a(
                    crate::comparaison::Source::nouvelle(image, tr().partage.copie.into(), None),
                ),
                Err(e) => self.signaler(e),
            },
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 5,
            } => {
                self.recapturer = true;
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 17,
            } => {
                let prise = self.capture.as_ref().map(|c| crate::actualisation::Prise {
                    document: c.edition.document().clone(),
                    png: c.ouvert.png.clone(),
                    zone: c.zone(),
                    prive: c.confidentielle,
                });
                self.montage = Some(crate::montage::Atelier::nouveau(
                    prise,
                    self.confidentielle(),
                ));
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 13,
            } => {
                if self.confidentielle() {
                    self.signaler(tr().recette.confidentiel);
                } else if let Some(image) =
                    self.aplatie(&self.configuration.tampon(SortieDeLImage::Enregistrement))
                    && let Some(c) = &self.capture
                {
                    let mut a = crate::comparaison::Source::nouvelle(
                        image,
                        c.ouvert.nom().to_owned(),
                        Some(c.edition.document().clone()),
                    );
                    // Ce qu'on y épingle nomme sa capture : la bibliothèque le dit avant de la jeter.
                    a.chemin = c.visible().map(Path::to_path_buf);
                    self.recette = Some(crate::recette::Atelier::nouveau(a, &self.configuration));
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 15,
            } => {
                if !self.confidentielle()
                    && let Some(c) = &self.capture
                {
                    self.relecture = Some(crate::relecture::Atelier::editeur(
                        &self.configuration,
                        c.edition.document().clone(),
                        c.ouvert.origine.clone(),
                    ));
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 16,
            } => {
                if !self.confidentielle()
                    && let Some(c) = &self.capture
                {
                    self.diffusion = Some(crate::diffusion::Atelier::editeur(
                        &self.configuration,
                        c.edition.document().clone(),
                        c.ouvert.origine.clone(),
                    ));
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 14,
            } => {
                if self.confidentielle() {
                    self.signaler(tr().synthese.confidentiel.to_owned());
                } else if let Some(c) = &self.capture {
                    match crate::synthese::Atelier::editeur(
                        &c.edition,
                        &c.ouvert.origine,
                        c.ouvert.chemin.as_deref(),
                    ) {
                        Ok(a) => self.synthese = Some(a),
                        Err(e) => self.signaler(e),
                    }
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 12,
            } => {
                if self.confidentielle() {
                    self.signaler(tr().extraction.confidentiel.to_owned());
                } else if let Some(c) = &self.capture {
                    match crate::extraction::Atelier::editeur(
                        &c.edition,
                        &c.ouvert.origine,
                        c.ouvert.chemin.as_deref(),
                    ) {
                        Ok(a) => self.extraction = Some(a),
                        Err(e) => self.signaler(e),
                    }
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 11,
            } => {
                self.ouvrir_le_studio();
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 10,
            } => self.mesurer(false),
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 9,
            } => {
                let prive = self.confidentielle();
                if let Some(c) = &mut self.capture {
                    match crate::defilement::Pagination::nouvelle(
                        c.edition.document(),
                        &c.ouvert.origine,
                        &self.configuration,
                        prive,
                        std::mem::take(&mut c.lecture_des_pages),
                    ) {
                        Ok(a) => self.pagination = Some(a),
                        Err(e) => self.signaler(e),
                    }
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 8,
            } => {
                if let Some(c) = &self.capture {
                    match crate::maquette::Atelier::nouveau(
                        c.edition.document(),
                        (*c.ouvert.origine).clone(),
                        self.confidentielle(),
                    ) {
                        Ok(a) => self.maquette = Some(a),
                        Err(e) => self.signaler(e.to_owned()),
                    }
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 7,
            } => {
                if let Some(c) = &self.capture {
                    self.illustration = Some(crate::illustration::Atelier::nouveau(
                        crate::actualisation::Prise {
                            document: c.edition.document().clone(),
                            png: c.ouvert.png.clone(),
                            zone: c.zone(),
                            prive: self.confidentielle(),
                        },
                        &self.configuration,
                    ));
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                index: 6,
            } => {
                if let Some(c) = &self.capture {
                    self.actualisation = Some(crate::actualisation::Actualisation::nouvelle(
                        crate::actualisation::Prise {
                            document: c.edition.document().clone(),
                            png: c.ouvert.png.clone(),
                            zone: c.zone(),
                            prive: c.confidentielle,
                        },
                    ));
                }
            }
            Evenement::Clic {
                cle: AUTRES_SORTIES,
                ..
            } => {
                if !self.controler_la_sortie(partage::But::CopierEtFermer) && self.copier(ctx) {
                    self.fermer = true;
                }
            }
            Evenement::Clic { cle: SUPPRIMER, .. } => self.supprimer(),
            Evenement::Clic {
                cle: MASQUAGE_ASSISTE,
                ..
            } => self.lancer_le_masquage(ctx),
            Evenement::Clic {
                cle: ROGNAGE,
                index: 0,
            } => {
                if let Some(c) = &mut self.capture {
                    c.edition.rogner(None);
                }
            }
            Evenement::Clic { cle: ROGNAGE, .. } => self.choisir_outil(Outil::Selection),
            Evenement::Clic { cle: ZONE, index } => {
                let Some(&forme) = FormeDeZone::TOUTES.get(index) else {
                    return;
                };
                let actuelle = if self.outil == Outil::Masque {
                    &mut self.reglages.zone_du_masque
                } else {
                    &mut self.reglages.zone_de_selection
                };
                if *actuelle != forme {
                    *actuelle = forme;
                    if let Some(c) = &mut self.capture {
                        c.edition.abandonner_geste();
                    }
                }
            }
            Evenement::Clic {
                cle: COULEUR,
                index,
            } => {
                if let Some(&(_, couleur)) = palette().get(index) {
                    self.reglages.couleur = couleur;
                    if let Some(c) = &mut self.capture {
                        c.edition.colorer_selection(couleur);
                    }
                }
            }
            Evenement::Clic {
                cle: FORME_ETAPE,
                index,
            } => {
                if let Some(&(forme, _, _)) = formes_d_etape().get(index) {
                    self.reglages.forme = forme;
                    if let Some(c) = &mut self.capture {
                        c.edition.changer_forme_selection(&self.reglages);
                    }
                }
            }
            Evenement::Clic {
                cle: STYLE_DE_FLECHE,
                index,
            } => {
                if let Some(style) = STYLES_DE_FLECHE.get(index) {
                    self.reglages.profil = style.profil;
                    self.reglages.courbe = style.courbe;
                    self.reglages.double = style.double;
                    if let Some(c) = &mut self.capture {
                        c.edition
                            .styler_les_fleches(style.profil, style.courbe, style.double);
                    }
                }
            }
            Evenement::Clic { cle: FLECHE, index } => {
                let choisies = self.choisies();
                if let Some((courbe, double)) = self.bascules_de_fleche(&choisies) {
                    match index {
                        0 => {
                            self.reglages.courbe = !courbe;
                            if let Some(c) = &mut self.capture {
                                c.edition.courber_selection(!courbe);
                            }
                        }
                        1 => {
                            self.reglages.double = !double;
                            if let Some(c) = &mut self.capture {
                                c.edition.doubler_selection(!double);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Evenement::Clic {
                cle: STYLE_DE_TEXTE,
                index,
            } => {
                if let Some(&style) = StyleTexte::TOUS.get(index) {
                    self.reglages.style_de_texte = style;
                    if let Some(c) = &mut self.capture {
                        c.edition.styler_les_textes(style);
                    }
                }
            }
            Evenement::Clic { cle: MOTIF, index } => {
                if let Some(&(motif, _, _)) = motifs().get(index) {
                    self.reglages.motif = motif;
                    if let Some(c) = &mut self.capture {
                        c.edition.changer_motif_selection(&self.reglages);
                    }
                }
            }
            Evenement::Clic { cle: TAILLE, index } => {
                if let Some(&taille) = Taille::TOUTES.get(index) {
                    self.reglages.taille = taille;
                    if let Some(c) = &mut self.capture {
                        c.edition.dimensionner_selection(&self.reglages);
                    }
                }
            }
            Evenement::Valeur {
                cle: NUMERO,
                valeur,
            } => {
                if let Some(c) = &mut self.capture {
                    match c.edition.numero_de_la_selection() {
                        Some(_) => {
                            c.edition.renumeroter_selection(valeur);
                        }
                        None => c.edition.choisir_numero_suivant(valeur),
                    }
                }
            }
            Evenement::Clic { cle: STYLE, index } => {
                if let Some(&style) = Style::TOUS.get(index) {
                    self.changer_le_cadre(|actuels, choisis| *choisis = actuels.vers(style));
                }
            }
            Evenement::Clic {
                cle: COULEUR_DU_CADRE,
                index,
            } => {
                if let Some(&(_, couleur)) = palette_du_cadre().get(index) {
                    self.changer_le_cadre(|_, choisis| choisis.couleur = couleur);
                }
            }
            Evenement::Clic {
                cle: DEGRADE_DU_CADRE,
                index,
            } => self.changer_le_cadre(|_, choisis| choisis.choisir_le_degrade(index)),
            Evenement::Clic {
                cle: SILHOUETTE,
                index,
            } => {
                if let Some(&forme) = Silhouette::TOUTES.get(index) {
                    match Reglable::de(self.outil, &self.choisies()) {
                        Reglable::Projecteur => self.reglages.forme_du_projecteur = forme,
                        Reglable::Loupe => self.reglages.forme_de_la_loupe = forme,
                        _ => return,
                    }
                    if let Some(c) = &mut self.capture {
                        c.edition.changer_silhouette_selection(&self.reglages);
                    }
                }
            }
            Evenement::Clic {
                cle: TAILLE_DU_CADRE,
                index,
            } => {
                if let Some(&taille) = Taille::TOUTES.get(index) {
                    self.changer_le_cadre(|_, choisis| choisis.taille = taille);
                }
            }
            Evenement::Clic {
                cle: BASCULES_DU_CADRE,
                index,
            } => self.changer_le_cadre(|actuels, choisis| {
                if let Some(bascule) = bascules_du_cadre(&actuels.style.options()).get(index) {
                    bascule.ecrire(choisis, !bascule.lire(actuels));
                }
            }),
            Evenement::Clic { cle: COTES, index } => {
                self.changer_le_cadre(|actuels, choisis| {
                    if index < 4 {
                        choisis.cotes[index] = !actuels.cotes[index];
                        // Au moins un côté : sans lui, la déchirure n'aurait rien à déchirer.
                        if !choisis.cotes.contains(&true) {
                            choisis.cotes[index] = true;
                        }
                    }
                })
            }
            Evenement::Clic {
                cle: FORME_DE_BULLE,
                index,
            } => {
                if let Some(&forme) = FormeDeBulle::TOUTES.get(index) {
                    self.reglages.forme_de_bulle = forme;
                    self.habiller_les_bulles();
                }
            }
            Evenement::Clic { cle: QUEUE, index } => {
                if let Some(&queue) = Queue::TOUTES.get(index) {
                    self.reglages.queue = queue;
                    self.habiller_les_bulles();
                }
            }
            Evenement::Clic {
                cle: HABILLAGE,
                index,
            } => {
                let habit = self.habit_montre();
                match index {
                    0 => self.reglages.bord = !habit.bord,
                    1 => self.reglages.ombre = !habit.ombre,
                    _ => return,
                }
                // Ce qu'on n'a pas touché reste tel que la barre le montrait.
                if index == 0 {
                    self.reglages.ombre = habit.ombre;
                } else {
                    self.reglages.bord = habit.bord;
                }
                self.reglages.forme_de_bulle = habit.forme;
                self.reglages.queue = habit.queue;
                self.habiller_les_bulles();
            }
            Evenement::Clic {
                cle: ALIGNEMENT,
                index,
            } => {
                if let Some(&alignement) = Alignement::TOUS.get(index) {
                    self.reglages.alignement = alignement;
                    if let Some(c) = &mut self.capture {
                        c.edition.aligner_les_textes(alignement);
                    }
                }
            }
            Evenement::Clic { cle: LIEN, index } => {
                let lien = index
                    .checked_sub(1)
                    .and_then(|i| Lien::TOUS.get(i).copied());
                if index <= Lien::TOUS.len() {
                    self.reglages.lien_de_loupe = lien;
                    if let Some(c) = &mut self.capture {
                        c.edition.lier_les_loupes(lien);
                    }
                }
            }
            Evenement::Clic {
                cle: ALIGNER,
                index,
            } => {
                if let (Some(&bord), Some(c)) = (Bord::TOUS.get(index), &mut self.capture) {
                    c.edition.aligner(bord, self.disposition.reference);
                }
            }
            Evenement::Clic {
                cle: REPARTIR,
                index,
            } => {
                let axe = if index == 0 {
                    Axe::Horizontal
                } else {
                    Axe::Vertical
                };
                let ecart = (self.disposition.ecart > 0).then_some(self.disposition.ecart as f32);
                if let Some(c) = &mut self.capture {
                    c.edition.repartir(axe, ecart, self.disposition.reference);
                }
            }
            Evenement::Clic {
                cle: REFERENCE,
                index,
            } => {
                if let Some(&reference) = Reference::TOUTES.get(index) {
                    self.disposition.reference = reference;
                }
            }
            Evenement::Valeur { cle: ECART, valeur } => {
                self.disposition.ecart = valeur.min(10_000);
            }
            _ => {}
        }
    }

    /// Donne la bulle des réglages aux textes choisis et au texte en saisie.
    fn habiller_les_bulles(&mut self) {
        if let Some(c) = &mut self.capture {
            c.edition.habiller_les_bulles(&self.reglages);
        }
    }

    /// Change le cadre du document : `changer` reçoit les réglages en vigueur et ceux qu'on
    /// choisit, d'abord égaux.
    fn changer_le_cadre(&mut self, changer: impl FnOnce(&ReglagesCadre, &mut ReglagesCadre)) {
        let actuels = self.reglages_du_cadre_actuels();
        let mut choisis = actuels.clone();
        changer(&actuels, &mut choisis);
        if choisis != actuels {
            self.reglages_cadre = choisis.clone();
            let echelle = self.reglages.echelle;
            if let Some(c) = &mut self.capture {
                let graine = cadres::graine(c.edition.document());
                c.edition.encadrer(choisis.cadre(echelle, graine));
            }
        }
    }

    /// Les réglages de l'outil en main, sur leur panneau, en haut de la toile et en son milieu.
    /// Le thème y est toujours : leur place ne se vide ni ne bouge d'un outil à l'autre.
    fn reglages_sur_la_toile(&mut self, ctx: &egui::Context) {
        let Some(toile) = self.zone_toile else {
            return;
        };
        // Redécrits : un clic de cette passe a pu changer d'outil.
        let reglages = self.reglages_et_theme();
        let regles = if self.capture.is_some() && self.disposition.regles {
            EPAISSEUR_DES_REGLES
        } else {
            0.0
        };
        let bornes = egui::Rangef::new(toile.left() + regles, toile.right());
        let bornes = egui::Rangef::new(bornes.min + flottant::MARGE, bornes.max - flottant::MARGE);
        let haut = toile.top() + regles + HAUT_DES_REGLAGES;
        let place = chrome::place_des_reglages(ctx, &reglages, bornes, bornes.center(), haut);
        let cadre = place.cadre;
        let mut evenements = Vec::new();
        // Une zone flottante d'egui : rien de ce qu'on y fait n'atteint la toile dessous.
        egui::Area::new(Id::unique("reglages-sur-la-toile"))
            .order(egui::Order::Middle)
            .fixed_pos(cadre.min)
            .constrain(false)
            .show(ctx, |ui| {
                ui.set_min_size(cadre.size());
                ui.set_max_size(cadre.size());
                evenements = chrome::dessiner_les_reglages(ui, &reglages, &place, false);
            });
        self.appliquer(ctx, evenements);
    }

    /// L'ancrage et les dimensions sont gérés avec les autres panneaux.
    fn contenu_bibliotheque(&mut self, ui: &mut egui::Ui) {
        let ouverte = self
            .capture
            .as_ref()
            .and_then(Capture::visible)
            .map(Path::to_path_buf);
        match &mut self.tiroir {
            Ok(tiroir) => {
                tiroir.titre_de_la_fenetre(&self.titre);
                tiroir.montrer_l_ouverte(ouverte.as_deref());
                tiroir.afficher_en_tiroir(ui);
            }
            Err(e) => sans_bibliotheque(ui, &apparence::jetons(), e),
        };
    }

    /// Le tiroir des tampons, à droite sous les barres (issue #53) : ouvert tant que l'outil
    /// tampon est en main.
    /// Lit l'image d'origine de la capture, et ouvre le panneau du masquage assisté : il
    /// montrera ce que la lecture propose de masquer (issue #62). Rien n'est masqué ici.
    fn lancer_le_masquage(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.capture else {
            return;
        };
        let origine = c.edition.document().origine.clone();
        let image = c.ouvert.origine.image();
        // L'image chargée suit l'origine du document ; une image d'une autre taille donnerait
        // des zones à côté de leurs mots.
        if (image.largeur(), image.hauteur()) != (origine.largeur, origine.hauteur) {
            return;
        }
        let reveil = ctx.clone();
        let fenetre = self.fenetre;
        self.masquage = Some(Masquage::lancer(
            &origine,
            c.ouvert.origine.clone(),
            self.configuration.configuration().texte_reconnu.langue,
            self.reglages.motif,
            move || reveil.request_repaint_of(fenetre),
        ));
    }

    /// Le masquage assisté suit la capture : il part avec elle, ou quand une capture accolée
    /// en change l'image ; sa lecture rendue, il en tire ses propositions.
    fn suivre_le_masquage(&mut self) {
        let Some(m) = &mut self.masquage else {
            return;
        };
        match &self.capture {
            Some(c) if m.vaut_pour(&c.edition.document().origine) => {
                m.recevoir();
                m.accorder(
                    &c.edition.document().annotations,
                    c.edition.document().zone_gardee(),
                );
            }
            _ => self.masquage = None,
        }
    }

    /// Le panneau du masquage assisté, à droite, et ce qu'il demande.
    fn panneau_du_masquage(&mut self, ui: &mut egui::Ui) {
        let Some(m) = &mut self.masquage else {
            return;
        };
        let mut ouvert = true;
        let mut demande = None;
        egui::Panel::right("masquage-assiste")
            .default_size(masquage_assiste::LARGEUR)
            .size_range(masquage_assiste::LARGEUR..=2.0 * masquage_assiste::LARGEUR)
            .drag_to_open(false)
            .frame(Frame::new())
            .show_collapsible(ui, &mut ouvert, |ui| demande = m.afficher(ui));
        match demande {
            Some(masquage_assiste::Demande::Fermer) => self.masquage = None,
            Some(masquage_assiste::Demande::Masquer) => self.masquer_les_propositions(),
            None => {}
        }
    }

    /// Les réglages des masques que pose le masquage assisté : le style de l'outil masque — son
    /// grain —, quel que soit l'outil en main, puisque le panneau reste ouvert d'un outil à
    /// l'autre ; le motif, celui du panneau (ADR 0046, issue #62).
    fn reglages_du_masquage(&self, motif: Motif) -> Reglages {
        Reglages {
            motif,
            ..self.styles.reglages_de(Outil::Masque, &self.reglages)
        }
    }

    /// Pose un masque sur chaque zone cochée, d'un seul pas d'historique : elles quittent la
    /// liste, que le panneau ferme s'il n'y reste rien. Le bandeau dit combien, qu'Annuler
    /// les retire, et que la lecture ne voit pas tout.
    fn masquer_les_propositions(&mut self) {
        let Some(motif) = self.masquage.as_ref().map(Masquage::motif) else {
            return;
        };
        let reglages = self.reglages_du_masquage(motif);
        let (Some(c), Some(m)) = (&mut self.capture, &mut self.masquage) else {
            return;
        };
        let n = c.edition.masquer_les_zones(&m.zones_cochees(), &reglages);
        if n == 0 {
            return;
        }
        // Les zones masquées quittent la liste ; un Annuler les y ramènerait.
        m.accorder(
            &c.edition.document().annotations,
            c.edition.document().zone_gardee(),
        );
        if !m.reste_a_proposer() {
            self.masquage = None;
        }
        self.dire((tr().masquage_assiste.poses)(n));
    }

    fn tiroir_des_tampons(&mut self, ui: &mut egui::Ui) {
        let mut ouvert = self.outil == Outil::Tampon;
        let (detourage, capture) = (self.reglages.detourer, self.capture.is_some());
        let tiroir = &mut self.tampons;
        egui::Panel::right("tiroir-des-tampons")
            .default_size(tampons::LARGEUR_DU_TIROIR)
            .size_range(tampons::LARGEUR_DU_TIROIR..=2.0 * tampons::LARGEUR_DU_TIROIR)
            .drag_to_open(false)
            .frame(Frame::new())
            .show_collapsible(ui, &mut ouvert, |ui| {
                tiroir.afficher(ui, detourage, capture);
            });
    }

    /// Ce que le tiroir des tampons demande, la zone à détourer que la toile a tracée, et le
    /// dialogue du détourage.
    fn suivre_les_tampons(&mut self, ctx: &egui::Context) {
        self.tampons.recevoir_l_import(ctx);
        let tracee = self
            .capture
            .as_mut()
            .and_then(|c| c.edition.prendre_la_zone_a_detourer());
        if let Some(zone) = tracee {
            self.reglages.detourer = false;
            if !self.refuser_un_tampon()
                && let Some(c) = &self.capture
            {
                match tampons::morceau_a_detourer(&c.ouvert.origine, c.edition.document(), zone) {
                    Ok(morceau) => {
                        self.detourage = Some(tampons::Detourage::nouveau(morceau, zone));
                    }
                    Err(e) => self.signaler((tr().editeur.rendu_echoue)(&e.to_string())),
                }
            }
        }
        if let Some(dialogue) = &mut self.detourage
            && let Some(issue) = dialogue.afficher(ctx)
            && let Some(dialogue) = self.detourage.take()
            && let Issue::Ajouter(image) = issue
            // Le profil a pu changer dans les réglages, dialogue ouvert.
            && !self.refuser_un_tampon()
        {
            let (morceau, zone) = dialogue.morceau();
            if self.tampon_bloque(morceau, zone) {
                self.signaler(tr().partage.tampon_bloque);
            } else {
                self.tampons.ajouter_un_detourage(&image);
            }
        }
        for demande in self.tampons.demandes() {
            match demande {
                Demande::Choisir(dessin) => {
                    self.reglages.tampon = dessin;
                    self.reglages.detourer = false;
                }
                Demande::Detourer(oui) => {
                    self.reglages.detourer =
                        oui && self.capture.is_some() && !self.refuser_un_tampon();
                    if let Some(c) = &mut self.capture {
                        c.edition.abandonner_geste();
                    }
                }
                Demande::Message(message) => self.message = Some(message),
            }
        }
    }

    fn basculer_le_tiroir(&mut self, ctx: &egui::Context) {
        self.basculer_panneau(espaces::Volet::Bibliotheque, ctx);
    }

    /// Ce que le tiroir a demandé et dit à cette passe.
    fn suivre_le_tiroir(&mut self) {
        let Ok(tiroir) = &mut self.tiroir else {
            return;
        };
        let requetes = tiroir.requetes();
        if let Some(message) = tiroir.message() {
            self.message = Some(message);
        }
        self.repondre_au_tiroir(requetes);
    }

    fn repondre_au_tiroir(&mut self, requetes: Vec<Requete>) {
        for requete in requetes {
            match requete {
                Requete::Annoter(visible) => {
                    // Un clic sur la capture déjà ouverte ne la rouvre pas : il ne ferait
                    // que demander d'enregistrer, pour revenir au même endroit.
                    let deja = self.capture.as_ref().and_then(Capture::visible);
                    if deja != Some(visible.as_path()) {
                        // Par `ouvrir`, jamais `charger` : des annotations non enregistrées
                        // font d'abord poser la question.
                        self.ouvrir(Source::Fichier(visible));
                    }
                }
                Requete::Fenetre => self.bibliotheque_demandee = true,
            }
        }
    }

    /// L'état, en bas de la toile : à gauche, la capture ouverte et ce qui attend d'être
    /// enregistré ; à droite, les bascules de la toile et son échelle.
    fn etat(&mut self, ui: &mut egui::Ui) {
        let Some(c) = &self.capture else {
            return;
        };
        let rangee = ui.max_rect();
        let rangee = Rect::from_min_max(
            rangee.min + Vec2::new(20.0, 0.0),
            rangee.max - Vec2::new(8.0, 0.0),
        );
        // Ce que le menu du pourcentage demande à la vue.
        let mut demandee = None;
        // La droite d'abord : le nom prend ce qui reste, et ne passe jamais dessous.
        let a_droite = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::right_to_left(Align::Center));
        let droite = ui.scope_builder(a_droite, |ui| {
            ui.spacing_mut().item_spacing.x = flottant::ECART;
            let contexte = ui.ctx().clone();
            let commande = |touche| {
                contexte.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche))
            };
            let signe = |signe| commande_et_signe(&contexte, signe);
            // L'échelle, et d'un clic son menu : ajuster, 100 %, les paliers (issue #56).
            if let Some((_, s)) = c.cadre {
                let e = &tr().editeur;
                let echelle = (s * contexte.pixels_per_point() * 100.0).round();
                let aide = format!(
                    "{}\n{}",
                    e.taille_d_affichage,
                    (e.aide_du_zoom)(&contexte.format_modifiers(Modifiers::COMMAND))
                );
                let pourcentage = flottant::bouton_texte(ui, &(tr().commun.pourcent)(echelle))
                    .on_hover_text(aide);
                egui::Popup::menu(&pourcentage).show(|ui| {
                    let choix = [
                        (e.ajuster.to_owned(), None, Commande::Ajuster),
                        ((tr().commun.pourcent)(100.0), None, Commande::CentPourCent),
                        (e.zoom_avant.to_owned(), Some(signe("=")), Commande::Plus),
                        (e.zoom_arriere.to_owned(), Some(signe("-")), Commande::Moins),
                    ];
                    for (n, (texte, raccourci, voulue)) in choix.into_iter().enumerate() {
                        if n == 2 {
                            ui.separator();
                        }
                        let touche = raccourci.as_deref();
                        let ligne =
                            composants::ligne_de_menu(ui, None, false, true, &texte, touche);
                        if ligne.clicked() {
                            demandee = Some(voulue);
                            ui.close();
                        }
                    }
                });
            }
            // La mise en page de la toile (issues #47, #49) : de droite à gauche, l'aimant,
            // la grille et son pas, les règles.
            let mep = &tr().mise_en_page;
            let d = &mut self.disposition;
            if flottant::bascule(ui, Icone::Aimant, mep.aimant, None, d.aimant).clicked() {
                d.aimant = !d.aimant;
            }
            if d.grille {
                let mut pas = d.pas;
                let suffixe = format!(" {}", mep.pas);
                ui.add(
                    egui::DragValue::new(&mut pas)
                        .range(2..=1000)
                        .speed(0.2)
                        .suffix(suffixe),
                )
                .on_hover_text(mep.aide_du_pas);
                d.pas = pas;
            }
            let touche = commande(Key::G);
            if flottant::bascule(ui, Icone::Grille, mep.grille, Some(&touche), d.grille).clicked() {
                d.grille = !d.grille;
            }
            let touche = commande(Key::R);
            if flottant::bascule(ui, Icone::Regles, mep.regles, Some(&touche), d.regles).clicked() {
                d.regles = !d.regles;
            }
        });
        let fin = droite.response.rect.left() - flottant::MARGE;
        self.etat_de_la_capture(ui, rangee.with_max_x(fin));
        if let Some(commande) = demandee
            && let Some(c) = &mut self.capture
        {
            c.commandes.push(commande);
        }
    }

    /// Ce que l'état dit de la capture, à gauche de `rangee`. Les tailles, le nombre
    /// d'annotations et ce qui attend d'être enregistré gardent leur largeur ; le nom se tronque.
    /// La taille encadrée ne s'écrit que si elle tient, et reste au survol.
    fn etat_de_la_capture(&self, ui: &mut egui::Ui, rangee: Rect) {
        let Some(c) = &self.capture else {
            return;
        };
        const NOM_MIN: f32 = 72.0;
        const POINT: f32 = 14.0;
        const APRES_LE_NOM: f32 = 10.0;
        let j = apparence::jetons();
        let taille = apparence::mesures().etat;
        let ecrire = |texte: String, couleur| {
            let police = egui::FontId::proportional(taille);
            ui.painter().layout_no_wrap(texte, police, couleur)
        };
        let place = (rangee.width() - APRES_LE_NOM).max(0.0);
        // Ce qu'on garde de l'image : sa taille suit la poignée qu'on tire.
        let o = c.edition.rognage_affiche();
        let encadree = c.edition.cadre().and_then(|cadre| {
            let e = cadre.emprise(o.largeur, o.hauteur);
            ((e.largeur, e.hauteur) != (o.largeur, o.hauteur))
                .then(|| (tr().editeur.encadree)(e.largeur, e.hauteur))
        });
        let suite = |encadree: Option<&str>| {
            let mut texte = format!("{} × {} px", o.largeur, o.hauteur);
            for morceau in encadree
                .into_iter()
                .map(str::to_owned)
                .chain([nombre_d_annotations(c.edition.document().annotations.len())])
            {
                texte.push_str(" · ");
                texte.push_str(&morceau);
            }
            ecrire(texte, j.texte_second)
        };
        // Faite pour le presse-papiers (issue #73) : rien n'est enregistré, et c'est voulu —
        // pas le point de ce qui attend de l'être.
        let (attend, mot) = if c.volante.is_some() {
            (false, Some(tr().selection.presse_papiers_seulement))
        } else if c.edition.est_modifie() {
            (true, Some(tr().editeur.non_enregistre))
        } else {
            (false, None)
        };
        let mot = mot.map(|m| {
            (
                ecrire(" · ".to_owned(), j.texte_second),
                ecrire(m.to_owned(), j.texte),
            )
        });
        let pour_le_mot = mot.as_ref().map_or(0.0, |(avant, m)| {
            avant.size().x + m.size().x + if attend { POINT } else { 0.0 }
        });
        let mut details = suite(encadree.as_deref());
        let mut tue = None;
        if NOM_MIN + details.size().x + pour_le_mot > place && encadree.is_some() {
            details = suite(None);
            tue = encadree;
        }
        let pour_le_nom = (place - details.size().x - pour_le_mot).max(0.0);
        // L'application dit ce qu'on regarde mieux que le nom du fichier, qui passe en bulle.
        let fichier = c.ouvert.nom();
        let sans_extension = fichier.rsplit_once('.').map_or(fichier, |(nom, _)| nom);
        let application = crate::bibliotheque::application_du_nom(sans_extension);
        let nom = composants::ligne_coupee(
            ui.ctx(),
            application.as_deref().unwrap_or(fichier),
            apparence::gras(taille),
            j.texte,
            pour_le_nom,
        );
        let largeur = nom.size().x + APRES_LE_NOM + details.size().x + pour_le_mot;
        let cadre = Rect::from_min_size(
            Pos2::new(
                rangee.left(),
                rangee.center().y - flottant::HAUTEUR_PASTILLE / 2.0,
            ),
            Vec2::new(largeur, flottant::HAUTEUR_PASTILLE),
        );
        let reponse = ui.interact(
            cadre,
            ui.scope_id().with("etat-de-la-capture"),
            Sense::hover(),
        );
        let bulle = application.map(|_| fichier.to_owned());
        let bulle: Vec<String> = bulle.into_iter().chain(tue).collect();
        if !bulle.is_empty() {
            reponse.on_hover_text(bulle.join("\n"));
        }
        let peintre = ui.painter();
        let mut x = cadre.left();
        let mut poser = |galee: Arc<egui::Galley>, apres: f32| {
            let y = cadre.center().y - galee.size().y / 2.0;
            let suivant = x + galee.size().x + apres;
            peintre.galley(Pos2::new(x, y), galee, j.texte);
            x = suivant;
            suivant
        };
        poser(nom, APRES_LE_NOM);
        poser(details, 0.0);
        if let Some((avant, mot)) = mot {
            let x = poser(avant, 0.0);
            if attend {
                let centre = Pos2::new(x + 5.5, cadre.center().y);
                peintre.circle_filled(centre, 3.5, j.bord_du_choisi);
                let y = cadre.center().y - mot.size().y / 2.0;
                peintre.galley(Pos2::new(x + POINT, y), mot, j.texte);
            } else {
                poser(mot, 0.0);
            }
        }
    }

    /// L'écran d'accueil : une zone où déposer, ou de quoi ouvrir et coller.
    fn accueil(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        let ouvrir = ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::O));
        let coller = ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::V));
        let survol = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let t = ctx.animate_bool_with_time_and_easing(
            composants::id_d_animation("depot"),
            survol,
            apparence::duree(0.18),
            emath::easing::cubic_out,
        );
        composants::relancer(&ctx, survol, t);
        let zone = ui.max_rect();
        let taille = Vec2::new(
            440.0_f32.min(zone.width() - 48.0),
            270.0_f32.min(zone.height() - 48.0),
        );
        let cadre = Rect::from_center_size(zone.center(), taille);
        let peintre = ui.painter();
        peintre.rect_filled(
            cadre,
            CornerRadius::same(14),
            j.chrome.gamma_multiply(lerp(0.55, 1.0, t)),
        );
        pointille_arrondi(
            peintre,
            cadre,
            14.0,
            Stroke::new(1.5, j.filet.lerp_to_gamma(j.accent, t)),
        );
        let interieur = UiBuilder::new()
            .max_rect(cadre.shrink(24.0))
            .layout(Layout::top_down(Align::Center));
        ui.scope_builder(interieur, |ui| {
            ui.add_space((cadre.height() - 48.0 - 142.0).max(0.0) / 2.0);
            let (carre, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
            icones::dessiner(
                ui.painter(),
                carre,
                Icone::Image,
                j.texte_second.lerp_to_gamma(j.accent, t),
                j.chrome,
            );
            ui.add_space(10.0);
            let titre = if survol {
                tr().editeur.depose_ta_capture
            } else {
                tr().editeur.ouvre_une_capture
            };
            ui.label(
                RichText::new(titre)
                    .font(apparence::gras(apparence::mesures().grand_titre))
                    .color(j.texte),
            );
            ui.add_space(2.0);
            ui.label(RichText::new(tr().editeur.glisse_un_fichier).color(j.texte_second));
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                // Centrés : le groupe a la largeur de ses deux contrôles.
                let largeur = 150.0 + 10.0 + 120.0;
                ui.add_space(((ui.available_width() - largeur) / 2.0).max(0.0));
                if composants::bouton_principal(
                    ui,
                    Some(Icone::Ouvrir),
                    tr().editeur.ouvrir_une_image,
                    true,
                    Some(&ouvrir),
                    None,
                )
                .clicked()
                {
                    self.dialogue_ouvrir();
                }
                ui.label(RichText::new(tr().editeur.ou_coller).color(j.texte_second));
                composants::touche(ui, &coller);
            });
        });
    }

    /// L'image, et ce que la souris y fait.
    fn toile(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        // Ce qui cerne la zone et l'annotation choisie est de l'accent du système (ADR 0065).
        let accent = apparence::accent();
        self.zone_toile = Some(ui.max_rect());
        let Some(capture) = &mut self.capture else {
            self.accueil(ui);
            return;
        };
        let sur_l_ecran = self.session.is_some();
        // L'écran figé, lui, se montre sans attendre le premier rendu.
        if capture.texture.is_none() && !sur_l_ecran {
            ui.centered_and_justified(|ui| ui.spinner());
            return;
        }
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        // L'image affichée : ce qu'on garde de l'origine annotée, et son cadre s'il en a un.
        // Pour recadrer, l'origine entière et les poignées de ce qu'on garde (ADR 0059).
        let recadre = self.outil == Outil::Rogner;
        let gardee = capture.gardee;
        let emprise = capture.emprise;
        let (largeur, hauteur) = (emprise.largeur as f32, emprise.hauteur as f32);
        let toute = ui.available_rect_before_wrap();
        // Les règles, en haut et à gauche, prennent leur bande à la toile (issue #47).
        let regles = self.disposition.regles;
        let utile = if regles {
            Rect::from_min_max(toute.min + Vec2::splat(EPAISSEUR_DES_REGLES), toute.max)
        } else {
            toute
        };
        // Une marge autour de la capture, pour qu'elle se détache de la toile — moindre
        // dans une petite fenêtre.
        let marge = (utile.width().min(utile.height()) * 0.04).clamp(8.0, 28.0);
        // Les poignées d'une image entière tiennent dans la marge.
        let marge = if recadre {
            marge.max(flottant::RETRAIT_DE_LA_POIGNEE + flottant::POIGNEE)
        } else {
            marge
        };
        // Ajustée, l'image laisse leur place aux réglages, au-dessus d'elle. La même marge en bas
        // la garderait au milieu, mais la rapetisserait pour rien.
        let mut place = utile.shrink(marge);
        place.min.y = utile.top() + HAUT_DES_REGLAGES + flottant::HAUTEUR_DU_PANNEAU + marge;
        let geometrie = Geometrie {
            zone: if sur_l_ecran { toute } else { place },
            taille: Vec2::new(largeur, hauteur),
            origine: Vec2::new(
                emprise.x as f32 - gardee.x as f32,
                emprise.y as f32 - gardee.y as f32,
            ),
            ppp,
        };
        // Le zoom et le défilement (issue #56) : ce que le clavier et la barre d'état ont
        // demandé ; puis, le pointeur sur la toile, ⌘ ou Ctrl et la molette, ou le pincement,
        // autour de lui, et la molette seule pour défiler.
        // Sur l'écran figé, rien de tout cela : l'image est l'écran, à sa place.
        for commande in std::mem::take(&mut capture.commandes) {
            capture.vue.commander(commande, &geometrie);
        }
        let survolee = !sur_l_ecran && ui.rect_contains_pointer(utile);
        if survolee && let Some(pointeur) = ctx.pointer_hover_pos() {
            let (zoom, defilement) =
                ctx.input_mut(|i| (i.zoom_delta(), std::mem::take(&mut i.smooth_scroll_delta)));
            if zoom != 1.0 {
                capture.vue.zoomer(zoom, pointeur, &geometrie);
            }
            capture.vue.defiler(defilement, &geometrie);
        }
        // Espace tenu, la toile se prend à la main : un glisser déplace l'image, et ne trace
        // rien. Il dure jusqu'au bouton relâché, Espace lâché ou non ; Espace pressé pendant
        // un tracé ne l'interrompt pas. Un champ qui a le clavier garde Espace pour lui.
        let espace = !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_down(Key::Space));
        let (appui, tenu, deplacement) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.delta(),
            )
        });
        if espace && survolee && appui {
            capture.main = true;
        }
        // Le geste de cette passe est à la main jusqu'au relâchement compris : le clic ou la
        // fin de glisser qu'egui y voit ne vont pas à l'outil.
        let a_la_main = capture.main;
        if a_la_main {
            capture.vue.defiler(deplacement, &geometrie);
            capture.main = tenu;
        }
        let main_tenue = capture.main;
        // Des points d'écran par pixel de l'image, et où la poser. Ajustée, l'image est
        // entière, et jamais plus grande qu'un pixel de l'écran par pixel — elle resterait
        // nette, mais serait plus grande que ce qu'elle montre.
        let placement = if sur_l_ecran {
            let s = toute.width() / capture.origine_affichee.0.max(1) as f32;
            let coin = toute.min - geometrie.origine * s;
            Placement { coin, s }
        } else {
            capture.vue.placer(&geometrie)
        };
        let s = placement.s;
        let affichee = Rect::from_min_size(placement.coin, Vec2::new(largeur * s, hauteur * s));
        // L'origine : c'est d'elle que parlent les annotations, et le pointeur s'y rapporte.
        // Recadrée, elle déborde de l'image affichée, qui n'en montre que `vue`.
        let cadre = Rect::from_min_size(
            placement.origine(&geometrie),
            Vec2::new(
                capture.origine_affichee.0 as f32 * s,
                capture.origine_affichee.1 as f32 * s,
            ),
        );
        capture.cadre = Some((cadre, s));
        let vue = sur_l_origine(cadre, s, gardee);
        // Zoomée, l'image déborde de la toile : on s'accole aux bords de ce qu'on en voit.
        let visible = affichee.intersect(toute);
        capture.image_a_l_ecran = Some(visible);
        // Sans prendre de place : zoomée, l'image est plus grande que la toile.
        // Les poignées sont hors de l'image, et une zone se trace aussi depuis le dehors.
        let sensible = if recadre || sur_l_ecran { utile } else { vue };
        let reponse = ui.interact(
            sensible,
            ui.scope_id().with("image"),
            Sense::click_and_drag(),
        );
        let peintre = ui.painter_at(toute);
        if sur_l_ecran {
            // Peint plus bas, après le geste de cette passe.
        } else if capture.encadree {
            // Le cadre est sa propre mise en valeur : une ombre de l'éditeur sous un bord
            // déchiré ou une marge transparente le contredirait. Un damier dit où l'image
            // sera transparente — sans lui, l'ombre d'un cadre se perdrait sur une toile
            // sombre, et on la croirait absente.
            let damier = self
                .damier
                .get_or_insert_with(|| {
                    let (clair, gris) = (Color32::from_gray(255), Color32::from_gray(232));
                    ctx.load_texture(
                        "damier",
                        egui::ColorImage::new([2, 2], vec![clair, gris, gris, clair]),
                        TextureOptions {
                            magnification: TextureFilter::Nearest,
                            minification: TextureFilter::Nearest,
                            wrap_mode: TextureWrapMode::Repeat,
                            mipmap_mode: None,
                        },
                    )
                })
                .id();
            // Des cases de 8 points, quelle que soit la taille de l'image.
            let cases = affichee.size() / 16.0;
            peintre.image(
                damier,
                affichee,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(cases.x, cases.y)),
                Color32::WHITE,
            );
        } else {
            peintre.add(
                Shadow {
                    offset: [0, 18],
                    blur: 48,
                    spread: 0,
                    color: j.ombre_capture,
                }
                .as_shape(affichee, CornerRadius::ZERO),
            );
        }
        if let Some(texture) = capture.texture.as_ref().filter(|_| !sur_l_ecran) {
            texture.peindre(&peintre, affichee);
        }
        // Un filet borde l'image : sombre, elle se perdrait dans la toile. Pour recadrer, plus bas.
        if !recadre && !sur_l_ecran {
            let filet = Stroke::new(1.0, Color32::from_white_alpha(20));
            peintre.rect_stroke(affichee, 0.0, filet, StrokeKind::Outside);
        }

        let vers_image = |pos: Pos2| {
            let p = placement.vers_image(&geometrie, pos);
            Point::new(p.x, p.y)
        };
        let tolerance = 6.0 / s;
        let edition = &mut capture.edition;
        // L'aimant (issue #49) : ⌘ ou Ctrl tenu le suspend, le temps d'un geste précis.
        let (maj, suspendu) = ctx.input(|i| (i.modifiers.shift, i.modifiers.command));
        let d = self.disposition;
        edition.regler_l_aimant((d.aimant && !suspendu).then(|| Aimant {
            grille: d.grille.then_some(d.pas.max(1) as f32),
            reperes: true,
            image: true,
            objets: true,
            seuil: 6.0 / s,
        }));

        // Un clic ailleurs valide le texte en saisie, et ne fait rien d'autre. Le geste de la
        // main ne fait rien du tout.
        let mut clic_consomme = a_la_main;
        // Sur l'écran figé, les poignées de la zone se tirent avec tous les outils, et rien ne
        // se trace en commençant hors d'elle : ce serait perdu. Ce qu'on a choisi s'attrape
        // encore par ce qui en dépasse.
        let depart = ctx.input(|i| i.pointer.press_origin().or(i.pointer.latest_pos()));
        let prise_de_la_zone = |edition: &Edition, p: Pos2| {
            let zone = sur_l_origine(cadre, s, edition.rognage_affiche());
            flottant::prise_sous(p, &flottant::poignees_dans(zone, toute))
        };
        let hors_de_la_zone = |edition: &Edition, p: Pos2| {
            !sur_l_origine(cadre, s, edition.rognage_affiche()).contains(p)
                && !edition.lasso_en_cours()
                && edition.poignee_sous(vers_image(p), tolerance).is_none()
        };
        let sur_une_poignee = depart
            .filter(|_| sur_l_ecran)
            .and_then(|p| prise_de_la_zone(edition, p));
        if !a_la_main
            && (reponse.drag_started() || reponse.clicked())
            && edition.texte_en_cours().is_some()
        {
            clic_consomme = true;
            if let Err(raison) = edition.valider_texte() {
                self.message = Some(Message {
                    texte: (tr().editeur.ce_texte_ne_s_ecrit_pas)(&raison),
                    erreur: true,
                    depuis: Instant::now(),
                });
                self.donner_le_focus_au_texte = true;
            }
        }
        // Un clic sur une zone que propose le masquage assisté la coche, ou la décoche.
        if !clic_consomme
            && reponse.clicked()
            && !edition.lasso_en_cours()
            && let Some(m) = &mut self.masquage
            && let Some(pos) = reponse.interact_pointer_pos()
            && let Some(i) = m.sous(vers_image(pos))
        {
            m.basculer(i);
            clic_consomme = true;
        }
        // Espace tenu, la zone se déplace, d'où que parte le geste et quel que soit l'outil
        // (issue #87). Un écran gardé entier n'a nulle part où aller : on y annote ce que
        // couvraient les contrôles.
        let zone_a_la_main = self.session.as_ref().is_some_and(|s| s.dessous())
            && edition.document().rognage.is_some()
            && !edition.lasso_en_cours();
        if sur_l_ecran
            && !clic_consomme
            && let Some(p) = depart
        {
            if zone_a_la_main && (reponse.drag_started() || reponse.clicked()) {
                clic_consomme = true;
                if reponse.drag_started() {
                    edition.abandonner_geste();
                    edition.saisir_la_zone(vers_image(p));
                }
            } else if reponse.drag_started() && sur_une_poignee.is_some() {
                edition.abandonner_geste();
                edition.saisir_le_rognage(sur_une_poignee, vers_image(p));
                clic_consomme = true;
            } else if reponse.clicked() && sur_une_poignee.is_some() {
                clic_consomme = true;
            } else if (reponse.drag_started() || reponse.clicked()) && hors_de_la_zone(edition, p) {
                clic_consomme = true;
                if self.outil == Outil::Selection {
                    edition.selectionner(None);
                }
            }
        }
        if !clic_consomme {
            let sans_tampon = self.outil == Outil::Tampon
                && !self.reglages.detourer
                && self.reglages.tampon.is_none();
            if sans_tampon && (reponse.drag_started() || reponse.clicked()) {
                self.message = Some(Message::info(tr().tampons.choisir_un_tampon));
            }
            if reponse.drag_started()
                && let Some(depart) = ctx.input(|i| i.pointer.press_origin())
            {
                if recadre {
                    let prise = prise_du_rognage(edition, cadre, s, depart);
                    edition.saisir_le_rognage(prise, vers_image(depart));
                } else {
                    edition.appuyer_avec(
                        self.outil,
                        vers_image(depart),
                        tolerance,
                        &self.reglages,
                        maj,
                    );
                }
            }
            if reponse.dragged()
                && let Some(pos) = reponse.interact_pointer_pos()
            {
                edition.glisser(vers_image(pos));
            }
            if reponse.drag_stopped() {
                edition.relacher(&self.reglages);
                // Une bulle glissée de sa cible à sa place s'écrit aussitôt.
                if self.outil == Outil::Bulle && edition.texte_en_cours().is_some() {
                    self.donner_le_focus_au_texte = true;
                }
            }
            if reponse.clicked()
                && let Some(pos) = reponse.interact_pointer_pos()
            {
                let point = vers_image(pos);
                // Le lasso prend les clics : un sommet chacun. Avec l'outil masque, le premier
                // clic le commence ; avec la sélection, un glissé hors des annotations.
                let lasso_du_masque = self.outil == Outil::Masque
                    && self.reglages.zone_du_masque == FormeDeZone::Lasso;
                match self.outil {
                    _ if edition.lasso_en_cours() || lasso_du_masque => {
                        edition.poser_sommet(self.outil, point, tolerance, &self.reglages);
                    }
                    Outil::Selection => match edition.toucher(point, tolerance) {
                        Some(i) if maj => edition.basculer_dans_la_selection(i),
                        _ if maj => {}
                        touchee => edition.selectionner(touchee),
                    },
                    Outil::Texte => {
                        edition.commencer_texte(point, &self.reglages, tolerance);
                        self.donner_le_focus_au_texte = true;
                    }
                    Outil::Bulle => {
                        edition.commencer_bulle(point, None, &self.reglages);
                        self.donner_le_focus_au_texte = true;
                    }
                    Outil::Numero => edition.poser_etape(point, &self.reglages),
                    Outil::Tampon if !self.reglages.detourer => {
                        edition.apposer(point, &self.reglages);
                    }
                    _ => {}
                }
            }
            if reponse.double_clicked() && edition.lasso_en_cours() {
                edition.fermer_lasso(&self.reglages);
            } else if reponse.double_clicked()
                && self.outil == Outil::Selection
                && let Some(pos) = reponse.interact_pointer_pos()
                && let Some(i) = edition.toucher(vers_image(pos), tolerance)
                && matches!(edition.document().annotations[i], Annotation::Texte { .. })
            {
                edition.modifier_texte(i);
                self.donner_le_focus_au_texte = true;
            }
        }

        if reponse.hovered() {
            if let Some(pos) = reponse.hover_pos() {
                edition.survoler(vers_image(pos));
            }
            let survolee = reponse
                .hover_pos()
                .and_then(|pos| edition.toucher(vers_image(pos), tolerance));
            let sous_le_pointeur = reponse.hover_pos().map(vers_image);
            let poignee_survolee = sous_le_pointeur
                .filter(|_| self.outil == Outil::Selection)
                .and_then(|p| edition.poignee_sous(p, tolerance));
            let repere_survole = sous_le_pointeur
                .filter(|_| self.outil == Outil::Selection && survolee.is_none())
                .and_then(|p| edition.repere_sous(p, tolerance));
            let angle = edition.gabarit_choisi().map_or(0.0, |g| g.angle);
            let tenue = edition.rognage_saisi().and_then(|saisie| match saisie {
                SaisieDuRognage::Poignee(prise) => Some(prise),
                _ => None,
            });
            let sous = reponse.hover_pos().filter(|_| sur_l_ecran);
            let prise = tenue.or(sous.and_then(|p| prise_de_la_zone(edition, p)));
            let dehors = sous.is_some_and(|p| hors_de_la_zone(edition, p));
            ctx.set_cursor_icon(match self.outil {
                _ if sur_l_ecran && prise.is_some() && !edition.lasso_en_cours() => {
                    prise.map_or(CursorIcon::Default, flottant::curseur_de_la_prise)
                }
                _ if dehors && !edition.geste_en_cours() => CursorIcon::Default,
                _ if edition.lasso_en_cours() => CursorIcon::Crosshair,
                Outil::Selection if poignee_survolee.is_some() => {
                    curseur_de_poignee(poignee_survolee.map(|p| p.prise), angle)
                }
                Outil::Selection if repere_survole.is_some() => match repere_survole {
                    Some((true, _)) => CursorIcon::ResizeRow,
                    _ => CursorIcon::ResizeColumn,
                },
                Outil::Selection if edition.geste_en_cours() => CursorIcon::Grabbing,
                Outil::Selection if survolee.is_some() => CursorIcon::Grab,
                Outil::Selection => CursorIcon::Default,
                Outil::Texte | Outil::Bulle => CursorIcon::Text,
                // Le cadre ne dessine rien sur l'image : sa barre le règle.
                Outil::Cadre => CursorIcon::Default,
                Outil::Rogner => {
                    let saisi = edition.rognage_saisi();
                    let sous = reponse.hover_pos().map(|pos| {
                        let prise = prise_du_rognage(edition, cadre, s, pos);
                        edition.saisie_du_rognage(prise, vers_image(pos))
                    });
                    match saisi.or(sous) {
                        Some(SaisieDuRognage::Poignee(prise)) => {
                            flottant::curseur_de_la_prise(prise)
                        }
                        Some(SaisieDuRognage::Dedans) if saisi.is_some() => CursorIcon::Grabbing,
                        Some(SaisieDuRognage::Dedans) => CursorIcon::Grab,
                        _ => CursorIcon::Crosshair,
                    }
                }
                _ => CursorIcon::Crosshair,
            });
            if let Some(m) = &mut self.masquage
                && let Some(i) = sous_le_pointeur.and_then(|p| m.sous(p))
                && !edition.geste_en_cours()
                && !edition.lasso_en_cours()
            {
                m.survoler(Some(i));
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
        }
        if main_tenue || (sur_l_ecran && edition.rognage_saisi() == Some(SaisieDuRognage::Dedans)) {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        } else if zone_a_la_main && !edition.geste_en_cours() {
            ctx.set_cursor_icon(CursorIcon::Grab);
        } else if espace && survolee {
            ctx.set_cursor_icon(CursorIcon::Grab);
        }

        // Ce qu'on ôte, voilé, et ce qu'on garde, cerné, ses poignées autour : après le geste
        // de cette passe, pour qu'elles ne traînent pas derrière le pointeur.
        if sur_l_ecran {
            let gardee = edition.rognage_affiche();
            if let Some(session) = &mut self.session {
                let montree = sur_l_ecran::Montree {
                    texture: capture.texture.as_ref(),
                    encadree: capture.encadree,
                    emprise: capture.emprise,
                    gardee: capture.gardee,
                };
                session.peindre(&peintre, (cadre, s), gardee, &montree);
            }
            let zone = sur_l_origine(cadre, s, gardee);
            flottant::cerner(&peintre, zone, accent, true);
            for (centre, _) in flottant::poignees_dans(zone, toute) {
                flottant::poignee(&peintre, centre, flottant::POIGNEE, accent);
            }
        } else if recadre {
            let zone = sur_l_origine(cadre, s, edition.rognage_affiche());
            for bande in autour_de(affichee, zone) {
                peintre.rect_filled(bande, 0.0, VOILE_DU_ROGNAGE);
            }
            flottant::cerner(&peintre, zone, accent, true);
            for (centre, _) in flottant::poignees(zone, false) {
                flottant::poignee(&peintre, centre, flottant::POIGNEE, accent);
            }
        }

        let vers_ecran = |p: Point| placement.vers_ecran(&geometrie, Pos2::new(p.x, p.y));
        // La grille et les repères, sous la sélection : ils servent à la poser.
        if self.disposition.grille {
            grille(&peintre, vue, s, self.disposition.pas, ppp);
        }
        if let Some(r) = edition.reperes_affiches() {
            let trait_ = Stroke::new(1.0, COULEUR_DES_REPERES);
            for &x in &r.verticaux {
                let x = (cadre.min.x + x * s).round() + 0.5 / ppp;
                peintre.line_segment(
                    [Pos2::new(x, toute.min.y), Pos2::new(x, toute.max.y)],
                    trait_,
                );
            }
            for &y in &r.horizontaux {
                let y = (cadre.min.y + y * s).round() + 0.5 / ppp;
                peintre.line_segment(
                    [Pos2::new(toute.min.x, y), Pos2::new(toute.max.x, y)],
                    trait_,
                );
            }
        }
        // Les lignes de rappel : là où le geste en cours vient de s'aimanter.
        for rappel in edition.rappels() {
            let trait_ = Stroke::new(1.0, COULEUR_DES_RAPPELS);
            let v = rappel.position * s;
            let segment = if rappel.verticale {
                [
                    Pos2::new(cadre.min.x + v, toute.min.y),
                    Pos2::new(cadre.min.x + v, toute.max.y),
                ]
            } else {
                [
                    Pos2::new(toute.min.x, cadre.min.y + v),
                    Pos2::new(toute.max.x, cadre.min.y + v),
                ]
            };
            peintre.line_segment(segment, trait_);
        }

        // Les zones que propose le masquage assisté, au-dessus de l'image et sous la sélection.
        if let Some(m) = &self.masquage {
            m.peindre(
                &peintre.with_clip_rect(vue.intersect(toute)),
                cadre,
                s,
                accent,
            );
        }
        // Le cadre de chaque annotation choisie, d'après le dernier aperçu : il suit un
        // déplacement. Une annotation tournée, choisie seule, montre son corps tourné.
        if self.poste.reperer && !sur_l_ecran && !self.poste.concentration {
            for a in edition
                .document()
                .annotations
                .iter()
                .filter(|a| a.est_un_masque())
            {
                if let Some(b) = a.boite() {
                    let r = Rect::from_min_size(
                        cadre.min + Vec2::new(b.x, b.y) * s,
                        Vec2::new(b.largeur, b.hauteur) * s,
                    )
                    .expand(3.);
                    peintre.rect_stroke(r, 3., Stroke::new(4., Color32::BLACK), StrokeKind::Middle);
                    peintre.rect_stroke(r, 3., Stroke::new(2., j.reussite), StrokeKind::Middle);
                }
            }
        }
        let gabarit_seul = match (edition.selection(), capture.demande.as_ref()) {
            ([i], Some(d)) => gabarit_de(d, &[*i]).filter(|g| g.angle != 0.0),
            _ => None,
        };
        if let Some(g) = gabarit_seul {
            let coins: Vec<Pos2> = g.coins().iter().map(|&p| vers_ecran(p)).collect();
            peintre.add(egui::Shape::closed_line(
                coins.clone(),
                Stroke::new(3.5, Color32::WHITE),
            ));
            peintre.add(egui::Shape::closed_line(coins, Stroke::new(1.5, accent)));
        }
        for &i in edition.selection() {
            if gabarit_seul.is_some() {
                break;
            }
            let Some(boite) = capture
                .demande
                .as_ref()
                .and_then(|d| d.annotations.get(i))
                .and_then(Annotation::boite)
            else {
                continue;
            };
            let r = Rect::from_min_size(
                cadre.min + Vec2::new(boite.x * s, boite.y * s),
                Vec2::new(boite.largeur * s, boite.hauteur * s),
            )
            .expand(3.0);
            peintre.rect_stroke(r, 3.0, Stroke::new(3.5, Color32::WHITE), StrokeKind::Middle);
            peintre.rect_stroke(r, 3.0, Stroke::new(1.5, accent), StrokeKind::Middle);
            // Ce qu'agrandit une loupe : sa lentille, tirée loin de son détail, laisserait
            // croire qu'elle agrandit ce qu'elle couvre.
            if let Some(Annotation::Loupe { zone, .. }) =
                capture.demande.as_ref().and_then(|d| d.annotations.get(i))
            {
                let z = Rect::from_min_size(
                    cadre.min + Vec2::new(zone.x as f32 * s, zone.y as f32 * s),
                    Vec2::new(zone.largeur as f32 * s, zone.hauteur as f32 * s),
                )
                .expand(1.0);
                let tour = [
                    z.left_top(),
                    z.right_top(),
                    z.right_bottom(),
                    z.left_bottom(),
                    z.left_top(),
                ];
                peintre.add(egui::Shape::line(tour.to_vec(), Stroke::new(1.5, accent)));
                peintre.extend(egui::Shape::dashed_line(
                    &tour,
                    Stroke::new(1.5, Color32::WHITE),
                    4.0,
                    4.0,
                ));
            }
        }
        // La poignée d'une flèche courbe choisie seule, d'après le dernier aperçu : elle
        // suit le geste qui la tire.
        if let [i] = edition.selection()
            && let Some(milieu) = capture
                .demande
                .as_ref()
                .and_then(|d| d.annotations.get(*i))
                .and_then(poignee)
        {
            let centre = cadre.min + Vec2::new(milieu.x * s, milieu.y * s);
            peintre.circle(centre, 5.5, Color32::WHITE, Stroke::new(1.5, accent));
        }
        // Les poignées d'étirement et de rotation (issue #48), d'après le dernier aperçu.
        if self.outil == Outil::Selection
            && let Some(d) = capture.demande.as_ref()
        {
            let selection = edition.selection();
            let poignees = poignees_de(d, selection, tolerance * ECART_DE_LA_ROTATION);
            // Sur un petit gabarit, les poignées des côtés gêneraient celles des coins.
            let petit = gabarit_de(d, selection)
                .is_some_and(|g| g.rect.largeur.min(g.rect.hauteur) * s < 34.0);
            let rotation = poignees.iter().find(|p| p.prise == Prise::Tourner);
            if let (Some(r), Some(g)) = (rotation, gabarit_de(d, selection)) {
                let haut = vers_ecran(g.point(0.0, -1.0));
                peintre.line_segment([haut, vers_ecran(r.point)], Stroke::new(1.5, accent));
            }
            for p in &poignees {
                let centre = vers_ecran(p.point);
                match p.prise {
                    Prise::Etirer(hx, hy) if petit && (hx == 0 || hy == 0) => {}
                    Prise::Etirer(..) => {
                        flottant::poignee(&peintre, centre, 10.0, accent);
                    }
                    Prise::Tourner | Prise::Bout(_) => {
                        peintre.circle(centre, 5.0, Color32::WHITE, Stroke::new(1.5, accent));
                    }
                }
            }
        }

        // Le bord de la zone qu'on trace : l'aperçu montre le masque, mais il arrive après le
        // rendu, et une zone de sélection n'en a pas.
        if let Some((forme, points)) = edition.zone_en_cours() {
            let vers_ecran = |p: &Point| cadre.min + Vec2::new(p.x * s, p.y * s);
            let contour: Vec<Pos2> = match (forme, points.as_slice()) {
                (FormeDeZone::Rectangle, [de, vers]) => {
                    let r = Rect::from_two_pos(vers_ecran(de), vers_ecran(vers));
                    vec![
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                    ]
                }
                (FormeDeZone::Ellipse, [de, vers]) => {
                    let r = Rect::from_two_pos(vers_ecran(de), vers_ecran(vers));
                    (0..64)
                        .map(|i| {
                            let a = i as f32 / 64.0 * std::f32::consts::TAU;
                            r.center()
                                + Vec2::new(r.width() / 2.0 * a.cos(), r.height() / 2.0 * a.sin())
                        })
                        .collect()
                }
                _ => points.iter().map(vers_ecran).collect(),
            };
            if contour.len() >= 2 {
                for trait_ in [
                    Stroke::new(3.0, Color32::from_black_alpha(110)),
                    Stroke::new(1.5, Color32::WHITE),
                ] {
                    peintre.add(egui::Shape::closed_line(contour.clone(), trait_));
                }
            }
            if forme == FormeDeZone::Lasso {
                // Les sommets posés ; le premier, plus gros, referme le lasso d'un clic.
                let poses = &contour[..contour.len().saturating_sub(1)];
                for (n, sommet) in poses.iter().enumerate() {
                    let rayon = if n == 0 && poses.len() >= 3 { 5.0 } else { 3.0 };
                    peintre.circle(*sommet, rayon, Color32::WHITE, Stroke::new(1.5, accent));
                }
            }
        }

        if regles {
            self.regles(ui, toute, cadre, vue, s);
        }

        // Un fichier tenu au-dessus de la fenêtre : la toile dit ce qu'elle en fera — l'ouvrir,
        // ou, près d'un bord, l'y accoler (ADR 0036). Le pointeur se lit du système à chaque
        // image : la fenêtre ne reçoit pas ses mouvements pendant un glisser.
        let depot = !sur_l_ecran && ctx.input(|i| !i.raw.hovered_files.is_empty());
        let duree = apparence::duree(0.16);
        let t = ctx.animate_bool_with_time(composants::id_d_animation("depot-toile"), depot, duree);
        composants::relancer(&ctx, depot, t);
        if t > 0.0 {
            let pointeur = depot
                .then(|| plateforme::pointeur_dans_la_fenetre(&ctx))
                .flatten();
            if depot {
                ctx.request_repaint();
            }
            let cote = pointeur.and_then(|p| cote_du_depot(p, visible, toute));
            let id_cote = composants::id_d_animation("depot-cote");
            let memoire = ctx.data_mut(|d| {
                let m = d.get_temp_mut_or_insert_with(id_cote, || None::<Cote>);
                if cote.is_some() {
                    *m = cote;
                }
                *m
            });
            let pres = ctx.animate_bool_with_time(
                composants::id_d_animation("depot-bord"),
                cote.is_some(),
                apparence::duree(0.12),
            );
            let style = apparence::gras(apparence::mesures().texte + 2.0);
            if let Some(montre) = memoire.filter(|_| pres > 0.0) {
                // La bande où la capture s'accolera, contre le bord choisi.
                let bande = bande_du_cote(visible, montre, toute);
                peintre.rect_filled(
                    bande,
                    CornerRadius::same(8),
                    j.accent.gamma_multiply(0.22 * pres * t),
                );
                peintre.rect_stroke(
                    bande,
                    CornerRadius::same(8),
                    Stroke::new(2.0, j.accent.gamma_multiply(pres * t)),
                    StrokeKind::Inside,
                );
                peintre.line_segment(
                    bord_du_cote(visible, montre),
                    Stroke::new(3.0, j.accent.gamma_multiply(pres * t)),
                );
                let etiquette = (tr().editeur.depose_pour_accoler)(montre);
                let galet = peintre.layout_no_wrap(
                    etiquette.to_owned(),
                    style.clone(),
                    j.texte.gamma_multiply(pres * t),
                );
                let centre = bande.center().clamp(
                    toute.min + galet.size() / 2.0 + Vec2::splat(12.0),
                    toute.max - galet.size() / 2.0 - Vec2::splat(12.0),
                );
                let fond = Rect::from_center_size(centre, galet.size() + Vec2::new(20.0, 10.0));
                peintre.rect_filled(
                    fond,
                    CornerRadius::same(8),
                    j.chrome.gamma_multiply(pres * t),
                );
                peintre.galley(
                    fond.center() - galet.size() / 2.0,
                    galet,
                    j.texte.gamma_multiply(pres * t),
                );
            }
            let ouvrir = t * (1.0 - pres);
            if ouvrir > 0.0 {
                let zone = toute.shrink(6.0);
                peintre.rect_filled(
                    zone,
                    CornerRadius::same(12),
                    j.accent.gamma_multiply(0.10 * ouvrir),
                );
                peintre.rect_stroke(
                    zone,
                    CornerRadius::same(12),
                    Stroke::new(2.0, j.accent.gamma_multiply(ouvrir)),
                    StrokeKind::Inside,
                );
                // Sur un galet : au milieu de la toile, le message passe sur l'image.
                let titre = peintre.layout_no_wrap(
                    tr().editeur.depose_pour_ouvrir.to_owned(),
                    style,
                    j.texte.gamma_multiply(ouvrir),
                );
                // Le geste ne s'apprend que s'il se dit : quand le système dit où est le
                // pointeur, les bords prennent l'image.
                let aide = pointeur.is_some().then(|| {
                    peintre.layout_no_wrap(
                        tr().editeur.pres_d_un_bord_pour_accoler.to_owned(),
                        egui::FontId::proportional(apparence::mesures().texte),
                        j.texte_second.gamma_multiply(ouvrir),
                    )
                });
                let ecart = 4.0;
                let taille = match &aide {
                    Some(aide) => Vec2::new(
                        titre.size().x.max(aide.size().x),
                        titre.size().y + ecart + aide.size().y,
                    ),
                    None => titre.size(),
                };
                let fond = Rect::from_center_size(zone.center(), taille + Vec2::new(28.0, 16.0));
                peintre.rect_filled(
                    fond,
                    CornerRadius::same(10),
                    j.chrome.gamma_multiply(ouvrir),
                );
                let haut = fond.center().y - taille.y / 2.0;
                let x = |largeur: f32| fond.center().x - largeur / 2.0;
                let hauteur_du_titre = titre.size().y;
                peintre.galley(
                    Pos2::new(x(titre.size().x), haut),
                    titre,
                    j.texte.gamma_multiply(ouvrir),
                );
                if let Some(aide) = aide {
                    peintre.galley(
                        Pos2::new(x(aide.size().x), haut + hauteur_du_titre + ecart),
                        aide,
                        j.texte_second.gamma_multiply(ouvrir),
                    );
                }
            }
        }
    }

    /// Les règles, graduées en pixels de l'image, en haut et à gauche de la toile (issue #47).
    /// On en tire un repère sur l'image : horizontal de celle du haut, vertical de celle de
    /// gauche. Chaque repère y a sa marque. `cadre` : l'image d'origine à l'écran, à quoi les
    /// repères se rapportent ; `vue` : ce qu'on en garde, d'où partent les graduations.
    fn regles(&mut self, ui: &mut egui::Ui, toute: Rect, cadre: Rect, vue: Rect, s: f32) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        let e = EPAISSEUR_DES_REGLES;
        let haut = Rect::from_min_max(
            Pos2::new(toute.min.x + e, toute.min.y),
            Pos2::new(toute.max.x, toute.min.y + e),
        );
        let gauche = Rect::from_min_max(
            Pos2::new(toute.min.x, toute.min.y + e),
            Pos2::new(toute.min.x + e, toute.max.y),
        );
        let peintre = ui.painter_at(toute);
        peintre.rect_filled(
            Rect::from_min_size(toute.min, Vec2::splat(e)),
            0.0,
            j.chrome,
        );
        let (mineur, majeur) = pas_de_graduation(s);
        let police = egui::FontId::proportional(9.0);
        let Some(c) = &self.capture else {
            return;
        };
        let reperes = c.edition.reperes_affiches();
        for (bande, horizontale) in [(haut, true), (gauche, false)] {
            peintre.rect_filled(bande, 0.0, j.chrome);
            // L'étendue de l'image, teintée.
            let (debut, fin, origine) = if horizontale {
                (vue.min.x, bande.min.x, cadre.min.x)
            } else {
                (vue.min.y, bande.min.y, cadre.min.y)
            };
            let image = if horizontale {
                Rect::from_x_y_ranges(vue.x_range(), bande.y_range())
            } else {
                Rect::from_x_y_ranges(bande.x_range(), vue.y_range())
            };
            peintre.rect_filled(image.intersect(bande), 0.0, j.accent.gamma_multiply(0.10));
            let (bas, haut_) = if horizontale {
                (fin, bande.max.x)
            } else {
                (fin, bande.max.y)
            };
            let k0 = ((bas - debut) / s / mineur as f32).floor() as i64;
            let k1 = ((haut_ - debut) / s / mineur as f32).ceil() as i64;
            for k in k0..=k1.min(k0 + 4000) {
                let u = k * i64::from(mineur);
                let v = debut + u as f32 * s;
                let est_majeur = u.rem_euclid(i64::from(majeur)) == 0;
                let long = if est_majeur { e * 0.6 } else { e * 0.28 };
                let trait_ = Stroke::new(1.0, j.texte_second.gamma_multiply(0.7));
                if horizontale {
                    peintre.line_segment(
                        [Pos2::new(v, bande.max.y - long), Pos2::new(v, bande.max.y)],
                        trait_,
                    );
                } else {
                    peintre.line_segment(
                        [Pos2::new(bande.max.x - long, v), Pos2::new(bande.max.x, v)],
                        trait_,
                    );
                }
                if est_majeur {
                    let galet =
                        peintre.layout_no_wrap(u.to_string(), police.clone(), j.texte_second);
                    if horizontale {
                        peintre.galley(
                            Pos2::new(v + 2.0, bande.min.y + 1.0),
                            galet,
                            j.texte_second,
                        );
                    } else {
                        let pos = Pos2::new(bande.min.x + 1.0, v - 2.0);
                        peintre.add(
                            egui::epaint::TextShape::new(pos, galet, j.texte_second)
                                .with_angle(-std::f32::consts::FRAC_PI_2),
                        );
                    }
                }
            }
            // La marque de chaque repère sur sa règle.
            let valeurs = reperes.as_ref().map(|r| {
                if horizontale {
                    &r.verticaux
                } else {
                    &r.horizontaux
                }
            });
            for &v in valeurs.into_iter().flatten() {
                let v = origine + v * s;
                let trait_ = Stroke::new(2.0, COULEUR_DES_REPERES);
                if horizontale {
                    peintre.line_segment(
                        [Pos2::new(v, bande.min.y), Pos2::new(v, bande.max.y)],
                        trait_,
                    );
                } else {
                    peintre.line_segment(
                        [Pos2::new(bande.min.x, v), Pos2::new(bande.max.x, v)],
                        trait_,
                    );
                }
            }
            peintre.line_segment(
                if horizontale {
                    [bande.left_bottom(), bande.right_bottom()]
                } else {
                    [bande.right_top(), bande.right_bottom()]
                },
                Stroke::new(1.0, j.filet),
            );
        }
        // Tirer une règle pose un repère : horizontal de celle du haut.
        let vers_image =
            |pos: Pos2| Point::new((pos.x - cadre.min.x) / s, (pos.y - cadre.min.y) / s);
        for (bande, horizontal, id) in [(haut, true, "regle-haut"), (gauche, false, "regle-gauche")]
        {
            let reponse = ui
                .interact(bande, ui.scope_id().with(id), Sense::drag())
                .on_hover_text(tr().mise_en_page.aide_des_regles);
            if reponse.hovered() || reponse.dragged() {
                ctx.set_cursor_icon(if horizontal {
                    CursorIcon::ResizeRow
                } else {
                    CursorIcon::ResizeColumn
                });
            }
            let Some(c) = &mut self.capture else {
                return;
            };
            if reponse.drag_started()
                && let Some(pos) = reponse.interact_pointer_pos()
            {
                let p = vers_image(pos);
                c.edition
                    .commencer_un_repere(horizontal, if horizontal { p.y } else { p.x });
            }
            if reponse.dragged()
                && let Some(pos) = reponse.interact_pointer_pos()
            {
                c.edition.glisser(vers_image(pos));
            }
            if reponse.drag_stopped() {
                c.edition.relacher(&self.reglages);
            }
        }
    }

    /// Le champ où s'écrit le texte en cours, sous lui.
    fn saisie_de_texte(&mut self, ctx: &egui::Context) {
        let zone = self.zone_toile;
        let Some(capture) = &mut self.capture else {
            return;
        };
        let Some((cadre, s)) = capture.cadre else {
            return;
        };
        let Some(texte) = capture.edition.texte_en_cours() else {
            return;
        };
        let lignes = texte.contenu.split('\n').count().max(1) as f32;
        let dessous = cadre.min
            + Vec2::new(
                texte.position.x * s,
                (texte.position.y + lignes * texte.taille() * 1.25) * s + 8.0,
            );
        let mut valider = false;
        let mut abandonner = false;
        let focus = std::mem::take(&mut self.donner_le_focus_au_texte);
        let erreur = capture.erreur_apercu.clone();
        let mut champ_de_saisie = egui::Area::new(Id::unique("saisie-du-texte"))
            .fixed_pos(dessous)
            .order(Order::Foreground);
        // Près du bord de la toile, le champ glisse vers l'intérieur au lieu de s'y coller.
        if let Some(zone) = zone {
            champ_de_saisie = champ_de_saisie.constrain_to(zone.shrink(12.0));
        }
        champ_de_saisie.show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let Some(texte) = capture.edition.texte_en_cours_mut() else {
                    return;
                };
                let champ = ui.add(
                    TextEdit::multiline(&mut texte.contenu)
                        .id_salt("texte-a-l-ecran")
                        .desired_rows(2)
                        .desired_width(300.0)
                        .hint_text(tr().editeur.ton_texte)
                        .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
                );
                if focus {
                    champ.request_focus();
                }
                ui.label(
                    RichText::new(tr().editeur.aide_de_la_saisie)
                        .small()
                        .color(apparence::jetons().texte_second),
                );
                if let Some(erreur) = &erreur {
                    composants::echec(ui, erreur);
                }
                valider = champ.has_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift);
                abandonner = ui.input(|i| i.key_pressed(Key::Escape));
            });
        });
        if abandonner {
            capture.edition.abandonner_texte();
        } else if valider && let Err(raison) = capture.edition.valider_texte() {
            self.signaler((tr().editeur.ce_texte_ne_s_ecrit_pas)(&raison));
            self.donner_le_focus_au_texte = true;
        }
    }

    /// Le bandeau des messages, en bas de la toile.
    fn bandeau(&mut self, ctx: &egui::Context) {
        if let Some(zone) = self.zone_toile {
            composants::bandeau(ctx, zone, &mut self.message, "editeur");
        }
    }

    // --- Le rendu ------------------------------------------------------------------------

    fn recevoir_le_rendu(&mut self, ctx: &egui::Context) {
        let Some(rendue) = self.rendeur.recevoir() else {
            return;
        };
        let Some(capture) = &mut self.capture else {
            return;
        };
        if rendue.generation < capture.premiere_generation || rendue.generation <= capture.affichee
        {
            return;
        }
        match rendue.image {
            Ok(image) => {
                capture.affichee = rendue.generation;
                capture.emprise = rendue.emprise;
                capture.encadree = rendue.encadree;
                // Ce qu'on garde a changé, l'image qu'on regarde aussi : la voici entière.
                if rendue.gardee != capture.gardee {
                    capture.commandes.push(Commande::Ajuster);
                }
                capture.gardee = rendue.gardee;
                capture.origine_affichee = rendue.origine;
                if let Some(session) = &mut self.session {
                    session.aplaties = rendue.aplaties;
                }
                let avant = capture.texture.take();
                let ([l, h], pas) = (image.taille, image.pas);
                // Une fois suffit : chaque annotation demande un nouveau rendu.
                let a_dire = pas > 1 && avant.as_ref().is_none_or(|t| t.pas != pas);
                capture.texture = Some(Dalles::charger(
                    ctx,
                    "capture",
                    image,
                    TEXTURE_DE_LA_CAPTURE,
                    avant,
                ));
                if a_dire {
                    self.signaler((tr().editeur.image_reduite)(l, h, pas));
                }
            }
            Err(erreur) => self.signaler((tr().editeur.rendu_echoue)(&erreur)),
        }
    }

    /// Demande le rendu de l'aperçu, s'il a changé depuis la dernière demande.
    fn demander_le_rendu(&mut self, ctx: &egui::Context) {
        let Some(capture) = &mut self.capture else {
            return;
        };
        let (mut apercu, erreur) = capture.edition.apercu(&self.reglages);
        // Pour recadrer, il faut voir ce qu'on ôte ; et le cadre se pose autour de ce qu'on
        // garde, il n'a pas sa place autour du reste.
        if self.outil == Outil::Rogner {
            apercu.rognage = None;
            apercu.cadre = None;
        }
        // Sur l'écran figé, ce qu'on garderait en s'arrêtant là, poignée tirée comprise.
        if let Some(session) = &self.session {
            apercu = session.arrete(apercu, capture.edition.rognage_affiche());
        }
        capture.erreur_apercu = erreur;
        if capture.demande.as_ref() != Some(&apercu) {
            let origine = capture.ouvert.origine.clone();
            let rendeur = self.rendeur.pour(ctx.input(|i| i.max_texture_side));
            if self.session.is_some() {
                rendeur.demander_detachee(apercu.clone(), origine);
            } else {
                rendeur.demander(apercu.clone(), origine);
            }
            capture.demande = Some(apercu);
            ctx.request_repaint();
        }
    }

    fn titre(&mut self, ctx: &egui::Context) {
        let natif = appkit::natif();
        let titre = match &self.capture {
            // Sous macOS, la fenêtre d'un document porte son nom seul ; le point de ce qui
            // n'est pas enregistré est dans son bouton de fermeture.
            Some(c) if natif => c.ouvert.nom().to_owned(),
            Some(c) => textes::titre_de_fenetre(&format!(
                "{}{}",
                c.ouvert.nom(),
                if c.edition.est_modifie() { " •" } else { "" }
            )),
            None => titre_sans_capture(),
        };
        if natif {
            let (modifie, chemin) = match &self.capture {
                Some(c) => (c.edition.est_modifie(), c.visible()),
                None => (false, None),
            };
            appkit::document(ctx, modifie, chemin);
        }
        if titre != self.titre {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titre.clone()));
            self.titre = titre;
        }
    }
}

impl Appli {
    /// Dessine la page ouverte à la place de l'éditeur, et rend ce que rend [`Self::afficher`].
    /// Rien, s'il n'y en a pas.
    fn page(&mut self, ui: &mut egui::Ui) -> Option<bool> {
        let ctx = ui.ctx().clone();
        if self.montrer_apercu(ui) {
            return Some(!self.fermer);
        }
        if self.confidentielle() {
            self.recette = None;
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.recette
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.recette = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.confidentielle() {
            self.relecture = None;
            self.diffusion = None;
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.relecture
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.relecture = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.diffusion
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.diffusion = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.confidentielle() {
            self.synthese = None;
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.synthese
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.synthese = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.extraction.is_some() && self.confidentielle() {
            self.extraction = None;
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.extraction
        {
            let d = self.capture.as_ref().map(|c| c.edition.document());
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration, d))
                .inner
            {
                self.extraction = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.montage
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.montage = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.studio
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.studio = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.mesures
        {
            let fin = egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner;
            if let Some(cotes) = fin {
                if let Some(c) = &mut self.capture
                    && let Some(cotes) = cotes
                {
                    c.edition.coter(cotes);
                }
                self.mesures = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.pagination
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                if let Some(c) = &mut self.capture {
                    c.lecture_des_pages = a.garder_la_lecture();
                }
                self.pagination = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.maquette
        {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.maquette = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.illustration
        {
            let issue = egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration, false))
                .inner;
            if let Some(issue) = issue {
                if let crate::illustration::Issue::Appliquer(i) = issue
                    && let Some(c) = &mut self.capture
                {
                    c.edition.illustrer(i);
                }
                self.illustration = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        if self.en_attente.is_none()
            && let Some(a) = &mut self.actualisation
        {
            let issue = egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner;
            if let Some(issue) = issue {
                self.actualisation = None;
                if let crate::actualisation::Issue::Accepter(p) = issue {
                    self.ouvrir(Source::Actualisee(Box::new(p)));
                }
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        let prive = self.confidentielle();
        if self.en_attente.is_none()
            && let Some(v) = &mut self.comparaison
        {
            if prive {
                v.proteger();
            }
            if !v.afficher(ui, &self.configuration) {
                self.comparaison = None;
                ctx.request_repaint();
            }
            return Some(!self.fermer);
        }
        None
    }

    /// Dessine l'éditeur dans sa fenêtre. Rend faux quand elle doit se fermer.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        self.reglages.echelle = ctx.pixels_per_point();
        self.suivre_les_themes();
        self.recevoir_le_rendu(&ctx);
        self.fermeture(&ctx);
        if let Some(ouverte) = chrome::page(ui, |ui| self.page(ui)) {
            return ouverte;
        }
        self.fichiers_deposes(&ctx);
        // Le nom d'un thème se tape sans prendre d'outil ni toucher au document.
        if self.nouveau_theme.is_none()
            && self.personnalisation.is_none()
            && self.choix_du_depot.is_none()
            && !self.clavier_espace(&ctx)
        {
            self.clavier(&ctx);
        }
        plateforme::fondre_les_barres_de_titre();
        // La barre et les colonnes se posent sur le fond de la fenêtre ; la toile, plus sombre,
        // s'y creuse (ADR 0067). La barre est aussi la barre de titre, sous les trois systèmes.
        flottant::poser_la_fenetre(ui.painter(), ui.max_rect());
        if !self.poste.concentration {
            let barre = self.barre(&ctx);
            let mut evenements = Vec::new();
            egui::Panel::top("outils")
                .exact_size(chrome::HAUTEUR_DE_TETE)
                .show_separator_line(false)
                .frame(Frame::new())
                .show(ui, |ui| {
                    evenements = chrome::dessiner_la_barre(ui, &barre).evenements;
                });
            self.appliquer(&ctx, evenements);
        }
        self.suivre_le_masquage();
        self.afficher_espaces(ui);
        if !self.poste.concentration {
            self.tiroir_des_tampons(ui);
            self.panneau_du_masquage(ui);
        }
        let toile = ui.available_rect_before_wrap();
        flottant::poser_la_toile(ui.painter(), toile, toile.left() > ui.max_rect().left());
        // Sans capture, la rangée d'état n'aurait rien à dire.
        if self.capture.is_some() && !self.poste.concentration {
            egui::Panel::bottom("etat")
                .exact_size(flottant::HAUTEUR_ETAT)
                .show_separator_line(false)
                .frame(Frame::new())
                .show(ui, |ui| self.etat(ui));
        }
        egui::CentralPanel::default()
            .frame(Frame::new())
            .show(ui, |ui| self.toile(ui));
        if !self.poste.concentration {
            self.reglages_sur_la_toile(&ctx);
        }
        self.suivre_le_tiroir();
        self.suivre_les_tampons(&ctx);
        self.bandeau(&ctx);
        self.saisie_de_texte(&ctx);
        self.confirmation(&ctx);
        self.suivre_le_dialogue(&ctx);
        self.dialogue_du_nouveau_theme(&ctx);
        self.dialogue_des_profils(&ctx);
        self.choisir_le_depot(&ctx);
        self.terminer_espace(&ctx);
        self.demander_le_rendu(&ctx);
        self.titre(&ctx);
    }
}

/// Une zone de l'image d'origine, à l'écran : `cadre`, où est l'origine, et `s`, les points
/// par pixel.
fn sur_l_origine(cadre: Rect, s: f32, zone: RectPx) -> Rect {
    Rect::from_min_size(
        cadre.min + Vec2::new(zone.x as f32, zone.y as f32) * s,
        Vec2::new(zone.largeur as f32, zone.hauteur as f32) * s,
    )
}

/// La poignée de ce qu'on garde de l'image, sous `p`.
fn prise_du_rognage(edition: &Edition, cadre: Rect, s: f32, p: Pos2) -> Option<flottant::Prise> {
    let zone = sur_l_origine(cadre, s, edition.rognage_affiche());
    flottant::prise_sous(p, &flottant::poignees(zone, false))
}

/// Ce que `tout` a hors de `zone` : quatre bandes au plus, qui ne se recouvrent pas — un voile
/// posé deux fois y ferait une ombre.
fn autour_de(tout: Rect, zone: Rect) -> impl Iterator<Item = Rect> {
    let z = zone.intersect(tout);
    [
        Rect::from_min_max(tout.min, Pos2::new(tout.max.x, z.min.y)),
        Rect::from_min_max(Pos2::new(tout.min.x, z.max.y), tout.max),
        Rect::from_min_max(Pos2::new(tout.min.x, z.min.y), Pos2::new(z.min.x, z.max.y)),
        Rect::from_min_max(Pos2::new(z.max.x, z.min.y), Pos2::new(tout.max.x, z.max.y)),
    ]
    .into_iter()
    .filter(|r| r.is_positive())
}

/// Le côté de l'image affichée `image` où s'accolerait un fichier lâché en `p` (ADR 0036),
/// ou `None` s'il s'y ouvrirait : hors de la toile, ou au cœur de l'image. Près de l'image,
/// le bord le plus proche — au-dehors, celui qu'on a franchi. La bande de chaque bord, en
/// dedans, vaut le quart du petit côté de l'image, entre 24 et 120 points : une petite
/// image a encore un cœur où ouvrir, une grande des bords faciles à viser.
fn cote_du_depot(p: Pos2, image: Rect, toile: Rect) -> Option<Cote> {
    if !toile.contains(p) || !image.is_positive() {
        return None;
    }
    let bande = (image.width().min(image.height()) * 0.25).clamp(24.0, 120.0);
    let coeur = image.shrink(bande);
    if coeur.is_positive() && coeur.contains(p) {
        return None;
    }
    [
        (Cote::Haut, p.y - image.top()),
        (Cote::Droite, image.right() - p.x),
        (Cote::Bas, image.bottom() - p.y),
        (Cote::Gauche, p.x - image.left()),
    ]
    .into_iter()
    .min_by(|a, b| a.1.total_cmp(&b.1))
    .map(|(cote, _)| cote)
}

/// Le bord `cote` de `image`, d'un coin à l'autre.
fn bord_du_cote(image: Rect, cote: Cote) -> [Pos2; 2] {
    match cote {
        Cote::Haut => [image.left_top(), image.right_top()],
        Cote::Droite => [image.right_top(), image.right_bottom()],
        Cote::Bas => [image.left_bottom(), image.right_bottom()],
        Cote::Gauche => [image.left_top(), image.left_bottom()],
    }
}

/// La bande où une image accolée au côté `cote` paraîtrait : contre ce bord, au-dehors, dans
/// ce qui reste de la toile. Quand la place y manque — une capture qui remplit la toile —, en
/// dedans, contre le même bord : le bord choisi se voit toujours.
fn bande_du_cote(image: Rect, cote: Cote, toile: Rect) -> Rect {
    let toile = toile.shrink(6.0);
    let place = match cote {
        Cote::Haut => image.top() - toile.top(),
        Cote::Bas => toile.bottom() - image.bottom(),
        Cote::Gauche => image.left() - toile.left(),
        Cote::Droite => toile.right() - image.right(),
    };
    // Vers le dehors si positive, vers le dedans sinon.
    let e = if place >= 40.0 {
        place.min(160.0)
    } else {
        -(image.width().min(image.height()) / 2.0).min(40.0)
    };
    match cote {
        Cote::Haut => {
            Rect::from_two_pos(Pos2::new(image.left(), image.top() - e), image.right_top())
        }
        Cote::Bas => Rect::from_two_pos(
            image.left_bottom(),
            Pos2::new(image.right(), image.bottom() + e),
        ),
        Cote::Gauche => Rect::from_two_pos(
            Pos2::new(image.left() - e, image.top()),
            image.left_bottom(),
        ),
        Cote::Droite => Rect::from_two_pos(
            image.right_top(),
            Pos2::new(image.right() + e, image.bottom()),
        ),
    }
    .intersect(toile)
}

/// Ce que montre le tiroir quand la bibliothèque n'a pas de dossier où vivre.
fn sans_bibliotheque(ui: &mut egui::Ui, j: &apparence::Jetons, erreur: &str) {
    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        ui.set_max_width(ui.available_width() - 24.0);
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.chrome);
        ui.add_space(8.0);
        ui.label(RichText::new(tr().editeur.bibliotheque_ne_s_ouvre_pas).color(j.texte));
        ui.add_space(2.0);
        ui.add(egui::Label::new(RichText::new(erreur).small().color(j.texte_second)).wrap());
    });
}

fn icone_de(outil: Outil) -> Icone {
    match outil {
        Outil::Selection => Icone::Selection,
        Outil::Fleche => Icone::Fleche,
        Outil::Ligne => Icone::Ligne,
        Outil::Rectangle => Icone::Rectangle,
        Outil::Ellipse => Icone::Ellipse,
        Outil::Crayon => Icone::Crayon,
        Outil::Surligneur => Icone::Surligneur,
        Outil::Texte => Icone::Texte,
        Outil::Bulle => Icone::Phylactere,
        Outil::Masque => Icone::Masque,
        Outil::Numero => Icone::Numero,
        Outil::Projecteur => Icone::Projecteur,
        Outil::Loupe => Icone::Loupe,
        Outil::Tampon => Icone::Tampon,
        Outil::Cadre => Icone::Cadre,
        Outil::Rogner => Icone::Rogner,
    }
}

/// Les formes d'une étape, dans l'ordre de leurs boutons.
fn formes_d_etape() -> [(FormeEtape, Icone, &'static str); 2] {
    let o = &tr().outils;
    [
        (FormeEtape::Cercle, Icone::EtapeRonde, o.etape_ronde),
        (FormeEtape::Carre, Icone::EtapeCarree, o.etape_carree),
    ]
}

/// Les motifs d'un masque, dans l'ordre de leurs boutons.
fn motifs() -> [(Motif, Icone, &'static str); 3] {
    let o = &tr().outils;
    [
        (Motif::Mosaique, Icone::Masque, o.mosaique),
        (Motif::Aplat, Icone::Aplat, o.aplat),
        (Motif::Pixelisation, Icone::Pixelisation, o.pixelisation),
    ]
}

/// Ce qui s'enclenche sur un cadre, selon son style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BasculeCadre {
    Coins,
    FondBlanc,
    Creux,
}

impl BasculeCadre {
    fn icone_et_nom(self) -> (Icone, &'static str) {
        match self {
            BasculeCadre::Coins => (Icone::Coins, tr().outils.coins_arrondis),
            BasculeCadre::FondBlanc => (Icone::FondBlanc, tr().outils.fond_blanc),
            BasculeCadre::Creux => (Icone::Creux, tr().outils.en_creux),
        }
    }

    fn lire(self, r: &ReglagesCadre) -> bool {
        match self {
            BasculeCadre::Coins => r.coins,
            BasculeCadre::FondBlanc => r.fond_blanc,
            BasculeCadre::Creux => r.creux,
        }
    }

    fn ecrire(self, r: &mut ReglagesCadre, oui: bool) {
        match self {
            BasculeCadre::Coins => r.coins = oui,
            BasculeCadre::FondBlanc => r.fond_blanc = oui,
            BasculeCadre::Creux => r.creux = oui,
        }
    }
}

/// Les bascules qu'un style de cadre montre, dans l'ordre de leurs boutons.
fn bascules_du_cadre(options: &cadres::Options) -> Vec<BasculeCadre> {
    [
        (options.coins, BasculeCadre::Coins),
        (options.fond, BasculeCadre::FondBlanc),
        (options.relief, BasculeCadre::Creux),
    ]
    .into_iter()
    .filter_map(|(montree, b)| montree.then_some(b))
    .collect()
}

fn icone_du_style_de_texte(style: StyleTexte) -> Icone {
    match style {
        StyleTexte::Contour => Icone::TexteContour,
        StyleTexte::Simple => Icone::TexteSimple,
        StyleTexte::Encadre => Icone::TexteEncadre,
        StyleTexte::Bulle => Icone::TexteBulle,
    }
}

fn icone_du_style(style: Style) -> Icone {
    match style {
        Style::Aucun => Icone::SansCadre,
        Style::Filet => Icone::Filet,
        Style::Ombre => Icone::Ombre,
        Style::Dechire => Icone::Dechire,
        Style::Relief => Icone::Relief,
        Style::PassePartout => Icone::PassePartout,
        Style::Fond => Icone::Fond,
    }
}

/// Ce que règle la barre de réglages, selon l'annotation choisie ou, à défaut, l'outil en
/// main. Le modèle n'emploie pas la couleur d'un masque — la mosaïque est grise, l'aplat
/// noir —, et la taille y est le grain de la mosaïque ; pour un texte, c'est la hauteur des
/// lettres ; pour une étape, la hauteur de sa pastille, et elle a en plus sa forme et son
/// numéro. Montrer un réglage sans effet, ou sous un autre nom, tromperait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reglable {
    Trait,
    Texte,
    Masque,
    Etape,
    /// Un projecteur : sa forme, et la densité du voile pour taille — pas de couleur.
    Projecteur,
    /// Une loupe : la couleur de son filet, sa forme, et son grossissement pour taille.
    Loupe,
    /// La sélection, rien de choisi : la forme de la zone qui choisit, et rien d'autre.
    Selection,
    /// Un tampon (issue #53) : son opacité seule — ses couleurs sont les siennes, sa taille
    /// celle qu'on lui donne en le tirant.
    Tampon,
}

impl Reglable {
    /// Plusieurs annotations choisies de la même sorte se règlent comme une seule ; de
    /// sortes mêlées, comme des traits — la couleur et la taille, que chacune prend à sa
    /// façon.
    fn de(outil: Outil, choisies: &[Annotation]) -> Reglable {
        let sorte = |a: &Annotation| match a {
            Annotation::Texte { .. } => Reglable::Texte,
            Annotation::Masque { .. } => Reglable::Masque,
            Annotation::Etape { .. } => Reglable::Etape,
            Annotation::Projecteur { .. } => Reglable::Projecteur,
            Annotation::Loupe { .. } => Reglable::Loupe,
            Annotation::Tampon { .. } => Reglable::Tampon,
            _ => Reglable::Trait,
        };
        match choisies {
            [] => match outil {
                Outil::Texte | Outil::Bulle => Reglable::Texte,
                Outil::Masque => Reglable::Masque,
                Outil::Numero => Reglable::Etape,
                Outil::Projecteur => Reglable::Projecteur,
                Outil::Loupe => Reglable::Loupe,
                Outil::Tampon => Reglable::Tampon,
                Outil::Selection => Reglable::Selection,
                _ => Reglable::Trait,
            },
            [premiere, autres @ ..] => {
                let sorte_de_la_premiere = sorte(premiere);
                if autres.iter().all(|a| sorte(a) == sorte_de_la_premiere) {
                    sorte_de_la_premiere
                } else {
                    Reglable::Trait
                }
            }
        }
    }

    /// Le titre des tailles dans le menu du style : ce qu'elles règlent.
    fn titre_des_tailles(self) -> &'static str {
        let b = &tr().menus;
        match self {
            Reglable::Trait | Reglable::Selection => b.epaisseur,
            Reglable::Texte | Reglable::Etape => b.taille,
            Reglable::Masque => b.grain,
            Reglable::Projecteur => b.voile,
            Reglable::Loupe => b.grossissement,
            Reglable::Tampon => b.opacite,
        }
    }

    /// L'icône et le nom de la `n`-ième taille, la plus petite d'abord. `carree` : la forme
    /// des étapes, que leurs icônes de taille reprennent.
    fn taille(self, n: u8, taille: Taille, carree: bool) -> (Icone, &'static str) {
        match self {
            Reglable::Etape => (
                Icone::TailleEtape(n, carree),
                tr().outils.tailles_d_etape[n as usize],
            ),
            Reglable::Trait | Reglable::Selection => (Icone::Epaisseur(n), taille.nom()),
            Reglable::Texte => (
                Icone::TailleTexte(n),
                tr().outils.tailles_de_texte[n as usize],
            ),
            Reglable::Masque => (Icone::Grain(n), tr().outils.grains[n as usize]),
            Reglable::Projecteur => (Icone::Voile(n), tr().outils.voiles[n as usize]),
            Reglable::Loupe => (
                Icone::Grossissement(n),
                tr().outils.grossissements[n as usize],
            ),
            Reglable::Tampon => (Icone::Opacite(n), tr().outils.opacites[n as usize]),
        }
    }
}

/// Ce que montre le bouton d'un menu : le choix en vigueur de sa première section à choix
/// unique — le style d'un texte, la forme d'une étape, l'effet d'un masque, une taille. Sans
/// choix unique, la première bascule mise.
fn apercu_du_style(sections: &[Section]) -> Apercu {
    // L'ombre ne dit pas le style : une flèche ombrée reste montrée par sa flèche.
    let premier_actif = |genre: Genre| {
        sections.iter().find_map(|s| match &s.reglage {
            Reglage::Groupe(g) if g.genre == genre && g.cle != OMBRE => {
                g.articles.iter().find(|a| a.actif).map(|a| a.icone)
            }
            _ => None,
        })
    };
    // Un trait n'a que son ombre à régler : elle montre le menu.
    let seule_l_ombre = || {
        sections
            .iter()
            .all(|s| matches!(&s.reglage, Reglage::Groupe(g) if g.cle == OMBRE))
            .then_some(Icone::Habillage(1))
    };
    let icone = premier_actif(Genre::Exclusif)
        .or_else(|| premier_actif(Genre::Bascules))
        .or_else(seule_l_ombre)
        .unwrap_or(Icone::Fleche);
    Apercu::Icone(icone)
}

/// Le thème en cours, les thèmes de la configuration, et la génération où on les a lus. Un
/// thème en cours que la configuration ne contient pas — elle l'aurait refusée — est le thème
/// fourni.
fn lire_les_themes(configuration: &Partage) -> (Theme, Vec<Theme>, u64) {
    // La génération d'abord : un changement entre les deux lectures se relira.
    let generation = configuration.generation();
    let c = configuration.configuration();
    let theme = c
        .theme
        .as_deref()
        .and_then(|nom| c.themes.iter().find(|t| t.nom == nom))
        .cloned()
        .unwrap_or_else(Theme::capture_craft);
    (theme, c.themes, generation)
}

pub(crate) fn nombre_d_annotations(n: usize) -> String {
    (tr().commun.nombre_d_annotations)(n)
}

/// ⌘ ou Ctrl et une touche de ponctuation, écrite par son signe — `Ctrl+=`, `⌘-`. Hors du
/// Mac, egui écrit le nom de la touche, `Ctrl+Equals`, qui ne dit pas laquelle frapper
/// (issue #56).
fn commande_et_signe(ctx: &egui::Context, signe: &str) -> String {
    let commande = ctx.format_modifiers(Modifiers::COMMAND);
    let liant = if commande == egui::ModifierNames::SYMBOLS.mac_cmd {
        ""
    } else {
        "+"
    };
    format!("{commande}{liant}{signe}")
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Les pas d'une règle, en pixels de l'image : le plus petit dont les graduations restent à
/// 6 points l'une de l'autre, et celui des nombres, à 50 points au moins.
fn pas_de_graduation(s: f32) -> (u32, u32) {
    const PAS: [u32; 14] = [
        1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 5000,
    ];
    let mineur = PAS
        .into_iter()
        .find(|&p| p as f32 * s >= 6.0)
        .unwrap_or(10_000);
    let majeur = PAS
        .into_iter()
        .chain([10_000, 20_000, 50_000])
        .find(|&p| p % mineur == 0 && p as f32 * s >= 50.0)
        .unwrap_or(mineur * 10);
    (mineur, majeur)
}

/// La grille sur l'image d'origine affichée en `cadre`, d'un trait gris à demi transparent :
/// elle se voit sur une image claire comme sur une sombre. Rien quand ses lignes seraient à
/// moins de 6 points l'une de l'autre. Zoomée, l'image déborde de la toile : seules les
/// lignes qu'on voit se tracent.
fn grille(peintre: &egui::Painter, cadre: Rect, s: f32, pas: u32, ppp: f32) {
    let ecart = pas.max(1) as f32 * s;
    if ecart < 6.0 {
        return;
    }
    let trait_ = Stroke::new(
        1.0 / ppp,
        Color32::from_rgba_unmultiplied(128, 128, 128, 96),
    );
    let visible = peintre.clip_rect().intersect(cadre);
    for x in vue::lignes_de_grille(cadre.min.x, cadre.max.x, ecart, visible.x_range()) {
        peintre.line_segment(
            [Pos2::new(x, visible.min.y), Pos2::new(x, visible.max.y)],
            trait_,
        );
    }
    for y in vue::lignes_de_grille(cadre.min.y, cadre.max.y, ecart, visible.y_range()) {
        peintre.line_segment(
            [Pos2::new(visible.min.x, y), Pos2::new(visible.max.x, y)],
            trait_,
        );
    }
}

/// Le curseur d'une poignée : la flèche de redimensionnement la plus proche de sa direction,
/// tournée avec son gabarit.
fn curseur_de_poignee(prise: Option<Prise>, angle: f32) -> CursorIcon {
    match prise {
        Some(Prise::Etirer(hx, hy)) => {
            let a = f32::from(hy).atan2(f32::from(hx)).to_degrees() + angle;
            let a = a.rem_euclid(180.0);
            match ((a + 22.5) / 45.0) as i32 % 4 {
                0 => CursorIcon::ResizeHorizontal,
                1 => CursorIcon::ResizeNwSe,
                2 => CursorIcon::ResizeVertical,
                _ => CursorIcon::ResizeNeSw,
            }
        }
        Some(Prise::Bout(_)) => CursorIcon::Crosshair,
        _ => CursorIcon::Grab,
    }
}

/// Le pourtour pointillé d'un rectangle arrondi : la zone où déposer.
fn pointille_arrondi(peintre: &egui::Painter, cadre: Rect, rayon: f32, trait_: Stroke) {
    use std::f32::consts::FRAC_PI_2;
    let r = rayon.min(cadre.width() / 2.0).min(cadre.height() / 2.0);
    let mut contour = Vec::new();
    let coins = [
        (Pos2::new(cadre.right() - r, cadre.top() + r), -FRAC_PI_2),
        (Pos2::new(cadre.right() - r, cadre.bottom() - r), 0.0),
        (Pos2::new(cadre.left() + r, cadre.bottom() - r), FRAC_PI_2),
        (
            Pos2::new(cadre.left() + r, cadre.top() + r),
            2.0 * FRAC_PI_2,
        ),
    ];
    for (centre, depart) in coins {
        for i in 0..=8 {
            let a = depart + FRAC_PI_2 * i as f32 / 8.0;
            contour.push(centre + Vec2::new(a.cos(), a.sin()) * r);
        }
    }
    contour.push(contour[0]);
    // Des tirets de 6 points, espacés de 5, posés le long du contour.
    let (tiret, vide) = (6.0_f32, 5.0_f32);
    let mut dans_le_tiret = true;
    let mut reste = tiret;
    let mut courant = vec![contour[0]];
    for paire in contour.windows(2) {
        let (mut a, b) = (paire[0], paire[1]);
        let mut longueur = (b - a).length();
        while longueur > 0.0 {
            let pas = reste.min(longueur);
            let suivant = a + (b - a).normalized() * pas;
            if dans_le_tiret {
                courant.push(suivant);
            }
            reste -= pas;
            longueur -= pas;
            a = suivant;
            if reste <= 0.0 {
                if dans_le_tiret {
                    peintre.add(egui::Shape::line(std::mem::take(&mut courant), trait_));
                } else {
                    courant = vec![a];
                }
                dans_le_tiret = !dans_le_tiret;
                reste = if dans_le_tiret { tiret } else { vide };
            }
        }
    }
    if dans_le_tiret && courant.len() > 1 {
        peintre.add(egui::Shape::line(courant, trait_));
    }
}

/// `AAAAMMJJ-HHMMSS`, en temps universel : le nom provisoire d'une image collée.
fn horodatage() -> String {
    let secondes = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (jours, reste) = (secondes / 86_400, secondes % 86_400);
    // Du nombre de jours depuis 1970 à la date civile (algorithme de Howard Hinnant).
    let z = jours as i64 + 719_468;
    let ere = z.div_euclid(146_097);
    let jde = z.rem_euclid(146_097);
    let ade = (jde - jde / 1460 + jde / 36_524 - jde / 146_096) / 365;
    let jda = jde - (365 * ade + ade / 4 - ade / 100);
    let mp = (5 * jda + 2) / 153;
    let jour = jda - (153 * mp + 2) / 5 + 1;
    let mois = if mp < 10 { mp + 3 } else { mp - 9 };
    let annee = ade + ere * 400 + i64::from(mois <= 2);
    format!(
        "{annee:04}{mois:02}{jour:02}-{:02}{:02}{:02}",
        reste / 3600,
        reste % 3600 / 60,
        reste % 60
    )
}

#[cfg(test)]
mod tests {
    use super::Reglable;
    use crate::modele::Outil;
    use ccraft_coeur::{
        Annotation, Couleur, FormeEtape, GenreMasque, Graisse, Point, RectPx, Trace, ZoneMasque,
    };

    /// Chaque outil de la barre a son masque (issue #89) : un outil ajouté sans le sien y
    /// paraîtrait d'une autre main que les autres.
    #[test]
    fn chaque_outil_a_son_masque() {
        for outil in Outil::TOUS {
            let icone = super::icone_de(outil);
            assert!(crate::icones::masques::existe(icone), "{outil:?}");
        }
    }

    /// La barre de réglages ne montre que ce qui agit : la couleur d'un masque n'en a aucune,
    /// et la taille d'un texte est la hauteur de ses lettres. Une annotation choisie l'emporte
    /// sur l'outil en main.
    #[test]
    fn les_reglages_montrent_ce_qui_agit_sur_l_annotation() {
        let noir = Couleur::opaque(0, 0, 0);
        let masque = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 0,
                y: 0,
                largeur: 8,
                hauteur: 8,
            }),
            motif: GenreMasque::Aplat { couleur: noir },
        };
        let texte = Annotation::Texte {
            position: Point::new(0.0, 0.0),
            texte: "a".into(),
            taille: 24.0,
            couleur: noir,
            graisse: Graisse::Grasse,
            contour: None,
            fond: None,
            pointe: None,
            alignement: ccraft_coeur::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        };
        let fleche = Annotation::Fleche {
            de: Point::new(0.0, 0.0),
            vers: Point::new(9.0, 9.0),
            trace: Trace {
                couleur: noir,
                epaisseur: 4.0,
            },
            milieu: None,
            double: false,
            profil: Default::default(),
            ombre: false,
        };
        let etape = Annotation::Etape {
            numero: 3,
            centre: Point::new(5.0, 5.0),
            taille: 30.0,
            forme: FormeEtape::Cercle,
            couleur: noir,
            ombre: false,
        };
        assert_eq!(Reglable::de(Outil::Masque, &[]), Reglable::Masque);
        assert_eq!(Reglable::de(Outil::Texte, &[]), Reglable::Texte);
        assert_eq!(Reglable::de(Outil::Numero, &[]), Reglable::Etape);
        assert_eq!(Reglable::de(Outil::Selection, &[]), Reglable::Selection);
        assert_eq!(Reglable::de(Outil::Fleche, &[]), Reglable::Trait);
        for outil in Outil::TOUS {
            for (choisie, reglable) in [
                (&masque, Reglable::Masque),
                (&texte, Reglable::Texte),
                (&fleche, Reglable::Trait),
                (&etape, Reglable::Etape),
            ] {
                assert_eq!(Reglable::de(outil, std::slice::from_ref(choisie)), reglable);
                // Plusieurs de la même sorte se règlent comme une seule.
                assert_eq!(
                    Reglable::de(outil, &[choisie.clone(), choisie.clone()]),
                    reglable
                );
            }
            // Des sortes mêlées : la couleur et la taille, que chacune prend à sa façon.
            assert_eq!(
                Reglable::de(outil, &[masque.clone(), etape.clone()]),
                Reglable::Trait
            );
        }
    }

    #[test]
    fn l_horodatage_a_la_forme_attendue() {
        let h = super::horodatage();
        assert_eq!(h.len(), 15, "{h}");
        assert_eq!(&h[8..9], "-");
        assert!(h.starts_with("20"), "{h}");
    }

    // --- Le tiroir de la bibliothèque (issue #15) ------------------------------------------

    use std::path::{Path, PathBuf};

    use ccraft_coeur::{Horodatage, ImageRvba, Provenance};
    use eframe::egui;

    use super::{Appli, EnAttente, FLECHE, STYLE_DE_TEXTE};
    use crate::apparence;
    use crate::bibliotheque::Bibliotheque;
    use crate::chrome::{self, Element, Evenement, Reglage};
    use crate::configuration::{Partage, Tampon};
    use crate::gestionnaire::Requete;
    use crate::modele::Reglages;

    pub(super) fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-editeur-{}-{nom}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// Range une capture de `application`, prise à 14 h `minute`, et rend son image visible.
    pub(super) fn ranger(racine: &Path, minute: u8, application: &str) -> PathBuf {
        ranger_de(racine, minute, application, 40, 30)
    }

    /// Range une capture de `largeur` × `hauteur` pixels.
    fn ranger_de(
        racine: &Path,
        minute: u8,
        application: &str,
        largeur: u32,
        hauteur: u32,
    ) -> PathBuf {
        let pixels = (largeur * hauteur) as usize;
        let image = ImageRvba::new(largeur, hauteur, [90u8, 120, 200, 255].repeat(pixels)).unwrap();
        let provenance = Provenance {
            date: format!("2026-11-19T14:{minute:02}:00+01:00"),
            application: Some(application.into()),
            fenetre: None,
        };
        let quand = Horodatage::new(2026, 11, 19, 14, minute, 0).unwrap();
        Bibliotheque::a(racine.to_path_buf())
            .ranger(&image, quand, provenance, &Tampon::AUCUN)
            .unwrap()
            .visible
    }

    pub(super) fn sans_configuration() -> Partage {
        Partage::depuis(Err("pas de configuration".into()))
    }

    /// Une flèche tracée dans la capture ouverte, comme à la souris.
    pub(super) fn annoter(appli: &mut Appli) {
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.appuyer(
            Outil::Fleche,
            Point::new(4.0, 4.0),
            1.0,
            &Reglages::default(),
        );
        edition.glisser(Point::new(30.0, 20.0));
        assert!(edition.relacher(&Reglages::default()));
    }

    fn ouverte(appli: &Appli) -> Option<&Path> {
        appli.capture.as_ref().and_then(super::Capture::visible)
    }

    // --- La capture faite pour le presse-papiers (issue #73, ADR 0053) --------------------

    /// Une capture de Notes, 40 × 30 pixels, faite pour le presse-papiers à 15 h 02.
    fn volante() -> std::sync::Arc<crate::volante::Volante> {
        let image = ImageRvba::new(40, 30, [200u8, 80, 40, 255].repeat(40 * 30)).unwrap();
        let volante = crate::volante::Volante::nouvelle(
            &image,
            Horodatage::new(2026, 12, 8, 15, 2, 0).unwrap(),
            Provenance {
                date: "2026-12-08T15:02:00+01:00".into(),
                application: Some("Notes".into()),
                fenetre: None,
            },
            |_| None,
        )
        .unwrap();
        std::sync::Arc::new(volante)
    }

    /// Les fichiers sous `racine`, s'il y en a.
    fn fichiers_sous(racine: &Path) -> Vec<PathBuf> {
        let mut trouves = Vec::new();
        let mut a_voir = vec![racine.to_path_buf()];
        while let Some(dossier) = a_voir.pop() {
            for entree in std::fs::read_dir(&dossier).into_iter().flatten().flatten() {
                let chemin = entree.path();
                if chemin.is_dir() {
                    a_voir.push(chemin);
                } else {
                    trouves.push(chemin);
                }
            }
        }
        trouves.sort();
        trouves
    }

    /// Une passe où l'éditeur traite la question en attente ; rend les images copiées.
    fn repondre(appli: &mut Appli, ctx: &egui::Context) -> usize {
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| appli.confirmation(ui.ctx()));
        sortie.textures_delta.clear();
        sortie
            .platform_output
            .commands
            .iter()
            .filter(|c| matches!(c, egui::OutputCommand::CopyImage(_)))
            .count()
    }

    /// Enregistrer une capture faite pour le presse-papiers la range dans la bibliothèque,
    /// sans dialogue, sous le nom d'une capture de Notes à 15 h 02 — un autre si celui-là est
    /// pris —, annotations, provenance et filigrane compris ; d'ici là, rien n'est écrit.
    #[test]
    fn la_capture_du_presse_papiers_s_enregistre_dans_la_bibliotheque() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let racine = dossier("volante-enregistree");
        let mut appli = Appli::new(&ctx, None, Ok(racine.clone()), sans_configuration());
        appli.ouvrir_la_volante(volante());
        annoter(&mut appli);
        assert!(fichiers_sous(&racine).is_empty(), "rien n'est écrit");
        assert!(appli.enregistrer());

        let capture = appli.capture.as_ref().unwrap();
        assert!(capture.volante.is_none(), "elle est rangée");
        let visible = capture.ouvert.visible.clone().unwrap();
        assert!(visible.starts_with(&racine), "{visible:?}");
        let nom = visible.file_name().unwrap().to_string_lossy().into_owned();
        assert!(nom.contains("Notes"), "{nom}");
        assert_eq!(appli.visible_reecrite(), Some(visible.clone()));
        // Les fichiers de la prise et le registre privé ont des durées de vie distinctes.
        let fichiers_des_prises = || {
            fichiers_sous(&racine)
                .into_iter()
                .filter(|p| !p.starts_with(racine.join(".classement")))
                .count()
        };
        let registre = crate::catalogue::lire(&racine).unwrap();
        assert_eq!(registre.fiches.len(), 1);
        assert!(
            registre
                .fiches
                .values()
                .all(|s| s.versions.len() == 1 && s.infos.note.is_empty())
        );
        assert_eq!(fichiers_des_prises(), 3, "{:?}", fichiers_sous(&racine));
        let ouvert = crate::fichiers::ouvrir(&visible).unwrap();
        assert_eq!(ouvert.document.annotations.len(), 1);
        assert_eq!(
            ouvert.document.provenance.unwrap().application.as_deref(),
            Some("Notes")
        );

        // La même capture, enregistrée une seconde fois : un autre nom, rien d'écrasé.
        let mut autre = Appli::new(&ctx, None, Ok(racine.clone()), sans_configuration());
        autre.ouvrir_la_volante(volante());
        assert!(autre.enregistrer());
        let seconde = autre
            .capture
            .as_ref()
            .unwrap()
            .ouvert
            .visible
            .clone()
            .unwrap();
        assert_ne!(seconde, visible);
        assert_eq!(fichiers_des_prises(), 6);
        assert_eq!(crate::catalogue::lire(&racine).unwrap().fiches.len(), 2);
        assert!(crate::fichiers::ouvrir(&seconde).is_ok());
        let _ = std::fs::remove_dir_all(&racine);
    }

    #[test]
    fn copier_et_fermer_ne_ferme_qu_apres_la_copie_de_l_image_annotee() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let racine = dossier("copier-et-fermer");
        let fichier = ranger(&racine, 5, "Safari");
        let mut appli = Appli::new(
            &ctx,
            Some(fichier),
            Ok(racine.clone()),
            sans_configuration(),
        );
        annoter(&mut appli);
        const COPIER_ET_FERMER: (&str, usize) = (super::AUTRES_SORTIES, 1);
        let copie = |appli: &mut Appli, (cle, index)| {
            let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
                appli.appliquer(ui.ctx(), vec![Evenement::Clic { cle, index }]);
            });
            sortie.textures_delta.clear();
            sortie
                .platform_output
                .commands
                .into_iter()
                .find_map(|c| match c {
                    egui::OutputCommand::CopyImage(image) => Some(image),
                    _ => None,
                })
        };
        let image = copie(&mut appli, (super::COPIER, 0)).expect("l'image annotée");
        assert!(!appli.fermer);
        super::COPIE_REFUSEE.set(true);
        let refusee = copie(&mut appli, COPIER_ET_FERMER);
        super::COPIE_REFUSEE.set(false);
        assert!(refusee.is_none() && !appli.fermer);
        assert_eq!(copie(&mut appli, COPIER_ET_FERMER), Some(image));
        assert!(appli.fermer && appli.en_attente.is_none());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// En partir sans l'avoir enregistrée copie son image annotée, sans rien demander ni
    /// rien écrire ; si elle est déjà copiée telle quelle, rien ne se recopie.
    #[test]
    fn partir_de_la_capture_du_presse_papiers_copie_l_image_annotee() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let racine = dossier("volante-copiee");
        let mut appli = Appli::new(&ctx, None, Ok(racine.clone()), sans_configuration());

        // Telle qu'elle a été copiée : on part sans rien faire.
        appli.ouvrir_la_volante(volante());
        appli.demander_la_fermeture();
        assert!(appli.en_attente.is_none() && appli.fermer);

        appli.fermer = false;
        appli.ouvrir_la_volante(volante());
        annoter(&mut appli);
        appli.demander_la_fermeture();
        assert!(matches!(appli.en_attente, Some(EnAttente::Fermer)));
        assert_eq!(repondre(&mut appli, &ctx), 1, "l'image annotée est copiée");
        assert!(appli.fermer && appli.en_attente.is_none());
        // Sans configuration lisible, la copie part sans filigrane, et le dit.
        let dit = &appli.message.as_ref().unwrap().texte;
        assert!(dit.starts_with(tr().editeur.image_annotee_copiee), "{dit}");
        assert!(fichiers_sous(&racine).is_empty(), "rien n'est écrit");

        // Copiée à la main, elle ne se recopie pas en partant.
        appli.fermer = false;
        appli.ouvrir_la_volante(volante());
        annoter(&mut appli);
        let mut copiee = false;
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            copiee = appli.copier(ui.ctx())
        });
        sortie.textures_delta.clear();
        assert!(copiee);
        appli.demander_la_fermeture();
        assert!(appli.en_attente.is_none() && appli.fermer);
    }

    /// La garde : une copie refusée en partant ne laisse pas partir l'annotation en silence —
    /// la question d'enregistrer se pose, et l'échec se dit.
    #[test]
    fn une_copie_refusee_pose_la_question_d_enregistrer() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut appli = Appli::new(
            &ctx,
            None,
            Ok(dossier("volante-refusee")),
            sans_configuration(),
        );
        appli.ouvrir_la_volante(volante());
        annoter(&mut appli);
        appli.demander_la_fermeture();
        super::COPIE_REFUSEE.set(true);
        let copiees = repondre(&mut appli, &ctx);
        super::COPIE_REFUSEE.set(false);
        assert_eq!(copiees, 0);
        assert!(!appli.fermer, "elle reste ouverte");
        assert!(appli.attend_une_reponse(), "la question se pose");
        let dit = appli.message.as_ref().unwrap();
        assert!(
            dit.erreur && dit.texte.contains("presse-papiers occupé"),
            "{}",
            dit.texte
        );
        // La question reste posée aux passes suivantes, sans recopier.
        assert_eq!(repondre(&mut appli, &ctx), 0);
        assert!(appli.attend_une_reponse());
    }

    // --- Les dialogues de fichiers (A-23) ---------------------------------------------------

    use super::{Place, Source, dialogues};

    /// Une passe du dialogue de fichiers.
    fn passe_du_dialogue(appli: &mut Appli, ctx: &egui::Context) {
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            appli.suivre_le_dialogue(ui.ctx())
        });
        sortie.textures_delta.clear();
    }

    /// L'éditeur, sur une image collée et annotée : l'enregistrer demande où.
    pub(super) fn collee(ctx: &egui::Context, nom: &str) -> (Appli, PathBuf) {
        apparence::installer(ctx);
        let racine = dossier(nom);
        std::fs::create_dir_all(&racine).unwrap();
        let mut appli = Appli::new(ctx, None, Ok(racine.clone()), sans_configuration());
        let image = ImageRvba::new(8, 6, vec![200; 8 * 6 * 4]).unwrap();
        appli.ouvrir(Source::Image(image));
        annoter(&mut appli);
        (appli, racine)
    }

    /// La garde : pendant que le dialogue est ouvert, la bibliothèque ou une carte peut
    /// demander une autre capture. La réponse vaut pour celle qui l'a demandé ; l'autre
    /// s'ouvre ensuite, et n'est ni perdue, ni écrite à la place de la première.
    #[test]
    fn la_reponse_au_dialogue_vaut_pour_la_capture_qui_l_a_demande() {
        let ctx = egui::Context::default();
        let (mut appli, racine) = collee(&ctx, "dialogue-autre-capture");
        let safari = ranger(&racine, 7, "Safari");
        let avant = std::fs::read(&safari).unwrap();
        assert!(!appli.enregistrer());
        passe_du_dialogue(&mut appli, &ctx);
        assert_eq!(
            dialogues::essai::ouverts(),
            [(dialogues::Genre::Enregistrer, Place::Fenetre)]
        );

        appli.ouvrir_fichier(&safari);
        assert!(appli.en_attente.is_none() && ouverte(&appli).is_none());

        dialogues::essai::repondre(Some(&racine.join("collee.png")));
        passe_du_dialogue(&mut appli, &ctx);
        let ecrit = crate::fichiers::ouvrir(&racine.join("collee.json")).unwrap();
        assert_eq!(ecrit.document.annotations.len(), 1);
        assert_eq!(ecrit.origine.image().largeur(), 8, "l'image collée");
        assert_eq!(std::fs::read(&safari).unwrap(), avant);
        assert_eq!(
            ouverte(&appli),
            Some(safari.as_path()),
            "elle s'ouvre après"
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// « Enregistrer » avant de fermer, sur une image collée : l'éditeur ne se ferme qu'une
    /// fois l'image écrite, et *Quitter* l'attend. Annuler le dialogue annule la fermeture,
    /// sans rien perdre.
    #[test]
    fn fermer_attend_que_l_image_soit_enregistree() {
        let ctx = egui::Context::default();
        let (mut appli, racine) = collee(&ctx, "dialogue-fermer");
        for choisi in [None, Some(racine.join("collee.png"))] {
            appli.demander_la_fermeture();
            let en_attente = appli.en_attente.take();
            assert!(!appli.enregistrer_puis(en_attente));
            passe_du_dialogue(&mut appli, &ctx);
            assert!(!appli.fermer);
            assert!(appli.attend_une_reponse(), "« Quitter » attend la réponse");
            dialogues::essai::repondre(choisi.as_deref());
            passe_du_dialogue(&mut appli, &ctx);
            assert_eq!(appli.fermer, choisi.is_some());
            assert_eq!(appli.est_modifie(), choisi.is_none());
            assert!(!appli.attend_une_reponse());
        }
        assert!(racine.join("collee.json").exists());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Une prise faite pour Mesurer, de `cote` pixels de large.
    fn mesuree(cote: u32) -> Source {
        let image = ImageRvba::new(cote, 60, vec![180; (cote * 60 * 4) as usize]).unwrap();
        let quand = Horodatage::new(2026, 12, 8, 15, 2, 0).unwrap();
        let provenance = Provenance {
            date: "2026-12-08T15:02:00+01:00".into(),
            application: None,
            fenetre: None,
        };
        let v = crate::volante::Volante::nouvelle(&image, quand, provenance, |_| None).unwrap();
        Source::Mesures(Box::new(crate::actualisation::Prise::de(v, None)))
    }
    fn largeur(appli: &Appli) -> u32 {
        appli
            .capture
            .as_ref()
            .unwrap()
            .ouvert
            .origine
            .image()
            .largeur()
    }

    /// Une prise mesurée sans rien y ajouter ne demande pas d'enregistrer des annotations :
    /// il n'y en a pas. Une cote conservée, elle, se demande.
    #[test]
    fn une_prise_mesuree_ne_demande_rien_sans_annotation() {
        let ctx = egui::Context::default();
        let mut appli = Appli::new(&ctx, None, Ok(dossier("mesuree")), sans_configuration());
        appli.ouvrir(mesuree(90));
        assert!(appli.mesures.take().is_some(), "Mesurer s'ouvre dessus");
        appli.ouvrir(mesuree(91));
        assert!(appli.en_attente.is_none(), "rien n'est à perdre");
        assert_eq!(largeur(&appli), 91);
        annoter(&mut appli);
        appli.ouvrir(mesuree(92));
        assert!(matches!(appli.en_attente, Some(EnAttente::Ouvrir(_))));
        assert_eq!(largeur(&appli), 91);
    }

    /// La garde : « Enregistrer », puis le dialogue annulé, et la nouvelle prise, qui n'existe
    /// qu'en mémoire, attend toujours une réponse. Elle se perdait sans un mot. Un fichier,
    /// lui, est encore sur le disque : la demande de l'ouvrir s'arrête là.
    #[test]
    fn un_dialogue_annule_ne_perd_pas_la_nouvelle_prise() {
        let ctx = egui::Context::default();
        let (mut appli, racine) = collee(&ctx, "dialogue-prise-gardee");
        let safari = ranger(&racine, 7, "Safari");
        let essai = |appli: &mut Appli, source, choisi: Option<&Path>| {
            appli.ouvrir(source);
            let en_attente = appli.en_attente.take();
            assert!(en_attente.is_some(), "la question se pose");
            assert!(!appli.enregistrer_puis(en_attente));
            passe_du_dialogue(appli, &ctx);
            dialogues::essai::repondre(choisi);
            passe_du_dialogue(appli, &ctx);
            repondre(appli, &ctx);
        };
        essai(&mut appli, Source::Fichier(safari), None);
        assert!(appli.en_attente.is_none() && largeur(&appli) == 8);
        essai(&mut appli, mesuree(90), None);
        let Some(EnAttente::Ouvrir(Source::Mesures(_))) = &appli.en_attente else {
            panic!("la prise est perdue");
        };
        assert_eq!(largeur(&appli), 8, "l'image collée reste ouverte");
        // Un endroit où rien ne s'écrit : la prise attend encore.
        std::fs::write(racine.join("fichier"), "").unwrap();
        let en_attente = appli.en_attente.take();
        assert!(!appli.enregistrer_puis(en_attente));
        passe_du_dialogue(&mut appli, &ctx);
        dialogues::essai::repondre(Some(&racine.join("fichier/collee.png")));
        passe_du_dialogue(&mut appli, &ctx);
        repondre(&mut appli, &ctx);
        assert!(matches!(appli.en_attente, Some(EnAttente::Ouvrir(_))));
        // Enregistrée pour de bon, l'image collée laisse la place.
        let en_attente = appli.en_attente.take();
        assert!(!appli.enregistrer_puis(en_attente));
        passe_du_dialogue(&mut appli, &ctx);
        dialogues::essai::repondre(Some(&racine.join("collee.png")));
        passe_du_dialogue(&mut appli, &ctx);
        assert!(racine.join("collee.json").exists());
        assert_eq!(largeur(&appli), 90);
        assert!(appli.en_attente.is_none());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// *Quitter*, depuis l'icône, pendant qu'un export choisit où s'écrire : l'export
    /// s'écrit, puis la fermeture reprend — et demande d'enregistrer.
    #[test]
    fn quitter_attend_la_fin_du_dialogue() {
        let ctx = egui::Context::default();
        let (mut appli, racine) = collee(&ctx, "dialogue-quitter");
        appli.exporter();
        passe_du_dialogue(&mut appli, &ctx);
        appli.demander_la_fermeture();
        assert!(appli.en_attente.is_none() && !appli.fermer);
        assert!(appli.attend_une_reponse());
        dialogues::essai::repondre(Some(&racine.join("export.png")));
        passe_du_dialogue(&mut appli, &ctx);
        assert!(racine.join("export.png").exists());
        assert!(matches!(appli.en_attente, Some(EnAttente::Fermer)));
        let _ = std::fs::remove_dir_all(&racine);
    }

    // --- Accoler une capture déposée (issue #37, ADR 0036) ---------------------------------

    /// Près d'un bord de l'image, le dépôt s'y accole ; au cœur de l'image, ou hors de la
    /// toile, il ouvre. Au-dehors de l'image, c'est le bord franchi qui compte.
    #[test]
    fn le_bord_le_plus_proche_prend_l_image_deposee() {
        use super::cote_du_depot;
        use ccraft_coeur::Cote;
        use egui::{Rect, pos2};

        let toile = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
        let image = Rect::from_min_max(pos2(200.0, 100.0), pos2(800.0, 500.0));
        // La bande vaut 100 points : le quart du petit côté, 400.
        assert_eq!(cote_du_depot(pos2(500.0, 300.0), image, toile), None);
        assert_eq!(
            cote_du_depot(pos2(500.0, 199.0), image, toile),
            Some(Cote::Haut)
        );
        assert_eq!(cote_du_depot(pos2(500.0, 201.0), image, toile), None);
        assert_eq!(
            cote_du_depot(pos2(790.0, 300.0), image, toile),
            Some(Cote::Droite)
        );
        assert_eq!(
            cote_du_depot(pos2(500.0, 450.0), image, toile),
            Some(Cote::Bas)
        );
        assert_eq!(
            cote_du_depot(pos2(250.0, 300.0), image, toile),
            Some(Cote::Gauche)
        );
        // Au-dehors : le bord franchi, même loin.
        assert_eq!(
            cote_du_depot(pos2(500.0, 790.0), image, toile),
            Some(Cote::Bas)
        );
        assert_eq!(
            cote_du_depot(pos2(20.0, 300.0), image, toile),
            Some(Cote::Gauche)
        );
        assert_eq!(
            cote_du_depot(pos2(990.0, 120.0), image, toile),
            Some(Cote::Droite)
        );
        // Hors de la toile : sur le tiroir ou la barre, le dépôt ouvre.
        assert_eq!(cote_du_depot(pos2(1010.0, 300.0), image, toile), None);
        // Une image minuscule n'a plus de cœur : tout dépôt s'y accole.
        let petite = Rect::from_min_size(pos2(490.0, 390.0), egui::vec2(30.0, 20.0));
        assert!(cote_du_depot(petite.center(), petite, toile).is_some());
        // Une grande image : la bande ne dépasse pas 120 points.
        let grande = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
        assert_eq!(cote_du_depot(pos2(500.0, 125.0), grande, toile), None);
        assert_eq!(
            cote_du_depot(pos2(500.0, 115.0), grande, toile),
            Some(Cote::Haut)
        );
    }

    /// La bande du bord choisi se voit toujours : au-dehors s'il y a la place, en dedans
    /// quand la capture remplit la toile.
    #[test]
    fn la_bande_du_bord_choisi_se_voit_toujours() {
        use super::bande_du_cote;
        use ccraft_coeur::Cote;
        use egui::{Rect, pos2};

        let toile = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
        let image = Rect::from_min_max(pos2(200.0, 100.0), pos2(800.0, 500.0));
        let bas = bande_du_cote(image, Cote::Bas, toile);
        assert_eq!((bas.top(), bas.height()), (500.0, 160.0));
        let haut = bande_du_cote(image, Cote::Haut, toile);
        assert_eq!((haut.bottom(), haut.height()), (100.0, 94.0));
        let pleine = Rect::from_min_max(pos2(10.0, 10.0), pos2(990.0, 790.0));
        for cote in Cote::TOUS {
            let bande = bande_du_cote(pleine, cote, toile);
            assert!(
                bande.width() >= 40.0 && bande.height() >= 40.0,
                "{cote:?} : {bande:?}"
            );
            assert!(pleine.contains_rect(bande), "{cote:?} : {bande:?}");
        }
    }

    /// Une capture accolée s'annule par Annuler : l'image d'origine de la capture ouverte
    /// revient avec le document, et ce qui s'enregistre ensuite est cohérent. Un assemblage
    /// impossible est refusé sans rien changer.
    #[test]
    fn annuler_rend_l_image_d_avant_l_assemblage() {
        use ccraft_coeur::Cote;

        let racine = dossier("accoler");
        let safari = ranger(&racine, 5, "Safari");
        let teams = ranger(&racine, 6, "Microsoft Teams");
        let ctx = egui::Context::default();
        let mut appli = Appli::new(
            &ctx,
            Some(safari.clone()),
            Ok(racine.clone()),
            sans_configuration(),
        );
        let origine = |appli: &Appli| {
            let c = appli.capture.as_ref().unwrap();
            assert_eq!(
                c.ouvert.document.origine,
                c.edition.document().origine,
                "l'image en mémoire est celle du document"
            );
            let o = &c.edition.document().origine;
            (o.largeur, o.hauteur)
        };
        assert_eq!(origine(&appli), (40, 30));

        assert!(!appli.accoler(&racine.join("absente.png"), Cote::Bas));
        assert_eq!(origine(&appli), (40, 30));
        assert!(!appli.est_modifie());
        assert!(appli.message.as_ref().unwrap().erreur);

        annoter(&mut appli);
        assert!(appli.accoler(&teams, Cote::Bas));
        assert_eq!(origine(&appli), (40, 60));
        // L'image a changé : la toile la montre entière, même zoomée avant (issue #56).
        assert_eq!(
            appli.capture.as_ref().unwrap().commandes,
            vec![super::Commande::Ajuster]
        );
        assert_eq!(
            appli
                .capture
                .as_ref()
                .unwrap()
                .edition
                .document()
                .annotations
                .len(),
            1
        );
        assert!(appli.enregistrer());
        appli.annuler();
        assert_eq!(origine(&appli), (40, 30));
        assert!(appli.enregistrer());
        appli.retablir();
        assert_eq!(origine(&appli), (40, 60));
        assert!(appli.enregistrer());
        let rouvert = crate::fichiers::ouvrir(&safari).unwrap();
        assert_eq!(
            (
                rouvert.document.origine.largeur,
                rouvert.document.origine.hauteur
            ),
            (40, 60)
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Un clic dans le tiroir ouvre une capture par le même chemin qu'« Ouvrir » : des
    /// annotations non enregistrées font d'abord poser la question, au lieu d'être perdues
    /// sans un mot. Un clic sur la capture déjà ouverte, lui, ne demande rien.
    #[test]
    fn un_clic_dans_le_tiroir_n_ecrase_pas_ce_qui_n_est_pas_enregistre() {
        let racine = dossier("clic-du-tiroir");
        let safari = ranger(&racine, 2, "Safari");
        let teams = ranger(&racine, 3, "Microsoft Teams");
        let ctx = egui::Context::default();
        let mut appli = Appli::new(
            &ctx,
            Some(safari.clone()),
            Ok(racine.clone()),
            sans_configuration(),
        );
        assert_eq!(ouverte(&appli), Some(safari.as_path()));

        // Sans modification, elle s'ouvre aussitôt.
        appli.repondre_au_tiroir(vec![Requete::Annoter(teams.clone())]);
        assert_eq!(ouverte(&appli), Some(teams.as_path()));
        assert!(appli.en_attente.is_none());

        annoter(&mut appli);
        appli.repondre_au_tiroir(vec![Requete::Annoter(teams.clone())]);
        assert!(
            appli.en_attente.is_none(),
            "la même capture : rien à demander"
        );
        appli.repondre_au_tiroir(vec![Requete::Annoter(safari.clone())]);
        assert!(matches!(appli.en_attente, Some(EnAttente::Ouvrir(_))));
        assert_eq!(ouverte(&appli), Some(teams.as_path()));
        assert!(appli.est_modifie());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Ce que l'éditeur enregistre dans la bibliothèque, son tiroir le montre aussitôt : il
    /// relit le disque, et l'aperçu de la capture suit — sans attendre que la fenêtre
    /// reprenne la main.
    #[test]
    fn le_tiroir_relit_ce_que_l_editeur_enregistre() {
        let racine = dossier("enregistrer-relit");
        let safari = ranger(&racine, 4, "Safari");
        let ctx = egui::Context::default();
        let mut appli = Appli::new(
            &ctx,
            Some(safari.clone()),
            Ok(racine.clone()),
            sans_configuration(),
        );
        let annotations = |appli: &mut Appli| {
            let tiroir = appli.tiroir.as_mut().unwrap();
            tiroir.attendre_la_lecture();
            tiroir
                .fiches()
                .iter()
                .find(|f| f.visible == safari)
                .map(|f| f.annotations)
        };
        assert_eq!(annotations(&mut appli), Some(0));

        annoter(&mut appli);
        assert!(appli.enregistrer());
        assert_eq!(appli.visible_reecrite(), Some(safari.clone()));
        assert_eq!(annotations(&mut appli), Some(1));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// L'état des articles du groupe `cle`, dans les menus de la barre.
    fn articles(appli: &Appli, cle: &str) -> Option<Vec<bool>> {
        appli
            .reglages_de_la_barre()
            .iter()
            .flat_map(|e| match e {
                Element::Menu(menu) => menu.sections.clone(),
                _ => Vec::new(),
            })
            .find_map(|s| match s.reglage {
                Reglage::Groupe(g) if g.cle == cle => {
                    Some(g.articles.iter().map(|a| a.actif).collect())
                }
                _ => None,
            })
    }

    /// Le style se choisit dans la barre de l'outil, s'applique à ce qui est choisi, et reste
    /// choisi pour les suivants (issue #43).
    #[test]
    fn les_styles_de_la_barre_restent_choisis_pour_les_suivants() {
        let racine = dossier("styles-de-la-barre");
        let safari = ranger(&racine, 5, "Safari");
        let ctx = egui::Context::default();
        let mut appli = Appli::new(&ctx, Some(safari), Ok(racine.clone()), sans_configuration());
        let clic = |appli: &mut Appli, cle: &'static str, index: usize| {
            appli.appliquer(&ctx, vec![Evenement::Clic { cle, index }]);
        };
        let tracer = |appli: &mut Appli, y: f32| {
            let reglages = appli.reglages.clone();
            let edition = &mut appli.capture.as_mut().unwrap().edition;
            edition.appuyer(Outil::Fleche, Point::new(4.0, y), 1.0, &reglages);
            edition.glisser(Point::new(40.0, y));
            assert!(edition.relacher(&reglages));
        };
        let derniere = |appli: &Appli| {
            appli
                .capture
                .as_ref()
                .unwrap()
                .edition
                .document()
                .annotations
                .last()
                .cloned()
                .unwrap()
        };

        let nombre = |appli: &Appli| {
            let edition = &appli.capture.as_ref().unwrap().edition;
            edition.document().annotations.len()
        };
        let choisir = |appli: &mut Appli, i: Option<usize>| {
            appli.capture.as_mut().unwrap().edition.selectionner(i);
        };
        let annotation = |appli: &Appli, i: usize| {
            appli
                .capture
                .as_ref()
                .unwrap()
                .edition
                .document()
                .annotations[i]
                .clone()
        };
        let fleche = |appli: &Appli, i: usize| match &appli
            .capture
            .as_ref()
            .unwrap()
            .edition
            .document()
            .annotations[i]
        {
            Annotation::Fleche { milieu, double, .. } => (milieu.is_some(), *double),
            autre => panic!("pas une flèche : {autre:?}"),
        };

        appli.outil = Outil::Fleche;
        assert_eq!(articles(&appli, FLECHE), Some(vec![false, false]));
        tracer(&mut appli, 10.0);
        let droite = nombre(&appli) - 1;
        clic(&mut appli, FLECHE, 0);
        assert_eq!(articles(&appli, FLECHE), Some(vec![true, false]));
        tracer(&mut appli, 30.0);
        tracer(&mut appli, 50.0);
        assert_eq!(fleche(&appli, nombre(&appli) - 1), (true, false));

        // Choisie, une flèche droite se montre droite, quels que soient les réglages ; la
        // bascule la courbe.
        appli.outil = Outil::Selection;
        choisir(&mut appli, Some(droite));
        assert_eq!(articles(&appli, FLECHE), Some(vec![false, false]));
        clic(&mut appli, FLECHE, 0);
        assert_eq!(fleche(&appli, droite), (true, false));
        assert_eq!(articles(&appli, FLECHE), Some(vec![true, false]));
        // La dernière, choisie, reçoit la double pointe ; la suivante aussi.
        let derniere_posee = nombre(&appli) - 1;
        choisir(&mut appli, Some(derniere_posee));
        clic(&mut appli, FLECHE, 1);
        assert_eq!(fleche(&appli, derniere_posee), (true, true));
        choisir(&mut appli, None);
        appli.outil = Outil::Fleche;
        assert_eq!(articles(&appli, FLECHE), Some(vec![true, true]));
        tracer(&mut appli, 70.0);
        assert_eq!(fleche(&appli, nombre(&appli) - 1), (true, true));
        // Courbe à double pointe classique : aucun style du menu n'est celui-là.
        assert_eq!(
            articles(&appli, super::STYLE_DE_FLECHE),
            Some(vec![false; 5])
        );
        // Chaque style (issue #75) donne d'un geste profil, courbure et double pointe, sur
        // l'outil, puis sur une flèche déjà tracée, et s'y montre seul choisi.
        let seul = |index: usize| (0..5).map(|i| i == index).collect::<Vec<_>>();
        for (index, style) in super::STYLES_DE_FLECHE.into_iter().enumerate() {
            clic(&mut appli, super::STYLE_DE_FLECHE, index);
            assert_eq!(articles(&appli, super::STYLE_DE_FLECHE), Some(seul(index)));
            assert_eq!(
                articles(&appli, FLECHE),
                Some(vec![style.courbe, style.double])
            );
            tracer(&mut appli, 80.0);
            assert!(style.est_celui_de(&derniere(&appli)), "{style:?}");
            choisir(&mut appli, Some(droite));
            clic(&mut appli, super::STYLE_DE_FLECHE, index);
            assert!(style.est_celui_de(&annotation(&appli, droite)), "{style:?}");
            assert_eq!(articles(&appli, super::STYLE_DE_FLECHE), Some(seul(index)));
            choisir(&mut appli, None);
        }
        // Un style posé sur une flèche s'annule d'un seul geste : son profil, sa courbure et
        // sa double pointe reviennent ensemble.
        choisir(&mut appli, Some(droite));
        let avant = annotation(&appli, droite);
        clic(&mut appli, super::STYLE_DE_FLECHE, 1);
        assert_ne!(annotation(&appli, droite), avant);
        assert!(appli.capture.as_mut().unwrap().edition.annuler());
        assert_eq!(annotation(&appli, droite), avant);
        choisir(&mut appli, None);
        // Une autre sorte d'outil n'a pas ces bascules.
        appli.outil = Outil::Ligne;
        assert_eq!(articles(&appli, FLECHE), None);

        // Le texte : le style choisi se montre, et vaut pour le suivant.
        appli.outil = Outil::Texte;
        assert_eq!(
            articles(&appli, STYLE_DE_TEXTE),
            Some(vec![true, false, false, false])
        );
        clic(&mut appli, STYLE_DE_TEXTE, 2);
        assert_eq!(
            articles(&appli, STYLE_DE_TEXTE),
            Some(vec![false, false, true, false])
        );
        let reglages = appli.reglages.clone();
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.commencer_texte(Point::new(10.0, 10.0), &reglages, 1.0);
        edition.texte_en_cours_mut().unwrap().contenu = "Ok".into();
        assert_eq!(edition.valider_texte(), Ok(true));
        assert!(matches!(
            derniere(&appli),
            Annotation::Texte { fond: Some(_), .. }
        ));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le panneau tient déplié dans la fenêtre la plus étroite, chargé de tout ce qu'il peut
    /// porter — une étape choisie : thème, couleur, style, taille, disposition, corbeille —, sous
    /// chaque allure. L'allure se fixe au démarrage : l'essai se relance donc lui-même, une fois
    /// par système.
    #[test]
    fn la_barre_tient_dans_la_fenetre_la_plus_etroite() {
        const VARIABLE: &str = "CAPTURE_CRAFT_ESSAI_DE_LA_BARRE";
        if std::env::var_os(VARIABLE).is_some() {
            let la_plus_etroite = apparence::mesures().largeur_min_editeur;
            let libre = barre_la_plus_chargee(la_plus_etroite);
            println!("place libre : {libre}");
            assert!(libre >= 0.0, "la barre déborde ou se replie ({libre})");
            return;
        }
        for systeme in ["macos", "windows", "linux"] {
            let sortie = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "appli::tests::la_barre_tient_dans_la_fenetre_la_plus_etroite",
                    "--nocapture",
                ])
                .env(VARIABLE, "1")
                .env("CAPTURE_CRAFT_SYSTEME", systeme)
                .output()
                .unwrap();
            let texte = format!(
                "{}{}",
                String::from_utf8_lossy(&sortie.stdout),
                String::from_utf8_lossy(&sortie.stderr)
            );
            assert!(
                sortie.status.success() && texte.contains("place libre"),
                "sous l'allure {systeme} :\n{texte}"
            );
        }
    }

    /// Ce que la barre de l'éditeur laisse libre dans une fenêtre de `largeur`, sous l'allure en
    /// vigueur. Négatif : ses outils se sont repliés. Une étape est choisie, et le tiroir ouvert :
    /// les réglages, les plus nombreux, tiennent dans la toile.
    fn barre_la_plus_chargee(largeur: f32) -> f32 {
        let racine = dossier("barre-la-plus-chargee");
        let safari = ranger(&racine, 5, "Safari");
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut appli = Appli::new(&ctx, Some(safari), Ok(racine.clone()), sans_configuration());
        let reglages = appli.reglages.clone();
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.poser_etape(Point::new(10.0, 10.0), &reglages);
        edition.selectionner(Some(0));
        appli.outil = Outil::Selection;
        let mut dessinee = None;
        let mut menus = 0;
        let mut sans_nom = 0.0;
        // Trois passes : la première découvre les textes, la deuxième la place, et la barre
        // se replie ou se déplie dans la même. La barre se décrit dans la passe, comme dans
        // l'application : sous macOS, écrire un raccourci demande aux polices si elles ont
        // ⌘, et elles n'existent qu'une fois la première passe commencée.
        for _ in 0..3 {
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(largeur, chrome::HAUTEUR_DE_TETE),
                )),
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                let barre = appli.barre(ui.ctx());
                menus = barre
                    .reglages
                    .iter()
                    .filter(|e| matches!(e, Element::Menu(_)))
                    .count();
                dessinee = Some(chrome::dessiner_la_barre(ui, &barre));
                sans_nom = chrome::largeur_de_la_barre(ui.ctx(), &barre, chrome::Forme::SansNom);
                let toile = largeur - super::LARGEUR_DU_TIROIR - 2.0 * flottant::MARGE;
                let bornes = egui::Rangef::new(0.0, toile);
                let centre = bornes.center();
                let cadre =
                    chrome::place_des_reglages(ui.ctx(), &barre.reglages, bornes, centre, 0.0)
                        .cadre;
                assert!(cadre.width() <= toile, "les réglages débordent : {cadre:?}");
            });
            sortie.textures_delta.clear();
        }
        let _ = std::fs::remove_dir_all(&racine);
        assert_eq!(
            menus, 5,
            "la barre n'a pas les cinq menus d'une étape choisie : thème, couleur, style, \
             taille, disposition"
        );
        let dessinee = dessinee.unwrap();
        if dessinee.forme == chrome::Forme::Repliee {
            println!("repliée : il lui faut {sans_nom} points");
            return -1.0;
        }
        largeur - dessinee.cadre.width()
    }

    /// Le bouton du tiroir demande la fenêtre de la bibliothèque à la chaîne, une fois.
    #[test]
    fn le_tiroir_demande_la_fenetre_de_la_bibliotheque() {
        let racine = dossier("fenetre-demandee");
        let mut appli = Appli::new(
            &egui::Context::default(),
            None,
            Ok(racine.clone()),
            sans_configuration(),
        );
        assert!(!appli.bibliotheque_demandee());
        appli.repondre_au_tiroir(vec![Requete::Fenetre]);
        assert!(appli.bibliotheque_demandee());
        assert!(!appli.bibliotheque_demandee());
        let _ = std::fs::remove_dir_all(&racine);
    }

    // --- Le style de chaque outil, les thèmes (issue #64, ADR 0046) ----------------------

    use super::{
        CLES_DU_STYLE, COULEUR, GESTES_DU_THEME, MENU_COULEUR, MENU_STYLE, MENU_TAILLE, MOTIF,
        NUMERO, OMBRE, OUTILS, TAILLE, THEMES, ZONE,
    };
    use crate::chrome::Menu;
    use crate::langue::tr;
    use crate::modele::{Motif, Taille, palette};
    use ccraft_coeur::{Configuration, MotifDeMasque, Theme};

    fn cliquer(appli: &mut Appli, cle: &'static str, index: usize) {
        appli.appliquer(
            &egui::Context::default(),
            vec![Evenement::Clic { cle, index }],
        );
    }

    /// Prend l'outil, comme d'un clic dans la palette.
    fn prendre(appli: &mut Appli, outil: Outil) {
        let rang = Outil::TOUS.iter().position(|&o| o == outil).unwrap();
        cliquer(appli, OUTILS, rang);
    }

    /// Trace avec `outil`, aux réglages de l'éditeur ; rend le rang de ce qui est posé.
    fn tracer(appli: &mut Appli, outil: Outil, de: (f32, f32), vers: (f32, f32)) -> usize {
        let reglages = appli.reglages.clone();
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.appuyer(outil, Point::new(de.0, de.1), 1.0, &reglages);
        edition.glisser(Point::new(vers.0, vers.1));
        assert!(edition.relacher(&reglages));
        edition.document().annotations.len() - 1
    }

    fn annotation(appli: &Appli, rang: usize) -> Annotation {
        appli
            .capture
            .as_ref()
            .unwrap()
            .edition
            .document()
            .annotations[rang]
            .clone()
    }

    fn choisir(appli: &mut Appli, rangs: &[usize]) {
        prendre(appli, Outil::Selection);
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.selectionner(None);
        for &rang in rangs {
            edition.basculer_dans_la_selection(rang);
        }
    }

    fn couleur_de(a: &Annotation) -> Couleur {
        match a {
            Annotation::Fleche { trace, .. } => trace.couleur,
            Annotation::Rectangle { trace: Some(t), .. } => t.couleur,
            autre => panic!("ni flèche ni rectangle : {autre:?}"),
        }
    }

    /// Les lignes d'une liste du menu : (nom, coché, permis).
    fn liste(menu: &Menu, cle: &str) -> Vec<(String, bool, bool)> {
        menu.sections
            .iter()
            .find_map(|s| match &s.reglage {
                Reglage::Liste(g) if g.cle == cle => Some(
                    g.articles
                        .iter()
                        .map(|a| (a.nom.clone(), a.actif, a.permis))
                        .collect(),
                ),
                _ => None,
            })
            .unwrap()
    }

    fn editeur(nom: &str, configuration: Partage) -> (Appli, PathBuf) {
        let racine = dossier(nom);
        let safari = ranger(&racine, 5, "Safari");
        let appli = Appli::new(
            &egui::Context::default(),
            Some(safari),
            Ok(racine.clone()),
            configuration,
        );
        (appli, racine)
    }

    /// Le masquage assisté pose ses masques au style de l'outil masque, son grain, et non à
    /// celui de l'outil en main : son panneau reste ouvert d'un outil à l'autre (issue #62).
    #[test]
    fn le_masquage_assiste_pose_ses_masques_au_style_du_masque() {
        let (mut appli, racine) = editeur("masquage-au-style-du-masque", sans_configuration());
        prendre(&mut appli, Outil::Masque);
        cliquer(&mut appli, TAILLE, 2);
        prendre(&mut appli, Outil::Fleche);
        cliquer(&mut appli, TAILLE, 0);
        assert_eq!(appli.reglages.taille, Taille::Fine);
        let r = appli.reglages_du_masquage(Motif::Aplat);
        assert_eq!(
            (r.taille, r.motif),
            (Taille::Grande, Motif::Aplat),
            "le grain des masques vient de l'outil en main"
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Chaque outil garde son style : le bleu de la flèche ne va pas au rectangle, et revient
    /// avec la flèche. Sur une sélection, un réglage va au style de l'outil de chaque
    /// annotation choisie, et à lui seul.
    #[test]
    fn chaque_outil_garde_son_style_et_la_selection_le_donne_a_ses_outils() {
        let (mut appli, racine) = editeur("styles-par-outil", sans_configuration());
        let [rouge, _, _, vert, bleu, ..] = palette().map(|(_, c)| c);
        prendre(&mut appli, Outil::Fleche);
        cliquer(&mut appli, COULEUR, 4);
        prendre(&mut appli, Outil::Rectangle);
        assert_eq!(
            appli.reglages.couleur, rouge,
            "le bleu est allé au rectangle"
        );
        let rectangle = tracer(&mut appli, Outil::Rectangle, (2.0, 2.0), (20.0, 15.0));
        prendre(&mut appli, Outil::Fleche);
        assert_eq!(appli.reglages.couleur, bleu, "la flèche a perdu son bleu");
        let fleche = tracer(&mut appli, Outil::Fleche, (5.0, 25.0), (35.0, 25.0));

        // Le vert, sur le rectangle et la flèche choisis : à eux, et à leurs outils.
        choisir(&mut appli, &[rectangle, fleche]);
        cliquer(&mut appli, COULEUR, 3);
        assert_eq!(couleur_de(&annotation(&appli, rectangle)), vert);
        assert_eq!(couleur_de(&annotation(&appli, fleche)), vert);
        for (outil, attendue) in [
            (Outil::Rectangle, vert),
            (Outil::Fleche, vert),
            (Outil::Ellipse, rouge),
        ] {
            prendre(&mut appli, outil);
            assert_eq!(appli.reglages.couleur, attendue, "{outil:?}");
        }
        // La taille de la flèche seule choisie ne va pas au rectangle.
        choisir(&mut appli, &[fleche]);
        cliquer(&mut appli, TAILLE, 2);
        prendre(&mut appli, Outil::Rectangle);
        assert_eq!(appli.reglages.taille, Taille::Moyenne);
        prendre(&mut appli, Outil::Fleche);
        assert_eq!(appli.reglages.taille, Taille::Grande);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le dialogue « Nouveau thème… » se valide au clavier : un nom tapé, puis Entrée. Un nom
    /// pris ne se valide pas, et le champ garde la main pour qu'on le corrige.
    #[test]
    fn le_dialogue_du_nouveau_theme_se_valide_a_l_entree() {
        let fichier = dossier("dialogue-du-theme").join("configuration.json");
        let (mut appli, racine) = editeur(
            "dialogue-du-theme-editeur",
            Partage::depuis(Ok(fichier.clone())),
        );
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut passe = |appli: &mut Appli, events: Vec<egui::Event>| {
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                events,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| appli.dialogue_du_nouveau_theme(ui.ctx()));
            sortie.textures_delta.clear();
        };
        let touche = |key, pressed, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let taper =
            |appli: &mut Appli, passe: &mut dyn FnMut(&mut Appli, Vec<egui::Event>), nom: &str| {
                passe(
                    appli,
                    vec![
                        touche(egui::Key::A, true, egui::Modifiers::COMMAND),
                        touche(egui::Key::A, false, egui::Modifiers::COMMAND),
                        egui::Event::Text(nom.into()),
                    ],
                );
                passe(appli, Vec::new());
                passe(
                    appli,
                    vec![
                        touche(egui::Key::Enter, true, egui::Modifiers::NONE),
                        touche(egui::Key::Enter, false, egui::Modifiers::NONE),
                    ],
                );
                for _ in 0..2 {
                    passe(appli, Vec::new());
                }
            };
        cliquer(&mut appli, GESTES_DU_THEME, 1);
        for _ in 0..3 {
            passe(&mut appli, Vec::new());
        }
        taper(&mut appli, &mut passe, "Charte");
        assert_eq!(appli.nouveau_theme, None, "Entrée ne valide pas");
        assert_eq!(appli.theme.nom, "Charte");

        // Un nom pris : le dialogue reste, et le champ reprend la main.
        cliquer(&mut appli, GESTES_DU_THEME, 1);
        for _ in 0..3 {
            passe(&mut appli, Vec::new());
        }
        taper(&mut appli, &mut passe, "charte");
        assert_eq!(appli.nouveau_theme.as_deref(), Some("charte"));
        assert!(
            ctx.memory(|m| m.focused().is_some()),
            "le champ a perdu la main"
        );
        let _ = std::fs::remove_dir_all(racine);
        let _ = std::fs::remove_dir_all(fichier.parent().unwrap());
    }

    /// Un thème se crée des styles de l'éditeur et s'enregistre dans la configuration ;
    /// choisi, il donne son style à chaque outil et aux annotations choisies, sauf aux
    /// masques, en une seule étape de l'historique. Ce qu'on retouche ensuite s'y enregistre
    /// sur demande.
    #[test]
    fn les_styles_des_profils_survivent_a_la_relance() {
        let racine = dossier("profils-reglages");
        let fichier = racine.join("configuration.json");
        let (mut appli, docs) = editeur("profil-essai", Partage::depuis(Ok(fichier.clone())));
        let [rouge, _, _, _, bleu, ..] = palette().map(|(_, c)| c);
        appli.activer_le_profil(0);
        appli.choisir_outil(Outil::Fleche);
        cliquer(&mut appli, COULEUR, 0);
        cliquer(&mut appli, super::STYLE_DE_FLECHE, 3);
        assert!(appli.reglages.courbe);
        appli.activer_le_profil(1);
        cliquer(&mut appli, COULEUR, 4);
        assert!(!appli.reglages.courbe);
        drop(appli);
        let (mut appli, docs2) = editeur("profil-relance", Partage::depuis(Ok(fichier)));
        assert_eq!(appli.profils.actif, 1);
        assert_eq!(
            (appli.reglages.couleur, appli.reglages.courbe),
            (bleu, false)
        );
        appli.activer_le_profil(0);
        assert_eq!(
            (appli.reglages.couleur, appli.reglages.courbe),
            (rouge, true)
        );
        cliquer(&mut appli, OUTILS, 1);
        assert_eq!(appli.outil, Outil::Rectangle);
        for dossier in [racine, docs, docs2] {
            let _ = std::fs::remove_dir_all(dossier);
        }
    }

    #[test]
    fn un_theme_se_cree_se_choisit_et_s_enregistre() {
        let racine_de_la_configuration = dossier("themes-configuration");
        let fichier = racine_de_la_configuration.join("configuration.json");
        let configuration = Partage::depuis(Ok(fichier.clone()));
        let (mut appli, racine) = editeur("themes-de-l-editeur", configuration);
        let relue = || Configuration::lire(&std::fs::read_to_string(&fichier).unwrap()).unwrap();
        let [rouge, _, _, vert, bleu, ..] = palette().map(|(_, c)| c);
        assert_eq!(appli.theme, Theme::capture_craft());

        // La charte : une flèche bleue ombrée, des masques pixelisés au grain fin — qu'un
        // masque posé, plus fort, ne doit pas prendre.
        prendre(&mut appli, Outil::Fleche);
        cliquer(&mut appli, COULEUR, 4);
        cliquer(&mut appli, OMBRE, 0);
        prendre(&mut appli, Outil::Masque);
        cliquer(&mut appli, MOTIF, 2);
        cliquer(&mut appli, TAILLE, 0);
        cliquer(&mut appli, GESTES_DU_THEME, 1);
        assert_eq!(
            appli.nouveau_theme,
            Some((tr().themes.nom_propose)(1)),
            "le dialogue ne s'ouvre pas sur un nom libre"
        );
        appli.nouveau_theme = None;
        appli.creer_le_theme("Charte".into());
        let c = relue();
        assert_eq!(c.theme.as_deref(), Some("Charte"));
        assert_eq!(c.themes, vec![appli.styles.vers_theme("Charte")]);
        assert_eq!(
            (c.themes[0].fleche.couleur, c.themes[0].fleche.ombre),
            (bleu, true)
        );
        assert_eq!(
            (c.themes[0].masque.motif, c.themes[0].masque.taille),
            (MotifDeMasque::Pixelisation, ccraft_coeur::Taille::Fine)
        );
        let menu = appli.menu_des_themes();
        assert_eq!(
            liste(&menu, THEMES),
            vec![
                ("Capture-Craft".to_owned(), false, true),
                ("Charte".to_owned(), true, true)
            ]
        );
        assert!(
            !liste(&menu, GESTES_DU_THEME)[0].2,
            "rien n'est à enregistrer"
        );

        // Le thème fourni : la flèche rouge, le masque en mosaïque ; la configuration l'oublie.
        cliquer(&mut appli, THEMES, 0);
        assert_eq!(relue().theme, None);
        prendre(&mut appli, Outil::Fleche);
        assert_eq!(
            (appli.reglages.couleur, appli.reglages.ombre),
            (rouge, false)
        );
        let fleche = tracer(&mut appli, Outil::Fleche, (5.0, 25.0), (35.0, 25.0));
        prendre(&mut appli, Outil::Masque);
        assert_eq!(appli.reglages.motif, Motif::Mosaique);
        let masque = tracer(&mut appli, Outil::Masque, (2.0, 2.0), (20.0, 15.0));
        let avant = appli
            .capture
            .as_ref()
            .unwrap()
            .edition
            .document()
            .annotations
            .clone();

        // Choisis, la flèche et le masque prennent la charte : la flèche seule change.
        choisir(&mut appli, &[fleche, masque]);
        cliquer(&mut appli, THEMES, 1);
        assert_eq!(relue().theme.as_deref(), Some("Charte"));
        let ombree = annotation(&appli, fleche);
        assert_eq!((couleur_de(&ombree), ombree.ombre()), (bleu, true));
        assert_eq!(
            annotation(&appli, masque),
            avant[masque],
            "le masque a changé"
        );
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        assert!(edition.annuler());
        assert_eq!(edition.document().annotations, avant, "plus d'une étape");

        // Une retouche se propose à l'enregistrement, et s'y enregistre.
        prendre(&mut appli, Outil::Fleche);
        cliquer(&mut appli, COULEUR, 3);
        assert!(liste(&appli.menu_des_themes(), GESTES_DU_THEME)[0].2);
        cliquer(&mut appli, GESTES_DU_THEME, 0);
        assert_eq!(relue().themes[0].fleche.couleur, vert);
        assert!(!liste(&appli.menu_des_themes(), GESTES_DU_THEME)[0].2);
        let _ = std::fs::remove_dir_all(&racine);
        let _ = std::fs::remove_dir_all(&racine_de_la_configuration);
    }

    /// Une configuration illisible ne s'écrit pas depuis l'éditeur : elle serait remplacée par
    /// les réglages par défaut et un thème. Le fichier reste tel quel, et l'éditeur le dit.
    #[test]
    fn l_editeur_n_ecrit_pas_une_configuration_illisible() {
        let racine_de_la_configuration = dossier("themes-illisible");
        std::fs::create_dir_all(&racine_de_la_configuration).unwrap();
        let fichier = racine_de_la_configuration.join("configuration.json");
        std::fs::write(&fichier, "{ pas du json").unwrap();
        let configuration = Partage::depuis(Ok(fichier.clone()));
        assert!(configuration.illisible().is_some());
        let (mut appli, racine) = editeur("themes-illisible-editeur", configuration);
        cliquer(&mut appli, GESTES_DU_THEME, 1);
        assert_eq!(appli.nouveau_theme, None);
        assert!(appli.message.as_ref().is_some_and(|m| m.erreur));
        appli.message = None;
        appli.creer_le_theme("Charte".into());
        assert!(appli.message.as_ref().is_some_and(|m| m.erreur));
        assert_eq!(std::fs::read_to_string(&fichier).unwrap(), "{ pas du json");
        assert_eq!(
            std::fs::read_dir(&racine_de_la_configuration)
                .unwrap()
                .count(),
            1,
            "le fichier a été mis de côté"
        );
        let _ = std::fs::remove_dir_all(&racine);
        let _ = std::fs::remove_dir_all(&racine_de_la_configuration);
    }

    /// L'éditeur s'ouvre sur le thème en cours, et suit ce qu'une autre fenêtre en fait :
    /// renommé, il garde ce qu'on y a retouché ; retiré, l'éditeur passe au thème fourni.
    #[test]
    fn l_editeur_suit_les_themes_qu_une_autre_fenetre_change() {
        let [rouge, _, _, _, bleu, ..] = palette().map(|(_, c)| c);
        let configuration = Partage::depuis(Err("en mémoire".into()));
        let mut charte = Theme::nomme("Charte");
        charte.fleche.couleur = bleu;
        let mut c = Configuration::default();
        c.themes = vec![charte];
        c.theme = Some("Charte".into());
        configuration.appliquer(c.clone()).unwrap();
        let (mut appli, racine) = editeur("themes-suivis", configuration.clone());
        prendre(&mut appli, Outil::Fleche);
        assert_eq!(appli.reglages.couleur, bleu);
        cliquer(&mut appli, FLECHE, 1);
        assert!(appli.reglages.double);

        let mut renomme = c.clone();
        renomme.themes[0].nom = "Équipe".into();
        renomme.theme = Some("Équipe".into());
        configuration.appliquer(renomme.clone()).unwrap();
        appli.suivre_les_themes();
        assert_eq!(appli.theme.nom, "Équipe");
        assert!(appli.reglages.double, "la retouche est perdue");
        assert_eq!(appli.reglages.couleur, bleu);

        let mut retire = renomme;
        retire.themes.clear();
        retire.theme = None;
        configuration.appliquer(retire).unwrap();
        appli.suivre_les_themes();
        assert_eq!(appli.theme, Theme::capture_craft());
        assert_eq!(
            (appli.reglages.couleur, appli.reglages.double),
            (rouge, false)
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// L'ombre se règle sur ce qui en porte une, et sur cela seul : pas le surligneur, ni le
    /// masque, ni le projecteur, ni la loupe ; un texte sans fond en porte une.
    #[test]
    fn l_ombre_se_regle_sur_ce_qui_en_porte_une() {
        let (mut appli, racine) = editeur("ombre", sans_configuration());
        for outil in [
            Outil::Surligneur,
            Outil::Masque,
            Outil::Projecteur,
            Outil::Loupe,
        ] {
            prendre(&mut appli, outil);
            assert_eq!(articles(&appli, OMBRE), None, "{outil:?}");
        }
        prendre(&mut appli, Outil::Rectangle);
        assert_eq!(articles(&appli, OMBRE), Some(vec![false]));
        cliquer(&mut appli, OMBRE, 0);
        assert_eq!(articles(&appli, OMBRE), Some(vec![true]));
        let rectangle = tracer(&mut appli, Outil::Rectangle, (2.0, 2.0), (20.0, 15.0));
        assert!(annotation(&appli, rectangle).ombre());
        prendre(&mut appli, Outil::Masque);
        let masque = tracer(&mut appli, Outil::Masque, (22.0, 2.0), (38.0, 15.0));

        // Un texte au liseré, ombré.
        prendre(&mut appli, Outil::Texte);
        assert_eq!(articles(&appli, OMBRE), Some(vec![false]));
        cliquer(&mut appli, OMBRE, 0);
        let reglages = appli.reglages.clone();
        let edition = &mut appli.capture.as_mut().unwrap().edition;
        edition.commencer_texte(Point::new(4.0, 20.0), &reglages, 1.0);
        edition.texte_en_cours_mut().unwrap().contenu = "Ok".into();
        assert_eq!(edition.valider_texte(), Ok(true));
        let texte = edition.document().annotations.last().unwrap().clone();
        assert!(matches!(
            texte,
            Annotation::Texte {
                fond: None,
                ombre: true,
                ..
            }
        ));
        assert_eq!(edition.document().version(), 7);
        // Encadré, l'ombre est celle de la bulle, avec son bord.
        cliquer(&mut appli, super::STYLE_DE_TEXTE, 2);
        assert_eq!(articles(&appli, OMBRE), None);

        // Le rectangle et le masque choisis : l'ombre est celle du rectangle, et s'en va.
        choisir(&mut appli, &[rectangle, masque]);
        assert_eq!(articles(&appli, OMBRE), Some(vec![true]));
        cliquer(&mut appli, OMBRE, 0);
        assert!(!annotation(&appli, rectangle).ombre());
        prendre(&mut appli, Outil::Rectangle);
        assert!(
            !appli.reglages.ombre,
            "l'outil n'a pas retenu l'ombre retirée"
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Tout réglage des menus de l'outil va à son style : une clé de la barre qui manquerait à
    /// `CLES_DU_STYLE` changerait l'annotation sans que l'outil le retienne.
    #[test]
    fn chaque_reglage_de_l_outil_va_a_son_style() {
        let (mut appli, racine) = editeur("cles-du-style", sans_configuration());
        let mut vues = Vec::new();
        for outil in Outil::TOUS {
            if outil == Outil::Cadre {
                continue;
            }
            prendre(&mut appli, outil);
            // Le texte montre aussi ce qui habille une bulle.
            let styles: &[usize] = if outil == Outil::Texte { &[0, 3] } else { &[0] };
            for &style in styles {
                if outil == Outil::Texte {
                    cliquer(&mut appli, super::STYLE_DE_TEXTE, style);
                }
                for element in appli.reglages_de_la_barre() {
                    let Element::Menu(menu) = element else {
                        continue;
                    };
                    if ![MENU_COULEUR, MENU_STYLE, MENU_TAILLE].contains(&menu.cle) {
                        continue;
                    }
                    for section in menu.sections {
                        let cle = match section.reglage {
                            Reglage::Groupe(g) | Reglage::Liste(g) => g.cle,
                            Reglage::Couleurs { cle, .. } | Reglage::Compteur { cle, .. } => cle,
                        };
                        assert!(
                            CLES_DU_STYLE.contains(&cle) || [ZONE, NUMERO].contains(&cle),
                            "« {cle} » ({outil:?}) ne va pas au style de l'outil"
                        );
                        vues.push(cle);
                    }
                }
            }
        }
        for cle in CLES_DU_STYLE {
            assert!(vues.contains(&cle), "« {cle} » n'est dans aucun menu");
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    // --- Le zoom et le défilement de la toile (issue #56) ----------------------------------

    use egui::{Event, Key, Modifiers, Pos2, Vec2, vec2};

    /// L'éditeur dans une fenêtre de 1 000 × 700 points, une capture de 1 600 × 1 200 pixels
    /// ouverte et rendue : la toile la montre réduite.
    struct Banc {
        ctx: egui::Context,
        appli: Appli,
        racine: PathBuf,
        fenetre: Vec2,
        /// Ce qui a été peint à la dernière passe, formes composées défaites.
        formes: Vec<egui::Shape>,
    }

    /// Un rendu de débogage prend des secondes, et plus encore sur une machine occupée : ce
    /// délai n'est là que pour un rendu qui n'arrivera pas.
    const ATTENTE_DU_RENDU: std::time::Duration = std::time::Duration::from_secs(120);

    impl Banc {
        fn ouvrir(nom: &str) -> Banc {
            Banc::ouvrir_de(nom, 1600, 1200)
        }

        fn ouvrir_de(nom: &str, largeur: u32, hauteur: u32) -> Banc {
            let racine = dossier(nom);
            let grande = ranger_de(&racine, 5, "Safari", largeur, hauteur);
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let appli = Appli::new(&ctx, Some(grande), Ok(racine.clone()), sans_configuration());
            let mut banc = Banc {
                ctx,
                appli,
                racine,
                fenetre: vec2(1000.0, 700.0),
                formes: Vec::new(),
            };
            // Le rendu arrive d'un autre fil.
            let depart = std::time::Instant::now();
            while depart.elapsed() < ATTENTE_DU_RENDU {
                banc.passe(vec![]);
                if banc.capture().cadre.is_some() {
                    return banc;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("le rendu de la capture n'est jamais arrivé");
        }

        fn passe(&mut self, events: Vec<Event>) {
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, self.fenetre)),
                events,
                ..Default::default()
            };
            let appli = &mut self.appli;
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                appli.afficher(ui);
            });
            sortie.textures_delta.clear();
            fn defaire(forme: egui::Shape, vers: &mut Vec<egui::Shape>) {
                match forme {
                    egui::Shape::Vec(formes) => formes.into_iter().for_each(|f| defaire(f, vers)),
                    forme => vers.push(forme),
                }
            }
            self.formes.clear();
            for c in sortie.shapes {
                defaire(c.shape, &mut self.formes);
            }
        }

        /// L'éditeur dans une fenêtre de `largeur` points, posé : la barre a trouvé sa forme.
        fn elargir(&mut self, largeur: f32) {
            self.fenetre.x = largeur;
            for _ in 0..4 {
                self.passe(vec![]);
            }
        }

        /// Les rectangles peints à la dernière passe.
        fn rectangles(&self) -> impl Iterator<Item = &egui::epaint::RectShape> {
            self.formes.iter().filter_map(|f| match f {
                egui::Shape::Rect(r) => Some(r),
                _ => None,
            })
        }

        /// Où est peint le texte qui contient `morceau`.
        fn texte(&self, morceau: &str) -> Option<egui::Rect> {
            self.formes.iter().find_map(|f| match f {
                egui::Shape::Text(t) if t.galley.text().contains(morceau) => {
                    Some(t.visual_bounding_rect())
                }
                _ => None,
            })
        }

        fn capture(&self) -> &super::Capture {
            self.appli.capture.as_ref().unwrap()
        }

        /// Les pixels de l'écran par pixel de l'image : 1 à 100 %.
        fn zoom(&self) -> f32 {
            self.capture().cadre.unwrap().1 * self.ctx.pixels_per_point()
        }

        /// Le coin de l'image d'origine à l'écran.
        fn coin(&self) -> Pos2 {
            self.capture().cadre.unwrap().0.min
        }

        /// Le point de l'image, en pixels, sous `p`.
        fn sous(&self, p: Pos2) -> Vec2 {
            let (cadre, s) = self.capture().cadre.unwrap();
            (p - cadre.min) / s
        }

        /// Le milieu de ce qu'on voit de l'image.
        fn milieu(&self) -> Pos2 {
            self.capture().image_a_l_ecran.unwrap().center()
        }

        fn annotations(&self) -> usize {
            self.capture().edition.document().annotations.len()
        }

        /// Un glisser du bouton principal de `de` à `de + chemin`, en quatre pas.
        fn glisser(&mut self, de: Pos2, chemin: Vec2) {
            let bouton = |pos, pressed| Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.passe(vec![Event::PointerMoved(de)]);
            self.passe(vec![bouton(de, true)]);
            for pas in 1..=4 {
                self.passe(vec![Event::PointerMoved(de + chemin * pas as f32 / 4.0)]);
            }
            self.passe(vec![bouton(de + chemin, false)]);
            self.passe(vec![]);
        }
    }

    impl Drop for Banc {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.racine);
        }
    }

    fn touche(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    /// Sous macOS, les boutons de la fenêtre sont dans sa tête (ADR 0021) : aucune page ouverte à
    /// la place de l'éditeur n'écrit dessous (issue #308). Chaque page s'ouvre comme on l'ouvre,
    /// par son geste.
    #[test]
    fn aucune_page_n_ecrit_sous_les_boutons_de_la_fenetre() {
        if !chrome::sous_l_allure_de_macos(
            "appli::tests::aucune_page_n_ecrit_sous_les_boutons_de_la_fenetre",
        ) {
            return;
        }
        let mut b = Banc::ouvrir("pages-sous-les-boutons");
        b.fenetre = vec2(1280.0, 820.0);
        // L'aperçu, puis tout ce que déroule le menu des sorties, de l'actualisation au montage.
        for index in std::iter::once(2).chain(6..=17) {
            let ctx = b.ctx.clone();
            b.appli.appliquer(
                &ctx,
                vec![Evenement::Clic {
                    cle: super::AUTRES_SORTIES,
                    index,
                }],
            );
            b.verifier_la_page(&format!("sortie {index}"));
        }
        let autre = ImageRvba::new(40, 30, [9u8, 120, 200, 255].repeat(1200)).unwrap();
        b.appli.comparer_a(crate::comparaison::Source::nouvelle(
            autre,
            "autre".into(),
            None,
        ));
        b.verifier_la_page("comparaison");
    }

    impl Banc {
        /// Vérifie la page ouverte, puis la ferme.
        fn verifier_la_page(&mut self, nom: &str) {
            self.passe(vec![]);
            self.passe(vec![]);
            let a = &mut self.appli;
            let ouvertes = [
                a.apercu_partage.take().is_some(),
                a.recette.take().is_some(),
                a.relecture.take().is_some(),
                a.diffusion.take().is_some(),
                a.synthese.take().is_some(),
                a.extraction.take().is_some(),
                a.montage.take().is_some(),
                a.studio.take().is_some(),
                a.mesures.take().is_some(),
                a.pagination.take().is_some(),
                a.maquette.take().is_some(),
                a.illustration.take().is_some(),
                a.actualisation.take().is_some(),
                a.comparaison.take().is_some(),
            ];
            let combien = ouvertes.iter().filter(|o| **o).count();
            assert_eq!(combien, 1, "{nom} : une page, et une seule, est ouverte");
            chrome::rien_sous_les_boutons(nom, &self.formes);
        }
    }

    /// Critère 133.1 : plus haute que la plus grande texture de l'écran (2 048 px ici), une
    /// capture s'affiche en entier, s'annote au bon endroit et s'enregistre à sa taille.
    #[test]
    fn une_capture_plus_haute_que_la_texture_s_affiche_et_s_annote() {
        let mut b = Banc::ouvrir_de("dalles", 600, 5000);
        let dit = b.appli.message.as_ref().map_or("", |m| &m.texte);
        assert!(!dit.contains("5000"), "{dit}");
        let voulue = b.capture().image_a_l_ecran.unwrap();
        let peinte = |b: &Banc| {
            b.formes
                .iter()
                .filter_map(|f| match f {
                    egui::Shape::Mesh(m) => Some(m.calc_bounds()),
                    _ => None,
                })
                // Le fond de la toile et les icônes des barres sont des maillages aussi.
                .filter(|r| r.width() > 50.0 && r.min != Pos2::ZERO)
                .collect::<Vec<_>>()
        };
        let dalles = peinte(&b);
        assert_eq!(dalles.len(), 3, "{dalles:?}");
        let tout = dalles.iter().copied().reduce(|a, b| a.union(b)).unwrap();
        assert!(
            tout.expand(0.01).contains_rect(voulue),
            "{tout:?} pour {voulue:?}"
        );
        // Bord à bord, au bit près : ni jour, ni recouvrement.
        for d in dalles.windows(2) {
            assert_eq!(d[0].bottom(), d[1].top());
        }

        // Un rectangle à cheval sur la dernière couture, à 4 096 px.
        b.appli.choisir_outil(Outil::Rectangle);
        b.passe(vec![]);
        let (cadre, s) = b.capture().cadre.unwrap();
        b.glisser(cadre.min + vec2(100.0, 4000.0) * s, vec2(300.0, 200.0) * s);
        assert_eq!(b.annotations(), 1);
        let genre = b.capture().edition.document().annotations[0].clone();
        let super::Annotation::Rectangle { zone, .. } = genre else {
            panic!("{genre:?}");
        };
        let pres = |a: f32, b: f32| (a - b).abs() <= 10.0;
        assert!(pres(zone.x, 100.) && pres(zone.y, 4000.), "{zone:?}");
        assert!(
            pres(zone.largeur, 300.) && pres(zone.hauteur, 200.),
            "{zone:?}"
        );

        // Zoomée, la même image reste en place, et seule la part visible se peint.
        for _ in 0..12 {
            b.passe(vec![touche(Key::Equals, true, Modifiers::COMMAND)]);
        }
        assert!(b.zoom() >= 1.0, "{}", b.zoom());
        assert!((1..=2).contains(&peinte(&b).len()));

        assert!(b.appli.enregistrer());
        let c = b.capture();
        let plat = c.ouvert.origine.aplatir(c.edition.document()).unwrap();
        assert_eq!((plat.largeur(), plat.hauteur()), (600, 5000));
        let encre = |y| (0..600).any(|x| plat.pixel(x, y) != [90, 120, 200, 255]);
        assert!(encre(4096) && !encre(3900) && !encre(4300));
    }

    #[test]
    fn les_touches_de_la_palette_restent_dans_la_palette_et_echap_rend_la_vue() {
        let mut b = Banc::ouvrir("clavier-espaces");
        b.elargir(780.);
        annoter(&mut b.appli);
        b.appli.choisir_outil(Outil::Selection);
        b.appli
            .capture
            .as_mut()
            .unwrap()
            .edition
            .selectionner(Some(0));
        let avant = b.capture().edition.document().clone();
        let ouvrir = |b: &mut Banc| {
            b.passe(vec![touche(Key::K, true, Modifiers::COMMAND)]);
            b.passe(vec![touche(Key::K, false, Modifiers::COMMAND)]);
            b.passe(vec![]);
            assert!(b.texte(super::tr().espaces.clavier).is_some());
        };
        ouvrir(&mut b);
        b.touche(Key::ArrowDown);
        b.touche(Key::ArrowUp);
        b.touche(Key::Delete);
        b.touche(Key::Escape);
        b.passe(vec![]);
        assert!(b.texte(super::tr().espaces.clavier).is_none());
        assert_eq!(b.capture().edition.selection(), [0]);
        assert_eq!(b.capture().edition.document(), &avant);
        ouvrir(&mut b);
        b.passe(vec![Event::Text(super::tr().espaces.concentration.into())]);
        b.touche(Key::Enter);
        assert!(b.appli.poste.concentration);
        b.touche(Key::Escape);
        assert!(!b.appli.poste.concentration);
        b.touche(Key::F10);
        assert!(b.appli.poste.concentration);
        b.touche(Key::F10);
        assert!(!b.appli.poste.concentration);
        assert_eq!(b.capture().edition.selection(), [0]);
        assert_eq!(b.capture().edition.document(), &avant);
    }

    /// `Ctrl+=` et `Ctrl+-` arrivent à l'éditeur : ils changent l'échelle de la toile, de
    /// palier en palier, et l'interface garde sa taille. Le menu du pourcentage ramène
    /// l'image entière.
    #[test]
    fn le_zoom_au_clavier_va_a_la_toile() {
        let mut banc = Banc::ouvrir("zoom-au-clavier");
        let ajuste = banc.zoom();
        assert!(ajuste < 0.5, "{ajuste}");
        banc.passe(vec![touche(Key::Equals, true, Modifiers::COMMAND)]);
        assert_eq!(banc.zoom(), 0.5);
        banc.passe(vec![touche(Key::Equals, true, Modifiers::COMMAND)]);
        assert!((banc.zoom() - 2.0 / 3.0).abs() < 1e-6, "{}", banc.zoom());
        banc.passe(vec![touche(Key::Minus, true, Modifiers::COMMAND)]);
        assert_eq!(banc.zoom(), 0.5);
        assert_eq!(banc.ctx.zoom_factor(), 1.0, "egui a agrandi l'interface");
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .commandes
            .push(super::Commande::Ajuster);
        banc.passe(vec![]);
        assert_eq!(banc.zoom(), ajuste);
    }

    /// egui n'agrandit plus l'interface au clavier : `Ctrl+=`, `Ctrl++`, `Ctrl+-` et
    /// `Ctrl+0` lui échappent, dans toutes les fenêtres.
    #[test]
    fn egui_n_agrandit_plus_l_interface_au_clavier() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        for key in [Key::Equals, Key::Plus, Key::Minus, Key::Num0] {
            for events in [vec![touche(key, true, Modifiers::COMMAND)], vec![]] {
                let entree = egui::RawInput {
                    events,
                    ..Default::default()
                };
                let mut sortie = ctx.run_ui(entree, |_| {});
                sortie.textures_delta.clear();
            }
            assert_eq!(ctx.zoom_factor(), 1.0, "Ctrl et {key:?}");
        }
    }

    /// Le menu du pourcentage écrit les touches à frapper — `Ctrl+=`, `Ctrl+-` —, jamais
    /// `Ctrl+Equals` ; sur le Mac, `⌘=` quand la police a le symbole.
    #[test]
    fn les_raccourcis_du_zoom_s_ecrivent_par_leur_signe() {
        use egui::os::OperatingSystem;
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |_| {});
        sortie.textures_delta.clear();
        for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
            ctx.set_os(os);
            assert_eq!(super::commande_et_signe(&ctx, "="), "Ctrl+=", "{os:?}");
            assert_eq!(super::commande_et_signe(&ctx, "-"), "Ctrl+-", "{os:?}");
        }
        ctx.set_os(OperatingSystem::Mac);
        let mac = super::commande_et_signe(&ctx, "=");
        assert!(mac == "⌘=" || mac == "Cmd+=", "{mac}");
    }

    /// Le pincement — ou Ctrl et la molette — zoome autour du pointeur : le point de
    /// l'image qu'il désigne reste sous lui.
    #[test]
    fn le_pincement_zoome_autour_du_pointeur() {
        let mut banc = Banc::ouvrir("pincement");
        let pointeur = banc.milieu() + vec2(60.0, -40.0);
        banc.passe(vec![Event::PointerMoved(pointeur)]);
        let avant = (banc.zoom(), banc.sous(pointeur));
        banc.passe(vec![Event::PointerMoved(pointeur), Event::Zoom(2.0)]);
        let apres = (banc.zoom(), banc.sous(pointeur));
        assert!(
            (apres.0 / avant.0 - 2.0).abs() < 1e-3,
            "{avant:?} → {apres:?}"
        );
        // Au pixel de l'écran près : le coin de l'image s'y cale.
        let ecart = (apres.1 - avant.1) * avant.0;
        assert!(ecart.length() < 1.0, "{avant:?} → {apres:?}");
    }

    /// Un cran de Ctrl et la molette zoome une fois du pas d'egui — une ligne vaut 40 points,
    /// et 200 points un facteur e —, pas deux.
    #[test]
    fn un_cran_de_molette_zoome_une_seule_fois() {
        let mut banc = Banc::ouvrir("cran");
        let pointeur = banc.milieu();
        banc.passe(vec![Event::PointerMoved(pointeur)]);
        let avant = banc.zoom();
        banc.passe(vec![
            Event::PointerMoved(pointeur),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, 1.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::COMMAND,
            },
        ]);
        for _ in 0..60 {
            banc.passe(vec![]);
        }
        let facteur = banc.zoom() / avant;
        assert!(
            (facteur - (40.0f32 / 200.0).exp()).abs() < 1e-3,
            "{avant} → {}, ×{facteur}",
            banc.zoom()
        );
    }

    /// Zoomée, l'image défile à la molette, et se prend à la main, Espace tenu : le glisser
    /// la déplace et ne trace rien. Le même glisser, sans Espace, trace une flèche.
    #[test]
    fn la_molette_et_la_main_deplacent_l_image_zoomee() {
        let mut banc = Banc::ouvrir("main");
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .commandes
            .push(super::Commande::CentPourCent);
        banc.passe(vec![]);
        assert_eq!(banc.zoom(), 1.0);
        assert_eq!(banc.appli.outil, Outil::Fleche);
        let milieu = banc.milieu();

        // La molette : 120 points vers le haut, lissés sur quelques passes.
        let depart = banc.coin();
        banc.passe(vec![
            Event::PointerMoved(milieu),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -120.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            },
        ]);
        for _ in 0..60 {
            banc.passe(vec![]);
        }
        let defile = banc.coin() - depart;
        assert!(
            (defile - vec2(0.0, -120.0)).length() <= 1.0,
            "la molette a déplacé l'image de {defile:?}"
        );

        // Espace tenu : la main.
        let depart = banc.coin();
        banc.passe(vec![touche(Key::Space, true, Modifiers::NONE)]);
        banc.glisser(milieu, vec2(-90.0, -60.0));
        banc.passe(vec![touche(Key::Space, false, Modifiers::NONE)]);
        let deplace = banc.coin() - depart;
        assert!(
            (deplace - vec2(-90.0, -60.0)).length() <= 1.0,
            "la main a déplacé l'image de {deplace:?}"
        );
        assert_eq!(banc.annotations(), 0, "le glisser à la main a tracé");

        // Sans Espace, le même glisser trace, et l'image reste.
        let depart = banc.coin();
        banc.glisser(milieu, vec2(-90.0, -60.0));
        assert_eq!(banc.coin(), depart);
        assert_eq!(banc.annotations(), 1, "le glisser n'a pas tracé de flèche");
    }

    // --- L'interface flottante (issue #83) -------------------------------------------------

    /// « Copier » est le seul bouton plein, à toute largeur : c'est la sortie du chemin court,
    /// celle que l'œil doit trouver d'abord. Il s'écrit dès que la place le permet.
    #[test]
    fn copier_est_le_seul_bouton_plein_a_toute_largeur() {
        let mut banc = Banc::ouvrir("copier-plein");
        for largeur in [
            apparence::mesures().largeur_min_editeur,
            1000.0,
            1280.0,
            2200.0,
        ] {
            banc.elargir(largeur);
            let pleins: Vec<_> = banc
                .rectangles()
                .filter(|r| r.brush.is_some() && r.rect.height() == flottant::COTE)
                .map(|r| r.rect)
                .collect();
            assert_eq!(pleins.len(), 1, "à {largeur} : {pleins:?}");
            let plein = pleins[0];
            assert!(plein.bottom() < chrome::HAUTEUR_DE_TETE, "{plein:?}");
            let ecrit = banc.texte(tr().commun.copier);
            assert!(ecrit.is_none_or(|e| plein.contains_rect(e)), "{ecrit:?}");
            assert!(ecrit.is_some() || largeur < 1280.0, "à {largeur}");
        }
    }

    /// Les réglages flottent sur la toile (issue #89) : sous la barre, hors du tiroir, et ce
    /// qu'on y fait n'atteint pas l'image dessous — un glisser n'y trace rien.
    #[test]
    fn les_reglages_flottent_sur_la_toile_sans_laisser_passer_un_geste() {
        let mut banc = Banc::ouvrir("reglages-sur-la-toile");
        banc.appli.outil = Outil::Fleche;
        banc.elargir(1280.0);
        let panneau = banc
            .rectangles()
            .find(|r| r.brush.is_some() && r.rect.height() == flottant::HAUTEUR_DU_PANNEAU)
            .expect("pas de panneau de réglages")
            .rect;
        let toile = banc.appli.zone_toile.unwrap();
        assert!(
            toile.contains_rect(panneau),
            "{panneau:?} sort de {toile:?}"
        );
        assert!((panneau.center().x - toile.center().x).abs() <= 1.0);
        // Agrandie, l'image passe sous le panneau : un geste qui le traverserait y tracerait.
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .commandes
            .push(super::Commande::CentPourCent);
        banc.passe(vec![]);
        let image = banc.capture().image_a_l_ecran.unwrap();
        assert!(
            image.contains_rect(panneau),
            "{image:?} n'est pas sous {panneau:?}"
        );
        // Du filet qui sépare deux groupes de réglages, loin de tout bouton qui prendrait le geste
        // pour lui, jusqu'au milieu de l'image.
        let depart = banc
            .formes
            .iter()
            .find_map(|f| match f {
                egui::Shape::LineSegment { points: [a, b], .. } if a.x == b.x => {
                    Some(a.lerp(*b, 0.5)).filter(|p| panneau.contains(*p))
                }
                _ => None,
            })
            .expect("pas de filet entre deux groupes");
        banc.glisser(depart, toile.center() - depart);
        assert_eq!(banc.annotations(), 0, "le geste a traversé les réglages");
        banc.glisser(toile.center(), vec2(60.0, 40.0));
        assert_eq!(banc.annotations(), 1, "le glisser n'a pas tracé de flèche");
    }

    /// Ce que l'on regarde se lit au bas de la toile : l'application, puis les dimensions. Dans
    /// la fenêtre la plus étroite, cela ne passe pas sous les bascules ni sous l'échelle.
    #[test]
    fn l_etat_se_lit_au_bas_de_la_toile() {
        let mut banc = Banc::ouvrir("etat");
        for largeur in [apparence::mesures().largeur_min_editeur, 1280.0] {
            banc.elargir(largeur);
            let dimensions = banc.texte("1600 × 1200").expect("les dimensions");
            assert!(
                dimensions.bottom() <= 700.0 && dimensions.top() > 640.0,
                "{dimensions:?}"
            );
            let echelle = banc.texte("%").expect("l'échelle");
            let bascules = 3.0 * flottant::HAUTEUR_PASTILLE;
            assert!(
                dimensions.right() < echelle.left() - bascules,
                "à {largeur}, {dimensions:?} passe sous les bascules, avant {echelle:?}"
            );
        }
    }

    /// Un filet borde l'image ouverte : sombre, elle se perdrait dans la toile. Il se tient
    /// au-dehors, sans couvrir un pixel de la capture.
    #[test]
    fn un_filet_borde_l_image_au_dehors() {
        let mut banc = Banc::ouvrir("filet");
        banc.passe(vec![]);
        let image = banc.capture().image_a_l_ecran.unwrap();
        let filets: Vec<_> = banc
            .rectangles()
            .filter(|r| !r.stroke.is_empty() && (r.rect.min - image.min).length() < 1.0)
            .filter(|r| (r.rect.max - image.max).length() < 1.0)
            .collect();
        assert_eq!(filets.len(), 1, "{filets:?}");
        assert_eq!(filets[0].stroke_kind, egui::StrokeKind::Outside);
        assert_eq!(filets[0].fill.a(), 0);
    }

    // --- Le rognage dans l'éditeur (issue #83, ADR 0059) -----------------------------------

    use crate::flottant;

    impl Banc {
        /// Passe après passe, jusqu'au rendu de ce qui a été demandé en dernier.
        fn rendre(&mut self) {
            let depart = std::time::Instant::now();
            while depart.elapsed() < ATTENTE_DU_RENDU {
                self.passe(vec![]);
                if self.capture().affichee + 1 == self.appli.rendeur.prochaine_generation() {
                    self.passe(vec![]);
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("le rendu n'est jamais arrivé");
        }

        fn touche(&mut self, key: Key) {
            self.passe(vec![touche(key, true, Modifiers::NONE)]);
            self.passe(vec![touche(key, false, Modifiers::NONE)]);
        }

        fn rognage(&self) -> Option<RectPx> {
            self.capture().edition.document().rognage
        }

        /// Ce qu'on garde de l'image, à l'écran.
        fn zone_a_l_ecran(&self) -> egui::Rect {
            let (cadre, s) = self.capture().cadre.unwrap();
            let z = self.capture().edition.rognage_affiche();
            egui::Rect::from_min_size(
                cadre.min + vec2(z.x as f32, z.y as f32) * s,
                vec2(z.largeur as f32, z.hauteur as f32) * s,
            )
        }

        /// Les poignées peintes à la dernière passe, par leur centre.
        fn poignees(&self) -> Vec<Pos2> {
            let accent = apparence::accent();
            self.rectangles()
                .filter(|r| r.fill == egui::Color32::WHITE && r.stroke.color == accent)
                .map(|r| r.rect.center())
                .collect()
        }
    }

    fn px(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    /// Les mesures d'une zone tirée à la souris tombent à un pixel d'écran près.
    fn presque(a: RectPx, b: RectPx) -> bool {
        [
            (a.x, b.x),
            (a.y, b.y),
            (a.largeur, b.largeur),
            (a.hauteur, b.hauteur),
        ]
        .iter()
        .all(|(a, b)| a.abs_diff(*b) <= 4)
    }

    /// L'outil « Recadrer » montre l'image entière et huit poignées. En tirer une ôte ce
    /// côté : la part ôtée se voile, l'état dit la taille gardée, et Entrée rend la capture
    /// recadrée, où l'on annote sans décalage.
    #[test]
    fn recadrer_par_les_poignees_puis_annoter() {
        let mut banc = Banc::ouvrir("recadrer");
        assert!(banc.poignees().is_empty());
        banc.passe(vec![Event::Text("x".into())]);
        assert_eq!(banc.appli.outil, Outil::Rogner);
        banc.rendre();
        let zone = banc.zone_a_l_ecran();
        let poignees = banc.poignees();
        assert_eq!(poignees.len(), 8, "{poignees:?}");
        assert!(
            poignees.iter().all(|p| !zone.contains(*p)),
            "une poignée couvre l'image"
        );

        // Le milieu du bord gauche, tiré d'un quart de l'image ; puis le coin bas droit.
        let gauche = zone.left_center() - vec2(flottant::RETRAIT_DE_LA_POIGNEE, 0.0);
        banc.glisser(gauche, vec2(zone.width() / 4.0, 0.0));
        let rognage = banc.rognage().expect("la poignée gauche n'a rien tiré");
        assert!(presque(rognage, px(400, 0, 1200, 1200)), "{rognage:?}");
        let coin =
            banc.zone_a_l_ecran().right_bottom() + Vec2::splat(flottant::RETRAIT_DE_LA_POIGNEE);
        banc.glisser(coin, -zone.size() / 4.0);
        let rognage = banc.rognage().unwrap();
        assert!(presque(rognage, px(400, 0, 800, 900)), "{rognage:?}");
        assert_eq!(banc.annotations(), 0);

        // L'image n'a pas bougé sous le pointeur, et ce qu'on ôte est voilé.
        assert!((banc.zone_a_l_ecran().left() - (zone.left() + zone.width() / 4.0)).abs() < 2.0);
        let ote = zone.left_center() + vec2(10.0, 0.0);
        let garde = banc.zone_a_l_ecran().center();
        let voile = |p: Pos2| {
            banc.rectangles()
                .any(|r| r.fill == super::VOILE_DU_ROGNAGE && r.rect.contains(p))
        };
        assert!(voile(ote) && !voile(garde));
        let dit = format!("{} × {}", rognage.largeur, rognage.hauteur);
        assert!(banc.texte(&dit).is_some(), "l'état ne dit pas {dit}");

        banc.touche(Key::Enter);
        assert_eq!(banc.appli.outil, Outil::Selection);
        banc.rendre();
        assert!(banc.poignees().is_empty());
        let image = banc.capture().image_a_l_ecran.unwrap();
        let rapport = rognage.largeur as f32 / rognage.hauteur as f32;
        assert!(
            (image.width() / image.height() - rapport).abs() < 0.01,
            "la toile ne montre pas l'image recadrée : {image:?}"
        );
        // Les bords de ce qu'on voit sont ceux de la zone gardée, en pixels de l'origine.
        let coin = banc.sous(image.min);
        assert!(
            (coin - vec2(rognage.x as f32, rognage.y as f32)).length() < 2.0,
            "{coin:?}"
        );
        banc.passe(vec![Event::Text("f".into())]);
        let depart = image.center();
        let voulu = banc.sous(depart);
        banc.glisser(depart, vec2(60.0, 40.0));
        let Annotation::Fleche { de, .. } = &banc.capture().edition.document().annotations[0]
        else {
            panic!("pas de flèche");
        };
        assert!(
            (vec2(de.x, de.y) - voulu).length() < 1.0,
            "{de:?} contre {voulu:?}"
        );
    }

    /// Échap rend ce qu'on gardait en prenant l'outil ; pendant un geste, il n'abandonne que
    /// le geste. « Toute l'image » ôte le rognage, et les flèches du clavier le déplacent.
    #[test]
    fn echap_rend_le_rognage_d_avant() {
        let mut banc = Banc::ouvrir("recadrer-echap");
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .edition
            .rogner(Some(px(100, 100, 400, 300)));
        banc.rendre();
        banc.appli.choisir_outil(Outil::Rogner);
        banc.rendre();
        banc.passe(vec![
            touche(Key::ArrowRight, true, Modifiers::NONE),
            touche(Key::ArrowDown, true, Modifiers::SHIFT),
        ]);
        assert_eq!(banc.rognage(), Some(px(101, 110, 400, 300)));
        cliquer(&mut banc.appli, super::ROGNAGE, 0);
        assert_eq!(banc.rognage(), None);
        assert_eq!(banc.appli.outil, Outil::Rogner);
        banc.touche(Key::Escape);
        assert_eq!(banc.rognage(), Some(px(100, 100, 400, 300)));
        assert_eq!(banc.appli.outil, Outil::Selection);

        // Pendant un geste, Échap l'abandonne, et l'outil reste.
        banc.appli.choisir_outil(Outil::Rogner);
        banc.rendre();
        let prise =
            banc.zone_a_l_ecran().right_center() + vec2(flottant::RETRAIT_DE_LA_POIGNEE, 0.0);
        banc.passe(vec![Event::PointerMoved(prise)]);
        banc.passe(vec![Event::PointerButton {
            pos: prise,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        for pas in 1..4 {
            banc.passe(vec![Event::PointerMoved(
                prise + vec2(30.0 * pas as f32, 0.0),
            )]);
        }
        assert!(banc.capture().edition.rognage_affiche().largeur > 400);
        banc.touche(Key::Escape);
        assert_eq!(banc.appli.outil, Outil::Rogner);
        assert_eq!(
            banc.capture().edition.rognage_affiche(),
            px(100, 100, 400, 300)
        );
    }

    /// L'outil montre l'image telle qu'on la découpe : sans son cadre, qui se pose autour de
    /// ce qu'on garde. Le quitter rend le cadre.
    #[test]
    fn l_outil_recadrer_ote_le_cadre_le_temps_du_geste() {
        let mut banc = Banc::ouvrir("recadrer-encadree");
        let cadre = ccraft_coeur::Cadre {
            marge: 40,
            ..Default::default()
        };
        let edition = &mut banc.appli.capture.as_mut().unwrap().edition;
        assert!(edition.encadrer(Some(cadre)));
        assert!(edition.rogner(Some(px(0, 0, 800, 600))));
        banc.rendre();
        assert!(banc.capture().encadree);
        assert_eq!(banc.capture().emprise.largeur, 880);
        assert!(banc.texte("800 × 600").is_some());
        banc.appli.choisir_outil(Outil::Rogner);
        banc.rendre();
        assert!(!banc.capture().encadree);
        assert_eq!(banc.capture().emprise.largeur, 1600);
        banc.touche(Key::Enter);
        banc.rendre();
        assert!(banc.capture().encadree);
        assert_eq!(banc.capture().emprise.largeur, 880);
    }

    /// Les règles mesurent ce qu'on voit, et un repère qu'on en tire se pose en pixels de
    /// l'image d'origine, sous le pointeur.
    #[test]
    fn un_repere_tire_sur_une_capture_recadree_se_pose_sous_le_pointeur() {
        let mut banc = Banc::ouvrir("recadrer-regles");
        banc.appli.disposition.regles = true;
        banc.appli.disposition.aimant = false;
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .edition
            .rogner(Some(px(400, 300, 800, 600)));
        banc.appli.choisir_outil(Outil::Selection);
        banc.rendre();
        let toile = banc.appli.zone_toile.unwrap();
        let image = banc.capture().image_a_l_ecran.unwrap();
        let regle = Pos2::new(toile.left() + 4.0, image.center().y);
        banc.glisser(regle, vec2(image.center().x - regle.x, 0.0));
        let x = banc.sous(image.center()).x;
        let r = banc.capture().edition.reperes().expect("pas de repère");
        // Le milieu de ce qu'on garde : 400 + 800 / 2.
        assert!((r.verticaux[0] - 800.0).abs() <= 2.0, "{r:?}");
        assert!((x - 800.0).abs() <= 2.0, "{x}");
    }

    /// Une annotation que la coupe traverse ne peut pas la suivre hors de la pièce : accoler la
    /// fixe dans l'image, et le dit.
    #[test]
    fn accoler_une_capture_recadree_dit_les_annotations_fixees() {
        let mut banc = Banc::ouvrir("recadrer-accoler");
        let piece = ranger(&banc.racine, 6, "Teams");
        let rang = tracer(
            &mut banc.appli,
            Outil::Rectangle,
            (300.0, 200.0),
            (700.0, 500.0),
        );
        assert_eq!(rang, 0);
        banc.appli
            .capture
            .as_mut()
            .unwrap()
            .edition
            .rogner(Some(px(0, 0, 500, 400)));
        assert!(banc.appli.accoler(&piece, ccraft_coeur::Cote::Bas));
        let dit = &banc.appli.message.as_ref().unwrap().texte;
        assert!(
            dit.contains(tr().editeur.annotations_fixees),
            "rien ne le dit : {dit}"
        );
        assert_eq!(banc.annotations(), 0);
        assert_eq!(banc.rognage(), None);
    }
}
