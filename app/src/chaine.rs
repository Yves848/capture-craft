//! La chaîne — issue #8 : le raccourci fige les écrans, on trace une zone, la capture entre
//! dans la bibliothèque, une vignette paraît dans un coin ; de là on la copie, on la glisse,
//! on l'annote.
//!
//! L'application vit en tâche de fond : son icône est dans la barre des menus (macOS) ou la
//! zone de notification (Windows), et on la quitte depuis son menu. La fenêtre principale
//! d'eframe sert deux fois : à l'accueil, montré à chaque lancement — l'état du raccourci,
//! la bibliothèque, ce qui a échoué —, puis à la vignette. C'est elle qui porte la vignette
//! parce que le glisser-déposer a besoin de la fenêtre du système, et qu'eframe ne la donne
//! que pour celle-là. Les fenêtres de sélection et l'éditeur sont des fenêtres filles,
//! « différées » (voir `selection.rs`) : leur état est partagé derrière un verrou, et elles
//! réveillent la fenêtre principale quand elles ont quelque chose à lui dire.
//!
//! Fenêtre principale cachée, eframe n'appelle que [`eframe::App::logic`] : le raccourci et
//! le menu s'y traitent, et la capture s'y fait.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ccraft_coeur::{Horodatage, Provenance, RectPx, SortieDeLImage, encoder_png};
use chrono::{DateTime, Datelike, Local, SecondsFormat, Timelike};
use eframe::egui::{
    self, Align, CornerRadius, CursorIcon, Frame, Layout, Margin, Rect, RichText, Sense,
    TextureOptions, Vec2, ViewportCommand, ViewportId, WindowLevel,
};

use crate::apparence;
use crate::appli::Appli;
use crate::bibliotheque::{self, Bibliotheque, Entree, Sortie};
use crate::capture::geometrie::{
    ecran_sous, est_unie, fenetre_montree, reduire, rogner, zone_dans_le_repere,
};
use crate::capture::{self, Capteur, Ecran, Fenetre};
use crate::composants;
use crate::configuration::{self, Tampon};
use crate::gestionnaire::{Gestionnaire, Requete};
use crate::icone_application;
use crate::icones::{self, Icone};
use crate::plateforme::{self, ActionDuMenu, BarreDesMenus, Pose};
use crate::raccourci::{self, Raccourci};
use crate::reglages::{self, FenetreDesReglages};
use crate::selection::{self, Action, EcranFige, Partage, verrou};

/// La taille de l'accueil, en points : le texte de Windows et de GNOME est plus grand que
/// celui de macOS, leurs boutons plus hauts. Une ligne de plus que sans filigrane, qui dit
/// où il se pose.
pub fn taille_de_l_accueil() -> [f32; 2] {
    match apparence::Systeme::choisi() {
        apparence::Systeme::MacOs => [520.0, 356.0],
        apparence::Systeme::Windows => [580.0, 378.0],
        apparence::Systeme::Linux => [600.0, 388.0],
    }
}
/// Le plus grand côté de la vignette affichée, en points.
const VIGNETTE: [f32; 2] = [280.0, 172.0];
/// Le temps qu'on laisse à la fenêtre principale pour disparaître avant de capturer : sans
/// lui, l'accueil ou la vignette d'avant entreraient dans l'image (Windows ne les exclut
/// pas de la capture).
const DISPARITION: Duration = Duration::from_millis(250);
/// La clé du bouton Copier de la vignette, qui confirme la copie d'une coche.
const COPIE: &str = "copier-vignette";
/// Le nombre de passes pendant lesquelles on cherche à poser les fenêtres de sélection
/// au-dessus de tout, avant de dire qu'on n'y est pas arrivé : une seconde environ.
const LIMITE_DE_POSE: u32 = 60;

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
}

/// L'instant, pour nommer la capture (ADR 0011) et dater sa provenance.
fn instant(maintenant: &DateTime<Local>) -> (Horodatage, String) {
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
        avertissements.extend(prise.avertissements.iter().map(|a| format!("{nom} : {a}")));
        match prise.image {
            Ok(image) => ecrans.push(EcranFige::new(prise.ecran, image, &fenetres)),
            Err(e) => echecs.push(format!("{nom} : {e}")),
        }
    }
    if ecrans.is_empty() {
        return Err(format!(
            "Aucun écran n'a pu être capturé — {}",
            echecs.join(" ; ")
        ));
    }
    if ecrans.iter().all(|e| est_unie(&e.image)) {
        return Err(format!(
            "Le système n'a rendu que des images unies ({}) : il refuse sans doute la capture \
             sans le dire. Aucune image n'a été gardée. {}",
            capteur.nom(),
            autorisation.detail
        ));
    }
    avertissements.extend(echecs.into_iter().map(|e| format!("non capturé — {e}")));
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
    })
}

/// Découpe la zone choisie sur l'écran `indice`, relève sa provenance, et la range — son
/// image visible avec le filigrane `tampon` (ADR 0020).
///
/// `choisie` : le rang, dans [`Preparation::fenetres`], de la fenêtre qu'on a prise en mode
/// fenêtre. C'est elle qui fait la provenance ; d'une zone tracée, c'est la fenêtre qu'elle
/// montre le plus.
pub fn ranger_la_zone(
    preparation: &Preparation,
    indice: usize,
    zone: RectPx,
    choisie: Option<usize>,
    bibliotheque: &Bibliotheque,
    tampon: &Tampon,
) -> Result<Entree, String> {
    let fige = preparation.ecrans.get(indice).ok_or("écran inconnu")?;
    let image = rogner(&fige.image, zone)?;
    let fenetre = match choisie {
        Some(rang) => preparation.fenetres.get(rang),
        None => fige.ecran.cadre.and_then(|cadre| {
            let taille = [fige.image.largeur(), fige.image.hauteur()];
            fenetre_montree(
                zone_dans_le_repere(zone, taille, cadre),
                &preparation.fenetres,
            )
        }),
    };
    let provenance = Provenance {
        date: preparation.date.clone(),
        application: fenetre.and_then(|f| f.application.clone()),
        fenetre: fenetre.and_then(|f| f.titre.clone()),
    };
    bibliotheque.ranger(&image, preparation.quand, provenance, tampon)
}

struct Message {
    texte: String,
    erreur: bool,
    depuis: Instant,
}

/// La vignette d'une capture rangée.
struct Vignette {
    entree: Entree,
    sortie: Sortie,
    texture: egui::TextureHandle,
    /// L'image qui suit le pointeur pendant le glisser, en PNG.
    apercu: Vec<u8>,
    ecran: Ecran,
    /// La configuration avec laquelle l'image visible a été écrite : un autre filigrane la
    /// fait réécrire avant qu'on la copie ou la glisse.
    generation: u64,
}

impl Vignette {
    fn new(
        ctx: &egui::Context,
        entree: Entree,
        ecran: Ecran,
        configuration: &configuration::Partage,
    ) -> Result<Vignette, String> {
        let generation = configuration.generation();
        let sortie = bibliotheque::sortie(
            &entree,
            &configuration.tampon(SortieDeLImage::Enregistrement),
        )?;
        let (texture, apercu) = Vignette::images(ctx, &sortie)?;
        Ok(Vignette {
            entree,
            sortie,
            texture,
            apercu,
            ecran,
            generation,
        })
    }

    fn images(
        ctx: &egui::Context,
        sortie: &Sortie,
    ) -> Result<(egui::TextureHandle, Vec<u8>), String> {
        let affichee = reduire(&sortie.image, 720);
        let texture = ctx.load_texture(
            "vignette",
            egui::ColorImage::from_rgba_unmultiplied(
                [affichee.largeur() as usize, affichee.hauteur() as usize],
                affichee.octets(),
            ),
            TextureOptions::LINEAR,
        );
        let apercu = encoder_png(&reduire(&sortie.image, 192)).map_err(|e| e.to_string())?;
        Ok((texture, apercu))
    }

    /// Relit l'image après un enregistrement de l'éditeur, ou un changement du filigrane —
    /// qui réécrit l'image visible.
    fn relire(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Result<(), String> {
        let generation = configuration.generation();
        self.sortie = bibliotheque::sortie(
            &self.entree,
            &configuration.tampon(SortieDeLImage::Enregistrement),
        )?;
        (self.texture, self.apercu) = Vignette::images(ctx, &self.sortie)?;
        self.generation = generation;
        Ok(())
    }

    /// Relit l'image si le filigrane a changé depuis qu'elle a été écrite.
    fn a_jour(
        &mut self,
        ctx: &egui::Context,
        configuration: &configuration::Partage,
    ) -> Result<(), String> {
        if self.generation == configuration.generation() {
            return Ok(());
        }
        self.relire(ctx, configuration)
    }

    /// La taille de l'image affichée, en points.
    fn taille_image(&self) -> Vec2 {
        let (l, h) = (
            self.sortie.image.largeur() as f32,
            self.sortie.image.hauteur() as f32,
        );
        let echelle = (VIGNETTE[0] / l).min(VIGNETTE[1] / h).min(1.0);
        Vec2::new((l * echelle).max(24.0), (h * echelle).max(24.0))
    }

    fn taille_fenetre(&self) -> Vec2 {
        Vec2::new(
            VIGNETTE[0] + 24.0,
            self.taille_image().y + 24.0 + 10.0 + 30.0 + 22.0,
        )
    }
}

enum Etat {
    Accueil,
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
        depuis_l_accueil: bool,
    },
    Vignette(Box<Vignette>),
}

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
    /// Le tiroir de l'éditeur demande la fenêtre de la bibliothèque (issue #15).
    bibliotheque: bool,
}

/// La bibliothèque, partagée avec sa fenêtre (issue #10).
struct Rayons {
    gestionnaire: Gestionnaire,
    ouvert: bool,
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
    }
    if !rester || rayons.gestionnaire.attend_la_chaine() {
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }
}

/// Dessine l'éditeur dans sa fenêtre, et note ce que la chaîne doit en savoir.
fn dessiner_l_editeur(ui: &mut egui::Ui, partage: &Mutex<Editeur>) {
    let mut editeur = verrou(partage);
    if !editeur.ouvert {
        return;
    }
    let rester = editeur.appli.afficher(ui);
    let mut reveiller = false;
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

pub struct Chaine {
    capteur: Box<dyn Capteur>,
    bibliotheque: Result<Bibliotheque, String>,
    raccourci: Raccourci,
    barre: Result<BarreDesMenus, String>,
    etat: Etat,
    message: Option<Message>,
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
    capture_differee: Option<(Instant, bool)>,
    /// « Quitter » a été demandé : on attend que l'éditeur ait répondu.
    quitter: bool,
    sortie_permise: bool,
    /// L'icône de l'application, en tête de l'accueil ; chargée à son premier affichage.
    icone: Option<egui::TextureHandle>,
}

impl Chaine {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        factice: bool,
        a_ouvrir: Option<PathBuf>,
        densite: Result<(), String>,
    ) -> Chaine {
        let ctx = &cc.egui_ctx;
        apparence::installer(ctx);
        plateforme::dans_le_dock(false);
        plateforme::au_premier_plan();
        let raccourci = Raccourci::installer(ctx);
        let barre = BarreDesMenus::installer(ctx, raccourci::etiquette());
        let mut chaine = Chaine {
            capteur: capture::du_systeme(factice),
            bibliotheque: Bibliotheque::du_systeme(),
            raccourci,
            barre,
            etat: Etat::Accueil,
            message: None,
            editeur: None,
            rayons: None,
            focaliser_la_bibliotheque: 0,
            reglages: None,
            focaliser_les_reglages: 0,
            configuration: configuration::Partage::du_systeme(),
            focaliser_l_editeur: 0,
            icone: None,
            capture_differee: None,
            quitter: false,
            sortie_permise: false,
        };
        if let Err(e) = densite {
            chaine.signaler(e);
        }
        if let Some(chemin) = a_ouvrir {
            chaine.ouvrir_l_editeur(ctx, Some(&chemin));
        }
        chaine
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

    /// Sans icône dans la barre des menus — sous Linux —, rien ne se cache : l'accueil
    /// reste, et c'est en le fermant qu'on quitte.
    fn en_tache_de_fond(&self) -> bool {
        self.barre.is_ok()
    }

    // --- La fenêtre principale ------------------------------------------------------------

    fn racine(ctx: &egui::Context, commande: ViewportCommand) {
        ctx.send_viewport_cmd_to(ViewportId::ROOT, commande);
    }

    fn montrer_l_accueil(&mut self, ctx: &egui::Context) {
        self.etat = Etat::Accueil;
        Chaine::racine(ctx, ViewportCommand::WindowLevel(WindowLevel::Normal));
        Chaine::racine(ctx, ViewportCommand::Decorations(true));
        Chaine::racine(
            ctx,
            ViewportCommand::InnerSize(taille_de_l_accueil().into()),
        );
        Chaine::racine(ctx, ViewportCommand::Visible(true));
        Chaine::racine(ctx, ViewportCommand::Focus);
        plateforme::au_premier_plan();
        ctx.request_repaint();
    }

    fn au_repos(&mut self, ctx: &egui::Context) {
        if !self.en_tache_de_fond() {
            self.montrer_l_accueil(ctx);
            return;
        }
        self.etat = Etat::Repos;
        Chaine::racine(ctx, ViewportCommand::Visible(false));
    }

    fn montrer_la_vignette(&mut self, ctx: &egui::Context) {
        let Etat::Vignette(vignette) = &self.etat else {
            return;
        };
        let taille = vignette.taille_fenetre();
        let zone = vignette.ecran.zone_utile.or(vignette.ecran.cadre);
        Chaine::racine(ctx, ViewportCommand::Decorations(false));
        Chaine::racine(ctx, ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        Chaine::racine(ctx, ViewportCommand::InnerSize(taille));
        if let Some(zone) = zone {
            let coin = capture::geometrie::coin_bas_droit(
                zone,
                [taille.x, taille.y],
                [16.0, 16.0],
                vignette.ecran.unite_par_point,
            );
            let densite = ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0));
            let [x, y] = plateforme::vers_points(coin, densite);
            Chaine::racine(ctx, ViewportCommand::OuterPosition(egui::pos2(x, y)));
        }
        Chaine::racine(ctx, ViewportCommand::Visible(true));
        Chaine::racine(ctx, ViewportCommand::Focus);
        plateforme::au_premier_plan();
        ctx.request_repaint();
    }

    fn racine_visible(&self) -> bool {
        matches!(self.etat, Etat::Accueil | Etat::Vignette(_))
    }

    // --- La capture -------------------------------------------------------------------------

    fn demander_la_capture(&mut self, ctx: &egui::Context) {
        if matches!(self.etat, Etat::Selection { .. }) {
            return;
        }
        let depuis_l_accueil = matches!(self.etat, Etat::Accueil);
        if self.racine_visible() {
            Chaine::racine(ctx, ViewportCommand::Visible(false));
            self.etat = Etat::Repos;
            self.capture_differee = Some((Instant::now() + DISPARITION, depuis_l_accueil));
            ctx.request_repaint_after(DISPARITION);
        } else {
            self.capturer(ctx, depuis_l_accueil);
        }
    }

    fn capturer(&mut self, ctx: &egui::Context, depuis_l_accueil: bool) {
        match preparer(self.capteur.as_ref(), Local::now()) {
            Ok(preparation) => {
                let fenetres: Vec<_> = preparation
                    .ecrans
                    .iter()
                    .map(|fige| Arc::new(Mutex::new(fige.clone())))
                    .collect();
                let poses = vec![Pose::Attendue; fenetres.len()];
                let commun = selection::partage(&preparation.ecrans, preparation.ecran_du_pointeur);
                self.etat = Etat::Selection {
                    preparation,
                    fenetres,
                    commun,
                    passes: 0,
                    poses,
                    depuis_l_accueil,
                };
                plateforme::au_premier_plan();
                Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
            }
            Err(e) => {
                self.signaler(e);
                self.montrer_l_accueil(ctx);
            }
        }
    }

    fn selection(&mut self, ctx: &egui::Context) {
        let Etat::Selection {
            preparation,
            fenetres,
            commun,
            passes,
            poses,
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
            if a_poser && *passes == LIMITE_DE_POSE {
                // Un échec se voit : il sera dit avec la capture.
                for (fenetre, pose) in fenetres.iter().zip(poses.iter()) {
                    let nom = verrou(fenetre).ecran.nom.clone();
                    match pose {
                        Pose::Posee => {}
                        Pose::Attendue => preparation.avertissements.push(format!(
                            "{nom} : la fenêtre de sélection n'a pas été retrouvée pour la poser \
                             au-dessus de la barre des menus"
                        )),
                        Pose::Refusee(detail) => preparation.avertissements.push(format!(
                            "{nom} : la fenêtre de sélection n'a pas pu passer au-dessus de la \
                             barre des menus ({detail})"
                        )),
                    }
                }
            }
        }
        if *passes <= 6 || (a_poser && *passes < LIMITE_DE_POSE) {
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
        let decision = verrou(commun).issue.take();
        match decision {
            Some((indice, Action::Choisie(zone))) => self.choisir(ctx, indice, zone, None),
            Some((indice, Action::Fenetre { zone, rang })) => {
                self.choisir(ctx, indice, zone, Some(rang))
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
            Some((_, Action::Rien)) | None => {}
        }
    }

    fn choisir(
        &mut self,
        ctx: &egui::Context,
        indice: usize,
        zone: RectPx,
        fenetre: Option<usize>,
    ) {
        let Etat::Selection { preparation, .. } = std::mem::replace(&mut self.etat, Etat::Repos)
        else {
            return;
        };
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let rangee = match &self.bibliotheque {
            Ok(bibliotheque) => {
                ranger_la_zone(&preparation, indice, zone, fenetre, bibliotheque, &tampon)
            }
            Err(e) => Err(e.clone()),
        };
        let ecran = preparation.ecrans[indice].ecran.clone();
        // Les fenêtres de sélection se ferment à la fin de cette passe, faute d'y avoir été
        // montrées ; les images des écrans partent avec elles.
        let configuration = self.configuration.clone();
        match rangee.and_then(|entree| Vignette::new(ctx, entree, ecran, &configuration)) {
            Ok(vignette) => {
                self.relire_la_bibliotheque();
                self.relire_le_tiroir();
                self.etat = Etat::Vignette(Box::new(vignette));
                self.message = None;
                if !preparation.avertissements.is_empty() {
                    self.dire(preparation.avertissements.join(" ; "));
                } else if tampon.alerte() {
                    self.signaler(configuration::avec_note("Rangée", &tampon, ""));
                }
                self.montrer_la_vignette(ctx);
            }
            Err(e) => {
                self.signaler(format!("La capture n'a pas pu être rangée — {e}"));
                self.montrer_l_accueil(ctx);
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
                    bibliotheque: false,
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_l_editeur = 3;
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
        let (ouvert, renonce, reecrite, bibliotheque) = {
            let mut editeur = verrou(partage);
            (
                editeur.ouvert,
                std::mem::take(&mut editeur.renonce),
                editeur.reecrite.take(),
                std::mem::take(&mut editeur.bibliotheque),
            )
        };
        if bibliotheque {
            self.ouvrir_la_bibliotheque(ctx);
        }
        if !ouvert {
            // Sa fenêtre se ferme à la prochaine passe complète, faute d'y être montrée.
            self.editeur = None;
            plateforme::dans_le_dock(self.fenetre_ouverte());
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
        if renonce {
            self.quitter = false;
        }
        // Le tiroir de l'éditeur s'est relu de lui-même : c'est l'éditeur qui a écrit.
        if reecrite.is_some() {
            self.relire_la_bibliotheque();
        }
        if let (Some(visible), Etat::Vignette(vignette)) = (reecrite, &mut self.etat)
            && visible == vignette.entree.visible
            && let Err(e) = vignette.relire(ctx, &self.configuration)
        {
            self.signaler(format!("La vignette n'a pas pu relire l'image — {e}"));
        }
    }

    // --- Le menu et la sortie ---------------------------------------------------------------

    fn action_du_menu(&mut self, ctx: &egui::Context, action: ActionDuMenu) {
        match action {
            ActionDuMenu::Capturer => self.demander_la_capture(ctx),
            ActionDuMenu::Bibliotheque => self.ouvrir_la_bibliotheque(ctx),
            ActionDuMenu::Editeur => self.ouvrir_l_editeur(ctx, None),
            ActionDuMenu::Reglages => self.ouvrir_les_reglages(ctx),
            ActionDuMenu::Accueil => {
                self.raccourci.reessayer();
                self.montrer_l_accueil(ctx);
            }
            ActionDuMenu::Quitter => self.quitter(ctx),
        }
    }

    fn quitter(&mut self, ctx: &egui::Context) {
        self.quitter = true;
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
                self.signaler(format!("La bibliothèque ne s'ouvre pas — {e}"));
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
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_la_bibliotheque = 3;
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
            ctx.send_viewport_cmd_to(Gestionnaire::identifiant(), ViewportCommand::Focus);
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Ce que la bibliothèque a fait depuis la dernière fois : fermé, demandé l'éditeur.
    fn suivre_la_bibliotheque(&mut self, ctx: &egui::Context) {
        let Some(partage) = &self.rayons else {
            return;
        };
        let (ouvert, requetes) = {
            let mut rayons = verrou(partage);
            (rayons.ouvert, rayons.gestionnaire.requetes())
        };
        if !ouvert {
            self.rayons = None;
            plateforme::dans_le_dock(self.fenetre_ouverte());
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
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
                    fenetre: FenetreDesReglages::new(ctx, self.configuration.clone()),
                    ouvert: true,
                })));
            }
        }
        plateforme::dans_le_dock(true);
        plateforme::au_premier_plan();
        self.focaliser_les_reglages = 3;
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
        }
    }

    fn fermeture_de_la_racine(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.sortie_permise {
            return;
        }
        if self.en_tache_de_fond() {
            Chaine::racine(ctx, ViewportCommand::CancelClose);
            self.au_repos(ctx);
        } else if self.editeur.is_some() {
            Chaine::racine(ctx, ViewportCommand::CancelClose);
            self.quitter(ctx);
        }
    }

    // --- Les vues ---------------------------------------------------------------------------

    fn accueil(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons(&ctx);
        let touche = raccourci::etiquette();
        let mut capturer = false;
        let mut editeur = false;
        let mut bibliotheque = false;
        let mut reglages = false;
        let mut reessayer = false;
        Frame::new()
            .fill(j.chrome)
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.spacing_mut().item_spacing.y = 10.0;
                // Les réglages, en haut à droite, comme le rouage d'une fenêtre de macOS ou
                // de Windows 11 : dans un `Ui` à part, qui ne déplace rien d'autre.
                let bouton = apparence::mesures().bouton;
                let coin = Rect::from_min_size(
                    egui::pos2(ui.max_rect().right() - bouton.x, ui.max_rect().top()),
                    bouton,
                );
                let mut rouage = ui.new_child(egui::UiBuilder::new().max_rect(coin));
                reglages = composants::bouton_icone(
                    &mut rouage,
                    Icone::Reglages,
                    false,
                    true,
                    reglages::nom(),
                    None,
                )
                .clicked();
                // L'icône de l'application en tête, comme une fenêtre « À propos » de macOS.
                let icone = self.icone.get_or_insert_with(|| {
                    let image = icone_application::rendre(128, icone_application::Variante::Carre);
                    ctx.load_texture(
                        "icone-de-l-application",
                        egui::ColorImage::from_rgba_unmultiplied([128, 128], image.octets()),
                        TextureOptions::LINEAR,
                    )
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    ui.add(egui::Image::new((icone.id(), Vec2::splat(52.0))));
                    ui.vertical(|ui| {
                        ui.add_space(5.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new("Capture-Craft")
                                .size(20.0)
                                .family(egui::FontFamily::Name(apparence::GRAS.into()))
                                .color(j.texte),
                        );
                        ui.label(
                            RichText::new("Capturer, annoter, conserver, retrouver.")
                                .color(j.texte_second),
                        );
                    });
                });
                ui.add_space(6.0);

                let verdict = &self.raccourci.verdict;
                ligne(ui, if verdict.est_pret() { Icone::Coche } else { Icone::Alerte }, !verdict.est_pret(), &verdict.phrase(touche));
                if !verdict.est_pret() {
                    ui.horizontal(|ui| {
                        ui.add_space(30.0);
                        reessayer = composants::bouton_secondaire(ui, "Réessayer").clicked();
                    });
                }
                match &self.bibliotheque {
                    Ok(b) => {
                        ui.horizontal(|ui| {
                            let texte = format!("Bibliothèque : {}", b.racine().display());
                            ligne(ui, Icone::Ouvrir, false, &texte);
                        });
                    }
                    Err(e) => ligne(ui, Icone::Alerte, true, &format!("Bibliothèque introuvable : {e}")),
                }
                if let Some(illisible) = self.configuration.illisible() {
                    ligne(ui, Icone::Alerte, true, &format!("Configuration illisible, aucun filigrane n'est posé : {illisible}"));
                } else if let Some(ou) = filigrane_en_vigueur(&self.configuration) {
                    ligne(ui, Icone::Reglages, false, &format!("Filigrane posé {ou}"));
                }
                if let Err(e) = &self.barre
                    && cfg!(any(target_os = "macos", target_os = "windows"))
                {
                    ligne(ui, Icone::Alerte, true, &format!("Icône de la barre des menus indisponible ({e}) : fermer cette fenêtre quitte Capture-Craft."));
                }
                if let Some(message) = &self.message {
                    ligne(ui, if message.erreur { Icone::Alerte } else { Icone::Coche }, message.erreur, &message.texte);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let note = if self.en_tache_de_fond() {
                        if cfg!(target_os = "macos") {
                            "Capture-Craft reste dans la barre des menus : fermer cette fenêtre ne le quitte pas."
                        } else {
                            "Capture-Craft reste dans la zone de notification : fermer cette fenêtre ne le quitte pas."
                        }
                    } else {
                        "Fermer cette fenêtre quitte Capture-Craft."
                    };
                    ui.label(RichText::new(note).small().color(j.texte_second));
                    ui.add_space(4.0);
                    // Les boutons à droite, comme dans une fenêtre de macOS ou de Windows 11 ;
                    // l'action principale au bout de la rangée sous macOS, en tête sous
                    // Windows. Mêmes fonctions partout, mais chaque système à sa façon.
                    let rangee = Vec2::new(ui.available_width(), apparence::mesures().hauteur_bouton + 4.0);
                    ui.allocate_ui_with_layout(rangee, Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let mut principal = |ui: &mut egui::Ui| {
                            capturer = composants::bouton_principal(
                                ui,
                                Some(Icone::Viseur),
                                "Capturer une zone",
                                true,
                                Some(touche),
                                None,
                            )
                            .clicked();
                        };
                        // De droite à gauche : on lit, de gauche à droite, bibliothèque,
                        // éditeur, capture sous macOS ; capture, éditeur, bibliothèque ailleurs.
                        let mut secondaires = |ui: &mut egui::Ui, ordre: [bool; 2]| {
                            for est_l_editeur in ordre {
                                if est_l_editeur {
                                    editeur = composants::bouton_secondaire(ui, "Ouvrir l'éditeur").clicked();
                                } else {
                                    bibliotheque = composants::bouton_secondaire(ui, "Ouvrir la bibliothèque").clicked();
                                }
                            }
                        };
                        if apparence::mesures().action_principale_au_bout {
                            principal(ui);
                            secondaires(ui, [true, false]);
                        } else {
                            secondaires(ui, [false, true]);
                            principal(ui);
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("Capture : {}", self.capteur.nom()))
                            .small()
                            .color(j.texte_second),
                    );
                });
            });
        if reessayer {
            self.raccourci.reessayer();
        }
        if capturer {
            self.message = None;
            self.demander_la_capture(&ctx);
        }
        if editeur {
            self.ouvrir_l_editeur(&ctx, None);
        }
        if bibliotheque {
            self.ouvrir_la_bibliotheque(&ctx);
        }
        if reglages {
            self.ouvrir_les_reglages(&ctx);
        }
    }

    fn vignette(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons(&ctx);
        let Etat::Vignette(vignette) = &self.etat else {
            return;
        };
        let taille = vignette.taille_image();
        let texture = vignette.texture.id();
        let dimensions = (
            vignette.sortie.image.largeur(),
            vignette.sortie.image.hauteur(),
        );
        let nom = vignette
            .sortie
            .fichier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut copier = ctx.input_mut(|i| {
            i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::C,
            ))
        });
        let mut glisser = false;
        let mut annoter = false;
        let mut fermer = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut indice_glisser = false;
        // Sous Windows 11, la fenêtre a ses coins arrondis et son liseré à elle (DWM).
        let liseret = if apparence::systeme() == apparence::Systeme::Windows {
            egui::Stroke::NONE
        } else {
            composants::liseret(&ctx, j.filet)
        };
        Frame::new()
            .fill(j.chrome)
            .inner_margin(Margin::same(12))
            .stroke(liseret)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.vertical_centered(|ui| {
                    let image = egui::Image::new(egui::load::SizedTexture::new(texture, taille))
                        .corner_radius(CornerRadius::same(6))
                        .sense(Sense::click_and_drag());
                    let reponse = ui.add(image);
                    if reponse.hovered() {
                        ctx.set_cursor_icon(CursorIcon::Grab);
                    }
                    let reponse = composants::infobulle(
                        reponse,
                        "Glisse l'image vers une autre application",
                        None,
                    );
                    glisser |= reponse.drag_started();
                    annoter |= reponse.double_clicked();
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let copie = ctx.format_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        egui::Key::C,
                    ));
                    copier |= composants::bouton_icone_confirme(
                        ui,
                        Icone::Copier,
                        "Copier",
                        Some(&copie),
                        composants::cle(COPIE),
                    )
                    .clicked();
                    let poignee = composants::bouton_icone(
                        ui,
                        Icone::Glisser,
                        false,
                        true,
                        "Glisser vers une autre application",
                        None,
                    )
                    .interact(Sense::click_and_drag());
                    glisser |= poignee.drag_started();
                    indice_glisser |= poignee.clicked();
                    annoter |=
                        composants::bouton_icone(ui, Icone::Crayon, false, true, "Annoter", None)
                            .clicked();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        fermer |= composants::bouton_icone(
                            ui,
                            Icone::Fermer,
                            false,
                            true,
                            "Fermer",
                            Some("Échap"),
                        )
                        .clicked();
                    });
                });
                ui.add_space(2.0);
                let (texte, couleur) = match &self.message {
                    Some(m)
                        if m.depuis.elapsed()
                            < Duration::from_secs(if m.erreur { 12 } else { 5 }) =>
                    {
                        // Un échec s'écrit dans l'encre pleine ; la confirmation, discrète.
                        (
                            m.texte.clone(),
                            if m.erreur { j.texte } else { j.texte_second },
                        )
                    }
                    _ => (
                        format!("{} × {} · {nom}", dimensions.0, dimensions.1),
                        j.texte_second,
                    ),
                };
                ui.add(egui::Label::new(RichText::new(texte).small().color(couleur)).truncate());
            });

        if indice_glisser {
            self.dire("Glisse ce bouton, ou l'image, vers une autre application");
            ctx.request_repaint_after(Duration::from_secs(5));
        }
        if copier {
            let configuration = self.configuration.clone();
            let Etat::Vignette(vignette) = &mut self.etat else {
                return;
            };
            let tampon = configuration.tampon(SortieDeLImage::Copie);
            let copie = vignette
                .a_jour(&ctx, &configuration)
                .and_then(|()| vignette.sortie.copier(&ctx, &tampon));
            match copie {
                Ok(texte) => {
                    composants::confirmer(&ctx, composants::cle(COPIE));
                    if tampon.alerte() {
                        self.signaler(texte);
                    } else {
                        self.dire(texte);
                    }
                }
                Err(e) => self.signaler(format!("Impossible de copier — {e}")),
            }
            ctx.request_repaint_after(Duration::from_secs(5));
        }
        if glisser {
            let configuration = self.configuration.clone();
            let Etat::Vignette(vignette) = &mut self.etat else {
                return;
            };
            // L'image glissée est le fichier visible : il doit porter le filigrane réglé.
            if let Err(e) = vignette.a_jour(&ctx, &configuration) {
                self.signaler(format!("Glisser impossible — {e}"));
                return;
            }
            let Etat::Vignette(vignette) = &self.etat else {
                return;
            };
            // Le glisser-déposer exige un chemin absolu.
            let fichier = std::fs::canonicalize(&vignette.sortie.fichier)
                .unwrap_or_else(|_| vignette.sortie.fichier.clone());
            if let Err(e) =
                plateforme::glisser_fichier(frame, fichier, vignette.apercu.clone(), ctx.clone())
            {
                self.signaler(format!("Glisser impossible — {e}"));
            }
        }
        if annoter {
            let Etat::Vignette(vignette) = &self.etat else {
                return;
            };
            let document = vignette.entree.document.clone();
            self.ouvrir_l_editeur(&ctx, Some(&document));
        }
        if fermer {
            self.message = None;
            self.au_repos(&ctx);
        }
    }
}

/// Où le filigrane est posé, s'il l'est quelque part.
fn filigrane_en_vigueur(configuration: &configuration::Partage) -> Option<&'static str> {
    let copie = matches!(
        configuration.tampon(SortieDeLImage::Copie),
        Tampon::Filigrane(_)
    );
    let enregistrement = matches!(
        configuration.tampon(SortieDeLImage::Enregistrement),
        Tampon::Filigrane(_)
    );
    match (copie, enregistrement) {
        (true, true) => Some("à la copie et à l'enregistrement"),
        (true, false) => Some("à la copie"),
        (false, true) => Some("à l'enregistrement"),
        (false, false) => None,
    }
}

/// Une ligne de l'accueil : une icône, un texte qui se replie.
fn ligne(ui: &mut egui::Ui, icone: Icone, alerte: bool, texte: &str) {
    let j = apparence::jetons(ui.ctx());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        let couleur = if alerte { j.erreur } else { j.texte_second };
        icones::dessiner(ui.painter(), carre, icone, couleur, j.chrome, 0.0);
        ui.add(
            egui::Label::new(RichText::new(texte).color(if alerte {
                j.texte
            } else {
                j.texte_second
            }))
            .wrap(),
        );
    });
}

impl eframe::App for Chaine {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let j = apparence::jetons(ctx);
        plateforme::accorder_les_barres_de_titre(j.chrome, j.texte);
        if self.raccourci.presse() {
            self.demander_la_capture(ctx);
        }
        while let Some(action) = self.barre.as_ref().ok().and_then(BarreDesMenus::action) {
            self.action_du_menu(ctx, action);
        }
        if let Some((quand, depuis_l_accueil)) = self.capture_differee {
            let maintenant = Instant::now();
            if maintenant >= quand {
                self.capture_differee = None;
                self.capturer(ctx, depuis_l_accueil);
            } else {
                ctx.request_repaint_after(quand - maintenant);
            }
        }
        self.suivre_l_editeur(ctx);
        self.suivre_la_bibliotheque(ctx);
        self.suivre_les_reglages(ctx);
        if self.quitter && self.editeur.is_none() && !self.sortie_permise {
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
            Etat::Accueil => self.accueil(ui),
            Etat::Vignette(_) => {
                plateforme::arrondir_les_coins(frame);
                self.vignette(ui, frame);
            }
            Etat::Selection { .. } => self.selection(&ctx),
            Etat::Repos => {}
        }
        self.montrer_la_bibliotheque(&ctx);
        self.montrer_l_editeur(&ctx);
        self.montrer_les_reglages(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::factice::{Factice, mire};
    use crate::capture::{Autorisation, Placement, Prise};
    use ccraft_coeur::{Document, ImageRvba, decoder_png};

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
        let entree =
            ranger_la_zone(&preparation, 1, zone, None, &bibliotheque, &Tampon::Aucun).unwrap();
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
        let entree =
            ranger_la_zone(&preparation, 0, zone, None, &bibliotheque, &Tampon::Aucun).unwrap();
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
            &bibliotheque,
            &Tampon::Aucun,
        )
        .unwrap();
        let document = Document::lire(&std::fs::read_to_string(&entree.document).unwrap()).unwrap();
        let provenance = document.provenance.unwrap();
        assert_eq!(provenance.application.as_deref(), Some("Bureau factice"));
        assert_eq!(provenance.fenetre, None);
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
