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
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use ccraft_coeur::{Annotation, Document, Emprise, FormeEtape, ImageRvba, Point, SortieDeLImage};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Event, Frame, Id, Key,
    KeyboardShortcut, Layout, Margin, Modifiers, Order, Pos2, Rect, RichText, Sense, Shadow,
    Stroke, StrokeKind, TextEdit, TextureFilter, TextureOptions, TextureWrapMode, UiBuilder, Vec2,
    emath,
};

use crate::apparence;
use crate::cadres::{self, PALETTE_CADRE, ReglagesCadre, Style};
use crate::composants::{self, Article, Message, Reponse};
use crate::configuration::{self, Partage, Tampon};

/// La clé du bouton Copier de l'éditeur, qui confirme la copie d'une coche.
const COPIE: &str = "copier-editeur";
use crate::fichiers::{self, Ouvert};
use crate::gestionnaire::{
    Gestionnaire, LARGEUR_DU_TIROIR, LARGEUR_DU_TIROIR_MAX, LARGEUR_DU_TIROIR_MIN, Requete,
};
use crate::icones::{self, Icone};
use crate::modele::{Edition, FormeDeZone, Motif, Outil, PALETTE, Reglages, Taille};
use crate::plateforme;
use crate::rendu::Rendeur;

/// Une capture ouverte dans la fenêtre.
struct Capture {
    ouvert: Ouvert,
    /// Le fichier qu'on a ouvert, s'il en vient d'un.
    depuis: Option<PathBuf>,
    edition: Edition,
    texture: Option<egui::TextureHandle>,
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
    /// Où l'origine se pose dans l'image affichée, et si celle-ci a un cadre — d'après le
    /// rendu affiché, pas le dernier demandé.
    emprise: Emprise,
    encadree: bool,
}

impl Capture {
    fn nouvelle(ouvert: Ouvert, depuis: Option<PathBuf>, premiere_generation: u64) -> Self {
        let origine = &ouvert.document.origine;
        let emprise = Emprise::sans_cadre(origine.largeur, origine.hauteur);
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
        }
    }

    /// L'image visible de la bibliothèque qu'elle est : celle de son document, ou, pour
    /// une image sans document, le fichier ouvert.
    fn visible(&self) -> Option<&Path> {
        self.ouvert.visible.as_deref().or(self.depuis.as_deref())
    }
}

/// Le titre de l'éditeur sans capture. Il diffère de celui de la fenêtre principale,
/// « Capture-Craft » : un glisser depuis le tiroir retrouve sa fenêtre par son titre.
const TITRE_SANS_CAPTURE: &str = "Éditeur — Capture-Craft";

/// Où l'éditeur se souvient, le temps que l'application tourne, du tiroir ouvert ou fermé.
fn id_du_tiroir() -> Id {
    Id::unique("tiroir-de-la-bibliotheque-ouvert")
}

enum Source {
    Fichier(PathBuf),
    Image(ImageRvba),
}

/// Ce qui attend une réponse à « enregistrer les modifications ? ».
enum EnAttente {
    Fermer,
    Ouvrir(Source),
}

pub struct Appli {
    rendeur: Rendeur,
    capture: Option<Capture>,
    outil: Outil,
    reglages: Reglages,
    /// Le dernier style de cadre choisi, et ses réglages : ce que le cadre d'un document
    /// ne dit pas — la couleur d'un autre style — en vient.
    reglages_cadre: ReglagesCadre,
    /// Le damier qui dit, sous une image encadrée, où elle est transparente.
    damier: Option<egui::TextureHandle>,
    message: Option<Message>,
    en_attente: Option<EnAttente>,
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
    /// Le tiroir de la bibliothèque, ou ce qui l'empêche : pas de dossier Images.
    tiroir: Result<Gestionnaire, String>,
    tiroir_ouvert: bool,
    /// Le tiroir a demandé la fenêtre de la bibliothèque : la chaîne l'ouvre.
    bibliotheque_demandee: bool,
    /// Le filigrane que portent la copie, l'export et l'image visible (ADR 0020).
    configuration: Partage,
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
        let mut appli = Appli {
            rendeur: Rendeur::lancer(ctx.clone(), Appli::identifiant()),
            capture: None,
            outil: Outil::Fleche,
            reglages: Reglages::default(),
            reglages_cadre: ReglagesCadre::default(),
            damier: None,
            message: None,
            en_attente: None,
            fermeture_permise: false,
            titre: String::new(),
            donner_le_focus_au_texte: false,
            zone_toile: None,
            fermer: false,
            visible_reecrite: None,
            tiroir: racine.map(|racine| {
                Gestionnaire::en_tiroir(ctx, &racine, Appli::identifiant(), configuration.clone())
            }),
            tiroir_ouvert: ctx.data(|d| d.get_temp(id_du_tiroir())).unwrap_or(true),
            bibliotheque_demandee: false,
            configuration,
        };
        if let Some(chemin) = a_ouvrir {
            appli.charger(Source::Fichier(chemin));
        }
        appli
    }

    /// L'identifiant de la fenêtre de l'éditeur.
    pub fn identifiant() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("editeur")
    }

    /// La fenêtre de l'éditeur, à sa création.
    pub fn fenetre() -> egui::ViewportBuilder {
        let fenetre = egui::ViewportBuilder::default()
            .with_title(TITRE_SANS_CAPTURE)
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([apparence::mesures().largeur_min_editeur, 420.0])
            .with_drag_and_drop(true);
        apparence::barre_de_titre(fenetre)
    }

    /// Ouvre un fichier — en demandant d'abord d'enregistrer ce qui doit l'être.
    pub fn ouvrir_fichier(&mut self, chemin: &Path) {
        self.ouvrir(Source::Fichier(chemin.to_path_buf()));
    }

    /// Des modifications attendent d'être enregistrées.
    pub fn est_modifie(&self) -> bool {
        self.capture
            .as_ref()
            .is_some_and(|c| c.edition.est_modifie())
    }

    /// Demande la fermeture, comme le bouton de la fenêtre : la question d'enregistrer est
    /// posée s'il le faut.
    pub fn demander_la_fermeture(&mut self) {
        if self.est_modifie() {
            self.en_attente = Some(EnAttente::Fermer);
        } else {
            self.fermer = true;
        }
    }

    /// La question d'enregistrer avant de fermer est posée, sans réponse encore.
    pub fn attend_une_reponse(&self) -> bool {
        matches!(self.en_attente, Some(EnAttente::Fermer))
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
        if self
            .capture
            .as_ref()
            .is_some_and(|c| c.edition.est_modifie())
        {
            self.en_attente = Some(EnAttente::Ouvrir(source));
        } else {
            self.charger(source);
        }
    }

    fn charger(&mut self, source: Source) {
        let (ouvert, depuis) = match source {
            Source::Fichier(chemin) => (fichiers::ouvrir(&chemin), Some(chemin)),
            Source::Image(image) => (fichiers::depuis_image(&image, &horodatage()), None),
        };
        match ouvert {
            Ok(ouvert) => {
                let mut texte = format!("Ouvert : {}", ouvert.nom());
                if !ouvert.avertissements.is_empty() {
                    texte = format!("{texte} — {}", ouvert.avertissements.join(" ; "));
                }
                if !ouvert.document.annotations.is_empty() {
                    let n = ouvert.document.annotations.len();
                    let accord = if n > 1 { "s" } else { "" };
                    texte = format!("{texte} — {} reprise{accord}", nombre_d_annotations(n));
                }
                self.capture = Some(Capture::nouvelle(
                    ouvert,
                    depuis,
                    self.rendeur.prochaine_generation(),
                ));
                self.dire(texte);
            }
            Err(erreur) => self.signaler(format!("Impossible d'ouvrir — {erreur}")),
        }
    }

    fn dialogue_ouvrir(&mut self) {
        let mut dialogue = rfd::FileDialog::new()
            .set_title("Ouvrir une capture")
            .add_filter("Capture ou document", &["png", "json"]);
        if let Some(dossier) = self.capture.as_ref().and_then(|c| c.ouvert.dossier()) {
            dialogue = dialogue.set_directory(dossier);
        }
        if let Some(chemin) = dialogue.pick_file() {
            self.ouvrir(Source::Fichier(chemin));
        }
    }

    /// Enregistre le document. Rend vrai s'il l'est.
    fn enregistrer(&mut self) -> bool {
        let Some(capture) = &mut self.capture else {
            return false;
        };
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler(format!("Le texte en cours ne s'écrit pas : {raison}"));
            return false;
        }
        if capture.ouvert.chemin.is_none() {
            let Some(image) = rfd::FileDialog::new()
                .set_title("Enregistrer la capture")
                .set_file_name(capture.ouvert.nom())
                .add_filter("Image PNG", &["png"])
                .save_file()
            else {
                return false;
            };
            if let Err(erreur) = fichiers::placer(
                &mut capture.ouvert,
                capture.edition.document_mut_hors_historique(),
                &image,
            ) {
                self.signaler(format!("Impossible d'enregistrer — {erreur}"));
                return false;
            }
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        match fichiers::enregistrer(&mut capture.ouvert, capture.edition.document(), &tampon) {
            Ok(chemin) => {
                capture.edition.marquer_enregistre();
                if let Some(visible) = capture.ouvert.visible.clone() {
                    let nom = visible
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.visible_reecrite = Some(visible);
                    // Son aperçu, dans le tiroir, doit montrer ce qu'on vient d'y ajouter.
                    self.relire_la_bibliotheque();
                    let texte = configuration::avec_note(
                        "Enregistré dans la bibliothèque",
                        &tampon,
                        &format!(" : {nom}"),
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
                self.dire(format!("Enregistré : {nom}, à côté de son image"));
                true
            }
            Err(erreur) => {
                self.signaler(format!("Impossible d'enregistrer — {erreur}"));
                false
            }
        }
    }

    /// L'image aplatie du document enregistrable — sans geste ni texte en cours —, avec le
    /// filigrane de `tampon` sur la capture, sous le cadre.
    fn aplatie(&mut self, tampon: &Tampon) -> Option<ImageRvba> {
        let capture = self.capture.as_mut()?;
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler(format!("Le texte en cours ne s'écrit pas : {raison}"));
            return None;
        }
        match capture
            .ouvert
            .origine
            .aplatir_avec(capture.edition.document(), tampon.filigrane())
        {
            Ok(image) => Some(image),
            Err(erreur) => {
                self.signaler(format!("Le rendu a échoué — {erreur}"));
                None
            }
        }
    }

    fn exporter(&mut self) {
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let Some(image) = self.aplatie(&tampon) else {
            return;
        };
        let Some(capture) = &self.capture else {
            return;
        };
        let mut dialogue = rfd::FileDialog::new()
            .set_title("Exporter l'image annotée")
            .set_file_name(capture.ouvert.nom_d_export())
            .add_filter("Image PNG", &["png"]);
        if let Some(dossier) = capture.ouvert.dossier() {
            dialogue = dialogue.set_directory(dossier);
        }
        let Some(chemin) = dialogue.save_file() else {
            return;
        };
        match fichiers::exporter(&chemin, &image) {
            Ok(()) => {
                let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
                let texte = configuration::avec_note("Exporté", &tampon, &format!(" : {nom}"));
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
            }
            Err(erreur) => self.signaler(format!("Impossible d'exporter — {erreur}")),
        }
    }

    fn copier(&mut self, ctx: &egui::Context) {
        let tampon = self.configuration.tampon(SortieDeLImage::Copie);
        let Some(image) = self.aplatie(&tampon) else {
            return;
        };
        match plateforme::copier_image(ctx, &image, None) {
            Ok(()) => {
                composants::confirmer(ctx, composants::cle(COPIE));
                let texte = configuration::avec_note(
                    "Image annotée copiée",
                    &tampon,
                    " : colle-la où tu veux",
                );
                if tampon.alerte() {
                    self.signaler(texte);
                } else {
                    self.dire(texte);
                }
            }
            Err(erreur) => self.signaler(format!("Impossible de copier — {erreur}")),
        }
    }

    fn choisir_outil(&mut self, outil: Outil) {
        self.outil = outil;
        if let Some(capture) = &mut self.capture {
            // Un lasso ouvert appartient à l'outil qui l'a commencé.
            capture.edition.abandonner_geste();
            if outil != Outil::Selection {
                capture.edition.selectionner(None);
            }
            if outil != Outil::Texte
                && let Err(raison) = capture.edition.valider_texte()
            {
                capture.edition.abandonner_texte();
                self.signaler(format!("Texte abandonné : {raison}"));
            }
        }
    }

    fn annuler(&mut self) {
        if let Some(c) = &mut self.capture
            && !c.edition.annuler()
        {
            self.dire("Rien à annuler");
        }
    }

    fn retablir(&mut self) {
        if let Some(c) = &mut self.capture
            && !c.edition.retablir()
        {
            self.dire("Rien à rétablir");
        }
    }

    fn supprimer(&mut self) {
        if let Some(c) = &mut self.capture {
            c.edition.supprimer_selection();
        }
    }

    // --- Clavier, fichiers déposés, fermeture --------------------------------------------

    fn clavier(&mut self, ctx: &egui::Context) {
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
                        Err(erreur) => self.signaler(format!("Image collée illisible — {erreur}")),
                    }
                }
                Event::Paste(_) if !saisie => {
                    self.signaler("Le presse-papiers contient du texte, pas une image");
                }
                Event::Copy if !saisie => self.copier(ctx),
                Event::Text(texte) if !saisie => {
                    if let Some(outil) = texte.chars().next().and_then(Outil::de_la_touche) {
                        self.choisir_outil(outil);
                    }
                }
                // Pendant un lasso, l'effacement retire le dernier sommet posé.
                Event::Key {
                    key: Key::Delete | Key::Backspace,
                    pressed: true,
                    ..
                } if !saisie => {
                    let sommet = self
                        .capture
                        .as_mut()
                        .is_some_and(|c| c.edition.retirer_dernier_sommet());
                    if !sommet {
                        self.supprimer();
                    }
                }
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } if !saisie => {
                    if let Some(c) = &mut self.capture {
                        c.edition.fermer_lasso(&self.reglages);
                    }
                }
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } if !saisie => {
                    if let Some(c) = &mut self.capture {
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
        let (retablir, annuler, enregistrer, ouvrir, exporter) = ctx.input_mut(|i| {
            let retablir = i.consume_shortcut(&KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::Z,
            )) || i.consume_shortcut(&commande(Key::Y));
            (
                retablir,
                i.consume_shortcut(&commande(Key::Z)),
                i.consume_shortcut(&commande(Key::S)),
                i.consume_shortcut(&commande(Key::O)),
                i.consume_shortcut(&commande(Key::E)),
            )
        });
        if retablir {
            self.retablir();
        }
        if annuler {
            self.annuler();
        }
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

    fn fichiers_deposes(&mut self, ctx: &egui::Context) {
        let depose = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(chemin) = depose
            && !chemin.as_os_str().is_empty()
        {
            self.ouvrir(Source::Fichier(chemin));
        }
    }

    fn fermeture(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if !self.fermeture_permise && self.est_modifie() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.en_attente = Some(EnAttente::Fermer);
        } else {
            self.fermer = true;
        }
    }

    fn confirmation(&mut self, ctx: &egui::Context) {
        let Some(en_attente) = &self.en_attente else {
            return;
        };
        let nom = self
            .capture
            .as_ref()
            .map(|c| c.ouvert.nom().to_owned())
            .unwrap_or_default();
        let suite = match en_attente {
            EnAttente::Fermer => "de fermer",
            EnAttente::Ouvrir(_) => "d'ouvrir l'autre capture",
        };
        let choix = composants::dialogue(
            ctx,
            Id::unique("confirmation"),
            &format!("Enregistrer avant {suite} ?"),
            &format!(
                "Les annotations de «\u{a0}{nom}\u{a0}» ne sont pas enregistrées. Sans enregistrer, elles sont perdues."
            ),
            ["Enregistrer", "Ne pas enregistrer", "Annuler"],
        );
        let poursuivre = match choix {
            None => return,
            Some(Reponse::Annuler) => false,
            Some(Reponse::Autre) => true,
            Some(Reponse::Principale) => self.enregistrer(),
        };
        let en_attente = self.en_attente.take();
        if !poursuivre {
            return;
        }
        match en_attente {
            Some(EnAttente::Fermer) => {
                self.fermeture_permise = true;
                self.fermer = true;
            }
            Some(EnAttente::Ouvrir(source)) => self.charger(source),
            None => {}
        }
    }

    // --- Les panneaux --------------------------------------------------------------------

    /// La première rangée : le fichier et l'historique à gauche, les outils au centre, la
    /// sortie de l'image à droite.
    fn barre_d_outils(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let cmd = |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let maj_cmd = ctx.format_shortcut(&KeyboardShortcut::new(
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::Z,
        ));
        let (annulable, retablissable, ouverte) = match &self.capture {
            Some(c) => (c.edition.peut_annuler(), c.edition.peut_retablir(), true),
            None => (false, false, false),
        };
        let m = apparence::mesures();
        let rangee = ui.max_rect();
        // Sous macOS, la barre est aussi la barre de titre : ses vides déplacent la fenêtre,
        // et les boutons de la fenêtre en occupent la gauche.
        composants::barre_de_titre(ui, rangee);
        let retrait_gauche = if m.barre_fondue {
            plateforme::retrait_des_feux()
        } else {
            m.marge_barre
        };
        let utile = Rect::from_x_y_ranges(
            (rangee.left() + retrait_gauche)..=(rangee.right() - m.marge_barre),
            rangee.y_range(),
        );
        let a_gauche = UiBuilder::new()
            .max_rect(utile)
            .layout(Layout::left_to_right(Align::Center));
        let fin_gauche = ui
            .scope_builder(a_gauche, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // Le tiroir de la bibliothèque, seul, au plus près du bord : la place du
                // bouton de la barre latérale sous macOS et sous GNOME.
                let tiroir = cmd(Key::B);
                let nom_du_tiroir = if self.tiroir_ouvert {
                    "Masquer la bibliothèque"
                } else {
                    "Afficher la bibliothèque"
                };
                if composants::clique(&composants::groupe(
                    ui,
                    &[Article::new(Icone::Tiroir, nom_du_tiroir).raccourci(Some(&tiroir))],
                    false,
                ))
                .is_some()
                {
                    self.basculer_le_tiroir(&ctx);
                }
                composants::entre_groupes(ui);
                let ouvrir = cmd(Key::O);
                let enregistrer = cmd(Key::S);
                match composants::clique(&composants::groupe(
                    ui,
                    &[
                        Article::new(Icone::Ouvrir, "Ouvrir une capture…").raccourci(Some(&ouvrir)),
                        Article::new(
                            Icone::Enregistrer,
                            "Enregistrer le document, modifiable, à côté de son image",
                        )
                        .permis(ouverte)
                        .raccourci(Some(&enregistrer)),
                    ],
                    false,
                )) {
                    Some(0) => self.dialogue_ouvrir(),
                    Some(_) => {
                        self.enregistrer();
                    }
                    None => {}
                }
                composants::entre_groupes(ui);
                let annuler = cmd(Key::Z);
                match composants::clique(&composants::groupe(
                    ui,
                    &[
                        Article::new(Icone::Annuler, "Annuler")
                            .permis(annulable)
                            .raccourci(Some(&annuler)),
                        Article::new(Icone::Retablir, "Rétablir")
                            .permis(retablissable)
                            .raccourci(Some(&maj_cmd)),
                    ],
                    false,
                )) {
                    Some(0) => self.annuler(),
                    Some(_) => self.retablir(),
                    None => {}
                }
                ui.min_rect().right()
            })
            .inner;
        let a_droite = UiBuilder::new()
            .max_rect(utile)
            .layout(Layout::right_to_left(Align::Center));
        let debut_droite = ui
            .scope_builder(a_droite, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if composants::bouton_principal_de_barre(
                    ui,
                    Some(Icone::Copier),
                    "Copier",
                    ouverte,
                    Some(&cmd(Key::C)),
                    Some("Copier l'image annotée, à coller ailleurs"),
                    Some(composants::cle(COPIE)),
                )
                .clicked()
                {
                    self.copier(&ctx);
                }
                let exporter = cmd(Key::E);
                if composants::clique(&composants::groupe(
                    ui,
                    &[
                        Article::new(Icone::Exporter, "Exporter l'image annotée en PNG…")
                            .permis(ouverte)
                            .raccourci(Some(&exporter)),
                    ],
                    false,
                ))
                .is_some()
                {
                    self.exporter();
                }
                ui.min_rect().left()
            })
            .inner;

        // Les outils, centrés dans la fenêtre tant que les deux autres groupes le permettent.
        let taille = composants::taille_de_groupe(Outil::TOUS.len());
        let x = (rangee.center().x - taille.x / 2.0)
            .min(debut_droite - 16.0 - taille.x)
            .max(fin_gauche + 16.0);
        let cadre = Rect::from_min_size(egui::pos2(x, rangee.center().y - taille.y / 2.0), taille);
        let touches: Vec<String> = Outil::TOUS
            .iter()
            .map(|o| o.touche().to_ascii_uppercase().to_string())
            .collect();
        let articles: Vec<Article> = Outil::TOUS
            .iter()
            .zip(&touches)
            .map(|(&outil, touche)| {
                Article::new(icone_de(outil), outil.nom())
                    .actif(self.outil == outil)
                    .raccourci(Some(touche))
            })
            .collect();
        let choisi = ui
            .scope_builder(
                UiBuilder::new()
                    .max_rect(cadre)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| composants::clique(&composants::groupe(ui, &articles, true)),
            )
            .inner;
        if let Some(i) = choisi {
            self.choisir_outil(Outil::TOUS[i]);
        }
    }

    /// La seconde rangée : ce que dessinera l'outil — ou ce qu'est l'annotation choisie.
    fn barre_de_reglages(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons(ui.ctx());
        let choisies: Vec<Annotation> = self
            .capture
            .as_ref()
            .map(|c| {
                c.edition
                    .selection()
                    .iter()
                    .filter_map(|&i| c.edition.document().annotations.get(i).cloned())
                    .collect()
            })
            .unwrap_or_default();
        let rangee = ui.max_rect().shrink2(Vec2::new(14.0, 0.0));
        if self.outil == Outil::Cadre && choisies.is_empty() {
            let a_gauche = UiBuilder::new()
                .max_rect(rangee)
                .layout(Layout::left_to_right(Align::Center));
            ui.scope_builder(a_gauche, |ui| self.reglages_du_cadre(ui));
            return;
        }
        let a_droite = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::right_to_left(Align::Center));
        ui.scope_builder(a_droite, |ui| {
            if !choisies.is_empty() {
                let supprimer = if cfg!(target_os = "macos") {
                    "⌫"
                } else {
                    "Suppr"
                };
                let nom = if choisies.len() > 1 {
                    "Supprimer les annotations choisies"
                } else {
                    "Supprimer l'annotation"
                };
                if composants::bouton_icone(ui, Icone::Supprimer, false, true, nom, Some(supprimer))
                    .clicked()
                {
                    self.supprimer();
                }
            }
        });
        let a_gauche = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(a_gauche, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // Une colonne de largeur fixe : changer d'outil ne déplace pas les pastilles.
            let colonne = ui.min_rect().left() + 132.0;
            match choisies.len() {
                0 => {
                    ui.label(RichText::new(self.outil.nom()).color(j.texte));
                    composants::touche(ui, &self.outil.touche().to_ascii_uppercase().to_string());
                }
                1 => {
                    ui.label(RichText::new("Annotation choisie").color(j.texte));
                }
                n => {
                    ui.label(RichText::new(format!("{n} annotations choisies")).color(j.texte));
                }
            }
            ui.add_space((colonne - ui.min_rect().right()).max(4.0));
            let reglable = Reglable::de(self.outil, &choisies);
            // La forme de la zone : celle d'un masque à tracer, ou celle qui choisit des
            // annotations. Un masque déjà posé garde la sienne.
            if choisies.is_empty() && matches!(self.outil, Outil::Masque | Outil::Selection) {
                composants::filet_vertical(ui, 18.0);
                ui.spacing_mut().item_spacing.x = 2.0;
                let actuelle = if self.outil == Outil::Masque {
                    self.reglages.zone_du_masque
                } else {
                    self.reglages.zone_de_selection
                };
                for forme in FormeDeZone::TOUTES {
                    let (icone, nom) = match (forme, self.outil) {
                        (FormeDeZone::Rectangle, Outil::Masque) => {
                            (Icone::ZoneRectangle, "Masque rectangulaire")
                        }
                        (FormeDeZone::Rectangle, _) => (
                            Icone::ZoneRectangle,
                            "Choisir dans un rectangle — ce qu'il entoure entièrement",
                        ),
                        (FormeDeZone::Ellipse, Outil::Masque) => {
                            (Icone::ZoneEllipse, "Masque en ellipse")
                        }
                        (FormeDeZone::Ellipse, _) => (
                            Icone::ZoneEllipse,
                            "Choisir dans une ellipse — ce qu'elle entoure entièrement",
                        ),
                        (FormeDeZone::Lasso, _) => (
                            Icone::ZoneLasso,
                            "Lasso — un clic par sommet ; double-clic, Entrée ou clic sur le \
                             premier sommet pour le fermer ; ⌫ retire le dernier",
                        ),
                        (FormeDeZone::Libre, _) => (
                            Icone::ZoneLibre,
                            "Main levée — le tracé se referme au relâché",
                        ),
                    };
                    if composants::bouton_icone(ui, icone, actuelle == forme, true, nom, None)
                        .clicked()
                        && actuelle != forme
                    {
                        if self.outil == Outil::Masque {
                            self.reglages.zone_du_masque = forme;
                        } else {
                            self.reglages.zone_de_selection = forme;
                        }
                        if let Some(c) = &mut self.capture {
                            c.edition.abandonner_geste();
                        }
                    }
                }
                ui.add_space(4.0);
            }
            if reglable == Reglable::Selection {
                return;
            }
            if reglable != Reglable::Masque {
                composants::filet_vertical(ui, 18.0);
                ui.spacing_mut().item_spacing.x = 0.0;
                for (nom, couleur) in PALETTE {
                    let rvb = Color32::from_rgb(couleur.r, couleur.v, couleur.b);
                    let choisie = self.reglages.couleur == couleur;
                    if composants::pastille(ui, rvb, choisie, nom).clicked() {
                        self.reglages.couleur = couleur;
                        if let Some(c) = &mut self.capture {
                            c.edition.colorer_selection(couleur);
                        }
                    }
                }
                ui.add_space(4.0);
            }
            if reglable == Reglable::Etape {
                composants::filet_vertical(ui, 18.0);
                ui.spacing_mut().item_spacing.x = 2.0;
                for (forme, icone, nom) in [
                    (FormeEtape::Cercle, Icone::EtapeRonde, "Étape ronde"),
                    (FormeEtape::Carre, Icone::EtapeCarree, "Étape carrée"),
                ] {
                    if composants::bouton_icone(
                        ui,
                        icone,
                        self.reglages.forme == forme,
                        true,
                        nom,
                        None,
                    )
                    .clicked()
                    {
                        self.reglages.forme = forme;
                        if let Some(c) = &mut self.capture {
                            c.edition.changer_forme_selection(&self.reglages);
                        }
                    }
                }
                ui.add_space(4.0);
            }
            if reglable == Reglable::Masque {
                composants::filet_vertical(ui, 18.0);
                ui.spacing_mut().item_spacing.x = 2.0;
                for (motif, icone, nom) in [
                    (
                        Motif::Mosaique,
                        Icone::Masque,
                        "Mosaïque — ne garde rien de ce qu'elle couvre",
                    ),
                    (
                        Motif::Aplat,
                        Icone::Aplat,
                        "Aplat noir — ne garde rien de ce qu'il couvre",
                    ),
                    (
                        Motif::Pixelisation,
                        Icone::Pixelisation,
                        "Pixelisation — garde la teinte de la zone ; un texte court se \
                         reconstitue : pour un secret, la mosaïque ou l'aplat",
                    ),
                ] {
                    if composants::bouton_icone(
                        ui,
                        icone,
                        self.reglages.motif == motif,
                        true,
                        nom,
                        None,
                    )
                    .clicked()
                    {
                        self.reglages.motif = motif;
                        if let Some(c) = &mut self.capture {
                            c.edition.changer_motif_selection(&self.reglages);
                        }
                    }
                }
                ui.add_space(4.0);
            }
            // L'aplat n'a pas de taille : il couvre, d'un noir uni.
            if reglable == Reglable::Masque && self.reglages.motif == Motif::Aplat {
                return;
            }
            composants::filet_vertical(ui, 18.0);
            ui.spacing_mut().item_spacing.x = 2.0;
            let carree = self.reglages.forme == FormeEtape::Carre;
            for (n, taille) in Taille::TOUTES.into_iter().enumerate() {
                let (icone, nom) = reglable.taille(n as u8, taille, carree);
                if composants::bouton_icone(
                    ui,
                    icone,
                    self.reglages.taille == taille,
                    true,
                    nom,
                    None,
                )
                .clicked()
                {
                    self.reglages.taille = taille;
                    if let Some(c) = &mut self.capture {
                        c.edition.dimensionner_selection(&self.reglages);
                    }
                }
            }
            // Le numéro : celui de la prochaine étape, ou celui de l'étape choisie. Il tient
            // au document ouvert : sans capture, il n'y en a pas.
            if reglable == Reglable::Etape
                && let Some(c) = &mut self.capture
            {
                ui.add_space(4.0);
                composants::filet_vertical(ui, 18.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                let choisie = c.edition.numero_de_la_selection();
                let (etiquette, aide) = match choisie {
                    Some(_) => ("Numéro", "Le numéro de l'étape choisie"),
                    None => (
                        "Suivant",
                        "Le numéro de la prochaine étape — les suivantes continuent après lui",
                    ),
                };
                ui.label(RichText::new(etiquette).color(j.texte_second));
                let mut numero = choisie.unwrap_or_else(|| c.edition.numero_suivant());
                if composants::compteur(ui, &mut numero, aide) {
                    match choisie {
                        Some(_) => {
                            c.edition.renumeroter_selection(numero);
                        }
                        None => c.edition.choisir_numero_suivant(numero),
                    }
                }
            }
        });
    }

    /// La barre du cadre (issue #18) : le style, puis ce qui agit sur lui — et rien d'autre.
    /// Elle montre le cadre du document, pas le dernier choisi : après une annulation, ou
    /// à l'ouverture d'un document encadré, elle dit ce qu'on voit.
    fn reglages_du_cadre(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons(ui.ctx());
        let echelle = self.reglages.echelle;
        let actuels = match &self.capture {
            Some(c) => ReglagesCadre::reconnaitre(c.edition.cadre(), echelle, &self.reglages_cadre),
            None => self.reglages_cadre.clone(),
        };
        let mut choisis = actuels.clone();
        let separer = |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            composants::filet_vertical(ui, 18.0);
            ui.spacing_mut().item_spacing.x = 2.0;
        };

        ui.spacing_mut().item_spacing.x = 6.0;
        // La même colonne que les autres outils : passer de l'un à l'autre ne déplace pas
        // le début des réglages.
        let colonne = ui.min_rect().left() + 132.0;
        ui.label(RichText::new(Outil::Cadre.nom()).color(j.texte));
        composants::touche(ui, &Outil::Cadre.touche().to_ascii_uppercase().to_string());
        ui.add_space((colonne - ui.min_rect().right()).max(4.0));
        separer(ui);
        for style in Style::TOUS {
            if composants::bouton_icone(
                ui,
                icone_du_style(style),
                actuels.style == style,
                true,
                style.description(),
                None,
            )
            .clicked()
            {
                choisis = actuels.vers(style);
            }
        }
        let options = actuels.style.options();
        if options.couleur {
            ui.add_space(4.0);
            separer(ui);
            ui.spacing_mut().item_spacing.x = 0.0;
            for (nom, couleur) in PALETTE_CADRE {
                let rvb = Color32::from_rgb(couleur.r, couleur.v, couleur.b);
                if composants::pastille(ui, rvb, actuels.couleur == couleur, nom).clicked() {
                    choisis.couleur = couleur;
                }
            }
            ui.add_space(4.0);
        }
        if options.taille {
            separer(ui);
            for (n, taille) in Taille::TOUTES.into_iter().enumerate() {
                if composants::bouton_icone(
                    ui,
                    Icone::Epaisseur(n as u8),
                    actuels.taille == taille,
                    true,
                    actuels.style.taille(n),
                    None,
                )
                .clicked()
                {
                    choisis.taille = taille;
                }
            }
        }
        if options.coins || options.fond || options.relief {
            separer(ui);
        }
        for (montree, icone, actif, nom) in [
            (options.coins, Icone::Coins, actuels.coins, "Coins arrondis"),
            (
                options.fond,
                Icone::FondBlanc,
                actuels.fond_blanc,
                "Fond blanc — sinon transparent, pour se poser sur toute page",
            ),
            (
                options.relief,
                Icone::Creux,
                actuels.creux,
                "En creux — sinon saillant",
            ),
        ] {
            if montree && composants::bouton_icone(ui, icone, actif, true, nom, None).clicked() {
                match icone {
                    Icone::Coins => choisis.coins = !actif,
                    Icone::FondBlanc => choisis.fond_blanc = !actif,
                    _ => choisis.creux = !actif,
                }
            }
        }
        if options.cotes {
            separer(ui);
            let noms = [
                "Bord du haut déchiré",
                "Bord droit déchiré",
                "Bord du bas déchiré",
                "Bord gauche déchiré",
            ];
            for (n, nom) in noms.into_iter().enumerate() {
                let actif = actuels.cotes[n];
                if composants::bouton_icone(ui, Icone::Cote(n as u8), actif, true, nom, None)
                    .clicked()
                {
                    choisis.cotes[n] = !actif;
                    // Au moins un côté : sans lui, la déchirure n'aurait rien à déchirer.
                    if !choisis.cotes.contains(&true) {
                        choisis.cotes[n] = true;
                    }
                }
            }
        }

        if choisis != actuels {
            self.reglages_cadre = choisis.clone();
            if let Some(c) = &mut self.capture {
                let graine = cadres::graine(c.edition.document());
                c.edition.encadrer(choisis.cadre(echelle, graine));
            }
        }
    }

    /// Le tiroir de la bibliothèque, à gauche sous les barres — issue #15. Il glisse en
    /// s'ouvrant et en se fermant ; on l'élargit, ou on le referme, en tirant son bord.
    fn tiroir(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons(&ctx);
        let ouverte = self
            .capture
            .as_ref()
            .and_then(Capture::visible)
            .map(Path::to_path_buf);
        let mut ouvert = self.tiroir_ouvert;
        egui::Panel::left("tiroir-de-la-bibliotheque")
            .default_size(LARGEUR_DU_TIROIR)
            .size_range(LARGEUR_DU_TIROIR_MIN..=LARGEUR_DU_TIROIR_MAX)
            // Fermé, il ne laisse pas de poignée au bord de la fenêtre : un trait commencé
            // au bord gauche de la toile le rouvrirait.
            .drag_to_open(false)
            .frame(Frame::new().fill(j.chrome))
            .show_collapsible(ui, &mut ouvert, |ui| match &mut self.tiroir {
                Ok(tiroir) => {
                    tiroir.titre_de_la_fenetre(&self.titre);
                    tiroir.montrer_l_ouverte(ouverte.as_deref());
                    tiroir.afficher_en_tiroir(ui);
                }
                Err(e) => sans_bibliotheque(ui, &j, e),
            });
        // Refermé en tirant son bord.
        if ouvert != self.tiroir_ouvert {
            self.basculer_le_tiroir(&ctx);
        }
    }

    fn basculer_le_tiroir(&mut self, ctx: &egui::Context) {
        self.tiroir_ouvert = !self.tiroir_ouvert;
        let ouvert = self.tiroir_ouvert;
        ctx.data_mut(|d| d.insert_temp(id_du_tiroir(), ouvert));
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

    /// La barre d'état : la capture ouverte, son état d'enregistrement, son échelle.
    fn etat(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons(ui.ctx());
        let Some(c) = &self.capture else {
            return;
        };
        let rangee = ui.max_rect().shrink2(Vec2::new(14.0, 0.0));
        let corps = apparence::mesures().etat;
        let petit = |texte: String, couleur| RichText::new(texte).size(corps).color(couleur);
        const ECART: f32 = 14.0;
        // La droite d'abord : la gauche prend ce qui reste, et ne passe jamais dessous.
        let a_droite = UiBuilder::new()
            .max_rect(rangee)
            .layout(Layout::right_to_left(Align::Center));
        let droite = ui.scope_builder(a_droite, |ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            if let Some((_, s)) = c.cadre {
                let echelle = (s * ui.ctx().pixels_per_point() * 100.0).round();
                ui.label(petit(format!("{echelle}\u{202f}%"), j.texte_second))
                    .on_hover_text("Taille d'affichage de l'image : à 100 %, un pixel de l'image occupe un pixel de l'écran");
            }
            if c.edition.est_modifie() {
                ui.label(petit("Non enregistré".to_owned(), j.texte_second));
                let (point, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(point.center(), 3.5, j.accent);
            }
        });
        let fin = if droite.response.rect.width() > 1.0 {
            droite.response.rect.min.x - ECART
        } else {
            rangee.max.x
        };
        let gauche = Rect::from_min_max(rangee.min, Pos2::new(fin.max(rangee.min.x), rangee.max.y));

        // Les tailles et le nombre d'annotations gardent leur largeur ; le nom se tronque.
        // La taille encadrée ne s'affiche que si elle tient, et reste au survol de la taille.
        let o = &c.ouvert.document.origine;
        let taille = format!("{} × {} px", o.largeur, o.hauteur);
        let encadree = c.edition.cadre().and_then(|cadre| {
            let e = cadre.emprise(o.largeur, o.hauteur);
            ((e.largeur, e.hauteur) != (o.largeur, o.hauteur))
                .then(|| format!("encadrée : {} × {} px", e.largeur, e.hauteur))
        });
        let nombre = nombre_d_annotations(c.edition.document().annotations.len());
        let largeur = |texte: &str| {
            ui.painter()
                .layout_no_wrap(
                    texte.to_owned(),
                    egui::FontId::proportional(corps),
                    j.texte_second,
                )
                .size()
                .x
        };
        let fixe = largeur(&taille) + largeur(&nombre) + 2.0 * ECART;
        const NOM_MIN: f32 = 72.0;
        let encadree_tient = encadree
            .as_deref()
            .is_some_and(|e| fixe + largeur(e) + ECART + NOM_MIN <= gauche.width());
        let pour_le_nom = gauche.width()
            - fixe
            - encadree
                .as_deref()
                .filter(|_| encadree_tient)
                .map_or(0.0, |e| largeur(e) + ECART);
        let a_gauche = UiBuilder::new()
            .max_rect(gauche)
            .layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(a_gauche, |ui| {
            ui.set_clip_rect(gauche.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.x = ECART;
            if pour_le_nom > 0.0 {
                let nom = petit(c.ouvert.nom().to_owned(), j.texte);
                ui.allocate_ui(Vec2::new(pour_le_nom, gauche.height()), |ui| {
                    ui.add(egui::Label::new(nom).truncate());
                });
            }
            let survol = ui.label(petit(taille, j.texte_second));
            match encadree {
                Some(e) if encadree_tient => {
                    ui.label(petit(e, j.texte_second));
                }
                Some(e) => {
                    survol.on_hover_text(e);
                }
                None => {}
            }
            ui.label(petit(nombre, j.texte_second));
        });
    }

    /// L'écran d'accueil : une zone où déposer, ou de quoi ouvrir et coller.
    fn accueil(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons(&ctx);
        let ouvrir = ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::O));
        let coller = ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::V));
        let survol = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let t = ctx.animate_bool_with_time_and_easing(
            composants::id_d_animation("depot"),
            survol,
            0.18,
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
                t,
            );
            ui.add_space(10.0);
            let titre = if survol {
                "Dépose ta capture"
            } else {
                "Ouvre une capture"
            };
            ui.label(
                RichText::new(titre)
                    .font(apparence::gras(apparence::mesures().grand_titre))
                    .color(j.texte),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new("Glisse un fichier PNG ou un document ici, ou colle une image.")
                    .color(j.texte_second),
            );
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                // Centrés : le groupe a la largeur de ses deux contrôles.
                let largeur = 150.0 + 10.0 + 120.0;
                ui.add_space(((ui.available_width() - largeur) / 2.0).max(0.0));
                if composants::bouton_principal(
                    ui,
                    Some(Icone::Ouvrir),
                    "Ouvrir une image…",
                    true,
                    Some(&ouvrir),
                    None,
                )
                .clicked()
                {
                    self.dialogue_ouvrir();
                }
                ui.label(RichText::new("ou coller").color(j.texte_second));
                composants::touche(ui, &coller);
            });
        });
    }

    /// L'image, et ce que la souris y fait.
    fn toile(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons(ui.ctx());
        self.zone_toile = Some(ui.max_rect());
        let Some(capture) = &mut self.capture else {
            self.accueil(ui);
            return;
        };
        let Some(texture) = &capture.texture else {
            ui.centered_and_justified(|ui| ui.spinner());
            return;
        };
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        // L'image affichée : l'origine annotée, et son cadre s'il en a un.
        let emprise = capture.emprise;
        let (largeur, hauteur) = (emprise.largeur as f32, emprise.hauteur as f32);
        let toute = ui.available_rect_before_wrap();
        // Une marge autour de la capture, pour qu'elle se détache de la toile — moindre
        // dans une petite fenêtre.
        let marge = (toute.width().min(toute.height()) * 0.04).clamp(8.0, 28.0);
        let disponible = toute.shrink(marge);
        // Des points d'écran par pixel de l'image : l'image entière, et jamais plus grande
        // qu'un pixel de l'écran par pixel — elle resterait nette, mais serait plus grande
        // que ce qu'elle montre.
        let s = (disponible.width() / largeur)
            .min(disponible.height() / hauteur)
            .min(1.0 / ppp)
            .max(1e-3);
        let taille = Vec2::new(largeur * s, hauteur * s);
        let coin = disponible.center() - taille / 2.0;
        let coin = Pos2::new((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
        let affichee = Rect::from_min_size(coin, taille);
        // L'origine, dans l'image affichée : c'est d'elle que parlent les annotations, et
        // le pointeur s'y rapporte.
        let cadre = Rect::from_min_size(
            coin + Vec2::new(emprise.x as f32 * s, emprise.y as f32 * s),
            Vec2::new(
                capture.ouvert.document.origine.largeur as f32 * s,
                capture.ouvert.document.origine.hauteur as f32 * s,
            ),
        );
        capture.cadre = Some((cadre, s));
        let reponse = ui.allocate_rect(cadre, Sense::click_and_drag());
        let peintre = ui.painter_at(toute);
        if capture.encadree {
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
                    offset: [0, 6],
                    blur: 26,
                    spread: 0,
                    color: j.ombre_capture,
                }
                .as_shape(affichee, CornerRadius::ZERO),
            );
        }
        peintre.image(
            texture.id(),
            affichee,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        if !capture.encadree {
            peintre.rect_stroke(
                affichee,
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
        }

        let vers_image =
            |pos: Pos2| Point::new((pos.x - cadre.min.x) / s, (pos.y - cadre.min.y) / s);
        let tolerance = 6.0 / s;
        let edition = &mut capture.edition;

        // Un clic ailleurs valide le texte en saisie, et ne fait rien d'autre.
        let mut clic_consomme = false;
        if (reponse.drag_started() || reponse.clicked()) && edition.texte_en_cours().is_some() {
            clic_consomme = true;
            if let Err(raison) = edition.valider_texte() {
                self.message = Some(Message {
                    texte: format!("Ce texte ne s'écrit pas : {raison}"),
                    erreur: true,
                    depuis: Instant::now(),
                });
                self.donner_le_focus_au_texte = true;
            }
        }
        if !clic_consomme {
            if reponse.drag_started()
                && let Some(depart) = ctx.input(|i| i.pointer.press_origin())
            {
                edition.appuyer(self.outil, vers_image(depart), tolerance, &self.reglages);
            }
            if reponse.dragged()
                && let Some(pos) = reponse.interact_pointer_pos()
            {
                edition.glisser(vers_image(pos));
            }
            if reponse.drag_stopped() {
                edition.relacher(&self.reglages);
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
                    Outil::Selection => edition.selectionner(edition.toucher(point, tolerance)),
                    Outil::Texte => {
                        edition.commencer_texte(point, &self.reglages, tolerance);
                        self.donner_le_focus_au_texte = true;
                    }
                    Outil::Numero => edition.poser_etape(point, &self.reglages),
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
            ctx.set_cursor_icon(match self.outil {
                _ if edition.lasso_en_cours() => CursorIcon::Crosshair,
                Outil::Selection if edition.geste_en_cours() => CursorIcon::Grabbing,
                Outil::Selection if survolee.is_some() => CursorIcon::Grab,
                Outil::Selection => CursorIcon::Default,
                Outil::Texte => CursorIcon::Text,
                // Le cadre ne dessine rien sur l'image : sa barre le règle.
                Outil::Cadre => CursorIcon::Default,
                _ => CursorIcon::Crosshair,
            });
        }

        // Le cadre de chaque annotation choisie, d'après le dernier aperçu : il suit un
        // déplacement.
        for &i in edition.selection() {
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
            peintre.rect_stroke(r, 3.0, Stroke::new(1.5, j.accent), StrokeKind::Middle);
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
                    peintre.circle(*sommet, rayon, Color32::WHITE, Stroke::new(1.5, j.accent));
                }
            }
        }

        // Un fichier tenu au-dessus de la fenêtre : la toile dit qu'elle le prendra.
        let depot = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let t = ctx.animate_bool_with_time(composants::id_d_animation("depot-toile"), depot, 0.16);
        composants::relancer(&ctx, depot, t);
        if t > 0.0 {
            let zone = toute.shrink(6.0);
            peintre.rect_filled(
                zone,
                CornerRadius::same(12),
                j.accent.gamma_multiply(0.10 * t),
            );
            peintre.rect_stroke(
                zone,
                CornerRadius::same(12),
                Stroke::new(2.0, j.accent.gamma_multiply(t)),
                StrokeKind::Inside,
            );
            peintre.text(
                zone.center(),
                Align2::CENTER_CENTER,
                "Dépose pour ouvrir cette capture",
                apparence::gras(apparence::mesures().texte + 2.0),
                j.texte.gamma_multiply(t),
            );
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
                        .desired_rows(2)
                        .desired_width(300.0)
                        .hint_text("Ton texte")
                        .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
                );
                if focus {
                    champ.request_focus();
                }
                ui.label(
                    RichText::new("Entrée : valider · Maj+Entrée : à la ligne · Échap : annuler")
                        .small()
                        .color(apparence::jetons(ui.ctx()).texte_second),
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
            self.signaler(format!("Ce texte ne s'écrit pas : {raison}"));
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
                let cote_max = ctx.input(|i| i.max_texture_side);
                if image.size[0] > cote_max || image.size[1] > cote_max {
                    self.signaler(format!(
                        "Image de {} × {} pixels : plus grande que ce que cet écran affiche ({cote_max} pixels de côté au plus)",
                        image.size[0], image.size[1]
                    ));
                    return;
                }
                capture.affichee = rendue.generation;
                capture.emprise = rendue.emprise;
                capture.encadree = rendue.encadree;
                match &mut capture.texture {
                    Some(texture) => texture.set(image, TextureOptions::LINEAR),
                    None => {
                        capture.texture =
                            Some(ctx.load_texture("capture", image, TextureOptions::LINEAR));
                    }
                }
            }
            Err(erreur) => self.signaler(format!("Le rendu a échoué — {erreur}")),
        }
    }

    /// Demande le rendu de l'aperçu, s'il a changé depuis la dernière demande.
    fn demander_le_rendu(&mut self, ctx: &egui::Context) {
        let Some(capture) = &mut self.capture else {
            return;
        };
        let (apercu, erreur) = capture.edition.apercu(&self.reglages);
        capture.erreur_apercu = erreur;
        if capture.demande.as_ref() != Some(&apercu) {
            self.rendeur
                .demander(apercu.clone(), capture.ouvert.origine.clone());
            capture.demande = Some(apercu);
            ctx.request_repaint();
        }
    }

    fn titre(&mut self, ctx: &egui::Context) {
        let titre = match &self.capture {
            Some(c) => format!(
                "{}{} — Capture-Craft",
                c.ouvert.nom(),
                if c.edition.est_modifie() { " •" } else { "" }
            ),
            None => TITRE_SANS_CAPTURE.to_owned(),
        };
        if titre != self.titre {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titre.clone()));
            self.titre = titre;
        }
    }
}

impl Appli {
    /// Dessine l'éditeur dans sa fenêtre. Rend faux quand elle doit se fermer.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        self.reglages.echelle = ctx.pixels_per_point();
        self.recevoir_le_rendu(&ctx);
        self.fermeture(&ctx);
        self.fichiers_deposes(&ctx);
        self.clavier(&ctx);
        plateforme::fondre_les_barres_de_titre();
        let j = apparence::jetons(&ctx);
        let m = apparence::mesures();
        let chrome = Frame::new().fill(j.chrome).inner_margin(Margin::ZERO);
        // Sous macOS, la barre d'outils est la barre de titre : un filet la borde, comme
        // macOS borde la sienne ; ailleurs, elle ne fait qu'un avec la barre des réglages.
        egui::Panel::top("outils")
            .exact_size(m.hauteur_outils)
            .show_separator_line(m.barre_fondue)
            .frame(chrome)
            .show(ui, |ui| self.barre_d_outils(ui));
        egui::Panel::top("reglages")
            .exact_size(m.hauteur_reglages)
            .frame(chrome)
            .show(ui, |ui| self.barre_de_reglages(ui));
        self.tiroir(ui);
        // Sans capture, la barre d'état n'aurait rien à dire.
        if self.capture.is_some() {
            egui::Panel::bottom("etat")
                .exact_size(m.hauteur_etat)
                .frame(chrome)
                .show(ui, |ui| self.etat(ui));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(j.toile))
            .show(ui, |ui| self.toile(ui));
        self.suivre_le_tiroir();
        self.bandeau(&ctx);
        self.saisie_de_texte(&ctx);
        self.confirmation(&ctx);
        self.demander_le_rendu(&ctx);
        self.titre(&ctx);
        !self.fermer
    }
}

/// Ce que montre le tiroir quand la bibliothèque n'a pas de dossier où vivre.
fn sans_bibliotheque(ui: &mut egui::Ui, j: &apparence::Jetons, erreur: &str) {
    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        ui.set_max_width(ui.available_width() - 24.0);
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.chrome, 0.0);
        ui.add_space(8.0);
        ui.label(RichText::new("La bibliothèque ne s'ouvre pas").color(j.texte));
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
        Outil::Masque => Icone::Masque,
        Outil::Numero => Icone::Numero,
        Outil::Cadre => Icone::Cadre,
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
    /// La sélection, rien de choisi : la forme de la zone qui choisit, et rien d'autre.
    Selection,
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
            _ => Reglable::Trait,
        };
        match choisies {
            [] => match outil {
                Outil::Texte => Reglable::Texte,
                Outil::Masque => Reglable::Masque,
                Outil::Numero => Reglable::Etape,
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

    /// L'icône et le nom de la `n`-ième taille, la plus petite d'abord. `carree` : la forme
    /// des étapes, que leurs icônes de taille reprennent.
    fn taille(self, n: u8, taille: Taille, carree: bool) -> (Icone, &'static str) {
        match self {
            Reglable::Etape => (
                Icone::TailleEtape(n, carree),
                ["Petite étape", "Étape moyenne", "Grande étape"][n as usize],
            ),
            Reglable::Trait | Reglable::Selection => (Icone::Epaisseur(n), taille.nom()),
            Reglable::Texte => (
                Icone::TailleTexte(n),
                ["Petit texte", "Texte moyen", "Grand texte"][n as usize],
            ),
            Reglable::Masque => (
                Icone::Grain(n),
                ["Grain fin", "Grain moyen", "Gros grain"][n as usize],
            ),
        }
    }
}

pub(crate) fn nombre_d_annotations(n: usize) -> String {
    match n {
        0 => "aucune annotation".to_owned(),
        1 => "1 annotation".to_owned(),
        n => format!("{n} annotations"),
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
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
        };
        let fleche = Annotation::Fleche {
            de: Point::new(0.0, 0.0),
            vers: Point::new(9.0, 9.0),
            trace: Trace {
                couleur: noir,
                epaisseur: 4.0,
            },
        };
        let etape = Annotation::Etape {
            numero: 3,
            centre: Point::new(5.0, 5.0),
            taille: 30.0,
            forme: FormeEtape::Cercle,
            couleur: noir,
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

    use super::{Appli, EnAttente};
    use crate::bibliotheque::Bibliotheque;
    use crate::configuration::{Partage, Tampon};
    use crate::gestionnaire::Requete;
    use crate::modele::Reglages;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-editeur-{}-{nom}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// Range une capture de `application`, prise à 14 h `minute`, et rend son image visible.
    fn ranger(racine: &Path, minute: u8, application: &str) -> PathBuf {
        let image = ImageRvba::new(40, 30, [90u8, 120, 200, 255].repeat(40 * 30)).unwrap();
        let provenance = Provenance {
            date: format!("2026-11-19T14:{minute:02}:00+01:00"),
            application: Some(application.into()),
            fenetre: None,
        };
        let quand = Horodatage::new(2026, 11, 19, 14, minute, 0).unwrap();
        Bibliotheque::a(racine.to_path_buf())
            .ranger(&image, quand, provenance, &Tampon::Aucun)
            .unwrap()
            .visible
    }

    fn sans_configuration() -> Partage {
        Partage::depuis(Err("pas de configuration".into()))
    }

    /// Une flèche tracée dans la capture ouverte, comme à la souris.
    fn annoter(appli: &mut Appli) {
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
}
