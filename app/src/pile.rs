//! Les vignettes empilées (issue #40, ADR 0033). Chaque capture pose sa carte dans le coin de
//! son écran ; les précédentes se rangent au-dessus, la plus récente au plus près du coin, et
//! la plus ancienne se ferme quand la pile atteindrait le haut de l'écran.
//!
//! Une zone lue en mode *Texte* (issue #35) pose aussi sa carte : le texte qu'elle a copié, ou
//! la raison pour laquelle elle n'a rien copié. La lecture se fait dans un fil ; la carte
//! paraît tout de suite, et dit qu'elle lit.
//!
//! Chaque carte est une fenêtre fille, « différée », à la taille de la carte : le système en
//! arrondit les coins et en porte l'ombre (ADR 0030). Elle se retrouve par son titre, pour sa
//! forme comme pour le glisser, ainsi que la bibliothèque (issue #10). Ce qui ne regarde
//! qu'elle — un clic sur *Copier*, un glisser — se fait dans sa fenêtre, et son message se pose
//! sur elle. Ce qui regarde la pile — ⌘C ou Ctrl+C, Échap, *Annoter*, *Fermer*,
//! *Tout fermer*, *Épingler* — remonte à la fenêtre principale, qui la tient.
//!
//! L'issue #60 y ajoute trois choses :
//!
//! - *Enregistrer sous…*, ⌘S ou Ctrl+S : la fenêtre principale demande où, et y écrit l'image
//!   aplatie — celle de la bibliothèque, filigrane de l'enregistrement compris ;
//! - le menu du clic droit, avec toutes les actions de la carte : celui du système sous macOS
//!   et Windows, dont le choix revient à la fenêtre principale par son identifiant, comme
//!   celui d'une épingle (ADR 0038) ; celui d'egui sous Linux ;
//! - la pile garde de quoi rouvrir ses dernières cartes fermées, la plus récente d'abord —
//!   jamais leur image : une capture se relit de la bibliothèque.
//!
//! L'issue #73 y ajoute la carte d'une capture faite pour le presse-papiers seulement (ADR
//! 0053) : la même allure, *Annoter* et *Enregistrer* au survol, et une minuterie — un fil
//! qui se vide au bas de la carte. Elle se ferme d'elle-même au bout du délai réglé, que le
//! survol suspend ; elle ne prend pas le clavier, qui reste à l'application où l'on colle.
//! Elle ne s'épingle ni ne se glisse, et ne se rouvre pas : rien d'elle n'est écrit. Rangée
//! par *Enregistrer*, elle devient une carte comme les autres.
//!
//! L'issue #317 y ajoute la carte d'un enregistrement, GIF ou vidéo : sa première image et sa
//! durée. *Lire* prend la place d'*Annoter* ; c'est le fichier qui se copie et se glisse.
//!
//! La panne silencieuse gardée ici : **une carte rouverte hors de tout écran**. Rouverte
//! longtemps après, une carte reviendrait sur un écran débranché depuis, sans que rien ne
//! se voie. Son écran se vérifie ; parti, le système la pose où il veut. Et pour la carte du
//! presse-papiers : **une capture perdue sans qu'on l'ait vue partir**. Sa minuterie ne
//! court que si la copie a réussi ; un échec, ou un avertissement, garde la carte jusqu'à ce
//! qu'on la ferme.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ccraft_coeur::{CoteDeLaVignette, ReglageDeLaVignette, SortieDeLImage, encoder_png};
use eframe::egui::{self, TextureOptions, ViewportBuilder, ViewportCommand, ViewportId};

use crate::apparence;
use crate::bibliotheque::{self, Entree, Sortie};
use crate::capture::Ecran;
use crate::capture::geometrie::{depart_de_la_vignette, empiler, reduire};
use crate::capture::nos_fenetres::Ephemere;
use crate::carte;
use crate::configuration::{self, Tampon};
use crate::dialogues::{Demande, Dialogue};
use crate::enregistrement::{self, Fini};
use crate::epingle;
use crate::langue::tr;
use crate::lecture::Lu;
use crate::plateforme::{self, ElementDeMenu};
use crate::selection::verrou;
use crate::volante::Volante;

/// Le début du titre des fenêtres des cartes : c'est par lui que macOS et Windows les
/// retrouvent.
const TITRE: &str = Ephemere::Vignette.prefixe();
/// La marge entre la pile et les bords de la zone utile de l'écran, en points.
const MARGE: [f32; 2] = [16.0, 16.0];
/// L'écart entre deux cartes de la pile, en points.
const ECART: f32 = 10.0;
/// Les passes pendant lesquelles macOS recalcule l'ombre d'une carte, d'après la forme qu'on
/// vient d'y dessiner. Sa fenêtre n'existe qu'après la passe qui la montre, et ne se dessine
/// qu'ensuite : plus de passes que pour la fenêtre principale (ADR 0030).
const PASSES_DE_L_OMBRE: u8 = 6;
/// Les passes pendant lesquelles on donne le clavier à une carte qui vient d'être posée : un
/// `Focus` envoyé avant que sa fenêtre existe se perd.
const PASSES_DU_CLAVIER: u8 = 3;
/// Le nombre de cartes fermées que la pile sait rouvrir (issue #60) : *Tout fermer* fait par
/// erreur sur une pile pleine se défait en entier. Ce qu'on en garde est petit — le chemin
/// d'une capture, le texte d'une lecture —, jamais une image.
const FERMEES: usize = 10;

/// Un message : une confirmation, ou un échec. Il se lit 5 secondes, 12 pour un échec.
pub struct Message {
    pub texte: String,
    pub erreur: bool,
    pub depuis: Instant,
}

impl Message {
    pub fn dire(texte: impl Into<String>) -> Message {
        Message {
            texte: texte.into(),
            erreur: false,
            depuis: Instant::now(),
        }
    }

    pub fn signaler(texte: impl Into<String>) -> Message {
        Message {
            texte: texte.into(),
            erreur: true,
            depuis: Instant::now(),
        }
    }

    /// Le temps qu'il reste à le lire, s'il en reste.
    fn a_lire(&self) -> Option<Duration> {
        let duree = Duration::from_secs(if self.erreur { 12 } else { 5 });
        duree.checked_sub(self.depuis.elapsed())
    }
}

/// Ce qu'une carte demande à la pile, depuis la dernière passe de la fenêtre principale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demandes {
    pub annoter: bool,
    pub fermer: bool,
    pub tout_fermer: bool,
    /// ⌘C ou Ctrl+C, dans la fenêtre de cette carte : il copie la carte survolée, ou la plus
    /// récente.
    pub copier: bool,
    /// Échap, dans la fenêtre de cette carte : il ferme la plus récente.
    pub echap: bool,
    /// Épingler sa capture : la carte se ferme, l'épingle la remplace (issue #36).
    pub epingler: bool,
    /// ⌘S ou Ctrl+S dans sa fenêtre, ou *Enregistrer sous…* de son menu : la fenêtre
    /// principale demande où écrire son image (issue #60).
    pub enregistrer: bool,
    /// Ranger dans la bibliothèque la capture faite pour le presse-papiers (issue #73).
    pub ranger: bool,
    /// Lire l'enregistrement (issue #317).
    pub lire: bool,
}

/// Ce qu'on fait d'une carte depuis le menu de son clic droit (issue #60).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Copier,
    CopierEtFermer,
    /// Copier le texte lu de l'autre façon.
    AutreVariante,
    EnregistrerSous,
    /// Ranger dans la bibliothèque une capture faite pour le presse-papiers (issue #73).
    Ranger,
    Annoter,
    Epingler,
    /// Lire l'enregistrement, le montrer dans son dossier (issue #317).
    Lire,
    Montrer,
    Fermer,
    ToutFermer,
}

/// Chaque action et son code, dans l'identifiant d'un choix du menu.
const ACTIONS: [(Action, &str); 11] = [
    (Action::Copier, "copier"),
    (Action::CopierEtFermer, "copier-et-fermer"),
    (Action::AutreVariante, "variante"),
    (Action::EnregistrerSous, "enregistrer"),
    (Action::Ranger, "ranger"),
    (Action::Annoter, "annoter"),
    (Action::Epingler, "epingler"),
    (Action::Lire, "lire"),
    (Action::Montrer, "montrer"),
    (Action::Fermer, "fermer"),
    (Action::ToutFermer, "tout-fermer"),
];

/// L'identifiant du choix `action` dans le menu de la carte `numero` : c'est lui que rend le
/// menu du système, et que la fenêtre principale lit.
pub fn identifiant_de_menu(numero: u64, action: Action) -> String {
    let code = ACTIONS
        .iter()
        .find(|(a, _)| *a == action)
        .map(|(_, code)| *code)
        .expect("chaque action a son code");
    format!("{TITRE}:{numero}:{code}")
}

/// La carte et l'action qu'un identifiant désigne, s'il vient du menu d'une carte — ni de
/// celui de l'icône, ni de celui d'une épingle.
pub fn depuis_le_menu(identifiant: &str) -> Option<(u64, Action)> {
    let reste = identifiant.strip_prefix(TITRE)?.strip_prefix(':')?;
    let (numero, code) = reste.split_once(':')?;
    let action = ACTIONS.iter().find(|(_, c)| *c == code)?.0;
    Some((numero.parse().ok()?, action))
}

/// Une carte de la pile : la vignette d'une capture rangée, ou celle d'une zone lue.
pub struct Vignette {
    /// Ce qui la distingue des autres cartes, sa fenêtre comprise.
    numero: u64,
    contenu: Contenu,
    ecran: Ecran,
    /// Les cadres des autres écrans au moment de la capture : la carte n'entre pas en passant
    /// sur l'un d'eux (issue #39).
    voisins: Vec<[f64; 4]>,
    /// Où est sa fenêtre, dans le repère des écrans : `None` tant qu'elle n'a pas de place.
    position: Option<[f64; 2]>,
    /// Le glissement vers sa place, tant qu'il dure : son entrée, ou la pile qui bouge.
    arrivee: Option<Arrivee>,
    ombre_a_refaire: u8,
    focaliser: u8,
    /// Où en est sa place auprès de Hyprland, qui seul déplace une fenêtre sous Wayland.
    suivi: plateforme::Suivi,
    /// Sa fenêtre prend le clavier en paraissant. Celle d'une capture faite pour le
    /// presse-papiers le laisse à l'application où l'on colle ; et ne change plus : egui
    /// referait la fenêtre.
    active: bool,
    pub message: Option<Message>,
    /// Le pointeur est sur sa fenêtre.
    survolee: bool,
    /// La carte d'une capture faite pour le presse-papiers se ferme d'elle-même une fois le
    /// délai réglé écoulé depuis cet instant, que le survol repousse (issue #73). `None` : elle
    /// reste — une carte rangée, ou dont la copie n'a pas réussi.
    minuterie: Option<Instant>,
    /// Le dialogue de *Enregistrer sous…* est ouvert sur elle.
    dialogue_ouvert: bool,
    pub demandes: Demandes,
}

/// Ce que porte une carte.
enum Contenu {
    Capture(Capture),
    Lecture(Lecture),
    Enregistrement(Enregistre),
}

/// Un enregistrement rangé, et ce qu'en montre la carte (issue #317).
struct Enregistre {
    fini: Fini,
    texture: egui::TextureHandle,
    apercu: Vec<u8>,
    deposee: Arc<AtomicBool>,
}

/// D'où vient une capture.
enum Origine {
    /// Rangée : son entrée dans la bibliothèque.
    Rangee(Entree),
    /// Faite pour le presse-papiers seulement (issue #73) : en mémoire, rien n'en est écrit.
    Volante(Arc<Volante>),
}

/// Une capture : d'où elle vient, l'image qui en sort, et ce qu'en montre la carte.
struct Capture {
    origine: Origine,
    sortie: Sortie,
    texture: egui::TextureHandle,
    /// L'image qui suit le pointeur pendant le glisser, en PNG.
    apercu: Vec<u8>,
    /// La configuration avec laquelle l'image visible a été écrite : un autre filigrane la
    /// fait réécrire avant qu'on la copie ou la glisse.
    generation: u64,
    /// Un glisser parti de cette carte a déposé la capture quelque part (issue #33).
    deposee: Arc<AtomicBool>,
}

impl Capture {
    /// Son entrée dans la bibliothèque, si elle y est rangée.
    fn entree(&self) -> Option<&Entree> {
        match &self.origine {
            Origine::Rangee(entree) => Some(entree),
            Origine::Volante(_) => None,
        }
    }

    /// Ce qui en sort, avec le filigrane `tampon` : relu de la bibliothèque, ou rendu en
    /// mémoire.
    fn sortir(&self, tampon: &Tampon) -> Result<Sortie, String> {
        match &self.origine {
            Origine::Rangee(entree) => bibliotheque::sortie(entree, tampon),
            Origine::Volante(volante) => volante.sortie(tampon),
        }
    }
}

/// Ce que la pile demande d'annoter.
#[derive(Clone, Debug, PartialEq)]
pub enum AAnnoter {
    /// Le document d'une capture rangée.
    Document(PathBuf),
    /// Une capture faite pour le presse-papiers, que l'éditeur ouvre en mémoire (issue #73).
    Volante(Arc<Volante>),
}

/// La lecture d'une zone (issue #35). Rien n'en est rangé : la zone n'existe plus qu'en
/// texte, dans le presse-papiers et sur la carte.
struct Lecture {
    etat: EtatDeLaLecture,
    /// D'où vient la lecture tant qu'elle n'est pas rendue.
    attente: Option<Receiver<Result<Lu, String>>>,
    /// Le texte se copie sur une seule ligne, plutôt qu'avec ses sauts de ligne.
    sur_une_ligne: bool,
}

/// Une carte fermée, et de quoi la rouvrir (issue #60) : son écran, et ce qu'elle portait.
struct Fermee {
    contenu: Rouvrable,
    ecran: Ecran,
    voisins: Vec<[f64; 4]>,
}

/// Ce que portait une carte fermée.
enum Rouvrable {
    /// Son entrée seulement : rouverte, elle se relit de la bibliothèque, telle que l'éditeur
    /// l'a laissée — et une capture jetée depuis ne se rouvre pas.
    Capture(Entree),
    /// Ce qu'elle a lu, ou la lecture qu'elle attend encore.
    Lecture(Lecture),
    /// Son fichier : rouverte, elle le relit.
    Enregistrement(PathBuf),
}

#[derive(Clone, Debug, PartialEq)]
enum EtatDeLaLecture {
    EnCours,
    Lue(Lu),
    Echouee(String),
}

/// Copie le texte lu : par le presse-papiers du système, qui dit s'il le refuse.
#[cfg(not(test))]
fn copier_texte(ctx: &egui::Context, texte: &str) -> Result<(), String> {
    plateforme::copier_texte(ctx, texte)
}

/// Sous test, par celui d'egui, sur les trois systèmes : les essais lisent ce qu'il reçoit,
/// et n'écrasent pas le presse-papiers de la machine — celui du Mac, où ils tournent aussi.
#[cfg(test)]
fn copier_texte(ctx: &egui::Context, texte: &str) -> Result<(), String> {
    ctx.copy_text(texte.to_owned());
    Ok(())
}

/// La carte glisse de `depart` à `fin`, dans le repère des écrans, en [`carte::ENTREE`].
struct Arrivee {
    debut: Instant,
    depart: [f64; 2],
    fin: [f64; 2],
}

/// Où en est un glissement commencé il y a `ecoule` secondes : ralenti vers la fin, fini à
/// `duree` — tout de suite si elle est nulle.
pub fn glissement(depart: [f64; 2], fin: [f64; 2], ecoule: f32, duree: f32) -> ([f64; 2], bool) {
    if ecoule >= duree {
        return (fin, true);
    }
    let t = f64::from((ecoule / duree).clamp(0.0, 1.0));
    let k = 1.0 - (1.0 - t).powi(3);
    (
        [
            depart[0] + (fin[0] - depart[0]) * k,
            depart[1] + (fin[1] - depart[1]) * k,
        ],
        false,
    )
}

/// Ce que dit une copie : sa confirmation, un avertissement si elle part sans le filigrane
/// qu'on ne sait pas lire, ou son échec.
pub fn message_de_la_copie(
    copie: Result<String, String>,
    tampon: &configuration::Tampon,
) -> Message {
    match copie {
        Ok(texte) if tampon.alerte() => Message::signaler(texte),
        Ok(texte) => Message::dire(texte),
        Err(e) => Message::signaler((tr().commun.impossible_de_copier)(&e)),
    }
}

/// Le délai de la carte d'une capture faite pour le presse-papiers (issue #73).
fn delai_du_presse_papiers(reglage: ReglageDeLaVignette) -> Duration {
    Duration::from_secs(u64::from(reglage.secondes_du_presse_papiers()))
}

/// La carte se ferme-t-elle parce qu'un glisser a déposé sa capture ? Seulement si les
/// réglages le demandent (issue #33). Le dépôt se lit une fois, que la carte se ferme ou non :
/// régler la fermeture après coup ne ferme pas sur un dépôt d'avant.
fn fermer_apres_le_glisser(deposee: &AtomicBool, reglage: ReglageDeLaVignette) -> bool {
    deposee.swap(false, Ordering::AcqRel) && reglage.fermer_apres_glisser
}

impl Vignette {
    pub fn new(
        ctx: &egui::Context,
        entree: Entree,
        ecran: Ecran,
        voisins: Vec<[f64; 4]>,
        configuration: &configuration::Partage,
    ) -> Result<Vignette, String> {
        let generation = configuration.generation();
        let sortie = bibliotheque::sortie(
            &entree,
            &configuration.tampon(SortieDeLImage::Enregistrement),
        )?;
        let (texture, apercu) = Vignette::images(ctx, &sortie.image)?;
        Ok(Vignette::avec(
            Contenu::Capture(Capture {
                origine: Origine::Rangee(entree),
                sortie,
                texture,
                apercu,
                generation,
                deposee: Arc::default(),
            }),
            ecran,
            voisins,
        ))
    }

    /// La carte d'une capture faite pour le presse-papiers seulement (issue #73) : son image
    /// rendue en mémoire. Elle ne prend pas le clavier ; sa minuterie attend la copie
    /// ([`Vignette::armer`]).
    pub fn volante(
        ctx: &egui::Context,
        volante: Volante,
        ecran: Ecran,
        voisins: Vec<[f64; 4]>,
        configuration: &configuration::Partage,
    ) -> Result<Vignette, String> {
        let generation = configuration.generation();
        let sortie = volante.sortie(&configuration.tampon(SortieDeLImage::Enregistrement))?;
        let (texture, apercu) = Vignette::images(ctx, &sortie.image)?;
        let mut vignette = Vignette::avec(
            Contenu::Capture(Capture {
                origine: Origine::Volante(Arc::new(volante)),
                sortie,
                texture,
                apercu,
                generation,
                deposee: Arc::default(),
            }),
            ecran,
            voisins,
        );
        vignette.active = false;
        vignette.focaliser = 0;
        Ok(vignette)
    }

    /// La carte d'un enregistrement rangé (issue #317).
    pub fn d_un_enregistrement(
        ctx: &egui::Context,
        fini: Fini,
        ecran: Ecran,
        voisins: Vec<[f64; 4]>,
    ) -> Result<Vignette, String> {
        let (texture, apercu) = Vignette::images(ctx, &fini.affiche)?;
        Ok(Vignette::avec(
            Contenu::Enregistrement(Enregistre {
                fini,
                texture,
                apercu,
                deposee: Arc::default(),
            }),
            ecran,
            voisins,
        ))
    }

    /// La capture faite pour le presse-papiers qu'elle porte, si c'en est une.
    pub fn la_volante(&self) -> Option<&Arc<Volante>> {
        match &self.capture()?.origine {
            Origine::Volante(volante) => Some(volante),
            Origine::Rangee(_) => None,
        }
    }

    /// Lance sa minuterie, si c'est la carte d'une capture faite pour le presse-papiers et
    /// que son message — la copie, et ce que la capture avait à dire — n'est ni un échec ni
    /// un avertissement : celui-là doit se lire, la carte reste.
    pub fn armer(&mut self) {
        let a_lire = self.message.as_ref().is_some_and(|m| m.erreur);
        if self.la_volante().is_some() && !a_lire {
            self.minuterie = Some(Instant::now());
        }
    }

    /// Le temps qu'il lui reste, de `delai` : `None` si elle n'a pas de minuterie. Survolée,
    /// ou pendant qu'on choisit où l'enregistrer, elle a tout son temps.
    fn reste(&self, delai: Duration, maintenant: Instant) -> Option<Duration> {
        let depuis = self.minuterie?;
        Some(if self.survolee || self.dialogue_ouvert {
            delai
        } else {
            delai.saturating_sub(maintenant.saturating_duration_since(depuis))
        })
    }

    /// La capture faite pour le presse-papiers qu'elle portait est rangée en `entree` : la
    /// carte en devient une ordinaire — sans minuterie, et qui se rouvrira.
    pub fn rangee(&mut self, entree: Entree) {
        if let Contenu::Capture(capture) = &mut self.contenu {
            capture.origine = Origine::Rangee(entree);
        }
        self.minuterie = None;
    }

    /// La carte d'une zone qu'on lit (issue #35) : elle paraît tout de suite, et attend ce que
    /// rendra `attente`.
    pub fn de_lecture(
        ecran: Ecran,
        voisins: Vec<[f64; 4]>,
        attente: Receiver<Result<Lu, String>>,
        sur_une_ligne: bool,
    ) -> Vignette {
        Vignette::avec(
            Contenu::Lecture(Lecture {
                etat: EtatDeLaLecture::EnCours,
                attente: Some(attente),
                sur_une_ligne,
            }),
            ecran,
            voisins,
        )
    }

    fn avec(contenu: Contenu, ecran: Ecran, voisins: Vec<[f64; 4]>) -> Vignette {
        Vignette {
            numero: 0,
            contenu,
            ecran,
            voisins,
            position: None,
            arrivee: None,
            ombre_a_refaire: PASSES_DE_L_OMBRE,
            focaliser: PASSES_DU_CLAVIER,
            suivi: plateforme::Suivi::default(),
            active: true,
            message: None,
            survolee: false,
            minuterie: None,
            dialogue_ouvert: false,
            demandes: Demandes::default(),
        }
    }

    /// La capture que porte cette carte, si c'en est une.
    fn capture(&self) -> Option<&Capture> {
        match &self.contenu {
            Contenu::Capture(capture) => Some(capture),
            Contenu::Lecture(_) | Contenu::Enregistrement(_) => None,
        }
    }

    fn images(
        ctx: &egui::Context,
        image: &ccraft_coeur::ImageRvba,
    ) -> Result<(egui::TextureHandle, Vec<u8>), String> {
        let affichee = reduire(image, 720);
        let texture = ctx.load_texture(
            "vignette",
            egui::ColorImage::from_rgba_unmultiplied(
                [affichee.largeur() as usize, affichee.hauteur() as usize],
                affichee.octets(),
            ),
            TextureOptions::LINEAR,
        );
        let apercu = encoder_png(&reduire(image, 192)).map_err(|e| e.to_string())?;
        Ok((texture, apercu))
    }

    /// Relit l'image après un enregistrement de l'éditeur, ou un changement du filigrane —
    /// qui réécrit l'image visible. Un cadre posé dans l'éditeur change la taille de l'image,
    /// donc celle de la carte, et son ombre. Une carte de texte n'a rien à relire.
    pub fn relire(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Result<(), String> {
        let Contenu::Capture(capture) = &mut self.contenu else {
            return Ok(());
        };
        let generation = configuration.generation();
        capture.sortie = capture.sortir(&configuration.tampon(SortieDeLImage::Enregistrement))?;
        (capture.texture, capture.apercu) = Vignette::images(ctx, &capture.sortie.image)?;
        capture.generation = generation;
        self.ombre_a_refaire = PASSES_DE_L_OMBRE;
        Ok(())
    }

    /// Relit l'image si le filigrane a changé depuis qu'elle a été écrite.
    fn a_jour(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Result<(), String> {
        match self.capture() {
            Some(capture) if capture.generation != configuration.generation() => {
                self.relire(ctx, configuration)
            }
            _ => Ok(()),
        }
    }

    /// La carte et l'image qu'elle porte, en points.
    fn dimensions(&self) -> carte::Dimensions {
        match &self.contenu {
            Contenu::Capture(capture) => carte::dimensions(
                capture.sortie.image.largeur(),
                capture.sortie.image.hauteur(),
            ),
            Contenu::Lecture(_) => carte::dimensions_de_la_lecture(),
            Contenu::Enregistrement(e) => {
                let [l, h] = e.fini.taille;
                carte::dimensions(l, h)
            }
        }
    }

    pub fn titre(&self) -> String {
        Ephemere::Vignette.titre(self.numero)
    }

    pub fn identifiant(&self) -> ViewportId {
        ViewportId::from_hash_of(("vignette", self.numero))
    }

    /// Sa fenêtre : sans bordure, au-dessus de tout, hors de la barre des tâches, à la taille
    /// de la carte et à sa place. egui la déplace et la redimensionne quand elles changent.
    fn constructeur(&self) -> ViewportBuilder {
        let base = ViewportBuilder::default()
            .with_title(self.titre())
            .with_app_id(plateforme::APPLICATION)
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_always_on_top()
            .with_active(self.active)
            .with_inner_size(self.dimensions().carte);
        match self.position {
            Some(position) => {
                let [x, y] = plateforme::vers_points(position, self.ecran.unite_par_point as f32);
                base.with_position(egui::pos2(x, y))
            }
            None => base,
        }
    }

    /// La zone où se pose la pile de son écran, dans le repère des écrans.
    fn zone(&self) -> Option<[f64; 4]> {
        self.ecran.zone_utile.or(self.ecran.cadre)
    }

    pub fn signaler(&mut self, texte: impl Into<String>) {
        self.message = Some(Message::signaler(texte));
    }

    /// Ce qu'il faut pour la rouvrir, une fois fermée : l'entrée d'une capture, ce qu'une
    /// zone a lu — ou la lecture qu'elle attend encore, qui la suit. `None` pour une capture
    /// faite pour le presse-papiers : rien d'elle n'est écrit, elle ne se rouvre pas.
    fn pour_la_rouvrir(&mut self) -> Option<Fermee> {
        let contenu = match &mut self.contenu {
            Contenu::Capture(capture) => Rouvrable::Capture(capture.entree()?.clone()),
            Contenu::Lecture(lecture) => Rouvrable::Lecture(Lecture {
                etat: lecture.etat.clone(),
                attente: lecture.attente.take(),
                sur_une_ligne: lecture.sur_une_ligne,
            }),
            Contenu::Enregistrement(e) => Rouvrable::Enregistrement(e.fini.fichier.clone()),
        };
        Some(Fermee {
            contenu,
            ecran: self.ecran.clone(),
            voisins: self.voisins.clone(),
        })
    }

    /// Fait `action`, choisie dans son menu (issue #60). Copier se fait tout de suite, sur
    /// cette carte ; le reste devient une demande, que [`Pile::suivre`] lit comme celles de
    /// ses boutons.
    pub fn agir(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        action: Action,
    ) {
        match action {
            Action::Copier | Action::CopierEtFermer => {
                let copiee = self.copier(ctx, configuration);
                self.demandes.fermer |= copiee && action == Action::CopierEtFermer;
            }
            Action::AutreVariante => self.changer_de_variante(ctx, configuration),
            Action::EnregistrerSous => self.demandes.enregistrer = true,
            Action::Ranger => self.demandes.ranger = true,
            Action::Annoter => self.demandes.annoter = true,
            Action::Epingler => self.demandes.epingler = true,
            Action::Lire => self.demandes.lire = true,
            Action::Montrer => {
                if let Contenu::Enregistrement(e) = &self.contenu
                    && let Err(e) = plateforme::montrer_dans_le_dossier(&e.fini.fichier)
                {
                    self.signaler((tr().bibliotheque.dossier_ne_s_ouvre_pas)(&e));
                }
            }
            Action::Fermer => self.demandes.fermer = true,
            Action::ToutFermer => self.demandes.tout_fermer = true,
        }
    }

    /// Le menu de son clic droit (issue #60) : toutes ses actions, chacune avec sa touche
    /// s'il y en a une. Une capture se copie, s'enregistre, s'annote et s'épingle ; une zone
    /// lue se copie de ses deux façons ; toutes se ferment. `empilee` : d'autres cartes sont
    /// posées, *Tout fermer* les ferme.
    pub fn menu(&self, ctx: &egui::Context, empilee: bool) -> Vec<ElementDeMenu> {
        let (c, v) = (&tr().commun, &tr().vignette);
        let touche =
            |cle| ctx.format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, cle));
        let choix = |action, texte: String| ElementDeMenu::Choix {
            id: identifiant_de_menu(self.numero, action),
            texte,
            coche: None,
            actif: true,
            raccourci: None,
        };
        let copies = || {
            [
                choix(
                    Action::Copier,
                    format!("{} ({})", c.copier, touche(egui::Key::C)),
                ),
                choix(Action::CopierEtFermer, c.copier_et_fermer.into()),
            ]
        };
        let mut elements = Vec::new();
        match &self.contenu {
            // Faite pour le presse-papiers (issue #73) : elle s'annote et se range d'abord ;
            // elle ne s'épingle pas — rien d'elle n'est sur le disque.
            Contenu::Capture(_) if self.la_volante().is_some() => {
                elements.push(choix(Action::Annoter, c.annoter.into()));
                elements.push(choix(Action::Ranger, v.ranger_dans_la_bibliotheque.into()));
                elements.push(choix(
                    Action::EnregistrerSous,
                    format!("{} ({})", v.enregistrer_sous, touche(egui::Key::S)),
                ));
                elements.extend(copies());
            }
            Contenu::Capture(_) => {
                elements.extend(copies());
                elements.push(choix(
                    Action::EnregistrerSous,
                    format!("{} ({})", v.enregistrer_sous, touche(egui::Key::S)),
                ));
                elements.push(choix(Action::Annoter, c.annoter.into()));
                elements.push(choix(Action::Epingler, tr().epingle.epingler.into()));
            }
            Contenu::Enregistrement(_) => {
                let b = &tr().bibliotheque;
                elements.push(choix(Action::Lire, tr().enregistrement.lire.into()));
                elements.extend(copies());
                let dossier = if cfg!(target_os = "macos") {
                    b.afficher_dans_le_finder
                } else if cfg!(target_os = "windows") {
                    b.afficher_dans_l_explorateur
                } else {
                    b.ouvrir_son_dossier
                };
                elements.push(choix(Action::Montrer, dossier.into()));
            }
            Contenu::Lecture(lecture) => {
                if let EtatDeLaLecture::Lue(lu) = &lecture.etat {
                    elements.extend(copies());
                    if let Lu::Texte(_) = lu {
                        let l = &tr().lecture;
                        let variante = if lecture.sur_une_ligne {
                            l.ligne_a_ligne
                        } else {
                            l.sur_une_ligne
                        };
                        elements.push(choix(Action::AutreVariante, variante.into()));
                    }
                }
            }
        }
        if !elements.is_empty() {
            elements.push(ElementDeMenu::Separateur);
        }
        elements.push(choix(
            Action::Fermer,
            format!("{} ({})", c.fermer, c.touche_echap),
        ));
        if empilee {
            elements.push(choix(Action::ToutFermer, v.tout_fermer.into()));
        }
        elements
    }

    /// Ce qui s'épingle d'elle, et l'écran où elle est : une capture rangée. Rien d'une
    /// capture faite pour le presse-papiers n'est sur le disque, et une lecture n'a pas
    /// d'image.
    pub fn a_epingler(&self) -> Option<(Entree, Ecran)> {
        let entree = self.capture()?.entree()?;
        Some((entree.clone(), self.ecran.clone()))
    }

    /// Ce qu'*Enregistrer sous…* écrit (issue #60) : le nom de l'image visible, ses octets —
    /// l'image aplatie, filigrane de l'enregistrement compris, relue s'il a changé —, et ce
    /// filigrane. Le profil la contrôle d'abord. `None` pour une zone lue : elle n'a pas
    /// d'image.
    fn a_enregistrer(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Option<Result<(String, Vec<u8>, Tampon), String>> {
        self.capture()?;
        if let Err(e) = self.a_jour(ctx, configuration) {
            return Some(Err(e));
        }
        let sortie = &self.capture()?.sortie;
        if let Err(e) = sortie.verifier(configuration) {
            return Some(Err(e));
        }
        let nom = sortie
            .fichier
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Some(Ok((nom, sortie.png.clone(), sortie.tampon.clone())))
    }

    /// Copie l'image, ou le texte lu ; ce qui en sort se lit sur cette carte. Une lecture
    /// en cours ou en échec n'a rien à copier.
    pub fn copier(&mut self, ctx: &egui::Context, configuration: &configuration::Partage) -> bool {
        let message = match &self.contenu {
            Contenu::Capture(_) => self.copie(ctx, configuration),
            Contenu::Enregistrement(e) => {
                match enregistrement::copier(ctx, &e.fini.fichier, configuration) {
                    Ok(texte) => Message::dire(texte),
                    Err(e) => Message::signaler((tr().commun.impossible_de_copier)(&e)),
                }
            }
            Contenu::Lecture(lecture) => {
                let EtatDeLaLecture::Lue(lu) = &lecture.etat else {
                    return false;
                };
                match (copier_texte(ctx, &lu.ecrire(lecture.sur_une_ligne)), lu) {
                    (Err(e), _) => Message::signaler((tr().commun.impossible_de_copier)(&e)),
                    (Ok(()), Lu::Codes(codes)) => {
                        Message::dire((tr().lecture.codes_copies)(codes.len()))
                    }
                    (Ok(()), Lu::Texte(texte)) => Message::dire((tr().lecture.texte_copie)(
                        texte.rangees(),
                        !lecture.sur_une_ligne,
                    )),
                }
            }
        };
        let reussie = !message.erreur;
        self.message = Some(message);
        if !reussie {
            self.minuterie = None;
        } else if self.minuterie.is_none() {
            self.armer();
        }
        reussie
    }

    /// Copie l'image, et rend ce qu'il faut en dire : une confirmation, ou un échec — une
    /// copie refusée, ou faite sans le filigrane qu'on ne sait pas lire. Une carte de lecture,
    /// que [`Vignette::copier`] traite à part, n'a pas d'image : rien ne s'y copie.
    pub fn copie(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Message {
        let tampon = configuration.tampon(SortieDeLImage::Copie);
        let copie = self
            .a_jour(ctx, configuration)
            .and_then(|()| match self.capture() {
                Some(capture) => capture.sortie.copier_controlee(ctx, configuration),
                None => Ok(String::new()),
            });
        message_de_la_copie(copie, &tampon)
    }

    /// Le texte lu passe de ses sauts de ligne à une seule ligne, ou l'inverse, et se copie
    /// ainsi.
    fn changer_de_variante(&mut self, ctx: &egui::Context, configuration: &configuration::Partage) {
        if let Contenu::Lecture(lecture) = &mut self.contenu {
            lecture.sur_une_ligne = !lecture.sur_une_ligne;
            self.copier(ctx, configuration);
        }
    }

    /// Prend la lecture si elle est rendue, et la copie : rend vrai si la carte a changé. Un
    /// fil arrêté sans rien rendre est un échec, pas une attente sans fin.
    fn recevoir(&mut self, ctx: &egui::Context, configuration: &configuration::Partage) -> bool {
        let Contenu::Lecture(lecture) = &mut self.contenu else {
            return false;
        };
        let Some(attente) = &lecture.attente else {
            return false;
        };
        lecture.etat = match attente.try_recv() {
            Ok(Ok(lu)) => EtatDeLaLecture::Lue(lu),
            Ok(Err(e)) => EtatDeLaLecture::Echouee(e),
            Err(TryRecvError::Disconnected) => {
                EtatDeLaLecture::Echouee(tr().lecture.interrompue.into())
            }
            Err(TryRecvError::Empty) => return false,
        };
        lecture.attente = None;
        self.copier(ctx, configuration);
        true
    }

    /// Ce qu'il faut pour glisser l'image visible : elle doit porter le filigrane réglé. Une
    /// carte de texte ne se glisse pas.
    fn pour_le_glisser(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Option<Result<(String, std::path::PathBuf, Vec<u8>, Arc<AtomicBool>), String>> {
        if let Err(e) = self.a_jour(ctx, configuration) {
            return Some(Err(e));
        }
        if let Contenu::Enregistrement(e) = &self.contenu {
            return Some(enregistrement::verifier(configuration).map(|()| {
                let fichier = &e.fini.fichier;
                let absolu = std::fs::canonicalize(fichier).unwrap_or_else(|_| fichier.clone());
                (
                    self.titre(),
                    absolu,
                    e.apercu.clone(),
                    Arc::clone(&e.deposee),
                )
            }));
        }
        let capture = self.capture()?;
        // Rien d'une capture faite pour le presse-papiers n'est sur le disque : il n'y a pas
        // de fichier à déposer.
        capture.entree()?;
        if let Err(e) = capture.sortie.verifier_le_glisser(configuration) {
            return Some(Err(e));
        }
        // Le glisser-déposer exige un chemin absolu.
        let fichier = std::fs::canonicalize(&capture.sortie.fichier)
            .unwrap_or_else(|_| capture.sortie.fichier.clone());
        Some(Ok((
            self.titre(),
            fichier,
            capture.apercu.clone(),
            Arc::clone(&capture.deposee),
        )))
    }

    /// Ce qu'un glisser parti d'elle a déposé.
    fn deposee(&self) -> Option<&AtomicBool> {
        match &self.contenu {
            Contenu::Capture(capture) => Some(&capture.deposee),
            Contenu::Enregistrement(e) => Some(&e.deposee),
            Contenu::Lecture(_) => None,
        }
    }

    /// Envoie la carte à `fin` : en glissant depuis où elle est, ou, nouvelle, depuis le bord
    /// de son côté — si `anime`. Sinon, elle y paraît.
    fn aller(&mut self, fin: [f64; 2], cote: CoteDeLaVignette, anime: bool, maintenant: Instant) {
        let depart = match (anime, self.position, self.ecran.cadre) {
            (false, _, _) => fin,
            (true, Some(ici), _) => ici,
            (true, None, Some(cadre)) => {
                let taille = self.dimensions().carte;
                depart_de_la_vignette(
                    fin,
                    [taille.x, taille.y],
                    self.ecran.unite_par_point,
                    cadre,
                    &self.voisins,
                    cote,
                )
            }
            (true, None, None) => fin,
        };
        self.position = Some(depart);
        self.arrivee = (depart != fin).then_some(Arrivee {
            debut: maintenant,
            depart,
            fin,
        });
    }

    /// Un pas du glissement, s'il dure encore : rend vrai tant qu'il n'est pas fini.
    fn avancer(&mut self, maintenant: Instant) -> bool {
        let Some(arrivee) = &self.arrivee else {
            return false;
        };
        let (position, finie) = glissement(
            arrivee.depart,
            arrivee.fin,
            maintenant
                .saturating_duration_since(arrivee.debut)
                .as_secs_f32(),
            apparence::duree(carte::ENTREE),
        );
        self.position = Some(position);
        if finie {
            self.arrivee = None;
        }
        !finie
    }
}

/// Une carte de la pile, partagée avec sa fenêtre.
pub type Carte = Arc<Mutex<Vignette>>;

/// Ce que la fenêtre principale fait des demandes des cartes, la pile une fois mise à jour.
#[derive(Default)]
pub struct Suite {
    /// La carte à copier : ⌘C ou Ctrl+C a été tapé dans l'une d'elles.
    pub copier: Option<Carte>,
    /// Ce qu'il faut ouvrir dans l'éditeur.
    pub annoter: Option<AAnnoter>,
    /// Les cartes à épingler. Elles restent dans la pile jusqu'à [`Pile::epinglee`].
    pub epingler: Vec<Carte>,
    /// La carte dont l'image est à enregistrer sous un nom choisi (issue #60).
    pub enregistrer: Option<Carte>,
    /// La carte dont la capture faite pour le presse-papiers est à ranger (issue #73).
    pub ranger: Option<Carte>,
    /// L'enregistrement à lire (issue #317).
    pub lire: Option<PathBuf>,
    /// Des cartes se sont fermées : la pile est à redisposer, ou vide.
    pub changee: bool,
}

/// Les cartes posées, de la plus ancienne à la plus récente.
#[derive(Default)]
pub struct Pile {
    cartes: Vec<Carte>,
    suivant: u64,
    /// Les dernières cartes fermées, de la plus ancienne à la plus récente, au plus
    /// [`FERMEES`] (issue #60).
    fermees: Vec<Fermee>,
}

/// L'écran de ce cadre est-il encore branché, tel quel, parmi `ecrans` ? Faute de savoir —
/// le cadre ou les écrans inconnus —, on le croit là.
fn ecran_encore_la(cadre: Option<[f64; 4]>, ecrans: Option<&[[f64; 4]]>) -> bool {
    let (Some(cadre), Some(ecrans)) = (cadre, ecrans) else {
        return true;
    };
    ecrans
        .iter()
        .any(|ecran| ecran.iter().zip(cadre).all(|(a, b)| (a - b).abs() < 0.5))
}

impl Pile {
    /// Pose la carte d'une nouvelle capture : la plus récente.
    pub fn poser(&mut self, mut vignette: Vignette) -> Carte {
        vignette.numero = self.suivant;
        self.suivant += 1;
        let carte = Arc::new(Mutex::new(vignette));
        self.cartes.push(Arc::clone(&carte));
        carte
    }

    pub fn est_vide(&self) -> bool {
        self.cartes.is_empty()
    }

    /// La carte que copie ⌘C ou Ctrl+C : celle sous le pointeur, sinon la plus récente.
    fn cible_de_la_copie(&self) -> Option<Carte> {
        self.cartes
            .iter()
            .find(|carte| verrou(carte).survolee)
            .or(self.cartes.last())
            .cloned()
    }

    /// La carte de la capture dont l'image visible est `visible` — celle que l'éditeur vient
    /// de réécrire —, où qu'elle soit dans la pile.
    pub fn relue(&self, visible: &Path) -> Option<Carte> {
        self.cartes
            .iter()
            .find(|carte| {
                verrou(carte)
                    .capture()
                    .and_then(Capture::entree)
                    .is_some_and(|entree| entree.visible == visible)
            })
            .cloned()
    }

    /// Ferme ces cartes : leurs fenêtres se ferment à la fin de la passe, faute d'y avoir été
    /// montrées. Chacune se garde, pour être rouverte : la plus récente le sera d'abord. Rend
    /// vrai si la pile a changé.
    fn fermer(&mut self, numeros: &[u64]) -> bool {
        let (fermees, gardees): (Vec<Carte>, Vec<Carte>) = std::mem::take(&mut self.cartes)
            .into_iter()
            .partition(|carte| numeros.contains(&verrou(carte).numero));
        self.cartes = gardees;
        for carte in &fermees {
            if let Some(fermee) = verrou(carte).pour_la_rouvrir() {
                self.fermees.push(fermee);
            }
        }
        let trop = self.fermees.len().saturating_sub(FERMEES);
        self.fermees.drain(..trop);
        !fermees.is_empty()
    }

    /// L'épingle a remplacé cette carte, qui se retire sans se garder pour être rouverte.
    /// Seulement une fois l'épingle posée : refusée, elle ne doit pas emporter la capture.
    pub fn epinglee(&mut self, carte: &Carte) -> bool {
        let numero = verrou(carte).numero;
        self.retirer(&[numero])
    }

    /// Retire ces cartes sans les garder pour être rouvertes.
    fn retirer(&mut self, numeros: &[u64]) -> bool {
        let avant = self.cartes.len();
        self.cartes
            .retain(|carte| !numeros.contains(&verrou(carte).numero));
        self.cartes.len() != avant
    }

    fn vider(&mut self) -> bool {
        let numeros: Vec<u64> = self.cartes.iter().map(|c| verrou(c).numero).collect();
        self.fermer(&numeros)
    }

    /// Ce que portait la carte fermée en dernier, pour l'accueil : la date, l'heure et
    /// l'application de sa capture, ou « texte lu ». `None` : il n'y a rien à rouvrir.
    pub fn derniere_fermee(&self) -> Option<String> {
        let libelle = |visible: &Path| {
            crate::menu_de_l_icone::libelle_de(&bibliotheque::Recente {
                nom: visible
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                visible: visible.to_path_buf(),
            })
        };
        Some(match &self.fermees.last()?.contenu {
            Rouvrable::Capture(entree) => libelle(&entree.visible),
            Rouvrable::Enregistrement(fichier) => libelle(fichier),
            Rouvrable::Lecture(_) => tr().vignette.texte_lu.into(),
        })
    }

    /// Rouvre la carte fermée en dernier (issue #60), la plus récente de la pile, sur l'écran
    /// où elle était — ou là où le système la pose, si cet écran n'est plus parmi `ecrans` ;
    /// `None` : on ne sait pas, elle revient où elle était. Une capture se relit de la
    /// bibliothèque : ce que l'éditeur y a changé depuis s'y voit, et une capture jetée ne se
    /// rouvre pas — l'erreur le dit, et la suivante se rouvrira. `None` : rien à rouvrir.
    pub fn rouvrir(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        ecrans: Option<&[[f64; 4]]>,
    ) -> Option<Result<(), String>> {
        let Fermee {
            contenu,
            mut ecran,
            voisins,
        } = self.fermees.pop()?;
        if !ecran_encore_la(ecran.cadre, ecrans) {
            ecran.cadre = None;
            ecran.zone_utile = None;
        }
        let vignette = match contenu {
            Rouvrable::Capture(entree) => {
                match Vignette::new(ctx, entree, ecran, voisins, configuration) {
                    Ok(vignette) => vignette,
                    Err(e) => return Some(Err(e)),
                }
            }
            Rouvrable::Lecture(lecture) => {
                Vignette::avec(Contenu::Lecture(lecture), ecran, voisins)
            }
            Rouvrable::Enregistrement(fichier) => {
                match enregistrement::relire(&fichier)
                    .and_then(|fini| Vignette::d_un_enregistrement(ctx, fini, ecran, voisins))
                {
                    Ok(vignette) => vignette,
                    Err(e) => return Some(Err(e)),
                }
            }
        };
        self.poser(vignette);
        Some(Ok(()))
    }

    /// Fait `action`, choisie dans le menu de la carte `numero` (issue #60). Rend faux si la
    /// carte n'est plus là : fermée pendant que son menu était ouvert.
    pub fn agir(
        &self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        numero: u64,
        action: Action,
    ) -> bool {
        let Some(carte) = self.cartes.iter().find(|c| verrou(c).numero == numero) else {
            return false;
        };
        let mut vignette = verrou(carte);
        vignette.agir(ctx, configuration, action);
        ctx.request_repaint_of(vignette.identifiant());
        true
    }

    /// Lit ce que les cartes ont demandé depuis la dernière passe, et ferme celles qui doivent
    /// l'être : celle qu'on ferme, celle dont un glisser a déposé la capture si `reglage` le
    /// demande — elle seule —, la plus récente sur Échap, toutes sur *Tout fermer*. La carte
    /// d'une capture faite pour le presse-papiers se retire une fois son délai écoulé, ou
    /// quand l'éditeur la prend (issue #73).
    pub fn suivre(&mut self, reglage: ReglageDeLaVignette) -> Suite {
        let mut suite = Suite::default();
        let (mut a_fermer, mut a_retirer) = (Vec::new(), Vec::new());
        let (mut tout, mut copier, mut echap) = (false, false, false);
        let (delai, maintenant) = (delai_du_presse_papiers(reglage), Instant::now());
        for carte in &self.cartes {
            let mut vignette = verrou(carte);
            let demandes = std::mem::take(&mut vignette.demandes);
            let deposee = vignette
                .deposee()
                .is_some_and(|deposee| fermer_apres_le_glisser(deposee, reglage));
            if demandes.fermer || deposee {
                a_fermer.push(vignette.numero);
            }
            if vignette.reste(delai, maintenant) == Some(Duration::ZERO) {
                a_retirer.push(vignette.numero);
            }
            if demandes.annoter
                && let Some(capture) = vignette.capture()
            {
                suite.annoter = Some(match &capture.origine {
                    Origine::Rangee(entree) => AAnnoter::Document(entree.document.clone()),
                    // L'éditeur la prend : la carte se retire, son délai n'a plus de sens.
                    Origine::Volante(volante) => {
                        a_retirer.push(vignette.numero);
                        AAnnoter::Volante(Arc::clone(volante))
                    }
                });
            }
            // Seule une capture s'enregistre, et s'épingle : la carte d'une lecture n'a pas
            // d'image.
            if demandes.enregistrer && vignette.capture().is_some() {
                suite.enregistrer = Some(Arc::clone(carte));
            }
            if demandes.ranger && vignette.la_volante().is_some() {
                suite.ranger = Some(Arc::clone(carte));
            }
            if demandes.epingler && vignette.a_epingler().is_some() {
                suite.epingler.push(Arc::clone(carte));
            }
            if demandes.lire
                && let Contenu::Enregistrement(e) = &vignette.contenu
            {
                suite.lire = Some(e.fini.fichier.clone());
            }
            tout |= demandes.tout_fermer;
            copier |= demandes.copier;
            echap |= demandes.echap;
        }
        if copier {
            suite.copier = self.cible_de_la_copie();
        }
        if echap && let Some(carte) = self.cartes.last() {
            a_fermer.push(verrou(carte).numero);
        }
        let retiree = self.retirer(&a_retirer);
        let fermee = if tout {
            self.vider()
        } else {
            self.fermer(&a_fermer)
        };
        suite.changee = retiree || fermee;
        suite
    }

    /// Dans combien de temps la carte du presse-papiers la plus pressée se ferme : la fenêtre
    /// principale doit avoir une passe à ce moment-là. `None` : aucune n'attend.
    pub fn echeance(&self, reglage: ReglageDeLaVignette) -> Option<Duration> {
        let (delai, maintenant) = (delai_du_presse_papiers(reglage), Instant::now());
        self.cartes
            .iter()
            .filter_map(|carte| verrou(carte).reste(delai, maintenant))
            .min()
    }

    /// Donne à chaque carte sa place dans la pile de son écran, et ferme celles qui n'en ont
    /// plus : la pile ne dépasse pas le haut de l'écran. Les cartes y vont en glissant si
    /// `anime` ; une nouvelle entre du bord de son côté.
    pub fn disposer(&mut self, cote: CoteDeLaVignette, anime: bool) {
        let maintenant = Instant::now();
        let mut zones: Vec<[f64; 4]> = Vec::new();
        for carte in &self.cartes {
            if let Some(zone) = verrou(carte).zone()
                && !zones.contains(&zone)
            {
                zones.push(zone);
            }
        }
        let mut sans_place = Vec::new();
        for zone in zones {
            // La pile de cet écran, de la plus récente à la plus ancienne.
            let de_l_ecran: Vec<&Carte> = self
                .cartes
                .iter()
                .rev()
                .filter(|carte| verrou(carte).zone() == Some(zone))
                .collect();
            let tailles: Vec<[f32; 2]> = de_l_ecran
                .iter()
                .map(|carte| {
                    let taille = verrou(carte).dimensions().carte;
                    [taille.x, taille.y]
                })
                .collect();
            let unite = verrou(de_l_ecran[0]).ecran.unite_par_point;
            let places = empiler(zone, &tailles, MARGE, ECART, unite, cote);
            for (carte, place) in de_l_ecran.into_iter().zip(places) {
                let mut vignette = verrou(carte);
                match place {
                    Some(fin) => vignette.aller(fin, cote, anime, maintenant),
                    None => sans_place.push(vignette.numero),
                }
            }
        }
        self.fermer(&sans_place);
    }

    /// Montre chaque carte pour cette passe — eframe ferme la fenêtre d'une carte qu'on ne
    /// montre pas —, la fait glisser d'un pas, lui donne sa forme, et le clavier à la plus
    /// récente. Rend vrai s'il faut une autre passe : une carte glisse encore, ou attend sa
    /// forme ou le clavier.
    pub fn montrer(&self, ctx: &egui::Context, configuration: &configuration::Partage) -> bool {
        let maintenant = Instant::now();
        let empilee = self.cartes.len() > 1;
        let mut encore = false;
        for carte in &self.cartes {
            let (identifiant, constructeur, titre, refaire, focaliser) = {
                let mut vignette = verrou(carte);
                encore |= vignette.avancer(maintenant);
                let refaire = vignette.ombre_a_refaire > 0;
                vignette.ombre_a_refaire = vignette.ombre_a_refaire.saturating_sub(1);
                let focaliser = vignette.focaliser > 0;
                vignette.focaliser = vignette.focaliser.saturating_sub(1);
                encore |= refaire || focaliser;
                if let Some(place) = vignette.position {
                    // Après une capture, les fenêtres se rouvrent toutes, dans n'importe quel
                    // ordre : seule la nouvelle carte demande le clavier.
                    let titre = vignette.titre();
                    encore |= plateforme::tenir_a(&titre, place, focaliser, &mut vignette.suivi);
                }
                (
                    vignette.identifiant(),
                    vignette.constructeur(),
                    vignette.titre(),
                    refaire,
                    focaliser,
                )
            };
            let (partagee, configuration) = (Arc::clone(carte), configuration.clone());
            ctx.show_viewport_deferred(identifiant, constructeur, move |ui, _| {
                dessiner(ui, &partagee, &configuration, empilee);
            });
            plateforme::carte_par_titre(&titre, refaire);
            if focaliser {
                ctx.send_viewport_cmd_to(identifiant, ViewportCommand::Focus);
            }
        }
        encore
    }

    /// Prend les lectures rendues depuis la dernière passe, et copie leur texte. Rend vrai si
    /// une carte a changé : sa fenêtre est à repeindre.
    pub fn recevoir(&self, ctx: &egui::Context, configuration: &configuration::Partage) -> bool {
        let mut changee = false;
        for carte in &self.cartes {
            let mut vignette = verrou(carte);
            if vignette.recevoir(ctx, configuration) {
                ctx.request_repaint_of(vignette.identifiant());
                changee = true;
            }
        }
        changee
    }

    /// Après une pause — la pile cachée le temps d'une capture —, les fenêtres des cartes sont
    /// neuves : leur forme et leur ombre sont à refaire.
    pub fn reparaitre(&self) {
        for carte in &self.cartes {
            let mut vignette = verrou(carte);
            vignette.ombre_a_refaire = PASSES_DE_L_OMBRE;
            vignette.suivi = plateforme::Suivi::default();
        }
    }
}

/// L'image d'une carte à enregistrer sous le nom qu'on choisit (issue #60), prise quand on
/// l'a demandée : la carte peut se fermer avant la réponse.
pub struct EnregistrerSous {
    carte: Carte,
    png: Vec<u8>,
    tampon: Tampon,
    /// Les réglages sous lesquels le profil a laissé sortir cette image.
    generation: u64,
}

/// *Enregistrer sous…* (issue #60) : le dialogue qui demande où écrire l'image de la carte —
/// l'image aplatie, celle de la bibliothèque, filigrane de l'enregistrement compris. Une
/// carte de lecture n'a rien à enregistrer ; un échec se lit sur la carte.
pub fn enregistrer_sous(
    carte: &Carte,
    ctx: &egui::Context,
    configuration: &configuration::Partage,
) -> Option<Dialogue<EnregistrerSous>> {
    let mut vignette = verrou(carte);
    if vignette.dialogue_ouvert {
        return None;
    }
    let generation = configuration.generation();
    match vignette.a_enregistrer(ctx, configuration)? {
        Err(e) => {
            vignette.message = Some(Message::signaler((tr().vignette.impossible_d_enregistrer)(
                &e,
            )));
            // Comme après une copie refusée, la carte reste : elle porte peut-être la seule
            // image de cette capture.
            vignette.minuterie = None;
            ctx.request_repaint_of(vignette.identifiant());
            None
        }
        Ok((nom, png, tampon)) => {
            vignette.dialogue_ouvert = true;
            let demande = Demande::enregistrer(
                tr().vignette.enregistrer_l_image,
                &nom,
                tr().commun.image_png,
            );
            let suite = EnregistrerSous {
                carte: Arc::clone(carte),
                png,
                tampon,
                generation,
            };
            Some(Dialogue::nouveau(demande, suite))
        }
    }
}

impl Pile {
    /// Écrit l'image d'une carte en `choisi` — `None` : on y a renoncé —, et le dit sur la
    /// carte. Le profil la contrôle de nouveau s'il a pu changer. Rend l'échec que la carte,
    /// fermée depuis, ne peut plus dire.
    pub fn enregistrer_en(
        &self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        suite: EnregistrerSous,
        choisi: Option<PathBuf>,
    ) -> Option<String> {
        let mut vignette = verrou(&suite.carte);
        let message = choisi.map(|chemin| {
            // Les réglages ont changé pendant qu'on choisissait : l'image se refait et se
            // contrôle sous ceux d'à présent, l'accord d'avant ne vaut plus.
            if configuration.generation() != suite.generation
                && let Some(a_present) = vignette.a_enregistrer(ctx, configuration)
            {
                return match a_present {
                    Ok((_, png, tampon)) => ecrire_l_image(&chemin, &png, &tampon),
                    Err(e) => Message::signaler((tr().vignette.impossible_d_enregistrer)(&e)),
                };
            }
            ecrire_l_image(&chemin, &suite.png, &suite.tampon)
        });
        vignette.dialogue_ouvert = false;
        // Un échec garde la carte ; sinon, son délai repart.
        vignette.minuterie = vignette
            .minuterie
            .filter(|_| !message.as_ref().is_some_and(|m| m.erreur))
            .map(|_| Instant::now());
        let message = message?;
        if message.erreur && !self.cartes.iter().any(|c| Arc::ptr_eq(c, &suite.carte)) {
            return Some(message.texte);
        }
        vignette.message = Some(message);
        ctx.request_repaint_of(vignette.identifiant());
        None
    }
}

/// Écrit `png` en `chemin` — d'un coup, sans laisser d'image à moitié écrite —, `.png` ajouté
/// s'il n'a pas d'extension, et rend ce qu'en dit la carte.
fn ecrire_l_image(chemin: &Path, png: &[u8], tampon: &Tampon) -> Message {
    let chemin = avec_l_extension_png(chemin);
    match crate::fichiers::ecrire(&chemin, png) {
        Ok(()) => {
            let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
            let texte = configuration::avec_note(
                tr().vignette.enregistree,
                tampon,
                &(tr().commun.deux_points)("", &nom),
            );
            if tampon.alerte() {
                Message::signaler(texte)
            } else {
                Message::dire(texte)
            }
        }
        Err(e) => Message::signaler((tr().vignette.impossible_d_enregistrer)(&e)),
    }
}

/// Le dialogue de macOS et celui de Windows ajoutent `.png` au nom tapé sans extension ;
/// celui de Linux, non. Une autre extension, choisie, se garde.
fn avec_l_extension_png(chemin: &Path) -> PathBuf {
    if chemin.extension().is_some() {
        chemin.to_path_buf()
    } else {
        chemin.with_extension("png")
    }
}

/// La passe de la fenêtre d'une carte. `empilee` : d'autres cartes sont posées.
fn dessiner(
    ui: &mut egui::Ui,
    partagee: &Mutex<Vignette>,
    configuration: &configuration::Partage,
    empilee: bool,
) {
    let ctx = ui.ctx().clone();
    // egui-winit fait de ⌘C ou Ctrl+C un `Event::Copy`, sans la touche : un raccourci de
    // touches ne le voit jamais — la vignette seule l'attendait ainsi, et ne copiait pas.
    let copier_au_clavier = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
    let echap = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let enregistrer = ctx.input_mut(|i| {
        i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND,
            egui::Key::S,
        ))
    });
    let fermee = ctx.input(|i| i.viewport().close_requested());
    let mut vignette = verrou(partagee);
    // La carte d'une capture faite pour le presse-papiers (issue #73) : survolée, ou tout
    // juste quittée, son délai repart de maintenant — le pointeur arrêté dessus ne donne plus
    // de passe, celle qui le voit partir relance le délai.
    let survolee = ctx.input(|i| i.pointer.has_pointer());
    let etait_survolee = vignette.survolee;
    if let Some(depuis) = &mut vignette.minuterie
        && (survolee || etait_survolee)
    {
        *depuis = Instant::now();
    }
    vignette.survolee = survolee;
    let delai = delai_du_presse_papiers(configuration.vignette());
    let reste = vignette
        .reste(delai, Instant::now())
        .map(|r| r.as_secs_f32() / delai.as_secs_f32().max(f32::EPSILON));
    let restant = vignette.message.as_ref().and_then(Message::a_lire);
    let message = vignette
        .message
        .as_ref()
        .filter(|_| restant.is_some())
        .map(|m| carte::Message {
            texte: &m.texte,
            echec: m.erreur,
        });
    let gestes = match &vignette.contenu {
        Contenu::Capture(capture) => {
            let legende = format!(
                "{} × {}",
                capture.sortie.image.largeur(),
                capture.sortie.image.hauteur()
            );
            let sorte = match capture.origine {
                Origine::Rangee(_) => carte::Sorte::Rangee,
                Origine::Volante(_) => carte::Sorte::Volante { reste },
            };
            carte::carte(
                ui,
                vignette.numero,
                capture.texture.id(),
                vignette.dimensions(),
                message,
                &legende,
                empilee,
                sorte,
            )
        }
        Contenu::Enregistrement(e) => {
            let duree = enregistrement::commandes::duree_ecrite(e.fini.duree);
            carte::carte(
                ui,
                vignette.numero,
                e.texture.id(),
                vignette.dimensions(),
                message,
                &enregistrement::legende(&e.fini),
                empilee,
                carte::Sorte::Enregistrement { duree: &duree },
            )
        }
        Contenu::Lecture(lecture) => {
            let l = &tr().lecture;
            let ecrit;
            let (corps, legende, variante) = match &lecture.etat {
                EtatDeLaLecture::EnCours => (carte::Corps::EnCours, String::new(), None),
                EtatDeLaLecture::Echouee(raison) => {
                    (carte::Corps::Echec(raison), String::new(), None)
                }
                EtatDeLaLecture::Lue(lu) => {
                    ecrit = lu.ecrire(lecture.sur_une_ligne);
                    let (legende, variante) = match lu {
                        Lu::Codes(codes) => ((l.legende_codes)(codes.len()), None),
                        Lu::Texte(texte) => (
                            (l.legende_texte)(texte.rangees()),
                            Some(if lecture.sur_une_ligne {
                                l.ligne_a_ligne
                            } else {
                                l.sur_une_ligne
                            }),
                        ),
                    };
                    (carte::Corps::Texte(&ecrit), legende, variante)
                }
            };
            carte::carte_de_lecture(
                ui,
                vignette.numero,
                corps,
                message,
                &legende,
                variante,
                empilee,
            )
        }
    };
    if let Some(restant) = restant {
        ctx.request_repaint_after(restant);
    }
    // Le fil de la minuterie se vide : une passe par image, le temps qu'il dure.
    if reste.is_some() && !survolee {
        ctx.request_repaint_after(Duration::from_millis(33));
    }
    if gestes.copier || gestes.copier_et_fermer {
        let action = if gestes.copier_et_fermer {
            Action::CopierEtFermer
        } else {
            Action::Copier
        };
        vignette.agir(&ctx, configuration, action);
        ctx.request_repaint();
    }
    if gestes.autre_variante {
        vignette.changer_de_variante(&ctx, configuration);
        ctx.request_repaint();
    }
    let demandes = &mut vignette.demandes;
    demandes.annoter |= gestes.annoter;
    demandes.fermer |= gestes.fermer || fermee;
    demandes.tout_fermer |= gestes.tout_fermer;
    demandes.epingler |= gestes.epingler;
    demandes.ranger |= gestes.ranger;
    demandes.lire |= gestes.lire;
    demandes.copier |= copier_au_clavier;
    demandes.echap |= echap;
    demandes.enregistrer |= enregistrer;
    let a_dire = *demandes != Demandes::default();
    let glisser = gestes
        .glisser
        .then(|| vignette.pour_le_glisser(&ctx, configuration))
        .flatten();
    // Le menu du clic droit (issue #60) : celui du système, ou celui d'egui, qui se redessine
    // à chaque passe tant qu'il est ouvert.
    let du_systeme = epingle::Capacites::du_systeme().menu_du_systeme;
    let id_du_menu = egui::Id::unique(("menu-de-la-carte", vignette.numero));
    let menu = (gestes.menu || (!du_systeme && egui::Popup::is_id_open(&ctx, id_du_menu)))
        .then(|| vignette.menu(&ctx, empilee));
    let titre = vignette.titre();
    // Le verrou se rend avant le glisser et le menu du système : sous Windows, l'un ne rend
    // la main qu'au dépôt, l'autre qu'une fois fermé.
    drop(vignette);
    if let Some(menu) = &menu {
        if du_systeme {
            if let Err(e) = plateforme::menu_contextuel(&titre, menu) {
                verrou(partagee).signaler(e);
                ctx.request_repaint();
            }
        } else {
            let choisi = egui::Popup::new(
                id_du_menu,
                ctx.clone(),
                egui::PopupAnchor::PointerFixed,
                ui.layer_id(),
            )
            .kind(egui::PopupKind::Menu)
            .layout(egui::Layout::top_down_justified(egui::Align::Min))
            .open_memory(gestes.menu.then_some(egui::SetOpenCommand::Bool(true)))
            .show(|ui| epingle::menu_d_egui(ui, menu))
            .and_then(|reponse| reponse.inner);
            if let Some((_, action)) = choisi.as_deref().and_then(depuis_le_menu) {
                verrou(partagee).agir(&ctx, configuration, action);
                ctx.request_repaint();
            }
        }
        // Le choix fait dans le menu du système arrive à la fenêtre principale.
        ctx.request_repaint_of(ViewportId::ROOT);
    }
    if a_dire {
        ctx.request_repaint_of(ViewportId::ROOT);
    }
    if let Some(preparation) = glisser {
        let glisse = preparation.and_then(|(titre, fichier, apercu, deposee)| {
            plateforme::glisser_depuis(&titre, fichier, apercu, ctx.clone(), Some(deposee))
        });
        if let Err(e) = glisse {
            verrou(partagee).signaler((tr().commun.glisser_impossible)(&e));
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bibliotheque::Bibliotheque;
    use crate::capture::Placement;
    use crate::configuration::Tampon;
    use crate::dialogues::{Genre, Place, essai, suivre};
    use ccraft_coeur::{Horodatage, ImageRvba, Provenance};

    fn dossier(nom: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("capture-craft-pile-{}-{nom}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// Un écran de 1440 × 900 points à l'abscisse `x`, sa barre des menus de 25 points en haut.
    fn ecran(rang: usize, x: f64) -> Ecran {
        Ecran {
            rang,
            nom: format!("écran {rang}"),
            cadre: Some([x, 0.0, 1440.0, 900.0]),
            zone_utile: Some([x, 25.0, 1440.0, 875.0]),
            unite_par_point: 1.0,
            placement: Placement::Geometrie {
                origine: [x as f32, 0.0],
                taille: [1440.0, 900.0],
            },
        }
    }

    /// Les cartes de captures de 360 × 225 pixels, rangées dans `dossier`, posées sur
    /// `ecrans` dans cet ordre, sans glisser ni entrer.
    fn empilees(nom: &str, ecrans: &[Ecran]) -> (egui::Context, Pile) {
        let ctx = egui::Context::default();
        let bibliotheque = Bibliotheque::a(dossier(nom));
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let mut pile = Pile::default();
        for (seconde, ecran) in ecrans.iter().enumerate() {
            let image = ImageRvba::new(360, 225, vec![90; 360 * 225 * 4]).unwrap();
            let quand = Horodatage::new(2026, 11, 20, 10, 0, seconde as u8).unwrap();
            let provenance = Provenance {
                date: format!("2026-11-20T10:00:{seconde:02}+01:00"),
                application: None,
                fenetre: None,
            };
            let entree = bibliotheque
                .ranger(&image, quand, provenance, &Tampon::AUCUN)
                .unwrap();
            let vignette =
                Vignette::new(&ctx, entree, ecran.clone(), Vec::new(), &configuration).unwrap();
            pile.poser(vignette);
            pile.disposer(CoteDeLaVignette::Droite, false);
        }
        (ctx, pile)
    }

    /// Le bord gauche d'une carte de 360 × 225 pixels, posée à droite du premier écran.
    fn gauche_de_la_carte() -> f64 {
        1440.0 - (f64::from(carte::dimensions(360, 225).carte.x) + 16.0)
    }

    fn numeros(pile: &Pile) -> Vec<u64> {
        pile.cartes.iter().map(|c| verrou(c).numero).collect()
    }

    fn position(pile: &Pile, numero: u64) -> Option<[f64; 2]> {
        pile.cartes
            .iter()
            .map(|c| verrou(c))
            .find(|v| v.numero == numero)
            .and_then(|v| v.position)
    }

    /// La plus récente au coin, les autres au-dessus ; la cinquième capture fait fermer la
    /// première, qui passerait le haut de l'écran. Un autre écran a sa pile à lui.
    #[test]
    fn la_pile_monte_et_la_plus_ancienne_se_ferme_en_haut() {
        let a = ecran(0, 0.0);
        let (_ctx, pile) = empilees("monte", &[a.clone(), a.clone(), a.clone(), a.clone()]);
        // Des cartes de 275,2 × 172 points, au bord droit, à 16 points des bords.
        let x = gauche_de_la_carte();
        assert_eq!(numeros(&pile), vec![0, 1, 2, 3]);
        assert_eq!(position(&pile, 3), Some([x, 712.0]));
        assert_eq!(position(&pile, 2), Some([x, 530.0]));
        assert_eq!(position(&pile, 0), Some([x, 166.0]));

        let b = ecran(1, 1440.0);
        let (_ctx, pile) = empilees("ferme", &[a.clone(), a.clone(), a.clone(), b, a.clone(), a]);
        assert_eq!(
            numeros(&pile),
            vec![1, 2, 3, 4, 5],
            "la plus ancienne se ferme"
        );
        assert_eq!(position(&pile, 5), Some([x, 712.0]));
        assert_eq!(position(&pile, 1), Some([x, 166.0]));
        assert_eq!(
            position(&pile, 3),
            Some([1440.0 + x, 712.0]),
            "l'autre écran a sa pile"
        );
    }

    /// Une carte nouvelle entre du bord de son côté, hors de l'écran ; les autres glissent
    /// depuis où elles sont.
    #[test]
    fn une_carte_nouvelle_entre_du_bord_les_autres_glissent() {
        let a = ecran(0, 0.0);
        let (ctx, mut pile) = empilees("entre", std::slice::from_ref(&a));
        let x = gauche_de_la_carte();
        let bibliotheque = Bibliotheque::a(dossier("entre-suite"));
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let image = ImageRvba::new(360, 225, vec![90; 360 * 225 * 4]).unwrap();
        let entree = bibliotheque
            .ranger(
                &image,
                Horodatage::new(2026, 11, 20, 10, 1, 0).unwrap(),
                Provenance {
                    date: "2026-11-20T10:01:00+01:00".into(),
                    application: None,
                    fenetre: None,
                },
                &Tampon::AUCUN,
            )
            .unwrap();
        pile.poser(Vignette::new(&ctx, entree, a, Vec::new(), &configuration).unwrap());
        pile.disposer(CoteDeLaVignette::Droite, true);
        assert_eq!(position(&pile, 1), Some([1440.0, 712.0]), "hors de l'écran");
        assert_eq!(position(&pile, 0), Some([x, 712.0]), "pas encore montée");
        let fins: Vec<_> = pile
            .cartes
            .iter()
            .map(|c| verrou(c).arrivee.as_ref().map(|a| a.fin))
            .collect();
        assert_eq!(fins, vec![Some([x, 530.0]), Some([x, 712.0])]);
    }

    /// ⌘C copie la carte sous le pointeur, sinon la plus récente ; Échap ferme la plus récente,
    /// d'où qu'il vienne ; *Annoter* ouvre le document de sa carte ; un glisser déposé ne
    /// ferme que sa carte, et si on le demande.
    #[test]
    fn chaque_demande_vise_sa_carte() {
        let a = ecran(0, 0.0);
        let (_ctx, mut pile) = empilees("demandes", &[a.clone(), a.clone(), a]);
        let carte = |pile: &Pile, numero: u64| {
            pile.cartes
                .iter()
                .find(|c| verrou(c).numero == numero)
                .cloned()
                .unwrap()
        };
        let reste = ReglageDeLaVignette::default();
        let ferme = ReglageDeLaVignette {
            fermer_apres_glisser: true,
            ..ReglageDeLaVignette::default()
        };

        verrou(&carte(&pile, 0)).demandes.copier = true;
        let suite = pile.suivre(reste);
        assert_eq!(suite.copier.map(|c| verrou(&c).numero), Some(2));
        assert!(!suite.changee);

        verrou(&carte(&pile, 0)).survolee = true;
        verrou(&carte(&pile, 2)).demandes.copier = true;
        let suite = pile.suivre(reste);
        assert_eq!(suite.copier.map(|c| verrou(&c).numero), Some(0));
        verrou(&carte(&pile, 0)).survolee = false;

        let document = verrou(&carte(&pile, 1))
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .document
            .clone();
        verrou(&carte(&pile, 1)).demandes.annoter = true;
        assert_eq!(
            pile.suivre(reste).annoter,
            Some(AAnnoter::Document(document))
        );

        let deposer = |pile: &Pile| {
            verrou(&carte(pile, 1))
                .capture()
                .unwrap()
                .deposee
                .store(true, Ordering::Release)
        };
        deposer(&pile);
        assert!(!pile.suivre(reste).changee, "sans le réglage");
        deposer(&pile);
        assert!(pile.suivre(ferme).changee);
        assert_eq!(
            numeros(&pile),
            vec![0, 2],
            "seule la carte déposée se ferme"
        );

        let entree = verrou(&carte(&pile, 2))
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .clone();
        verrou(&carte(&pile, 2)).demandes.epingler = true;
        let suite = pile.suivre(reste);
        assert_eq!(
            suite
                .epingler
                .iter()
                .map(|c| verrou(c).a_epingler().map(|(e, ecran)| (e, ecran.rang)))
                .collect::<Vec<_>>(),
            vec![Some((entree, 0))]
        );
        // Tant que l'épingle n'est pas posée, la carte garde la capture : un refus du profil
        // s'y lit.
        assert!(!suite.changee);
        assert_eq!(numeros(&pile), vec![0, 2]);
        assert!(pile.epinglee(&suite.epingler[0]));
        assert_eq!(numeros(&pile), vec![0], "épinglée, sa carte se ferme");
        pile.poser(
            Vignette::new(
                &egui::Context::default(),
                verrou(&carte(&pile, 0))
                    .capture()
                    .unwrap()
                    .entree()
                    .unwrap()
                    .clone(),
                ecran(0, 0.0),
                Vec::new(),
                &configuration::Partage::depuis(Err("pas de fichier".into())),
            )
            .unwrap(),
        );

        verrou(&carte(&pile, 0)).demandes.echap = true;
        assert!(pile.suivre(reste).changee);
        assert_eq!(numeros(&pile), vec![0], "Échap ferme la plus récente");

        verrou(&carte(&pile, 0)).demandes.fermer = true;
        assert!(pile.suivre(reste).changee);
        assert!(pile.est_vide());
    }

    // --- La carte du presse-papiers (issue #73, ADR 0053) --------------------------------

    /// Une capture de 360 × 225 pixels faite pour le presse-papiers, prise à `seconde`.
    fn volante(seconde: u8) -> Volante {
        let image = ImageRvba::new(360, 225, vec![90; 360 * 225 * 4]).unwrap();
        Volante::nouvelle(
            &image,
            Horodatage::new(2026, 12, 8, 10, 0, seconde).unwrap(),
            Provenance {
                date: format!("2026-12-08T10:00:{seconde:02}+01:00"),
                application: Some("Notes".into()),
                fenetre: None,
            },
            |_| None,
        )
        .unwrap()
    }

    /// Une pile d'une seule carte, celle d'une capture faite pour le presse-papiers, copiée :
    /// sa minuterie court.
    fn pile_volante(ctx: &egui::Context) -> (Pile, Carte) {
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let mut pile = Pile::default();
        let carte = pile.poser(
            Vignette::volante(ctx, volante(0), ecran(0, 0.0), Vec::new(), &configuration).unwrap(),
        );
        pile.disposer(CoteDeLaVignette::Droite, false);
        let mut vignette = verrou(&carte);
        vignette.message = Some(Message::dire("Copiée · pas enregistrée"));
        vignette.armer();
        assert!(vignette.minuterie.is_some(), "copiée, elle a un délai");
        drop(vignette);
        (pile, carte)
    }

    /// Recule le départ de sa minuterie de `secondes`.
    fn vieillir(carte: &Carte, secondes: u64) {
        let mut vignette = verrou(carte);
        let depuis = vignette.minuterie.unwrap();
        vignette.minuterie = depuis.checked_sub(Duration::from_secs(secondes));
    }

    /// Le délai écoulé, la carte se ferme d'elle-même — et ne se rouvre pas : rien d'elle n'est
    /// écrit. Avant, elle reste, et la pile dit quand il faudra la fermer.
    #[test]
    fn la_carte_du_presse_papiers_se_ferme_a_son_echeance() {
        let ctx = egui::Context::default();
        let (mut pile, carte) = pile_volante(&ctx);
        let reglage = ReglageDeLaVignette::default();
        vieillir(&carte, 3);
        let echeance = pile.echeance(reglage).unwrap();
        assert!(
            echeance <= Duration::from_secs(2) && echeance > Duration::from_secs(1),
            "{echeance:?}"
        );
        assert!(!pile.suivre(reglage).changee);
        assert!(!pile.est_vide());

        vieillir(&carte, 3);
        assert_eq!(pile.echeance(reglage), Some(Duration::ZERO));
        assert!(pile.suivre(reglage).changee);
        assert!(pile.est_vide());
        assert!(pile.derniere_fermee().is_none(), "elle ne se rouvre pas");
        assert!(pile.echeance(reglage).is_none());
    }

    /// Le délai est celui des réglages : à dix secondes, la carte de six secondes reste.
    #[test]
    fn le_delai_est_celui_des_reglages() {
        let ctx = egui::Context::default();
        let (mut pile, carte) = pile_volante(&ctx);
        vieillir(&carte, 6);
        let dix = ReglageDeLaVignette {
            delai_du_presse_papiers: Some(10),
            ..ReglageDeLaVignette::default()
        };
        assert!(!pile.suivre(dix).changee);
        assert!(!pile.est_vide());
        assert!(pile.suivre(ReglageDeLaVignette::default()).changee);
    }

    /// Survolée, elle a tout son temps : on ne la ferme pas sous le pointeur. Le pointeur
    /// parti, son délai repart de là.
    #[test]
    fn le_survol_suspend_la_minuterie() {
        let ctx = egui::Context::default();
        let (mut pile, carte) = pile_volante(&ctx);
        let reglage = ReglageDeLaVignette::default();
        vieillir(&carte, 60);
        verrou(&carte).survolee = true;
        assert_eq!(pile.echeance(reglage), Some(Duration::from_secs(5)));
        assert!(!pile.suivre(reglage).changee, "survolée, elle reste");

        // La passe de sa fenêtre qui voit partir le pointeur relance le délai.
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let taille = verrou(&carte).dimensions().carte;
        let entree = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, taille)),
            events: vec![egui::Event::PointerGone],
            ..Default::default()
        };
        let mut sortie = ctx.run_ui(entree, |ui| dessiner(ui, &carte, &configuration, false));
        sortie.textures_delta.clear();
        assert!(!verrou(&carte).survolee);
        let reste = pile.echeance(reglage).unwrap();
        assert!(reste > Duration::from_secs(4), "{reste:?}");
        assert!(!pile.suivre(reglage).changee);
    }

    /// Une copie ratée — ou ce qui doit se lire, un avertissement — garde la carte : sans
    /// délai, elle attend qu'on la ferme. La capture ne se perd pas sans qu'on l'ait vu.
    #[test]
    fn un_echec_garde_la_carte_du_presse_papiers() {
        let ctx = egui::Context::default();
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let mut pile = Pile::default();
        let carte = pile.poser(
            Vignette::volante(&ctx, volante(0), ecran(0, 0.0), Vec::new(), &configuration).unwrap(),
        );
        let mut vignette = verrou(&carte);
        vignette.message = Some(Message::signaler(
            "Copie impossible : presse-papiers occupé",
        ));
        vignette.armer();
        assert!(vignette.minuterie.is_none());
        drop(vignette);
        assert!(pile.echeance(ReglageDeLaVignette::default()).is_none());
        assert!(!pile.suivre(ReglageDeLaVignette::default()).changee);
    }

    /// Fermée à la main, elle ne se rouvre pas non plus. *Annoter* la confie à l'éditeur, qui
    /// la prend en mémoire : la carte se retire.
    #[test]
    fn la_carte_du_presse_papiers_s_annote_et_ne_se_rouvre_pas() {
        let ctx = egui::Context::default();
        let reglage = ReglageDeLaVignette::default();
        let (mut pile, carte) = pile_volante(&ctx);
        let attendue = Arc::clone(verrou(&carte).la_volante().unwrap());
        verrou(&carte).demandes.annoter = true;
        let suite = pile.suivre(reglage);
        assert_eq!(suite.annoter, Some(AAnnoter::Volante(attendue)));
        assert!(pile.est_vide(), "l'éditeur l'a prise");

        let (mut pile, carte) = pile_volante(&ctx);
        verrou(&carte).demandes.fermer = true;
        assert!(pile.suivre(reglage).changee);
        assert!(pile.derniere_fermee().is_none());
        assert!(
            pile.rouvrir(
                &ctx,
                &configuration::Partage::depuis(Err(String::new())),
                None
            )
            .is_none()
        );
    }

    /// Elle ne prend pas le clavier, qui reste à l'application où l'on colle ; son menu
    /// l'annote, la range, l'enregistre sous un nom, la copie — il ne l'épingle pas.
    #[test]
    fn la_carte_du_presse_papiers_laisse_le_clavier() {
        let ctx = egui::Context::default();
        let (_pile, carte) = pile_volante(&ctx);
        let vignette = verrou(&carte);
        assert_eq!(vignette.focaliser, 0);
        assert_eq!(vignette.constructeur().active, Some(false));
        // Le menu se construit dans une passe : sous macOS, egui y lit les polices pour
        // écrire ⌘C, et il n'en a aucune avant (vu échouer sur le Mac, issue #73).
        let mut menu = Vec::new();
        ctx.run_ui(egui::RawInput::default(), |_| {
            menu = vignette.menu(&ctx, false);
        })
        .textures_delta
        .clear();
        let actions: Vec<_> = menu
            .iter()
            .filter_map(|e| match e {
                ElementDeMenu::Choix { id, .. } => depuis_le_menu(id).map(|(_, a)| a),
                _ => None,
            })
            .collect();
        assert_eq!(
            actions,
            [
                Action::Annoter,
                Action::Ranger,
                Action::EnregistrerSous,
                Action::Copier,
                Action::CopierEtFermer,
                Action::Fermer
            ]
        );
        // Une carte rangée, elle, prend le clavier.
        let (_ctx, pile) = empilees("clavier-pris", &[ecran(0, 0.0)]);
        assert_eq!(verrou(&pile.cartes[0]).constructeur().active, Some(true));
    }

    /// *Enregistrer* : la pile confie la carte à la fenêtre principale, qui range la capture.
    /// Rangée, la carte devient ordinaire — sans délai, et elle se glisse, de son fichier dans
    /// la bibliothèque.
    #[test]
    fn la_carte_du_presse_papiers_rangee_devient_ordinaire() {
        let ctx = egui::Context::default();
        let reglage = ReglageDeLaVignette::default();
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let (mut pile, carte) = pile_volante(&ctx);
        assert!(
            verrou(&carte)
                .pour_le_glisser(&ctx, &configuration)
                .is_none()
        );
        verrou(&carte).demandes.ranger = true;
        let suite = pile.suivre(reglage);
        assert!(suite.ranger.is_some_and(|c| Arc::ptr_eq(&c, &carte)));

        let bibliotheque = Bibliotheque::a(dossier("volante-rangee"));
        let volante = Arc::clone(verrou(&carte).la_volante().unwrap());
        let entree = volante.ranger(&bibliotheque, &Tampon::AUCUN).unwrap();
        let mut vignette = verrou(&carte);
        vignette.rangee(entree.clone());
        vignette.relire(&ctx, &configuration).unwrap();
        assert!(vignette.la_volante().is_none());
        assert!(vignette.minuterie.is_none());
        let glisse = vignette
            .pour_le_glisser(&ctx, &configuration)
            .unwrap()
            .unwrap();
        assert_eq!(
            glisse.1,
            std::fs::canonicalize(&entree.visible).unwrap(),
            "le glisser prend l'image de la bibliothèque"
        );
        drop(vignette);
        assert!(pile.echeance(reglage).is_none());
        // Fermée, elle se rouvre désormais.
        verrou(&carte).demandes.fermer = true;
        pile.suivre(reglage);
        assert!(pile.derniere_fermee().is_some());
    }

    /// ⌘C ou Ctrl+C, que egui-winit donne en `Event::Copy`, et Échap, tapés dans la fenêtre
    /// d'une carte, remontent à la pile ; un clic sur *Copier* copie cette carte, et son
    /// message se pose sur elle.
    #[test]
    fn le_clavier_de_la_carte_remonte_a_la_pile() {
        let a = ecran(0, 0.0);
        let (ctx, pile) = empilees("clavier", &[a]);
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let carte = Arc::clone(&pile.cartes[0]);
        let taille = verrou(&carte).dimensions().carte;
        let passe = |evenements: Vec<egui::Event>| {
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, taille)),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| dessiner(ui, &carte, &configuration, true));
            sortie.textures_delta.clear();
            std::mem::take(&mut verrou(&carte).demandes)
        };
        assert_eq!(passe(vec![]), Demandes::default());
        passe(vec![egui::Event::PointerMoved(egui::pos2(40.0, 40.0))]);
        assert!(verrou(&carte).survolee);
        passe(vec![egui::Event::PointerGone]);
        assert!(!verrou(&carte).survolee, "le pointeur est parti");
        assert_eq!(
            passe(vec![egui::Event::Copy]),
            Demandes {
                copier: true,
                ..Demandes::default()
            }
        );
        let echap = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(
            passe(vec![echap]),
            Demandes {
                echap: true,
                ..Demandes::default()
            }
        );
        // ⌘S ou Ctrl+S demande où enregistrer l'image (issue #60) ; S seul, rien.
        let touche_s = |modifiers| egui::Event::Key {
            key: egui::Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        assert_eq!(
            passe(vec![touche_s(egui::Modifiers::COMMAND)]),
            Demandes {
                enregistrer: true,
                ..Demandes::default()
            }
        );
        assert_eq!(
            passe(vec![touche_s(egui::Modifiers::NONE)]),
            Demandes::default()
        );
    }

    /// *Tout fermer* ferme toute la pile, d'où qu'il vienne.
    /// Ce qu'une passe de la pile a envoyé au presse-papiers d'egui — celui de Linux.
    fn copie(ctx: &egui::Context) -> Vec<String> {
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |_| {});
        sortie.textures_delta.clear();
        sortie
            .platform_output
            .commands
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(texte) => Some(texte),
                _ => None,
            })
            .collect()
    }

    /// L'issue #35 : la carte d'une zone lue paraît en lisant ; la lecture rendue se copie
    /// d'elle-même, avec ses sauts de ligne ou sur une ligne, et l'autre façon se copie au
    /// bouton ; un code QR se copie tel qu'il est écrit.
    #[test]
    fn la_lecture_rendue_se_copie_et_change_de_facon() {
        let ctx = egui::Context::default();
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let mut pile = Pile::default();
        let (vers, depuis) = std::sync::mpsc::channel();
        pile.poser(Vignette::de_lecture(
            ecran(0, 0.0),
            Vec::new(),
            depuis,
            false,
        ));
        assert!(!pile.recevoir(&ctx, &configuration), "rien n'est rendu");
        assert!(copie(&ctx).is_empty());

        let texte = ccraft_coeur::TexteReconnu::ranger([
            ccraft_coeur::LigneLue {
                texte: "192.168.50.10".into(),
                cadre: [200.0, 11.0, 110.0, 15.0],
                mots: Vec::new(),
            },
            ccraft_coeur::LigneLue {
                texte: "Adresse".into(),
                cadre: [10.0, 10.0, 70.0, 16.0],
                mots: Vec::new(),
            },
            ccraft_coeur::LigneLue {
                texte: "Masque".into(),
                cadre: [10.0, 40.0, 60.0, 16.0],
                mots: Vec::new(),
            },
        ]);
        vers.send(Ok(Lu::Texte(texte))).unwrap();
        assert!(pile.recevoir(&ctx, &configuration));
        assert_eq!(copie(&ctx), ["Adresse 192.168.50.10\nMasque"]);
        let carte = Arc::clone(&pile.cartes[0]);
        let message =
            |carte: &Mutex<Vignette>| verrou(carte).message.as_ref().map(|m| m.texte.clone());
        assert_eq!(message(&carte), Some((tr().lecture.texte_copie)(2, true)));
        assert!(!pile.recevoir(&ctx, &configuration), "une seule fois");

        verrou(&carte).changer_de_variante(&ctx, &configuration);
        assert_eq!(copie(&ctx), ["Adresse 192.168.50.10 Masque"]);
        assert_eq!(message(&carte), Some((tr().lecture.texte_copie)(2, false)));

        let (vers, depuis) = std::sync::mpsc::channel();
        pile.poser(Vignette::de_lecture(
            ecran(0, 0.0),
            Vec::new(),
            depuis,
            true,
        ));
        vers.send(Ok(Lu::Codes(vec!["WIFI:S:maison;;\nfin".into()])))
            .unwrap();
        assert!(pile.recevoir(&ctx, &configuration));
        assert_eq!(copie(&ctx), ["WIFI:S:maison;;\nfin"]);
    }

    /// Une lecture qui échoue le dit sur sa carte, et ne copie rien ; un fil arrêté sans rien
    /// rendre est un échec, pas une attente sans fin.
    #[test]
    fn une_lecture_en_echec_le_dit_et_ne_copie_rien() {
        let ctx = egui::Context::default();
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let mut pile = Pile::default();
        let (vers, depuis) = std::sync::mpsc::channel();
        pile.poser(Vignette::de_lecture(
            ecran(0, 0.0),
            Vec::new(),
            depuis,
            false,
        ));
        vers.send(Err("langue absente".into())).unwrap();
        assert!(pile.recevoir(&ctx, &configuration));
        // La plus récente.
        let etat = |pile: &Pile| match &verrou(pile.cartes.last().unwrap()).contenu {
            Contenu::Lecture(lecture) => lecture.etat.clone(),
            _ => unreachable!(),
        };
        assert_eq!(
            etat(&pile),
            EtatDeLaLecture::Echouee("langue absente".into())
        );
        verrou(pile.cartes.last().unwrap()).copier(&ctx, &configuration);
        assert!(copie(&ctx).is_empty());

        let (vers, depuis) = std::sync::mpsc::channel::<Result<Lu, String>>();
        pile.poser(Vignette::de_lecture(
            ecran(0, 0.0),
            Vec::new(),
            depuis,
            false,
        ));
        drop(vers);
        assert!(pile.recevoir(&ctx, &configuration));
        assert_eq!(
            etat(&pile),
            EtatDeLaLecture::Echouee(tr().lecture.interrompue.into())
        );
    }

    /// La carte d'une lecture se dessine dans chacun de ses états, et ne propose de copier que
    /// ce qu'elle a lu.
    #[test]
    fn la_carte_de_lecture_se_dessine() {
        let ctx = egui::Context::default();
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let (vers, depuis) = std::sync::mpsc::channel();
        let carte = Arc::new(Mutex::new(Vignette::de_lecture(
            ecran(0, 0.0),
            Vec::new(),
            depuis,
            false,
        )));
        let taille = verrou(&carte).dimensions().carte;
        let passe = |evenements: Vec<egui::Event>| {
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, taille)),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| dessiner(ui, &carte, &configuration, false));
            sortie.textures_delta.clear();
            sortie
        };
        passe(vec![egui::Event::PointerMoved(egui::pos2(40.0, 40.0))]);
        vers.send(Ok(Lu::Codes(vec!["https://exemple.org".into()])))
            .unwrap();
        assert!(verrou(&carte).recevoir(&ctx, &configuration));
        passe(vec![egui::Event::PointerMoved(egui::pos2(40.0, 40.0))]);
        // ⌘C remonte à la pile, comme pour une capture : la chaîne copie.
        passe(vec![egui::Event::Copy]);
        assert!(std::mem::take(&mut verrou(&carte).demandes).copier);
        let places = carte::places(egui::Rect::from_min_size(egui::Pos2::ZERO, taille));
        for (bouton, fermer) in [(places.copier, false), (places.copier_et_fermer, true)] {
            let pos = bouton.center();
            passe(vec![egui::Event::PointerMoved(pos)]);
            let clic = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            passe(vec![clic(true)]);
            let sortie = passe(vec![clic(false)]);
            let copies: Vec<_> = sortie
                .platform_output
                .commands
                .iter()
                .filter_map(|c| match c {
                    egui::OutputCommand::CopyText(texte) => Some(texte.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(copies, ["https://exemple.org"]);
            assert_eq!(verrou(&carte).demandes.fermer, fermer);
        }
    }

    // --- Enregistrer sous, le menu, rouvrir (issue #60) ------------------------------------

    /// Une configuration lisible et sans filigrane : son fichier n'existe pas encore. Celle
    /// qu'on ne sait pas lire fait dire « sans filigrane » à chaque sortie.
    fn sans_filigrane(racine: &Path) -> configuration::Partage {
        configuration::Partage::depuis(Ok(racine.join("configuration.json")))
    }

    /// Une capture rangée dans `racine`, un masque noir ajouté ensuite à son document seul :
    /// l'image visible montre encore l'original, que la carte réécrit en le relisant.
    fn capture_masquee(racine: &Path) -> Entree {
        use ccraft_coeur::{Annotation, Couleur, Document, GenreMasque, RectPx, ZoneMasque};
        let bibliotheque = Bibliotheque::a(racine.to_path_buf());
        let image = ImageRvba::new(40, 30, vec![200; 40 * 30 * 4]).unwrap();
        let entree = bibliotheque
            .ranger(
                &image,
                Horodatage::new(2026, 12, 1, 14, 2, 11).unwrap(),
                Provenance {
                    date: "2026-12-01T14:02:11+01:00".into(),
                    application: Some("Code".into()),
                    fenetre: None,
                },
                &Tampon::AUCUN,
            )
            .unwrap();
        let mut document =
            Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
        document.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 2,
                y: 2,
                largeur: 10,
                hauteur: 6,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        });
        std::fs::write(&entree.document, document.ecrire()).unwrap();
        entree
    }

    /// Exigence 2 : *Enregistrer sous…* écrit l'image aplatie — celle de la bibliothèque,
    /// masque compris —, jamais l'original, et propose le nom de l'image visible. Un nom tapé
    /// sans extension prend `.png` ; un dossier qui n'existe pas fait un échec qui se lit sur
    /// la carte. Une carte de lecture n'a rien à enregistrer.
    #[test]
    fn enregistrer_sous_ecrit_l_image_aplatie_jamais_l_original() {
        let racine = dossier("enregistrer");
        let entree = capture_masquee(&racine);
        let ctx = egui::Context::default();
        let configuration = sans_filigrane(&racine);
        let mut vignette = Vignette::new(
            &ctx,
            entree.clone(),
            ecran(0, 0.0),
            Vec::new(),
            &configuration,
        )
        .unwrap();
        let (nom, png, tampon) = vignette
            .a_enregistrer(&ctx, &configuration)
            .unwrap()
            .unwrap();
        assert_eq!(nom, "2026-12-01 14.02.11 Code.png");
        let ecrite = ccraft_coeur::decoder_png(&png).unwrap().image;
        assert_eq!(
            ecrite.pixel(5, 5),
            [0, 0, 0, 255],
            "le masque manque : l'original est sorti"
        );
        assert_eq!(
            png,
            std::fs::read(&entree.visible).unwrap(),
            "ce n'est pas l'image de la bibliothèque"
        );

        let ailleurs = racine.join("ailleurs");
        std::fs::create_dir_all(&ailleurs).unwrap();
        let message = ecrire_l_image(&ailleurs.join("pour le ticket"), &png, &tampon);
        assert!(!message.erreur, "{}", message.texte);
        assert_eq!(
            message.texte,
            format!(
                "{}{}",
                tr().vignette.enregistree,
                (tr().commun.deux_points)("", "pour le ticket.png")
            )
        );
        assert_eq!(
            std::fs::read(ailleurs.join("pour le ticket.png")).unwrap(),
            png
        );
        assert_eq!(
            avec_l_extension_png(Path::new("/a/ticket.webp")),
            PathBuf::from("/a/ticket.webp"),
            "une extension choisie se garde"
        );
        let echec = ecrire_l_image(&racine.join("absent").join("x.png"), &png, &tampon);
        assert!(echec.erreur, "{}", echec.texte);

        let (_vers, depuis) = std::sync::mpsc::channel();
        let mut lecture = Vignette::de_lecture(ecran(0, 0.0), Vec::new(), depuis, false);
        assert!(lecture.a_enregistrer(&ctx, &configuration).is_none());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Pendant qu'on choisit où l'enregistrer (A-23), la carte du presse-papiers ne se ferme
    /// pas d'elle-même, et ne demande pas deux fois. Une fois qu'on a répondu, son délai
    /// repart : elle ne disparaît pas aussitôt, avant qu'on ait lu ce qu'elle dit.
    #[test]
    fn la_carte_attend_la_reponse_du_dialogue() {
        let ctx = egui::Context::default();
        let racine = dossier("attend-le-dialogue");
        let configuration = sans_filigrane(&racine);
        let (mut pile, carte) = pile_volante(&ctx);
        let reglage = ReglageDeLaVignette::default();
        let mut dialogue = enregistrer_sous(&carte, &ctx, &configuration);
        assert!(suivre(&mut dialogue, &ctx, Place::Seul).is_none());
        assert_eq!(essai::ouverts(), [(Genre::Enregistrer, Place::Seul)]);
        assert!(enregistrer_sous(&carte, &ctx, &configuration).is_none());
        vieillir(&carte, 60);
        assert!(!pile.suivre(reglage).changee, "elle attend la réponse");

        essai::repondre(None);
        let (suite, choisi) = suivre(&mut dialogue, &ctx, Place::Seul).unwrap();
        assert!(
            pile.enregistrer_en(&ctx, &configuration, suite, choisi)
                .is_none()
        );
        assert!(!pile.suivre(reglage).changee, "son délai repart");
        vieillir(&carte, 60);
        assert!(pile.suivre(reglage).changee);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// La carte fermée pendant que le dialogue était ouvert : l'image s'écrit quand même, et
    /// un échec, que la carte ne peut plus dire, ne se perd pas.
    #[test]
    fn une_carte_fermee_avant_la_reponse_ne_tait_pas_son_echec() {
        let ctx = egui::Context::default();
        let racine = dossier("fermee-avant-la-reponse");
        std::fs::create_dir_all(&racine).unwrap();
        let configuration = sans_filigrane(&racine);
        for (ou, reussit) in [("ici.png", true), ("absent/ici.png", false)] {
            let (mut pile, carte) = pile_volante(&ctx);
            let mut dialogue = enregistrer_sous(&carte, &ctx, &configuration);
            assert!(suivre(&mut dialogue, &ctx, Place::Seul).is_none());
            pile.vider();
            essai::repondre(Some(&racine.join(ou)));
            let (suite, choisi) = suivre(&mut dialogue, &ctx, Place::Seul).unwrap();
            let echec = pile.enregistrer_en(&ctx, &configuration, suite, choisi);
            assert_eq!(echec.is_none(), reussit, "{echec:?}");
            assert_eq!(racine.join(ou).exists(), reussit);
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Les deux profils sous lesquels une carte ne laisse rien sortir sans l'éditeur : l'un
    /// bloque une lecture impossible — sous essai, elle l'est toujours —, l'autre est
    /// Confidentiel.
    fn profils_a_controle() -> [ccraft_coeur::Configuration; 2] {
        let mut bloquant = ccraft_coeur::Configuration::default();
        bloquant.profils.liste[bloquant.profils.actif]
            .partage
            .lecture = true;
        let mut confidentiel = ccraft_coeur::Configuration::default();
        confidentiel.profils.actif = ccraft_coeur::CONFIDENTIEL;
        [bloquant, confidentiel]
    }

    /// *Enregistrer sous…* attend le même contrôle que la copie et le glisser (ADR 0069) :
    /// aucun dialogue ne s'ouvre, la carte dit pourquoi, et reste le temps qu'on la lise.
    #[test]
    fn enregistrer_sous_attend_le_controle_du_profil() {
        let ctx = egui::Context::default();
        let racine = dossier("sous-controle");
        for reglages in profils_a_controle() {
            let configuration = sans_filigrane(&racine);
            let (_pile, carte) = pile_volante(&ctx);
            configuration.appliquer(reglages).unwrap();
            assert!(enregistrer_sous(&carte, &ctx, &configuration).is_none());
            let vignette = verrou(&carte);
            assert!(!vignette.dialogue_ouvert);
            let dit = vignette.message.as_ref().unwrap();
            assert!(dit.erreur && dit.texte.contains(tr().partage.verification_requise));
            assert!(
                vignette.minuterie.is_none(),
                "elle ne part pas avec l'image"
            );
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le profil peut changer pendant qu'on choisit où écrire : la réponse se contrôle à son
    /// tour. Rien ne s'écrit, et le refus se dit — sur la carte, ou à l'accueil si elle est
    /// fermée. Un changement qui ne bloque rien laisse écrire.
    #[test]
    fn la_reponse_du_dialogue_se_controle_quand_le_profil_a_change() {
        let ctx = egui::Context::default();
        let racine = dossier("reponse-controlee");
        std::fs::create_dir_all(&racine).unwrap();
        let mut permis = ccraft_coeur::Configuration::default();
        permis.profils.actif = 0;
        let [bloquant, confidentiel] = profils_a_controle();
        for (reglages, ecrit) in [(bloquant, false), (confidentiel, false), (permis, true)] {
            for fermee in [false, true] {
                let configuration = sans_filigrane(&racine);
                let (mut pile, carte) = pile_volante(&ctx);
                let mut dialogue = enregistrer_sous(&carte, &ctx, &configuration);
                assert!(suivre(&mut dialogue, &ctx, Place::Seul).is_none());
                if fermee {
                    pile.vider();
                }
                configuration.appliquer(reglages.clone()).unwrap();
                let fichier = racine.join("ici.png");
                essai::repondre(Some(&fichier));
                let (suite, choisi) = suivre(&mut dialogue, &ctx, Place::Seul).unwrap();
                let echec = pile.enregistrer_en(&ctx, &configuration, suite, choisi);
                assert_eq!(fichier.exists(), ecrit, "carte fermée : {fermee}");
                assert_eq!(echec.is_some(), fermee && !ecrit, "{echec:?}");
                let vignette = verrou(&carte);
                assert!(!vignette.dialogue_ouvert);
                if !fermee {
                    assert_eq!(vignette.message.as_ref().unwrap().erreur, !ecrit);
                    assert_eq!(vignette.minuterie.is_none(), !ecrit);
                }
                let _ = std::fs::remove_file(&fichier);
            }
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// La carte d'un enregistrement (issue #317) : son fichier se lit et se copie, elle se rouvre,
    /// et ne propose rien de ce qui demande une image.
    #[test]
    fn la_carte_d_un_enregistrement_porte_son_fichier() {
        use enregistrement::{Format, essai::range};
        let ctx = egui::Context::default();
        let racine = dossier("enregistrement");
        let configuration = sans_filigrane(&racine);
        let reste = ReglageDeLaVignette::default();
        for format in [Format::Gif, Format::Mp4] {
            let fichier = range(&Bibliotheque::a(racine.clone()), 2, "Safari", format);
            let fini = enregistrement::relire(&fichier).unwrap();
            let mut pile = Pile::default();
            let carte = Vignette::d_un_enregistrement(&ctx, fini, ecran(0, 0.0), vec![]).unwrap();
            let carte = pile.poser(carte);
            let numero = verrou(&carte).numero;
            // Sous macOS, egui n'a de polices que pendant une passe.
            let mut menu = Vec::new();
            ctx.run_ui(egui::RawInput::default(), |_| {
                menu = verrou(&carte).menu(&ctx, false);
            })
            .textures_delta
            .clear();
            let menu: Vec<_> = (actions_du_menu(&menu).into_iter())
                .map(|(_, action)| action)
                .collect();
            assert_eq!(
                menu,
                [
                    Action::Lire,
                    Action::Copier,
                    Action::CopierEtFermer,
                    Action::Montrer,
                    Action::Fermer
                ]
            );
            for sans_effet in [Action::Annoter, Action::Epingler, Action::EnregistrerSous] {
                pile.agir(&ctx, &configuration, numero, sans_effet);
            }
            pile.agir(&ctx, &configuration, numero, Action::Lire);
            let suite = pile.suivre(reste);
            assert_eq!(suite.lire.as_ref(), Some(&fichier));
            assert!(suite.annoter.is_none() && suite.enregistrer.is_none());
            assert!(suite.epingler.is_empty());

            pile.agir(&ctx, &configuration, numero, Action::Copier);
            let copie = ctx.output(|o| o.commands.clone());
            let absolu = std::fs::canonicalize(&fichier).unwrap();
            assert!(
                matches!(&copie[..], [egui::OutputCommand::CopyText(t)] if *t == absolu.display().to_string()),
                "{copie:?}"
            );
            ctx.output_mut(|o| o.commands.clear());
            assert!(!verrou(&carte).message.as_ref().unwrap().erreur);
            let (_, glisse, apercu, _) = verrou(&carte)
                .pour_le_glisser(&ctx, &configuration)
                .unwrap()
                .unwrap();
            assert_eq!(glisse, absolu);
            assert!(!apercu.is_empty());

            pile.agir(&ctx, &configuration, numero, Action::Fermer);
            assert!(pile.suivre(reste).changee && pile.cartes.is_empty());
            assert!(fichier.exists(), "fermer la carte ne jette rien");
            assert!(matches!(
                pile.rouvrir(&ctx, &configuration, None),
                Some(Ok(()))
            ));
            assert!(matches!(
                &verrou(&pile.cartes[0]).contenu,
                Contenu::Enregistrement(e) if e.fini.fichier == fichier
            ));
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Un profil qui contrôle ce qui sort ne sait pas lire un film : il ne se copie ni ne se
    /// glisse, et la carte dit pourquoi.
    #[test]
    fn un_enregistrement_ne_sort_pas_sans_controle() {
        use enregistrement::{Format, essai::range};
        let ctx = egui::Context::default();
        let racine = dossier("enregistrement-controle");
        let fichier = range(&Bibliotheque::a(racine.clone()), 2, "Safari", Format::Mp4);
        for reglages in profils_a_controle() {
            let configuration = sans_filigrane(&racine);
            configuration.appliquer(reglages).unwrap();
            let fini = enregistrement::relire(&fichier).unwrap();
            let mut carte =
                Vignette::d_un_enregistrement(&ctx, fini, ecran(0, 0.0), vec![]).unwrap();
            let glisse = carte.pour_le_glisser(&ctx, &configuration).unwrap();
            assert_eq!(glisse.unwrap_err(), tr().enregistrement.sans_controle);
            assert!(!carte.copier(&ctx, &configuration));
            assert!(ctx.output(|o| o.commands.is_empty()));
            let dit = carte.message.as_ref().unwrap();
            assert!(dit.erreur && dit.texte.contains(tr().enregistrement.sans_controle));
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Les actions d'un menu, dans l'ordre, et chaque choix relu de son identifiant.
    fn actions_du_menu(elements: &[ElementDeMenu]) -> Vec<(u64, Action)> {
        elements
            .iter()
            .filter_map(|e| match e {
                ElementDeMenu::Choix { id, .. } => {
                    Some(depuis_le_menu(id).unwrap_or_else(|| panic!("{id}")))
                }
                _ => None,
            })
            .collect()
    }

    /// Le menu du clic droit porte toutes les actions de la carte, et chaque choix revient à
    /// sa carte et à son action par son identifiant : ni l'épingle ni l'icône ne le prennent
    /// pour le leur, ni lui le leur. Une lecture se copie de ses deux façons, une fois lue.
    #[test]
    fn le_menu_de_la_carte_porte_toutes_ses_actions() {
        let a = ecran(0, 0.0);
        let (ctx, pile) = empilees("menu", &[a.clone(), a]);
        // Le menu se construit pendant la passe de la carte : sous macOS, egui y lit les
        // polices pour écrire ⌘C, et il n'en a aucune avant une première passe.
        let menu = |vignette: &Vignette, empilee| {
            let mut menu = Vec::new();
            ctx.run_ui(egui::RawInput::default(), |_| {
                menu = vignette.menu(&ctx, empilee);
            })
            .textures_delta
            .clear();
            menu
        };
        let carte = verrou(&pile.cartes[1]);
        use Action::*;
        assert_eq!(
            actions_du_menu(&menu(&carte, true)),
            [
                Copier,
                CopierEtFermer,
                EnregistrerSous,
                Annoter,
                Epingler,
                Fermer,
                ToutFermer
            ]
            .map(|a| (1, a))
        );
        assert_eq!(
            actions_du_menu(&menu(&carte, false)),
            [
                Copier,
                CopierEtFermer,
                EnregistrerSous,
                Annoter,
                Epingler,
                Fermer
            ]
            .map(|a| (1, a)),
            "seule, la carte n'a pas de « Tout fermer »"
        );
        for element in menu(&carte, true) {
            if let ElementDeMenu::Choix { id, .. } = element {
                assert_eq!(epingle::depuis_le_menu(&id), None, "{id}");
                assert_eq!(
                    crate::menu_de_l_icone::ActionDuMenu::depuis_l_identifiant(&id),
                    None,
                    "{id}"
                );
            }
        }
        drop(carte);
        for etranger in [
            "capture-craft-epingle:3:copier",
            "capture-craft-menu:copier:/a.png",
            "capture-craft-vignette-3:copier",
            "capture-craft-vignette:x:copier",
            "capture-craft-vignette:3:inconnue",
            "capture-craft-vignette:3",
        ] {
            assert_eq!(depuis_le_menu(etranger), None, "{etranger}");
        }

        let (vers, depuis) = std::sync::mpsc::channel();
        let mut lecture = Vignette::de_lecture(ecran(0, 0.0), Vec::new(), depuis, false);
        assert_eq!(
            actions_du_menu(&menu(&lecture, false)),
            [(0, Fermer)],
            "rien à copier tant qu'elle lit"
        );
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let texte = ccraft_coeur::TexteReconnu::ranger([ccraft_coeur::LigneLue {
            texte: "Adresse".into(),
            cadre: [10.0, 10.0, 70.0, 16.0],
            mots: Vec::new(),
        }]);
        vers.send(Ok(Lu::Texte(texte))).unwrap();
        assert!(lecture.recevoir(&ctx, &configuration));
        assert_eq!(
            actions_du_menu(&menu(&lecture, false)),
            [
                (0, Copier),
                (0, CopierEtFermer),
                (0, AutreVariante),
                (0, Fermer)
            ]
        );
    }

    /// Un choix du menu agit sur la carte où il a été fait, pas sur la plus récente : *Copier*
    /// la copie et le dit sur elle, *Enregistrer sous…* et *Annoter* la désignent à la
    /// fenêtre principale, *Fermer* ne ferme qu'elle. Un choix fait sur une carte fermée
    /// entre-temps ne fait rien.
    #[test]
    fn un_choix_du_menu_agit_sur_sa_carte() {
        let a = ecran(0, 0.0);
        let (ctx, mut pile) = empilees("agir", &[a.clone(), a.clone(), a]);
        let configuration = sans_filigrane(&dossier("agir-configuration"));
        let reste = ReglageDeLaVignette::default();
        let numero = |carte: &Carte| verrou(carte).numero;

        assert!(pile.agir(&ctx, &configuration, 0, Action::EnregistrerSous));
        assert_eq!(pile.suivre(reste).enregistrer.as_ref().map(numero), Some(0));
        assert!(pile.suivre(reste).enregistrer.is_none(), "une seule fois");

        let document = verrou(&pile.cartes[0])
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .document
            .clone();
        pile.agir(&ctx, &configuration, 0, Action::Annoter);
        assert_eq!(
            pile.suivre(reste).annoter,
            Some(AAnnoter::Document(document))
        );

        pile.agir(&ctx, &configuration, 0, Action::Copier);
        let copiee = configuration::avec_note(
            tr().vignette.copiee,
            &configuration.tampon(SortieDeLImage::Copie),
            tr().editeur.colle_la,
        );
        assert_eq!(
            verrou(&pile.cartes[0])
                .message
                .as_ref()
                .map(|m| m.texte.clone()),
            Some(copiee)
        );
        assert!(verrou(&pile.cartes[2]).message.is_none());

        pile.agir(&ctx, &configuration, 1, Action::Fermer);
        assert!(pile.suivre(reste).changee);
        assert_eq!(numeros(&pile), vec![0, 2]);
        assert!(!pile.agir(&ctx, &configuration, 1, Action::Fermer));
    }

    #[test]
    fn copier_et_fermer_ne_retire_que_la_carte_copiee() {
        let ecran = ecran(0, 0.0);
        let (ctx, mut pile) = empilees("copier-et-fermer", &[ecran.clone(), ecran.clone(), ecran]);
        let configuration = sans_filigrane(&dossier("copier-et-fermer-configuration"));
        let reglage = ReglageDeLaVignette::default();
        let cible = Arc::clone(&pile.cartes[0]);
        let document = verrou(&cible)
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .document
            .clone();

        pile.agir(&ctx, &configuration, 0, Action::Copier);
        assert!(!pile.suivre(reglage).changee);
        pile.agir(&ctx, &configuration, 0, Action::CopierEtFermer);
        assert!(pile.suivre(reglage).changee);
        assert_eq!(numeros(&pile), [1, 2]);
        assert!(document.is_file());
        assert!(!verrou(&cible).message.as_ref().unwrap().erreur);

        // Cette carte doit relire son document pour appliquer la configuration de la copie.
        let cible = Arc::clone(&pile.cartes[0]);
        let document = verrou(&cible)
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .document
            .clone();
        std::fs::remove_file(document).unwrap();
        pile.agir(&ctx, &configuration, 1, Action::CopierEtFermer);
        assert!(verrou(&cible).message.as_ref().unwrap().erreur);
        assert!(!pile.suivre(reglage).changee);
        assert_eq!(numeros(&pile), [1, 2]);
    }

    /// La garde : une carte fermée — son bouton, Échap, un glisser déposé, *Tout fermer*, la
    /// pile trop haute — se rouvre, la dernière fermée d'abord, et revient la plus récente de
    /// la pile. Une carte épinglée ne s'est pas fermée : l'épingle la remplace, elle ne se
    /// rouvre pas.
    #[test]
    fn une_carte_fermee_se_rouvre_la_derniere_d_abord() {
        let a = ecran(0, 0.0);
        let (ctx, mut pile) = empilees("rouvrir", &[a.clone(), a.clone(), a.clone()]);
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let reste = ReglageDeLaVignette::default();
        let entree = |carte: &Carte| verrou(carte).capture().unwrap().entree().unwrap().clone();
        let entrees: Vec<Entree> = pile.cartes.iter().map(entree).collect();
        let rouvrir = |pile: &mut Pile| match pile.rouvrir(&ctx, &configuration, None) {
            Some(Ok(())) => Some(entree(pile.cartes.last().unwrap())),
            Some(Err(e)) => panic!("{e}"),
            None => None,
        };
        assert_eq!(pile.derniere_fermee(), None);
        assert_eq!(rouvrir(&mut pile), None, "rien n'a été fermé");

        verrou(&pile.cartes[1]).demandes.fermer = true;
        pile.suivre(reste);
        verrou(&pile.cartes[0]).demandes.echap = true;
        pile.suivre(reste);
        assert_eq!(numeros(&pile), vec![0]);
        assert_eq!(
            pile.derniere_fermee(),
            Some((tr().commun.date_courte)(20, 11, 10, 0)),
            "l'accueil la dit par sa date"
        );
        assert_eq!(
            rouvrir(&mut pile),
            Some(entrees[2].clone()),
            "Échap, en dernier"
        );
        assert_eq!(rouvrir(&mut pile), Some(entrees[1].clone()));
        assert_eq!(rouvrir(&mut pile), None);
        assert_eq!(
            numeros(&pile),
            vec![0, 3, 4],
            "rouvertes, les plus récentes"
        );

        // *Tout fermer* se défait en entier, la plus récente d'abord.
        verrou(&pile.cartes[0]).demandes.tout_fermer = true;
        pile.suivre(reste);
        assert!(pile.est_vide());
        assert_eq!(rouvrir(&mut pile), Some(entrees[1].clone()));
        assert_eq!(rouvrir(&mut pile), Some(entrees[2].clone()));
        assert_eq!(rouvrir(&mut pile), Some(entrees[0].clone()));

        // Un glisser déposé qui ferme la carte, aussi.
        let ferme = ReglageDeLaVignette {
            fermer_apres_glisser: true,
            ..ReglageDeLaVignette::default()
        };
        verrou(&pile.cartes[1])
            .capture()
            .unwrap()
            .deposee
            .store(true, Ordering::Release);
        assert!(pile.suivre(ferme).changee);
        assert_eq!(rouvrir(&mut pile), Some(entrees[2].clone()));

        // Épinglée, elle ne se garde pas.
        verrou(&pile.cartes[0]).demandes.epingler = true;
        let suite = pile.suivre(reste);
        assert!(pile.epinglee(&suite.epingler[0]));
        assert_eq!(rouvrir(&mut pile), None);
        assert_eq!(pile.derniere_fermee(), None);
    }

    /// Les dix dernières cartes fermées se rouvrent, la plus récente d'abord ; au-delà, les
    /// plus anciennes se perdent. La pile trop haute ferme sa plus ancienne : elle se garde
    /// comme les autres.
    #[test]
    fn la_pile_garde_ses_dix_dernieres_cartes_fermees() {
        // Douze captures sur un écran qui en tient quatre : les huit premières se ferment en
        // haut de la pile, *Tout fermer* ferme les quatre autres.
        let (ctx, mut pile) = empilees("dix", &vec![ecran(0, 0.0); 12]);
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        assert_eq!(pile.cartes.len(), 4);
        assert_eq!(pile.fermees.len(), 8, "fermées en haut de la pile");
        verrou(&pile.cartes[0]).demandes.tout_fermer = true;
        pile.suivre(ReglageDeLaVignette::default());
        assert_eq!(pile.fermees.len(), FERMEES);
        let mut secondes = Vec::new();
        while let Some(rouverte) = pile.rouvrir(&ctx, &configuration, None) {
            rouverte.unwrap();
            let vignette = verrou(pile.cartes.last().unwrap());
            let nom = vignette
                .capture()
                .unwrap()
                .entree()
                .unwrap()
                .visible
                .clone();
            secondes.push(nom.file_stem().unwrap().to_string_lossy().into_owned());
        }
        let attendues: Vec<String> = (2..12)
            .rev()
            .map(|s| format!("2026-11-20 10.00.{s:02}"))
            .collect();
        assert_eq!(secondes, attendues);
    }

    /// Rouverte, une capture se relit de la bibliothèque : jetée entre-temps, elle ne se
    /// rouvre pas, l'erreur le dit, et la suivante se rouvrira. La carte d'une zone lue revient
    /// avec son texte ; fermée pendant la lecture, elle reçoit le texte une fois rouverte.
    #[test]
    fn une_carte_rouverte_se_relit() {
        let a = ecran(0, 0.0);
        let (ctx, mut pile) = empilees("relit", &[a.clone(), a.clone()]);
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let reste = ReglageDeLaVignette::default();
        verrou(&pile.cartes[0]).demandes.tout_fermer = true;
        pile.suivre(reste);
        let jetee = match &pile.fermees.last().unwrap().contenu {
            Rouvrable::Capture(entree) => entree.clone(),
            _ => unreachable!(),
        };
        std::fs::remove_file(&jetee.document).unwrap();
        assert!(matches!(
            pile.rouvrir(&ctx, &configuration, None),
            Some(Err(_))
        ));
        assert!(matches!(
            pile.rouvrir(&ctx, &configuration, None),
            Some(Ok(()))
        ));

        let (vers, depuis) = std::sync::mpsc::channel();
        pile.poser(Vignette::de_lecture(a, Vec::new(), depuis, false));
        verrou(pile.cartes.last().unwrap()).demandes.fermer = true;
        pile.suivre(reste);
        assert_eq!(
            pile.derniere_fermee(),
            Some(tr().vignette.texte_lu.to_owned())
        );
        vers.send(Ok(Lu::Codes(vec!["https://exemple.org".into()])))
            .unwrap();
        assert!(matches!(
            pile.rouvrir(&ctx, &configuration, None),
            Some(Ok(()))
        ));
        assert!(
            pile.recevoir(&ctx, &configuration),
            "la lecture a suivi la carte"
        );
        assert_eq!(copie(&ctx), ["https://exemple.org"]);
    }

    /// La panne gardée : rouverte après qu'on a débranché son écran, la carte ne revient pas
    /// sur lui, hors de tout écran — le système la pose où il veut. Sur un écran encore là,
    /// ou faute de savoir, elle revient dans sa pile.
    #[test]
    fn une_carte_rouverte_ne_revient_pas_sur_un_ecran_debranche() {
        let (a, b) = (ecran(0, 0.0), ecran(1, 1440.0));
        let (ctx, mut pile) = empilees("debranche", std::slice::from_ref(&b));
        let configuration = configuration::Partage::depuis(Err("pas de fichier".into()));
        let reste = ReglageDeLaVignette::default();
        let x = gauche_de_la_carte();
        let rouvrir_avec = |pile: &mut Pile, ecrans: Option<&[[f64; 4]]>| {
            verrou(&pile.cartes[0]).demandes.fermer = true;
            pile.suivre(reste);
            assert!(matches!(
                pile.rouvrir(&ctx, &configuration, ecrans),
                Some(Ok(()))
            ));
            pile.disposer(CoteDeLaVignette::Droite, false);
            let vignette = verrou(&pile.cartes[0]);
            (vignette.zone(), vignette.position)
        };
        let seul_a = [a.cadre.unwrap()];
        assert_eq!(
            rouvrir_avec(&mut pile, Some(&seul_a)),
            (None, None),
            "posée sur un écran débranché"
        );
        let les_deux = [a.cadre.unwrap(), b.cadre.unwrap()];
        // Elle a perdu son écran : refermée, elle se rouvre où le système la pose.
        assert_eq!(rouvrir_avec(&mut pile, Some(&les_deux)), (None, None));

        let (ctx, mut pile) = empilees("rebranche", std::slice::from_ref(&b));
        let rouvrir_avec = |pile: &mut Pile, ecrans: Option<&[[f64; 4]]>| {
            verrou(&pile.cartes[0]).demandes.fermer = true;
            pile.suivre(reste);
            assert!(matches!(
                pile.rouvrir(&ctx, &configuration, ecrans),
                Some(Ok(()))
            ));
            pile.disposer(CoteDeLaVignette::Droite, false);
            verrou(&pile.cartes[0]).position
        };
        assert_eq!(
            rouvrir_avec(&mut pile, Some(&les_deux)),
            Some([1440.0 + x, 712.0])
        );
        assert_eq!(rouvrir_avec(&mut pile, None), Some([1440.0 + x, 712.0]));
    }

    #[test]
    fn tout_fermer_vide_la_pile() {
        let a = ecran(0, 0.0);
        let (_ctx, mut pile) = empilees("tout", &[a.clone(), a.clone(), a]);
        verrou(&pile.cartes[1]).demandes.tout_fermer = true;
        assert!(pile.suivre(ReglageDeLaVignette::default()).changee);
        assert!(pile.est_vide());
    }

    /// La carte relue après un enregistrement de l'éditeur est celle du document enregistré,
    /// pas la plus récente.
    #[test]
    fn la_carte_relue_est_celle_du_document_enregistre() {
        let a = ecran(0, 0.0);
        let (_ctx, pile) = empilees("relue", &[a.clone(), a.clone(), a]);
        let visible = verrou(&pile.cartes[1])
            .capture()
            .unwrap()
            .entree()
            .unwrap()
            .visible
            .clone();
        let relue = pile.relue(&visible).map(|c| verrou(&c).numero);
        assert_eq!(relue, Some(1));
        assert!(pile.relue(Path::new("/ailleurs.png")).is_none());
    }

    #[test]
    fn l_entree_de_la_vignette_finit_au_coin() {
        let (depart, fin) = ([1512.0, 834.0], [1288.0, 834.0]);
        assert_eq!(glissement(depart, fin, 0.0, 0.0), (fin, true));
        assert_eq!(glissement(depart, fin, 0.0, 0.24), (depart, false));
        assert_eq!(glissement(depart, fin, 0.24, 0.24), (fin, true));
        assert_eq!(glissement(depart, fin, 3.0, 0.24), (fin, true));
        let mut avant = depart[0];
        for i in 1..24 {
            let (p, finie) = glissement(depart, fin, i as f32 * 0.01, 0.24);
            assert!(!finie && p[0] < avant && p[0] > fin[0] && p[1] == fin[1]);
            avant = p[0];
        }
        let (milieu, _) = glissement(depart, fin, 0.12, 0.24);
        assert!(
            depart[0] - milieu[0] > (depart[0] - fin[0]) * 0.75,
            "à mi-temps, la vignette a fait l'essentiel du chemin : {milieu:?}"
        );
    }

    #[test]
    fn seule_une_capture_deposee_ferme_la_vignette_et_si_on_le_demande() {
        let fermer = ReglageDeLaVignette {
            fermer_apres_glisser: true,
            ..ReglageDeLaVignette::default()
        };
        let rester = ReglageDeLaVignette::default();

        let deposee = AtomicBool::new(false);
        assert!(!fermer_apres_le_glisser(&deposee, fermer), "sans dépôt");

        deposee.store(true, Ordering::Release);
        assert!(
            !fermer_apres_le_glisser(&deposee, rester),
            "sans le réglage"
        );
        assert!(
            !fermer_apres_le_glisser(&deposee, fermer),
            "un dépôt d'avant le réglage a fermé la vignette"
        );

        deposee.store(true, Ordering::Release);
        assert!(fermer_apres_le_glisser(&deposee, fermer), "déposée");
    }
}
