//! La chaîne — issue #8 : le raccourci fige les écrans, on trace une zone, la capture entre
//! dans la bibliothèque, une vignette paraît dans un coin ; de là on la copie, on la glisse,
//! on l'annote. Les vignettes s'empilent (issue #40, `pile.rs`). Une zone tracée en mode
//! *Texte* ne se range pas : elle se lit, et son texte va au presse-papiers (issue #35,
//! `lecture`).
//!
//! L'application vit en tâche de fond : son icône est dans la barre des menus (macOS) ou la
//! zone de notification (Windows), et on la quitte depuis son menu. La fenêtre principale
//! d'eframe porte l'accueil, montré à chaque lancement — l'état du raccourci, la
//! bibliothèque, ce qui a échoué. Les fenêtres de sélection, les cartes de la pile et
//! l'éditeur sont des fenêtres filles, « différées » (voir `selection.rs`) : leur état est
//! partagé derrière un verrou, et elles réveillent la fenêtre principale quand elles ont
//! quelque chose à lui dire. Celles qu'il faut retrouver dans le système — pour un glisser,
//! une forme — le sont par leur titre.
//!
//! Fenêtre principale cachée, eframe n'appelle que [`eframe::App::logic`] : le raccourci et
//! le menu s'y traitent, et la capture s'y fait.
//!
//! Ce qui suit une capture dépend du geste qui l'a lancée (issue #34, ADR 0035) : le raccourci
//! principal, le menu et l'accueil font ce que les réglages disent de chaque capture ; le
//! raccourci d'un préréglage fait ce que dit le préréglage, à la place. La panne silencieuse
//! gardée ici : **ce que la capture avait à dire, perdu faute de vignette**. Sans carte, il se
//! dit à l'accueil ([`Chaine::apres_la_capture`]).
//!
//! ⌃ ou Ctrl tenue en prenant la capture (issue #73, ADR 0053) l'emporte sur tout cela : la
//! capture ne se range pas, son image va au presse-papiers, et sa carte s'offre à l'annoter le
//! temps réglé ([`Chaine::pour_le_presse_papiers`]).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ccraft_coeur::{
    Actions, Configuration, Couleur, Document, Horodatage, ImageRvba, ModeDeCapture, Prereglage,
    Provenance, RectPx, SortieDeLImage,
};
use chrono::{DateTime, Datelike, Local, SecondsFormat, Timelike};
use eframe::egui::{self, Vec2, ViewportCommand, ViewportId, WindowLevel};

use crate::apercus::{self, Apercu, Apercus};
use crate::apparence;
use crate::appli::Appli;
use crate::bibliotheque::{self, Bibliotheque, Entree, Recente};
use crate::cadres::{self, Habillage};
use crate::capture::geometrie::{
    ecran_sous, est_unie, fenetre_a_detourer, fenetre_montree, rogner, zone_dans_le_repere,
};
use crate::capture::{self, Capteur, Fenetre};
use crate::carte;
use crate::chrome::{self, Evenement};
use crate::configuration::{self, Tampon};
use crate::defilement::Sortie;
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::epingle::{self, AEpingler, Epingle, Epingles};
use crate::flottant;
use crate::gestionnaire::{Gestionnaire, Requete};
use crate::icones::Icone;
use crate::langue::tr;
use crate::lecture::{self, fond::LectureDeFond};
use crate::menu_de_l_icone::{self, ActionDuMenu, EtatDuMenu};
use crate::mise_a_jour::{self, MiseAJour};
use crate::pile::{self, Message, Pile, Vignette};
use crate::plateforme::{self, BarreDesMenus, Pose};
use crate::raccourci::{self, Declencheur, Raccourcis};
use crate::reglages::{self, FenetreDesReglages};
use crate::selection::{
    self, Action, Contrainte, DerniereZone, EcranFige, Mode, Partage, Reprise, verrou,
};
use crate::textes;
use crate::volante::Volante;

mod enregistrement;
mod sur_l_ecran;

/// La taille de l'accueil, en points, quand il n'a rien à signaler. Sous macOS, les boutons de la
/// fenêtre sont dans sa tête.
pub fn taille_de_l_accueil() -> [f32; 2] {
    if apparence::mesures().barre_fondue {
        [520.0, 420.0]
    } else {
        [520.0, 388.0]
    }
}
// Les clés du panneau de l'accueil (ADR 0024).
const REESSAYER: &str = "reessayer";
const BIBLIOTHEQUE: &str = "bibliotheque";
const EDITEUR: &str = "editeur";
const CAPTURER: &str = "capturer";
const RECENTE: &str = "recente";
const REGLAGES: &str = "reglages";
const INSTALLER: &str = "installer";
const RELANCER: &str = "relancer";
const MONTRER: &str = "montrer";
const DEVERROUILLER: &str = "deverrouiller";
const ROUVRIR: &str = "rouvrir";
/// L'écart que l'accueil garde entre sa dernière ligne et son pied : quand ses lignes — une mise à jour, un message — ne laissent plus ce jour, la
/// fenêtre grandit d'autant.
const JOUR_DE_L_ACCUEIL: f32 = 12.0;
/// Le temps qu'on laisse à la fenêtre principale pour disparaître avant de capturer : sans
/// lui, l'accueil ou la vignette d'avant entreraient dans l'image (Windows ne les exclut
/// pas de la capture).
const DISPARITION: Duration = Duration::from_millis(250);
/// Le nombre de passes pendant lesquelles on cherche à poser les fenêtres de sélection
/// au-dessus de tout, avant de dire qu'on n'y est pas arrivé : une seconde environ.
const LIMITE_DE_POSE: u32 = 60;
/// Le temps qu'on veille au clavier de la sélection, une fois toutes ses fenêtres ouvertes : sous
/// Hyprland, la dernière à s'ouvrir peut encore l'ôter à celle du pointeur.
const TENUE_DU_CLAVIER: Duration = Duration::from_millis(400);

/// Le temps qu'on laisse au menu de l'icône pour disparaître, un choix fait, avant de figer
/// les écrans (issue #61) : macOS l'efface en fondu, et Windows aussi l'élément choisi —
/// « Faire disparaître les éléments de menu après un clic ». Sans lui, le menu entrerait
/// dans l'image, et dans celle de l'écran entier, aucune sélection ne permet de l'éviter.
/// Choisi au-dessus de ces fondus, non mesuré : l'essai le dira.
const DISPARITION_DU_MENU: Duration = Duration::from_millis(400);

/// Ce qu'une capture prend : une sélection, ouverte dans ce mode — ses lettres en changent
/// toujours —, ou l'écran entier, celui du pointeur, sans sélection (issue #61).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cible {
    Selection(Mode),
    Comparer,
    ComparerBibliotheque,
    EcranEntier,
}

impl Cible {
    fn comparaison(self) -> Option<ViewportId> {
        match self {
            Self::Comparer => Some(Appli::identifiant()),
            Self::ComparerBibliotheque => Some(Gestionnaire::identifiant()),
            _ => None,
        }
    }
}

/// Ce qui suit la capture en cours : ce qu'elle prend, et les actions — celles de chaque
/// capture, ou celles du préréglage choisi, jamais les deux mêlées (ADR 0035).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suite {
    pub profil: Option<usize>,
    pub cible: Cible,
    pub actions: Actions,
}

impl Suite {
    /// La capture garde les garanties demandées avant le délai de prise.
    fn proteger(mut self, profils: &ccraft_coeur::Profils) -> Self {
        let i = self.profil.unwrap_or(profils.actif);
        if i == ccraft_coeur::CONFIDENTIEL {
            self.profil = Some(i);
            self.actions = Actions::default();
        } else if profils
            .liste
            .get(i)
            .is_some_and(|p| !p.partage.sur_demande())
        {
            self.profil = Some(i);
            self.actions.sur_l_ecran = true;
        }
        self
    }

    fn confidentielle(self) -> bool {
        self.profil == Some(ccraft_coeur::CONFIDENTIEL)
    }

    /// Ce que fait chaque capture : la zone, et ce que disent les réglages.
    pub fn ordinaire(actions: Actions) -> Suite {
        Suite {
            profil: None,
            cible: Cible::Selection(Mode::Zone),
            actions,
        }
    }

    /// Ce que fait le préréglage `p`, par son raccourci comme par le menu : la sélection
    /// dans son mode, et ses actions.
    pub fn du_prereglage(p: &Prereglage) -> Suite {
        Suite {
            profil: p.profil,
            cible: Cible::Selection(match p.mode {
                ModeDeCapture::Zone => Mode::Zone,
                ModeDeCapture::Fenetre => Mode::Fenetre,
            }),
            actions: p.actions,
        }
    }
}

/// Ce que fait le geste `declencheur`, d'après `configuration`. Le raccourci d'un préréglage
/// retiré entre la pression et sa lecture fait une capture ordinaire.
pub fn suite_de(declencheur: Declencheur, configuration: &Configuration) -> Suite {
    let prereglage = match declencheur {
        Declencheur::Principal | Declencheur::Direct => None,
        Declencheur::Prereglage(accord) => configuration
            .prereglages
            .iter()
            .find(|p| p.raccourci == Some(accord)),
    };
    match prereglage {
        Some(p) => Suite::du_prereglage(p),
        None => Suite::ordinaire(configuration.apres_capture),
    }
}

/// Ce que fait un choix de capture du menu de l'icône, d'après `configuration` : la forme
/// choisie, avec ce que les réglages disent de chaque capture ; un préréglage, ce qu'il dit.
/// `None` pour un préréglage qui n'est plus là.
pub fn suite_du_menu(action: &ActionDuMenu, configuration: &Configuration) -> Option<Suite> {
    match action {
        ActionDuMenu::Capturer(cible) => Some(Suite {
            profil: None,
            cible: *cible,
            actions: configuration.apres_capture,
        }),
        ActionDuMenu::Prereglage(rang) => configuration
            .prereglages
            .get(*rang)
            .map(Suite::du_prereglage),
        _ => None,
    }
}

/// Le temps à attendre avant de figer les écrans : que disparaisse ce qui est à l'écran —
/// l'accueil, la pile, les épingles —, et le menu de l'icône quand la capture en vient.
pub fn attente_avant_de_figer(a_cacher: bool, depuis_le_menu: bool) -> Duration {
    let fenetres = if a_cacher {
        DISPARITION
    } else {
        Duration::ZERO
    };
    let menu = if depuis_le_menu {
        DISPARITION_DU_MENU
    } else {
        Duration::ZERO
    };
    fenetres.max(menu)
}

/// L'écran entier : l'écran du pointeur, et toute son image (issue #61). Le pointeur est
/// celui du moment où les écrans sont figés — sur l'écran dont on a ouvert le menu de
/// l'icône ; un écran qui n'a pas pu être capturé est remplacé par le plus proche, comme
/// pour la sélection.
pub fn ecran_entier(preparation: &Preparation) -> (usize, RectPx) {
    let indice = preparation.ecran_du_pointeur;
    (indice, toute_l_image(&preparation.ecrans[indice]))
}

/// Toute l'image d'un écran figé : ce que prend l'écran entier, depuis le menu de l'icône
/// comme depuis la sélection (issue #59).
fn toute_l_image(fige: &EcranFige) -> RectPx {
    RectPx {
        x: 0,
        y: 0,
        largeur: fige.image.largeur(),
        hauteur: fige.image.hauteur(),
    }
}

/// Où se dit ce que la capture avait à dire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ou {
    /// Sur sa carte.
    Carte,
    /// À l'accueil, montré pour l'occasion.
    Accueil,
    /// Nulle part : il n'y avait rien qui doive se voir.
    Nulle,
}

/// Où dire ce que la capture avait à dire. `doit_se_voir` : un avertissement de la capture,
/// un échec, une copie faite sans le filigrane qu'on ne sait pas lire — pas une simple
/// confirmation. Sans carte, l'accueil le montre ; il montre aussi la capture lancée depuis
/// lui, qui ne montrerait rien sinon. Une capture qui ouvre l'éditeur n'a pas besoin de
/// l'accueil pour se voir.
pub fn ou_dire(carte: bool, editeur: bool, doit_se_voir: bool, depuis_l_accueil: bool) -> Ou {
    if carte {
        Ou::Carte
    } else if doit_se_voir || (depuis_l_accueil && !editeur) {
        Ou::Accueil
    } else {
        Ou::Nulle
    }
}

/// Ce que la capture a à dire, en un seul message : les avertissements de la capture — un
/// écran qui n'a pas pu l'être —, puis ce qu'ont dit ses actions. Et s'il doit se voir : un
/// avertissement ou un échec le doit, une simple confirmation non.
pub fn ce_qui_se_dit(avertissements: &[String], actions: Vec<Message>) -> (Option<Message>, bool) {
    let mut tout = Vec::new();
    if !avertissements.is_empty() {
        tout.push(Message::dire(avertissements.join(tr().commun.separateur)));
    }
    tout.extend(actions);
    let erreur = tout.iter().any(|m| m.erreur);
    let doit_se_voir = erreur || !avertissements.is_empty();
    let message = (!tout.is_empty()).then(|| Message {
        texte: tout
            .iter()
            .map(|m| m.texte.as_str())
            .collect::<Vec<_>>()
            .join(tr().commun.separateur),
        erreur,
        depuis: Instant::now(),
    });
    (message, doit_se_voir)
}

/// Une capture rangée, et ce qu'il faut pour la montrer.
struct Rangee {
    entree: Entree,
    ecran: capture::Ecran,
    voisins: Vec<[f64; 4]>,
    avertissements: Vec<String>,
    /// Le filigrane de son image visible.
    tampon: Tampon,
}

/// Les écrans figés, et ce qu'il faut pour ranger la zone qu'on y choisira.
pub struct Preparation {
    pub ecrans: Vec<EcranFige>,
    /// L'indice, dans `ecrans`, de l'écran où était le pointeur au moment du raccourci : sa
    /// fenêtre de sélection prend le clavier et montre la barre des modes (issue #23).
    pub ecran_du_pointeur: usize,
    pub fenetres: Vec<Fenetre>,
    pub quand: Horodatage,
    pub date: String,
    pub avertissements: Vec<String>,
    /// L'image est assemblée : elle n'est à aucun endroit de l'écran.
    montage: bool,
}

impl Preparation {
    /// Seul le montage devient une origine. Les extraits ne doivent pas hériter du titre
    /// de la fenêtre couvrant la même position sur le bureau ni de ses pixels.
    fn detacher_montage(&mut self, indice: usize, image: ImageRvba) -> RectPx {
        let mut fige = self.ecrans.swap_remove(indice);
        fige.image = Arc::new(image);
        fige.fenetres.clear();
        let zone = toute_l_image(&fige);
        self.ecrans = vec![fige];
        self.ecran_du_pointeur = 0;
        self.fenetres.clear();
        self.montage = true;
        zone
    }
}

/// L'instant, pour nommer la capture (ADR 0011) et dater sa provenance.
pub(crate) fn instant(maintenant: &DateTime<Local>) -> (Horodatage, String) {
    let quand = Horodatage::new(
        maintenant.year().clamp(1, 9999) as u16,
        maintenant.month() as u8,
        maintenant.day() as u8,
        maintenant.hour() as u8,
        maintenant.minute() as u8,
        maintenant.second() as u8,
    )
    .expect("une date de l'horloge est une date");
    (
        quand,
        maintenant.to_rfc3339_opts(SecondsFormat::Secs, false),
    )
}

/// Vérifie l'autorisation, puis fige les écrans.
///
/// Les gardes de la capture sans autorisation : rien n'est capturé si le système ne
/// l'accorde pas ; et des images toutes unies — ce que macOS rend parfois à sa place, sans
/// erreur — sont refusées. Dans les deux cas, rien n'entre dans la bibliothèque.
pub fn preparer(capteur: &dyn Capteur, maintenant: DateTime<Local>) -> Result<Preparation, String> {
    let autorisation = capteur.autorisation();
    if !autorisation.accordee {
        return Err(autorisation.detail);
    }
    // Le pointeur, au moment du raccourci : la capture prend un peu de temps, et la main a
    // pu bouger pendant.
    let pointeur = capteur.pointeur();
    let fenetres = capteur.fenetres();
    let prises = capteur.capturer_tout()?;
    let mut ecrans = Vec::new();
    let mut avertissements = Vec::new();
    let mut echecs = Vec::new();
    for prise in prises {
        let nom = prise.ecran.nom.clone();
        avertissements.extend(
            prise
                .avertissements
                .iter()
                .map(|a| textes::deux_points(&nom, a)),
        );
        match prise.image {
            Ok(image) => ecrans.push(EcranFige::new(prise.ecran, image, &fenetres)),
            Err(e) => echecs.push(textes::deux_points(&nom, e)),
        }
    }
    if ecrans.is_empty() {
        return Err((tr().accueil.aucun_ecran_capture)(
            &echecs.join(tr().commun.separateur),
        ));
    }
    if capteur.refuse_parfois_sans_le_dire() && ecrans.iter().all(|e| est_unie(&e.image)) {
        return Err((tr().accueil.images_unies)(
            &capteur.nom(),
            &autorisation.detail,
        ));
    }
    avertissements.extend(echecs.into_iter().map(|e| (tr().accueil.non_capture)(&e)));
    // Parmi les écrans capturés : celui du pointeur a pu échouer, le plus proche le remplace.
    let ecran_du_pointeur = pointeur
        .and_then(|p| {
            let cadres: Vec<_> = ecrans.iter().map(|e| e.ecran.cadre).collect();
            ecran_sous(p, &cadres)
        })
        .unwrap_or(0);
    let (quand, date) = instant(&maintenant);
    Ok(Preparation {
        ecrans,
        ecran_du_pointeur,
        fenetres,
        quand,
        date,
        avertissements,
        montage: false,
    })
}

/// Découpe la zone choisie sur l'écran `indice`, relève sa provenance, et la range — son
/// image visible avec le filigrane `tampon` (ADR 0020).
///
/// `choisie` : le rang, dans [`Preparation::fenetres`], de la fenêtre qu'on a prise en mode
/// fenêtre. C'est elle qui fait la provenance ; d'une zone tracée, c'est la fenêtre qu'elle
/// montre le plus. `habillage` pose sur le document le cadre de chaque capture (issue #42),
/// et détoure une fenêtre prise (issue #41), les deux composés par [`cadres::composer`].
pub fn ranger_la_zone(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
    habillage: &Habillage,
    bibliotheque: &Bibliotheque,
    tampon: &Tampon,
) -> Result<Entree, String> {
    let (image, provenance, cadre) =
        decouper_la_zone(preparation, indice, zone, choisie, habillage)?;
    let entree =
        bibliotheque.ranger_encadree(&image, preparation.quand, provenance, tampon, cadre)?;
    // Illisible, son document le dira à qui l'ouvre ; la zone sera seulement à refaire.
    if let Ok(texte) = std::fs::read_to_string(&entree.document)
        && let Ok(document) = Document::lire(&texte)
    {
        retenir_la_zone(preparation, indice, zone, choisie, &document);
    }
    Ok(entree)
}

/// Retient d'où vient cette capture, pour la reprendre au même endroit tant que vit
/// l'application. Un montage ne vient d'aucun endroit de l'écran.
fn retenir_la_zone(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
    document: &Document,
) {
    if let Some(d) = zone_de_la_prise(preparation, indice, zone, choisie) {
        d.retenir(&document.origine);
    }
}

/// Où reprendre cette prise : sa place sur son écran, ou la fenêtre `choisie`, qui se suit par son
/// titre. `None` si rien ne la désigne.
fn zone_de_la_prise(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
) -> Option<DerniereZone> {
    if preparation.montage {
        return None;
    }
    let mut reference = DerniereZone::de(preparation.ecrans.get(indice)?, zone);
    if let Some(rang) = choisie {
        let f = preparation.fenetres.get(rang)?;
        reference.fenetre = Some(f.application.clone().zip(f.titre.clone())?);
    }
    Some(reference)
}

/// Comme [`ranger_la_zone`], sans rien ranger : la capture faite pour le presse-papiers
/// seulement (issue #73), en mémoire — la même image, la même provenance, le même cadre.
pub fn prendre_la_zone(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
    habillage: &Habillage,
) -> Result<Volante, String> {
    let (image, provenance, cadre) =
        decouper_la_zone(preparation, indice, zone, choisie, habillage)?;
    let volante = Volante::nouvelle(&image, preparation.quand, provenance, cadre)?;
    retenir_la_zone(preparation, indice, zone, choisie, &volante.document);
    Ok(volante)
}

fn prise_a_comparer(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    fenetre: Option<usize>,
    configuration: &configuration::Partage,
) -> Result<crate::actualisation::Prise, String> {
    let v = prendre_la_zone(
        preparation,
        indice,
        zone,
        fenetre,
        &configuration.habillage(),
    )?;
    let zone = zone_de_la_prise(preparation, indice, zone, fenetre);
    Ok(crate::actualisation::Prise::de(v, zone))
}

/// La fenêtre dont vient `zone`, prise sur `fige` : celle qu'on a `choisie`, sinon celle que
/// la zone montre le plus.
fn fenetre_de_la_zone<'a>(
    preparation: &'a Preparation,
    fige: &EcranFige,
    zone: RectPx,
    choisie: Option<usize>,
) -> Option<&'a Fenetre> {
    match choisie {
        Some(rang) => preparation.fenetres.get(rang),
        None => fige.ecran.cadre.and_then(|cadre| {
            let taille = [fige.image.largeur(), fige.image.hauteur()];
            fenetre_montree(
                zone_dans_le_repere(zone, taille, cadre),
                &preparation.fenetres,
            )
        }),
    }
}

fn provenance_de(preparation: &Preparation, fenetre: Option<&Fenetre>) -> Provenance {
    Provenance {
        date: preparation.date.clone(),
        application: fenetre.and_then(|f| f.application.clone()),
        fenetre: fenetre.and_then(|f| f.titre.clone()),
    }
}

/// Le détourage de la fenêtre `prise`, si `habillage` le demande et qu'elle tient dans son
/// écran (issue #41). `echelle` : les pixels de l'image par point.
fn ce_qui_detoure(
    fige: &EcranFige,
    prise: Option<&Fenetre>,
    habillage: &Habillage,
    echelle: f32,
) -> Option<ccraft_coeur::Cadre> {
    let (fenetre, ecran) = (prise?, fige.ecran.cadre?);
    (habillage.detourer && fenetre_a_detourer(fenetre.cadre, ecran))
        .then(|| cadres::de_fenetre(plateforme::rayon_des_fenetres(), echelle))
}

/// La découpe de la zone choisie sur l'écran `indice`, sa provenance, et de quoi tirer de son
/// document le cadre que `habillage` lui pose : ce qu'une capture rangée et une capture faite
/// pour le presse-papiers ont en commun.
fn decouper_la_zone<'a>(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
    habillage: &'a Habillage,
) -> Result<
    (
        ImageRvba,
        Provenance,
        impl FnOnce(&ccraft_coeur::Document) -> Option<ccraft_coeur::Cadre> + 'a,
    ),
    String,
> {
    let fige = preparation
        .ecrans
        .get(indice)
        .ok_or(tr().accueil.ecran_inconnu)?;
    let image = rogner(&fige.image, zone)?;
    let fenetre = fenetre_de_la_zone(preparation, fige, zone, choisie);
    let provenance = provenance_de(preparation, fenetre);
    let echelle = cadres::echelle_de_la_capture(image.densite());
    let detouree = ce_qui_detoure(fige, choisie.and(fenetre), habillage, echelle);
    let d_office = habillage.cadre.as_ref();
    let cadre = move |document: &ccraft_coeur::Document| {
        let d_office = d_office.and_then(|r| r.cadre(echelle, cadres::graine(document)));
        cadres::composer(d_office, detouree)
    };
    Ok((image, provenance, cadre))
}

enum Etat {
    Accueil,
    Defilement(Box<crate::defilement::Session>),
    /// Tout est caché ; l'icône de la barre des menus reste.
    Repos,
    Selection {
        preparation: Preparation,
        /// Ce que montre chaque fenêtre de sélection.
        fenetres: Vec<Arc<Mutex<EcranFige>>>,
        /// Le mode, partagé entre les écrans, et la décision qu'on attend.
        commun: Partage,
        passes: u32,
        /// Ce que le système a fait de chaque fenêtre de sélection qu'on pose au-dessus de
        /// tout : on y revient à chaque passe jusqu'à ce qu'elles le soient toutes.
        poses: Vec<Pose>,
        /// Depuis quand elles le sont : voir [`TENUE_DU_CLAVIER`].
        toutes_posees: Option<Instant>,
        depuis_l_accueil: bool,
        /// Ce qui suivra la capture.
        suite: Suite,
    },
    /// La capture s'annote sur l'écran figé, là où on l'a prise (ADR 0060).
    SurLEcran(Box<sur_l_ecran::Annotation>),
    /// Une région de l'écran s'enregistre (issue #317).
    Enregistrement(Box<crate::enregistrement::commandes::Poste>),
}

/// Le système a-t-il refusé toutes les fenêtres de la sélection ? eframe n'en dit rien ; mais une
/// fenêtre qui existe a toujours une densité.
fn aucune_ouverte(ctx: &egui::Context, fenetres: &[Arc<Mutex<EcranFige>>]) -> bool {
    ctx.input(|i| {
        fenetres.iter().all(|f| {
            i.raw
                .viewports
                .get(&verrou(f).identifiant())
                .is_none_or(|v| v.native_pixels_per_point.is_none())
        })
    })
}

impl Etat {
    /// L'écran figé est montré, ou l'écran s'enregistre : rien d'autre ne doit paraître, ni une
    /// autre capture partir.
    fn ecran_fige(&self) -> bool {
        matches!(
            self,
            Etat::Selection { .. }
                | Etat::SurLEcran(_)
                | Etat::Defilement(_)
                | Etat::Enregistrement(_)
        )
    }

    /// Vrai si une capture défilante perdrait ses vues à ce qu'on demande : elle pose sa
    /// question.
    fn defilement_retient(&mut self, vers: Sortie) -> bool {
        let Etat::Defilement(d) = self else {
            return false;
        };
        d.retenir(vers)
    }

    /// L'accueil prendrait la place d'une capture défilante, et ses vues avec elle : ce qu'il
    /// avait à dire se lit dans son panneau. Rend faux s'il peut se montrer.
    fn dire_au_defilement(&mut self, message: &mut Option<Message>) -> bool {
        let Etat::Defilement(d) = self else {
            return false;
        };
        if !d.a_perdre() {
            return false;
        }
        if let Some(message) = message.take() {
            d.relayer(message.texte);
        }
        true
    }
}

/// Le panneau de la capture défilante, en points.
const PANNEAU_DU_DEFILEMENT: [f64; 2] = [475., 560.];

/// L'éditeur, partagé avec sa fenêtre.
struct Editeur {
    appli: Appli,
    ouvert: bool,
    /// « Quitter » attend que l'éditeur ait fermé — après avoir demandé d'enregistrer.
    quitter: bool,
    /// On a répondu « Annuler » à cette question : on ne quitte plus.
    renonce: bool,
    /// L'image visible que l'éditeur vient de réécrire.
    reecrite: Option<PathBuf>,
    /// Un atelier de l'éditeur vient d'écrire le registre : la bibliothèque, peut-être ouverte à
    /// côté, se relit.
    registre: bool,
    /// Le tiroir de l'éditeur demande la fenêtre de la bibliothèque (issue #15).
    bibliotheque: bool,
}

/// La bibliothèque, partagée avec sa fenêtre (issue #10).
struct Rayons {
    gestionnaire: Gestionnaire,
    ouvert: bool,
    /// « Quitter » attend qu'elle ait fermé — après avoir dit ce qui se perdrait.
    quitter: bool,
    /// On a répondu « Continuer » : on ne quitte plus.
    renonce: bool,
}

/// Les réglages, partagés avec leur fenêtre (issue #21).
struct Reglages {
    fenetre: FenetreDesReglages,
    ouvert: bool,
}

/// Dessine les réglages dans leur fenêtre ; réveille la chaîne quand elle se ferme.
fn dessiner_les_reglages(ui: &mut egui::Ui, partage: &Mutex<Reglages>) {
    let mut reglages = verrou(partage);
    if !reglages.ouvert {
        return;
    }
    if !reglages.fenetre.afficher(ui) {
        reglages.ouvert = false;
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }
}

/// Dessine la bibliothèque dans sa fenêtre ; réveille la chaîne quand elle se ferme ou lui
/// demande quelque chose.
fn dessiner_la_bibliotheque(ui: &mut egui::Ui, partage: &Mutex<Rayons>) {
    let mut rayons = verrou(partage);
    if !rayons.ouvert {
        return;
    }
    let rester = rayons.gestionnaire.afficher(ui);
    if !rester {
        rayons.ouvert = false;
    } else if rayons.quitter && !rayons.gestionnaire.attend_une_reponse() {
        // « Continuer », ou une version qui ne s'est pas écrite : on ne quitte plus.
        rayons.quitter = false;
        rayons.renonce = true;
    }
    if !rester || rayons.renonce || rayons.gestionnaire.attend_la_chaine() {
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }
}

/// La bibliothèque ouverte tient-elle un travail que quitter perdrait ? Elle pose alors sa
/// question, comme à la fermeture de sa fenêtre, et « Quitter » attend la réponse.
fn la_bibliotheque_retient(partage: &Mutex<Rayons>) -> bool {
    let mut rayons = verrou(partage);
    rayons.quitter = rayons.ouvert && rayons.gestionnaire.retient_la_fermeture();
    rayons.renonce = false;
    rayons.quitter
}

/// Dessine l'éditeur dans sa fenêtre, et note ce que la chaîne doit en savoir.
fn dessiner_l_editeur(ui: &mut egui::Ui, partage: &Mutex<Editeur>) {
    let mut editeur = verrou(partage);
    if !editeur.ouvert {
        return;
    }
    let ecritures = crate::catalogue::toutes_les_ecritures();
    let rester = editeur.appli.afficher(ui);
    let mut reveiller = false;
    if ecritures != crate::catalogue::toutes_les_ecritures() {
        editeur.registre = true;
        reveiller = true;
    }
    if let Some(visible) = editeur.appli.visible_reecrite() {
        editeur.reecrite = Some(visible);
        reveiller = true;
    }
    if editeur.appli.bibliotheque_demandee() {
        editeur.bibliotheque = true;
        reveiller = true;
    }
    if !rester {
        editeur.ouvert = false;
        reveiller = true;
    } else if editeur.quitter && !editeur.appli.attend_une_reponse() {
        // La question d'enregistrer a été posée par « Quitter », et la réponse n'a fermé
        // ni l'éditeur ni l'application : c'était « Annuler », ou l'enregistrement a échoué.
        editeur.quitter = false;
        editeur.renonce = true;
        reveiller = true;
    }
    if reveiller {
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }
}

/// Ce que fera la réponse à un dialogue de fichiers sans fenêtre (A-23).
enum SuiteDuDialogue {
    /// *Épingler un fichier…*
    Epingler,
    /// *Enregistrer sous…*, sur une carte de la pile.
    EnregistrerSous(Box<pile::EnregistrerSous>),
}

pub struct Chaine {
    capteur: Box<dyn Capteur>,
    bibliotheque: Result<Bibliotheque, String>,
    raccourcis: Raccourcis,
    /// La configuration dont les préréglages ont été enregistrés : une autre les fait
    /// accorder.
    generation_des_raccourcis: Option<u64>,
    /// L'application qui avait la main au moment du raccourci : on la lui rend quand la
    /// capture ne montre rien (macOS).
    appli_d_avant: Option<plateforme::AppliDAvant>,
    barre: Result<BarreDesMenus, String>,
    /// Les dernières captures que montre le menu de l'icône, et quand elles ont été lues.
    recentes: Vec<Recente>,
    /// Les projets de la bibliothèque, lus avec les dernières captures (issue #68).
    projets: Vec<String>,
    recentes_lues: Option<Instant>,
    /// Combien la bibliothèque a de captures, et les aperçus des dernières : pour l'accueil.
    nombre_de_captures: usize,
    apercus: Option<Apercus>,
    etat: Etat,
    message: Option<Message>,
    /// Les vignettes posées (issue #40).
    pile: Pile,
    /// La pile a été montrée à la passe d'avant : cachée le temps d'une capture, ses fenêtres
    /// reviennent neuves.
    pile_montree: bool,
    /// Les images épinglées (issue #36).
    epingles: Epingles,
    /// Les dialogues de fichiers ouverts sans fenêtre.
    dialogues: Vec<Dialogue<SuiteDuDialogue>>,
    /// Ce que le menu de l'icône et l'accueil en disent.
    etat_des_epingles: epingle::Etat,
    editeur: Option<Arc<Mutex<Editeur>>>,
    /// La fenêtre de la bibliothèque, quand elle est ouverte.
    rayons: Option<Arc<Mutex<Rayons>>>,
    focaliser_la_bibliotheque: u32,
    /// La fenêtre des réglages, quand elle est ouverte.
    reglages: Option<Arc<Mutex<Reglages>>>,
    focaliser_les_reglages: u32,
    /// Le filigrane, et le reste de ce qui se règle : partagé avec chaque fenêtre.
    configuration: configuration::Partage,
    /// Les passes pendant lesquelles on donne encore le clavier à l'éditeur : sa fenêtre
    /// n'existe qu'à la passe qui suit celle qui l'a montrée, et un `Focus` envoyé avant
    /// se perd.
    focaliser_l_editeur: u32,
    capture_differee: Option<(Instant, bool, Suite)>,
    /// « Quitter » a été demandé : on attend que l'éditeur ait répondu.
    quitter: bool,
    sortie_permise: bool,
    /// La mise à jour (ADR 0026) : son veilleur, et le dernier état suivi, dont un
    /// changement redessine l'accueil.
    mise_a_jour: MiseAJour,
    menu_de_mise_a_jour: Option<mise_a_jour::Etat>,
    /// « Relancer » a été demandé : on quitte comme « Quitter », puis la nouvelle version
    /// démarre.
    relancer: bool,
    /// La hauteur ajoutée à l'accueil dessiné par egui pour ses lignes de plus.
    hauteur_en_plus: f32,
    /// Là où le système ne suit pas egui, la taille donnée à la fenêtre de l'accueil.
    suivi_de_l_accueil: plateforme::Suivi,
    /// Où tenir l'accueil devenu le panneau du défilement, à côté de la zone tracée.
    a_cote: Option<[f64; 2]>,
    /// La dernière zone capturée, que `L` repose dans la sélection (issue #59). Elle vit le
    /// temps de l'application, comme la contrainte qui suit.
    derniere_zone: Option<DerniereZone>,
    /// Ce que reprend la prise demandée depuis l'éditeur ou la bibliothèque.
    reprise: Reprise,
    /// Le temps que la fenêtre d'où on la demande laisse la place.
    ecart: Duration,
    /// Le rapport ou la taille fixés dans la barre de la sélection, repris d'une sélection
    /// à l'autre.
    contrainte: Contrainte,
    /// La cadence, la largeur et le son choisis dans cette barre, repris de même (issue #317).
    preferences_d_enregistrement: crate::enregistrement::Preferences,
    /// Le texte des captures, lu en tâche de fond (issue #63, ADR 0048) : `None` sans
    /// bibliothèque.
    lecture_du_texte: Option<LectureDeFond>,
    /// Les textes écrits que la bibliothèque a déjà relus, et quand elle l'a fait.
    textes_relus: (u64, Option<Instant>),
}

/// Aucun raccourci d'egui ne ferme de fenêtre (issue #65). Par défaut, `Ctrl+Q` ferme celle
/// qui a le clavier, sous Windows et Linux : ce n'est pas un geste de Windows, Q touche A, Z
/// et S en AZERTY, et un document déjà enregistré quittait l'éditeur sans rien demander. Une
/// fenêtre se ferme par sa case ou `Alt+F4` ; l'application se quitte depuis le menu de son
/// icône, ou en fermant l'accueil sous Linux.
///
/// Sous macOS, ⌘Q n'arrive pas jusqu'à egui : le menu de l'application, que pose winit, le
/// prend d'abord, et son *Quit* termine l'application (`terminate:`).
fn sans_raccourci_pour_quitter(ctx: &egui::Context) {
    ctx.options_mut(|o| o.quit_shortcuts.clear());
}

/// La partie d'un écran que la barre et le dock laissent libre, en points d'egui : là où une
/// épingle se centre.
fn zone_en_points(ecran: &capture::Ecran) -> Option<egui::Rect> {
    ecran.zone_utile.or(ecran.cadre).map(|[x, y, l, h]| {
        let unite = ecran.unite_par_point.max(0.1);
        let [x, y] = plateforme::vers_points([x, y], unite as f32);
        egui::Rect::from_min_size(
            egui::pos2(x, y),
            egui::vec2((l / unite) as f32, (h / unite) as f32),
        )
    })
}

impl Chaine {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        factice: bool,
        a_ouvrir: Option<PathBuf>,
        densite: Result<(), String>,
        configuration: configuration::Partage,
    ) -> Chaine {
        let ctx = &cc.egui_ctx;
        apparence::installer(ctx);
        sans_raccourci_pour_quitter(ctx);
        plateforme::dans_le_dock(false);
        plateforme::au_premier_plan();
        let regles = plateforme::preparer_les_fenetres();
        let raccourcis = Raccourcis::installer(ctx);
        // Le menu se refait d'après l'état à la première passe.
        let barre = BarreDesMenus::installer(
            ctx,
            raccourci::etiquette(),
            menu_de_l_icone::elements(&EtatDuMenu::default()),
        );
        let reveil = ctx.clone();
        let mise_a_jour = MiseAJour::demarrer(configuration.clone(), move || {
            reveil.request_repaint_of(ViewportId::ROOT);
            reveil.request_repaint_of(FenetreDesReglages::identifiant());
        });
        let mut chaine = Chaine {
            capteur: capture::du_systeme(factice),
            bibliotheque: Bibliotheque::du_systeme(),
            raccourcis,
            generation_des_raccourcis: None,
            appli_d_avant: None,
            barre,
            recentes: Vec::new(),
            projets: Vec::new(),
            recentes_lues: None,
            nombre_de_captures: 0,
            apercus: None,
            etat: Etat::Accueil,
            message: None,
            pile: Pile::default(),
            pile_montree: false,
            epingles: Epingles::default(),
            dialogues: Vec::new(),
            etat_des_epingles: epingle::Etat::default(),
            editeur: None,
            rayons: None,
            focaliser_la_bibliotheque: 0,
            reglages: None,
            focaliser_les_reglages: 0,
            configuration,
            focaliser_l_editeur: 0,
            capture_differee: None,
            quitter: false,
            sortie_permise: false,
            mise_a_jour,
            menu_de_mise_a_jour: None,
            relancer: false,
            hauteur_en_plus: 0.0,
            suivi_de_l_accueil: plateforme::Suivi::default(),
            a_cote: None,
            derniere_zone: None,
            reprise: Reprise::default(),
            ecart: Duration::ZERO,
            contrainte: Contrainte::Libre,
            preferences_d_enregistrement: Default::default(),
            lecture_du_texte: None,
            textes_relus: (0, None),
        };
        chaine.lecture_du_texte = chaine
            .bibliotheque
            .as_ref()
            .ok()
            .map(|b| lancer_la_lecture_du_texte(ctx, b.racine(), &chaine.configuration));
        if let Ok(b) = &chaine.bibliotheque {
            let b = b.clone();
            // Hors du fil de l'interface : le dossier a une entrée par capture.
            std::thread::spawn(move || crate::enregistrement::balayer(&b));
        }
        if let Err(e) = densite {
            chaine.signaler((tr().accueil.densite_refusee)(&e));
        }
        if let Err(e) = regles {
            chaine.signaler(e);
        }

        if let Some(m) = crate::incident::message_de_l_accueil() {
            chaine.signaler(m);
        }

        if let Some(chemin) = a_ouvrir {
            chaine.ouvrir_l_editeur(ctx, Some(&chemin));
        }
        chaine
    }

    fn signaler(&mut self, texte: impl Into<String>) {
        self.message = Some(Message::signaler(texte));
    }

    /// Pourquoi l'icône ne se voit pas, si elle ne se voit pas. Se relit à chaque fois : sous
    /// Linux, la barre du bureau peut arriver après nous, ou redémarrer (issue #240).
    fn sans_icone(&self) -> Option<&str> {
        match &self.barre {
            Ok(barre) if barre.presente() => None,
            Ok(_) => Some(tr().menu.sans_zone_de_notification),
            Err(e) => Some(e),
        }
    }

    /// Sans icône dans la barre des menus — sous Linux, quand la barre du bureau n'a pas de zone
    /// de notification —, rien ne se cache : l'accueil reste, et c'est en le fermant qu'on
    /// quitte.
    fn en_tache_de_fond(&self) -> bool {
        self.sans_icone().is_none()
    }

    // --- La fenêtre principale ------------------------------------------------------------

    fn racine(ctx: &egui::Context, commande: ViewportCommand) {
        ctx.send_viewport_cmd_to(ViewportId::ROOT, commande);
    }

    /// Montre la fenêtre principale, ou la cache. Wayland ne cache pas une fenêtre : c'est
    /// Hyprland qui le fait (ADR 0057).
    fn montrer_la_racine(ctx: &egui::Context, oui: bool) {
        if !plateforme::montrer_l_accueil(oui) {
            Chaine::racine(ctx, ViewportCommand::Visible(oui));
        }
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    fn redimensionner_l_accueil(&self, ctx: &egui::Context) {
        let taille = self.taille_de_l_accueil();
        // Sous Wayland, « pas redimensionnable » fige pour de bon la taille de l'ouverture.
        if cfg!(target_os = "linux") {
            Chaine::racine(ctx, ViewportCommand::MinInnerSize(taille));
            Chaine::racine(ctx, ViewportCommand::MaxInnerSize(taille));
        }
        Chaine::racine(ctx, ViewportCommand::InnerSize(taille));
    }

    fn montrer_l_accueil(&mut self, ctx: &egui::Context) {
        // Il passerait sous l'écran figé, et la session, avec ce qu'on y annote, se fermerait.
        if self.dire_a_l_annotation(ctx) {
            return;
        }
        if self.etat.dire_au_defilement(&mut self.message) {
            self.ramener_le_defilement(ctx);
            return;
        }
        // Il entrerait dans l'image. Ce qu'il avait à dire attend la fin de l'enregistrement.
        if matches!(self.etat, Etat::Enregistrement(_)) {
            return;
        }
        self.etat = Etat::Accueil;
        Chaine::racine(ctx, ViewportCommand::WindowLevel(WindowLevel::Normal));
        Chaine::racine(ctx, ViewportCommand::Decorations(true));
        self.redimensionner_l_accueil(ctx);
        Chaine::montrer_la_racine(ctx, true);
        plateforme::ne_plus_tenir_l_accueil_devant();
        Chaine::racine(ctx, ViewportCommand::Focus);
        plateforme::au_premier_plan();
        ctx.request_repaint();
    }

    /// Le panneau de la capture défilante passe devant : il a quelque chose à dire.
    fn ramener_le_defilement(&mut self, ctx: &egui::Context) {
        Chaine::montrer_la_racine(ctx, true);
        Chaine::racine(ctx, ViewportCommand::Focus);
        plateforme::au_premier_plan();
    }

    /// Vrai si une capture défilante retient ce qu'on demande. Redemandé pendant que sa
    /// question est à l'écran, elle est abandonnée.
    fn defilement_retient(&mut self, ctx: &egui::Context, vers: Sortie) -> bool {
        if self.etat.defilement_retient(vers) {
            self.ramener_le_defilement(ctx);
            return true;
        }
        if matches!(&self.etat, Etat::Defilement(d) if d.vers().is_some()) {
            self.etat = Etat::Repos;
            Chaine::racine(ctx, ViewportCommand::WindowLevel(WindowLevel::Normal));
            if vers == Sortie::Quitter {
                // L'éditeur peut encore retenir : le panneau vide ne reste pas à l'écran.
                self.au_repos(ctx);
            }
        }
        false
    }

    fn au_repos(&mut self, ctx: &egui::Context) {
        // Un résultat arrivé en retard ne pose pas la question d'une capture défilante, et n'y
        // répond pas : seul un geste le fait.
        if matches!(self.etat, Etat::SurLEcran(_) | Etat::Enregistrement(_))
            || matches!(&self.etat, Etat::Defilement(d) if d.a_perdre())
        {
            return;
        }
        let efface = plateforme::fenetres_en_mosaique() && self.fenetre_ouverte();
        if !self.en_tache_de_fond() && !efface {
            self.montrer_l_accueil(ctx);
            return;
        }
        self.etat = Etat::Repos;
        Chaine::montrer_la_racine(ctx, false);
    }

    /// Une grande fenêtre s'ouvre : l'accueil s'efface là où il la couvrirait toujours.
    fn laisser_la_place(&mut self, ctx: &egui::Context) {
        if plateforme::fenetres_en_mosaique() && matches!(self.etat, Etat::Accueil) {
            self.au_repos(ctx);
        }
    }

    /// Une grande fenêtre s'est fermée. Sans icône dans la barre des menus, l'accueil revient,
    /// comme après la dernière carte — sinon plus rien ne se voit de l'application.
    fn revenir_a_l_accueil(&mut self, ctx: &egui::Context) {
        if !self.quitter
            && self.pile.est_vide()
            && !self.fenetre_ouverte()
            && matches!(self.etat, Etat::Repos)
        {
            self.au_repos(ctx);
        }
    }

    // --- La pile des vignettes (issue #40) ------------------------------------------------

    /// Donne à chaque carte sa place dans la pile, en glissant si le système ne demande pas
    /// de réduire les animations ; une nouvelle entre du bord de son côté.
    fn disposer_la_pile(&mut self, ctx: &egui::Context) {
        let anime = apparence::duree(carte::ENTREE) > 0.0;
        self.pile
            .disposer(self.configuration.vignette().cote, anime);
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    /// Montre la pile pour cette passe, sauf le temps d'une capture : elle entrerait dans
    /// l'image (Windows ne l'en exclut pas), et sous les fenêtres de sélection.
    fn montrer_la_pile(&mut self, ctx: &egui::Context) {
        let montree =
            !self.pile.est_vide() && self.capture_differee.is_none() && !self.etat.ecran_fige();
        if montree && !self.pile_montree {
            self.pile.reparaitre();
        }
        self.pile_montree = montree;
        if montree && self.pile.montrer(ctx, &self.configuration) {
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Ce que les cartes ont demandé depuis la dernière passe : copier au clavier, annoter,
    /// fermer — l'une, la plus récente, toutes —, ce qu'un glisser a déposé, et enregistrer
    /// sous un nom choisi.
    fn suivre_la_pile(&mut self, ctx: &egui::Context) {
        self.pile.recevoir(ctx, &self.configuration);
        let mut suite = self.pile.suivre(self.configuration.vignette());
        let enregistrer = suite.enregistrer.take();
        if let Some(carte) = suite.copier {
            let mut vignette = verrou(&carte);
            vignette.copier(ctx, &self.configuration);
            ctx.request_repaint_of(vignette.identifiant());
        }
        match suite.annoter {
            Some(pile::AAnnoter::Document(document)) => self.ouvrir_l_editeur(ctx, Some(&document)),
            Some(pile::AAnnoter::Volante(volante)) => {
                self.ouvrir_l_editeur(ctx, None);
                if let Some(editeur) = &self.editeur {
                    verrou(editeur).appli.ouvrir_la_volante(volante);
                }
            }
            None => {}
        }
        if let Some(carte) = &suite.ranger {
            self.ranger_la_volante(ctx, carte);
        }
        if let Some(fichier) = &suite.lire {
            self.lire_l_enregistrement(ctx, fichier);
        }
        for carte in &suite.epingler {
            suite.changee |= self.epingler_la_carte(ctx, carte);
        }
        if suite.changee {
            if !self.pile.est_vide() {
                self.disposer_la_pile(ctx);
            } else if matches!(self.etat, Etat::Repos) {
                // La dernière carte fermée : sans icône dans la barre des menus, l'accueil
                // revient, comme après la vignette seule — et propose de la rouvrir.
                self.au_repos(ctx);
            }
        }
        // La carte du presse-papiers la plus pressée se fermera : une passe à ce moment-là.
        if let Some(echeance) = self.pile.echeance(self.configuration.vignette()) {
            ctx.request_repaint_after(echeance);
        }
        if let Some(carte) = enregistrer
            && let Some(dialogue) = pile::enregistrer_sous(&carte, ctx, &self.configuration)
        {
            self.demander(
                ctx,
                dialogue.avec(|suite| SuiteDuDialogue::EnregistrerSous(Box::new(suite))),
            );
        }
    }

    // --- Les dialogues sans fenêtre (A-23) --------------------------------------------------

    /// Ouvre un dialogue de fichiers qui n'appartient à aucune fenêtre.
    fn demander(&mut self, ctx: &egui::Context, dialogue: Dialogue<SuiteDuDialogue>) {
        self.dialogues.push(dialogue);
        self.suivre_les_dialogues(ctx);
    }

    /// Fait ce que permettent les réponses arrivées.
    fn suivre_les_dialogues(&mut self, ctx: &egui::Context) {
        for dialogue in std::mem::take(&mut self.dialogues) {
            let mut dialogue = Some(dialogue);
            match dialogues::suivre(&mut dialogue, ctx, Place::Seul) {
                None => self.dialogues.extend(dialogue),
                Some((SuiteDuDialogue::Epingler, None)) => {}
                Some((SuiteDuDialogue::Epingler, Some(chemin))) => {
                    self.epingler(ctx, plateforme::DuPressePapiers::Fichier(chemin));
                }
                Some((SuiteDuDialogue::EnregistrerSous(suite), choisi)) => {
                    if let Some(echec) =
                        self.pile
                            .enregistrer_en(ctx, &self.configuration, *suite, choisi)
                    {
                        self.signaler(echec);
                        self.montrer_l_accueil(ctx);
                    }
                }
            }
        }
    }

    /// Rouvre la carte fermée en dernier (issue #60), depuis le menu de l'icône ou l'accueil.
    /// Son écran se vérifie d'abord ; ce qui l'empêche de revenir se dit à l'accueil.
    fn rouvrir_la_vignette(&mut self, ctx: &egui::Context) {
        let ecrans = self.capteur.cadres_des_ecrans();
        match self
            .pile
            .rouvrir(ctx, &self.configuration, ecrans.as_deref())
        {
            None => {}
            Some(Ok(())) => {
                self.disposer_la_pile(ctx);
                plateforme::au_premier_plan();
            }
            Some(Err(e)) => {
                self.signaler((tr().vignette.ne_se_rouvre_pas)(&e));
                self.montrer_l_accueil(ctx);
            }
        }
    }

    fn racine_visible(&self) -> bool {
        matches!(self.etat, Etat::Accueil)
    }

    // --- Les images épinglées (issue #36) -------------------------------------------------

    /// La densité de l'écran de la fenêtre principale : celle qu'on prête à une image qui ne
    /// dit pas la sienne.
    fn densite_de_l_ecran(ctx: &egui::Context) -> f32 {
        ctx.input(|i| i.viewport().native_pixels_per_point)
            .unwrap_or(1.0)
    }

    fn poser_l_epingle(&mut self, ctx: &egui::Context, epingle: Epingle) {
        self.epingles.poser(epingle);
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    /// Épingle la capture d'une carte, au milieu de l'écran de sa carte : l'image que rend
    /// son document, comme la vignette la montrait. L'épingle remplace la carte ; refusée,
    /// elle la laisse, qui dit pourquoi et d'où l'éditeur s'ouvre. Rend vrai si la pile a
    /// changé.
    fn epingler_la_carte(&mut self, ctx: &egui::Context, carte: &pile::Carte) -> bool {
        let Some((entree, ecran)) = verrou(carte).a_epingler() else {
            return false;
        };
        let epingle = Epingle::controlee(
            ctx,
            AEpingler::Capture(&entree),
            &self.configuration,
            Chaine::densite_de_l_ecran(ctx),
            zone_en_points(&ecran),
            None,
        );
        match epingle {
            Ok(epingle) => {
                self.poser_l_epingle(ctx, epingle);
                self.pile.epinglee(carte)
            }
            Err(e) => {
                let mut vignette = verrou(carte);
                vignette.signaler((tr().epingle.ne_s_epingle_pas)(&e));
                ctx.request_repaint_of(vignette.identifiant());
                false
            }
        }
    }

    /// Épingle un fichier, ou ce que porte le presse-papiers : le système la place, et
    /// l'écran de la fenêtre principale la borne.
    fn epingler(&mut self, ctx: &egui::Context, depuis: plateforme::DuPressePapiers) {
        let depuis = match &depuis {
            plateforme::DuPressePapiers::Fichier(chemin) => AEpingler::Fichier(chemin),
            plateforme::DuPressePapiers::Image(image) => AEpingler::Image(image),
        };
        let epingle = Epingle::controlee(
            ctx,
            depuis,
            &self.configuration,
            Chaine::densite_de_l_ecran(ctx),
            None,
            ctx.input(|i| i.viewport().monitor_size),
        );
        match epingle {
            Ok(epingle) => self.poser_l_epingle(ctx, epingle),
            Err(e) => {
                self.signaler((tr().epingle.ne_s_epingle_pas)(&e));
                self.montrer_l_accueil(ctx);
            }
        }
    }

    /// *Épingler un fichier…* : une image PNG, ou un document.
    fn epingler_un_fichier(&mut self, ctx: &egui::Context) {
        let demande = Demande::ouvrir(
            tr().epingle.epingler_un_fichier,
            tr().epingle.image_ou_document,
            &["png", "json"],
        );
        self.demander(ctx, Dialogue::nouveau(demande, SuiteDuDialogue::Epingler));
    }

    fn epingler_le_presse_papiers(&mut self, ctx: &egui::Context) {
        match plateforme::lire_le_presse_papiers() {
            Ok(depuis) => self.epingler(ctx, depuis),
            Err(e) => {
                self.signaler((tr().epingle.ne_s_epingle_pas)(&e));
                self.montrer_l_accueil(ctx);
            }
        }
    }

    /// Les choix faits dans le menu du système d'une épingle, ou d'une carte de la pile
    /// (issue #60) : chacun revient à sa fenêtre par son identifiant.
    fn suivre_les_menus_contextuels(&mut self, ctx: &egui::Context) {
        for choix in plateforme::choix_des_menus() {
            if let Some((numero, action)) = epingle::depuis_le_menu(&choix) {
                self.epingles.agir(ctx, &self.configuration, numero, action);
            } else if let Some((numero, action)) = pile::depuis_le_menu(&choix) {
                self.pile.agir(ctx, &self.configuration, numero, action);
            } else {
                continue;
            }
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Ce que les épingles ont demandé : en fermer une, les masquer, en annoter une. Le menu
    /// de l'icône et l'accueil disent ce qui a changé.
    fn suivre_les_epingles(&mut self, ctx: &egui::Context) {
        if let Some(document) = self.epingles.suivre() {
            self.ouvrir_l_editeur(ctx, Some(&document));
        }
        let etat = self.epingles.etat();
        if etat != self.etat_des_epingles {
            self.etat_des_epingles = etat;
            if matches!(self.etat, Etat::Accueil) {
                ctx.request_repaint();
            }
        }
    }

    /// Montre les épingles pour cette passe — cachées le temps d'une capture, comme la pile.
    fn montrer_les_epingles(&mut self, ctx: &egui::Context) {
        let visibles = self.capture_differee.is_none() && !self.etat.ecran_fige();
        if self.epingles.montrer(ctx, &self.configuration, visibles) {
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    // --- La capture -------------------------------------------------------------------------

    /// Une capture ordinaire : ce que les réglages disent de chaque capture.
    fn demander_une_capture(&mut self, ctx: &egui::Context) {
        let suite = Suite::ordinaire(self.configuration.apres_capture());
        self.demander_la_capture(ctx, suite, false);
    }

    /// `depuis_le_menu` : le choix vient du menu de l'icône, qui doit avoir disparu avant que
    /// les écrans soient figés.
    fn demander_la_capture(&mut self, ctx: &egui::Context, suite: Suite, depuis_le_menu: bool) {
        if let Etat::Defilement(d) = &mut self.etat {
            d.suspendre();
            ctx.request_repaint();
            return;
        }
        if self.arreter_l_enregistrement(ctx) {
            return;
        }
        if self.etat.ecran_fige()
            || self
                .capture_differee
                .is_some_and(|(_, _, s)| s.cible.comparaison().is_some())
        {
            return;
        }
        let suite = suite.proteger(&self.configuration.profils());
        // Une capture déjà demandée garde d'où elle l'a été ; le geste le plus récent dit ce
        // qui la suivra.
        let depuis_l_accueil = match self.capture_differee {
            Some((_, depuis, _)) => depuis,
            None => {
                // Avant que la sélection ne prenne la main : le menu de l'icône ne la prend
                // pas, le raccourci non plus.
                self.appli_d_avant = plateforme::appli_au_premier_plan();
                matches!(self.etat, Etat::Accueil)
            }
        };
        // L'accueil, la pile et les épingles disparaissent avant que les écrans soient figés,
        // et le menu de l'icône aussi.
        let a_cacher = self.racine_visible() || !self.pile.est_vide() || self.epingles.a_l_ecran();
        let attente = attente_avant_de_figer(a_cacher, depuis_le_menu).max(self.ecart);
        if a_cacher {
            Chaine::montrer_la_racine(ctx, false);
        }
        if attente.is_zero() {
            self.capturer(ctx, depuis_l_accueil, suite);
        } else {
            self.etat = Etat::Repos;
            self.capture_differee = Some((Instant::now() + attente, depuis_l_accueil, suite));
            ctx.request_repaint_after(attente);
        }
    }

    fn capturer(&mut self, ctx: &egui::Context, depuis_l_accueil: bool, suite: Suite) {
        let suite = suite.proteger(&self.configuration.profils());
        // Les fenêtres de travail et les épingles sont maintenant cachées.
        // Une prise ciblée ne bascule jamais sur le moniteur en cas de refus.
        let cible = match suite.cible {
            Cible::Comparer => self
                .editeur
                .as_ref()
                .and_then(|e| verrou(e).appli.recette.as_mut()?.cible_demandee.take()),
            Cible::ComparerBibliotheque => self.rayons.as_ref().and_then(|r| {
                verrou(r)
                    .gestionnaire
                    .recette
                    .as_mut()?
                    .cible_demandee
                    .take()
            }),
            _ => None,
        };
        if let Some(cible) = cible {
            let prise = crate::recette::prendre(cible);
            self.rendre_la_comparaison(ctx, suite, Some(prise));
            return;
        }
        let mode = match suite.cible {
            Cible::Selection(mode) => mode,
            Cible::Comparer | Cible::ComparerBibliotheque => Mode::Zone,
            Cible::EcranEntier => {
                // Sans sélection : l'écran du pointeur, tout entier, se range aussitôt.
                match preparer(self.capteur.as_ref(), Local::now()) {
                    Ok(mut preparation) => {
                        let (indice, zone) = ecran_entier(&preparation);
                        if suite.confidentielle() || self.configuration.profils().controle_requis()
                        {
                            if let Err(e) = plateforme::preparer_la_selection(
                                preparation.ecrans.iter().map(|f| &f.ecran),
                                indice,
                            ) {
                                preparation.avertissements.push(e);
                            }
                            plateforme::au_premier_plan();
                            self.annoter_sur_l_ecran(
                                ctx,
                                preparation,
                                None,
                                indice,
                                zone,
                                None,
                                suite,
                                depuis_l_accueil,
                            );
                            return;
                        }
                        self.ranger(
                            ctx,
                            preparation,
                            indice,
                            zone,
                            None,
                            suite,
                            depuis_l_accueil,
                        );
                    }
                    Err(e) => {
                        self.signaler(e);
                        self.montrer_l_accueil(ctx);
                    }
                }
                return;
            }
        };
        match preparer(self.capteur.as_ref(), Local::now()) {
            Ok(mut preparation) => {
                if suite.cible.comparaison().is_some()
                    && let Some((indice, zone, fenetre)) =
                        self.reprise.zone.take().and_then(|z| {
                            z.retrouver_prise(&preparation.ecrans, &preparation.fenetres)
                        })
                {
                    let prise =
                        prise_a_comparer(&preparation, indice, zone, fenetre, &self.configuration);
                    self.rendre_la_comparaison(ctx, suite, Some(prise));
                    return;
                }
                let ecrans = preparation.ecrans.iter().map(|fige| &fige.ecran);
                let du_pointeur = preparation.ecran_du_pointeur;
                if let Err(e) = plateforme::preparer_la_selection(ecrans, du_pointeur) {
                    preparation.avertissements.push(e);
                }
                let fenetres: Vec<_> = preparation
                    .ecrans
                    .iter()
                    .map(|fige| Arc::new(Mutex::new(fige.clone())))
                    .collect();
                let poses = vec![Pose::Attendue; fenetres.len()];
                let commun = selection::partage(&preparation.ecrans, preparation.ecran_du_pointeur);
                {
                    let mut c = verrou(&commun);
                    // Le mode du préréglage ; les lettres de la sélection en changent toujours.
                    c.mode = mode;
                    let mut profils = self.configuration.profils();
                    if let Some(i) = suite.profil {
                        profils.actif = i;
                    }
                    c.regler_multizone(
                        profils.controle_requis(),
                        self.configuration.tampon(SortieDeLImage::Enregistrement),
                    );
                    if suite.cible == Cible::Comparer
                        && let Some(editeur) = &self.editeur
                        && let Some(a) = &verrou(editeur).appli.montage
                    {
                        c.retour_montage(a.collecte());
                    }
                    // Ce que la sélection d'avant avait fixé, et sa zone, que `L` repose.
                    c.contrainte = self.contrainte;
                    c.enregistrement = self.preferences_d_enregistrement;
                    c.enregistrement_refuse = suite.confidentielle() || profils.confidentiel();
                    c.derniere = self
                        .derniere_zone
                        .as_ref()
                        .and_then(|d| d.retrouver(&preparation.ecrans));
                    if suite.cible.comparaison().is_some() {
                        c.taille_visee = self.reprise.taille;
                    }
                }
                self.etat = Etat::Selection {
                    preparation,
                    fenetres,
                    commun,
                    passes: 0,
                    poses,
                    toutes_posees: None,
                    depuis_l_accueil,
                    suite,
                };
                plateforme::au_premier_plan();
                Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
            }
            Err(e) => self.sans_selection(ctx, suite, e),
        }
    }

    /// La sélection n'a pas pu s'ouvrir, ou n'a rien donné. La fenêtre d'où l'on demandait la
    /// prise le dit, et revient ; sinon, c'est l'accueil.
    fn sans_selection(&mut self, ctx: &egui::Context, suite: Suite, erreur: impl Into<String>) {
        if suite.cible.comparaison().is_some() {
            self.rendre_la_comparaison(ctx, suite, Some(Err(erreur.into())));
            return;
        }
        self.signaler(erreur);
        self.montrer_l_accueil(ctx);
    }

    fn reprendre_pour_comparer(&mut self, ctx: &egui::Context, cible: Cible, reprise: Reprise) {
        let Some(id) = cible.comparaison() else {
            return;
        };
        if self.etat.ecran_fige() || self.capture_differee.is_some() {
            return;
        }
        self.reprise = reprise;
        self.ecart = plateforme::ecarter(ctx, id);
        self.demander_la_capture(
            ctx,
            Suite {
                cible,
                profil: None,
                actions: Actions::AUCUNE,
            },
            true,
        );
    }

    fn rendre_la_comparaison(
        &mut self,
        ctx: &egui::Context,
        suite: Suite,
        resultat: Option<Result<crate::actualisation::Prise, String>>,
    ) {
        self.etat = Etat::Repos;
        self.reprise = Reprise::default();
        self.ecart = Duration::ZERO;
        let Some(id) = suite.cible.comparaison() else {
            return;
        };
        let resultat = resultat.map(|r| {
            r.map(|mut p| {
                p.prive |= suite.confidentielle();
                p
            })
        });
        if suite.cible == Cible::ComparerBibliotheque {
            if let Some(r) = &self.rayons {
                let mut r = verrou(r);
                if let Some(a) = &mut r.gestionnaire.recette {
                    a.recevoir(resultat, &self.configuration, ctx);
                } else if let Some(a) = r.gestionnaire.actualisation() {
                    if let Some(prise) = resultat {
                        a.recevoir(prise, &self.configuration, ctx);
                    }
                } else if let Some(c) = r.gestionnaire.comparaison() {
                    if suite.confidentielle() {
                        c.proteger();
                    }
                    match resultat.map(|r| r.and_then(|p| p.comparer(&self.configuration))) {
                        Some(Ok(b)) => c.remplacer_apres(b),
                        Some(Err(e)) => c.signaler(e),
                        None => {}
                    }
                }
                self.focaliser_la_bibliotheque = 3;
            }
        } else if let Some(editeur) = &self.editeur {
            let mut e = verrou(editeur);
            if let Some(a) = &mut e.appli.recette {
                a.recevoir(resultat, &self.configuration, ctx);
            } else if let Some(a) = &mut e.appli.montage {
                a.recevoir(resultat, &self.configuration, ctx);
            } else if let Some(a) = &mut e.appli.actualisation {
                if let Some(prise) = resultat {
                    a.recevoir(prise, &self.configuration, ctx);
                }
            } else {
                match resultat.map(|r| r.and_then(|p| p.comparer(&self.configuration))) {
                    Some(Ok(b)) => e.appli.comparer_a(b),
                    Some(Err(erreur)) => e.appli.relayer(erreur, true),
                    None => {}
                }
                if suite.confidentielle() {
                    e.appli.proteger_la_comparaison();
                }
            }
            self.focaliser_l_editeur = 3;
        }
        plateforme::ramener(ctx, id);
        ctx.request_repaint_of(id);
        ctx.request_repaint();
    }

    fn selection(&mut self, ctx: &egui::Context) {
        let Etat::Selection {
            preparation,
            fenetres,
            commun,
            passes,
            poses,
            toutes_posees,
            suite,
            ..
        } = &mut self.etat
        else {
            return;
        };
        for (indice, fenetre) in fenetres.iter().enumerate() {
            selection::montrer(ctx, indice, fenetre, commun);
        }
        // Les fenêtres n'existent qu'après leur premier affichage : on les pose au-dessus de
        // tout jusqu'à ce que le système l'ait fait pour chacune, et on donne le clavier à
        // celle de l'écran du pointeur — pas à la première : sur plusieurs écrans, celui où
        // l'on veut capturer restait inerte (issue #23).
        *passes += 1;
        let mut a_poser = false;
        if *passes <= LIMITE_DE_POSE {
            for (fenetre, pose) in fenetres.iter().zip(poses.iter_mut()) {
                if *pose != Pose::Posee {
                    let (titre, cadre) = {
                        let f = verrou(fenetre);
                        (f.titre(), f.ecran.cadre)
                    };
                    *pose = plateforme::poser_au_dessus_de_tout(&titre, cadre);
                    a_poser |= *pose != Pose::Posee;
                }
            }
            if *passes == LIMITE_DE_POSE && aucune_ouverte(ctx, fenetres) {
                // Rien à l'écran où presser Échap : sans ceci, la sélection attendrait pour
                // toujours, et le raccourci avec elle (issue #85).
                plateforme::fermer_la_selection();
                let suite = *suite;
                self.sans_selection(ctx, suite, tr().accueil.selection_jamais_ouverte);
                return;
            }
            if a_poser && *passes == LIMITE_DE_POSE {
                // Un échec se voit : il sera dit avec la capture.
                for (fenetre, pose) in fenetres.iter().zip(poses.iter()) {
                    let nom = verrou(fenetre).ecran.nom.clone();
                    match pose {
                        Pose::Posee => {}
                        Pose::Attendue => {
                            preparation
                                .avertissements
                                .push((tr().accueil.selection_introuvable)(&nom))
                        }
                        Pose::Refusee(detail) => {
                            preparation
                                .avertissements
                                .push((tr().accueil.selection_sous_la_barre)(&nom, detail))
                        }
                    }
                }
            }
        }
        let mut au_clavier = false;
        if !a_poser {
            let depuis = *toutes_posees.get_or_insert_with(Instant::now);
            au_clavier = depuis.elapsed() < TENUE_DU_CLAVIER
                && fenetres
                    .get(preparation.ecran_du_pointeur)
                    .is_some_and(|f| plateforme::tenir_la_selection(&verrou(f).ecran));
        }
        if *passes <= 6 || au_clavier || (a_poser && *passes < LIMITE_DE_POSE) {
            // Fenêtre principale cachée, sa passe complète ne tourne que si on la demande,
            // ou qu'une fenêtre fille est visible — ce que les fenêtres de sélection ne sont
            // pas encore. Ensuite, c'est leur visibilité qui la fait tourner : la demander
            // à chaque passe relancerait une passe sans fin.
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            if *passes == 2
                && let Some(sous_le_pointeur) = fenetres.get(preparation.ecran_du_pointeur)
            {
                let identifiant = verrou(sous_le_pointeur).identifiant();
                ctx.send_viewport_cmd_to(identifiant, ViewportCommand::Focus);
            }
            ctx.request_repaint();
        }
        let (decision, contrainte, presse_papiers, preferences) = {
            let mut c = verrou(commun);
            (
                c.issue.take(),
                c.contrainte,
                c.presse_papiers,
                c.enregistrement,
            )
        };
        if let Some((indice, Action::Montage)) = decision {
            plateforme::fermer_la_selection();
            if suite.cible == Cible::Comparer
                && let Some(editeur) = &self.editeur
                && verrou(editeur)
                    .appli
                    .montage
                    .as_ref()
                    .is_some_and(|m| m.collecte())
            {
                // Seule la sélection est copiée. Le bureau figé et l'aplat
                // multizone restent dans la préparation, détruite au retour.
                let zones = verrou(commun).zones_montage();
                let prises = zones
                    .into_iter()
                    .map(|z| {
                        let mut p = prise_a_comparer(
                            preparation,
                            z.ecran,
                            z.rect,
                            None,
                            &self.configuration,
                        )?;
                        p.prive = suite.confidentielle();
                        Ok(p)
                    })
                    .collect();
                if let Some(a) = &mut verrou(editeur).appli.montage {
                    a.ajouter(prises);
                }
                let suite = *suite;
                self.rendre_la_comparaison(ctx, suite, None);
                return;
            }
            let Some(image) = verrou(commun).montage() else {
                let suite = *suite;
                self.sans_selection(ctx, suite, tr().multizone.erreur);
                return;
            };
            let zone = preparation.detacher_montage(indice, image);
            let mut prochaine = *suite;
            if prochaine.cible.comparaison().is_some() {
                let v =
                    prendre_la_zone(preparation, 0, zone, None, &self.configuration.habillage());
                self.rendre_la_comparaison(
                    ctx,
                    prochaine,
                    Some(v.map(|v| crate::actualisation::Prise::de(v, None))),
                );
                return;
            }
            prochaine.cible = Cible::Selection(Mode::Multizone);
            prochaine.actions.sur_l_ecran = false;
            prochaine.actions.copier = true;
            *suite = prochaine;
            self.choisir(ctx, 0, zone, None, presse_papiers);
            return;
        }
        if suite.cible.comparaison().is_some()
            && let Some((indice, action)) = decision
            && !matches!(action, Action::Rien)
        {
            let choix = match action {
                Action::Choisie(zone) | Action::Texte { zone, .. } => Some((zone, None)),
                Action::Fenetre { zone, rang } => Some((zone, Some(rang))),
                Action::Ecran => preparation
                    .ecrans
                    .get(indice)
                    .map(|f| (toute_l_image(f), None)),
                _ => None,
            };
            let resultat = choix.map(|(zone, fenetre)| {
                prise_a_comparer(preparation, indice, zone, fenetre, &self.configuration)
            });
            let suite = *suite;
            plateforme::fermer_la_selection();
            self.rendre_la_comparaison(ctx, suite, resultat);
            return;
        }
        if decision.is_some() {
            self.contrainte = contrainte;
            self.preferences_d_enregistrement = preferences;
        }
        self.derniere_zone =
            DerniereZone::apres(self.derniere_zone.take(), decision, &preparation.ecrans);
        let ecran = decision
            .and_then(|(indice, _)| preparation.ecrans.get(indice))
            .map(toute_l_image);
        // Une capture qu'on annote là où elle est garde l'écran figé.
        let choisie = matches!(
            decision,
            Some((
                _,
                Action::Choisie(_) | Action::Ecran | Action::Fenetre { .. }
            ))
        );
        let prive = suite.confidentielle()
            || (suite.profil.is_none() && self.configuration.profils().confidentiel());
        let texte_prive = prive && matches!(decision, Some((_, Action::Texte { .. })));
        let sur_place =
            texte_prive || (choisie && (prive || (!presse_papiers && suite.actions.sur_l_ecran)));
        if !sur_place && !matches!(decision, None | Some((_, Action::Rien))) {
            plateforme::fermer_la_selection();
        }
        match decision {
            Some((indice, Action::Mesures(zone))) => {
                let prise = prise_a_comparer(preparation, indice, zone, None, &self.configuration);
                self.etat = Etat::Repos;
                match prise {
                    Ok(mut p) => {
                        p.prive = prive;
                        self.ouvrir_l_editeur(ctx, None);
                        if let Some(e) = &self.editeur {
                            verrou(e).appli.ouvrir_mesures(p);
                        }
                        self.au_repos(ctx);
                    }
                    Err(e) => {
                        self.signaler(e);
                        self.montrer_l_accueil(ctx);
                    }
                }
            }
            Some((indice, Action::Defilement(zone))) => {
                let mut a_cote = None;
                let d = preparation.ecrans.get(indice).and_then(|f| {
                    let cadre = zone_dans_le_repere(
                        zone,
                        [f.image.largeur(), f.image.hauteur()],
                        f.ecran.cadre?,
                    );
                    let cible = capture::ciblee::pour_defilement(cadre)?;
                    a_cote = Some(cadre);
                    let mut provenance = provenance_de(preparation, None);
                    provenance.application = Some(cible.application.clone());
                    provenance.fenetre = Some(cible.titre.clone());
                    Some(crate::defilement::Session::nouvelle(
                        cible,
                        cadre,
                        preparation.quand,
                        provenance,
                        prive,
                    ))
                });
                if let Some(d) = d {
                    self.etat = Etat::Defilement(Box::new(d));
                    Chaine::racine(ctx, ViewportCommand::Decorations(true));
                    Chaine::racine(ctx, ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
                    if cfg!(target_os = "linux") {
                        Chaine::racine(ctx, ViewportCommand::MaxInnerSize(Vec2::new(1920., 1440.)));
                        Chaine::racine(ctx, ViewportCommand::MinInnerSize(Vec2::new(390., 360.)));
                    }
                    let [l, h] = PANNEAU_DU_DEFILEMENT;
                    let taille = Vec2::new(l as f32, h as f32);
                    Chaine::racine(ctx, ViewportCommand::InnerSize(taille));
                    self.suivi_de_l_accueil = Default::default();
                    self.a_cote = a_cote.and_then(|zone| {
                        plateforme::montrer_l_accueil_a_cote(zone, PANNEAU_DU_DEFILEMENT)
                    });
                    Chaine::montrer_la_racine(ctx, true);
                    ctx.request_repaint();
                } else {
                    self.signaler(tr().defilement.cible);
                    self.montrer_l_accueil(ctx);
                }
            }
            Some((indice, Action::Choisie(zone))) => {
                self.choisir(ctx, indice, zone, None, presse_papiers)
            }
            Some((indice, Action::Ecran)) => {
                if let Some(zone) = ecran {
                    self.choisir(ctx, indice, zone, None, presse_papiers);
                }
            }
            Some((indice, Action::Fenetre { zone, rang })) => {
                self.choisir(ctx, indice, zone, Some(rang), presse_papiers)
            }
            Some((
                indice,
                Action::Texte {
                    zone,
                    sur_une_ligne,
                },
            )) => {
                if prive {
                    self.choisir(ctx, indice, zone, None, false)
                } else {
                    self.lire(ctx, indice, zone, sur_une_ligne)
                }
            }
            Some((_, Action::Couleur(couleur))) => self.copier_la_couleur(ctx, couleur),
            Some((indice, Action::Enregistrer { zone, format })) => {
                self.enregistrer(ctx, indice, zone, format)
            }
            Some((_, Action::Annulee)) => {
                let depuis_l_accueil = matches!(
                    self.etat,
                    Etat::Selection {
                        depuis_l_accueil: true,
                        ..
                    }
                );
                // Les fenêtres de sélection se ferment à la fin de cette passe, faute
                // d'y avoir été montrées.
                if depuis_l_accueil {
                    self.montrer_l_accueil(ctx);
                } else {
                    self.au_repos(ctx);
                }
            }
            Some((_, Action::Rien | Action::Montage)) | None => {}
        }
    }

    /// Seule une sélection validée active le profil du préréglage.
    fn activer_le_profil(&mut self, rang: Option<usize>) -> Result<(), String> {
        let Some(rang) = rang else {
            return Ok(());
        };
        let mut profils = self.configuration.profils();
        profils.actif = rang;
        self.configuration
            .enregistrer_les_profils(&profils)
            .map_err(|raison| (tr().profils.echec)(&raison))
    }

    /// La zone est choisie : elle se range, ou, `presse_papiers` — ⌃ ou Ctrl tenue —, va au
    /// presse-papiers seulement (issue #73).
    fn choisir(
        &mut self,
        ctx: &egui::Context,
        indice: usize,
        zone: RectPx,
        fenetre: Option<usize>,
        presse_papiers: bool,
    ) {
        let Etat::Selection {
            preparation,
            fenetres,
            depuis_l_accueil,
            suite,
            ..
        } = std::mem::replace(&mut self.etat, Etat::Repos)
        else {
            return;
        };
        // Les fenêtres de sélection se ferment à la fin de cette passe, faute d'y avoir été
        // montrées ; les images des écrans partent avec elles.
        let suite = suite.proteger(&self.configuration.profils());
        if let Err(e) = self.activer_le_profil(suite.profil) {
            plateforme::fermer_la_selection();
            self.signaler(e);
            self.montrer_l_accueil(ctx);
            return;
        }
        // Un profil protégé revoit le montage en mémoire. Reprendre le plein écran
        // pour l’annotation sur place réintroduirait des données exclues.
        if suite.cible == Cible::Selection(Mode::Multizone)
            && (suite.confidentielle() || self.configuration.profils().controle_requis())
        {
            match prendre_la_zone(
                &preparation,
                indice,
                zone,
                None,
                &self.configuration.habillage(),
            ) {
                Ok(v) => {
                    let mut prise = crate::actualisation::Prise::de(v, None);
                    prise.prive = suite.confidentielle();
                    self.ouvrir_l_editeur(ctx, None);
                    if let Some(e) = &self.editeur {
                        verrou(e).appli.ouvrir_prise_en_memoire(prise);
                    }
                    self.au_repos(ctx);
                }
                Err(e) => {
                    self.signaler(e);
                    self.montrer_l_accueil(ctx);
                }
            }
            return;
        }
        if presse_papiers && !suite.confidentielle() {
            self.pour_le_presse_papiers(ctx, preparation, indice, zone, fenetre);
            return;
        }
        // Sur l'écran figé (ADR 0060) : la fenêtre de cet écran reste, et c'est elle qui montre
        // la session.
        if suite.actions.sur_l_ecran {
            let fond = fenetres.get(indice).and_then(|f| verrou(f).texture());
            self.annoter_sur_l_ecran(
                ctx,
                preparation,
                fond,
                indice,
                zone,
                fenetre,
                suite,
                depuis_l_accueil,
            );
            return;
        }
        self.ranger(
            ctx,
            preparation,
            indice,
            zone,
            fenetre,
            suite,
            depuis_l_accueil,
        );
    }

    /// Range la zone choisie sur l'écran `indice` — par la sélection, ou l'écran entier —,
    /// puis fait ce qui suit la capture.
    #[allow(clippy::too_many_arguments)]
    fn ranger(
        &mut self,
        ctx: &egui::Context,
        preparation: Preparation,
        indice: usize,
        zone: RectPx,
        fenetre: Option<usize>,
        suite: Suite,
        depuis_l_accueil: bool,
    ) {
        if suite.confidentielle() || self.configuration.profils().controle_requis() {
            self.signaler(tr().partage.impossible);
            self.montrer_l_accueil(ctx);
            return;
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let rangee = match &self.bibliotheque {
            // Dans le projet en cours (ADR 0045).
            Ok(bibliotheque) => ranger_la_zone(
                &preparation,
                indice,
                zone,
                fenetre,
                &self.configuration.habillage(),
                &bibliotheque.dans_le_projet(self.configuration.projet().as_deref()),
                &tampon,
            ),
            Err(e) => Err(e.clone()),
        };
        match rangee {
            Ok(entree) => {
                let ecran = preparation.ecrans[indice].ecran.clone();
                let voisins = preparation
                    .ecrans
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != indice)
                    .filter_map(|(_, fige)| fige.ecran.cadre)
                    .collect();
                let rangee = Rangee {
                    entree,
                    ecran,
                    voisins,
                    avertissements: preparation.avertissements,
                    tampon,
                };
                self.apres_la_capture(ctx, rangee, suite, depuis_l_accueil);
            }
            Err(e) => {
                self.signaler((tr().accueil.capture_non_rangee)(&e));
                self.montrer_l_accueil(ctx);
            }
        }
    }

    /// La capture faite pour le presse-papiers seulement (issue #73, ADR 0053) : rien ne se
    /// range. Son image se copie, et sa carte paraît — quels que soient les réglages et le
    /// préréglage : c'est elle qui offre d'annoter, le temps réglé, ou de ranger. Le clavier
    /// revient à l'application d'avant : on y colle aussitôt.
    fn pour_le_presse_papiers(
        &mut self,
        ctx: &egui::Context,
        preparation: Preparation,
        indice: usize,
        zone: RectPx,
        fenetre: Option<usize>,
    ) {
        self.message = None;
        let configuration = self.configuration.clone();
        let vignette = prendre_la_zone(
            &preparation,
            indice,
            zone,
            fenetre,
            &configuration.habillage(),
        )
        .and_then(|volante| {
            let ecran = preparation.ecrans[indice].ecran.clone();
            let voisins = preparation
                .ecrans
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != indice)
                .filter_map(|(_, fige)| fige.ecran.cadre)
                .collect();
            Vignette::volante(ctx, volante, ecran, voisins, &configuration)
        });
        match vignette {
            Ok(vignette) => {
                let carte = self.pile.poser(vignette);
                let mut vignette = verrou(&carte);
                // Copiée, la carte le dit en peu de mots — elle est étroite, et « pas
                // enregistrée » est ce qui compte. Un échec, ou un filigrane qu'on ne sait pas
                // lire, se dit tel quel, et qu'elle n'est pas rangée.
                let copie = vignette.copie(ctx, &configuration);
                let a_dire = if copie.erreur {
                    vec![copie, Message::dire(tr().vignette.pas_enregistree)]
                } else {
                    vec![Message::dire(tr().vignette.copiee_seulement)]
                };
                vignette.message = ce_qui_se_dit(&preparation.avertissements, a_dire).0;
                vignette.armer();
                drop(vignette);
                self.disposer_la_pile(ctx);
                plateforme::rendre_la_main(self.appli_d_avant.take());
            }
            Err(e) => {
                self.signaler((tr().accueil.capture_non_copiee)(&e));
                self.montrer_l_accueil(ctx);
            }
        }
    }

    /// Range dans la bibliothèque — le projet en cours — la capture faite pour le
    /// presse-papiers que porte `carte` (issue #73). La carte devient une carte ordinaire, et
    /// le dit ; un échec se lit sur elle, et elle reste.
    fn ranger_la_volante(&mut self, ctx: &egui::Context, carte: &pile::Carte) {
        let Some(volante) = verrou(carte).la_volante().cloned() else {
            return;
        };
        let rangee = match &self.bibliotheque {
            Ok(bibliotheque) => volante.ranger_controlee(
                &bibliotheque.dans_le_projet(self.configuration.projet().as_deref()),
                &self.configuration,
            ),
            Err(e) => Err(e.clone()),
        };
        let mut vignette = verrou(carte);
        match rangee {
            Ok((entree, tampon)) => {
                let bibliotheque = self.bibliotheque.as_ref().ok();
                let sans_effet = bibliotheque.and_then(|b| b.regles_sans_effet(&entree));
                let nom = entree
                    .visible
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                vignette.rangee(entree);
                // Son image se relit de la bibliothèque : le glisser y prend son fichier.
                let relue = vignette.relire(ctx, &self.configuration);
                let texte = configuration::avec_note(
                    tr().vignette.rangee,
                    &tampon,
                    &(tr().commun.deux_points)("", &nom),
                );
                vignette.message = Some(match relue {
                    Err(e) => Message::signaler((tr().accueil.vignette_ne_relit_pas)(&e)),
                    Ok(()) => match sans_effet {
                        // Un tampon refusé se dit toujours, même quand des règles se contredisent.
                        Some(regles) if tampon.alerte() => {
                            Message::signaler(format!("{texte}\n{regles}"))
                        }
                        Some(regles) => Message::signaler(regles),
                        None if tampon.alerte() => Message::signaler(texte),
                        None => Message::dire(texte),
                    },
                });
                ctx.request_repaint_of(vignette.identifiant());
                drop(vignette);
                // Elle entre dans la bibliothèque comme une capture rangée.
                self.reveiller_la_lecture_du_texte();
                self.relire_la_bibliotheque();
                self.relire_le_tiroir();
                self.relire_les_recentes(true);
                self.accorder_le_menu();
                self.disposer_la_pile(ctx);
            }
            Err(e) => {
                vignette.signaler((tr().vignette.impossible_d_enregistrer)(&e));
                ctx.request_repaint_of(vignette.identifiant());
            }
        }
    }

    /// Ce qui suit une capture rangée : ses actions, dans l'ordre — la vignette, la copie,
    /// l'éditeur. Ce que la capture a à dire se lit sur sa carte ; sans carte, à l'accueil
    /// ([`ou_dire`]) : rien ne se perd faute de vignette. Une capture qui ne montre rien rend
    /// la main à l'application d'avant.
    fn apres_la_capture(
        &mut self,
        ctx: &egui::Context,
        rangee: Rangee,
        suite: Suite,
        depuis_l_accueil: bool,
    ) {
        // Son texte se lit tout de suite, avant ceux des anciennes (issue #63).
        self.reveiller_la_lecture_du_texte();
        self.relire_la_bibliotheque();
        self.relire_le_tiroir();
        // Le menu de l'icône la montre aussitôt : sans carte ni éditeur, il pourrait ne plus
        // y avoir de passe avant qu'on l'ouvre.
        self.relire_les_recentes(true);
        self.accorder_le_menu();
        self.message = None;
        let configuration = self.configuration.clone();
        let Rangee {
            entree,
            ecran,
            voisins,
            mut avertissements,
            tampon,
        } = rangee;
        if let Ok(b) = &self.bibliotheque {
            avertissements.extend(b.regles_sans_effet(&entree));
        }
        let mut a_dire: Vec<Message> = Vec::new();
        let carte = if suite.actions.vignette {
            match Vignette::new(ctx, entree.clone(), ecran, voisins, &configuration) {
                Ok(vignette) => Some(self.pile.poser(vignette)),
                Err(e) => {
                    a_dire.push(Message::signaler((tr().accueil.vignette_ne_relit_pas)(&e)));
                    None
                }
            }
        } else {
            None
        };
        if suite.actions.copier {
            let copie = match &carte {
                Some(carte) => verrou(carte).copie(ctx, &configuration),
                None => copier_l_entree(ctx, &entree, &configuration),
            };
            a_dire.push(copie);
        } else if tampon.alerte() {
            a_dire.push(Message::signaler(configuration::avec_note(
                tr().accueil.rangee,
                &tampon,
                "",
            )));
        }
        let (message, doit_se_voir) = ce_qui_se_dit(&avertissements, a_dire);
        if suite.actions.annoter {
            self.ouvrir_l_editeur(ctx, Some(&entree.document));
        }
        match ou_dire(
            carte.is_some(),
            suite.actions.annoter,
            doit_se_voir,
            depuis_l_accueil,
        ) {
            Ou::Carte => {
                if let Some(carte) = &carte {
                    verrou(carte).message = message;
                }
                self.disposer_la_pile(ctx);
                plateforme::au_premier_plan();
            }
            Ou::Accueil => {
                self.message =
                    Some(message.unwrap_or_else(|| Message::dire(tr().accueil.rangee_seulement)));
                self.montrer_l_accueil(ctx);
            }
            Ou::Nulle if suite.actions.annoter => {}
            Ou::Nulle => {
                // Rien ne s'est montré : la main revient à l'application d'avant, où l'on
                // collera ce qui vient d'être copié.
                self.au_repos(ctx);
                plateforme::rendre_la_main(self.appli_d_avant.take());
            }
        }
    }

    /// Lit la zone choisie en mode *Texte* (issue #35) : rien ne se range, la carte paraît
    /// tout de suite et attend la lecture, qui se fait dans un fil.
    fn lire(&mut self, ctx: &egui::Context, indice: usize, zone: RectPx, sur_une_ligne: bool) {
        let Etat::Selection { preparation, .. } = std::mem::replace(&mut self.etat, Etat::Repos)
        else {
            return;
        };
        let decoupee = preparation
            .ecrans
            .get(indice)
            .ok_or_else(|| tr().accueil.ecran_inconnu.to_owned())
            .and_then(|fige| Ok((fige.ecran.clone(), rogner(&fige.image, zone)?)));
        let (ecran, image) = match decoupee {
            Ok(decoupee) => decoupee,
            Err(e) => {
                self.signaler(e);
                self.montrer_l_accueil(ctx);
                return;
            }
        };
        let voisins = preparation
            .ecrans
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != indice)
            .filter_map(|(_, fige)| fige.ecran.cadre)
            .collect();
        let reveil = ctx.clone();
        let attente = lecture::lancer(
            image,
            self.configuration.configuration().texte_reconnu.langue,
            move || reveil.request_repaint_of(ViewportId::ROOT),
        );
        self.message = None;
        self.pile
            .poser(Vignette::de_lecture(ecran, voisins, attente, sur_une_ligne));
        self.disposer_la_pile(ctx);
        plateforme::au_premier_plan();
    }

    /// Copie la couleur sous le pointeur (issue #66) : rien ne se capture, rien ne se range.
    /// Comme une capture qui ne fait que copier, sans carte : la main revient à l'application
    /// d'avant, où on la collera ; l'accueil ne se montre que pour une sélection lancée de
    /// lui, ou pour ce qui doit se voir — un presse-papiers qui refuse, un écran manquant.
    fn copier_la_couleur(&mut self, ctx: &egui::Context, couleur: Couleur) {
        let Etat::Selection {
            preparation,
            depuis_l_accueil,
            ..
        } = std::mem::replace(&mut self.etat, Etat::Repos)
        else {
            return;
        };
        let texte = couleur.to_string();
        let copie = match plateforme::copier_texte(ctx, &texte) {
            Ok(()) => Message::dire((tr().accueil.couleur_copiee)(&texte)),
            Err(e) => Message::signaler(e),
        };
        let (message, doit_se_voir) = ce_qui_se_dit(&preparation.avertissements, vec![copie]);
        self.message = None;
        // Les fenêtres de sélection se ferment à la fin de cette passe, faute d'y avoir été
        // montrées.
        match ou_dire(false, false, doit_se_voir, depuis_l_accueil) {
            Ou::Accueil => {
                self.message = message;
                self.montrer_l_accueil(ctx);
            }
            Ou::Carte | Ou::Nulle => {
                self.au_repos(ctx);
                plateforme::rendre_la_main(self.appli_d_avant.take());
            }
        }
    }

    // --- L'éditeur ------------------------------------------------------------------------

    fn ouvrir_l_editeur(&mut self, ctx: &egui::Context, chemin: Option<&Path>) {
        match (&self.editeur, chemin) {
            (Some(editeur), Some(chemin)) => verrou(editeur).appli.ouvrir_fichier(chemin),
            (Some(_), None) => {}
            (None, chemin) => {
                let racine = self
                    .bibliotheque
                    .as_ref()
                    .map(|b| b.racine().to_path_buf())
                    .map_err(Clone::clone);
                self.editeur = Some(Arc::new(Mutex::new(Editeur {
                    appli: Appli::new(
                        ctx,
                        chemin.map(Path::to_path_buf),
                        racine,
                        self.configuration.clone(),
                    ),
                    ouvert: true,
                    quitter: false,
                    renonce: false,
                    reecrite: None,
                    registre: false,
                    bibliotheque: false,
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_l_editeur = 3;
        self.laisser_la_place(ctx);
        ctx.request_repaint_of(Appli::identifiant());
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    /// Montre l'éditeur pour cette passe : la fenêtre principale doit le faire à chacune de
    /// ses passes, sans quoi eframe ferme sa fenêtre.
    fn montrer_l_editeur(&mut self, ctx: &egui::Context) {
        let Some(editeur) = &self.editeur else {
            self.focaliser_l_editeur = 0;
            return;
        };
        let editeur = Arc::clone(editeur);
        ctx.show_viewport_deferred(Appli::identifiant(), Appli::fenetre(), move |ui, _| {
            dessiner_l_editeur(ui, &editeur);
        });
        if self.focaliser_l_editeur > 0 {
            self.focaliser_l_editeur -= 1;
            ctx.send_viewport_cmd_to(Appli::identifiant(), ViewportCommand::Focus);
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Ce que l'éditeur a fait depuis la dernière fois : fermé, renoncé à quitter,
    /// réécrit l'image de la vignette, demandé la fenêtre de la bibliothèque.
    fn suivre_l_editeur(&mut self, ctx: &egui::Context) {
        let Some(partage) = &self.editeur else {
            return;
        };
        let (ouvert, renonce, reecrite, registre, bibliotheque, comparer) = {
            let mut editeur = verrou(partage);
            (
                editeur.ouvert,
                std::mem::take(&mut editeur.renonce),
                editeur.reecrite.take(),
                std::mem::take(&mut editeur.registre),
                std::mem::take(&mut editeur.bibliotheque),
                editeur.appli.demande_de_prise(),
            )
        };
        if ouvert && let Some(zone) = comparer {
            self.reprendre_pour_comparer(ctx, Cible::Comparer, zone);
        }
        if bibliotheque {
            self.ouvrir_la_bibliotheque(ctx);
        }
        if !ouvert {
            // Sa fenêtre se ferme à la prochaine passe complète, faute d'y être montrée.
            self.editeur = None;
            plateforme::dans_le_dock(self.fenetre_ouverte());
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
            // Une capture qui n'ouvrait que l'éditeur ne laisse pas de carte (issue #34).
            self.revenir_a_l_accueil(ctx);
        }
        if renonce {
            // Une relance à laquelle on renonce ne reste pas en attente : le « Quitter »
            // suivant quitterait, et relancerait sans qu'on l'ait demandé.
            self.quitter = false;
            self.relancer = false;
        }
        // Le tiroir de l'éditeur s'est relu de lui-même : c'est l'éditeur qui a écrit.
        if registre && reecrite.is_none() {
            self.relire_la_bibliotheque();
        }
        if reecrite.is_some() {
            self.relire_la_bibliotheque();
            // Un assemblage a pu remplacer l'original : son texte ne vaut plus, et se relit.
            self.reveiller_la_lecture_du_texte();
        }
        // La carte relue est celle du document enregistré, où qu'elle soit dans la pile.
        if let Some(carte) = reecrite.and_then(|visible| self.pile.relue(&visible)) {
            let relue = verrou(&carte).relire(ctx, &self.configuration);
            match relue {
                // Un cadre posé dans l'éditeur change la taille de l'image, donc de la carte.
                Ok(()) => self.disposer_la_pile(ctx),
                Err(e) => verrou(&carte).signaler((tr().accueil.vignette_ne_relit_pas)(&e)),
            }
        }
    }

    // --- Le menu et la sortie ---------------------------------------------------------------

    fn action_du_menu(&mut self, ctx: &egui::Context, action: ActionDuMenu) {
        match action {
            ActionDuMenu::Capturer(_) | ActionDuMenu::Prereglage(_) => {
                match suite_du_menu(&action, &self.configuration.configuration()) {
                    Some(suite) => self.demander_la_capture(ctx, suite, true),
                    None => {
                        self.signaler(tr().menu.prereglage_disparu);
                        self.montrer_l_accueil(ctx);
                    }
                }
            }
            ActionDuMenu::ArreterLEnregistrement => {
                self.arreter_l_enregistrement(ctx);
            }
            ActionDuMenu::Copier(visible) => self.copier_une_recente(ctx, &visible),
            ActionDuMenu::Projet(projet) => self.choisir_le_projet(ctx, projet),
            ActionDuMenu::NouveauProjet => {
                self.ouvrir_la_bibliotheque(ctx);
                if let Some(rayons) = &self.rayons {
                    verrou(rayons).gestionnaire.nommer_un_projet();
                }
            }
            ActionDuMenu::RouvrirLaVignette => self.rouvrir_la_vignette(ctx),
            ActionDuMenu::Bibliotheque => self.ouvrir_la_bibliotheque(ctx),
            ActionDuMenu::Editeur => self.ouvrir_l_editeur(ctx, None),
            ActionDuMenu::Reglages => self.ouvrir_les_reglages(ctx),
            ActionDuMenu::Accueil => {
                self.raccourcis.reessayer();
                if !self.defilement_retient(ctx, Sortie::Accueil) {
                    self.montrer_l_accueil(ctx);
                }
            }
            ActionDuMenu::Quitter => {
                // Une relance qui attendait encore une réponse n'est plus demandée.
                self.relancer = false;
                self.quitter(ctx)
            }
            ActionDuMenu::MiseAJour => match self.mise_a_jour.etat() {
                mise_a_jour::Etat::Installee(_) => self.mise_a_jour.demander_la_relance(),
                // L'accueil montre où en est l'installation.
                _ => {
                    self.mise_a_jour.installer();
                    let mut dit = Some(Message::dire(tr().defilement.mise_a_jour));
                    if self.etat.dire_au_defilement(&mut dit) {
                        self.ramener_le_defilement(ctx);
                    } else {
                        self.montrer_l_accueil(ctx);
                    }
                }
            },
            ActionDuMenu::EpinglerUnFichier => self.epingler_un_fichier(ctx),
            ActionDuMenu::EpinglerLePressePapiers => self.epingler_le_presse_papiers(ctx),
            ActionDuMenu::MasquerLesEpingles => {
                let masquees = self.epingles.etat().masquees;
                self.epingles.masquer(!masquees);
                Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
            }
            ActionDuMenu::DeverrouillerLesEpingles => {
                self.epingles.deverrouiller();
                Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
            }
        }
    }

    /// Range les nouvelles captures dans `projet` (issue #68). Le menu se refait quoi qu'il
    /// arrive : muda a déjà basculé la coche du choix cliqué. Un refus se dit à l'accueil.
    fn choisir_le_projet(&mut self, ctx: &egui::Context, projet: Option<String>) {
        if let Ok(barre) = &self.barre {
            barre.refaire();
        }
        if let Err(e) = self.configuration.choisir_le_projet(projet) {
            self.signaler(e);
            self.montrer_l_accueil(ctx);
        }
        self.relire_les_recentes(true);
    }

    /// Copie une capture récente choisie dans le menu de l'icône, comme *Copier* de la
    /// bibliothèque : avec son document, l'image qu'il rend, et le filigrane de la copie. Rien
    /// ne se montre quand elle réussit — la main reste à l'application où l'on collera ; un
    /// échec, ou une copie sans le filigrane qu'on ne sait pas lire, se dit à l'accueil. Une
    /// capture qui n'est plus là le dit aussi, et le menu se relit.
    fn copier_une_recente(&mut self, ctx: &egui::Context, visible: &Path) {
        let entree = bibliotheque::entree_de_l_image(visible);
        let message = copier_l_entree(ctx, &entree, &self.configuration);
        let (message, doit_se_voir) = ce_qui_se_dit(&[], vec![message]);
        if doit_se_voir {
            self.message = message;
            self.montrer_l_accueil(ctx);
        }
        self.relire_les_recentes(true);
    }

    /// Relit les dernières captures, pour le menu de l'icône et l'accueil : au plus toutes les
    /// deux secondes, sauf si `forcer` — une capture vient d'entrer, ou de manquer. Sans icône ni
    /// accueil, rien.
    fn relire_les_recentes(&mut self, forcer: bool) {
        const ECART: Duration = Duration::from_secs(2);
        let a_l_accueil = matches!(self.etat, Etat::Accueil);
        let Ok(bibliotheque) = &self.bibliotheque else {
            return;
        };
        if !self.en_tache_de_fond() && !a_l_accueil {
            return;
        }
        let maintenant = Instant::now();
        if !forcer
            && self
                .recentes_lues
                .is_some_and(|lues| maintenant - lues < ECART)
        {
            return;
        }
        let recentes = bibliotheque.dernieres(menu_de_l_icone::RECENTES);
        // Compter ouvre chaque dossier de la bibliothèque : seulement quand ses captures changent.
        if self.recentes_lues.is_none() || recentes != self.recentes || forcer {
            self.nombre_de_captures = bibliotheque.nombre();
        }
        self.recentes = recentes;
        self.projets = bibliotheque.projets();
        self.recentes_lues = Some(maintenant);
    }

    /// Ce que montre le menu de l'icône, d'après l'état de l'application.
    fn etat_du_menu(&self) -> EtatDuMenu {
        let m = &tr().mise_a_jour;
        let mise_a_jour = match self.mise_a_jour.etat() {
            mise_a_jour::Etat::Installee(v) => Some((m.menu_relancer)(&v.to_string())),
            autre => autre
                .a_installer()
                .map(|p| (m.menu_installer)(&p.version.to_string())),
        };
        let inscriptions = self.raccourcis.prereglages();
        let marche = |accord| {
            inscriptions
                .iter()
                .any(|i| i.accord == accord && i.verdict.est_pret())
        };
        EtatDuMenu {
            enregistrement: matches!(self.etat, Etat::Enregistrement(_)),
            mise_a_jour,
            principal_pret: self.raccourcis.verdict.est_pret(),
            prereglages: menu_de_l_icone::prereglages_du_menu(
                &self.configuration.prereglages(),
                marche,
            ),
            recentes: self.recentes.clone(),
            epingles: self.etat_des_epingles,
            vignette_a_rouvrir: self.pile.derniere_fermee().is_some(),
            projets: self.projets.clone(),
            projet: self.configuration.projet(),
        }
    }

    /// Refait le menu de l'icône s'il ne montre plus l'état de l'application. Un menu qui ne
    /// se refait pas garde le précédent ; l'accueil le dira.
    fn accorder_le_menu(&mut self) {
        let Ok(barre) = &self.barre else {
            return;
        };
        if let Err(e) = barre.accorder(menu_de_l_icone::elements(&self.etat_du_menu())) {
            self.signaler(e);
        }
    }

    // --- La mise à jour (ADR 0026) --------------------------------------------------------

    /// La taille de l'accueil, ses lignes de plus comprises.
    fn taille_de_l_accueil(&self) -> Vec2 {
        let [l, h] = taille_de_l_accueil();
        Vec2::new(l, h + self.hauteur_en_plus)
    }

    /// Ce que l'accueil dit de la mise à jour : une version à installer, installée, en
    /// cours, ou un échec. Rien quand tout est à jour : ce n'est pas une nouvelle.
    fn ligne_de_mise_a_jour(&self) -> Option<chrome::Ligne> {
        let m = &tr().mise_a_jour;
        let ligne = |icone, texte, alerte, bouton: Option<(&'static str, &str)>| chrome::Ligne {
            icone,
            texte,
            alerte,
            bouton: bouton.map(|(cle, texte)| (cle, texte.to_owned())),
        };
        match self.mise_a_jour.etat() {
            mise_a_jour::Etat::Disponible(p) => Some(ligne(
                Icone::Enregistrer,
                (m.accueil_disponible)(&p.version.to_string()),
                false,
                Some((INSTALLER, m.installer)),
            )),
            mise_a_jour::Etat::Telechargement(v) => Some(ligne(
                Icone::Enregistrer,
                (m.telechargement)(&v.to_string()),
                false,
                None,
            )),
            mise_a_jour::Etat::Installee(v) => Some(ligne(
                Icone::Coche,
                (m.accueil_installee)(&v.to_string()),
                false,
                Some((RELANCER, m.relancer)),
            )),
            mise_a_jour::Etat::Echec {
                raison,
                publication,
                ..
            } => Some(ligne(
                Icone::Alerte,
                (m.accueil_echec)(&raison),
                true,
                publication.map(|_| (INSTALLER, m.installer)),
            )),
            _ => None,
        }
    }

    /// Suit la mise à jour : une relance demandée, et l'accueil redessiné quand son état
    /// change. Le menu de l'icône la suit de lui-même ([`Chaine::etat_du_menu`]).
    fn suivre_la_mise_a_jour(&mut self, ctx: &egui::Context) {
        if self.mise_a_jour.relance_demandee() {
            self.relancer = true;
            self.quitter(ctx);
        }
        let etat = self.mise_a_jour.etat();
        if self.menu_de_mise_a_jour.as_ref() == Some(&etat) {
            return;
        }
        self.menu_de_mise_a_jour = Some(etat);
        if matches!(self.etat, Etat::Accueil) {
            ctx.request_repaint();
        }
    }

    /// Le moment de quitter pour relancer : la nouvelle version démarre, et attend la fin de
    /// celle-ci. Si elle ne démarre pas, on ne quitte pas, et l'accueil le dit.
    fn lancer_la_nouvelle_version(&mut self, ctx: &egui::Context) -> bool {
        if !self.relancer {
            return true;
        }
        self.relancer = false;
        match self.mise_a_jour.relancer() {
            Ok(()) => true,
            Err(e) => {
                self.quitter = false;
                self.signaler(e);
                self.montrer_l_accueil(ctx);
                false
            }
        }
    }

    fn quitter(&mut self, ctx: &egui::Context) {
        if self.rayons.as_deref().is_some_and(la_bibliotheque_retient) {
            // Elle passe devant et dit ce qui se perdrait. Abandonner reprend ici.
            plateforme::au_premier_plan();
            self.focaliser_la_bibliotheque = 3;
            ctx.request_repaint_of(Gestionnaire::identifiant());
            ctx.request_repaint();
            return;
        }
        if self.defilement_retient(ctx, Sortie::Quitter) {
            return;
        }
        if !self.achever_l_enregistrement(ctx) {
            self.relancer = false;
            return;
        }
        self.quitter = true;
        self.demander_a_l_annotation_de_fermer(ctx);
        if let Some(editeur) = &self.editeur {
            {
                let mut editeur = verrou(editeur);
                editeur.quitter = true;
                editeur.renonce = false;
                editeur.appli.demander_la_fermeture();
            }
            plateforme::au_premier_plan();
            ctx.send_viewport_cmd_to(Appli::identifiant(), ViewportCommand::Focus);
            ctx.request_repaint_of(Appli::identifiant());
        }
    }

    // --- La bibliothèque ------------------------------------------------------------------

    /// Ouvre la fenêtre de la bibliothèque (issue #10), ou la ramène devant.
    fn ouvrir_la_bibliotheque(&mut self, ctx: &egui::Context) {
        let racine = match &self.bibliotheque {
            Ok(b) => b.racine().to_path_buf(),
            Err(e) => {
                let e = e.clone();
                self.signaler((tr().accueil.bibliotheque_ne_s_ouvre_pas)(&e));
                self.montrer_l_accueil(ctx);
                return;
            }
        };
        // Une fenêtre qu'on vient de fermer, et que la chaîne n'a pas encore vue fermée, ne
        // compte pas : la rouvrir en refait une, sinon la demande se perdrait.
        let ouverte = self.rayons.as_ref().is_some_and(|r| verrou(r).ouvert);
        match &self.rayons {
            Some(rayons) if ouverte => verrou(rayons).gestionnaire.relire(),
            _ => {
                self.rayons = Some(Arc::new(Mutex::new(Rayons {
                    gestionnaire: Gestionnaire::new(ctx, &racine, self.configuration.clone()),
                    ouvert: true,
                    quitter: false,
                    renonce: false,
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_la_bibliotheque = 3;
        self.laisser_la_place(ctx);
        ctx.request_repaint_of(Gestionnaire::identifiant());
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    fn relire_la_bibliotheque(&self) {
        if let Some(rayons) = &self.rayons {
            verrou(rayons).gestionnaire.relire();
        }
    }

    /// Le tiroir de l'éditeur relit la bibliothèque : une capture vient d'y entrer.
    fn relire_le_tiroir(&self) {
        if let Some(editeur) = &self.editeur {
            verrou(editeur).appli.relire_la_bibliotheque();
        }
    }

    fn reveiller_la_lecture_du_texte(&self) {
        if let Some(lecture) = &self.lecture_du_texte {
            lecture.reveiller();
        }
    }

    /// Ce que la lecture du texte a fait : la fenêtre et le tiroir relisent la bibliothèque
    /// pour trouver les textes écrits — au plus toutes les [`RELIRE_LES_TEXTES`], le temps
    /// que l'arriéré se lise —, et disent ce qui empêche de lire.
    fn suivre_la_lecture_du_texte(&mut self, ctx: &egui::Context) {
        let Some(lecture) = &self.lecture_du_texte else {
            return;
        };
        let etat = lecture.etat();
        if let Some(rayons) = &self.rayons {
            verrou(rayons)
                .gestionnaire
                .texte_illisible(etat.echec.as_deref());
        }
        if let Some(editeur) = &self.editeur {
            verrou(editeur).appli.texte_illisible(etat.echec.as_deref());
        }
        let (relus, quand) = self.textes_relus;
        if etat.ecrits == relus {
            return;
        }
        let attente = quand.map_or(Duration::ZERO, |q| {
            RELIRE_LES_TEXTES.saturating_sub(q.elapsed())
        });
        if attente.is_zero() {
            self.relire_la_bibliotheque();
            self.relire_le_tiroir();
            self.textes_relus = (etat.ecrits, Some(Instant::now()));
        } else {
            ctx.request_repaint_after(attente);
        }
    }

    /// Montre la bibliothèque pour cette passe, comme l'éditeur.
    fn montrer_la_bibliotheque(&mut self, ctx: &egui::Context) {
        let Some(rayons) = &self.rayons else {
            self.focaliser_la_bibliotheque = 0;
            return;
        };
        let rayons = Arc::clone(rayons);
        ctx.show_viewport_deferred(
            Gestionnaire::identifiant(),
            Gestionnaire::fenetre(),
            move |ui, _| dessiner_la_bibliotheque(ui, &rayons),
        );
        if self.focaliser_la_bibliotheque > 0 {
            self.focaliser_la_bibliotheque -= 1;
            plateforme::amener(ctx, Gestionnaire::identifiant());
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Ce que la bibliothèque a fait depuis la dernière fois : fermé, demandé l'éditeur.
    fn suivre_la_bibliotheque(&mut self, ctx: &egui::Context) {
        let Some(partage) = &self.rayons else {
            return;
        };
        // La capture de l'éditeur ne se déplace pas d'un projet à l'autre (ADR 0045).
        let dans_l_editeur = self
            .editeur
            .as_ref()
            .and_then(|e| verrou(e).appli.visible_ouverte());
        let (ouvert, quittait, renonce, requetes, comparer) = {
            let mut rayons = verrou(partage);
            rayons
                .gestionnaire
                .ouverte_dans_l_editeur(dans_l_editeur.as_deref());
            (
                rayons.ouvert,
                rayons.quitter,
                std::mem::take(&mut rayons.renonce),
                rayons.gestionnaire.requetes(),
                rayons.gestionnaire.demande_de_prise(),
            )
        };
        if ouvert && let Some(zone) = comparer {
            self.reprendre_pour_comparer(ctx, Cible::ComparerBibliotheque, zone);
        }
        if renonce {
            // Une relance à laquelle on renonce ne reste pas en attente.
            self.relancer = false;
        }
        if !ouvert {
            self.rayons = None;
            plateforme::dans_le_dock(self.fenetre_ouverte());
            // Une capture a pu y être jetée : le menu de l'icône ne la montre plus.
            self.relire_les_recentes(true);
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
            if quittait {
                self.quitter(ctx);
            } else {
                self.revenir_a_l_accueil(ctx);
            }
        }
        for requete in requetes {
            match requete {
                Requete::Annoter(chemin) => self.ouvrir_l_editeur(ctx, Some(&chemin)),
                // Seul le tiroir de l'éditeur la demande ; la fenêtre est déjà là.
                Requete::Fenetre => {}
            }
        }
    }

    // --- Les réglages ----------------------------------------------------------------------

    /// Une fenêtre fille est ouverte : l'application se montre dans le Dock.
    fn fenetre_ouverte(&self) -> bool {
        self.editeur.is_some() || self.rayons.is_some() || self.reglages.is_some()
    }

    /// Ouvre la fenêtre des réglages (issue #21), ou la ramène devant.
    fn ouvrir_les_reglages(&mut self, ctx: &egui::Context) {
        let ouverte = self.reglages.as_ref().is_some_and(|r| verrou(r).ouvert);
        match &self.reglages {
            Some(reglages) if ouverte => verrou(reglages).fenetre.relire(),
            _ => {
                self.reglages = Some(Arc::new(Mutex::new(Reglages {
                    fenetre: FenetreDesReglages::new(
                        ctx,
                        self.configuration.clone(),
                        self.mise_a_jour.clone(),
                        self.raccourcis.etats(),
                    ),
                    ouvert: true,
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_les_reglages = 3;
        self.laisser_la_place(ctx);
        ctx.request_repaint_of(FenetreDesReglages::identifiant());
        Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
    }

    /// Montre les réglages pour cette passe, comme l'éditeur.
    fn montrer_les_reglages(&mut self, ctx: &egui::Context) {
        let Some(reglages) = &self.reglages else {
            self.focaliser_les_reglages = 0;
            return;
        };
        let reglages = Arc::clone(reglages);
        ctx.show_viewport_deferred(
            FenetreDesReglages::identifiant(),
            FenetreDesReglages::fenetre(),
            move |ui, _| dessiner_les_reglages(ui, &reglages),
        );
        if self.focaliser_les_reglages > 0 {
            self.focaliser_les_reglages -= 1;
            ctx.send_viewport_cmd_to(FenetreDesReglages::identifiant(), ViewportCommand::Focus);
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    fn suivre_les_reglages(&mut self, ctx: &egui::Context) {
        let Some(partage) = &self.reglages else {
            return;
        };
        if !verrou(partage).ouvert {
            self.reglages = None;
            plateforme::dans_le_dock(self.fenetre_ouverte());
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
            self.revenir_a_l_accueil(ctx);
        }
    }

    fn fermeture_de_la_racine(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.sortie_permise {
            return;
        }
        if self.en_tache_de_fond() {
            Chaine::racine(ctx, ViewportCommand::CancelClose);
            if !self.defilement_retient(ctx, Sortie::Repos) {
                self.au_repos(ctx);
            }
        } else if self.editeur.is_some()
            || (self.rayons.as_ref()).is_some_and(|r| verrou(r).ouvert)
            || matches!(self.etat, Etat::SurLEcran(_) | Etat::Enregistrement(_))
            || matches!(&self.etat, Etat::Defilement(d) if d.a_perdre())
        {
            // La bibliothèque ouverte a peut-être, elle aussi, de quoi retenir.
            Chaine::racine(ctx, ViewportCommand::CancelClose);
            self.quitter(ctx);
        }
    }

    // --- Les vues ---------------------------------------------------------------------------

    /// L'accueil : les trois portes — la capture, la bibliothèque, l'éditeur —, puis ce qui ne va
    /// pas ou attend un geste. Le raccourci prêt ne prend pas de ligne : il se lit en bas.
    fn panneau(&mut self, ctx: &egui::Context) -> chrome::Panneau {
        let recentes = self.captures_recentes(ctx);
        let touche = raccourci::etiquette();
        let mut lignes = Vec::new();
        let verdict = &self.raccourcis.verdict;
        if !verdict.est_pret() {
            lignes.push(chrome::Ligne {
                icone: Icone::Alerte,
                texte: verdict.phrase(touche),
                alerte: true,
                bouton: Some((REESSAYER, tr().accueil.reessayer.to_owned())),
            });
        }
        self.lignes_des_prereglages(&mut lignes, verdict.est_pret());
        let mut ligne = |icone, alerte, texte: String| {
            lignes.push(chrome::Ligne {
                icone,
                texte,
                alerte,
                bouton: None,
            })
        };
        let dossier = match &self.bibliotheque {
            Ok(b) => b.racine().display().to_string(),
            Err(e) => {
                ligne(
                    Icone::Alerte,
                    true,
                    (tr().accueil.bibliotheque_introuvable)(e),
                );
                String::new()
            }
        };
        if let Some(illisible) = self.configuration.illisible() {
            ligne(
                Icone::Alerte,
                true,
                (tr().accueil.configuration_illisible)(&illisible),
            );
        } else if let Some((copie, enregistrement)) = filigrane_en_vigueur(&self.configuration) {
            ligne(
                Icone::Reglages,
                false,
                (tr().accueil.filigrane_pose)(copie, enregistrement),
            );
        }
        if let Some(e) = self.sans_icone() {
            ligne(Icone::Alerte, true, (tr().accueil.icone_indisponible)(e));
        }
        if let Some(message) = &self.message {
            ligne(
                if message.erreur {
                    Icone::Alerte
                } else {
                    Icone::Coche
                },
                message.erreur,
                message.texte.clone(),
            );
        }
        // Les épingles, quand il y en a : sans icône, c'est ici seulement qu'elles se
        // remontrent et se déverrouillent.
        let epingles = self.etat_des_epingles;
        if epingles.nombre > 0 {
            let e = &tr().epingle;
            let bouton = if epingles.masquees {
                Some((MONTRER, e.montrer.to_owned()))
            } else if epingles.verrouillees > 0 {
                Some((DEVERROUILLER, e.deverrouiller.to_owned()))
            } else {
                None
            };
            lignes.push(chrome::Ligne {
                icone: Icone::Epingle,
                texte: (e.sur_l_ecran)(epingles.nombre, epingles.verrouillees, epingles.masquees),
                alerte: false,
                bouton,
            });
        }
        // La dernière vignette fermée, qu'un bouton rouvre (issue #60) : sans icône, c'est le
        // seul endroit d'où elle revient.
        if let Some(fermee) = self.pile.derniere_fermee() {
            lignes.push(chrome::Ligne {
                icone: Icone::Annuler,
                texte: (tr().vignette.fermee)(&fermee),
                alerte: false,
                bouton: Some((ROUVRIR, tr().vignette.rouvrir.to_owned())),
            });
        }
        // La mise à jour en dernier : sa ligne peut porter un bouton.
        if let Some(ligne) = self.ligne_de_mise_a_jour() {
            lignes.push(ligne);
        }
        let a = &tr().accueil;
        let note = if self.en_tache_de_fond() {
            if cfg!(target_os = "macos") {
                a.reste_dans_la_barre_des_menus
            } else {
                a.reste_dans_la_zone_de_notification
            }
        } else {
            a.fermer_quitte
        };
        let c = &tr().commun;
        let action = |cle, icone, teinte, nom: &str, detail: String| chrome::Action {
            cle,
            icone,
            teinte,
            nom: nom.into(),
            detail,
            nombre: None,
            raccourci: None,
            principale: false,
        };
        let pret = verdict.est_pret();
        chrome::Panneau {
            titre: "Capture-Craft".into(),
            sous_titre: if pret { a.pret } else { a.sous_titre }.into(),
            detail: pret.then(|| (a.capture_par)(&self.capteur.nom())),
            reglages: Some((REGLAGES, reglages::nom().to_owned())),
            actions: vec![
                chrome::Action {
                    raccourci: Some(touche.to_owned()),
                    principale: true,
                    ..action(
                        CAPTURER,
                        Icone::Viseur,
                        flottant::BLEU,
                        c.capturer_une_zone,
                        a.capturer_detail.into(),
                    )
                },
                chrome::Action {
                    nombre: self.bibliotheque.is_ok().then_some(self.nombre_de_captures),
                    ..action(
                        BIBLIOTHEQUE,
                        Icone::Images,
                        flottant::BLEU,
                        tr().bibliotheque.nom,
                        dossier,
                    )
                },
                action(
                    EDITEUR,
                    Icone::Crayon,
                    flottant::VIOLET,
                    tr().editeur.nom,
                    a.editeur_detail.into(),
                ),
            ],
            recentes: chrome::Recentes {
                cle: RECENTE,
                titre: a.dernieres_captures.into(),
                vide: tr().bibliotheque.aucune_capture.into(),
                captures: recentes,
            },
            lignes,
            note: note.into(),
        }
    }

    /// Les dernières captures, et leurs aperçus à mesure qu'ils se lisent, hors du fil de la
    /// fenêtre.
    fn captures_recentes(&mut self, ctx: &egui::Context) -> Vec<chrome::CaptureRecente> {
        let apercus = self.apercus.get_or_insert_with(|| {
            Apercus::lancer(ctx, egui::ViewportId::ROOT, apercus::PETIT_CADRE)
        });
        apercus.nouvelle_image();
        self.recentes
            .iter()
            .take(chrome::RECENTES)
            .map(|recente| {
                let image = bibliotheque::signature(&recente.visible).and_then(|signature| {
                    match apercus.apercu(&recente.visible, signature) {
                        Apercu::Pret(t) | Apercu::Attente(Some(t)) => Some((t.id(), t.size_vec2())),
                        _ => None,
                    }
                });
                chrome::CaptureRecente {
                    nom: recente.nom.clone(),
                    image,
                }
            })
            .collect()
    }

    /// Les lignes de l'accueil pour les raccourcis des préréglages : une par raccourci refusé
    /// ou gardé par le système — la première porte *Réessayer* si la ligne du raccourci
    /// principal ne le porte pas —, et une pour tous ceux qui sont prêts.
    fn lignes_des_prereglages(&self, lignes: &mut Vec<chrome::Ligne>, principal_pret: bool) {
        let prereglages = self.configuration.prereglages();
        let nom = |accord| {
            prereglages
                .iter()
                .find(|p| p.raccourci == Some(accord))
                .map_or(String::new(), |p| p.nom.clone())
        };
        let mut prets = Vec::new();
        let mut bouton_pose = !principal_pret;
        for inscription in self.raccourcis.prereglages() {
            let touche = raccourci::etiquette_de(inscription.accord, raccourci::Systeme::ICI);
            if inscription.verdict.est_pret() {
                prets.push((tr().raccourci.prereglage_dans_la_liste)(
                    &touche,
                    &nom(inscription.accord),
                ));
                continue;
            }
            lignes.push(chrome::Ligne {
                icone: Icone::Alerte,
                texte: inscription
                    .verdict
                    .phrase_de_prereglage(&nom(inscription.accord), &touche),
                alerte: true,
                bouton: (!std::mem::replace(&mut bouton_pose, true))
                    .then(|| (REESSAYER, tr().accueil.reessayer.to_owned())),
            });
        }
        if !prets.is_empty() {
            lignes.push(chrome::Ligne {
                icone: Icone::Coche,
                texte: (tr().raccourci.prereglages_prets)(&prets.join(tr().commun.separateur)),
                alerte: false,
                bouton: None,
            });
        }
    }

    /// Enregistre les raccourcis des préréglages quand la configuration a changé, et le dit
    /// aux réglages et à l'accueil.
    fn accorder_les_raccourcis(&mut self, ctx: &egui::Context) {
        let generation = self.configuration.generation();
        if self.generation_des_raccourcis == Some(generation) {
            return;
        }
        self.generation_des_raccourcis = Some(generation);
        let accords: Vec<_> = self
            .configuration
            .prereglages()
            .iter()
            .filter_map(|p| p.raccourci)
            .collect();
        self.raccourcis.accorder(&accords);
        ctx.request_repaint_of(FenetreDesReglages::identifiant());
        if matches!(self.etat, Etat::Accueil) {
            ctx.request_repaint();
        }
    }

    fn accueil(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let panneau = self.panneau(&ctx);
        let hauteur = ctx
            .input(|i| i.viewport().inner_rect)
            .map_or(ui.max_rect().height(), |r| r.height());
        plateforme::fondre_les_barres_de_titre();
        // L'accueil ne grandit pas de lui-même avec ses lignes : il prend la hauteur que demande ce
        // qu'il vient de dessiner, jamais moins que sa taille d'origine.
        let (evenements, ecart) = chrome::dessiner_panneau(ui, &panneau);
        let en_plus = (hauteur + JOUR_DE_L_ACCUEIL - ecart - taille_de_l_accueil()[1])
            .max(0.0)
            .ceil();
        if (en_plus - self.hauteur_en_plus).abs() > 1.0 {
            self.hauteur_en_plus = en_plus;
            self.redimensionner_l_accueil(&ctx);
        }
        for evenement in evenements {
            match evenement {
                Evenement::Clic { cle: REESSAYER, .. } => self.raccourcis.reessayer(),
                Evenement::Clic { cle: CAPTURER, .. } => {
                    self.message = None;
                    self.demander_une_capture(&ctx);
                }
                Evenement::Clic { cle: EDITEUR, .. } => self.ouvrir_l_editeur(&ctx, None),
                Evenement::Clic {
                    cle: RECENTE,
                    index,
                } => {
                    if let Some(recente) = self.recentes.get(index) {
                        let visible = recente.visible.clone();
                        self.ouvrir_l_editeur(&ctx, Some(&visible));
                    }
                }
                Evenement::Clic {
                    cle: BIBLIOTHEQUE, ..
                } => self.ouvrir_la_bibliotheque(&ctx),
                Evenement::Clic { cle: REGLAGES, .. } => self.ouvrir_les_reglages(&ctx),
                Evenement::Clic { cle: INSTALLER, .. } => self.mise_a_jour.installer(),
                Evenement::Clic { cle: RELANCER, .. } => self.mise_a_jour.demander_la_relance(),
                Evenement::Clic { cle: MONTRER, .. } => self.epingles.masquer(false),
                Evenement::Clic {
                    cle: DEVERROUILLER, ..
                } => self.epingles.deverrouiller(),
                Evenement::Clic { cle: ROUVRIR, .. } => self.rouvrir_la_vignette(&ctx),
                _ => {}
            }
        }
    }
}

/// Copie une capture rangée qui n'a pas de carte, comme le fait *Copier* sur la sienne : une
/// capture qui vient d'être rangée, ou une capture récente du menu de l'icône — sans document,
/// telle qu'elle est.
/// L'écart le plus court entre deux relectures de la bibliothèque pour les textes que la
/// lecture en tâche de fond écrit : l'arriéré en écrit un par seconde ou deux, et chaque
/// relecture relit tous les documents.
const RELIRE_LES_TEXTES: Duration = Duration::from_secs(5);

/// Lance la lecture du texte des captures de la bibliothèque `racine`, par le moteur du
/// système, dans la langue des réglages au moment de chaque lecture. Ce qu'elle fait réveille
/// la chaîne, qui le fait suivre.
fn lancer_la_lecture_du_texte(
    ctx: &egui::Context,
    racine: &Path,
    configuration: &configuration::Partage,
) -> LectureDeFond {
    let configuration = configuration.clone();
    let reveil = ctx.clone();
    LectureDeFond::demarrer(
        racine.to_path_buf(),
        Box::new(move |image| {
            lecture::lire_le_texte(image, configuration.langue_du_texte().as_deref())
        }),
        move || reveil.request_repaint_of(ViewportId::ROOT),
    )
}

fn copier_l_entree(
    ctx: &egui::Context,
    entree: &Entree,
    configuration: &configuration::Partage,
) -> Message {
    let tampon = configuration.tampon(SortieDeLImage::Copie);
    let copie = bibliotheque::sortie_de_l_entree(
        entree,
        &configuration.tampon(SortieDeLImage::Enregistrement),
    )
    .and_then(|sortie| sortie.copier_controlee(ctx, configuration));
    pile::message_de_la_copie(copie, &tampon)
}

/// Où le filigrane est posé, s'il l'est quelque part : à la copie, à l'enregistrement.
fn filigrane_en_vigueur(configuration: &configuration::Partage) -> Option<(bool, bool)> {
    let copie = configuration
        .tampon(SortieDeLImage::Copie)
        .porte_un_filigrane();
    let enregistrement = configuration
        .tampon(SortieDeLImage::Enregistrement)
        .porte_un_filigrane();
    (copie || enregistrement).then_some((copie, enregistrement))
}

impl eframe::App for Chaine {
    /// Pour chaque fenêtre, avant sa passe.
    fn raw_input_hook(&mut self, ctx: &egui::Context, entree: &mut egui::RawInput) {
        plateforme::completer_l_entree(ctx, entree);
    }

    /// Le fond d'une fenêtre transparente : celle du menu, sous Wayland, couvre l'écran, et
    /// rien ne doit s'en voir. eframe y met sinon un voile sombre.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let j = apparence::jetons();
        plateforme::accorder_les_barres_de_titre(j.chrome, j.texte);
        self.accorder_les_raccourcis(ctx);
        if self.raccourcis.suivre_le_systeme() {
            ctx.request_repaint();
            ctx.request_repaint_of(FenetreDesReglages::identifiant());
        }
        if let Some(declencheur) = self.raccourcis.presse() {
            if declencheur == Declencheur::Direct {
                self.ouvrir_la_bibliotheque(ctx);
                if let Some(r) = &self.rayons {
                    verrou(r).gestionnaire.presenter();
                }
            } else {
                let suite = suite_de(declencheur, &self.configuration.configuration());
                self.demander_la_capture(ctx, suite, false);
            }
        }
        while let Some(action) = self.barre.as_ref().ok().and_then(BarreDesMenus::action) {
            self.action_du_menu(ctx, action);
        }
        self.suivre_les_menus_contextuels(ctx);
        self.suivre_les_dialogues(ctx);
        if let Some((quand, depuis_l_accueil, suite)) = self.capture_differee {
            let maintenant = Instant::now();
            if maintenant >= quand {
                self.capture_differee = None;
                self.capturer(ctx, depuis_l_accueil, suite);
            } else {
                ctx.request_repaint_after(quand - maintenant);
            }
        }
        self.suivre_l_enregistrement(ctx);
        self.suivre_l_editeur(ctx);
        self.suivre_la_bibliotheque(ctx);
        self.suivre_la_lecture_du_texte(ctx);
        self.suivre_les_reglages(ctx);
        self.suivre_la_mise_a_jour(ctx);
        self.relire_les_recentes(false);
        self.accorder_le_menu();
        if self.quitter
            && self.editeur.is_none()
            && !matches!(self.etat, Etat::SurLEcran(_))
            && !self.sortie_permise
            && self.lancer_la_nouvelle_version(ctx)
        {
            self.sortie_permise = true;
            // `Close` ne fait que déposer une demande, lue à l'image suivante : sans elle,
            // une fenêtre principale cachée — « Quitter » depuis la barre des menus —
            // attendrait un événement qui ne vient pas.
            Chaine::racine(ctx, ViewportCommand::Close);
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.fermeture_de_la_racine(&ctx);
        match self.etat {
            Etat::Accueil => {
                plateforme::en_carte(frame, None);
                self.accueil(ui);
                let taille = self.taille_de_l_accueil();
                let taille = [f64::from(taille.x), f64::from(taille.y)];
                let suivi = &mut self.suivi_de_l_accueil;
                if plateforme::tenir_la_taille(crate::capture::nos_fenetres::ACCUEIL, taille, suivi)
                {
                    ctx.request_repaint();
                }
            }
            Etat::Defilement(ref mut d) => {
                if let Some(place) = self.a_cote {
                    use crate::capture::nos_fenetres::ACCUEIL;
                    let suivi = &mut self.suivi_de_l_accueil;
                    let encore = plateforme::tenir_la_taille(ACCUEIL, PANNEAU_DU_DEFILEMENT, suivi);
                    if plateforme::tenir_a(ACCUEIL, place, true, suivi) || encore {
                        ctx.request_repaint();
                    }
                }
                let demandait = d.vers();
                let resultat = d.afficher(ui, &self.configuration);
                if resultat.is_none() && demandait == Some(Sortie::Quitter) && d.vers().is_none() {
                    // « Continuer » : une relance ne reste pas en attente.
                    self.relancer = false;
                }
                if let Some(resultat) = resultat {
                    self.etat = Etat::Repos;
                    Chaine::racine(&ctx, ViewportCommand::WindowLevel(WindowLevel::Normal));
                    match resultat {
                        Some(prise) => {
                            self.ouvrir_l_editeur(&ctx, None);
                            if let Some(e) = &self.editeur {
                                verrou(e).appli.ouvrir_prise_en_memoire(prise);
                            }
                            self.au_repos(&ctx);
                        }
                        None if demandait == Some(Sortie::Accueil) => self.montrer_l_accueil(&ctx),
                        None => {
                            self.au_repos(&ctx);
                            if demandait == Some(Sortie::Quitter) {
                                self.quitter(&ctx);
                            }
                        }
                    }
                }
            }
            Etat::Selection { .. } => self.selection(&ctx),
            Etat::SurLEcran(_) => self.suivre_l_annotation(&ctx),
            Etat::Enregistrement(_) => self.montrer_l_enregistrement(&ctx),
            Etat::Repos => {}
        }
        self.suivre_la_pile(&ctx);
        self.montrer_la_pile(&ctx);
        self.suivre_les_epingles(&ctx);
        self.montrer_les_epingles(&ctx);
        self.montrer_la_bibliotheque(&ctx);
        self.montrer_l_editeur(&ctx);
        self.montrer_les_reglages(&ctx);
        plateforme::montrer_le_menu(&ctx);
        // Les épingles ont pu changer, ou une capture entrer.
        self.accorder_le_menu();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cadres::ReglagesCadre;
    use crate::capture::factice::{Factice, mire};
    use crate::capture::geometrie::zone_dans_l_image;
    use crate::capture::{Autorisation, Ecran, Placement, Prise};
    use ccraft_coeur::{Document, ImageRvba, decoder_png, encoder_png};

    #[test]
    fn multizone_ne_transmet_que_le_montage_sans_fenetre_ni_bureau() {
        let mut preparation =
            preparer(&capture::factice::Factice::accordee(), Local::now()).unwrap();
        let pixels = [30, 72, 64, 255].repeat(32 * 18);
        let image = ImageRvba::new(32, 18, pixels.clone()).unwrap();
        let zone = preparation.detacher_montage(1, image);
        assert_eq!(preparation.ecrans.len(), 1);
        assert!(preparation.fenetres.is_empty());
        assert!(preparation.ecrans[0].fenetres.is_empty());
        let v = prendre_la_zone(&preparation, 0, zone, None, &Habillage::detoure()).unwrap();
        assert_eq!(
            ccraft_coeur::decoder_png(&v.png).unwrap().image.octets(),
            pixels
        );
        assert_eq!(v.document.origine.largeur, 32);
    }

    #[test]
    fn une_capture_confidentielle_garde_la_main_meme_prise_en_plein_ecran() {
        let mut profils = ccraft_coeur::Profils::default();
        let rapide = Suite {
            profil: None,
            cible: Cible::EcranEntier,
            actions: Actions {
                copier: true,
                vignette: true,
                annoter: true,
                sur_l_ecran: false,
            },
        };
        assert_eq!(rapide.proteger(&profils), rapide);
        profils.actif = ccraft_coeur::CONFIDENTIEL;
        let protegee = rapide.proteger(&profils);
        profils.actif = 0;
        assert!(protegee.proteger(&profils).confidentielle());
        assert_eq!(protegee.actions, Actions::default());
        let par_prereglage = Suite {
            profil: Some(ccraft_coeur::CONFIDENTIEL),
            ..rapide
        };
        assert_eq!(par_prereglage.proteger(&profils), protegee);
    }

    /// Une sélection dont aucune fenêtre n'existe se rend ; une seule suffit pour qu'elle
    /// continue (issue #85).
    #[test]
    fn une_selection_sans_aucune_fenetre_se_reconnait() {
        let preparation = preparer(&Factice::accordee(), Local::now()).unwrap();
        let ctx = egui::Context::default();
        let fenetres: Vec<_> = preparation
            .ecrans
            .into_iter()
            .map(|e| Arc::new(Mutex::new(e)))
            .collect();
        let voir = |ouvertes: usize| {
            let mut entree = egui::RawInput::default();
            for (n, f) in fenetres.iter().enumerate() {
                let densite = (n < ouvertes).then_some(1.5);
                entree.viewports.insert(
                    verrou(f).identifiant(),
                    egui::ViewportInfo {
                        native_pixels_per_point: densite,
                        ..Default::default()
                    },
                );
            }
            let mut vu = None;
            let mut sortie =
                ctx.run_ui(entree, |ui| vu = Some(aucune_ouverte(ui.ctx(), &fenetres)));
            sortie.textures_delta.clear();
            vu.unwrap()
        };
        assert!(fenetres.len() > 1);
        assert!(voir(0));
        assert!(!voir(1));
        assert!(!voir(fenetres.len()));
    }

    // --- Aucun raccourci ne ferme de fenêtre (issue #65) --------------------------------

    /// `Ctrl+Q` tapé en AZERTY — la touche Q à la place du A — ne ferme pas la fenêtre qui
    /// a le clavier.
    #[test]
    fn ctrl_q_ne_ferme_pas_la_fenetre() {
        let ctx = egui::Context::default();
        sans_raccourci_pour_quitter(&ctx);
        let entree = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Q,
                physical_key: Some(egui::Key::A),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
            ..Default::default()
        };
        let mut sortie = ctx.run_ui(entree, |_| {});
        sortie.textures_delta.clear();
        let commandes = &sortie.viewport_output[&ViewportId::ROOT].commands;
        assert!(
            !commandes.contains(&ViewportCommand::Close),
            "{commandes:?}"
        );
    }

    /// « Quitter » ne consultait que l'éditeur : une note tapée dans la bibliothèque, ou une
    /// composition du Studio, disparaissait sans un mot.
    #[test]
    fn quitter_demande_aussi_a_la_bibliotheque() {
        let racine = std::env::temp_dir().join(format!("cc-quitter-{}", std::process::id()));
        std::fs::create_dir_all(&racine).unwrap();
        let ctx = egui::Context::default();
        let neuve = || {
            let reglages = configuration::Partage::depuis(Err("".into()));
            Gestionnaire::new(&ctx, &racine, reglages)
        };
        let rayons = Mutex::new(Rayons {
            gestionnaire: neuve(),
            ouvert: true,
            quitter: false,
            renonce: false,
        });
        assert!(!la_bibliotheque_retient(&rayons), "rien à perdre");
        verrou(&rayons).gestionnaire.taper_une_note();
        assert!(la_bibliotheque_retient(&rayons));
        // Dite une fois, elle ne retient plus personne.
        assert!(!la_bibliotheque_retient(&rayons));
        // 108.3 : les prises d'une procédure disparaissaient de même.
        verrou(&rayons).gestionnaire = neuve();
        verrou(&rayons).gestionnaire.enregistrer_une_procedure();
        assert!(la_bibliotheque_retient(&rayons));
        assert!(!la_bibliotheque_retient(&rayons));
        // Une fenêtre déjà fermée n'a plus rien à dire.
        verrou(&rayons).gestionnaire = neuve();
        verrou(&rayons).gestionnaire.taper_une_note();
        verrou(&rayons).ouvert = false;
        assert!(!la_bibliotheque_retient(&rayons));
        let _ = std::fs::remove_dir_all(racine);
    }

    /// « Quitter » retenu par la bibliothèque s'arrêtait là : abandonner fermait la fenêtre, et
    /// il fallait redemander à quitter. Continuer, lui, l'oublie.
    #[test]
    fn quitter_reprend_apres_la_reponse_dans_la_bibliotheque() {
        let racine = std::env::temp_dir().join(format!("cc-reprendre-{}", std::process::id()));
        std::fs::create_dir_all(&racine).unwrap();
        for (bouton, quitte) in [
            (tr().classement.fermer_sans_appliquer, true),
            (tr().direct.rester, false),
        ] {
            let mut f = crate::composants::banc::Fenetre::nouvelle();
            let reglages = configuration::Partage::depuis(Err("".into()));
            let rayons = Mutex::new(Rayons {
                gestionnaire: Gestionnaire::new(&f.contexte(), &racine, reglages),
                ouvert: true,
                quitter: false,
                renonce: false,
            });
            verrou(&rayons).gestionnaire.taper_une_note();
            assert!(la_bibliotheque_retient(&rayons));
            for _ in 0..3 {
                f.passe(vec![], |ui| dessiner_la_bibliotheque(ui, &rayons));
            }
            assert!(!verrou(&rayons).renonce, "la question attend");
            f.cliquer(bouton, |ui| dessiner_la_bibliotheque(ui, &rayons));
            f.passe(vec![], |ui| dessiner_la_bibliotheque(ui, &rayons));
            let r = verrou(&rayons);
            assert_eq!(
                (r.ouvert, r.quitter, r.renonce),
                (!quitte, quitte, !quitte),
                "« {bouton} »"
            );
        }
        let _ = std::fs::remove_dir_all(racine);
    }

    /// L'accueil, la croix et « Quitter » remplaçaient la capture défilante sans un mot. Un
    /// message à dire la remplaçait aussi : il va dans son panneau, sans question.
    #[test]
    fn l_accueil_ne_remplace_pas_une_capture_defilante() {
        let ctx = egui::Context::default();
        let vide = || Some(Message::signaler("Presse-papiers vide."));
        for vers in [Sortie::Repos, Sortie::Accueil, Sortie::Quitter] {
            // L'inverse : ailleurs, ou sans une vue, rien ne retient.
            for mut etat in [
                Etat::Repos,
                Etat::Accueil,
                Etat::Defilement(Box::new(crate::defilement::pour_l_essai(&ctx, 0))),
            ] {
                let mut message = vide();
                assert!(!etat.defilement_retient(vers) && !etat.dire_au_defilement(&mut message));
                assert!(message.is_some(), "il se dit à l'accueil");
            }
            let d = crate::defilement::pour_l_essai(&ctx, 2);
            let mut etat = Etat::Defilement(Box::new(d));
            let mut message = vide();
            assert!(etat.dire_au_defilement(&mut message), "l'accueil l'efface");
            assert!(message.is_none(), "il se dit dans le panneau");
            let vers_de = |e: &Etat| match e {
                Etat::Defilement(d) => d.vers(),
                _ => panic!("la capture défilante est partie"),
            };
            assert_eq!(vers_de(&etat), None, "un message ne demande rien");
            assert!(
                etat.defilement_retient(vers),
                "{vers:?} : perdue sans un mot"
            );
            assert_eq!(vers_de(&etat), Some(vers));
            assert!(!etat.defilement_retient(vers), "la redemande abandonne");
        }
    }

    // --- Ce qui suit une capture (issue #34) --------------------------------------------

    fn avec_un_prereglage() -> Configuration {
        use ccraft_coeur::{Accord, Modificateur, Prereglage, Touche};
        Configuration {
            apres_capture: Actions {
                sur_l_ecran: false,
                vignette: true,
                copier: true,
                annoter: false,
            },
            prereglages: vec![Prereglage {
                profil: None,
                nom: "Zone puis copier".into(),
                raccourci: Some(
                    Accord::nouveau(Modificateur::Commande, Touche::Lettre('C')).unwrap(),
                ),
                mode: ModeDeCapture::Fenetre,
                actions: Actions {
                    sur_l_ecran: false,
                    vignette: false,
                    copier: true,
                    annoter: false,
                },
            }],
            ..Configuration::default()
        }
    }

    #[test]
    fn les_actions_d_un_prereglage_remplacent_celles_de_chaque_capture() {
        use ccraft_coeur::{Accord, Modificateur, Touche};
        let configuration = avec_un_prereglage();
        let accord = configuration.prereglages[0].raccourci.unwrap();
        let suite = suite_de(Declencheur::Prereglage(accord), &configuration);
        // Chaque capture montre la vignette ; le préréglage, non : rien ne s'ajoute.
        assert_eq!(
            suite,
            Suite {
                profil: None,
                cible: Cible::Selection(Mode::Fenetre),
                actions: Actions {
                    sur_l_ecran: false,
                    vignette: false,
                    copier: true,
                    annoter: false,
                },
            }
        );
        assert_eq!(
            suite_de(Declencheur::Principal, &configuration),
            Suite::ordinaire(configuration.apres_capture)
        );
        // Un préréglage retiré entre la pression et sa lecture : une capture ordinaire.
        let retire = Accord::nouveau(Modificateur::Option, Touche::Fonction(5)).unwrap();
        assert_eq!(
            suite_de(Declencheur::Prereglage(retire), &configuration),
            Suite::ordinaire(configuration.apres_capture)
        );
    }

    /// Issue #61 : un choix du menu de l'icône fait ce qu'il montre. Une capture de l'une des
    /// quatre formes suit ce que les réglages disent de chaque capture ; un préréglage, choisi
    /// par son rang, fait ce que fait son raccourci — qu'il en ait un ou non ; un rang qui
    /// n'est plus là ne capture rien.
    #[test]
    fn un_choix_du_menu_fait_ce_qu_il_montre() {
        let mut configuration = avec_un_prereglage();
        configuration.prereglages.push(Prereglage {
            profil: None,
            nom: "Sans raccourci".into(),
            raccourci: None,
            mode: ModeDeCapture::Zone,
            actions: Actions {
                annoter: true,
                ..Actions::AUCUNE
            },
        });
        let accord = configuration.prereglages[0].raccourci.unwrap();
        assert_eq!(
            suite_du_menu(&ActionDuMenu::Prereglage(0), &configuration),
            Some(suite_de(Declencheur::Prereglage(accord), &configuration))
        );
        assert_eq!(
            suite_du_menu(&ActionDuMenu::Prereglage(1), &configuration),
            Some(Suite {
                profil: None,
                cible: Cible::Selection(Mode::Zone),
                actions: Actions {
                    annoter: true,
                    ..Actions::AUCUNE
                },
            })
        );
        assert_eq!(
            suite_du_menu(&ActionDuMenu::Prereglage(2), &configuration),
            None
        );
        for cible in [
            Cible::Selection(Mode::Zone),
            Cible::Selection(Mode::Fenetre),
            Cible::EcranEntier,
            Cible::Selection(Mode::Texte),
        ] {
            assert_eq!(
                suite_du_menu(&ActionDuMenu::Capturer(cible), &configuration),
                Some(Suite {
                    profil: None,
                    cible,
                    actions: configuration.apres_capture,
                })
            );
        }
        assert_eq!(
            suite_du_menu(&ActionDuMenu::Bibliotheque, &configuration),
            None
        );
    }

    /// Une capture lancée du menu de l'icône attend qu'il ait disparu, même quand rien d'autre
    /// n'est à l'écran ; le raccourci, lui, fige aussitôt ce qui est là.
    #[test]
    fn le_menu_disparait_avant_que_les_ecrans_soient_figes() {
        assert_eq!(attente_avant_de_figer(false, false), Duration::ZERO);
        assert_eq!(attente_avant_de_figer(true, false), DISPARITION);
        assert!(attente_avant_de_figer(false, true) >= DISPARITION_DU_MENU);
        assert!(attente_avant_de_figer(true, true) >= DISPARITION);
        assert!(attente_avant_de_figer(true, true) >= DISPARITION_DU_MENU);
    }

    /// 97.2, 103.2 : une capture rangée, rouverte depuis la bibliothèque, sait encore d'où elle
    /// vient, dans l'éditeur et dans la comparaison.
    #[test]
    fn une_capture_rangee_se_reprend_au_meme_endroit() {
        let racine = dossier("meme-zone");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let zone = RectPx {
            x: 7,
            y: 9,
            largeur: 61,
            hauteur: 43,
        };
        let entree = ranger_la_zone(
            &preparation,
            0,
            zone,
            None,
            &Habillage::detoure(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let attendue = Some(DerniereZone::de(&preparation.ecrans[0], zone));
        let reglages = configuration::Partage::depuis(Err("vierge".into()));
        let mut appli = Appli::new(
            &egui::Context::default(),
            Some(entree.visible.clone()),
            Ok(racine.clone()),
            reglages.clone(),
        );
        appli.recapturer = true;
        let demandee = appli.demande_de_prise().unwrap();
        assert_eq!(demandee.zone, attendue);
        assert_eq!(demandee.taille, Some([61, 43]));
        let source = crate::comparaison::Source::fichier(&entree.visible, &reglages).unwrap();
        assert_eq!(source.prise, attendue);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// L'écran entier (issue #61) : celui du pointeur, tout entier — l'image rangée est celle
    /// de cet écran, pixel pour pixel. L'écran du pointeur qui n'a pas pu être capturé laisse
    /// la place au plus proche, comme pour la sélection.
    #[test]
    fn l_ecran_entier_est_celui_du_pointeur() {
        let racine = dossier("ecran-entier");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(
            &Factice::accordee().avec_le_pointeur([1500.0, 300.0]),
            maintenant(),
        )
        .unwrap();
        let (indice, zone) = ecran_entier(&preparation);
        assert_eq!(indice, 1);
        let entree = ranger_la_zone(
            &preparation,
            indice,
            zone,
            None,
            &Habillage::detoure(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let rangee = decoder_png(&std::fs::read(&entree.visible).unwrap())
            .unwrap()
            .image;
        let ecran = &preparation.ecrans[1].image;
        assert_eq!(
            (rangee.largeur(), rangee.hauteur()),
            (ecran.largeur(), ecran.hauteur())
        );
        assert!(rangee.octets() == ecran.octets(), "pas l'écran B tel quel");
        let _ = std::fs::remove_dir_all(&racine);

        let sans_c = preparer(
            &TroisEcrans {
                echoue: 2,
                pointeur: [1700.0, 700.0],
            },
            maintenant(),
        )
        .unwrap();
        let (indice, zone) = ecran_entier(&sans_c);
        assert_eq!(sans_c.ecrans[indice].ecran.nom, "B");
        assert_eq!(
            zone,
            RectPx {
                x: 0,
                y: 0,
                largeur: 64,
                hauteur: 48
            }
        );
    }

    /// Ctrl tenue (issue #73) : la zone se découpe comme celle qu'on range — mêmes pixels,
    /// même provenance, même nom —, et rien n'entre dans la bibliothèque.
    #[test]
    fn la_zone_du_presse_papiers_est_celle_qu_on_rangerait_sans_rien_ecrire() {
        let racine = dossier("presse-papiers");
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let zone = RectPx {
            x: 4,
            y: 6,
            largeur: 20,
            hauteur: 10,
        };
        let volante = prendre_la_zone(&preparation, 0, zone, None, &Habillage::detoure()).unwrap();
        assert!(!racine.exists(), "rien n'est écrit");
        let entree = ranger_la_zone(
            &preparation,
            0,
            zone,
            None,
            &Habillage::detoure(),
            &Bibliotheque::a(racine.clone()),
            &Tampon::AUCUN,
        )
        .unwrap();
        let rangee =
            ccraft_coeur::Document::lire(&std::fs::read_to_string(&entree.document).unwrap())
                .unwrap();
        assert_eq!(volante.document, rangee);
        let original = entree.document.with_file_name(&rangee.origine.fichier);
        assert_eq!(*volante.png, std::fs::read(original).unwrap());
        let _ = std::fs::remove_dir_all(&racine);
    }

    #[test]
    fn sans_carte_ce_qui_doit_se_voir_se_dit_a_l_accueil() {
        let copiee = || vec![Message::dire("Copiée")];
        let refusee = || vec![Message::signaler("Impossible de copier")];
        let ecran = ["l'écran 2 n'a pas pu être capturé".to_owned()];

        // Une copie faite ne se montre pas ; le dire n'est pas une raison d'ouvrir l'accueil.
        let (message, doit) = ce_qui_se_dit(&[], copiee());
        assert!(message.is_some_and(|m| !m.erreur) && !doit);
        assert_eq!(ou_dire(false, false, doit, false), Ou::Nulle);

        // Une copie refusée, un écran manquant : sans carte, à l'accueil.
        let (message, doit) = ce_qui_se_dit(&[], refusee());
        assert!(message.is_some_and(|m| m.erreur) && doit);
        assert_eq!(ou_dire(false, false, doit, false), Ou::Accueil);
        let (message, doit) = ce_qui_se_dit(&ecran, copiee());
        let message = message.unwrap();
        assert!(doit && message.texte.contains("écran 2") && message.texte.contains("Copiée"));
        assert_eq!(ou_dire(false, false, doit, false), Ou::Accueil);
        // L'éditeur ouvert ne dispense pas de le dire.
        assert_eq!(ou_dire(false, true, doit, false), Ou::Accueil);

        // Avec une carte, c'est elle qui le dit.
        assert_eq!(ou_dire(true, false, doit, true), Ou::Carte);
        // Depuis l'accueil, une capture qui ne montre rien y revient ; l'éditeur la montre.
        assert_eq!(ou_dire(false, false, false, true), Ou::Accueil);
        assert_eq!(ou_dire(false, true, false, true), Ou::Nulle);
        let (message, doit) = ce_qui_se_dit(&[], Vec::new());
        assert!(message.is_none() && !doit);
    }

    fn dossier(nom: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("capture-craft-chaine-{}-{nom}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn maintenant() -> DateTime<Local> {
        Local::now()
    }

    /// Un système qui refuse l'autorisation, mais rendrait de vraies images si on capturait
    /// quand même — et qui compte les captures qu'on lui demande.
    struct Refuse {
        captures: std::sync::atomic::AtomicU32,
    }

    impl Capteur for Refuse {
        fn nom(&self) -> &'static str {
            "refus"
        }
        fn autorisation(&self) -> Autorisation {
            Autorisation {
                accordee: false,
                detail: "autorisation refusée par le système".into(),
            }
        }
        fn fenetres(&self) -> Vec<Fenetre> {
            Vec::new()
        }
        fn pointeur(&self) -> Option<[f64; 2]> {
            None
        }
        fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
            self.captures
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Factice::accordee().capturer_tout()
        }
    }

    /// La garde de la capture sans autorisation : refusée, la capture n'est même pas tentée
    /// — même là où le système rendrait des pixels —, et l'application dit pourquoi.
    #[test]
    fn sans_autorisation_rien_n_est_capture() {
        let systeme = Refuse {
            captures: Default::default(),
        };
        let erreur = preparer(&systeme, maintenant())
            .err()
            .expect("capture sans autorisation acceptée");
        assert_eq!(erreur, "autorisation refusée par le système");
        assert_eq!(
            systeme.captures.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "une capture a été tentée sans autorisation"
        );
    }

    /// La capture factice refusée se comporte comme macOS sans autorisation, et elle est
    /// refusée avant d'avoir rendu ses images grises.
    #[test]
    fn la_capture_factice_refusee_ne_fige_rien() {
        let erreur = preparer(&Factice::refusee(), maintenant())
            .err()
            .expect("capture factice refusée acceptée");
        assert_eq!(erreur, "capture factice refusée");
    }

    /// Un système qui dit oui et rend du gris : ce que macOS fait parfois sans autorisation.
    struct Gris;

    impl Capteur for Gris {
        fn nom(&self) -> &'static str {
            "gris"
        }
        fn autorisation(&self) -> Autorisation {
            Autorisation {
                accordee: true,
                detail: "accordée".into(),
            }
        }
        fn fenetres(&self) -> Vec<Fenetre> {
            Vec::new()
        }
        fn pointeur(&self) -> Option<[f64; 2]> {
            None
        }
        fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
            Ok((0..2)
                .map(|rang| Prise {
                    ecran: Ecran {
                        rang,
                        nom: format!("gris {rang}"),
                        cadre: None,
                        zone_utile: None,
                        unite_par_point: 1.0,
                        placement: Placement::Moniteur(rang),
                    },
                    image: ImageRvba::new(64, 48, [90, 90, 90, 255].repeat(64 * 48))
                        .map_err(|e| e.to_string()),
                    avertissements: Vec::new(),
                })
                .collect())
        }
    }

    /// L'issue #23 : la sélection commence sur l'écran où est le pointeur, pas sur le
    /// premier que liste le système.
    #[test]
    fn la_selection_commence_sur_l_ecran_du_pointeur() {
        let sur_b = preparer(
            &Factice::accordee().avec_le_pointeur([1500.0, 300.0]),
            maintenant(),
        )
        .unwrap();
        assert_eq!(sur_b.ecran_du_pointeur, 1);
        assert_eq!(sur_b.ecrans[1].ecran.nom, "Factice B — densité 2");
        let sur_a = preparer(
            &Factice::accordee().avec_le_pointeur([10.0, 700.0]),
            maintenant(),
        )
        .unwrap();
        assert_eq!(sur_a.ecran_du_pointeur, 0);
        // Sans le pointeur — sous Linux —, le premier écran.
        assert_eq!(
            preparer(&Factice::accordee(), maintenant())
                .unwrap()
                .ecran_du_pointeur,
            0
        );
    }

    /// Trois écrans — A, B à sa droite, C sous B — dont l'un échoue : la mire de chacun, et
    /// le pointeur où on le pose.
    struct TroisEcrans {
        echoue: usize,
        pointeur: [f64; 2],
    }

    impl Capteur for TroisEcrans {
        fn nom(&self) -> &'static str {
            "trois écrans"
        }
        fn autorisation(&self) -> Autorisation {
            Autorisation {
                accordee: true,
                detail: "accordée".into(),
            }
        }
        fn fenetres(&self) -> Vec<Fenetre> {
            Vec::new()
        }
        fn pointeur(&self) -> Option<[f64; 2]> {
            Some(self.pointeur)
        }
        fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
            let cadres = [
                ("A", [0.0, 0.0, 1280.0, 720.0]),
                ("B", [1280.0, 0.0, 800.0, 600.0]),
                ("C", [1280.0, 600.0, 800.0, 600.0]),
            ];
            Ok(cadres
                .into_iter()
                .enumerate()
                .map(|(rang, (nom, cadre))| Prise {
                    ecran: Ecran {
                        rang,
                        nom: nom.into(),
                        cadre: Some(cadre),
                        zone_utile: None,
                        unite_par_point: 1.0,
                        placement: Placement::Moniteur(rang),
                    },
                    image: if rang == self.echoue {
                        Err("refusé".into())
                    } else {
                        Ok(mire(64, 48, [70, 110, 180]))
                    },
                    avertissements: Vec::new(),
                })
                .collect())
        }
    }

    /// L'indice de l'écran du pointeur est celui des écrans **capturés** : un écran qui
    /// échoue en sort, et décale les suivants. Pris dans la liste du système, il ferait
    /// commencer la sélection sur un autre écran que celui du pointeur.
    #[test]
    fn l_ecran_du_pointeur_se_compte_parmi_les_ecrans_captures() {
        let preparation = preparer(
            &TroisEcrans {
                echoue: 0,
                pointeur: [1500.0, 900.0],
            },
            maintenant(),
        )
        .unwrap();
        let noms: Vec<_> = preparation
            .ecrans
            .iter()
            .map(|e| e.ecran.nom.as_str())
            .collect();
        assert_eq!(noms, ["B", "C"]);
        assert_eq!(
            preparation.ecrans[preparation.ecran_du_pointeur].ecran.nom,
            "C"
        );
    }

    /// L'écran du pointeur a échoué : la sélection commence sur le plus proche des écrans
    /// capturés, pas sur le premier.
    #[test]
    fn si_l_ecran_du_pointeur_echoue_le_plus_proche_le_remplace() {
        let preparation = preparer(
            &TroisEcrans {
                echoue: 2,
                pointeur: [1700.0, 700.0],
            },
            maintenant(),
        )
        .unwrap();
        assert_eq!(
            preparation.ecrans[preparation.ecran_du_pointeur].ecran.nom,
            "B"
        );
    }

    #[test]
    fn des_images_toutes_unies_sont_refusees() {
        let erreur = preparer(&Gris, maintenant())
            .err()
            .expect("images unies acceptées");
        assert!(erreur.contains("unies"), "{erreur}");
    }

    /// Sous Linux, `grim` capture ou échoue : un bureau d'une seule couleur est un bureau.
    #[test]
    fn un_bureau_uni_se_capture_la_ou_un_refus_se_dit() {
        struct Uni;
        impl Capteur for Uni {
            fn nom(&self) -> &'static str {
                Gris.nom()
            }
            fn autorisation(&self) -> Autorisation {
                Gris.autorisation()
            }
            fn fenetres(&self) -> Vec<Fenetre> {
                Gris.fenetres()
            }
            fn pointeur(&self) -> Option<[f64; 2]> {
                Gris.pointeur()
            }
            fn refuse_parfois_sans_le_dire(&self) -> bool {
                false
            }
            fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
                Gris.capturer_tout()
            }
        }
        let preparation = preparer(&Uni, maintenant());
        assert!(preparation.is_ok(), "{:?}", preparation.err());
    }

    /// La garde des densités, de bout en bout : une zone tracée sur l'écran de densité 2
    /// entre dans la bibliothèque avec deux fois plus de pixels, découpée au bon endroit,
    /// nette — chaque pixel est celui de la mire, aucun n'est rééchantillonné.
    #[test]
    fn une_zone_de_l_ecran_de_densite_2_entre_nette_dans_la_bibliotheque() {
        let racine = dossier("densite");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        assert_eq!(preparation.ecrans.len(), 2);

        // Sur l'écran B (800 × 600 points, densité 2), de (100, 100) à (300, 250) points.
        let fige = &preparation.ecrans[1];
        let zone = crate::capture::geometrie::selection_en_pixels(
            [100.0, 100.0, 300.0, 250.0],
            [800.0, 600.0],
            [fige.image.largeur(), fige.image.hauteur()],
        )
        .unwrap();
        let entree = ranger_la_zone(
            &preparation,
            1,
            zone,
            None,
            &Habillage::detoure(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let rangee = decoder_png(&std::fs::read(&entree.visible).unwrap())
            .unwrap()
            .image;
        assert_eq!((rangee.largeur(), rangee.hauteur()), (400, 300));
        let ecran_b = mire(1600, 1200, [180, 110, 70]);
        for (x, y) in [(0, 0), (1, 0), (0, 1), (199, 149), (399, 299)] {
            assert_eq!(
                rangee.pixel(x, y),
                ecran_b.pixel(200 + x, 200 + y),
                "({x}, {y})"
            );
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// La densité de l'écran suit la zone jusqu'aux fichiers de la bibliothèque : celle de
    /// l'écran de densité 2 y dit deux fois la densité de base ; celle de l'écran à 1× n'en
    /// dit aucune, et s'écrit comme avant (ADR 0028).
    #[test]
    fn la_densite_de_l_ecran_suit_la_zone_jusqu_a_la_bibliotheque() {
        let racine = dossier("densite-de-l-ecran");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let zone = RectPx {
            x: 10,
            y: 10,
            largeur: 40,
            hauteur: 30,
        };
        let densite = |indice: usize| {
            let entree = ranger_la_zone(
                &preparation,
                indice,
                zone,
                None,
                &Habillage::detoure(),
                &bibliotheque,
                &Tampon::AUCUN,
            )
            .unwrap();
            let document =
                Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
            let originale = entree
                .document
                .parent()
                .unwrap()
                .join(&document.origine.fichier);
            let lire = |chemin: &std::path::Path| {
                decoder_png(&std::fs::read(chemin).unwrap())
                    .unwrap()
                    .image
                    .densite()
                    .map(|d| d.ppp().round())
            };
            let visible = lire(&entree.visible);
            assert_eq!(visible, lire(&originale), "écran {indice}");
            visible
        };
        assert_eq!(densite(0), None);
        assert_eq!(densite(1), Some(2.0 * crate::plateforme::PPP_DE_BASE));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Issue #33 : déposée ailleurs, la capture ferme la vignette si on le demande ; sans
    /// dépôt — glisser abandonné —, ou sans le réglage, la vignette reste.
    /// L'entrée de la vignette finit exactement au coin, et finit : une position arrondie
    /// en chemin, ou une entrée qui ne s'arrête pas, laisserait la vignette à côté de sa place
    /// ou ferait repeindre sans fin. Elle ralentit vers la fin, et sans durée — le mouvement
    /// réduit — elle est au coin d'emblée.
    #[test]
    fn la_provenance_est_celle_de_la_fenetre_sous_la_zone() {
        let racine = dossier("provenance");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        // Au milieu de la fenêtre « Mire » de l'écran A.
        let zone = RectPx {
            x: 300,
            y: 250,
            largeur: 100,
            hauteur: 50,
        };
        let entree = ranger_la_zone(
            &preparation,
            0,
            zone,
            None,
            &Habillage::detoure(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let document = Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
        let provenance = document.provenance.unwrap();
        assert_eq!(provenance.application.as_deref(), Some("Mire"));
        assert_eq!(provenance.fenetre.as_deref(), Some("Mire de l'écran A"));
        assert_eq!(provenance.date, preparation.date);
        assert!(entree.visible.to_string_lossy().ends_with(" Mire.png"));
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// En mode fenêtre, la provenance est la fenêtre choisie, pas celle que montre le milieu
    /// de sa zone : le bureau factice prend tout l'écran A, et la « Mire » en occupe le
    /// milieu.
    #[test]
    fn la_provenance_d_une_fenetre_choisie_est_cette_fenetre() {
        let racine = dossier("fenetre-choisie");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let bureau = preparation.ecrans[0]
            .fenetres
            .iter()
            .find(|f| f.application.as_deref() == Some("Bureau factice"))
            .unwrap()
            .clone();
        // Sur l'écran A, il s'arrête à son bord : 1280 points de ses 2080.
        assert_eq!(
            bureau.zone,
            RectPx {
                x: 0,
                y: 0,
                largeur: 1280,
                hauteur: 720
            }
        );
        let entree = ranger_la_zone(
            &preparation,
            0,
            bureau.zone,
            Some(bureau.rang),
            &Habillage::default(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let document = Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
        let provenance = document.provenance.unwrap();
        assert_eq!(provenance.application.as_deref(), Some("Bureau factice"));
        assert_eq!(provenance.fenetre, None);
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Une fenêtre prise en mode fenêtre se détoure : son document porte le cadre des
    /// fenêtres, l'image visible en a la taille, le coin de la fenêtre y est entamé et son
    /// milieu intact ; l'original reste la découpe de l'écran. Ni une zone tracée sur la même
    /// fenêtre, ni le bureau, que le bord de l'écran coupe, ni une fenêtre quand le réglage
    /// est retiré.
    #[test]
    fn une_fenetre_prise_se_detoure() {
        let racine = dossier("fenetre-detouree");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let fenetre = |nom: &str| {
            preparation.ecrans[0]
                .fenetres
                .iter()
                .find(|f| f.application.as_deref() == Some(nom))
                .unwrap()
                .clone()
        };
        let (mire, bureau) = (fenetre("Mire"), fenetre("Bureau factice"));
        let ranger = |zone: RectPx, choisie: Option<usize>, detourer: bool| {
            let entree = ranger_la_zone(
                &preparation,
                0,
                zone,
                choisie,
                &Habillage {
                    detourer,
                    cadre: None,
                },
                &bibliotheque,
                &Tampon::AUCUN,
            )
            .unwrap();
            let document =
                Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
            let lire = |chemin: &std::path::Path| {
                decoder_png(&std::fs::read(chemin).unwrap()).unwrap().image
            };
            let originale = lire(
                &entree
                    .document
                    .parent()
                    .unwrap()
                    .join(&document.origine.fichier),
            );
            (document, lire(&entree.visible), originale)
        };

        let (document, visible, originale) = ranger(mire.zone, Some(mire.rang), true);
        assert_eq!(
            document.cadre,
            Some(cadres::de_fenetre(cadres::RAYON_DES_FENETRES, 1.0))
        );
        assert_eq!(
            [originale.largeur(), originale.hauteur()],
            [mire.zone.largeur, mire.zone.hauteur]
        );
        let emprise = document.emprise();
        assert_eq!(
            [visible.largeur(), visible.hauteur()],
            [emprise.largeur, emprise.hauteur]
        );
        assert!(emprise.x > 0 && emprise.y > 0, "{emprise:?}");
        assert!(visible.pixel(emprise.x, emprise.y)[3] < 255);
        let [mx, my] = [mire.zone.largeur / 2, mire.zone.hauteur / 2];
        assert_eq!(
            visible.pixel(emprise.x + mx, emprise.y + my),
            originale.pixel(mx, my)
        );

        assert_eq!(ranger(mire.zone, None, true).0.cadre, None, "zone tracée");
        assert_eq!(
            ranger(mire.zone, Some(mire.rang), false).0.cadre,
            None,
            "réglage retiré"
        );
        assert_eq!(
            ranger(bureau.zone, Some(bureau.rang), true).0.cadre,
            None,
            "bureau coupé"
        );

        // Sur l'écran B, à 2×, le cadre est en pixels de la capture : deux par point.
        let mut sur_b = preparer(&Factice::accordee(), maintenant()).unwrap();
        let ecran_b = sur_b.ecrans[1].ecran.cadre.unwrap();
        sur_b.fenetres.push(Fenetre {
            application: Some("Fenêtre de B".into()),
            titre: None,
            cadre: [ecran_b[0] + 100.0, ecran_b[1] + 100.0, 300.0, 200.0],
        });
        let image_b = &sur_b.ecrans[1].image;
        let zone = zone_dans_l_image(
            sur_b.fenetres.last().unwrap().cadre,
            [image_b.largeur(), image_b.hauteur()],
            ecran_b,
        )
        .unwrap();
        assert_eq!(zone.largeur, 600, "l'écran B est à 2×");
        let entree = ranger_la_zone(
            &sur_b,
            1,
            zone,
            Some(sur_b.fenetres.len() - 1),
            &Habillage::detoure(),
            &bibliotheque,
            &Tampon::AUCUN,
        )
        .unwrap();
        let document = Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
        assert_eq!(
            document.cadre,
            Some(cadres::de_fenetre(cadres::RAYON_DES_FENETRES, 2.0))
        );
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le cadre d'office se pose sur chaque capture rangée, dans son document : une zone
    /// tracée le reçoit tel que réglé, à la densité de son écran et à la graine de son image ;
    /// une fenêtre détourée, composé avec son cadre de fenêtre. L'image visible le montre.
    #[test]
    fn le_cadre_d_office_se_pose_sur_chaque_capture() {
        let racine = dossier("cadre-d-office");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let preparation = preparer(&Factice::accordee(), maintenant()).unwrap();
        let filet = ReglagesCadre::default().vers(cadres::Style::Filet);
        let habillage = Habillage {
            detourer: true,
            cadre: Some(filet.clone()),
        };
        let ranger = |indice: usize, habillage: &Habillage, zone: RectPx, choisie| {
            let entree = ranger_la_zone(
                &preparation,
                indice,
                zone,
                choisie,
                habillage,
                &bibliotheque,
                &Tampon::AUCUN,
            )
            .unwrap();
            let document =
                Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
            let visible = decoder_png(&std::fs::read(&entree.visible).unwrap())
                .unwrap()
                .image;
            (document, visible)
        };
        let zone = RectPx {
            x: 10,
            y: 10,
            largeur: 40,
            hauteur: 30,
        };

        // Une zone de l'écran A, à 1×, puis de l'écran B, à 2×.
        for (indice, echelle) in [(0, 1.0), (1, 2.0)] {
            let (document, visible) = ranger(indice, &habillage, zone, None);
            let graine = cadres::graine(&document);
            assert_eq!(
                document.cadre,
                filet.cadre(echelle, graine),
                "écran {indice}"
            );
            let emprise = document.emprise();
            assert!(emprise.largeur > zone.largeur, "{emprise:?}");
            assert_eq!(
                [visible.largeur(), visible.hauteur()],
                [emprise.largeur, emprise.hauteur]
            );
        }

        // La fenêtre de la mire : le filet, aux coins et à l'ombre de la fenêtre.
        let mire = preparation.ecrans[0]
            .fenetres
            .iter()
            .find(|f| f.application.as_deref() == Some("Mire"))
            .unwrap()
            .clone();
        let (document, _) = ranger(0, &habillage, mire.zone, Some(mire.rang));
        let fenetre = cadres::de_fenetre(cadres::RAYON_DES_FENETRES, 1.0);
        let attendu = cadres::composer(
            filet.cadre(1.0, cadres::graine(&document)),
            Some(fenetre.clone()),
        );
        assert_eq!(document.cadre, attendu);
        let cadre = document.cadre.unwrap();
        assert_eq!((cadre.bord, cadre.ombre), (fenetre.bord, fenetre.ombre));
        assert!(cadre.bordure.is_some());

        // Une déchirure prend la graine de l'image de sa capture.
        let dechire = ReglagesCadre::default().vers(cadres::Style::Dechire);
        let (document, _) = ranger(
            0,
            &Habillage {
                detourer: true,
                cadre: Some(dechire.clone()),
            },
            zone,
            None,
        );
        let graine = cadres::graine(&document);
        assert_ne!(graine, 0);
        assert_eq!(document.cadre, dechire.cadre(1.0, graine));
        let _ = std::fs::remove_dir_all(&racine);
    }

    #[test]
    fn l_instant_nomme_et_date_la_capture() {
        let (quand, date) = instant(&maintenant());
        let document = Document {
            provenance: Some(Provenance {
                date: date.clone(),
                application: None,
                fenetre: None,
            }),
            ..Document::nouveau(
                "a.png",
                &encoder_png(&ImageRvba::new(1, 1, vec![0, 0, 0, 255]).unwrap()).unwrap(),
            )
            .unwrap()
            .0
        };
        document.valider().expect("la date écrite est relue");
        let _ = quand;
    }
}
