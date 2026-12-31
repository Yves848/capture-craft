//! Le gestionnaire de bibliothèque — issue #10 : une fenêtre qui montre toutes les captures
//! de la bibliothèque, par mois, la plus récente en tête ; on y cherche, et l'on fait d'une
//! capture ce que fait la vignette — la copier, la glisser, l'annoter —, plus la montrer
//! dans son dossier et la mettre à la corbeille.
//!
//! Elle lit le disque et rien d'autre (ADR 0011, spécification § 5.6) : pas d'index. La
//! lecture se fait hors du fil de l'interface, à l'ouverture, quand la fenêtre reprend la
//! main — on a pu effacer ou renommer dans le Finder —, et quand la chaîne le demande —
//! une capture rangée, un enregistrement de l'éditeur.
//!
//! Les pannes silencieuses gardées ici, chacune par `bibliotheque.rs` :
//!
//! - **ce qui sort est aplati** : copier et glisser passent par [`bibliotheque::sortie_de`],
//!   jamais par l'image d'origine ;
//! - **un original ne reste pas sans qu'on le voie** : la corbeille suit l'ordre de
//!   l'ADR 0014, et les captures dont l'image visible a disparu sont montrées, avec de quoi
//!   la restaurer ou jeter le reste.
//!
//! La fenêtre range aussi par **projet** — issue #68, ADR 0045 : une colonne les montre, filtre
//! la grille sur l'un d'eux, choisit celui où vont les nouvelles captures, et en crée ; un clic
//! droit déplace une capture d'un projet à l'autre. Elle ne déplace pas la capture ouverte
//! dans l'éditeur : l'y enregistrer referait son image visible et son document à l'ancienne
//! place, sans leur original.
//!
//! Dans la fenêtre, plusieurs captures se choisissent à la fois — ⌘ ou Ctrl et un clic,
//! ⇧ et un clic, ⌘A ou Ctrl+A — pour en exporter un mode opératoire (issue #67,
//! [`crate::mode_operatoire`]). Ce que fait la barre à une capture — copier, glisser,
//! annoter, jeter — ne se fait alors plus : il ne le ferait qu'à l'une d'elles.
//!
//! Le même gestionnaire se montre aussi en **tiroir**, à gauche de l'éditeur — issue #15 :
//! [`Forme::Tiroir`]. Il y lit le même disque, de la même façon, et fait venir une capture
//! dans l'éditeur d'un clic. Il n'y jette rien : la capture qu'on jetterait peut être celle
//! que l'éditeur a ouverte, et l'enregistrer ensuite referait une image visible et un
//! document sans leur original. La corbeille et les originaux sans image restent à la
//! fenêtre, que le tiroir ouvre d'un bouton.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use ccraft_coeur::{SortieDeLImage, encoder_png};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Event, FontId, Frame, Galley, Id, Key, KeyboardShortcut,
    Layout, Margin, Modifiers, Pos2, Rect, RichText, Sense, Shadow, Stroke, StrokeKind, UiBuilder,
    Vec2,
};

use crate::apercus::{self, Apercu, Apercus, reduire_lisse};
use crate::apparence::{self, Jetons};
use crate::appli::nombre_d_annotations;
use crate::bibliotheque::{
    self, Bibliotheque, Corbeille, CorbeilleDuSysteme, Fiche, Inventaire, Signature, Sortie,
};
use crate::catalogue::{self, Fichiers, Motif};
use crate::chrome::{self, Element, Evenement, Genre, Groupe};
use crate::composants::{self, Message};
use crate::configuration::{self, Partage};
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::flottant;
use crate::icones::{self, Icone};
use crate::langue::tr;
use crate::mode_operatoire::{self, Etape, Issue};
use crate::plateforme;
use crate::raccourci;
use crate::textes;

/// Le titre de la fenêtre : c'est par lui que la plateforme la retrouve pour un glisser.
/// Le titre de la fenêtre de la bibliothèque.
fn titre() -> String {
    textes::titre_de_fenetre(tr().bibliotheque.nom)
}

/// La clé du bouton Copier de la bibliothèque, qui confirme la copie d'une coche.
const COPIE: &str = "copier-bibliotheque";

// Les clés des groupes de la barre de la bibliothèque (ADR 0024).
const RECHERCHE: &str = "recherche";
const GESTES: &str = "gestes";
const COPIER: &str = "copier";
/// Une capture dans la grille : la largeur de son image, au moins et au plus, et ses coins.
const TUILE_MIN: f32 = 196.0;
const TUILE_MAX: f32 = 240.0;
const ARRONDI_DE_TUILE: u8 = 9;
/// Entre son image et sa légende.
const AVANT_LA_LEGENDE: f32 = 8.0;
/// Entre deux captures, et autour de la grille : dans la fenêtre, puis dans le tiroir.
const ECART: Vec2 = Vec2::new(26.0, 20.0);
const MARGE: f32 = 24.0;
const ECART_DU_TIROIR: Vec2 = Vec2::new(14.0, 12.0);
const MARGE_DU_TIROIR: f32 = 12.0;
const ENTETE_MOIS: f32 = 40.0;
const ENTETE_MOIS_DU_TIROIR: f32 = 28.0;
/// La hauteur d'une rangée de la colonne des projets (issue #68) ; où commence son nom, et l'air
/// de son nombre de captures.
const RANGEE_DE_PROJET: f32 = 38.0;
const NOM_DU_PROJET: f32 = 42.0;
const APRES_LE_COMPTE: f32 = 9.0;
const AVANT_LE_COMPTE: f32 = 8.0;
/// L'air de la colonne, de part et d'autre de ses rangées.
const AIR_DES_PROJETS: f32 = 10.0;
/// La rangée du haut du tiroir : la recherche, et la fenêtre de la bibliothèque.
pub const HAUTEUR_ENTETE_DU_TIROIR: f32 = 44.0;
const HAUTEUR_DU_PIED_DU_TIROIR: f32 = 28.0;
/// La largeur du tiroir : une colonne de captures au moins, trois au plus.
pub const LARGEUR_DU_TIROIR: f32 = 220.0;
pub const LARGEUR_DU_TIROIR_MIN: f32 = TUILE_MIN + 2.0 * MARGE_DU_TIROIR;
pub const LARGEUR_DU_TIROIR_MAX: f32 =
    3.0 * TUILE_MAX + 2.0 * ECART_DU_TIROIR.x + 2.0 * MARGE_DU_TIROIR;

/// La colonne des projets : plus large où le texte est plus grand, pour que « Toutes les captures »
/// y tienne à côté d'un nombre de quatre chiffres.
fn largeur_des_projets(m: &apparence::Mesures) -> f32 {
    if m.texte > 13.0 { 254.0 } else { 236.0 }
}

/// La taille de la fenêtre à sa première ouverture : quatre captures de front.
fn taille_de_la_fenetre(m: &apparence::Mesures) -> [f32; 2] {
    if m.petit > 11.0 {
        [1080.0, 720.0]
    } else {
        [1000.0, 700.0]
    }
}

/// La taille d'une capture dans la grille, large de `largeur` : son image, toujours de la même
/// forme, puis sa légende — deux lignes dans la fenêtre, une dans le tiroir.
fn taille_de_tuile(largeur: f32, forme: Forme) -> Vec2 {
    let m = apparence::mesures();
    let legende = match forme {
        Forme::Fenetre => m.texte * 1.25 + m.petit * 1.25 + 2.0,
        Forme::Tiroir => m.texte * 1.25,
    };
    let image = image_de_tuile(largeur).y;
    Vec2::new(largeur, (image + AVANT_LA_LEGENDE + legende).ceil())
}

/// L'image d'une capture large de `largeur` dans la grille : celle d'un aperçu, en plus petit.
fn image_de_tuile(largeur: f32) -> Vec2 {
    let [l, h] = apercus::CADRE;
    Vec2::new(largeur, (largeur * h as f32 / l as f32).round())
}

/// Où se montre le gestionnaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Forme {
    /// Sa fenêtre, issue #10 : tout ce qu'on fait d'une capture, la corbeille comprise.
    Fenetre,
    /// Le tiroir de l'éditeur, issue #15 : retrouver une capture, l'ouvrir d'un clic, la
    /// copier ou la glisser. Il ne jette rien.
    Tiroir,
}

/// Ce que le gestionnaire demande à qui le porte : la chaîne pour la fenêtre, l'éditeur
/// pour le tiroir.
pub enum Requete {
    /// Ouvrir l'éditeur sur cette image visible — il retrouve son document.
    Annoter(PathBuf),
    /// Ouvrir la fenêtre de la bibliothèque : le tiroir y renvoie pour ce qu'il ne fait pas.
    Fenetre,
}

/// Ce que montre la grille : toutes les captures, ou celles d'un projet — `None`, celles qui
/// n'en ont pas (issue #68).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Vue {
    #[default]
    Toutes,
    Projet(Option<String>),
    /// Les GIF et les vidéos, de tous les projets (issue #317).
    Enregistrements,
}

impl Vue {
    fn montre(&self, fiche: &Fiche) -> bool {
        match self {
            Vue::Toutes => true,
            Vue::Projet(projet) => &fiche.projet == projet,
            Vue::Enregistrements => false,
        }
    }
}

/// Ce qu'on fait d'une capture, ou des orphelines.
#[derive(Clone, Debug, PartialEq)]
enum Geste {
    /// Choisir cette capture seule.
    Choisir(PathBuf),
    /// Montrer ce projet dans la grille.
    Voir(Vue),
    /// Y ranger les nouvelles captures.
    RangerIci(Option<String>),
    /// Ouvrir le champ du nom d'un nouveau projet, ou créer celui qu'on y a tapé.
    NommerUnProjet,
    CreerLeProjet,
    /// Déplacer la capture choisie dans ce projet.
    Deplacer(Option<String>),
    /// Ouvrir le dossier d'un projet.
    MontrerLeProjet(Option<String>),
    /// L'ajouter aux captures choisies, ou l'en retirer : ⌘ ou Ctrl et un clic.
    Basculer(PathBuf),
    /// Choisir toutes celles de la grille, de la dernière choisie à celle-ci : ⇧ et un clic.
    Etendre(PathBuf),
    /// Choisir toutes celles que montre la grille : ⌘A ou Ctrl+A.
    ToutChoisir,
    /// Exporter les captures choisies en mode opératoire (issue #67).
    ModeOperatoire,
    Recette,
    Extraire,
    Raccourcir,
    Studio,
    Guides,
    Instant,
    Direct,
    Exemple,
    Relire,
    Diffusion,
    Comparer,
    Copier,
    Glisser,
    Annoter,
    Montrer,
    Jeter,
    Restaurer,
    JeterLesOrphelines,
    Fenetre,
}

/// Ce qui sort de la capture choisie, déjà rendu : on le garde pour le glisser qui suit
/// souvent une copie, ou l'inverse.
struct Preparee {
    visible: PathBuf,
    signature: Option<Signature>,
    /// La configuration avec laquelle elle a été rendue : un autre filigrane la refait.
    generation: u64,
    sortie: Sortie,
    apercu: Vec<u8>,
}

/// Une case de la grille, à sa place.
enum Case {
    Avis { hauteur: f32 },
    Mois { mois: String },
    Capture(usize),
}

mod classement;
mod enregistrements;
mod retenue;
use classement::motif;
pub struct Gestionnaire {
    classement: classement::Panneau,
    ctx: egui::Context,
    forme: Forme,
    /// La fenêtre qui le montre : celle que réveillent la lecture et les aperçus.
    hote: egui::ViewportId,
    /// Son titre : c'est par lui que la plateforme la retrouve pour un glisser.
    titre_hote: String,
    /// La capture ouverte dans l'éditeur : le tiroir la met en évidence, la fenêtre ne la
    /// déplace pas.
    ouverte: Option<PathBuf>,
    /// Le projet que montre la grille de la fenêtre ; le tiroir les montre toutes.
    vue: Vue,
    etagere: enregistrements::Etagere,
    /// Le nom du projet qu'on tape, tant que son champ est ouvert.
    nom_du_projet: Option<String>,
    focaliser_le_nom: bool,
    corbeille: Box<dyn Corbeille + Send>,
    bibliotheque: Bibliotheque,
    inventaire: Option<Arc<Inventaire>>,
    /// Le numéro de la lecture montrée, pour savoir quand refaire le filtre.
    lecture_montree: u64,
    lecture: Option<Receiver<Inventaire>>,
    relire_ensuite: bool,
    /// La bibliothèque, chemin résolu, et les écritures de son registre que montre la dernière
    /// lecture lancée.
    registre_lu: (PathBuf, u64),
    recherche: String,
    /// Les captures qui répondent à la recherche, et pour quelle recherche et quelle lecture.
    filtre: (String, u64, Vec<usize>),
    /// La vue pour laquelle le filtre a été fait.
    vue_du_filtre: Vue,
    /// Les captures choisies dans la fenêtre, dans l'ordre où on les a choisies : la
    /// dernière est celle d'où partent les flèches et ⇧ et un clic. Dans le tiroir, une au
    /// plus.
    choisies: Vec<PathBuf>,
    /// Le dialogue d'export d'un mode opératoire, ouvert.
    mode_operatoire: Option<mode_operatoire::Dialogue>,
    direct: Option<Box<crate::instant::direct::Presentation>>,
    instant: Option<crate::instant::Atelier>,
    /// La relecture, la synthèse ou l'extraction retient la fermeture demandée.
    atelier_retient: bool,
    relecture: Option<Box<crate::relecture::Atelier>>,
    diffusion: Option<Box<crate::diffusion::Atelier>>,
    pub(crate) recette: Option<crate::recette::Atelier>,
    synthese: Option<crate::synthese::Atelier>,
    extraction: Option<crate::extraction::Atelier>,
    studio: Option<crate::studio::Atelier>,
    comparaison: Option<crate::comparaison::Comparaison>,
    /// Le dossier où l'on a exporté le dernier : le prochain s'y propose.
    dossier_d_export: Option<PathBuf>,
    /// Le dialogue qui choisit où exporter le mode opératoire, ouvert.
    choix_du_dossier: Option<Dialogue<()>>,
    apercus: Apercus,
    preparee: Option<Preparee>,
    message: Option<Message>,
    requetes: Vec<Requete>,
    fermer: bool,
    /// Le nombre de colonnes à la dernière image : les flèches haut et bas sautent d'autant.
    colonnes: usize,
    focaliser_la_recherche: bool,
    avait_la_main: bool,
    defiler_vers_la_choisie: bool,
    zone_toile: Option<Rect>,
    /// Le filigrane que portent la copie et l'image visible (ADR 0020).
    configuration: Partage,
    /// Ce qui empêche de lire le texte des captures, que la chaîne fait suivre
    /// (issue #63) : la recherche ne trouve pas ce texte, et elle doit le dire.
    texte_illisible: Option<String>,
}

impl Gestionnaire {
    /// Le gestionnaire de sa fenêtre.
    pub fn new(ctx: &egui::Context, racine: &Path, configuration: Partage) -> Gestionnaire {
        Gestionnaire::creer(
            ctx,
            racine,
            Forme::Fenetre,
            Gestionnaire::identifiant(),
            &titre(),
            configuration,
        )
    }

    /// Le gestionnaire du tiroir de l'éditeur, dont `hote` est la fenêtre.
    pub fn en_tiroir(
        ctx: &egui::Context,
        racine: &Path,
        hote: egui::ViewportId,
        configuration: Partage,
    ) -> Gestionnaire {
        Gestionnaire::creer(ctx, racine, Forme::Tiroir, hote, "", configuration)
    }

    fn creer(
        ctx: &egui::Context,
        racine: &Path,
        forme: Forme,
        hote: egui::ViewportId,
        titre_hote: &str,
        configuration: Partage,
    ) -> Gestionnaire {
        let mut gestionnaire = Gestionnaire {
            classement: Default::default(),
            ctx: ctx.clone(),
            forme,
            hote,
            titre_hote: titre_hote.to_owned(),
            ouverte: None,
            vue: Vue::Toutes,
            etagere: Default::default(),
            nom_du_projet: None,
            focaliser_le_nom: false,
            corbeille: Box::new(CorbeilleDuSysteme),
            bibliotheque: Bibliotheque::a(racine.to_path_buf()),
            inventaire: None,
            lecture_montree: 0,
            lecture: None,
            relire_ensuite: false,
            registre_lu: Default::default(),
            recherche: String::new(),
            filtre: (String::new(), 0, Vec::new()),
            vue_du_filtre: Vue::Toutes,
            choisies: Vec::new(),
            mode_operatoire: None,
            instant: None,
            atelier_retient: false,
            relecture: None,
            diffusion: None,
            direct: None,
            recette: None,
            synthese: None,
            extraction: None,
            studio: None,
            comparaison: None,
            dossier_d_export: None,
            choix_du_dossier: None,
            apercus: Apercus::lancer(ctx, hote, apercus::CADRE),
            preparee: None,
            message: None,
            requetes: Vec::new(),
            fermer: false,
            colonnes: 1,
            focaliser_la_recherche: false,
            avait_la_main: true,
            defiler_vers_la_choisie: false,
            zone_toile: None,
            configuration,
            texte_illisible: None,
        };
        gestionnaire.relire();
        gestionnaire
    }

    pub fn identifiant() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("bibliotheque")
    }

    pub fn fenetre() -> egui::ViewportBuilder {
        apparence::barre_de_titre(
            egui::ViewportBuilder::default()
                .with_title(titre())
                .with_app_id(crate::plateforme::APPLICATION)
                .with_inner_size(taille_de_la_fenetre(apparence::mesures()))
                .with_min_inner_size([620.0, 400.0]),
        )
    }

    /// Relit la bibliothèque sur le disque, hors du fil de l'interface. Une lecture déjà en
    /// cours est suivie d'une autre : elle a pu commencer avant ce qu'on veut voir.
    pub fn relire(&mut self) {
        if self.forme == Forme::Fenetre {
            self.relire_les_enregistrements();
        }
        if self.lecture.is_some() {
            self.relire_ensuite = true;
            return;
        }
        let (envoi, recu) = mpsc::channel();
        let racine = self.bibliotheque.racine().to_path_buf();
        // Compté avant de lire : ce qui s'écrit pendant la lecture en demande une autre.
        let resolue = racine.canonicalize().unwrap_or_else(|_| racine.clone());
        self.registre_lu = (resolue, 0);
        self.registre_a_jour();
        let ctx = self.ctx.clone();
        let hote = self.hote;
        let persister = !self.configuration.profils().confidentiel();
        let aspect = self.classement.visuel || !self.classement.criteres.couleur.is_empty();
        let reconstruire = std::mem::take(&mut self.classement.reconstruire);
        let progression = self.classement.progression.clone();
        progression.store(0, std::sync::atomic::Ordering::Relaxed);
        let lancee = std::thread::Builder::new()
            .name("lecture-de-la-bibliotheque".into())
            .spawn(move || {
                let index = if persister && !reconstruire {
                    crate::catalogue::Index::lire(&racine)
                } else {
                    Default::default()
                };
                let inventaire = Bibliotheque::a(racine).parcourir(
                    Some(index),
                    persister,
                    aspect,
                    |n, total| {
                        progression
                            .store(100 * n / total.max(1), std::sync::atomic::Ordering::Relaxed);
                        if n % 1024 == 0 {
                            ctx.request_repaint_of(hote);
                        }
                    },
                );
                let _ = envoi.send(inventaire);
                ctx.request_repaint_of(hote);
            });
        match lancee {
            Ok(_) => self.lecture = Some(recu),
            Err(e) => self.signaler((tr().bibliotheque.ne_se_relit_pas)(&e.to_string())),
        }
    }

    /// Le registre montré comprend toutes les écritures faites jusqu'ici.
    fn registre_a_jour(&mut self) {
        self.registre_lu.1 = catalogue::ecritures(&self.registre_lu.0);
    }

    /// Ce que la fenêtre demande à la chaîne depuis la dernière fois.
    pub(crate) fn actualisation(&mut self) -> Option<&mut crate::actualisation::Actualisation> {
        self.mode_operatoire.as_mut()?.actualisation()
    }

    /// Une procédure en cours d'enregistrement, pour un essai mené d'ailleurs.
    #[cfg(test)]
    pub(crate) fn enregistrer_une_procedure(&mut self) {
        self.mode_operatoire = Some(crate::mode_operatoire::Dialogue::avec_une_procedure());
    }

    pub(crate) fn demande_de_prise(&mut self) -> Option<crate::selection::Reprise> {
        if let Some(a) = &mut self.recette {
            return a.demande_de_prise();
        }
        if let Some(a) = self.actualisation() {
            return a.demande_de_prise();
        }
        self.comparaison()?.demande_de_prise()
    }

    pub(crate) fn comparaison(&mut self) -> Option<&mut crate::comparaison::Comparaison> {
        self.comparaison.as_mut()
    }

    pub fn requetes(&mut self) -> Vec<Requete> {
        std::mem::take(&mut self.requetes)
    }

    /// Une demande attend que la chaîne la lise.
    pub fn attend_la_chaine(&self) -> bool {
        !self.requetes.is_empty()
    }

    /// Le titre de la fenêtre qui porte le tiroir, tel qu'elle l'a reçu en dernier.
    pub fn titre_de_la_fenetre(&mut self, titre: &str) {
        if self.titre_hote != titre {
            titre.clone_into(&mut self.titre_hote);
        }
    }

    /// La capture ouverte dans l'éditeur : le tiroir la met en évidence, et la fait venir
    /// sous les yeux quand elle change.
    pub fn montrer_l_ouverte(&mut self, visible: Option<&Path>) {
        if self.ouverte.as_deref() != visible {
            self.ouverte = visible.map(Path::to_path_buf);
            self.defiler_vers_la_choisie = self.ouverte.is_some();
        }
    }

    /// La capture ouverte dans l'éditeur, pour la fenêtre : elle ne la déplace pas.
    pub fn ouverte_dans_l_editeur(&mut self, visible: Option<&Path>) {
        self.ouverte = visible.map(Path::to_path_buf);
    }

    /// Ouvre le champ du nom d'un nouveau projet, et lui donne le clavier — *Nouveau
    /// projet…* du menu de l'icône.
    pub fn nommer_un_projet(&mut self) {
        self.faire(Geste::NommerUnProjet);
    }

    /// Ce qui empêche de lire le texte des captures, ou `None` : l'avis en tête de grille le
    /// dit, et ce que dit une recherche qui ne trouve rien (spécification, § 5.5).
    pub fn texte_illisible(&mut self, echec: Option<&str>) {
        if self.texte_illisible.as_deref() != echec {
            self.texte_illisible = echec.map(str::to_owned);
            self.ctx.request_repaint_of(self.hote);
        }
    }

    /// Donne le clavier au champ de recherche.
    pub fn chercher(&mut self) {
        self.focaliser_la_recherche = true;
    }

    /// Le message à dire depuis la dernière fois : le tiroir n'a pas de bandeau à lui,
    /// l'éditeur le montre dans le sien.
    pub fn message(&mut self) -> Option<Message> {
        self.message.take()
    }

    /// La capture que la fenêtre montre choisie, ou celle que le tiroir montre ouverte.
    fn en_evidence(&self) -> Option<&PathBuf> {
        match self.forme {
            Forme::Fenetre => self.choisies.last(),
            Forme::Tiroir => self.ouverte.as_ref(),
        }
    }

    fn dire(&mut self, texte: impl Into<String>) {
        self.message = Some(Message::info(texte));
    }

    fn signaler(&mut self, texte: impl Into<String>) {
        self.message = Some(Message::echec(texte));
    }

    fn recevoir_la_lecture(&mut self) {
        let Some(lecture) = &self.lecture else {
            return;
        };
        let inventaire = match lecture.try_recv() {
            Ok(inventaire) => inventaire,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.lecture = None;
                self.signaler(tr().bibliotheque.lecture_arretee);
                return;
            }
        };
        self.lecture = None;
        self.lecture_montree += 1;
        // Un projet renommé ou supprimé dans le Finder ne se montre plus : la grille revient
        // à toutes les captures plutôt que de rester vide.
        if let Vue::Projet(Some(projet)) = &self.vue
            && !inventaire.projets.contains(projet)
            && !inventaire
                .captures
                .iter()
                .any(|f| f.projet.as_ref() == Some(projet))
        {
            self.vue = Vue::Toutes;
        }
        if !self.choisies.is_empty() {
            let noms: std::collections::HashSet<_> =
                inventaire.captures.iter().map(|f| &f.visible).collect();
            self.choisies.retain(|choisie| noms.contains(choisie));
        }
        if let Some(preparee) = &self.preparee
            && !inventaire
                .captures
                .iter()
                .any(|f| f.visible == preparee.visible && f.signature == preparee.signature)
        {
            self.preparee = None;
        }
        self.inventaire = Some(Arc::new(inventaire));
        if std::mem::take(&mut self.relire_ensuite) {
            self.relire();
        }
    }

    /// Les rangs des captures qui répondent à la recherche, refaits seulement quand la
    /// recherche ou la lecture changent.
    fn filtrer(&mut self) {
        let Some(inventaire) = &self.inventaire else {
            return;
        };
        if self.filtre.0 == self.recherche
            && self.filtre.1 == self.lecture_montree
            && self.vue_du_filtre == self.vue
        {
            if let Some((rangs, selection)) = self.classement.recevoir_filtre() {
                self.filtre.2 = rangs;
                self.choisies = selection;
            }
            return;
        }
        if inventaire.captures.len() >= 5000 {
            self.classement.lancer_filtre(
                Arc::clone(inventaire),
                self.vue.clone(),
                self.recherche.clone(),
                std::mem::take(&mut self.choisies),
                self.ctx.clone(),
                self.hote,
            );
            self.filtre = (self.recherche.clone(), self.lecture_montree, vec![]);
            self.vue_du_filtre = self.vue.clone();
            return;
        }
        self.classement.oublier_filtre(&mut self.choisies);
        let rangs = self
            .classement
            .filtrer(inventaire, &self.vue, &self.recherche);
        // Une capture que la recherche cache n'est plus choisie : la barre agirait sur une
        // image qu'on ne voit pas — la corbeille surtout, et l'export d'un mode opératoire.
        if !self.choisies.is_empty() {
            let visibles: std::collections::HashSet<_> = rangs
                .iter()
                .map(|&i| &inventaire.captures[i].visible)
                .collect();
            self.choisies.retain(|choisie| visibles.contains(choisie));
        }
        self.classement.indexer(&rangs, inventaire);
        self.filtre = (self.recherche.clone(), self.lecture_montree, rangs);
        self.vue_du_filtre = self.vue.clone();
    }

    /// La capture choisie, si elle est seule : ce que la barre copie, glisse, annote ou jette.
    /// Plusieurs captures choisies n'en donnent aucune — la corbeille n'en jetterait qu'une,
    /// sans dire laquelle.
    fn fiche_choisie(&self) -> Option<&Fiche> {
        let [choisie] = self.choisies.as_slice() else {
            return None;
        };
        self.inventaire
            .as_ref()?
            .captures
            .iter()
            .find(|f| &f.visible == choisie)
    }

    // --- Les gestes ------------------------------------------------------------------------

    fn faire(&mut self, geste: Geste) {
        match geste {
            // Le tiroir ne jette rien : la capture jetée pourrait être celle que l'éditeur a
            // ouverte, et l'y enregistrer referait une image visible et un document sans
            // original. Aucun de ses contrôles ne le propose ; ceci tient si l'un venait à
            // le faire.
            Geste::Jeter | Geste::JeterLesOrphelines if self.forme == Forme::Tiroir => {}
            // Ni ne déplace : pour la même raison — la capture déplacée peut être celle
            // de l'éditeur.
            Geste::Deplacer(_) if self.forme == Forme::Tiroir => {}
            Geste::Choisir(visible) => {
                self.choisies = vec![visible];
            }
            Geste::Voir(vue) => self.vue = vue,
            Geste::RangerIci(projet) => self.ranger_ici(projet),
            Geste::NommerUnProjet => {
                self.nom_du_projet.get_or_insert_with(String::new);
                self.focaliser_le_nom = true;
            }
            Geste::CreerLeProjet => self.creer_le_projet(),
            Geste::Deplacer(projet) => self.deplacer_vers(projet),
            Geste::MontrerLeProjet(projet) => {
                let racine = self.bibliotheque.racine();
                let dossier = projet.map_or_else(|| racine.to_path_buf(), |p| racine.join(p));
                let resultat = std::fs::create_dir_all(&dossier)
                    .map_err(|e| textes::deux_points(dossier.display(), e))
                    .and_then(|()| plateforme::ouvrir_dossier(&dossier));
                if let Err(e) = resultat {
                    self.signaler((tr().bibliotheque.dossier_ne_s_ouvre_pas)(&e));
                }
            }
            // Le tiroir n'en choisit qu'une : il ouvre celle qu'on clique.
            Geste::Basculer(visible) | Geste::Etendre(visible) if self.forme == Forme::Tiroir => {
                self.choisies = vec![visible];
            }
            Geste::ToutChoisir
            | Geste::ModeOperatoire
            | Geste::Relire
            | Geste::Diffusion
            | Geste::Exemple
            | Geste::Direct
            | Geste::Instant
            | Geste::Guides
            | Geste::Studio
            | Geste::Recette
            | Geste::Raccourcir
            | Geste::Extraire
                if self.forme == Forme::Tiroir => {}
            Geste::Basculer(visible) => {
                if let Some(rang) = self.choisies.iter().position(|c| c == &visible) {
                    self.choisies.remove(rang);
                } else {
                    self.choisies.push(visible);
                }
            }
            Geste::Etendre(visible) => self.etendre(visible),
            Geste::ToutChoisir => {
                if let Some(inventaire) = &self.inventaire {
                    let ancre = self.choisies.last().cloned();
                    self.choisies = self
                        .filtre
                        .2
                        .iter()
                        .map(|&i| inventaire.captures[i].visible.clone())
                        .filter(|v| Some(v) != ancre.as_ref())
                        .chain(ancre.clone())
                        .collect();
                }
            }
            Geste::Direct => self.presenter(),
            Geste::Diffusion => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().instant.confidentiel);
                } else if self.choisies.len() > 2 {
                    self.signaler(tr().diffusion.impossible);
                } else {
                    self.diffusion = Some(crate::diffusion::Atelier::bibliotheque(
                        &self.configuration,
                        self.bibliotheque.racine(),
                        &self.choisies,
                    ));
                }
            }
            Geste::Relire | Geste::Exemple => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().instant.confidentiel);
                } else {
                    let etapes: Vec<_> = self
                        .inventaire
                        .iter()
                        .flat_map(|inv| inv.captures.iter().rev())
                        .filter(|f| self.choisies.contains(&f.visible))
                        .map(|f| Etape::nouvelle(f.clone(), String::new()))
                        .collect();
                    if etapes.len() != self.choisies.len() {
                        self.signaler(tr().instant.incomplet)
                    } else if geste == Geste::Relire {
                        self.relecture = Some(crate::relecture::Atelier::etapes(
                            &self.configuration,
                            String::new(),
                            etapes,
                        ));
                    } else {
                        self.instant = Some(crate::instant::Atelier::donnees(
                            &self.configuration,
                            String::new(),
                            etapes,
                        ))
                    }
                }
            }
            Geste::Instant => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().instant.confidentiel);
                } else {
                    self.instant = Some(crate::instant::Atelier::nouveau(&self.configuration));
                }
            }
            Geste::Recette => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().recette.confidentiel)
                } else if let Some(p) = self.choisies.first() {
                    let source = |p: &std::path::Path| {
                        crate::comparaison::Source::fichier(p, &self.configuration)
                    };
                    match source(p)
                        .and_then(|a| Ok((a, self.choisies.get(1).map(|p| source(p)).transpose()?)))
                    {
                        Ok((a, b)) => {
                            let mut v = crate::recette::Atelier::nouveau(a, &self.configuration);
                            if let Some(b) = b {
                                v.observer(b)
                            }
                            self.recette = Some(v)
                        }
                        Err(e) => self.signaler(e),
                    }
                }
            }
            Geste::Raccourcir => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().synthese.confidentiel);
                } else {
                    match crate::synthese::Atelier::bibliotheque(&self.choisies) {
                        Ok(a) => self.synthese = Some(a),
                        Err(e) => self.signaler(e),
                    }
                }
            }
            Geste::Extraire => {
                if self.configuration.profils().confidentiel() {
                    self.signaler(tr().extraction.confidentiel);
                } else if let Ok(a) = crate::extraction::Atelier::bibliotheque(&self.choisies) {
                    self.extraction = Some(a)
                } else {
                    self.signaler(tr().extraction.limite)
                }
            }
            Geste::Studio => {
                match crate::studio::Atelier::bibliotheque(&self.choisies, &self.configuration) {
                    Ok(s) => self.studio = Some(s),
                    Err(e) => self.signaler(crate::studio::incident(e)),
                }
            }
            Geste::ModeOperatoire => self.ouvrir_le_mode_operatoire(),
            Geste::Guides => self.mode_operatoire = Some(mode_operatoire::Dialogue::new(vec![])),
            Geste::Comparer => {
                if let [a, b] = self.choisies.as_slice() {
                    let (a, b) = (a.clone(), b.clone());
                    self.comparer_les_fichiers(&a, &b);
                }
            }
            Geste::Copier => self.copier(),
            Geste::Glisser => self.glisser(),
            Geste::Annoter => {
                if let Some(fiche) = self.fiche_choisie() {
                    self.requetes.push(Requete::Annoter(fiche.visible.clone()));
                    // La chaîne lit les demandes de la fenêtre à sa passe à elle ; l'éditeur,
                    // celles du tiroir à la passe qui le dessine.
                    if self.forme == Forme::Fenetre {
                        self.ctx.request_repaint_of(egui::ViewportId::ROOT);
                    }
                }
            }
            Geste::Fenetre => self.requetes.push(Requete::Fenetre),
            Geste::Montrer => {
                // La capture choisie dans son dossier ; sans choix, le dossier de la
                // bibliothèque lui-même.
                let resultat = match self.fiche_choisie() {
                    Some(fiche) => plateforme::montrer_dans_le_dossier(&fiche.visible),
                    None => {
                        let racine = self.bibliotheque.racine();
                        std::fs::create_dir_all(racine)
                            .map_err(|e| textes::deux_points(racine.display(), e))
                            .and_then(|()| plateforme::ouvrir_dossier(racine))
                    }
                };
                if let Err(e) = resultat {
                    self.signaler((tr().bibliotheque.dossier_ne_s_ouvre_pas)(&e));
                }
            }
            Geste::Jeter => self.jeter(),
            Geste::Restaurer => self.restaurer(),
            Geste::JeterLesOrphelines => self.jeter_les_orphelines(),
        }
    }

    /// Rend ce qui sort de la capture choisie, ou reprend ce qui l'a déjà été.
    fn preparer(&mut self) -> Option<&Preparee> {
        let fiche = self.fiche_choisie()?.clone();
        let generation = self.configuration.generation();
        let signature = apercus::signature_protegee(&fiche.visible)?;
        let a_jour = self.preparee.as_ref().is_some_and(|p| {
            p.visible == fiche.visible
                && p.signature == Some(signature)
                && p.generation == generation
        });
        if !a_jour {
            let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
            let preparee = bibliotheque::sortie_de(&fiche, &tampon).and_then(|sortie| {
                let apercu = encoder_png(&reduire_lisse(&sortie.image, [192, 192]))
                    .map_err(|e| e.to_string())?;
                Ok(Preparee {
                    visible: fiche.visible.clone(),
                    signature: apercus::signature_protegee(&fiche.visible),
                    generation,
                    sortie,
                    apercu,
                })
            });
            match preparee {
                Ok(preparee) => {
                    // L'image visible ne portait plus ce que rend son document : elle vient
                    // d'être réécrite, son aperçu aussi doit changer.
                    if std::fs::metadata(&fiche.visible)
                        .ok()
                        .map(|m| (m.len(), m.modified().ok()))
                        != fiche.signature
                    {
                        self.relire();
                    }
                    self.preparee = Some(preparee);
                }
                Err(e) => {
                    self.signaler((tr().bibliotheque.capture_ne_se_lit_pas)(&e));
                    return None;
                }
            }
        }
        self.preparee.as_ref()
    }

    fn copier(&mut self) {
        let ctx = self.ctx.clone();
        let tampon = self.configuration.tampon(SortieDeLImage::Copie);
        let configuration = self.configuration.clone();
        let Some(preparee) = self.preparer() else {
            return;
        };
        match preparee.sortie.copier_controlee(&ctx, &configuration) {
            Ok(texte) => {
                composants::confirmer(&ctx, composants::cle(COPIE));
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
            }
            Err(e) => self.signaler((tr().commun.impossible_de_copier)(&e)),
        }
    }

    fn glisser(&mut self) {
        let configuration = self.configuration.clone();
        let ctx = self.ctx.clone();
        let Some(preparee) = self.preparer() else {
            return;
        };
        if let Err(e) = preparee.sortie.verifier_le_glisser(&configuration) {
            self.signaler(e);
            return;
        }
        // Le glisser-déposer exige un chemin absolu.
        let fichier = std::fs::canonicalize(&preparee.sortie.fichier)
            .unwrap_or_else(|_| preparee.sortie.fichier.clone());
        let apercu = preparee.apercu.clone();
        let titre = self.titre_hote.clone();
        if let Err(e) = plateforme::glisser_depuis(&titre, fichier, apercu, ctx, None) {
            self.signaler((tr().commun.glisser_impossible)(&e));
        }
    }

    /// Ce qui retient `fiche` hors de la corbeille, et si le bilan doit se confirmer d'abord :
    /// le registre la connaît, une suppression s'est arrêtée en route, ou elle est épinglée.
    fn retenue(&self, fiche: &Fiche) -> (Vec<Motif>, bool) {
        let r = self.bibliotheque.racine();
        let Ok(reg) = catalogue::lire(r) else {
            return (vec![Motif::Bibliotheque], true);
        };
        let bilan = Fichiers::de(r, &fiche.visible).and_then(|f| {
            Ok((
                catalogue::bilan(r, &reg, &f)?,
                reg.fiches.contains_key(&f.cle),
            ))
        });
        let Ok((bilan, connue)) = bilan else {
            return (vec![Motif::Illisible], true);
        };
        let mut motifs = bilan.motifs;
        if self.ouverte.as_ref() == Some(&fiche.visible) && !motifs.contains(&Motif::Ouverte) {
            motifs.insert(0, Motif::Ouverte);
        }
        // Épinglée, elle ne part pas d'un coup : le bilan le dit d'abord.
        let epinglee = crate::epingle::atelier::epinglee(&self.ctx, &fiche.visible);
        (motifs, bilan.reprise || connue || epinglee)
    }

    fn jeter(&mut self) {
        let Some(fiche) = self.fiche_choisie().cloned() else {
            return;
        };
        let (motifs, a_confirmer) = self.retenue(&fiche);
        if !motifs.is_empty() || a_confirmer {
            if motifs.is_empty() {
                self.dire(tr().classement.a_confirmer);
            } else {
                self.signaler(dire_les_motifs(&motifs));
            }
            self.classement.ouvrir_nettoyage();
            self.preparer_nettoyage();
            return;
        }
        // La suivante dans la grille prend sa place, ou la précédente au bout.
        let rangs = &self.filtre.2;
        let captures = self.inventaire.as_ref().map(|i| &i.captures);
        let suivante = captures.and_then(|captures| {
            let ici = rangs
                .iter()
                .position(|&i| captures[i].visible == fiche.visible)?;
            rangs
                .get(ici + 1)
                .or_else(|| ici.checked_sub(1).and_then(|p| rangs.get(p)))
                .map(|&i| captures[i].visible.clone())
        });
        match bibliotheque::jeter(&fiche, self.corbeille.as_ref()) {
            Ok(()) => {
                self.dire((tr().bibliotheque.dans_la_corbeille)(&fiche.nom));
                self.choisies = suivante.into_iter().collect();
                self.preparee = None;
            }
            Err(e) => self.signaler((tr().bibliotheque.corbeille_interrompue)(&e)),
        }
        self.relire();
    }

    /// Range les nouvelles captures dans `projet`, et le dit.
    fn ranger_ici(&mut self, projet: Option<String>) {
        let dit = (tr().bibliotheque.nouvelles_vont)(projet.as_deref());
        match self.configuration.choisir_le_projet(projet) {
            Ok(()) => self.dire(dit),
            Err(e) => self.signaler(e),
        }
    }

    /// Crée le projet dont le nom est tapé, le montre, et y range les nouvelles captures.
    fn creer_le_projet(&mut self) {
        let Some(nom) = self.nom_du_projet.take() else {
            return;
        };
        match self.bibliotheque.creer_projet(&nom) {
            Ok(projet) => {
                self.vue = Vue::Projet(Some(projet.clone()));
                self.ranger_ici(Some(projet));
            }
            Err(e) => {
                // Le champ reste ouvert, le nom tapé dedans : on le corrige.
                self.nom_du_projet = Some(nom);
                self.focaliser_le_nom = true;
                self.signaler(e);
            }
        }
        self.relire();
    }

    /// Déplace la capture choisie dans `projet` (ADR 0045) — sauf celle de l'éditeur.
    fn deplacer_vers(&mut self, projet: Option<String>) {
        let Some(fiche) = self.fiche_choisie().cloned() else {
            return;
        };
        if self.ouverte.as_ref() == Some(&fiche.visible) {
            self.signaler(tr().bibliotheque.ouverte_dans_l_editeur);
            return;
        }
        match self.bibliotheque.deplacer(&fiche, projet.as_deref()) {
            Ok(entree) => {
                self.dire((tr().bibliotheque.deplacee)(&fiche.nom, projet.as_deref()));
                self.choisies = vec![entree.visible];
                self.preparee = None;
            }
            Err(e) => self.signaler(e),
        }
        self.relire();
    }

    fn comparer_les_fichiers(&mut self, a: &Path, b: &Path) {
        let source = |p| crate::comparaison::Source::fichier(p, &self.configuration);
        match source(a).and_then(|a| Ok((a, source(b)?))) {
            Ok((a, b)) => {
                self.comparaison = Some(crate::comparaison::Comparaison::nouvelle(
                    a,
                    b,
                    &self.configuration,
                ))
            }
            Err(e) => self.signaler(e),
        }
    }

    fn restaurer(&mut self) {
        let orphelines = self
            .inventaire
            .as_ref()
            .map(|i| i.orphelines.clone())
            .unwrap_or_default();
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let echecs: Vec<String> = orphelines
            .iter()
            .filter_map(|f| bibliotheque::restaurer(f, &tampon).err())
            .collect();
        if echecs.is_empty() {
            self.dire((tr().bibliotheque.images_restaurees)(orphelines.len()));
        } else {
            self.signaler((tr().bibliotheque.restauration_incomplete)(
                &echecs.join(tr().commun.separateur),
            ));
        }
        self.relire();
    }

    fn jeter_les_orphelines(&mut self) {
        let orphelines = self
            .inventaire
            .as_ref()
            .map(|i| i.orphelines.clone())
            .unwrap_or_default();
        let r = self.bibliotheque.racine();
        let reg = catalogue::lire(r);
        let jeter = |f: &Fiche| -> Result<(), String> {
            if Some(&f.visible) == self.ouverte.as_ref() {
                return Err(motif(Motif::Ouverte).into());
            }
            let Ok(reg) = &reg else {
                return Err(motif(Motif::Bibliotheque).into());
            };
            if !reg.fiches.contains_key(&f.cle) {
                return bibliotheque::jeter(f, self.corbeille.as_ref());
            }
            // Le registre la connaît : ses protections valent encore, et sa fiche part avec elle.
            catalogue::modifier(r, |reg| {
                let motifs = catalogue::protections(r, reg, &Fichiers::nouveau(r, &f.cle)?)?;
                if !motifs.is_empty() {
                    return Err(std::io::Error::other(dire_les_motifs(&motifs)));
                }
                bibliotheque::jeter(f, self.corbeille.as_ref()).map_err(std::io::Error::other)?;
                reg.fiches.remove(&f.cle);
                Ok(())
            })
            .map_err(|e| e.to_string())
        };
        let echecs: Vec<String> = orphelines.iter().filter_map(|f| jeter(f).err()).collect();
        if echecs.is_empty() {
            self.dire(tr().bibliotheque.originaux_a_la_corbeille);
        } else {
            self.signaler((tr().bibliotheque.corbeille_incomplete)(
                &echecs.join(tr().commun.separateur),
            ));
        }
        self.relire();
    }

    /// Avance le choix de `pas` captures dans la grille.
    fn deplacer(&mut self, pas: isize) {
        let Some(inventaire) = &self.inventaire else {
            return;
        };
        let rangs = &self.filtre.2;
        if rangs.is_empty() {
            return;
        }
        let ici = self.choisies.last().and_then(|choisie| {
            rangs
                .iter()
                .position(|&i| &inventaire.captures[i].visible == choisie)
        });
        let la = match ici {
            Some(ici) => (ici as isize + pas).clamp(0, rangs.len() as isize - 1) as usize,
            None => 0,
        };
        self.choisies = vec![inventaire.captures[rangs[la]].visible.clone()];
        self.defiler_vers_la_choisie = true;
    }

    /// Choisit les captures de la grille entre la dernière choisie et `visible`, bornes
    /// comprises ; la dernière choisie reste celle d'où part le prochain ⇧ et un clic.
    fn etendre(&mut self, visible: PathBuf) {
        let Some(inventaire) = &self.inventaire else {
            return;
        };
        let rangs = &self.filtre.2;
        let ou = |chemin: &PathBuf| {
            rangs
                .iter()
                .position(|&i| &inventaire.captures[i].visible == chemin)
        };
        let (Some(ancre), Some(la)) = (
            self.choisies
                .last()
                .and_then(|a| ou(a).map(|i| (a.clone(), i))),
            ou(&visible),
        ) else {
            self.choisies = vec![visible];
            return;
        };
        let (ancre, ici) = ancre;
        let (debut, fin) = (ici.min(la), ici.max(la));
        self.choisies = rangs[debut..=fin]
            .iter()
            .map(|&i| inventaire.captures[i].visible.clone())
            .filter(|v| v != &ancre)
            .chain(std::iter::once(ancre.clone()))
            .collect();
    }

    /// Ouvre le dialogue de l'export, sur les captures choisies — de la plus ancienne à la
    /// plus récente : l'ordre où l'on a fait le geste qu'elles montrent, le plus souvent.
    fn ouvrir_le_mode_operatoire(&mut self) {
        let Some(inventaire) = &self.inventaire else {
            return;
        };
        let etapes: Vec<Etape> = inventaire
            .captures
            .iter()
            .rev()
            .filter(|f| self.choisies.contains(&f.visible))
            .map(|fiche| {
                let titre = fiche.application().unwrap_or_else(|| fiche.nom.clone());
                let nom = match quand(fiche) {
                    Some(quand) => format!("{titre} · {quand}"),
                    None => titre,
                };
                Etape::nouvelle(fiche.clone(), nom)
            })
            .collect();
        if !etapes.is_empty() {
            self.mode_operatoire = Some(mode_operatoire::Dialogue::new(etapes));
        }
    }

    /// Le dialogue de l'export, s'il est ouvert : ce qu'on y choisit, et ce que rend
    /// l'export lancé.
    fn suivre_le_mode_operatoire(&mut self, ctx: &egui::Context) {
        let Some(dialogue) = &mut self.mode_operatoire else {
            return;
        };
        match dialogue.recevoir() {
            Some(Ok(dossier)) => {
                let fermait = dialogue.ferme_la_fenetre();
                self.mode_operatoire = None;
                if fermait {
                    self.reprendre_la_fermeture();
                }
                let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
                let texte = configuration::avec_note(
                    tr().mode_operatoire.exporte,
                    &tampon,
                    &(tr().commun.deux_points)("", &dossier.display().to_string()),
                );
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
                // Ce qui vient d'être écrit, sous les yeux : le texte, dans son dossier.
                let texte = dossier.join(ccraft_coeur::TEXTE_DU_MODE_OPERATOIRE);
                if let Err(e) = plateforme::montrer_dans_le_dossier(&texte) {
                    self.signaler((tr().bibliotheque.dossier_ne_s_ouvre_pas)(&e));
                }
                return;
            }
            // L'échec est dans le dialogue, qui reste ouvert avec ce qu'on y a tapé.
            Some(Err(_)) | None => {}
        }
        let Some(inventaire) = &self.inventaire else {
            return;
        };
        let issue = dialogue.afficher(ctx, &mut self.apercus, inventaire, &self.configuration);
        if dialogue.reprend_la_fermeture() {
            self.reprendre_la_fermeture();
            ctx.request_repaint();
        }
        self.repondre_au_mode_operatoire(issue);
        let choisi = dialogues::suivre(&mut self.choix_du_dossier, ctx, Place::Fenetre);
        if let Some(((), Some(parent))) = choisi {
            if let Some(dialogue) = &mut self.mode_operatoire {
                dialogue.lancer(parent.clone(), self.configuration.clone(), ctx, self.hote);
            }
            self.dossier_d_export = Some(parent);
        }
    }

    /// Ce que demande le dialogue de l'export : renoncer, ou choisir où écrire.
    fn repondre_au_mode_operatoire(&mut self, issue: Option<Issue>) {
        let fermait = (self.mode_operatoire.as_ref()).is_some_and(|g| g.ferme_la_fenetre());
        // On choisit déjà où : l'export attend la réponse, et reste celui qu'elle concerne.
        if self.choix_du_dossier.is_some() && !fermait {
            return;
        }
        match issue {
            Some(Issue::Annuler) => {
                self.mode_operatoire = None;
                if fermait {
                    self.reprendre_la_fermeture();
                    self.ctx.request_repaint();
                }
            }
            Some(Issue::Relire) => {
                if let Some(g) = &self.mode_operatoire {
                    self.relecture = Some(crate::relecture::Atelier::etapes(
                        &self.configuration,
                        g.titre.clone(),
                        g.etapes.clone(),
                    ));
                }
            }
            Some(Issue::Exemple) => {
                if let Some(g) = &self.mode_operatoire {
                    self.instant = Some(crate::instant::Atelier::donnees(
                        &self.configuration,
                        g.titre.clone(),
                        g.etapes.clone(),
                    ));
                }
            }
            Some(Issue::Exporter) => {
                // Le dossier du dernier export a pu disparaître : on repart des documents.
                let depart = self
                    .dossier_d_export
                    .clone()
                    .filter(|d| d.is_dir())
                    .or_else(dirs::document_dir);
                let demande = Demande::dossier(tr().mode_operatoire.choisir_le_dossier)
                    .depuis(depart.as_deref());
                self.choix_du_dossier = Some(Dialogue::nouveau(demande, ()));
            }
            None => {}
        }
    }

    fn clavier(&mut self, ctx: &egui::Context) {
        // Le dialogue de l'export a le clavier : Suppr y efface une lettre de la légende,
        // pas la capture choisie derrière lui.
        if self.mode_operatoire.is_some() {
            return;
        }
        let saisie = ctx.egui_wants_keyboard_input();
        let copier = !saisie && ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy)));
        let chercher = ctx
            .input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::F)));
        if chercher {
            self.focaliser_la_recherche = true;
        }
        if copier {
            self.faire(Geste::Copier);
        }
        if saisie {
            return;
        }
        let tout = ctx
            .input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::A)));
        if tout {
            self.faire(Geste::ToutChoisir);
        }
        let (jeter, annoter, gauche, droite, haut, bas, echap) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::Delete)
                    || i.consume_shortcut(&KeyboardShortcut::new(
                        Modifiers::COMMAND,
                        Key::Backspace,
                    )),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                i.consume_key(Modifiers::NONE, Key::ArrowRight),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let colonnes = self.colonnes.max(1) as isize;
        for (oui, pas) in [
            (gauche, -1),
            (droite, 1),
            (haut, -colonnes),
            (bas, colonnes),
        ] {
            if oui {
                self.deplacer(pas);
            }
        }
        if jeter {
            self.faire(Geste::Jeter);
        }
        if annoter {
            self.faire(Geste::Annoter);
        }
        if echap {
            if self.recherche.is_empty() {
                self.choisies.clear();
            } else {
                self.recherche.clear();
            }
        }
    }

    // --- Les vues --------------------------------------------------------------------------

    /// La tête de la fenêtre : la recherche, et ce qu'on fait de la capture choisie, la copie en
    /// bouton plein comme dans l'éditeur.
    fn tete(&mut self, ctx: &egui::Context) -> chrome::Tete {
        let libre = self.mode_operatoire.is_none();
        let choisie = libre && self.fiche_choisie().is_some();
        let a_exporter = libre && !self.choisies.is_empty();
        let cmd = |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let jeter = touche_de_la_corbeille();
        let b = &tr().bibliotheque;
        chrome::Tete {
            // Au-dessus des captures, pas de la colonne.
            alignee_sur: largeur_des_projets(apparence::mesures()) + MARGE,
            recherche: chrome::Recherche {
                cle: RECHERCHE,
                texte: self.recherche.clone(),
                invite: b.invite_de_recherche.into(),
                focaliser: std::mem::take(&mut self.focaliser_la_recherche),
            },
            // Montrer dans le Finder est au clic droit, et une capture se glisse par son image.
            gestes: vec![
                Element::Groupe(Groupe::new(
                    GESTES,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Supprimer, b.mettre_a_la_corbeille)
                            .permis(choisie)
                            .raccourci(Some(jeter.into())),
                        chrome::Article::new(Icone::Crayon, b.annoter_dans_l_editeur)
                            .permis(choisie)
                            .raccourci(Some("↩".into())),
                        chrome::Article::new(Icone::Exporter, tr().mode_operatoire.exporter)
                            .permis(a_exporter),
                        chrome::Article::new(Icone::Images, tr().comparaison.comparer)
                            .permis(libre && self.choisies.len() == 2),
                        chrome::Article::new(Icone::Dossier, tr().mode_operatoire.guides)
                            .permis(libre && self.inventaire.is_some()),
                        chrome::Article::new(Icone::Viseur, tr().instant.titre).permis(libre),
                        chrome::Article::new(Icone::Ecran, tr().direct.titre).permis(libre),
                        chrome::Article::new(Icone::MasquageAssiste, tr().exemple.titre)
                            .permis(libre),
                    ],
                )),
                Element::Principal {
                    cle: COPIER,
                    icone: Icone::Copier,
                    texte: tr().commun.copier.into(),
                    detail: tr().commun.copier_l_image.into(),
                    raccourci: Some(cmd(Key::C)),
                    permis: choisie,
                    confirmation: Some(COPIE),
                },
            ],
        }
    }

    /// Les gestes que demande ce que la tête a reçu.
    fn gestes_de_la_tete(&mut self, evenements: Vec<Evenement>) -> Vec<Geste> {
        let mut gestes = Vec::new();
        if self.mode_operatoire.is_some() {
            return gestes;
        }
        for evenement in evenements {
            match evenement {
                Evenement::Texte {
                    cle: RECHERCHE,
                    texte,
                } => self.recherche = texte,
                Evenement::Clic { cle: GESTES, index } => gestes.push(match index {
                    0 => Geste::Jeter,
                    1 => Geste::Annoter,
                    3 => Geste::Comparer,
                    4 => Geste::Guides,
                    5 => Geste::Instant,
                    6 => Geste::Direct,
                    7 => Geste::Exemple,
                    _ => Geste::ModeOperatoire,
                }),
                Evenement::Clic { cle: COPIER, .. } => gestes.push(Geste::Copier),
                _ => {}
            }
        }
        gestes
    }

    /// La rangée du haut du tiroir : la recherche, et de quoi ouvrir la fenêtre de la
    /// bibliothèque — la corbeille, les originaux sans image.
    fn entete_du_tiroir(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        let mut gestes = Vec::new();
        let rangee = ui.max_rect().shrink2(Vec2::new(MARGE_DU_TIROIR, 0.0));
        let a_droite = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::right_to_left(Align::Center));
        let debut_droite = ui
            .scope_builder(a_droite, |ui| {
                if composants::bouton_icone(
                    ui,
                    Icone::Fenetre,
                    false,
                    true,
                    tr().bibliotheque.ouvrir_la_fenetre,
                    None,
                )
                .clicked()
                {
                    gestes.push(Geste::Fenetre);
                }
                ui.min_rect().left()
            })
            .inner;
        let demi = 16.0;
        let champ = Rect::from_min_max(
            Pos2::new(rangee.left(), rangee.center().y - demi),
            Pos2::new(debut_droite - 6.0, rangee.center().y + demi),
        );
        self.champ_de_recherche(ui, champ, tr().bibliotheque.chercher);
        gestes
    }

    /// Le champ de recherche, dans `champ`, à la façon du système : une loupe, la saisie,
    /// et une croix qui l'efface.
    fn champ_de_recherche(&mut self, ui: &mut egui::Ui, champ: Rect, indication: &str) {
        let ctx = ui.ctx().clone();
        let reponse = composants::champ_de_recherche(
            ui,
            champ,
            &mut self.recherche,
            Id::unique(("recherche-de-la-bibliotheque", self.forme)),
            indication,
        );
        if std::mem::take(&mut self.focaliser_la_recherche) {
            reponse.request_focus();
        }
        if reponse.has_focus() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.recherche.clear();
        }
    }

    /// Le pied de la fenêtre : la capture choisie — ou ce que contient la grille —, et au bout les
    /// touches qui n'ont pas leur bouton en tête, si elles tiennent.
    fn pied(&self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let b = &tr().bibliotheque;
        let ctx = ui.ctx().clone();
        let cadre = ui.max_rect();
        composants::filet(ui.painter(), cadre.x_range(), cadre.top());
        let rangee = cadre.shrink2(Vec2::new(MARGE, 0.0));
        let petit = apparence::mesures().petit;
        let y = rangee.center().y;
        let ecrit = |texte: &str, police, couleur, largeur| {
            composants::ligne_coupee(&ctx, texte, police, couleur, largeur)
        };
        let simple = FontId::proportional(petit);
        let poser = |galee: Arc<egui::Galley>, x: f32| {
            let coin = Pos2::new(x, y - galee.size().y / 2.0);
            let fin = x + galee.size().x;
            ui.painter().galley(coin, galee, j.texte);
            fin
        };

        // Ce qu'on a sous les yeux. Le nom d'abord : c'est le détail qui se coupe.
        let enregistrements = self.vue == Vue::Enregistrements;
        let (premier, second) = if enregistrements {
            self.etat_des_enregistrements()
        } else {
            self.etat_de_la_grille()
        };
        let nom = ecrit(&premier, apparence::gras(petit), j.texte, rangee.width());
        let touches = if enregistrements {
            vec![("↩".to_owned(), tr().enregistrement.lire)]
        } else {
            vec![
                (
                    ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::A)),
                    b.tout_choisir,
                ),
                ("↩".to_owned(), tr().commun.annoter),
            ]
        };
        let touches: Vec<_> = touches
            .iter()
            .map(|(touche, nom)| {
                let large = flottant::largeur_de_la_touche(&ctx, touche);
                let nom = ecrit(nom, simple.clone(), j.texte_second, f32::INFINITY);
                (touche, large, nom)
            })
            .collect();
        let prises: f32 = touches
            .iter()
            .map(|(_, l, nom)| l + 7.0 + nom.size().x)
            .sum();
        let prises = prises + 16.0 * (touches.len() - 1) as f32;
        let mut fin = rangee.right();
        if nom.size().x + prises + 160.0 < rangee.width() {
            let mut x = rangee.right() - prises;
            fin = x - 18.0;
            for (touche, large, nom) in touches {
                flottant::touche(ui.painter(), Pos2::new(x, y), touche, j.texte);
                x = poser(nom, x + large + 7.0) + 16.0;
            }
        }
        let mut x = poser(nom, rangee.left());
        let lecture = (self.lecture.is_some() && self.inventaire.is_some()).then_some(b.lecture);
        for texte in [second.as_str(), lecture.unwrap_or_default()] {
            let libre = fin - x - 10.0;
            if !texte.is_empty() && libre > 60.0 {
                x = poser(
                    ecrit(texte, simple.clone(), j.texte_second, libre),
                    x + 10.0,
                );
            }
        }
    }

    /// Ce que dit le pied : la capture choisie et ce qu'on en sait, ou combien la grille en
    /// montre et où elles sont.
    fn etat_de_la_grille(&self) -> (String, String) {
        let b = &tr().bibliotheque;
        if let Some(fiche) = self.fiche_choisie() {
            let mut details = Vec::new();
            if let Some(projet) = &fiche.projet {
                details.push(projet.clone());
            }
            if let Some((l, h)) = fiche.dimensions {
                details.push(format!("{l} × {h} px"));
            }
            match (
                fiche.application(),
                fiche.provenance.as_ref().and_then(|p| p.fenetre.clone()),
            ) {
                (Some(a), Some(f)) => details.push(format!("{a} — {f}")),
                (Some(a), None) => details.push(a),
                (None, Some(f)) => details.push(f),
                (None, None) => {}
            }
            details.push(match (&fiche.probleme, fiche.avec_document) {
                (Some(probleme), _) => probleme.clone(),
                (None, true) => nombre_d_annotations(fiche.annotations),
                (None, false) => b.sans_document_detail.to_owned(),
            });
            let nom = fiche
                .visible
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            return (nom, details.join("  ·  "));
        }
        if self.choisies.len() > 1 {
            return ((b.captures_choisies)(self.choisies.len()), String::new());
        }
        let Some(inventaire) = &self.inventaire else {
            return (b.lecture.to_owned(), String::new());
        };
        let racine = self.bibliotheque.racine().display().to_string();
        (self.nombre_montre(inventaire), racine)
    }

    /// Combien la grille montre de captures, texte cherché ou filtre, et ce que la recherche
    /// ne voit pas encore.
    fn nombre_montre(&self, inventaire: &Inventaire) -> String {
        let b = &tr().bibliotheque;
        let total = match self.forme {
            Forme::Fenetre => inventaire
                .captures
                .iter()
                .filter(|f| self.vue.montre(f))
                .count(),
            Forme::Tiroir => inventaire.captures.len(),
        };
        let mut texte = (b.nombre_de_captures)(total);
        let cherche = !self.recherche.trim().is_empty();
        if cherche || self.classement.filtree() {
            texte.push_str(&(b.affichees)(self.filtre.2.len()));
        }
        if cherche {
            let a_lire = textes_a_lire(inventaire);
            if a_lire > 0 {
                texte.push_str(&(b.texte_a_lire_court)(a_lire));
            }
        }
        texte
    }

    /// Le pied du tiroir, étroit : le nombre de captures ; celle qui est ouverte, l'éditeur la
    /// décrit.
    fn pied_du_tiroir(&self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let rangee = ui.max_rect().shrink2(Vec2::new(MARGE_DU_TIROIR, 0.0));
        let texte = match &self.inventaire {
            Some(inventaire) if self.lecture.is_none() => self.nombre_montre(inventaire),
            _ => tr().bibliotheque.lecture.to_owned(),
        };
        let police = FontId::proportional(apparence::mesures().petit);
        let largeur = rangee.width();
        let galee = composants::ligne_coupee(ui.ctx(), &texte, police, j.texte_second, largeur);
        let haut = rangee.center().y - galee.size().y / 2.0;
        ui.painter()
            .galley(Pos2::new(rangee.left(), haut), galee, j.texte_second);
    }

    /// Les rangées de la colonne des projets et leur nombre de captures : toutes, celles sans
    /// projet, puis chaque projet — celui en cours compris, même si son dossier a disparu :
    /// la capture suivante le recrée.
    fn rangees_des_projets(&self, en_cours: Option<&str>) -> Vec<(Vue, usize)> {
        let Some(inventaire) = &self.inventaire else {
            return Vec::new();
        };
        let mut noms = inventaire.projets.clone();
        if let Some(projet) = en_cours
            && !noms.iter().any(|n| n == projet)
        {
            noms.push(projet.to_owned());
            noms.sort_by(|a, b| bibliotheque::ordre_des_projets(a, b));
        }
        let nombres = &inventaire.par_projet;
        let mut rangees = vec![
            (Vue::Toutes, inventaire.captures.len()),
            (Vue::Projet(None), nombres.get(&None).copied().unwrap_or(0)),
        ];
        for nom in noms {
            let n = nombres.get(&Some(nom.clone())).copied().unwrap_or(0);
            rangees.push((Vue::Projet(Some(nom)), n));
        }
        rangees
    }

    /// La colonne des projets de la fenêtre (issue #68, ADR 0045) : ce que montre la grille,
    /// le champ d'un nouveau projet, et, en bas, où vont les nouvelles captures.
    fn colonne_des_projets(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        let j = apparence::jetons();
        let m = apparence::mesures();
        let b = &tr().bibliotheque;
        let en_cours = self.configuration.projet();
        let mut gestes = Vec::new();

        // Le pied, d'abord, de bas en haut : la liste prend ce qui reste.
        let pied = ui
            .with_layout(Layout::bottom_up(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.add(
                    egui::Label::new(
                        RichText::new((b.nouvelles_captures)(en_cours.as_deref()))
                            .size(m.petit)
                            .color(j.texte_second),
                    )
                    .truncate(),
                );
                if let Vue::Projet(projet) = &self.vue
                    && projet != &en_cours
                    && composants::bouton_secondaire(ui, b.ranger_ici).clicked()
                {
                    gestes.push(Geste::RangerIci(projet.clone()));
                }
                ui.separator();
                ui.min_rect().height()
            })
            .inner;

        let liste = Rect::from_min_max(
            ui.max_rect().min,
            Pos2::new(ui.max_rect().right(), ui.max_rect().bottom() - pied),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(liste)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(m.bouton.y);
                    ui.add_space(6.0);
                    ui.label(RichText::new(b.projets).size(m.petit).color(j.texte_second));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if composants::bouton_icone(
                            ui,
                            Icone::Plus,
                            false,
                            true,
                            b.nouveau_projet,
                            None,
                        )
                        .clicked()
                        {
                            gestes.push(Geste::NommerUnProjet);
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let mut rangees = self.rangees_des_projets(en_cours.as_deref());
                        let apres_toutes = rangees.len().min(1);
                        let nombre = self.nombre_d_enregistrements();
                        rangees.insert(apres_toutes, (Vue::Enregistrements, nombre));
                        for (vue, nombre) in rangees {
                            let projet = match &vue {
                                Vue::Toutes | Vue::Enregistrements => None,
                                Vue::Projet(p) => Some(p.clone()),
                            };
                            let ici = projet.as_ref() == Some(&en_cours);
                            let nom = match &vue {
                                Vue::Toutes => b.toutes_les_captures,
                                Vue::Enregistrements => tr().enregistrement.nom,
                                Vue::Projet(None) => b.sans_projet,
                                Vue::Projet(Some(p)) => p.as_str(),
                            };
                            let choisie = self.vue == vue;
                            let icone = icone_de_la_vue(&vue);
                            let reponse = rangee_de_projet(ui, icone, nom, nombre, choisie, ici);
                            let reponse = if ici {
                                reponse.on_hover_text(b.vont_ici)
                            } else {
                                reponse
                            };
                            if reponse.clicked() {
                                gestes.push(Geste::Voir(vue.clone()));
                            }
                            if let Some(projet) = projet {
                                reponse.context_menu(|ui| {
                                    if ui
                                        .add_enabled(!ici, egui::Button::new(b.ranger_ici))
                                        .clicked()
                                    {
                                        gestes.push(Geste::RangerIci(projet.clone()));
                                        ui.close();
                                    }
                                    if ui.button(nom_du_gestionnaire_de_fichiers()).clicked() {
                                        gestes.push(Geste::MontrerLeProjet(projet.clone()));
                                        ui.close();
                                    }
                                });
                            }
                        }
                        if self.nom_du_projet.is_some() {
                            ui.add_space(4.0);
                            gestes.extend(self.champ_du_projet(ui));
                        }
                    });
            },
        );
        gestes
    }

    /// Le champ du nom d'un nouveau projet : `Entrée` le crée, `Échap` y renonce.
    fn champ_du_projet(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        let b = &tr().bibliotheque;
        let Some(nom) = &mut self.nom_du_projet else {
            return Vec::new();
        };
        let id = Id::unique("nom-du-nouveau-projet");
        let focalise = ui.memory(|mem| mem.has_focus(id));
        let reponse = composants::cadre_de_champ(focalise)
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(nom)
                        .id(id)
                        .frame(Frame::NONE)
                        .hint_text(b.nom_du_projet)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner;
        if std::mem::take(&mut self.focaliser_le_nom) {
            reponse.request_focus();
        }
        let mut gestes = Vec::new();
        if reponse.lost_focus() {
            let (entree, echap) =
                ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            if entree && !nom.trim().is_empty() {
                gestes.push(Geste::CreerLeProjet);
            } else if echap || nom.trim().is_empty() {
                self.nom_du_projet = None;
            }
        }
        gestes
    }

    /// Le milieu de la fenêtre : la grille, ou ce qui en tient lieu.
    fn toile(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        self.zone_toile = Some(ui.max_rect());
        let j = apparence::jetons();
        let Some(inventaire) = &self.inventaire else {
            centre(
                ui,
                &j,
                Icone::Image,
                tr().bibliotheque.lecture_de_la_bibliotheque,
                "",
            );
            return Vec::new();
        };
        if self.classement.calcul_en_cours() {
            centre(ui, &j, Icone::Chercher, tr().classement.analyse, "");
            return Vec::new();
        }
        if inventaire.captures.is_empty()
            && inventaire.orphelines.is_empty()
            && inventaire.echecs.is_empty()
            && self.vue == Vue::Toutes
        {
            centre(
                ui,
                &j,
                Icone::Image,
                tr().bibliotheque.aucune_capture,
                &(tr().bibliotheque.aucune_capture_detail)(&raccourci::etiquette()),
            );
            return Vec::new();
        }
        let sans_recherche = self.recherche.trim().is_empty();
        if self.filtre.2.is_empty() && self.classement.filtree() {
            let t = &tr().classement;
            centre(
                ui,
                &j,
                Icone::Chercher,
                t.aucun,
                if self.classement.partiels > 0 {
                    t.partiels
                } else {
                    ""
                },
            );
            return Vec::new();
        }
        if let Vue::Projet(projet) = &self.vue
            && self.filtre.2.is_empty()
            && sans_recherche
            && inventaire.orphelines.is_empty()
            && inventaire.echecs.is_empty()
        {
            centre(
                ui,
                &j,
                Icone::Image,
                &(tr().bibliotheque.projet_vide)(projet.as_deref()),
                tr().bibliotheque.projet_vide_detail,
            );
            return Vec::new();
        }
        if self.filtre.2.is_empty() && !sans_recherche && !inventaire.captures.is_empty() {
            let detail = portee_de_la_recherche(inventaire, self.texte_illisible.as_deref());
            centre(
                ui,
                &j,
                Icone::Chercher,
                &(tr().bibliotheque.rien_ne_repond)(self.recherche.trim()),
                &detail,
            );
            return Vec::new();
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| self.grille(ui))
            .inner
    }

    fn grille(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        let ppp = ctx.pixels_per_point();
        let Some(inventaire) = &self.inventaire else {
            return Vec::new();
        };
        let forme = self.forme;
        let (marge, ecart, entete_du_mois) = match forme {
            Forme::Fenetre => (MARGE, ECART, ENTETE_MOIS),
            Forme::Tiroir => (MARGE_DU_TIROIR, ECART_DU_TIROIR, ENTETE_MOIS_DU_TIROIR),
        };
        let largeur = ui.available_width();
        let utile = largeur - 2.0 * marge;
        let liste = self.classement.vue == classement::VueCatalogue::Liste;
        let taille = self.classement.taille.unwrap_or(TUILE_MIN);
        let colonnes = if liste {
            1
        } else {
            (((utile + ecart.x) / (taille + ecart.x)).floor() as usize).max(1)
        };
        let large = (utile - (colonnes - 1) as f32 * ecart.x) / colonnes as f32;
        // Un nombre entier de points : les images d'une rangée ont toutes la même largeur.
        let case = if liste {
            Vec2::new(utile, (taille * 0.32).clamp(48., 96.))
        } else {
            taille_de_tuile(large.min(taille + 44.).floor(), forme)
        };
        self.colonnes = colonnes;

        // L'avis, en tête : ce qui ne se lit pas, et les originaux sans image visible.
        let avis = texte_de_l_avis(
            inventaire,
            self.recherche.trim().is_empty(),
            forme,
            self.texte_illisible.as_deref(),
        );
        let largeur_avis = utile.min(760.0);
        let galee_avis = avis.as_ref().map(|texte| {
            ctx.fonts_mut(|f| {
                f.layout(
                    texte.clone(),
                    FontId::proportional(apparence::mesures().texte),
                    j.texte,
                    largeur_avis - 14.0 - 20.0 - 12.0 - 14.0,
                )
            })
        });

        // Où va chaque case : on les place toutes, on ne dessine que celles qu'on voit.
        let mut cases: Vec<(Rect, Case)> = Vec::new();
        let mut y = match forme {
            Forme::Fenetre => 8.0,
            Forme::Tiroir => 0.0,
        };
        if let Some(galee) = &galee_avis {
            let boutons = !inventaire.orphelines.is_empty() && self.recherche.trim().is_empty();
            let hauteur = 14.0 + galee.size().y + if boutons { 10.0 + 28.0 } else { 0.0 } + 14.0;
            cases.push((
                Rect::from_min_size(Pos2::new(marge, y), Vec2::new(largeur_avis, hauteur)),
                Case::Avis { hauteur },
            ));
            y += hauteur + 8.0;
        }
        let rangs = &self.filtre.2;
        let cible = self
            .en_evidence()
            .and_then(|p| self.classement.positions.get(p))
            .copied();
        let ancre = self
            .classement
            .ancre
            .take()
            .and_then(|p| self.classement.positions.get(&p).copied());
        let deb = ui.clip_rect().top() - ui.cursor().min.y;
        let bas = deb + ui.clip_rect().height();
        let premiere =
            |v: f32| ((v / (case.y + ecart.y)).floor().max(0.) as usize).saturating_mul(colonnes);
        for &(i, fin) in &self.classement.sections {
            let mois = &inventaire.captures[rangs[i]].mois;
            cases.push((
                Rect::from_min_size(Pos2::new(marge, y), Vec2::new(utile, entete_du_mois)),
                Case::Mois { mois: mois.clone() },
            ));
            y += entete_du_mois;
            let debut = (i + premiere(deb - y)).min(fin);
            let stop = (i + premiere(bas - y) + colonnes).min(fin);
            for k in (debut..stop)
                .chain(cible.filter(|&k| {
                    self.defiler_vers_la_choisie
                        && (i..fin).contains(&k)
                        && !(debut..stop).contains(&k)
                }))
                .chain(ancre.filter(|&k| (i..fin).contains(&k) && !(debut..stop).contains(&k)))
            {
                let rang = rangs[k];
                let n = k - i;
                let (ligne, colonne) = (n / colonnes, n % colonnes);
                let coin = Pos2::new(
                    marge + colonne as f32 * (case.x + ecart.x),
                    y + ligne as f32 * (case.y + ecart.y),
                );
                cases.push((Rect::from_min_size(coin, case), Case::Capture(rang)));
            }
            let lignes = (fin - i).div_ceil(colonnes);
            y += lignes as f32 * (case.y + ecart.y);
        }
        let (cadre, _) = ui.allocate_exact_size(Vec2::new(largeur, y + marge), Sense::hover());
        let origine = cadre.min.to_vec2();

        let mut gestes = Vec::new();
        // Où déplacer une capture, au clic droit de la fenêtre : le projet en cours compris.
        let projets = match forme {
            Forme::Fenetre => {
                let en_cours = self.configuration.projet();
                let mut projets = inventaire.projets.clone();
                if let Some(p) = en_cours
                    && !projets.contains(&p)
                {
                    projets.push(p);
                    projets.sort_by(|a, b| bibliotheque::ordre_des_projets(a, b));
                }
                projets
            }
            Forme::Tiroir => Vec::new(),
        };
        let defiler = std::mem::take(&mut self.defiler_vers_la_choisie);
        let en_evidence = self.en_evidence().cloned();
        let plusieurs = forme == Forme::Fenetre && self.choisies.len() > 1;
        let mut premiere_visible = None;
        let selection: std::collections::HashSet<_> = self.choisies.iter().collect();
        for (rect, quoi) in &cases {
            let rect = rect.translate(origine);
            match quoi {
                Case::Capture(rang) => {
                    let fiche = &inventaire.captures[*rang];
                    let choisie = match forme {
                        Forme::Fenetre => selection.contains(&fiche.visible),
                        Forme::Tiroir => en_evidence.as_ref() == Some(&fiche.visible),
                    };
                    if en_evidence.as_ref() == Some(&fiche.visible) && defiler {
                        ui.scroll_to_rect(rect.expand(ecart.y), None);
                    } else if ancre.is_some_and(|k| rangs[k] == *rang) {
                        ui.scroll_to_rect(rect, Some(Align::Min));
                    }
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    premiere_visible.get_or_insert_with(|| fiche.visible.clone());
                    let apercu = fiche
                        .signature
                        .map(|s| self.apercus.apercu(&fiche.visible, s));
                    let parmi = plusieurs && choisie;
                    gestes.extend(tuile(
                        ui,
                        &j,
                        ppp,
                        rect,
                        fiche,
                        choisie,
                        parmi,
                        apercu,
                        forme,
                        &projets,
                        liste,
                        inventaire.registre.fiches.get(&fiche.cle),
                        self.classement.couvertures.get(&fiche.id).copied(),
                    ));
                }
                Case::Mois { mois } => {
                    if ui.is_rect_visible(rect) {
                        entete(ui, &j, rect, mois, forme);
                    }
                }
                Case::Avis { hauteur } => {
                    if let Some(galee) = &galee_avis
                        && ui.is_rect_visible(rect)
                    {
                        let boutons =
                            !inventaire.orphelines.is_empty() && self.recherche.trim().is_empty();
                        gestes.extend(dessiner_l_avis(
                            ui,
                            &j,
                            rect,
                            *hauteur,
                            Arc::clone(galee),
                            boutons,
                            forme,
                        ));
                    }
                }
            }
        }
        self.classement.premiere = premiere_visible;
        gestes
    }

    pub(crate) fn presenter(&mut self) {
        if self.configuration.profils().confidentiel() {
            self.signaler(tr().direct.confidentiel);
        } else if let Some(p) = &mut self.direct {
            p.suspendre();
        } else if self.instant.is_none() && self.recette.is_none() {
            self.direct = Some(Box::new(crate::instant::direct::Presentation::nouvelle(
                &self.configuration,
            )));
        }
    }

    /// Dessine la fenêtre. Rend faux quand elle doit se fermer.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> bool {
        self.dessiner(ui);
        self.suivre_l_atelier();
        !self.fermer
    }

    /// Dessine la page ouverte à la place de la bibliothèque, s'il y en a une.
    fn page(&mut self, ui: &mut egui::Ui) -> Option<()> {
        if self.page_de_la_lecture(ui) {
            return Some(());
        }
        let ctx = ui.ctx().clone();
        if let Some(a) = &mut self.relecture {
            if self.fermer
                || !egui::CentralPanel::default()
                    .show(ui, |ui| a.afficher(ui, &self.configuration))
                    .inner
            {
                self.relecture = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(a) = &mut self.diffusion {
            if self.fermer
                || !egui::CentralPanel::default()
                    .show(ui, |ui| a.afficher(ui, &self.configuration))
                    .inner
            {
                self.diffusion = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(a) = &mut self.instant {
            if self.fermer
                || !egui::CentralPanel::default()
                    .show(ui, |ui| a.afficher(ui, &self.configuration))
                    .inner
            {
                let fermait = a.ferme_la_fenetre();
                self.instant = None;
                if fermait {
                    self.reprendre_la_fermeture();
                }
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(p) = &mut self.direct {
            use crate::instant::direct::Suite;
            let suite = if self.fermer {
                Suite::Fermer
            } else {
                egui::CentralPanel::default()
                    .show(ui, |ui| p.afficher(ui, &self.configuration))
                    .inner
            };
            match suite {
                Suite::Fermer => {
                    let fermait = p.ferme_la_fenetre();
                    self.direct = None;
                    if fermait {
                        self.reprendre_la_fermeture();
                    }
                }
                Suite::Demo(a) => self.instant = Some(*a),
                Suite::Attendre => return Some(()),
            }
            ctx.request_repaint();
            return Some(());
        }
        if let Some(a) = &mut self.recette {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.recette = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if self.configuration.profils().confidentiel() {
            self.synthese = None;
        }
        if let Some(a) = &mut self.synthese {
            if !egui::CentralPanel::default()
                .show(ui, |ui| a.afficher(ui, &self.configuration))
                .inner
            {
                self.synthese = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(v) = &mut self.extraction {
            if !egui::CentralPanel::default()
                .show(ui, |ui| v.afficher(ui, &self.configuration, None))
                .inner
            {
                self.extraction = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(v) = &mut self.studio {
            let retenu = v.retenu();
            if !egui::CentralPanel::default()
                .show(ui, |ui| v.afficher(ui, &self.configuration))
                .inner
            {
                self.studio = None;
                // Abandonnée quand la fenêtre se fermait : elle se ferme.
                if retenu {
                    self.reprendre_la_fermeture();
                }
                ctx.request_repaint();
            }
            return Some(());
        }
        if let Some(v) = &mut self.comparaison {
            if !v.afficher(ui, &self.configuration) {
                self.comparaison = None;
                ctx.request_repaint();
            }
            return Some(());
        }
        if self.rapide(ui) {
            return Some(());
        }
        None
    }

    fn dessiner(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.retient_la_fermeture() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else {
                self.fermer = true;
            }
        }
        self.suivre_le_disque(&ctx);
        if chrome::page(ui, |ui| self.page(ui)).is_some() {
            return;
        }
        let enregistrements = self.vue == Vue::Enregistrements;
        if enregistrements {
            self.clavier_des_enregistrements(&ctx);
        } else {
            self.clavier(&ctx);
        }
        plateforme::fondre_les_barres_de_titre();
        flottant::poser_la_fenetre(ui.painter(), ui.max_rect());
        let tete = if enregistrements {
            self.tete_des_enregistrements(&ctx)
        } else {
            self.tete(&ctx)
        };
        let mut evenements = Vec::new();
        egui::Panel::top("tete-de-la-bibliotheque")
            .exact_size(chrome::HAUTEUR_DE_TETE)
            .show_separator_line(false)
            .frame(Frame::new())
            .show(ui, |ui| evenements = chrome::dessiner_tete(ui, &tete));
        let mut gestes = Vec::new();
        if enregistrements {
            self.actes_de_la_tete(evenements);
        } else {
            gestes = self.gestes_de_la_tete(evenements);
        }
        egui::Panel::left("projets-de-la-bibliotheque")
            .exact_size(largeur_des_projets(apparence::mesures()))
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin::symmetric(AIR_DES_PROJETS as i8, 4)))
            .show(ui, |ui| gestes.extend(self.colonne_des_projets(ui)));
        flottant::poser_la_toile(ui.painter(), ui.available_rect_before_wrap(), true);
        self.question_de_la_saisie(ui);
        egui::Panel::bottom("pied-de-la-bibliotheque")
            .exact_size(chrome::HAUTEUR_DE_PIED)
            .show_separator_line(false)
            .frame(Frame::new())
            .show(ui, |ui| self.pied(ui));
        // Le classement et ses outils ne connaissent que les captures.
        if !enregistrements {
            self.outils_catalogue(ui);
        }
        egui::CentralPanel::default()
            .frame(Frame::new())
            .show(ui, |ui| {
                if enregistrements {
                    self.toile_des_enregistrements(ui);
                } else {
                    gestes.extend(self.toile(ui));
                }
            });
        for geste in gestes {
            self.faire(geste);
        }
        self.suivre_le_mode_operatoire(&ctx);
        if let Some(zone) = self.zone_toile {
            composants::bandeau(&ctx, zone, &mut self.message, "bibliotheque");
        }
    }

    /// Dessine le tiroir dans `ui`, la colonne que l'éditeur lui donne. Le clavier reste à
    /// l'éditeur — `Suppr`, `Échap`, `⌘C` y agissent sur l'annotation et l'image ouverte —,
    /// sauf quand le champ de recherche l'a ; ses messages, l'éditeur les reprend par
    /// [`Gestionnaire::message`].
    pub fn afficher_en_tiroir(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.suivre_le_disque(&ctx);
        // Sans fond : il se pose sur celui de la fenêtre de l'éditeur.
        let chrome = Frame::new();
        let mut gestes = Vec::new();
        egui::Panel::top("entete-du-tiroir")
            .exact_size(HAUTEUR_ENTETE_DU_TIROIR)
            .show_separator_line(false)
            .frame(chrome)
            .show(ui, |ui| gestes.extend(self.entete_du_tiroir(ui)));
        egui::Panel::bottom("etat-du-tiroir")
            .exact_size(HAUTEUR_DU_PIED_DU_TIROIR)
            .show_separator_line(false)
            .frame(chrome)
            .show(ui, |ui| self.pied_du_tiroir(ui));
        self.outils_catalogue(ui);
        egui::CentralPanel::default()
            .frame(chrome)
            .show(ui, |ui| gestes.extend(self.toile(ui)));
        for geste in gestes {
            self.faire(geste);
        }
    }

    /// Ce que le disque a changé : relu quand la fenêtre reprend la main — on revient
    /// peut-être du Finder —, reçu quand la lecture aboutit, filtré, et les aperçus lus
    /// depuis la dernière image.
    fn suivre_le_disque(&mut self, ctx: &egui::Context) {
        let a_la_main = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        // Un guide, une composition, un ticket ou l'éditeur ont pu écrire le registre depuis.
        let perimee = catalogue::ecritures(&self.registre_lu.0) != self.registre_lu.1;
        if a_la_main && !self.avait_la_main || perimee {
            self.relire();
        }
        self.avait_la_main = a_la_main;
        self.recevoir_la_lecture();
        self.recevoir_les_enregistrements();
        self.filtrer();
        self.apercus.nouvelle_image();
    }
}

/// De quoi attendre et lire ce que le gestionnaire a lu, dans les tests de ce module et de
/// l'éditeur.
#[cfg(test)]
impl Gestionnaire {
    /// Attend que la lecture lancée hors du fil arrive — et celle qui la suit, s'il y en a
    /// une —, puis filtre.
    pub(crate) fn attendre_la_lecture(&mut self) {
        let debut = std::time::Instant::now();
        while self.inventaire.is_none() || self.lecture.is_some() {
            self.recevoir_la_lecture();
            assert!(
                debut.elapsed() < std::time::Duration::from_secs(10),
                "lecture sans fin"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.filtrer();
    }

    /// Les captures de la dernière lecture.
    pub(crate) fn fiches(&self) -> &[Fiche] {
        self.inventaire.as_ref().map_or(&[], |i| &i.captures)
    }
}

/// Les motifs qui retiennent une capture, en un message.
fn dire_les_motifs(motifs: &[Motif]) -> String {
    let motifs: Vec<_> = motifs.iter().map(|m| motif(*m)).collect();
    motifs.join(" ")
}

/// La touche qui met à la corbeille, comme chaque système la nomme.
fn touche_de_la_corbeille() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘⌫"
    } else {
        tr().commun.touche_suppr
    }
}

/// L'icône de ce que montre une rangée de la colonne des projets, et sa teinte.
fn icone_de_la_vue(vue: &Vue) -> (Icone, Color32) {
    match vue {
        Vue::Toutes => (Icone::Images, flottant::BLEU),
        Vue::Enregistrements => (Icone::Video, flottant::VIOLET),
        Vue::Projet(None) => (Icone::Archive, flottant::GRIS),
        Vue::Projet(Some(nom)) => (Icone::Dossier, teinte_du_projet(nom)),
    }
}

/// La teinte d'un projet : la même d'un jour à l'autre, quels que soient les autres projets.
fn teinte_du_projet(nom: &str) -> Color32 {
    const TEINTES: [Color32; 3] = [flottant::VIOLET, flottant::SARCELLE, flottant::MENTHE];
    let somme = nom
        .bytes()
        .fold(0usize, |s, o| s.wrapping_mul(31) + o as usize);
    TEINTES[somme % TEINTES.len()]
}

/// Le gestionnaire de fichiers du système, tel qu'on le nomme dans un menu.
fn nom_du_gestionnaire_de_fichiers() -> &'static str {
    let b = &tr().bibliotheque;
    if cfg!(target_os = "macos") {
        b.afficher_dans_le_finder
    } else if cfg!(target_os = "windows") {
        b.afficher_dans_l_explorateur
    } else {
        b.ouvrir_son_dossier
    }
}

/// Une icône, un titre et une phrase, au milieu de la toile : ce qui tient lieu de grille.
fn centre(ui: &mut egui::Ui, j: &Jetons, icone: Icone, titre: &str, phrase: &str) {
    let zone = ui.max_rect();
    let interieur = UiBuilder::new()
        .max_rect(Rect::from_center_size(
            zone.center(),
            // Une marge de chaque côté : dans le tiroir, étroit, le texte touchait ses bords.
            Vec2::new((zone.width() - 2.0 * 16.0).clamp(0.0, 460.0), 140.0),
        ))
        .layout(Layout::top_down(Align::Center));
    ui.scope_builder(interieur, |ui| {
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
        icones::dessiner(ui.painter(), carre, icone, j.texte_second, j.toile);
        ui.add_space(10.0);
        ui.label(
            RichText::new(titre)
                .font(apparence::gras(apparence::mesures().grand_titre))
                .color(j.texte),
        );
        if !phrase.is_empty() {
            ui.add_space(2.0);
            ui.add(egui::Label::new(RichText::new(phrase).color(j.texte_second)).wrap());
        }
    });
}

/// Les captures dont le texte n'est pas encore lu : la recherche ne les trouve pas encore
/// par lui.
fn textes_a_lire(inventaire: &Inventaire) -> usize {
    inventaire.en_attente
}

/// Ce qu'on dit sous « Rien ne répond » : sur quoi porte la recherche, et ce qu'elle ne
/// voit pas encore — un résultat vide n'est pas sûr tant que du texte reste à lire, ou ne se
/// lit pas (spécification, § 5.5).
fn portee_de_la_recherche(inventaire: &Inventaire, texte_illisible: Option<&str>) -> String {
    let b = &tr().bibliotheque;
    let mut lignes = vec![b.portee_de_la_recherche.to_owned()];
    let a_lire = textes_a_lire(inventaire);
    if a_lire > 0 {
        lignes.push((b.texte_a_lire)(a_lire));
    }
    if let Some(echec) = texte_illisible {
        lignes.push((b.texte_ne_se_lit_pas)(echec));
    }
    lignes.join("\n")
}

/// Le texte de l'avis en tête de grille, s'il y a quelque chose à dire. Celui du tiroir est
/// court : il tient dans une colonne, et renvoie à la fenêtre, où l'on s'en occupe.
fn texte_de_l_avis(
    inventaire: &Inventaire,
    sans_recherche: bool,
    forme: Forme,
    texte_illisible: Option<&str>,
) -> Option<String> {
    let mut lignes = Vec::new();
    let n = inventaire.orphelines.len();
    let b = &tr().bibliotheque;
    if n > 0 && sans_recherche && forme == Forme::Tiroir {
        lignes.push((b.orphelines_du_tiroir)(n));
    } else if n > 0 && sans_recherche {
        lignes.push((b.orphelines)(n));
    }
    if !inventaire.echecs.is_empty() {
        lignes.push((b.ne_se_lit_pas)(
            &inventaire.echecs.join(tr().commun.separateur),
        ));
    }
    if let Some(echec) = texte_illisible {
        lignes.push((b.texte_ne_se_lit_pas)(echec));
    }
    (!lignes.is_empty()).then(|| lignes.join("\n"))
}

/// L'avis en tête de grille, et ses boutons quand il parle des orphelines : restaurer ou
/// jeter dans la fenêtre ; dans le tiroir, ouvrir la fenêtre.
#[allow(clippy::too_many_arguments)]
fn dessiner_l_avis(
    ui: &mut egui::Ui,
    j: &Jetons,
    rect: Rect,
    hauteur: f32,
    galee: Arc<Galley>,
    boutons: bool,
    forme: Forme,
) -> Vec<Geste> {
    let rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), hauteur));
    let peintre = ui.painter();
    peintre.rect_filled(rect, CornerRadius::same(12), j.bloc);
    peintre.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, j.filet),
        StrokeKind::Inside,
    );
    let icone = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::splat(20.0));
    icones::dessiner(peintre, icone, Icone::Alerte, j.erreur, j.bloc);
    let texte = Pos2::new(icone.right() + 12.0, rect.top() + 14.0);
    peintre.galley(texte, Arc::clone(&galee), j.texte);
    let mut gestes = Vec::new();
    if boutons && forme == Forme::Tiroir {
        // Sous l'icône aussi : la colonne du texte est trop étroite pour le bouton.
        let rangee = Rect::from_min_size(
            Pos2::new(icone.left(), texte.y + galee.size().y + 10.0),
            Vec2::new(rect.right() - icone.left() - 14.0, 28.0),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rangee)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                if composants::bouton_secondaire(ui, tr().commun.ouvrir_la_bibliotheque).clicked() {
                    gestes.push(Geste::Fenetre);
                }
            },
        );
    } else if boutons {
        let rangee = Rect::from_min_size(
            Pos2::new(texte.x, texte.y + galee.size().y + 10.0),
            Vec2::new(rect.right() - texte.x - 14.0, 28.0),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rangee)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if composants::bouton_secondaire(ui, tr().bibliotheque.restaurer_les_images)
                    .clicked()
                {
                    gestes.push(Geste::Restaurer);
                }
                if composants::bouton_secondaire(ui, tr().bibliotheque.jeter_les_originaux)
                    .clicked()
                {
                    gestes.push(Geste::JeterLesOrphelines);
                }
            },
        );
    }
    gestes
}

/// L'en-tête d'un mois : « Novembre 2026 », plus discret dans le tiroir.
fn entete(ui: &egui::Ui, j: &Jetons, rect: Rect, mois: &str, forme: Forme) {
    let lettres = bibliotheque::mois_en_lettres(mois);
    let mut caracteres = lettres.chars();
    let titre: String = caracteres
        .next()
        .map(|c| c.to_uppercase().chain(caracteres).collect())
        .unwrap_or_default();
    let m = apparence::mesures();
    let (police, encre, dessous) = match forme {
        Forme::Fenetre => (apparence::gras(m.texte + 2.0), j.texte, 12.0),
        Forme::Tiroir => (FontId::proportional(m.petit), j.texte_second, 8.0),
    };
    let galee = ui.painter().layout_no_wrap(titre, police, encre);
    let coin = Pos2::new(rect.left(), rect.bottom() - dessous - galee.size().y);
    ui.painter().galley(coin, galee, encre);
}

/// Une rangée de la colonne des projets : son icône, son nom, son nombre de captures, et un point
/// bleu pour le projet où vont les nouvelles captures.
fn rangee_de_projet(
    ui: &mut egui::Ui,
    (icone, teinte): (Icone, Color32),
    nom: &str,
    nombre: usize,
    choisie: bool,
    en_cours: bool,
) -> egui::Response {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let (rect, reponse, _) = composants::rangee(ui, RANGEE_DE_PROJET, 9, choisie, nom);
    let ctx = ui.ctx();
    let peintre = ui.painter();
    let y = rect.center().y;
    let badge = Rect::from_center_size(Pos2::new(rect.left() + 20.0, y), Vec2::splat(26.0));
    flottant::badge(peintre, badge, icone, teinte);
    let police = if choisie {
        apparence::gras(m.texte)
    } else {
        FontId::proportional(m.texte)
    };
    let petite = FontId::proportional(m.petit + 1.0);
    let second = j.texte_second;
    let compte = composants::ligne_coupee(ctx, &nombre.to_string(), petite, second, 60.0);
    let mut fin = rect.right() - APRES_LE_COMPTE - compte.size().x;
    peintre.galley(Pos2::new(fin, y - compte.size().y / 2.0), compte, second);
    fin -= AVANT_LE_COMPTE;
    if en_cours {
        peintre.circle_filled(Pos2::new(fin - 3.0, y), 3.5, j.lien);
        fin -= 14.0;
    }
    let x = rect.left() + NOM_DU_PROJET;
    let galee = composants::ligne_coupee(ctx, nom, police, j.texte, fin - x);
    peintre.galley(Pos2::new(x, y - galee.size().y / 2.0), galee, j.texte);
    reponse
}

/// `19 nov. · 14:02` : quand la capture a été prise, d'après son nom.
fn quand(fiche: &Fiche) -> Option<String> {
    quand_du_nom(&fiche.nom)
}

fn quand_du_nom(nom: &str) -> Option<String> {
    let [_, mois, jour, heure, minute, _] = bibliotheque::instant_du_nom(nom)?;
    (1..=12)
        .contains(&mois)
        .then(|| (tr().commun.date_courte)(jour, mois, heure, minute))
}

/// L'image d'une case de la grille, son ombre et son anneau. `t` : le survol.
fn dessiner_l_image(
    peintre: &egui::Painter,
    j: &Jetons,
    ppp: f32,
    case: Rect,
    texture: Option<&egui::TextureHandle>,
    choisie: bool,
    t: f32,
) {
    let coins = CornerRadius::same(ARRONDI_DE_TUILE);
    let ombre = Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    peintre.add(ombre.as_shape(case, coins));
    let pleine = texture.is_some_and(|t| t.size() == apercus::CADRE.map(|c| c as usize));
    if !pleine {
        peintre.rect_filled(case, coins, j.bloc);
    }
    if let Some(texture) = texture {
        let toute = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        if pleine {
            peintre.add(
                egui::epaint::RectShape::filled(case, coins, Color32::WHITE)
                    .with_texture(texture.id(), toute),
            );
        } else {
            // Une petite image, entière au milieu de sa case : jamais plus d'un pixel d'écran par
            // pixel de l'image, comme dans l'éditeur, et calée sur les pixels.
            let taille = texture.size_vec2();
            let s = (case.width() / taille.x)
                .min(case.height() / taille.y)
                .min(1.0 / ppp);
            let taille = (taille * s).max(Vec2::splat(4.0));
            let coin = case.center() - taille / 2.0;
            let coin = Pos2::new((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
            let image = Rect::from_min_size(coin, taille);
            peintre.image(texture.id(), image, toute, Color32::WHITE);
        }
    }
    peintre.rect_stroke(
        case,
        coins,
        Stroke::new(1.0, Color32::from_white_alpha(26)),
        StrokeKind::Inside,
    );
    // Choisie, un anneau l'entoure, séparé d'elle par le fond : il se voit autour de toute image.
    // Au survol, le même, plus léger.
    let anneau = if choisie {
        Stroke::new(2.0, j.bord_du_choisi)
    } else {
        Stroke::new(1.0, Color32::from_white_alpha((90.0 * t) as u8))
    };
    if choisie || t > 0.0 {
        let coins = CornerRadius::same(ARRONDI_DE_TUILE + 2);
        peintre.rect_stroke(case.expand(2.0), coins, anneau, StrokeKind::Outside);
    }
}

/// Une capture dans la grille : son aperçu, son application, sa date. `choisie` : mise en
/// évidence — une capture choisie dans la fenêtre, celle de l'éditeur dans le tiroir.
/// `parmi` : elle est l'une de plusieurs captures choisies — son menu agit sur toutes.
#[allow(clippy::too_many_arguments)]
fn tuile(
    ui: &mut egui::Ui,
    j: &Jetons,
    ppp: f32,
    rect: Rect,
    fiche: &Fiche,
    choisie: bool,
    parmi: bool,
    apercu: Option<Apercu<'_>>,
    forme: Forme,
    projets: &[String],
    liste: bool,
    suivi: Option<&ccraft_coeur::classement::Suivi>,
    pile: Option<usize>,
) -> Vec<Geste> {
    let mut gestes = Vec::new();
    // L'identifiant porte la forme : la fenêtre et le tiroir peuvent montrer la même
    // capture en même temps, et leurs animations de survol ne doivent pas se mêler.
    let reponse = ui.interact(
        rect,
        Id::unique(("capture", forme, &fiche.visible)),
        Sense::click_and_drag(),
    );
    let t = composants::survol(ui, &reponse, true);
    let peintre = ui.painter();
    let m = apparence::mesures();
    let ppp_ = |v: f32| (v * ppp).round() / ppp;
    let coin = Pos2::new(ppp_(rect.left()), ppp_(rect.top()));
    let case = Rect::from_min_size(
        coin,
        if liste {
            Vec2::new(
                (rect.height() * 1.5).min(rect.width() * 0.38),
                rect.height(),
            )
        } else {
            image_de_tuile(rect.width())
        },
    );
    let texture = match &apercu {
        Some(Apercu::Pret(texture)) | Some(Apercu::Attente(Some(texture))) => Some(*texture),
        _ => None,
    };
    dessiner_l_image(peintre, j, ppp, case, texture, choisie, t);
    let mut infobulle = fiche.nom.clone();
    if let Some(fenetre) = fiche.provenance.as_ref().and_then(|p| p.fenetre.as_deref()) {
        infobulle.push('\n');
        infobulle.push_str(fenetre);
    }
    if let Some(Apercu::Echec(echec)) = &apercu {
        icones::dessiner(
            peintre,
            Rect::from_center_size(case.center(), Vec2::splat(24.0)),
            Icone::Alerte,
            j.erreur,
            j.bloc,
        );
        infobulle.push_str(&(tr().bibliotheque.apercu_illisible)(&echec.to_string()));
    }

    // La légende : l'application, et quand ; dans la fenêtre, ce que porte la capture aussi.
    let ctx = ui.ctx().clone();
    let titre = suivi
        .map(|s| &s.infos.titre)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| {
            if liste {
                fiche.nom.clone()
            } else {
                fiche.application().unwrap_or_else(|| fiche.nom.clone())
            }
        });
    let titre = format!(
        "{}{}{}",
        if suivi.is_some_and(|s| s.infos.favori) {
            "★ "
        } else {
            ""
        },
        titre,
        pile.map(|n| format!(" ×{n}")).unwrap_or_default()
    );
    let case = if liste {
        Rect::from_min_max(Pos2::new(case.right() + 12., rect.top() + 5.), rect.max)
    } else {
        case
    };
    let haut = if liste {
        case.top()
    } else {
        case.bottom() + AVANT_LA_LEGENDE
    };
    let gras = apparence::gras(m.texte);
    // Un document illisible se signale par une icône : la couleur seule ne suffit pas.
    let alerte = fiche.probleme.is_some();
    let detail = match (quand(fiche), forme) {
        (_, Forme::Fenetre) if alerte => tr().bibliotheque.document_illisible.to_owned(),
        (Some(quand), Forme::Fenetre) if fiche.annotations > 0 => {
            format!("{quand} · {}", nombre_d_annotations(fiche.annotations))
        }
        (Some(quand), _) => quand,
        (None, Forme::Tiroir) => String::new(),
        (None, _) if !fiche.avec_document => tr().bibliotheque.sans_document.to_owned(),
        (None, _) => fiche.nom.clone(),
    };
    let detail = if let Some(p) = &fiche.projet {
        format!("{p} · {detail}")
    } else {
        detail
    };
    let icone = if alerte { 16.0 + 4.0 } else { 0.0 };
    let petite = FontId::proportional(m.petit);
    let detail =
        composants::ligne_coupee(&ctx, &detail, petite, j.texte_second, case.width() - icone);
    let (place_du_titre, coin) = match forme {
        Forme::Fenetre => (
            case.width(),
            Pos2::new(case.left(), haut + (m.texte * 1.25).ceil() + 2.0),
        ),
        // Sur la même ligne, au bout ; le nom se coupe avant.
        Forme::Tiroir => (
            (case.width() - icone - detail.size().x - 8.0).max(40.0),
            Pos2::new(
                case.right() - detail.size().x - icone,
                haut + (m.texte - m.petit) * 0.9,
            ),
        ),
    };
    let titre = composants::ligne_coupee(&ctx, &titre, gras, j.texte, place_du_titre);
    ui.painter()
        .galley(Pos2::new(case.left(), haut), titre, j.texte);
    if alerte {
        let milieu = Pos2::new(coin.x + 8.0, coin.y + detail.size().y / 2.0);
        let carre = Rect::from_center_size(milieu, Vec2::splat(16.0));
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.toile);
    }
    ui.painter()
        .galley(coin + Vec2::new(icone, 0.0), detail, j.texte_second);
    if let Some(probleme) = &fiche.probleme {
        infobulle.push('\n');
        infobulle.push_str(probleme);
    }

    let reponse = reponse.on_hover_text(infobulle);
    let choisir = Geste::Choisir(fiche.visible.clone());
    match forme {
        Forme::Fenetre => {
            if reponse.clicked() {
                // ⌘ sous macOS, Ctrl ailleurs : ajouter ou retirer ; ⇧ : jusqu'à celle-ci.
                let touches = ui.input(|i| i.modifiers);
                gestes.push(if touches.command {
                    Geste::Basculer(fiche.visible.clone())
                } else if touches.shift {
                    Geste::Etendre(fiche.visible.clone())
                } else {
                    choisir.clone()
                });
            }
            // Le clic droit sur l'une de plusieurs captures choisies les garde toutes : son
            // menu agit sur elles.
            if reponse.secondary_clicked() && !parmi {
                gestes.push(choisir.clone());
            }
            if reponse.double_clicked() {
                gestes.push(choisir.clone());
                gestes.push(Geste::Annoter);
            }
        }
        // Dans le tiroir, un clic ouvre la capture dans l'éditeur : c'est pour ça qu'il est
        // là. L'éditeur demande d'enregistrer avant, s'il le faut.
        Forme::Tiroir => {
            if reponse.clicked() {
                gestes.push(choisir.clone());
                gestes.push(Geste::Annoter);
            }
        }
    }
    if reponse.drag_started() {
        gestes.push(choisir.clone());
        gestes.push(Geste::Glisser);
    }
    reponse.context_menu(|ui| {
        if parmi {
            if ui.button(tr().recette.titre).clicked() {
                gestes.push(Geste::Recette);
                ui.close();
            }
            if ui.button(tr().relecture.titre).clicked() {
                gestes.push(Geste::Relire);
                ui.close();
            }
            if ui.button(tr().diffusion.titre).clicked() {
                gestes.push(Geste::Diffusion);
                ui.close();
            }
            if ui.button(tr().synthese.titre).clicked() {
                gestes.push(Geste::Raccourcir);
                ui.close();
            }
            if ui.button(tr().extraction.titre).clicked() {
                gestes.push(Geste::Extraire);
                ui.close();
            }
            if ui.button(tr().studio.titre).clicked() {
                gestes.push(Geste::Studio);
                ui.close();
            }
            if ui.button(tr().mode_operatoire.exporter).clicked() {
                gestes.push(Geste::ModeOperatoire);
                ui.close();
            }
            return;
        }
        let elements: &[Option<(&str, Geste)>] = match forme {
            Forme::Fenetre => &[
                Some((tr().commun.copier, Geste::Copier)),
                Some((tr().commun.annoter, Geste::Annoter)),
                Some((nom_du_gestionnaire_de_fichiers(), Geste::Montrer)),
                None,
                Some((tr().mode_operatoire.exporter, Geste::ModeOperatoire)),
                Some((tr().studio.titre, Geste::Studio)),
                Some((tr().relecture.titre, Geste::Relire)),
                Some((tr().diffusion.titre, Geste::Diffusion)),
                Some((tr().synthese.titre, Geste::Raccourcir)),
                Some((tr().extraction.titre, Geste::Extraire)),
                Some((tr().recette.titre, Geste::Recette)),
            ],
            Forme::Tiroir => &[
                Some((tr().bibliotheque.ouvrir_dans_l_editeur, Geste::Annoter)),
                Some((tr().commun.copier, Geste::Copier)),
                Some((nom_du_gestionnaire_de_fichiers(), Geste::Montrer)),
            ],
        };
        for element in elements {
            match element {
                Some((texte, geste)) => {
                    if ui.button(*texte).clicked() {
                        gestes.push(choisir.clone());
                        gestes.push(geste.clone());
                        ui.close();
                    }
                }
                None => {
                    ui.separator();
                }
            }
        }
        if forme == Forme::Fenetre {
            // Déplacer vers un autre projet (ADR 0045) : celui où elle est se grise.
            ui.menu_button(tr().bibliotheque.deplacer_vers, |ui| {
                let vers = std::iter::once((None, tr().bibliotheque.sans_projet))
                    .chain(projets.iter().map(|p| (Some(p.clone()), p.as_str())));
                for (i, (projet, nom)) in vers.enumerate() {
                    if i == 1 {
                        ui.separator();
                    }
                    let ailleurs = projet != fiche.projet;
                    if ui.add_enabled(ailleurs, egui::Button::new(nom)).clicked() {
                        gestes.push(choisir.clone());
                        gestes.push(Geste::Deplacer(projet));
                        ui.close();
                    }
                }
            });
            ui.separator();
            if ui.button(tr().bibliotheque.mettre_a_la_corbeille).clicked() {
                gestes.push(choisir.clone());
                gestes.push(Geste::Jeter);
                ui.close();
            }
        }
    });
    gestes
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use ccraft_coeur::{Horodatage, ImageRvba, Provenance};

    use crate::configuration::Tampon;

    use super::*;

    pub(super) fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-gestionnaire-{}-{nom}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// « Toutes les captures » s'écrit en entier dans la colonne, choisie donc grasse, à côté d'un
    /// nombre de quatre chiffres, sous les trois systèmes et dans les deux langues.
    #[test]
    fn toutes_les_captures_tient_dans_la_colonne() {
        use crate::langue::Langue;
        use apparence::Systeme::{Linux, MacOs, Windows};
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            let large = |texte: &str, police| {
                let encre = egui::Color32::WHITE;
                let galee = ui.painter().layout_no_wrap(texte.to_owned(), police, encre);
                galee.size().x
            };
            for systeme in [MacOs, Windows, Linux] {
                let m = apparence::Mesures::de(systeme);
                let compte = large("8888", FontId::proportional(m.petit + 1.0));
                let place = largeur_des_projets(&m)
                    - 2.0 * AIR_DES_PROJETS
                    - NOM_DU_PROJET
                    - AVANT_LE_COMPTE
                    - compte
                    - APRES_LE_COMPTE;
                for langue in Langue::TOUTES {
                    let nom = langue.textes().bibliotheque.toutes_les_captures;
                    let nom_ecrit = large(nom, apparence::gras(m.texte));
                    assert!(
                        nom_ecrit <= place,
                        "{systeme:?} : « {nom} », {nom_ecrit} > {place}"
                    );
                }
            }
        });
        sortie.textures_delta.clear();
    }

    /// Range une capture de `application`, prise à 14 h `minute`.
    pub(super) fn ranger(bibliotheque: &Bibliotheque, minute: u8, application: &str) -> PathBuf {
        let image = ImageRvba::new(4, 3, [90u8, 120, 200, 255].repeat(12)).unwrap();
        let provenance = Provenance {
            date: format!("2026-11-19T14:{minute:02}:00+01:00"),
            application: Some(application.into()),
            fenetre: None,
        };
        let quand = Horodatage::new(2026, 11, 19, 14, minute, 0).unwrap();
        bibliotheque
            .ranger(&image, quand, provenance, &Tampon::AUCUN)
            .unwrap()
            .visible
    }

    pub(super) fn lire(gestionnaire: &mut Gestionnaire) {
        gestionnaire.attendre_la_lecture();
    }

    /// Une corbeille qui note ce qu'on lui jette, sans rien déplacer.
    #[derive(Clone, Default)]
    struct Carnet(Arc<Mutex<Vec<PathBuf>>>);

    impl Corbeille for Carnet {
        fn jeter(&self, chemin: &Path) -> Result<(), String> {
            self.0.lock().unwrap().push(chemin.to_path_buf());
            Ok(())
        }
    }

    impl Carnet {
        fn jetes(&self) -> Vec<PathBuf> {
            self.0.lock().unwrap().clone()
        }
    }

    /// Issue #63 : la fenêtre et le tiroir cherchent dans le texte des images ; une
    /// recherche qui ne trouve rien dit ce qu'elle ne voit pas encore — du texte à lire, une
    /// lecture qui échoue —, plutôt qu'un « rien » qu'on croirait sûr.
    #[test]
    fn la_fenetre_et_le_tiroir_cherchent_dans_le_texte_des_images() {
        let racine = dossier("cherchent-le-texte");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 5, "Safari");
        ranger(&bibliotheque, 6, "Mail");
        let lue = bibliotheque
            .inventaire()
            .captures
            .into_iter()
            .find(|f| f.visible == safari)
            .unwrap();
        let ecrit = bibliotheque::lire_le_texte(&lue, &mut |_: &ccraft_coeur::ImageRvba| {
            Ok(ccraft_coeur::TexteReconnu::ranger([
                ccraft_coeur::LigneLue {
                    texte: "Facture n° 118".into(),
                    cadre: [0.0, 0.0, 10.0, 10.0],
                    mots: Vec::new(),
                },
            ]))
        });
        assert_eq!(ecrit, Ok(true));
        let ctx = egui::Context::default();
        let configuration = || Partage::depuis(Err("pas de configuration".into()));
        let fenetre = Gestionnaire::new(&ctx, &racine, configuration());
        let tiroir =
            Gestionnaire::en_tiroir(&ctx, &racine, egui::ViewportId::ROOT, configuration());
        for mut gestionnaire in [fenetre, tiroir] {
            lire(&mut gestionnaire);
            gestionnaire.recherche = "facture 118".into();
            gestionnaire.filtrer();
            let inventaire = gestionnaire.inventaire.as_ref().unwrap();
            let trouvees: Vec<_> = gestionnaire
                .filtre
                .2
                .iter()
                .map(|&i| inventaire.captures[i].visible.clone())
                .collect();
            assert_eq!(trouvees, [safari.clone()], "{:?}", gestionnaire.forme);
        }

        let inventaire = Bibliotheque::a(racine.clone()).inventaire();
        let b = &tr().bibliotheque;
        assert_eq!(
            portee_de_la_recherche(&inventaire, None),
            format!("{}\n{}", b.portee_de_la_recherche, (b.texte_a_lire)(1))
        );
        let echec = "2026-11-19 14.06.00 Mail : pas de moteur";
        assert_eq!(
            portee_de_la_recherche(&inventaire, Some(echec)),
            format!(
                "{}\n{}\n{}",
                b.portee_de_la_recherche,
                (b.texte_a_lire)(1),
                (b.texte_ne_se_lit_pas)(echec)
            )
        );
        for forme in [Forme::Fenetre, Forme::Tiroir] {
            assert_eq!(texte_de_l_avis(&inventaire, true, forme, None), None);
            assert_eq!(
                texte_de_l_avis(&inventaire, false, forme, Some(echec)),
                Some((b.texte_ne_se_lit_pas)(echec))
            );
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Issue #15 : le tiroir de l'éditeur ne jette rien — ni une capture, ni les originaux
    /// sans image. La capture jetée pourrait être celle que l'éditeur a ouverte ; l'y
    /// enregistrer ensuite referait une image visible et un document sans leur original, et
    /// rien ne le montrerait. Les mêmes gestes, dans la fenêtre, vont bien à la corbeille :
    /// ce n'est pas faute d'y arriver que le tiroir ne jette pas.
    #[test]
    fn le_tiroir_ne_jette_rien() {
        let racine = dossier("tiroir-ne-jette-rien");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 5, "Safari");
        let mail = ranger(&bibliotheque, 6, "Mail");
        // Une orpheline : son image visible effacée hors de l'outil.
        std::fs::remove_file(&mail).unwrap();
        let ctx = egui::Context::default();

        let carnet = Carnet::default();
        let mut tiroir = Gestionnaire::en_tiroir(
            &ctx,
            &racine,
            egui::ViewportId::ROOT,
            Partage::depuis(Err("pas de configuration".into())),
        );
        tiroir.corbeille = Box::new(carnet.clone());
        lire(&mut tiroir);
        assert_eq!(tiroir.inventaire.as_ref().unwrap().orphelines.len(), 1);
        tiroir.faire(Geste::Choisir(safari.clone()));
        tiroir.faire(Geste::Jeter);
        tiroir.faire(Geste::JeterLesOrphelines);
        assert_eq!(carnet.jetes(), Vec::<PathBuf>::new());

        let carnet = Carnet::default();
        let mut fenetre = Gestionnaire::new(
            &ctx,
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        fenetre.corbeille = Box::new(carnet.clone());
        lire(&mut fenetre);
        fenetre.faire(Geste::Choisir(safari.clone()));
        fenetre.faire(Geste::Jeter);
        assert!(carnet.jetes().contains(&safari));
        fenetre.faire(Geste::JeterLesOrphelines);
        assert!(
            carnet
                .jetes()
                .iter()
                .any(|j| j.file_name() == mail.file_name() && j != &mail)
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Sous macOS, les pages ouvertes depuis la bibliothèque laissent libres les boutons de la
    /// fenêtre, comme celles de l'éditeur (issue #308).
    #[test]
    fn aucune_page_n_ecrit_sous_les_boutons_de_la_fenetre() {
        if !chrome::sous_l_allure_de_macos(
            "gestionnaire::tests::aucune_page_n_ecrit_sous_les_boutons_de_la_fenetre",
        ) {
            return;
        }
        let racine = dossier("pages-sous-les-boutons");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let captures = [
            ranger(&bibliotheque, 5, "Safari"),
            ranger(&bibliotheque, 6, "Mail"),
        ];
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let configuration = Partage::depuis(Err("pas de configuration".into()));
        let mut g = Gestionnaire::new(&ctx, &racine, configuration);
        lire(&mut g);
        for (nom, geste) in [("studio", Geste::Studio), ("comparaison", Geste::Comparer)] {
            g.choisies = captures.to_vec();
            g.faire(geste);
            let mut formes = Vec::new();
            for _ in 0..2 {
                let entree = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1080.0, 720.0),
                    )),
                    ..Default::default()
                };
                let mut sortie = ctx.run_ui(entree, |ui| {
                    g.afficher(ui);
                });
                sortie.textures_delta.clear();
                formes = sortie.shapes.into_iter().map(|c| c.shape).collect();
            }
            // La bande des boutons déplace la fenêtre, comme la tête qu'elle remplace.
            let bouton = |pressed| egui::Event::PointerButton {
                pos: egui::pos2(600.0, 20.0),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let mut deplacee = false;
            for evenement in [
                egui::Event::PointerMoved(egui::pos2(600.0, 20.0)),
                bouton(true),
                egui::Event::PointerMoved(egui::pos2(640.0, 30.0)),
                bouton(false),
            ] {
                let entree = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1080.0, 720.0),
                    )),
                    events: vec![evenement],
                    ..Default::default()
                };
                let mut sortie = ctx.run_ui(entree, |ui| {
                    g.afficher(ui);
                });
                sortie.textures_delta.clear();
                deplacee |= sortie.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .contains(&egui::ViewportCommand::StartDrag);
            }
            assert!(deplacee, "{nom} : la bande ne déplace pas la fenêtre");
            let ouvertes = (g.studio.take().is_some(), g.comparaison.take().is_some());
            assert!(ouvertes.0 != ouvertes.1, "{nom} : la page est ouverte");
            chrome::rien_sous_les_boutons(nom, &formes);
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Dans le tiroir, la capture en évidence est celle de l'éditeur, pas la dernière qu'on
    /// a copiée ou glissée : c'est elle que la barre de l'éditeur décrit.
    #[test]
    fn le_tiroir_montre_la_capture_de_l_editeur() {
        let racine = dossier("tiroir-en-evidence");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 7, "Safari");
        let teams = ranger(&bibliotheque, 8, "Microsoft Teams");
        let mut tiroir = Gestionnaire::en_tiroir(
            &egui::Context::default(),
            &racine,
            egui::ViewportId::ROOT,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut tiroir);
        tiroir.montrer_l_ouverte(Some(&safari));
        tiroir.faire(Geste::Choisir(teams.clone()));
        assert_eq!(tiroir.en_evidence(), Some(&safari));
        assert_eq!(tiroir.fiche_choisie().map(|f| &f.visible), Some(&teams));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// La barre agit sur la capture choisie — la corbeille comprise. Une recherche qui la
    /// cache doit la faire tomber : sinon un clic sur la corbeille jette une image qu'on ne
    /// voit plus.
    #[test]
    fn une_capture_que_la_recherche_cache_n_est_plus_choisie() {
        let racine = dossier("recherche");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 2, "Safari");
        let teams = ranger(&bibliotheque, 3, "Microsoft Teams");
        let mut gestionnaire = Gestionnaire::new(
            &egui::Context::default(),
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut gestionnaire);

        gestionnaire.faire(Geste::Choisir(teams.clone()));
        gestionnaire.filtrer();
        assert_eq!(
            gestionnaire.fiche_choisie().map(|f| &f.visible),
            Some(&teams)
        );

        // Une recherche qui la garde ne change rien.
        gestionnaire.recherche = "teams".into();
        gestionnaire.filtrer();
        assert_eq!(
            gestionnaire.fiche_choisie().map(|f| &f.visible),
            Some(&teams)
        );

        gestionnaire.recherche = "safari".into();
        gestionnaire.filtrer();
        assert!(gestionnaire.fiche_choisie().is_none());

        // Les flèches ne parcourent que ce qu'on voit.
        gestionnaire.deplacer(1);
        assert_eq!(
            gestionnaire.fiche_choisie().map(|f| &f.visible),
            Some(&safari)
        );
        gestionnaire.deplacer(1);
        assert_eq!(
            gestionnaire.fiche_choisie().map(|f| &f.visible),
            Some(&safari)
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Les chemins des captures choisies, dans leur ordre.
    fn choisies(gestionnaire: &Gestionnaire) -> Vec<PathBuf> {
        gestionnaire.choisies.clone()
    }

    /// Issue #67 : plusieurs captures choisies, la barre ne fait plus ce qu'elle fait à une
    /// seule — la corbeille n'en jetterait qu'une, sans dire laquelle — ; le mode
    /// opératoire, lui, les prend toutes, de la plus ancienne à la plus récente, quel que
    /// soit l'ordre des clics.
    #[test]
    fn plusieurs_captures_choisies_s_exportent_et_ne_se_jettent_pas() {
        let racine = dossier("plusieurs");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 5, "Safari");
        let mail = ranger(&bibliotheque, 6, "Mail");
        let teams = ranger(&bibliotheque, 7, "Teams");
        let carnet = Carnet::default();
        let mut fenetre = Gestionnaire::new(
            &egui::Context::default(),
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        fenetre.corbeille = Box::new(carnet.clone());
        lire(&mut fenetre);

        fenetre.faire(Geste::Choisir(teams.clone()));
        fenetre.faire(Geste::Basculer(safari.clone()));
        assert_eq!(choisies(&fenetre), [teams.clone(), safari.clone()]);
        assert!(fenetre.fiche_choisie().is_none());
        fenetre.faire(Geste::Jeter);
        fenetre.faire(Geste::Annoter);
        assert_eq!(carnet.jetes(), Vec::<PathBuf>::new());
        assert!(fenetre.requetes.is_empty());

        fenetre.faire(Geste::ModeOperatoire);
        let dialogue = fenetre
            .mode_operatoire
            .as_ref()
            .expect("le dialogue s'ouvre");
        let etapes: Vec<&PathBuf> = dialogue.etapes.iter().map(|e| &e.fiche.visible).collect();
        assert_eq!(etapes, [&safari, &teams]);
        fenetre.mode_operatoire = None;

        // Un second clic avec ⌘ la retire.
        fenetre.faire(Geste::Basculer(safari.clone()));
        assert_eq!(choisies(&fenetre), [teams.clone()]);
        assert_eq!(fenetre.fiche_choisie().map(|f| &f.visible), Some(&teams));

        // ⇧ et un clic : toutes celles d'entre deux, la première choisie restant l'ancre.
        fenetre.faire(Geste::Etendre(safari.clone()));
        assert_eq!(
            choisies(&fenetre),
            [mail.clone(), safari.clone(), teams.clone()]
        );
        fenetre.faire(Geste::Etendre(mail.clone()));
        assert_eq!(choisies(&fenetre), [mail.clone(), teams.clone()]);

        // Une recherche qui en cache une la retire : l'export ne prend que ce qu'on voit.
        // ⌘A : toutes, dans l'ordre de la grille, l'ancre au bout.
        fenetre.faire(Geste::ToutChoisir);
        assert_eq!(
            choisies(&fenetre),
            [mail.clone(), safari.clone(), teams.clone()]
        );
        fenetre.recherche = "a".into();
        fenetre.filtrer();
        assert_eq!(choisies(&fenetre).len(), 3);
        fenetre.recherche = "safari".into();
        fenetre.filtrer();
        assert_eq!(choisies(&fenetre), [safari.clone()]);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Pendant qu'on choisit le dossier (A-23), l'export ne se referme pas et n'en demande pas
    /// un second : la réponse irait sinon à un autre export, ou se perdrait.
    #[test]
    fn l_export_attend_le_choix_du_dossier() {
        let racine = dossier("dialogue-export");
        let safari = ranger(&Bibliotheque::a(racine.clone()), 9, "Safari");
        let ctx = egui::Context::default();
        let mut fenetre = Gestionnaire::new(
            &ctx,
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut fenetre);
        fenetre.faire(Geste::Choisir(safari));
        fenetre.faire(Geste::ModeOperatoire);
        fenetre.repondre_au_mode_operatoire(Some(Issue::Exporter));
        let choix =
            |f: &mut Gestionnaire| dialogues::suivre(&mut f.choix_du_dossier, &ctx, Place::Fenetre);
        assert!(choix(&mut fenetre).is_none());
        for issue in [Issue::Exporter, Issue::Annuler] {
            fenetre.repondre_au_mode_operatoire(Some(issue));
            assert!(fenetre.mode_operatoire.is_some());
            assert!(choix(&mut fenetre).is_none());
            assert_eq!(dialogues::essai::ouverts().len(), 1);
        }
        dialogues::essai::repondre(None);
        assert_eq!(choix(&mut fenetre), Some(((), None)));
        fenetre.repondre_au_mode_operatoire(Some(Issue::Annuler));
        assert!(fenetre.mode_operatoire.is_none());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le dialogue de l'export ouvert, Suppr ne jette pas la capture choisie derrière lui :
    /// on efface une lettre de légende, pas une capture. Fermé, la même touche la jette.
    #[test]
    fn le_dialogue_de_l_export_garde_le_clavier() {
        let racine = dossier("dialogue-clavier");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 8, "Safari");
        let carnet = Carnet::default();
        let ctx = egui::Context::default();
        let mut fenetre = Gestionnaire::new(
            &ctx,
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        fenetre.corbeille = Box::new(carnet.clone());
        lire(&mut fenetre);
        fenetre.faire(Geste::Choisir(safari.clone()));
        let suppr = || {
            let mut entree = egui::RawInput::default();
            entree.events.push(Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
            entree
        };

        fenetre.faire(Geste::ModeOperatoire);
        assert!(fenetre.mode_operatoire.is_some());
        let mut sortie = ctx.run_ui(suppr(), |ui| fenetre.clavier(ui.ctx()));
        sortie.textures_delta.clear();
        assert_eq!(carnet.jetes(), Vec::<PathBuf>::new());
        assert!(fenetre.tete(&ctx).gestes.iter().all(|e| match e {
            Element::Groupe(g) => g.articles.iter().all(|a| !a.permis),
            Element::Principal { permis, .. } => !permis,
            _ => true,
        }));

        fenetre.mode_operatoire = None;
        let mut sortie = ctx.run_ui(suppr(), |ui| fenetre.clavier(ui.ctx()));
        sortie.textures_delta.clear();
        assert!(carnet.jetes().contains(&safari));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Ce que relit la fenêtre suit le disque : une capture rangée après l'ouverture y
    /// entre, la plus récente en tête.
    #[test]
    fn la_fenetre_relit_le_disque() {
        let racine = dossier("relire");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let mut gestionnaire = Gestionnaire::new(
            &egui::Context::default(),
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut gestionnaire);
        assert!(gestionnaire.filtre.2.is_empty());

        let nouvelle = ranger(&bibliotheque, 4, "Mail");
        gestionnaire.relire();
        lire(&mut gestionnaire);
        let inventaire = gestionnaire.inventaire.as_ref().unwrap();
        assert_eq!(inventaire.captures[0].visible, nouvelle);
        assert_eq!(gestionnaire.filtre.2, [0]);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// La garde (ADR 0045) : la fenêtre ne change pas de projet la capture ouverte dans
    /// l'éditeur. L'y enregistrer ensuite referait, à l'ancienne place, une image visible et
    /// un document sans leur original, et rien ne le montrerait. Le refus se dit ; une autre
    /// capture se déplace, ses fichiers ensemble, et reste choisie à sa nouvelle place.
    #[test]
    fn la_capture_de_l_editeur_ne_change_pas_de_projet() {
        let racine = dossier("deplacer-l-ouverte");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 9, "Safari");
        let mail = ranger(&bibliotheque, 10, "Mail");
        bibliotheque.creer_projet("Client A").unwrap();
        let mut fenetre = Gestionnaire::new(
            &egui::Context::default(),
            &racine,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut fenetre);

        fenetre.ouverte_dans_l_editeur(Some(&safari));
        fenetre.faire(Geste::Choisir(safari.clone()));
        fenetre.faire(Geste::Deplacer(Some("Client A".into())));
        lire(&mut fenetre);
        assert!(
            safari.is_file(),
            "la capture de l'éditeur reste où elle est"
        );
        assert!(!racine.join("Client A").join("2026-11").exists());
        let refus = fenetre.message.take().unwrap();
        assert!(
            refus.erreur && refus.texte.contains("éditeur"),
            "{}",
            refus.texte
        );

        fenetre.faire(Geste::Choisir(mail.clone()));
        fenetre.faire(Geste::Deplacer(Some("Client A".into())));
        lire(&mut fenetre);
        let arrivee = racine
            .join("Client A")
            .join("2026-11")
            .join(mail.file_name().unwrap());
        assert!(!mail.exists() && arrivee.is_file());
        assert!(
            bibliotheque::document_de_l_image(&arrivee).is_some(),
            "le document a suivi l'image"
        );
        assert_eq!(fenetre.fiche_choisie().map(|f| &f.visible), Some(&arrivee));

        // Le tiroir, lui, ne déplace rien : la capture déplacée pourrait être la sienne.
        let mut tiroir = Gestionnaire::en_tiroir(
            &egui::Context::default(),
            &racine,
            egui::ViewportId::ROOT,
            Partage::depuis(Err("pas de configuration".into())),
        );
        lire(&mut tiroir);
        tiroir.faire(Geste::Choisir(safari.clone()));
        tiroir.faire(Geste::Deplacer(Some("Client A".into())));
        assert!(safari.is_file());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Un projet créé dans la fenêtre a son dossier, se montre, et reçoit les nouvelles
    /// captures ; la grille ne montre que les siennes, *Sans projet* les autres, *Toutes*
    /// l'ensemble.
    #[test]
    fn un_projet_cree_dans_la_fenetre_recoit_les_nouvelles_captures() {
        let racine = dossier("creer-un-projet");
        let configuration = dossier("creer-un-projet-configuration");
        let partage = Partage::depuis(Ok(configuration.join("configuration.json")));
        let bibliotheque = Bibliotheque::a(racine.clone());
        let safari = ranger(&bibliotheque, 11, "Safari");
        let mut fenetre = Gestionnaire::new(&egui::Context::default(), &racine, partage.clone());
        lire(&mut fenetre);

        fenetre.faire(Geste::NommerUnProjet);
        fenetre.nom_du_projet = Some(" Client A ".into());
        fenetre.faire(Geste::CreerLeProjet);
        assert!(racine.join("Client A").is_dir());
        assert_eq!(partage.projet().as_deref(), Some("Client A"));
        assert_eq!(fenetre.vue, Vue::Projet(Some("Client A".into())));
        assert!(fenetre.nom_du_projet.is_none());
        lire(&mut fenetre);
        assert!(fenetre.filtre.2.is_empty());

        let teams = ranger(
            &bibliotheque.dans_le_projet(partage.projet().as_deref()),
            12,
            "Teams",
        );
        fenetre.relire();
        lire(&mut fenetre);
        let montrees = |g: &Gestionnaire| -> Vec<PathBuf> {
            let fiches = g.fiches();
            g.filtre
                .2
                .iter()
                .map(|&r| fiches[r].visible.clone())
                .collect()
        };
        assert_eq!(montrees(&fenetre), [teams.clone()]);
        fenetre.faire(Geste::Voir(Vue::Projet(None)));
        fenetre.filtrer();
        assert_eq!(montrees(&fenetre), [safari.clone()]);
        fenetre.faire(Geste::Voir(Vue::Toutes));
        fenetre.filtrer();
        assert_eq!(montrees(&fenetre), [teams, safari]);

        // Un nom refusé laisse le champ ouvert, le nom dedans, et ne change rien.
        fenetre.faire(Geste::NommerUnProjet);
        fenetre.nom_du_projet = Some("2026-11".into());
        fenetre.faire(Geste::CreerLeProjet);
        assert_eq!(fenetre.nom_du_projet.as_deref(), Some("2026-11"));
        assert_eq!(partage.projet().as_deref(), Some("Client A"));
        let _ = std::fs::remove_dir_all(&racine);
        let _ = std::fs::remove_dir_all(&configuration);
    }
    #[test]
    fn une_pile_filtree_revele_le_seul_membre_visible_et_oublie_les_autres() {
        let r = dossier("pile-filtree");
        let b = Bibliotheque::a(r.clone());
        let a = ranger(&b, 5, "Terminal");
        let v = ranger(&b, 6, "Mail");
        let mut g = Gestionnaire::new(
            &egui::Context::default(),
            &r,
            Partage::depuis(Err(String::new())),
        );
        lire(&mut g);
        g.choisies = vec![a.clone(), v.clone()];
        let ids: Vec<_> = g.fiches().iter().map(|f| f.id.clone()).collect();
        crate::catalogue::modifier(&r, |reg| {
            reg.empiler(&ids);
            Ok(())
        })
        .unwrap();
        g.relire();
        lire(&mut g);
        assert_eq!(g.filtre.2.len(), 1);
        assert_eq!(g.choisies, vec![v]);
        g.recherche = "Terminal".into();
        g.filtrer();
        assert!(g.choisies.is_empty());
        g.faire(Geste::ToutChoisir);
        assert_eq!(g.choisies, vec![a]);
        assert_eq!(g.configuration.projet(), None);
        let _ = std::fs::remove_dir_all(&r);
    }
    #[test]
    fn un_lien_cree_apres_le_bilan_suspend_la_corbeille() {
        use ccraft_coeur::classement::{Lien, Usage};
        let r = dossier("corbeille-suspendue");
        let b = Bibliotheque::a(r.clone());
        let v = ranger(&b, 6, "Terminal");
        let mut g = Gestionnaire::new(
            &egui::Context::default(),
            &r,
            Partage::depuis(Err(String::new())),
        );
        lire(&mut g);
        let carnet = Carnet::default();
        g.corbeille = Box::new(carnet.clone());
        g.choisies = vec![v.clone()];
        g.preparer_nettoyage();
        let fichiers = crate::catalogue::Fichiers::de(&r, &v).unwrap();
        crate::catalogue::rattacher(
            &r,
            &fichiers,
            Usage {
                document: r.join("guide.json"),
                lieu: "3".into(),
                genre: Lien::Guide,
                version: g.fiches()[0].releve.version.clone(),
                approuve: None,
            },
        )
        .unwrap();
        g.confirmer_nettoyage();
        lire(&mut g);
        assert!(carnet.jetes().is_empty());
        assert!(v.is_file());
        let _ = std::fs::remove_dir_all(&r);
    }
}
