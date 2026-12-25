//! L'image épinglée (issue #36, ADR 0038) : une image gardée sous les yeux, au-dessus de
//! tout, pendant qu'on travaille ailleurs.
//!
//! Chaque épingle est une fenêtre fille, « différée », sans bordure, à la taille de l'image,
//! comme une carte de la pile (ADR 0033). egui n'y dessine que l'image et, au survol, le
//! bouton qui la ferme. Le système en pose les coins, la bordure, l'ombre et l'opacité, et
//! laisse passer les clics quand elle est verrouillée ; sous Linux, egui dessine la bordure,
//! et le reste n'est pas offert.
//!
//! Les gestes : glisser la déplace ; la molette ou le pincement la grandit ou la réduit ;
//! ⌥ ou Alt et la molette règlent son opacité ; les flèches la déplacent d'un point, de dix
//! avec ⇧ ; un double-clic l'annote ; Échap la ferme ; ⌘C ou Ctrl+C la copie. Un clic droit
//! ouvre son menu — celui du système sous macOS et Windows, parce qu'un menu d'egui serait
//! coupé par les bords d'une petite épingle.
//!
//! Verrouillée, elle ne reçoit plus un clic : elle se déverrouille par le menu de l'icône,
//! ou par l'accueil. *Masquer les épingles* les cache toutes ; une nouvelle épingle les
//! remontre.
//!
//! Exigence 2 : une épingle ne montre que l'image aplatie — celle de la vignette, ou ce que
//! [`crate::bibliotheque::a_epingler`] rend d'un fichier.

pub mod atelier;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ccraft_coeur::{ImageRvba, SortieDeLImage};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Id, Rect, Role, Sense, Stroke, StrokeKind,
    TextureOptions, Vec2, ViewportBuilder, ViewportCommand, ViewportId, WidgetInfo, vec2,
};

use crate::apparence;
use crate::bibliotheque::{self, Entree, Sortie};
use crate::capture::geometrie::reduire;
use crate::capture::nos_fenetres::Ephemere;
use crate::carte;
use crate::configuration;
use crate::icones::Icone;
use crate::langue::tr;
use crate::pile::Message;
use crate::plateforme::{self, ElementDeMenu};
use crate::selection::verrou;

/// Le début du titre des fenêtres des épingles : c'est par lui que macOS et Windows les
/// retrouvent, et le début des identifiants de leurs menus.
const TITRE: &str = Ephemere::Epingle.prefixe();
/// Les passes pendant lesquelles on redonne sa forme à une épingle — coins, bordure, ombre,
/// opacité : sa fenêtre n'existe qu'après la passe qui la montre, et Windows réécrit son
/// style quand elle paraît ou disparaît.
const PASSES_DE_LA_FORME: u8 = 6;
/// Les passes pendant lesquelles on donne le clavier à une épingle qui vient d'être posée.
const PASSES_DU_CLAVIER: u8 = 3;

/// Les bornes de l'échelle, 1 étant la taille réelle.
pub const ECHELLE_MIN: f32 = 0.1;
pub const ECHELLE_MAX: f32 = 4.0;
/// Une épingle n'a jamais un côté plus court, en points : elle doit rester saisissable.
const COTE_MIN: f32 = 24.0;
/// Ni un côté plus long, en points : la fenêtre ne doit pas dépasser ce que le rendu sait
/// peindre, 8 192 pixels, sur un écran à 2×.
const COTE_MAX: f32 = 4096.0;
/// L'opacité la plus faible, de 0 à 1 : plus bas, on ne la retrouverait plus.
pub const OPACITE_MIN: f32 = 0.1;
/// Une épingle nouvelle ne prend pas plus que cette part de la zone où elle se pose.
const PART_DE_L_ECRAN: f32 = 0.8;
/// Les tailles et les opacités que propose le menu, en pour-cent.
const TAILLES: [u16; 6] = [25, 50, 75, 100, 150, 200];
const OPACITES: [u8; 5] = [100, 80, 60, 40, 20];
/// Ce que la molette change, par point défilé : l'échelle, en facteur — un cran, environ
/// 11 % ; l'opacité, en part — un cran, environ 10 points.
const ZOOM_PAR_POINT: f32 = 0.0015;
const OPACITE_PAR_POINT: f32 = 0.00125;
/// Le temps qu'une indication — « 150 % », « Opacité 60 % » — reste lisible.
const INDICATION: Duration = Duration::from_millis(1200);
/// Le retrait du bouton qui ferme, et le côté sous lequel l'épingle ne l'a pas.
const RETRAIT: f32 = 6.0;
const ASSEZ_GRANDE: f32 = 48.0;

/// L'allure d'une épingle : ce que le système en pose, et si elle laisse passer les clics.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Allure {
    #[serde(default)]
    pub contours: bool,
    pub coins: bool,
    pub bordure: bool,
    pub ombre: bool,
    /// De [`OPACITE_MIN`] à 1.
    pub opacite: f32,
    /// Les clics la traversent.
    pub verrouillee: bool,
}

impl Default for Allure {
    /// Celle de la vignette : des coins arrondis et une ombre, sans bordure.
    fn default() -> Allure {
        Allure {
            contours: false,
            coins: true,
            bordure: false,
            ombre: true,
            opacite: 1.0,
            verrouillee: false,
        }
    }
}

/// Ce que le système sait faire d'une fenêtre d'épingle. Le menu n'offre que cela : un choix
/// qui ne ferait rien passerait pour fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacites {
    pub opacite: bool,
    pub coins: bool,
    pub ombre: bool,
    /// Le système pose la bordure ; sinon, egui la dessine.
    pub bordure_du_systeme: bool,
    /// Le menu est celui du système ; sinon, celui d'egui.
    pub menu_du_systeme: bool,
}

impl Capacites {
    /// macOS et Windows savent tout. Sous Linux, Hyprland aussi, sauf la bordure : la sienne a
    /// la couleur de son thème, egui la dessine. Ailleurs, la fenêtre reste opaque, à angles
    /// droits, sans ombre — comme la vignette —, et le menu est celui d'egui.
    pub fn du_systeme() -> Capacites {
        let tout = plateforme::fenetres_du_systeme();
        Capacites {
            opacite: tout,
            coins: tout,
            ombre: tout,
            bordure_du_systeme: tout && !cfg!(target_os = "linux"),
            menu_du_systeme: tout,
        }
    }
}

/// Ce qu'on fait d'une épingle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Copier,
    Annoter,
    /// En pour-cent de la taille réelle.
    Taille(u16),
    /// En pour-cent.
    Opacite(u8),
    Coins,
    Bordure,
    Ombre,
    Verrouiller,
    MasquerTout,
    Fermer,
}

impl Action {
    fn code(self) -> String {
        match self {
            Action::Copier => "copier".into(),
            Action::Annoter => "annoter".into(),
            Action::Taille(p) => format!("taille-{p}"),
            Action::Opacite(p) => format!("opacite-{p}"),
            Action::Coins => "coins".into(),
            Action::Bordure => "bordure".into(),
            Action::Ombre => "ombre".into(),
            Action::Verrouiller => "verrouiller".into(),
            Action::MasquerTout => "masquer".into(),
            Action::Fermer => "fermer".into(),
        }
    }

    fn du_code(code: &str) -> Option<Action> {
        if let Some(p) = code.strip_prefix("taille-") {
            return p.parse().ok().map(Action::Taille);
        }
        if let Some(p) = code.strip_prefix("opacite-") {
            return p.parse().ok().map(Action::Opacite);
        }
        Some(match code {
            "copier" => Action::Copier,
            "annoter" => Action::Annoter,
            "coins" => Action::Coins,
            "bordure" => Action::Bordure,
            "ombre" => Action::Ombre,
            "verrouiller" => Action::Verrouiller,
            "masquer" => Action::MasquerTout,
            "fermer" => Action::Fermer,
            _ => return None,
        })
    }
}

/// L'identifiant d'un choix du menu de l'épingle `numero` : c'est lui que rend le menu du
/// système, et que la fenêtre principale lit.
pub fn identifiant_de_menu(numero: u64, action: Action) -> String {
    format!("{TITRE}:{numero}:{}", action.code())
}

/// L'épingle et l'action qu'un identifiant de menu désigne, s'il en vient.
pub fn depuis_le_menu(identifiant: &str) -> Option<(u64, Action)> {
    let reste = identifiant.strip_prefix(TITRE)?.strip_prefix(':')?;
    let (numero, code) = reste.split_once(':')?;
    Some((numero.parse().ok()?, Action::du_code(code)?))
}

/// Le menu de l'épingle `numero`, d'après son allure et son échelle, et ce que sait le
/// système.
pub fn menu(
    numero: u64,
    allure: &Allure,
    echelle: f32,
    copiable: bool,
    annotable: bool,
    capacites: Capacites,
) -> Vec<ElementDeMenu> {
    let e = &tr().epingle;
    let choix = |action: Action, texte: String, coche: Option<bool>| ElementDeMenu::Choix {
        id: identifiant_de_menu(numero, action),
        texte,
        coche,
        actif: true,
        raccourci: None,
    };
    let mut elements = Vec::new();
    if copiable {
        elements.push(choix(Action::Copier, tr().commun.copier.into(), None));
    }
    if annotable {
        elements.push(choix(Action::Annoter, tr().commun.annoter.into(), None));
    }
    if !elements.is_empty() {
        elements.push(ElementDeMenu::Separateur);
    }
    let pourcent = |p: f32| (tr().commun.pourcent)(p);
    let tailles = TAILLES
        .iter()
        .map(|&p| {
            let texte = if p == 100 {
                (e.taille_reelle)(&pourcent(100.0))
            } else {
                pourcent(f32::from(p))
            };
            let coche = (echelle * 100.0 - f32::from(p)).abs() < 0.5;
            choix(Action::Taille(p), texte, Some(coche))
        })
        .collect();
    elements.push(ElementDeMenu::Sous {
        texte: e.taille.into(),
        elements: tailles,
    });
    if capacites.opacite {
        let opacites = OPACITES
            .iter()
            .map(|&p| {
                let coche = (allure.opacite * 100.0).round() as i32 == i32::from(p);
                choix(Action::Opacite(p), pourcent(f32::from(p)), Some(coche))
            })
            .collect();
        elements.push(ElementDeMenu::Sous {
            texte: e.opacite.into(),
            elements: opacites,
        });
    }
    elements.push(ElementDeMenu::Separateur);
    if capacites.coins {
        elements.push(choix(
            Action::Coins,
            e.coins_arrondis.into(),
            Some(allure.coins),
        ));
    }
    elements.push(choix(
        Action::Bordure,
        e.bordure.into(),
        Some(allure.bordure),
    ));
    if capacites.ombre {
        elements.push(choix(Action::Ombre, e.ombre.into(), Some(allure.ombre)));
    }
    elements.push(ElementDeMenu::Separateur);
    elements.push(choix(Action::Verrouiller, e.verrouiller.into(), None));
    elements.push(choix(
        Action::MasquerTout,
        e.masquer_les_epingles.into(),
        None,
    ));
    elements.push(ElementDeMenu::Separateur);
    let fermer = format!("{} ({})", tr().commun.fermer, tr().commun.touche_echap);
    elements.push(choix(Action::Fermer, fermer, None));
    elements
}

/// La taille réelle d'une image de `largeur` × `hauteur` pixels, en points : celle qu'elle
/// avait sur l'écran d'où elle vient, `pixels_par_point`.
pub fn taille_reelle(largeur: u32, hauteur: u32, pixels_par_point: f32) -> Vec2 {
    let d = if pixels_par_point.is_finite() && pixels_par_point > 0.0 {
        pixels_par_point
    } else {
        1.0
    };
    vec2(largeur.max(1) as f32 / d, hauteur.max(1) as f32 / d)
}

/// Borne `echelle` pour une image de taille réelle `reelle` : entre [`ECHELLE_MIN`] et
/// [`ECHELLE_MAX`], sauf qu'aucun côté ne passe sous [`COTE_MIN`] — une image minuscule
/// grandit au-delà —, et qu'aucun ne dépasse jamais [`COTE_MAX`], qui l'emporte.
pub fn borner(echelle: f32, reelle: Vec2) -> f32 {
    let saisissable = COTE_MIN / reelle.min_elem();
    let peignable = COTE_MAX / reelle.max_elem();
    let haut = ECHELLE_MAX.max(saisissable).min(peignable);
    let bas = ECHELLE_MIN.max(saisissable).min(haut);
    if echelle.is_finite() {
        echelle.clamp(bas, haut)
    } else {
        bas.max(1.0).min(haut)
    }
}

/// L'échelle d'une épingle nouvelle : la taille réelle, réduite si elle prend plus de
/// [`PART_DE_L_ECRAN`] de `zone`, la taille en points de là où elle se pose.
pub fn echelle_de_depart(reelle: Vec2, zone: Option<Vec2>) -> f32 {
    let echelle = match zone {
        Some(zone) if zone.min_elem() > 0.0 => {
            let place = zone * PART_DE_L_ECRAN;
            (place.x / reelle.x).min(place.y / reelle.y).min(1.0)
        }
        _ => 1.0,
    };
    borner(echelle, reelle)
}

/// Où la poser pour la centrer dans `zone` — origine et taille, en points d'egui.
pub fn au_centre(zone: Rect, taille: Vec2) -> [f32; 2] {
    let coin = zone.center() - taille / 2.0;
    [coin.x.round(), coin.y.round()]
}

/// Ce qu'une épingle demande à la fenêtre principale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demandes {
    pub annoter: bool,
    pub fermer: bool,
    pub masquer: bool,
}

/// Une image épinglée.
pub struct Epingle {
    pub bureau: atelier::Disposition,
    numero: u64,
    texture: egui::TextureHandle,
    /// Sa taille réelle, en points.
    reelle: Vec2,
    /// 1 : la taille réelle.
    echelle: f32,
    pub allure: Allure,
    /// Ce qui se copie — absent pour une image du presse-papiers : elle y est déjà.
    sortie: Option<Sortie>,
    /// Le document qu'*Annoter* ouvre.
    document: Option<PathBuf>,
    /// Où la poser, en points d'egui ; `None` laisse le système choisir. Ne sert qu'à sa
    /// création : ensuite, c'est elle qui se déplace.
    position: Option<[f32; 2]>,
    forme_a_refaire: u8,
    focaliser: u8,
    /// Sa place auprès de Hyprland, tenue jusqu'à ce que sa fenêtre s'y ouvre.
    suivi: plateforme::Suivi,
    /// Sa fenêtre est montrée, ou cachée : ce que le système en a fait en dernier.
    montree: bool,
    message: Option<Message>,
    /// Ce que la molette vient de régler, et quand.
    indication: Option<(String, Instant)>,
    pub demandes: Demandes,
}

/// Ce qu'on épingle sans passer par l'éditeur.
pub enum AEpingler<'a> {
    /// La capture d'une carte.
    Capture(&'a Entree),
    /// Une image PNG, ou un document.
    Fichier(&'a Path),
    /// L'image du presse-papiers.
    Image(&'a ImageRvba),
}

impl Epingle {
    /// L'épingle de `image` — déjà aplatie. `pixels_par_point` : sa densité, quand elle ne
    /// dit pas la sienne. `zone` : où la centrer, en points d'egui ; sinon, `ecran`, la taille
    /// de l'écran, la borne sans la placer.
    pub fn new(
        ctx: &egui::Context,
        image: &ImageRvba,
        sortie: Option<Sortie>,
        document: Option<PathBuf>,
        pixels_par_point: f32,
        zone: Option<Rect>,
        ecran: Option<Vec2>,
    ) -> Epingle {
        let densite = image.densite().map_or(pixels_par_point, |d| {
            (d.ppp() / plateforme::PPP_DE_BASE) as f32
        });
        let reelle = taille_reelle(image.largeur(), image.hauteur(), densite);
        let echelle = echelle_de_depart(reelle, zone.map(|z| z.size()).or(ecran));
        let position = zone.map(|z| au_centre(z, reelle * echelle));
        let cote = ctx.input(|i| i.max_texture_side).clamp(1, 8192) as u32;
        let affichee = reduire(image, cote);
        let texture = ctx.load_texture(
            "epingle",
            egui::ColorImage::from_rgba_unmultiplied(
                [affichee.largeur() as usize, affichee.hauteur() as usize],
                affichee.octets(),
            ),
            TextureOptions::LINEAR,
        );
        Epingle {
            bureau: Default::default(),
            numero: 0,
            texture,
            reelle,
            echelle,
            allure: Allure::default(),
            sortie,
            document,
            position,
            forme_a_refaire: PASSES_DE_LA_FORME,
            focaliser: PASSES_DU_CLAVIER,
            suivi: plateforme::Suivi::default(),
            montree: true,
            message: None,
            indication: None,
            demandes: Demandes::default(),
        }
    }

    /// Sa sortie, de quoi la copier, avec le filigrane de la copie.
    pub fn de_la_sortie(
        ctx: &egui::Context,
        sortie: Sortie,
        document: Option<PathBuf>,
        pixels_par_point: f32,
        zone: Option<Rect>,
        ecran: Option<Vec2>,
    ) -> Epingle {
        let image = sortie.image.clone();
        Epingle::new(
            ctx,
            &image,
            Some(sortie),
            document,
            pixels_par_point,
            zone,
            ecran,
        )
    }

    /// L'épingle d'une image qu'aucun aperçu n'a montrée : le profil la contrôle d'abord, et
    /// renvoie vers l'éditeur s'il exige un accord (ADR 0069).
    pub fn controlee(
        ctx: &egui::Context,
        depuis: AEpingler<'_>,
        configuration: &configuration::Partage,
        pixels_par_point: f32,
        zone: Option<Rect>,
        ecran: Option<Vec2>,
    ) -> Result<Epingle, String> {
        let tampon = configuration.tampon(SortieDeLImage::Enregistrement);
        let (sortie, document) = match depuis {
            AEpingler::Capture(entree) => (
                bibliotheque::sortie(entree, &tampon)?,
                Some(entree.document.clone()),
            ),
            AEpingler::Fichier(chemin) => bibliotheque::a_epingler(chemin, &tampon)?,
            AEpingler::Image(image) => {
                crate::appli::partage::verifier_sortie(configuration, None, image)?;
                return Ok(Epingle::new(
                    ctx,
                    image,
                    None,
                    None,
                    pixels_par_point,
                    zone,
                    ecran,
                ));
            }
        };
        sortie.verifier(configuration)?;
        Ok(Epingle::de_la_sortie(
            ctx,
            sortie,
            document,
            pixels_par_point,
            zone,
            ecran,
        ))
    }

    /// L'épingle d'une zone annotée sur l'écran figé (ADR 0060), là où elle était : à sa
    /// taille, son coin en `coin`, en points d'egui. Elle recouvre exactement ce qu'elle
    /// montre, aussi grande soit-elle.
    pub fn a_sa_place(
        ctx: &egui::Context,
        sortie: Sortie,
        document: PathBuf,
        pixels_par_point: f32,
        coin: egui::Pos2,
    ) -> Epingle {
        let document = Some(document);
        let mut epingle =
            Epingle::de_la_sortie(ctx, sortie, document, pixels_par_point, None, None);
        epingle.position = Some([coin.x, coin.y]);
        epingle
    }

    pub fn titre(&self) -> String {
        Ephemere::Epingle.titre(self.numero)
    }

    pub fn identifiant(&self) -> ViewportId {
        ViewportId::from_hash_of(("epingle", self.numero))
    }

    /// Sa taille, en points.
    pub fn taille(&self) -> Vec2 {
        let mut taille = self.reelle * self.echelle;
        taille.x = (taille.x * self.bureau.volet()).max(1.);
        taille
    }

    /// Sa fenêtre : sans bordure, au-dessus de tout, hors de la barre des tâches, à la taille
    /// de l'image. egui la redimensionne, la montre ou la cache, et la rend traversable,
    /// quand cela change.
    fn constructeur(&self, visible: bool) -> ViewportBuilder {
        let base = ViewportBuilder::default()
            .with_title(self.titre())
            .with_transparent(self.allure.contours && !cfg!(target_os = "windows"))
            .with_app_id(plateforme::APPLICATION)
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_always_on_top()
            .with_inner_size(self.taille())
            .with_visible(visible)
            .with_mouse_passthrough(self.allure.verrouillee);
        // Sous Wayland, « pas redimensionnable » fige pour de bon la taille de l'ouverture.
        let base = if cfg!(target_os = "linux") {
            base.with_min_inner_size(self.taille())
                .with_max_inner_size(self.taille())
        } else {
            base
        };
        match self.position {
            Some([x, y]) => base.with_position(egui::pos2(x, y)),
            None => base,
        }
    }

    fn indiquer(&mut self, texte: String) {
        self.indication = Some((texte, Instant::now()));
    }

    /// Change sa taille, bornée ; rend vrai si elle a changé.
    fn mettre_a_l_echelle(&mut self, echelle: f32) -> bool {
        let echelle = borner(echelle, self.reelle);
        if (echelle - self.echelle).abs() < f32::EPSILON {
            return false;
        }
        plateforme::retenir_le_coin(&self.titre(), &mut self.suivi);
        self.echelle = echelle;
        self.forme_a_refaire = PASSES_DE_LA_FORME;
        self.indiquer((tr().commun.pourcent)((echelle * 100.0).round()));
        true
    }

    /// Change son opacité, bornée ; rend vrai si elle a changé.
    fn regler_l_opacite(&mut self, opacite: f32) -> bool {
        let opacite = opacite.clamp(OPACITE_MIN, 1.0);
        if (opacite - self.allure.opacite).abs() < f32::EPSILON {
            return false;
        }
        self.allure.opacite = opacite;
        self.forme_a_refaire = PASSES_DE_LA_FORME;
        let pourcent = (tr().commun.pourcent)((opacite * 100.0).round());
        self.indiquer((tr().epingle.opacite_de)(&pourcent));
        true
    }

    /// Fait `action` : ce qui ne regarde qu'elle se fait ici ; le reste se demande à la
    /// fenêtre principale.
    pub fn agir(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        action: Action,
    ) {
        match action {
            Action::Copier => self.copier(ctx, configuration),
            Action::Annoter => self.demandes.annoter |= self.document.is_some(),
            Action::Taille(p) => {
                self.mettre_a_l_echelle(f32::from(p) / 100.0);
            }
            Action::Opacite(p) => {
                self.regler_l_opacite(f32::from(p) / 100.0);
            }
            Action::Coins => self.allure.coins = !self.allure.coins,
            Action::Bordure => self.allure.bordure = !self.allure.bordure,
            Action::Ombre => self.allure.ombre = !self.allure.ombre,
            Action::Verrouiller => self.allure.verrouillee = true,
            Action::MasquerTout => self.demandes.masquer = true,
            Action::Fermer => self.demandes.fermer = true,
        }
        self.forme_a_refaire = PASSES_DE_LA_FORME;
    }

    /// Copie l'image aplatie, avec le filigrane de la copie ; ce qui en sort se lit sur elle.
    fn copier(&mut self, ctx: &egui::Context, configuration: &configuration::Partage) {
        let Some(sortie) = &self.sortie else {
            if let Some(i) = &self.bureau.image {
                let resultat = (|| {
                    if !self.bureau.autorisee(configuration) {
                        return Err(tr().recette.confidentiel.to_owned());
                    }
                    let copie = configuration.tampon(SortieDeLImage::Copie);
                    let enregistrement = configuration.tampon(SortieDeLImage::Enregistrement);
                    let image = if copie.meme_image(&enregistrement) {
                        i.as_ref().clone()
                    } else {
                        copie.poser(i)?
                    };
                    crate::appli::partage::verifier_sortie(configuration, None, &image)?;
                    plateforme::copier_image_en_memoire(ctx, &image)
                })();
                if let Err(e) = resultat {
                    self.message = Some(Message::signaler(e))
                }
            }
            return;
        };
        let tampon = configuration.tampon(SortieDeLImage::Copie);
        self.message = Some(match sortie.copier_controlee(ctx, configuration) {
            Ok(texte) if tampon.alerte() => Message::signaler(texte),
            Ok(texte) => Message::dire(texte),
            Err(e) => Message::signaler((tr().commun.impossible_de_copier)(&e)),
        });
    }

    /// Le menu de son clic droit.
    fn menu(&self, capacites: Capacites) -> Vec<ElementDeMenu> {
        menu(
            self.numero,
            &self.allure,
            self.echelle,
            self.sortie.is_some() || self.bureau.image.is_some(),
            self.document.is_some(),
            capacites,
        )
    }
}

/// Une épingle, partagée avec sa fenêtre.
pub type Partagee = Arc<Mutex<Epingle>>;

/// Ce que le menu de l'icône et l'accueil disent des épingles : combien, combien
/// verrouillées, masquées ou non.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Etat {
    pub nombre: usize,
    pub verrouillees: usize,
    pub masquees: bool,
}

/// Les épingles posées, de la plus ancienne à la plus récente.
#[derive(Default)]
pub struct Epingles {
    epingles: Vec<Partagee>,
    suivant: u64,
    masquees: bool,
    /// Elles étaient visibles à la passe d'avant : cachées le temps d'une capture, Windows
    /// réécrit leur style quand elles reparaissent.
    visibles: bool,
    prochain_suivi: Option<Instant>,
}

impl Epingles {
    /// Pose une épingle nouvelle ; les épingles masquées reparaissent avec elle.
    pub fn poser(&mut self, mut epingle: Epingle) {
        epingle.numero = self.suivant;
        self.suivant += 1;
        self.epingles.push(Arc::new(Mutex::new(epingle)));
        self.masquer(false);
    }

    pub fn etat(&self) -> Etat {
        Etat {
            nombre: self.epingles.len(),
            verrouillees: self
                .epingles
                .iter()
                .filter(|e| verrou(e).allure.verrouillee)
                .count(),
            masquees: self.masquees,
        }
    }

    /// Des épingles se montrent : la capture doit d'abord les cacher.
    pub fn a_l_ecran(&self) -> bool {
        !self.epingles.is_empty() && !self.masquees
    }

    /// Les cache toutes, ou les remontre. Sous Windows, leur style est réécrit quand elles
    /// paraissent : leur forme est à refaire.
    pub fn masquer(&mut self, oui: bool) {
        if self.masquees != oui {
            self.masquees = oui;
            self.reparaitre();
        }
    }

    /// Leur forme est à refaire : elles viennent de reparaître.
    pub fn reparaitre(&self) {
        for epingle in &self.epingles {
            verrou(epingle).forme_a_refaire = PASSES_DE_LA_FORME;
        }
    }

    /// Les rend toutes aux clics.
    pub fn deverrouiller(&mut self) {
        for epingle in &self.epingles {
            let mut epingle = verrou(epingle);
            if epingle.allure.verrouillee {
                epingle.allure.verrouillee = false;
                epingle.forme_a_refaire = PASSES_DE_LA_FORME;
            }
        }
    }

    /// Fait `action` sur l'épingle `numero` — un choix de son menu du système.
    pub fn agir(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        numero: u64,
        action: Action,
    ) {
        if let Some(epingle) = self.epingles.iter().find(|e| verrou(e).numero == numero) {
            let mut epingle = verrou(epingle);
            epingle.agir(ctx, configuration, action);
            ctx.request_repaint_of(epingle.identifiant());
        }
    }

    /// Lit ce que les épingles ont demandé depuis la dernière passe : fermer l'une,
    /// masquer toutes ; rend le document qu'*Annoter* ouvre.
    pub fn suivre(&mut self) -> Option<PathBuf> {
        let mut annoter = None;
        let mut masquer = false;
        self.epingles.retain(|epingle| {
            let mut epingle = verrou(epingle);
            let demandes = std::mem::take(&mut epingle.demandes);
            if demandes.annoter {
                annoter = epingle.document.clone();
            }
            masquer |= demandes.masquer;
            !demandes.fermer
        });
        if masquer {
            self.masquer(true);
        }
        annoter
    }

    /// Montre chaque épingle pour cette passe — eframe ferme la fenêtre de celle qu'on ne
    /// montre pas —, visible ou cachée, lui redonne sa forme si elle est à refaire, et le
    /// clavier à la plus récente. Rend vrai s'il faut une autre passe.
    pub fn montrer(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
        visibles: bool,
    ) -> bool {
        self.reception(ctx, configuration);
        let visibles = visibles && !self.masquees;
        if visibles {
            self.suivre_cibles(ctx);
        }
        let confidentiel = configuration.profils().confidentiel();
        if visibles && !self.visibles {
            self.reparaitre();
        }
        self.visibles = visibles;
        let capacites = Capacites::du_systeme();
        let mut encore = false;
        for epingle in &self.epingles {
            if visibles && !confidentiel {
                encore |= atelier::montrer_palette(ctx, epingle);
            }
            let visibles = visibles && {
                let e = verrou(epingle);
                !e.bureau.masquee
                    && !e.bureau.suspendue
                    && !(confidentiel && e.bureau.image.is_some())
            };
            let (identifiant, constructeur, titre, allure, refaire, focaliser) = {
                let mut e = verrou(epingle);
                let refaire = e.forme_a_refaire > 0;
                e.forme_a_refaire = e.forme_a_refaire.saturating_sub(1);
                let focaliser = visibles && e.focaliser > 0;
                if visibles {
                    e.focaliser = e.focaliser.saturating_sub(1);
                }
                encore |= refaire || focaliser;
                let titre = e.titre();
                let taille = [f64::from(e.taille().x), f64::from(e.taille().y)];
                encore |= plateforme::tenir_la_taille(&titre, taille, &mut e.suivi);
                if let Some([x, y]) = e.position {
                    let place = [f64::from(x), f64::from(y)];
                    encore |= plateforme::tenir_a(&titre, place, true, &mut e.suivi);
                }
                if e.montree != visibles {
                    e.forme_a_refaire = PASSES_DE_LA_FORME;
                    if plateforme::montrer_une_epingle(&titre, visibles) {
                        e.montree = visibles;
                    } else {
                        encore = true;
                    }
                }
                (
                    e.identifiant(),
                    e.constructeur(visibles),
                    titre,
                    e.allure,
                    refaire,
                    focaliser,
                )
            };
            let (partagee, configuration) = (Arc::clone(epingle), configuration.clone());
            ctx.show_viewport_deferred(identifiant, constructeur, move |ui, _| {
                dessiner(ui, &partagee, &configuration, capacites);
            });
            if refaire && visibles {
                plateforme::epingle_par_titre(&titre, &allure);
            }
            if focaliser {
                ctx.send_viewport_cmd_to(identifiant, ViewportCommand::Focus);
            }
        }
        encore
    }
}

/// Ce que la molette, le pincement et le clavier ont fait à cette passe.
struct Saisie {
    copier: bool,
    echap: bool,
    fermee: bool,
    zoom: f32,
    defilement: f32,
    alt: bool,
    deplacement: Vec2,
    present: bool,
}

fn saisie(ctx: &egui::Context) -> Saisie {
    ctx.input(|i| {
        let pas = if i.modifiers.shift { 10.0 } else { 1.0 };
        let mut deplacement = Vec2::ZERO;
        for (touche, sens) in [
            (egui::Key::ArrowLeft, vec2(-1.0, 0.0)),
            (egui::Key::ArrowRight, vec2(1.0, 0.0)),
            (egui::Key::ArrowUp, vec2(0.0, -1.0)),
            (egui::Key::ArrowDown, vec2(0.0, 1.0)),
        ] {
            if i.key_pressed(touche) {
                deplacement += sens * pas;
            }
        }
        let defilement = i.smooth_scroll_delta;
        Saisie {
            copier: i.events.iter().any(|e| matches!(e, egui::Event::Copy)),
            echap: i.key_pressed(egui::Key::Escape),
            fermee: i.viewport().close_requested(),
            zoom: i.zoom_delta(),
            defilement: defilement.y + defilement.x,
            alt: i.modifiers.alt,
            deplacement,
            present: i.pointer.has_pointer(),
        }
    })
}

/// La passe de la fenêtre d'une épingle.
fn dessiner(
    ui: &mut egui::Ui,
    partagee: &Mutex<Epingle>,
    configuration: &configuration::Partage,
    capacites: Capacites,
) {
    let ctx = ui.ctx().clone();
    let entree = saisie(&ctx);
    let mut epingle = verrou(partagee);
    let zone = ui.max_rect();
    if let Some(p) = ctx.input(|i| i.viewport().outer_rect) {
        epingle.bureau.derniere_position = Some(p.min.into());
    }
    let id = Id::unique(("epingle", epingle.numero));
    let peintre = ui.painter().clone();
    if cfg!(target_os = "windows") && epingle.allure.contours {
        peintre.rect_filled(zone, 0, Color32::from_rgb(255, 0, 255));
    }
    let texture = epingle.bureau.traces.as_ref().unwrap_or(&epingle.texture);
    egui::Image::new(egui::load::SizedTexture::new(texture.id(), zone.size()))
        .uv(Rect::from_min_max(
            egui::Pos2::ZERO,
            egui::pos2(epingle.bureau.volet(), 1.),
        ))
        .paint_at(ui, zone);
    if epingle.allure.bordure && !capacites.bordure_du_systeme {
        // Ses coins, si le système les arrondit : la bordure en suit le bord.
        let rayon = if epingle.allure.coins && capacites.coins {
            plateforme::RAYON_DES_CARTES
        } else {
            0
        };
        peintre.rect_stroke(
            zone,
            CornerRadius::same(rayon),
            Stroke::new(1.0, Color32::from_gray(140)),
            StrokeKind::Inside,
        );
    }

    let fond = ui.interact(zone, id, Sense::click_and_drag());
    fond.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr().epingle.glisse_pour_deplacer));
    if fond.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if fond.hovered() {
        ctx.set_cursor_icon(CursorIcon::Grab);
    }
    if fond.double_clicked() {
        epingle.agir(&ctx, configuration, Action::Annoter);
    }

    // La molette et le pincement, sur l'épingle survolée seulement.
    let survolee = ui.rect_contains_pointer(zone) && entree.present;
    if survolee {
        if entree.alt && capacites.opacite && entree.defilement != 0.0 {
            let opacite = epingle.allure.opacite + entree.defilement * OPACITE_PAR_POINT;
            epingle.regler_l_opacite(opacite);
        } else {
            let facteur = entree.zoom * (entree.defilement * ZOOM_PAR_POINT).exp();
            if (facteur - 1.0).abs() > f32::EPSILON {
                let echelle = epingle.echelle * facteur;
                epingle.mettre_a_l_echelle(echelle);
            }
        }
    }
    if entree.deplacement != Vec2::ZERO
        && !plateforme::decaler(&epingle.titre(), entree.deplacement.into())
        && let Some(cadre) = ctx.input(|i| i.viewport().outer_rect)
    {
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(
            cadre.min + entree.deplacement,
        ));
    }
    if entree.copier {
        epingle.agir(&ctx, configuration, Action::Copier);
    }
    if entree.echap || entree.fermee {
        epingle.agir(&ctx, configuration, Action::Fermer);
    }

    // Au survol, le bouton qui ferme — si elle est assez grande pour qu'il n'en cache pas
    // l'essentiel.
    let t = ctx.animate_bool_with_time(id.with("survol"), survolee, apparence::duree(0.12));
    if t > 0.0 && zone.width().min(zone.height()) >= ASSEZ_GRANDE {
        let place = Rect::from_min_size(zone.min + Vec2::splat(RETRAIT), Vec2::splat(carte::ROND));
        let fermer = format!("{} ({})", tr().commun.fermer, tr().commun.touche_echap);
        if carte::rond(ui, id.with("fermer"), place, Icone::Fermer, &fermer, t).clicked() {
            epingle.agir(&ctx, configuration, Action::Fermer);
        }
    }

    // Ce que la molette vient de régler, ou ce qu'une copie a donné.
    let maintenant = Instant::now();
    let restant = epingle
        .message
        .as_ref()
        .and_then(|m| {
            let duree = Duration::from_secs(if m.erreur { 12 } else { 5 });
            duree.checked_sub(m.depuis.elapsed()).map(|r| (m, r))
        })
        .map(|(m, r)| (m.texte.clone(), m.erreur, r));
    let indication = epingle.indication.as_ref().and_then(|(texte, depuis)| {
        INDICATION
            .checked_sub(maintenant.saturating_duration_since(*depuis))
            .map(|r| (texte.clone(), false, r))
    });
    if let Some((texte, echec, reste)) = indication.or(restant)
        && zone.height() >= ASSEZ_GRANDE
    {
        carte::bandeau(ui, zone, &texte, echec, 1.0);
        ctx.request_repaint_after(reste);
    }

    // Le menu du clic droit : celui du système, sans le verrou de l'épingle — il ne rend la
    // main qu'une fois fermé —, ou celui d'egui.
    let menu =
        (fond.secondary_clicked() || fond.context_menu_opened()).then(|| epingle.menu(capacites));
    let titre = epingle.titre();
    let a_dire = epingle.demandes != Demandes::default() || epingle.forme_a_refaire > 0;
    drop(epingle);
    if let Some(menu) = &menu {
        if capacites.menu_du_systeme {
            if fond.secondary_clicked()
                && let Err(e) = plateforme::menu_contextuel(&titre, menu)
            {
                verrou(partagee).message = Some(Message::signaler(e));
            }
        } else {
            let mut choisi = None;
            fond.context_menu(|ui| choisi = menu_d_egui(ui, menu));
            if let Some((_, action)) = choisi.as_deref().and_then(depuis_le_menu) {
                verrou(partagee).agir(&ctx, configuration, action);
            }
        }
    }
    if a_dire || menu.is_some() {
        ctx.request_repaint_of(ViewportId::ROOT);
    }
}

/// Le menu d'egui d'un clic droit : rend l'identifiant du choix fait. Celui d'une carte de
/// la pile s'en sert aussi (issue #60).
pub(crate) fn menu_d_egui(ui: &mut egui::Ui, elements: &[ElementDeMenu]) -> Option<String> {
    let mut choisi = None;
    for element in elements {
        match element {
            ElementDeMenu::Choix {
                id,
                texte,
                coche,
                actif,
                ..
            } => {
                // Une case, pour ce qui se coche : la sélection d'egui, bleu sur bleu, se lit
                // mal dans un menu.
                let reponse = match *coche {
                    Some(mut coche) => {
                        ui.add_enabled(*actif, egui::Checkbox::new(&mut coche, texte.as_str()))
                    }
                    None => ui.add_enabled(*actif, egui::Button::new(texte.as_str())),
                };
                if reponse.clicked() {
                    choisi = Some(id.clone());
                    ui.close();
                }
            }
            ElementDeMenu::Sous { texte, elements } => {
                ui.menu_button(texte.as_str(), |ui| {
                    if let Some(id) = menu_d_egui(ui, elements) {
                        choisi = Some(id);
                    }
                });
            }
            ElementDeMenu::Separateur => {
                ui.separator();
            }
        }
    }
    choisi
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choix(elements: &[ElementDeMenu]) -> Vec<(String, Option<bool>)> {
        let mut tous = Vec::new();
        for element in elements {
            match element {
                ElementDeMenu::Choix { id, coche, .. } => tous.push((id.clone(), *coche)),
                ElementDeMenu::Sous { elements, .. } => tous.extend(choix(elements)),
                ElementDeMenu::Separateur => {}
            }
        }
        tous
    }

    /// Chaque choix du menu revient à son épingle et à son action par son identifiant : c'est
    /// tout ce que rend le menu du système. Un identifiant d'ailleurs — celui du menu de
    /// l'icône — n'est pas pris pour un choix d'épingle.
    #[test]
    fn chaque_choix_du_menu_revient_a_son_epingle() {
        let tout = Capacites {
            opacite: true,
            coins: true,
            ombre: true,
            bordure_du_systeme: true,
            menu_du_systeme: true,
        };
        let elements = menu(42, &Allure::default(), 1.0, true, true, tout);
        let ids = choix(&elements);
        assert_eq!(ids.len(), 2 + TAILLES.len() + OPACITES.len() + 6);
        for (id, _) in &ids {
            let (numero, action) = depuis_le_menu(id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(numero, 42);
            assert_eq!(&identifiant_de_menu(numero, action), id);
        }
        // Sans le préfixe, un identifiant n'est pas d'une épingle, même s'il en a la forme.
        for etranger in [
            "",
            "1",
            "3:fermer",
            "capture-craft-epingle",
            "capture-craft-epingle-3:fermer",
            "capture-craft-epingle:x:fermer",
        ] {
            assert_eq!(depuis_le_menu(etranger), None, "{etranger}");
        }
        assert_eq!(depuis_le_menu("capture-craft-epingle:3:taille-x"), None);
    }

    /// Une carte, un fichier ou le presse-papiers s'épinglent sans aperçu : le profil qui
    /// bloque, ou Confidentiel, renvoie vers l'éditeur (ADR 0069). Sous un autre, rien ne
    /// change.
    #[test]
    fn rien_ne_s_epingle_sans_le_controle_que_le_profil_exige() {
        let ctx = egui::Context::default();
        let racine = std::env::temp_dir().join(format!("ccraft-epingle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let image = ImageRvba::new(40, 30, vec![200; 40 * 30 * 4]).unwrap();
        let entree = bibliotheque::Bibliotheque::a(racine.clone())
            .ranger(
                &image,
                ccraft_coeur::Horodatage::new(2026, 12, 1, 14, 2, 11).unwrap(),
                ccraft_coeur::Provenance {
                    date: "2026-12-01T14:02:11+01:00".into(),
                    application: Some("Code".into()),
                    fenetre: None,
                },
                &configuration::Tampon::AUCUN,
            )
            .unwrap();
        let ordinaire = ccraft_coeur::Configuration::default();
        let mut bloquant = ordinaire.clone();
        bloquant.profils.liste[bloquant.profils.actif]
            .partage
            .lecture = true;
        let mut confidentiel = ordinaire.clone();
        confidentiel.profils.actif = ccraft_coeur::CONFIDENTIEL;
        for (reglages, permis) in [(ordinaire, true), (bloquant, false), (confidentiel, false)] {
            let partage = configuration::Partage::depuis(Ok(racine.join("reglages.json")));
            partage.appliquer(reglages).unwrap();
            for depuis in [
                AEpingler::Capture(&entree),
                AEpingler::Fichier(&entree.visible),
                AEpingler::Image(&image),
            ] {
                let faite = Epingle::controlee(&ctx, depuis, &partage, 1.0, None, None);
                assert_eq!(faite.is_ok(), permis);
                if let Err(e) = faite {
                    assert_eq!(e, tr().partage.verification_requise);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Le menu coche la taille et l'opacité en cours, et l'allure telle qu'elle est ; il
    /// n'offre que ce que le système sait faire, et ni *Copier* ni *Annoter* sans de quoi.
    #[test]
    fn le_menu_dit_l_etat_et_n_offre_que_ce_qui_se_fait() {
        let tout = Capacites::du_systeme();
        let allure = Allure {
            contours: false,
            coins: false,
            bordure: true,
            ombre: true,
            opacite: 0.6,
            verrouillee: false,
        };
        let coches: Vec<_> = choix(&menu(1, &allure, 1.5, false, false, tout))
            .into_iter()
            .filter(|(_, coche)| *coche == Some(true))
            .map(|(id, _)| depuis_le_menu(&id).unwrap().1)
            .collect();
        let mut attendues = vec![Action::Taille(150)];
        if tout.opacite {
            attendues.push(Action::Opacite(60));
        }
        attendues.push(Action::Bordure);
        if tout.ombre {
            attendues.push(Action::Ombre);
        }
        assert_eq!(coches, attendues);

        let linux = Capacites {
            opacite: false,
            coins: false,
            ombre: false,
            bordure_du_systeme: false,
            menu_du_systeme: false,
        };
        let actions: Vec<_> = choix(&menu(1, &allure, 1.0, false, false, linux))
            .into_iter()
            .map(|(id, _)| depuis_le_menu(&id).unwrap().1)
            .collect();
        for absente in [
            Action::Copier,
            Action::Annoter,
            Action::Coins,
            Action::Ombre,
            Action::Opacite(100),
        ] {
            assert!(
                !actions.contains(&absente),
                "{absente:?} offerte : {actions:?}"
            );
        }
        for presente in [Action::Bordure, Action::Verrouiller, Action::Fermer] {
            assert!(actions.contains(&presente), "{presente:?} absente");
        }
    }

    /// Une capture Rétina s'épingle à la taille qu'elle avait à l'écran ; une épingle
    /// nouvelle tient dans sa zone, et se centre dedans.
    #[test]
    fn une_epingle_nouvelle_a_sa_taille_d_ecran_et_tient_dans_sa_zone() {
        let reelle = taille_reelle(2880, 1800, 2.0);
        assert_eq!(reelle, vec2(1440.0, 900.0));
        assert_eq!(echelle_de_depart(vec2(400.0, 300.0), None), 1.0);
        assert_eq!(
            echelle_de_depart(vec2(400.0, 300.0), Some(vec2(1440.0, 875.0))),
            1.0
        );
        let echelle = echelle_de_depart(reelle, Some(vec2(1440.0, 875.0)));
        let taille = reelle * echelle;
        assert!(taille.x <= 1440.0 * 0.8 + 0.01 && taille.y <= 875.0 * 0.8 + 0.01);
        assert!((taille.y - 700.0).abs() < 0.01, "{taille:?}");
        let zone = Rect::from_min_size(egui::pos2(1440.0, 25.0), vec2(1440.0, 875.0));
        assert_eq!(au_centre(zone, vec2(400.0, 300.0)), [1960.0, 313.0]);
        // Une densité absente ou absurde ne fait pas une épingle infinie.
        assert_eq!(taille_reelle(10, 10, 0.0), vec2(10.0, 10.0));
        assert_eq!(taille_reelle(10, 10, f32::NAN), vec2(10.0, 10.0));
    }

    /// Une épingle reste saisissable — jamais un côté sous 24 points —, et sa fenêtre ne
    /// dépasse jamais ce que le rendu sait peindre.
    #[test]
    fn l_echelle_reste_dans_ses_bornes() {
        let normale = vec2(800.0, 600.0);
        assert_eq!(borner(0.01, normale), ECHELLE_MIN);
        assert_eq!(borner(10.0, normale), ECHELLE_MAX);
        assert_eq!(borner(f32::NAN, normale), 1.0);
        let minuscule = vec2(8.0, 4.0);
        assert_eq!(borner(1.0, minuscule) * 4.0, 24.0);
        let immense = vec2(12000.0, 300.0);
        assert!(borner(1.0, immense) * 12000.0 <= COTE_MAX + 0.01);
        // Un ruban : trop long pour sa largeur minimale. La longueur l'emporte.
        let ruban = vec2(20000.0, 2.0);
        assert!(borner(1.0, ruban) * 20000.0 <= COTE_MAX + 0.01);
    }
}
