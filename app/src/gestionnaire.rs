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
    text::{LayoutJob, TextFormat, TextWrapping},
};

use crate::apercus::{Apercu, Apercus, reduire_lisse};
use crate::apparence::{self, Jetons};
use crate::appkit;
use crate::appli::nombre_d_annotations;
use crate::bibliotheque::{
    self, Bibliotheque, Corbeille, CorbeilleDuSysteme, Fiche, Inventaire, Signature, Sortie,
};
use crate::chrome::{self, Element, Evenement, Genre, Groupe};
use crate::composants::{self, Message};
use crate::configuration::{self, Partage};
use crate::dialogues::{self, Demande, Dialogue, Place};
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
const DOSSIER: &str = "dossier";
const ANNOTER: &str = "annoter";
const COPIER: &str = "copier";
const EXPORTER: &str = "exporter";
/// Une case de la grille, et l'image qu'elle porte, en points.
const TUILE: Vec2 = Vec2::new(188.0, 160.0);
const CASE_IMAGE: Vec2 = Vec2::new(172.0, 108.0);
const ECART: Vec2 = Vec2::new(8.0, 10.0);
const MARGE: f32 = 20.0;
/// La marge du tiroir, plus étroite : une colonne de cases y tient dès 212 points.
const MARGE_DU_TIROIR: f32 = 12.0;
const ENTETE_MOIS: f32 = 42.0;
/// La colonne des projets de la fenêtre (issue #68), et la hauteur de chacune de ses rangées.
const LARGEUR_DES_PROJETS: f32 = 200.0;
const RANGEE_DE_PROJET: f32 = 28.0;
/// La rangée du haut du tiroir : la recherche, et la fenêtre de la bibliothèque.
pub const HAUTEUR_ENTETE_DU_TIROIR: f32 = 44.0;
/// La largeur du tiroir : une colonne de cases au moins, trois au plus.
pub const LARGEUR_DU_TIROIR: f32 = 228.0;
pub const LARGEUR_DU_TIROIR_MIN: f32 = TUILE.x + 2.0 * MARGE_DU_TIROIR;
pub const LARGEUR_DU_TIROIR_MAX: f32 = 3.0 * TUILE.x + 2.0 * ECART.x + 2.0 * MARGE_DU_TIROIR;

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
}

impl Vue {
    fn montre(&self, fiche: &Fiche) -> bool {
        match self {
            Vue::Toutes => true,
            Vue::Projet(projet) => &fiche.projet == projet,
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
    Mois { mois: String, nombre: usize },
    Capture(usize),
}

pub struct Gestionnaire {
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
    /// Le nom du projet qu'on tape, tant que son champ est ouvert.
    nom_du_projet: Option<String>,
    focaliser_le_nom: bool,
    corbeille: Box<dyn Corbeille + Send>,
    bibliotheque: Bibliotheque,
    inventaire: Option<Inventaire>,
    /// Le numéro de la lecture montrée, pour savoir quand refaire le filtre.
    lecture_montree: u64,
    lecture: Option<Receiver<Inventaire>>,
    relire_ensuite: bool,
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
            ctx: ctx.clone(),
            forme,
            hote,
            titre_hote: titre_hote.to_owned(),
            ouverte: None,
            vue: Vue::Toutes,
            nom_du_projet: None,
            focaliser_le_nom: false,
            corbeille: Box::new(CorbeilleDuSysteme),
            bibliotheque: Bibliotheque::a(racine.to_path_buf()),
            inventaire: None,
            lecture_montree: 0,
            lecture: None,
            relire_ensuite: false,
            recherche: String::new(),
            filtre: (String::new(), 0, Vec::new()),
            vue_du_filtre: Vue::Toutes,
            choisies: Vec::new(),
            mode_operatoire: None,
            dossier_d_export: None,
            choix_du_dossier: None,
            apercus: Apercus::lancer(ctx, hote),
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
                .with_inner_size([1000.0, 700.0])
                .with_min_inner_size([620.0, 400.0]),
        )
    }

    /// Relit la bibliothèque sur le disque, hors du fil de l'interface. Une lecture déjà en
    /// cours est suivie d'une autre : elle a pu commencer avant ce qu'on veut voir.
    pub fn relire(&mut self) {
        if self.lecture.is_some() {
            self.relire_ensuite = true;
            return;
        }
        let (envoi, recu) = mpsc::channel();
        let racine = self.bibliotheque.racine().to_path_buf();
        let ctx = self.ctx.clone();
        let hote = self.hote;
        let lancee = std::thread::Builder::new()
            .name("lecture-de-la-bibliotheque".into())
            .spawn(move || {
                let _ = envoi.send(Bibliotheque::a(racine).inventaire());
                ctx.request_repaint_of(hote);
            });
        match lancee {
            Ok(_) => self.lecture = Some(recu),
            Err(e) => self.signaler((tr().bibliotheque.ne_se_relit_pas)(&e.to_string())),
        }
    }

    /// Ce que la fenêtre demande à la chaîne depuis la dernière fois.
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
        self.choisies
            .retain(|choisie| inventaire.captures.iter().any(|f| &f.visible == choisie));
        if let Some(preparee) = &self.preparee
            && !inventaire
                .captures
                .iter()
                .any(|f| f.visible == preparee.visible && f.signature == preparee.signature)
        {
            self.preparee = None;
        }
        self.inventaire = Some(inventaire);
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
            return;
        }
        let rangs = inventaire
            .captures
            .iter()
            .enumerate()
            .filter(|(_, f)| self.vue.montre(f) && bibliotheque::correspond(f, &self.recherche))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        // Une capture que la recherche cache n'est plus choisie : la barre agirait sur une
        // image qu'on ne voit pas — la corbeille surtout, et l'export d'un mode opératoire.
        self.choisies.retain(|choisie| {
            rangs
                .iter()
                .any(|&i| &inventaire.captures[i].visible == choisie)
        });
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
            Geste::ToutChoisir | Geste::ModeOperatoire if self.forme == Forme::Tiroir => {}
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
            Geste::ModeOperatoire => self.ouvrir_le_mode_operatoire(),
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
        let a_jour = self.preparee.as_ref().is_some_and(|p| {
            p.visible == fiche.visible
                && p.signature == fiche.signature
                && p.generation == generation
        });
        if !a_jour {
            let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
            let preparee = bibliotheque::sortie_de(&fiche, &tampon).and_then(|sortie| {
                let apercu = encoder_png(&reduire_lisse(&sortie.image, [192, 192]))
                    .map_err(|e| e.to_string())?;
                Ok(Preparee {
                    visible: fiche.visible.clone(),
                    signature: fiche.signature,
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
        let Some(preparee) = self.preparer() else {
            return;
        };
        match preparee.sortie.copier(&ctx, &tampon) {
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
        let ctx = self.ctx.clone();
        let Some(preparee) = self.preparer() else {
            return;
        };
        // Le glisser-déposer exige un chemin absolu.
        let fichier = std::fs::canonicalize(&preparee.sortie.fichier)
            .unwrap_or_else(|_| preparee.sortie.fichier.clone());
        let apercu = preparee.apercu.clone();
        let titre = self.titre_hote.clone();
        if let Err(e) = plateforme::glisser_depuis(&titre, fichier, apercu, ctx, None) {
            self.signaler((tr().commun.glisser_impossible)(&e));
        }
    }

    fn jeter(&mut self) {
        let Some(fiche) = self.fiche_choisie().cloned() else {
            return;
        };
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
        let echecs: Vec<String> = orphelines
            .iter()
            .filter_map(|f| bibliotheque::jeter(f, self.corbeille.as_ref()).err())
            .collect();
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
                Etape {
                    fiche: fiche.clone(),
                    nom,
                    legende: String::new(),
                }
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
                self.mode_operatoire = None;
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
        let issue = dialogue.afficher(ctx, &mut self.apercus);
        self.repondre_au_mode_operatoire(issue);
        let choisi = dialogues::suivre(&mut self.choix_du_dossier, ctx, Place::Fenetre);
        if let Some(((), Some(parent))) = choisi {
            let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
            if let Some(dialogue) = &mut self.mode_operatoire {
                dialogue.lancer(parent.clone(), tampon, ctx, self.hote);
            }
            self.dossier_d_export = Some(parent);
        }
    }

    /// Ce que demande le dialogue de l'export : renoncer, ou choisir où écrire.
    fn repondre_au_mode_operatoire(&mut self, issue: Option<Issue>) {
        // On choisit déjà où : l'export attend la réponse, et reste celui qu'elle concerne.
        if self.choix_du_dossier.is_some() {
            return;
        }
        match issue {
            Some(Issue::Annuler) => self.mode_operatoire = None,
            Some(Issue::Exporter) => {
                let depart = self.dossier_d_export.clone().or_else(dirs::document_dir);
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

    /// La barre du haut : la recherche au début ; au bout, ce qu'on fait de la capture
    /// choisie, la copie en bouton plein comme dans l'éditeur.
    fn barre(&mut self, ctx: &egui::Context) -> chrome::Barre {
        // Le dialogue de l'export ouvert, rien d'autre ne se fait : sous macOS, la barre
        // d'AppKit resterait cliquable au-dessus de lui.
        let libre = self.mode_operatoire.is_none();
        let choisie = libre && self.fiche_choisie().is_some();
        let a_exporter = libre && !self.choisies.is_empty();
        let cmd = |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let jeter = if cfg!(target_os = "macos") {
            "⌘⌫"
        } else {
            tr().commun.touche_suppr
        };
        let b = &tr().bibliotheque;
        chrome::Barre {
            debut: vec![Element::Recherche {
                cle: RECHERCHE,
                texte: self.recherche.clone(),
                invite: b.invite_de_recherche.into(),
                focaliser: std::mem::take(&mut self.focaliser_la_recherche),
            }],
            centre: Vec::new(),
            // On lit, de gauche à droite : le dossier, la corbeille | annoter, glisser |
            // Copier.
            fin: vec![
                Element::Groupe(Groupe::new(
                    DOSSIER,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Ouvrir, nom_du_gestionnaire_de_fichiers()),
                        chrome::Article::new(Icone::Supprimer, b.mettre_a_la_corbeille)
                            .permis(choisie)
                            .raccourci(Some(jeter.into())),
                    ],
                )),
                Element::Groupe(Groupe::new(
                    ANNOTER,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Crayon, b.annoter_dans_l_editeur)
                            .permis(choisie)
                            .raccourci(Some("↩".into())),
                        chrome::Article::new(
                            Icone::Glisser,
                            tr().commun.glisser_vers_une_application,
                        )
                        .permis(choisie)
                        .glissable(),
                    ],
                )),
                Element::Groupe(Groupe::new(
                    EXPORTER,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Exporter, tr().mode_operatoire.exporter)
                            .permis(a_exporter),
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

    /// Les gestes que demande ce que la barre a reçu.
    fn gestes_de_la_barre(&mut self, evenements: Vec<Evenement>) -> Vec<Geste> {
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
                Evenement::Clic {
                    cle: DOSSIER,
                    index: 0,
                } => gestes.push(Geste::Montrer),
                Evenement::Clic { cle: DOSSIER, .. } => gestes.push(Geste::Jeter),
                Evenement::Clic {
                    cle: ANNOTER,
                    index: 0,
                } => gestes.push(Geste::Annoter),
                Evenement::Clic { cle: ANNOTER, .. } => {
                    self.message = Some(Message::info(tr().commun.glisse_ce_bouton));
                }
                Evenement::Glisse { cle: ANNOTER, .. } => gestes.push(Geste::Glisser),
                Evenement::Clic { cle: COPIER, .. } => gestes.push(Geste::Copier),
                Evenement::Clic { cle: EXPORTER, .. } => gestes.push(Geste::ModeOperatoire),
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
        let demi = apparence::mesures().hauteur_bouton.max(28.0) / 2.0;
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

    /// La barre d'état : la capture choisie, ou ce que contient la bibliothèque. Le tiroir,
    /// étroit, ne dit que le nombre : la capture ouverte, la barre de l'éditeur la décrit.
    fn etat(&self, ui: &mut egui::Ui) {
        let j = apparence::jetons(ui.ctx());
        let marge = match self.forme {
            Forme::Fenetre => 14.0,
            Forme::Tiroir => MARGE_DU_TIROIR,
        };
        let rangee = ui.max_rect().shrink2(Vec2::new(marge, 0.0));
        let taille = apparence::mesures().etat;
        let petit = |texte: String, couleur| RichText::new(texte).size(taille).color(couleur);
        let a_droite = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::right_to_left(Align::Center));
        let debut_droite = ui
            .scope_builder(a_droite, |ui| {
                if self.lecture.is_some() {
                    ui.label(petit(tr().bibliotheque.lecture.to_owned(), j.texte_second));
                }
                ui.min_rect().left()
            })
            .inner;
        let a_gauche = UiBuilder::new()
            .max_rect(Rect::from_min_max(
                rangee.min,
                Pos2::new(debut_droite - 14.0, rangee.bottom()),
            ))
            .layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(a_gauche, |ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let choisie = self
                .fiche_choisie()
                .filter(|_| self.forme == Forme::Fenetre);
            if let Some(fiche) = choisie {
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
                    (None, false) => tr().bibliotheque.sans_document_detail.to_owned(),
                });
                let nom = fiche
                    .visible
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                ui.add(egui::Label::new(petit(nom, j.texte)).truncate());
                ui.add(egui::Label::new(petit(details.join("  ·  "), j.texte_second)).truncate());
            } else if self.forme == Forme::Fenetre && self.choisies.len() > 1 {
                ui.add(
                    egui::Label::new(petit(
                        (tr().bibliotheque.captures_choisies)(self.choisies.len()),
                        j.texte,
                    ))
                    .truncate(),
                );
            } else if let Some(inventaire) = &self.inventaire {
                let total = match self.forme {
                    Forme::Fenetre => inventaire
                        .captures
                        .iter()
                        .filter(|f| self.vue.montre(f))
                        .count(),
                    Forme::Tiroir => inventaire.captures.len(),
                };
                let mut texte = (tr().bibliotheque.nombre_de_captures)(total);
                if !self.recherche.trim().is_empty() {
                    texte.push_str(&(tr().bibliotheque.affichees)(self.filtre.2.len()));
                    let a_lire = textes_a_lire(inventaire);
                    if a_lire > 0 {
                        texte.push_str(&(tr().bibliotheque.texte_a_lire_court)(a_lire));
                    }
                }
                ui.add(egui::Label::new(petit(texte, j.texte_second)).truncate());
                if self.forme == Forme::Fenetre {
                    ui.add(
                        egui::Label::new(petit(
                            self.bibliotheque.racine().display().to_string(),
                            j.texte_second,
                        ))
                        .truncate(),
                    );
                }
            }
        });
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
        let mut nombres: std::collections::HashMap<Option<&str>, usize> = Default::default();
        for fiche in &inventaire.captures {
            *nombres.entry(fiche.projet.as_deref()).or_default() += 1;
        }
        let mut rangees = vec![
            (Vue::Toutes, inventaire.captures.len()),
            (Vue::Projet(None), nombres.get(&None).copied().unwrap_or(0)),
        ];
        for nom in noms {
            let n = nombres.get(&Some(nom.as_str())).copied().unwrap_or(0);
            rangees.push((Vue::Projet(Some(nom)), n));
        }
        rangees
    }

    /// La colonne des projets de la fenêtre (issue #68, ADR 0045) : ce que montre la grille,
    /// le champ d'un nouveau projet, et, en bas, où vont les nouvelles captures.
    fn colonne_des_projets(&mut self, ui: &mut egui::Ui) -> Vec<Geste> {
        let j = apparence::jetons(ui.ctx());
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
                    ui.label(
                        RichText::new(b.projets)
                            .size(m.petit)
                            .strong()
                            .color(j.texte_second),
                    );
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
                        ui.spacing_mut().item_spacing.y = 1.0;
                        for (vue, nombre) in self.rangees_des_projets(en_cours.as_deref()) {
                            let projet = match &vue {
                                Vue::Toutes => None,
                                Vue::Projet(p) => Some(p.clone()),
                            };
                            let ici = projet.as_ref() == Some(&en_cours);
                            let nom = match &vue {
                                Vue::Toutes => b.toutes_les_captures,
                                Vue::Projet(None) => b.sans_projet,
                                Vue::Projet(Some(p)) => p.as_str(),
                            };
                            let reponse =
                                rangee_de_projet(ui, &j, nom, nombre, self.vue == vue, ici);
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
        let reponse = ui.add(
            egui::TextEdit::singleline(nom)
                .hint_text(b.nom_du_projet)
                .desired_width(f32::INFINITY),
        );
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
        let j = apparence::jetons(ui.ctx());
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
        let j = apparence::jetons(&ctx);
        let ppp = ctx.pixels_per_point();
        let Some(inventaire) = &self.inventaire else {
            return Vec::new();
        };
        let forme = self.forme;
        let marge = match forme {
            Forme::Fenetre => MARGE,
            Forme::Tiroir => MARGE_DU_TIROIR,
        };
        let largeur = ui.available_width();
        let utile = largeur - 2.0 * marge;
        let colonnes = (((utile + ECART.x) / (TUILE.x + ECART.x)).floor() as usize).max(1);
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
        let mut y = marge * 0.6;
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
        let mut i = 0;
        while i < rangs.len() {
            let mois = &inventaire.captures[rangs[i]].mois;
            let fin = rangs[i..]
                .iter()
                .position(|&r| &inventaire.captures[r].mois != mois)
                .map_or(rangs.len(), |n| i + n);
            cases.push((
                Rect::from_min_size(Pos2::new(marge, y), Vec2::new(utile, ENTETE_MOIS)),
                Case::Mois {
                    mois: mois.clone(),
                    nombre: fin - i,
                },
            ));
            y += ENTETE_MOIS;
            for (n, &rang) in rangs[i..fin].iter().enumerate() {
                let (ligne, colonne) = (n / colonnes, n % colonnes);
                let coin = Pos2::new(
                    marge + colonne as f32 * (TUILE.x + ECART.x),
                    y + ligne as f32 * (TUILE.y + ECART.y),
                );
                cases.push((Rect::from_min_size(coin, TUILE), Case::Capture(rang)));
            }
            let lignes = (fin - i).div_ceil(colonnes);
            y += lignes as f32 * (TUILE.y + ECART.y) + 6.0;
            i = fin;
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
        for (rect, case) in &cases {
            let rect = rect.translate(origine);
            match case {
                Case::Capture(rang) => {
                    let fiche = &inventaire.captures[*rang];
                    let choisie = match forme {
                        Forme::Fenetre => self.choisies.contains(&fiche.visible),
                        Forme::Tiroir => en_evidence.as_ref() == Some(&fiche.visible),
                    };
                    if en_evidence.as_ref() == Some(&fiche.visible) && defiler {
                        ui.scroll_to_rect(rect.expand(ECART.y), None);
                    }
                    if !ui.is_rect_visible(rect) {
                        continue;
                    }
                    let apercu = fiche
                        .signature
                        .map(|s| self.apercus.apercu(&fiche.visible, s));
                    let parmi = plusieurs && choisie;
                    gestes.extend(tuile(
                        ui, &j, ppp, rect, fiche, choisie, parmi, apercu, forme, &projets,
                    ));
                }
                Case::Mois { mois, nombre } => {
                    if ui.is_rect_visible(rect) {
                        entete(ui, &j, rect, mois, *nombre);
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
        gestes
    }

    /// Dessine la fenêtre. Rend faux quand elle doit se fermer.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.fermer = true;
        }
        self.suivre_le_disque(&ctx);
        self.clavier(&ctx);

        plateforme::fondre_les_barres_de_titre();
        let j = apparence::jetons(&ctx);
        let m = apparence::mesures();
        let fond = Frame::new().fill(j.chrome).inner_margin(Margin::ZERO);
        let barre = self.barre(&ctx);
        // Sous macOS, la barre d'outils d'AppKit ; fenêtre introuvable, egui la dessine.
        let natifs = if chrome::natif() {
            appkit::barre(&ctx, &barre)
        } else {
            None
        };
        let evenements = natifs.unwrap_or_else(|| {
            let mut evenements = Vec::new();
            egui::Panel::top("barre-de-la-bibliotheque")
                .exact_size(m.hauteur_outils)
                .frame(fond)
                .show(ui, |ui| evenements = chrome::dessiner_barre(ui, &barre));
            evenements
        });
        let mut gestes = self.gestes_de_la_barre(evenements);
        egui::Panel::bottom("etat-de-la-bibliotheque")
            .exact_size(m.hauteur_etat)
            .frame(fond)
            .show(ui, |ui| self.etat(ui));
        egui::Panel::left("projets-de-la-bibliotheque")
            .exact_size(LARGEUR_DES_PROJETS)
            .resizable(false)
            .frame(fond.inner_margin(Margin::symmetric(10, 8)))
            .show(ui, |ui| gestes.extend(self.colonne_des_projets(ui)));
        egui::CentralPanel::default()
            .frame(Frame::new().fill(j.toile))
            .show(ui, |ui| gestes.extend(self.toile(ui)));
        for geste in gestes {
            self.faire(geste);
        }
        self.suivre_le_mode_operatoire(&ctx);
        if let Some(zone) = self.zone_toile {
            let forme = composants::FormeDuBandeau::Systeme;
            composants::bandeau(&ctx, zone, &mut self.message, "bibliotheque", forme);
        }
        !self.fermer
    }

    /// Dessine le tiroir dans `ui`, la colonne que l'éditeur lui donne. Le clavier reste à
    /// l'éditeur — `Suppr`, `Échap`, `⌘C` y agissent sur l'annotation et l'image ouverte —,
    /// sauf quand le champ de recherche l'a ; ses messages, l'éditeur les reprend par
    /// [`Gestionnaire::message`].
    pub fn afficher_en_tiroir(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.suivre_le_disque(&ctx);
        let j = apparence::jetons(&ctx);
        let chrome = Frame::new().fill(j.chrome).inner_margin(Margin::ZERO);
        let mut gestes = Vec::new();
        egui::Panel::top("entete-du-tiroir")
            .exact_size(HAUTEUR_ENTETE_DU_TIROIR)
            .show_separator_line(false)
            .frame(chrome)
            .show(ui, |ui| gestes.extend(self.entete_du_tiroir(ui)));
        egui::Panel::bottom("etat-du-tiroir")
            .exact_size(apparence::mesures().hauteur_etat)
            .frame(chrome)
            .show(ui, |ui| self.etat(ui));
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
        if a_la_main && !self.avait_la_main {
            self.relire();
        }
        self.avait_la_main = a_la_main;
        self.recevoir_la_lecture();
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
        icones::dessiner(ui.painter(), carre, icone, j.texte_second, j.toile, 0.0);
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
    inventaire
        .captures
        .iter()
        .filter(|f| f.texte_a_lire())
        .count()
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
    peintre.rect_filled(rect, CornerRadius::same(10), j.chrome);
    peintre.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, j.filet),
        StrokeKind::Inside,
    );
    let icone = Rect::from_min_size(rect.min + Vec2::new(14.0, 14.0), Vec2::splat(20.0));
    icones::dessiner(peintre, icone, Icone::Alerte, j.erreur, j.chrome, 0.0);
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

/// L'en-tête d'un mois : « Novembre 2026 », et combien de captures il compte.
fn entete(ui: &egui::Ui, j: &Jetons, rect: Rect, mois: &str, nombre: usize) {
    let lettres = bibliotheque::mois_en_lettres(mois);
    let mut caracteres = lettres.chars();
    let titre: String = caracteres
        .next()
        .map(|c| c.to_uppercase().chain(caracteres).collect())
        .unwrap_or_default();
    let peintre = ui.painter();
    let base = rect.bottom() - 12.0;
    let galee = peintre.layout_no_wrap(
        titre,
        apparence::gras(apparence::mesures().texte + 1.0),
        j.texte,
    );
    let largeur = galee.size().x;
    peintre.galley(
        Pos2::new(rect.left(), base - galee.size().y),
        galee,
        j.texte,
    );
    let compte = peintre.layout_no_wrap(
        (tr().bibliotheque.nombre_de_captures)(nombre),
        FontId::proportional(apparence::mesures().petit),
        j.texte_second,
    );
    peintre.galley(
        Pos2::new(rect.left() + largeur + 10.0, base - compte.size().y - 1.0),
        compte,
        j.texte_second,
    );
}

/// Une rangée de la colonne des projets : son nom, son nombre de captures, et un point
/// d'accent pour le projet où vont les nouvelles captures. Choisie, elle se teinte comme une
/// case de la grille.
fn rangee_de_projet(
    ui: &mut egui::Ui,
    j: &Jetons,
    nom: &str,
    nombre: usize,
    choisie: bool,
    en_cours: bool,
) -> egui::Response {
    let largeur = ui.available_width();
    let (rect, reponse) =
        ui.allocate_exact_size(Vec2::new(largeur, RANGEE_DE_PROJET), Sense::click());
    reponse.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, choisie, nom));
    let t = composants::survol(ui, &reponse, true);
    let m = apparence::mesures();
    let arrondi = CornerRadius::same(m.arrondi.max(4));
    let peintre = ui.painter();
    if choisie {
        let fond = if apparence::systeme() == apparence::Systeme::MacOs {
            j.presse
        } else {
            accent_de_selection(j)
        };
        peintre.rect_filled(rect, arrondi, fond);
    } else if t > 0.0 {
        peintre.rect_filled(rect, arrondi, j.survol.gamma_multiply(t));
    }
    let compte = peintre.layout_no_wrap(
        nombre.to_string(),
        FontId::proportional(m.petit),
        j.texte_second,
    );
    let droite = rect.right() - 8.0;
    peintre.galley(
        Pos2::new(
            droite - compte.size().x,
            rect.center().y - compte.size().y / 2.0,
        ),
        Arc::clone(&compte),
        j.texte_second,
    );
    let mut fin_du_nom = droite - compte.size().x - 8.0;
    if en_cours {
        let point = Pos2::new(fin_du_nom - 3.0, rect.center().y);
        peintre.circle_filled(point, 3.5, j.accent);
        fin_du_nom -= 14.0;
    }
    let debut = rect.left() + 8.0;
    let galee = ligne(ui, nom, m.texte, j.texte, (fin_du_nom - debut).max(0.0));
    ui.painter().galley(
        Pos2::new(debut, rect.center().y - galee.size().y / 2.0),
        galee,
        j.texte,
    );
    reponse
}

/// Le fond d'une case choisie sous Windows et GNOME : l'accent, léger, sur la toile.
fn accent_de_selection(j: &Jetons) -> Color32 {
    apparence::pose_sur(
        j.toile,
        j.accent.gamma_multiply(if j.sombre { 0.30 } else { 0.16 }),
    )
}

/// Une ligne de texte coupée d'un « … » à `largeur`.
fn ligne(ui: &egui::Ui, texte: &str, taille: f32, couleur: Color32, largeur: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        texte.to_owned(),
        TextFormat::simple(FontId::proportional(taille), couleur),
    );
    job.wrap = TextWrapping::truncate_at_width(largeur);
    ui.ctx().fonts_mut(|f| f.layout_job(job))
}

/// `19 nov. · 14:02` : quand la capture a été prise, d'après son nom.
fn quand(fiche: &Fiche) -> Option<String> {
    let [_, mois, jour, heure, minute, _] = bibliotheque::instant_du_nom(&fiche.nom)?;
    (1..=12)
        .contains(&mois)
        .then(|| (tr().commun.date_courte)(jour, mois, heure, minute))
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

    // Le fond de la case de l'image : un voile au survol, plus franc pour la choisie — comme
    // le Finder. Sous Windows et GNOME, la case entière se teinte de l'accent, comme dans
    // l'Explorateur et Fichiers, et le nom garde son encre.
    let m = apparence::mesures();
    let teinte = apparence::systeme() != apparence::Systeme::MacOs;
    let case = Rect::from_min_size(
        rect.min + Vec2::new((TUILE.x - CASE_IMAGE.x) / 2.0, 6.0),
        CASE_IMAGE,
    );
    let fond = case.expand(5.0);
    if teinte {
        let entiere = rect.shrink2(Vec2::new(2.0, 0.0));
        let arrondi = CornerRadius::same(m.arrondi.max(4));
        if choisie {
            peintre.rect_filled(entiere, arrondi, accent_de_selection(j));
            if apparence::systeme() == apparence::Systeme::Windows {
                peintre.rect_stroke(
                    entiere,
                    arrondi,
                    Stroke::new(1.0, j.accent.gamma_multiply(0.6)),
                    StrokeKind::Inside,
                );
            }
        } else if t > 0.0 {
            peintre.rect_filled(entiere, arrondi, j.survol.gamma_multiply(t));
        }
    } else if choisie {
        peintre.rect_filled(fond, CornerRadius::same(9), j.presse);
    } else if t > 0.0 {
        peintre.rect_filled(fond, CornerRadius::same(9), j.survol.gamma_multiply(t));
    }

    // L'image, entière dans sa case, sans être agrandie, et calée sur les pixels.
    let taille_source = match &apercu {
        Some(Apercu::Pret(texture)) | Some(Apercu::Attente(Some(texture))) => {
            Some(texture.size_vec2())
        }
        _ => fiche.dimensions.map(|(l, h)| Vec2::new(l as f32, h as f32)),
    };
    let image = match taille_source {
        Some(taille) if taille.x > 0.0 && taille.y > 0.0 => {
            // Jamais plus d'un pixel d'écran par pixel de l'image, comme dans l'éditeur.
            let s = (CASE_IMAGE.x / taille.x)
                .min(CASE_IMAGE.y / taille.y)
                .min(1.0 / ppp);
            let taille = (taille * s).max(Vec2::splat(4.0));
            let coin = case.center() - taille / 2.0;
            let coin = Pos2::new((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
            Rect::from_min_size(coin, taille)
        }
        _ => case,
    };
    let texture = match &apercu {
        Some(Apercu::Pret(texture)) | Some(Apercu::Attente(Some(texture))) => Some(texture.id()),
        _ => None,
    };
    if texture.is_some() {
        peintre.add(
            Shadow {
                offset: [0, 2],
                blur: 8,
                spread: 0,
                color: j.ombre_capture.gamma_multiply(0.6),
            }
            .as_shape(image, CornerRadius::ZERO),
        );
    }
    match texture {
        Some(id) => {
            peintre.image(
                id,
                image,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            peintre.rect_filled(image, CornerRadius::ZERO, j.groupe);
        }
    }
    peintre.rect_stroke(
        image,
        0.0,
        Stroke::new(
            1.0,
            if j.sombre {
                Color32::from_white_alpha(18)
            } else {
                Color32::from_black_alpha(26)
            },
        ),
        StrokeKind::Outside,
    );
    let mut infobulle = fiche.nom.clone();
    if let Some(fenetre) = fiche.provenance.as_ref().and_then(|p| p.fenetre.as_deref()) {
        infobulle.push('\n');
        infobulle.push_str(fenetre);
    }
    if let Some(Apercu::Echec(echec)) = &apercu {
        icones::dessiner(
            peintre,
            Rect::from_center_size(image.center(), Vec2::splat(22.0)),
            Icone::Alerte,
            j.erreur,
            j.groupe,
            0.0,
        );
        infobulle.push_str(&(tr().bibliotheque.apercu_illisible)(&echec.to_string()));
    }

    // La légende : l'application, puis la date et ce que porte la capture.
    let largeur = TUILE.x - 12.0;
    let titre = fiche.application().unwrap_or_else(|| fiche.nom.clone());
    let haut = case.bottom() + 9.0;
    let taille_titre = m.texte - 0.5;
    if choisie && !teinte {
        let galee = ligne(ui, &titre, taille_titre, j.sur_selection, largeur - 12.0);
        let pastille = Rect::from_center_size(
            Pos2::new(rect.center().x, haut + 9.0),
            Vec2::new(galee.size().x + 12.0, 18.0),
        );
        let peintre = ui.painter();
        peintre.rect_filled(pastille, CornerRadius::same(5), j.selection);
        peintre.galley(
            pastille.center() - galee.size() / 2.0,
            galee,
            j.sur_selection,
        );
    } else {
        let galee = ligne(ui, &titre, taille_titre, j.texte, largeur);
        ui.painter().galley(
            Pos2::new(
                rect.center().x - galee.size().x / 2.0,
                haut + 9.0 - galee.size().y / 2.0,
            ),
            galee,
            j.texte,
        );
    }
    // Un document illisible se signale par une icône rouge : le rouge en texte ne se lit
    // pas assez sur la toile claire (test de contraste d'`apparence`).
    let alerte = fiche.probleme.is_some();
    let detail = match quand(fiche) {
        _ if alerte => tr().bibliotheque.document_illisible.to_owned(),
        Some(quand) if fiche.annotations > 0 => {
            format!("{quand} · {}", nombre_d_annotations(fiche.annotations))
        }
        Some(quand) => quand,
        None if !fiche.avec_document => tr().bibliotheque.sans_document.to_owned(),
        None => fiche.nom.clone(),
    };
    let icone = if alerte { 12.0 + 4.0 } else { 0.0 };
    let galee = ligne(ui, &detail, m.petit, j.texte_second, largeur - icone);
    let gauche = rect.center().x - (galee.size().x + icone) / 2.0;
    if alerte {
        icones::dessiner(
            ui.painter(),
            Rect::from_min_size(
                Pos2::new(gauche, haut + 21.0 + galee.size().y / 2.0 - 6.0),
                Vec2::splat(12.0),
            ),
            Icone::Alerte,
            j.erreur,
            j.toile,
            0.0,
        );
    }
    ui.painter().galley(
        Pos2::new(gauche + icone, haut + 21.0),
        galee,
        j.texte_second,
    );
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

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-gestionnaire-{}-{nom}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// Range une capture de `application`, prise à 14 h `minute`.
    fn ranger(bibliotheque: &Bibliotheque, minute: u8, application: &str) -> PathBuf {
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

    fn lire(gestionnaire: &mut Gestionnaire) {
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
        assert!(fenetre.barre(&ctx).fin.iter().all(|e| match e {
            Element::Groupe(g) => g.articles.iter().all(|a| !a.permis || g.cle == DOSSIER),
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
}
