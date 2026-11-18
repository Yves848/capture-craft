//! La fenêtre de l'éditeur : ce qui dépend d'egui (ADR 0008). Elle lit la souris et le
//! clavier, les passe à [`Edition`], et affiche l'image que rend le cœur — elle n'ajoute que
//! le cadre de la sélection et le champ de saisie du texte.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ccraft_coeur::{Annotation, Document, ImageRvba, Point};
use eframe::egui::{
    self, Color32, CursorIcon, Event, Id, Key, KeyboardShortcut, Modifiers, Order, Pos2, Rect,
    Sense, Stroke, StrokeKind, TextEdit, TextureOptions, Vec2,
};

use crate::fichiers::{self, Ouvert};
use crate::modele::{Edition, Motif, Outil, PALETTE, Reglages, Taille};
use crate::rendu::Rendeur;

const ACCENT: Color32 = Color32::from_rgb(0x00, 0x90, 0xff);
const ROUGE: Color32 = Color32::from_rgb(0xe5, 0x48, 0x4d);
const DUREE_MESSAGE: Duration = Duration::from_secs(8);

/// Une capture ouverte dans la fenêtre.
struct Capture {
    ouvert: Ouvert,
    edition: Edition,
    texture: Option<egui::TextureHandle>,
    /// Le dernier aperçu demandé au fil de rendu.
    demande: Option<Document>,
    /// Les rendus antérieurs à ce numéro appartiennent à une autre capture.
    premiere_generation: u64,
    affichee: u64,
    erreur_apercu: Option<String>,
    /// Où l'image est affichée, et combien de points d'écran fait un pixel de l'image.
    cadre: Option<(Rect, f32)>,
}

impl Capture {
    fn nouvelle(ouvert: Ouvert, premiere_generation: u64) -> Self {
        Capture {
            edition: Edition::nouvelle(ouvert.document.clone()),
            ouvert,
            texture: None,
            demande: None,
            premiere_generation,
            affichee: 0,
            erreur_apercu: None,
            cadre: None,
        }
    }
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

struct Message {
    texte: String,
    erreur: bool,
    depuis: Instant,
}

pub struct Appli {
    rendeur: Rendeur,
    capture: Option<Capture>,
    outil: Outil,
    reglages: Reglages,
    message: Option<Message>,
    en_attente: Option<EnAttente>,
    fermeture_permise: bool,
    titre: String,
    donner_le_focus_au_texte: bool,
}

impl Appli {
    pub fn new(cc: &eframe::CreationContext<'_>, a_ouvrir: Option<PathBuf>) -> Self {
        let mut appli = Appli {
            rendeur: Rendeur::lancer(cc.egui_ctx.clone()),
            capture: None,
            outil: Outil::Fleche,
            reglages: Reglages::default(),
            message: None,
            en_attente: None,
            fermeture_permise: false,
            titre: String::new(),
            donner_le_focus_au_texte: false,
        };
        if let Some(chemin) = a_ouvrir {
            appli.charger(Source::Fichier(chemin));
        }
        appli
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
        let ouvert = match source {
            Source::Fichier(chemin) => fichiers::ouvrir(&chemin),
            Source::Image(image) => fichiers::depuis_image(&image, &horodatage()),
        };
        match ouvert {
            Ok(ouvert) => {
                let mut texte = format!("Ouvert : {}", ouvert.nom());
                if !ouvert.avertissements.is_empty() {
                    texte = format!("{texte} — {}", ouvert.avertissements.join(" ; "));
                }
                if !ouvert.document.annotations.is_empty() {
                    texte = format!(
                        "{texte} — {} annotation(s) reprise(s)",
                        ouvert.document.annotations.len()
                    );
                }
                self.capture = Some(Capture::nouvelle(
                    ouvert,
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
        match fichiers::enregistrer(&mut capture.ouvert, capture.edition.document()) {
            Ok(chemin) => {
                capture.edition.marquer_enregistre();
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

    /// L'image aplatie du document enregistrable — sans geste ni texte en cours.
    fn aplatie(&mut self) -> Option<ImageRvba> {
        let capture = self.capture.as_mut()?;
        if let Err(raison) = capture.edition.valider_texte() {
            self.signaler(format!("Le texte en cours ne s'écrit pas : {raison}"));
            return None;
        }
        match capture.ouvert.origine.aplatir(capture.edition.document()) {
            Ok(image) => Some(image),
            Err(erreur) => {
                self.signaler(format!("Le rendu a échoué — {erreur}"));
                None
            }
        }
    }

    fn exporter(&mut self) {
        let Some(image) = self.aplatie() else {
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
            Ok(()) => self.dire(format!(
                "Exporté : {}",
                chemin.file_name().unwrap_or_default().to_string_lossy()
            )),
            Err(erreur) => self.signaler(format!("Impossible d'exporter — {erreur}")),
        }
    }

    fn copier(&mut self, ctx: &egui::Context) {
        let Some(image) = self.aplatie() else {
            return;
        };
        ctx.copy_image(egui::ColorImage::from_rgba_unmultiplied(
            [image.largeur() as usize, image.hauteur() as usize],
            image.octets(),
        ));
        self.dire("Image annotée copiée : colle-la où tu veux");
    }

    fn choisir_outil(&mut self, outil: Outil) {
        self.outil = outil;
        if let Some(capture) = &mut self.capture {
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
                Event::Key {
                    key: Key::Delete | Key::Backspace,
                    pressed: true,
                    ..
                } if !saisie => self.supprimer(),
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
        let commande = |touche| KeyboardShortcut::new(Modifiers::COMMAND, touche);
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
        if ctx.input(|i| i.viewport().close_requested())
            && !self.fermeture_permise
            && self
                .capture
                .as_ref()
                .is_some_and(|c| c.edition.est_modifie())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.en_attente = Some(EnAttente::Fermer);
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
            EnAttente::Fermer => "fermer",
            EnAttente::Ouvrir(_) => "ouvrir l'autre capture",
        };
        enum Choix {
            Enregistrer,
            Jeter,
            Rester,
        }
        let mut choix = None;
        let modal = egui::Modal::new(Id::unique("confirmation")).show(ctx, |ui| {
            ui.heading(format!("Enregistrer avant de {suite} ?"));
            ui.label(format!(
                "Les annotations de « {nom} » ne sont pas enregistrées."
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Enregistrer").clicked() {
                    choix = Some(Choix::Enregistrer);
                }
                if ui.button("Ne pas enregistrer").clicked() {
                    choix = Some(Choix::Jeter);
                }
                if ui.button("Annuler").clicked() {
                    choix = Some(Choix::Rester);
                }
            });
        });
        if modal.should_close() && choix.is_none() {
            choix = Some(Choix::Rester);
        }
        let poursuivre = match choix {
            None => return,
            Some(Choix::Rester) => false,
            Some(Choix::Jeter) => true,
            Some(Choix::Enregistrer) => self.enregistrer(),
        };
        let en_attente = self.en_attente.take();
        if !poursuivre {
            return;
        }
        match en_attente {
            Some(EnAttente::Fermer) => {
                self.fermeture_permise = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(EnAttente::Ouvrir(source)) => self.charger(source),
            None => {}
        }
    }

    // --- Les panneaux --------------------------------------------------------------------

    fn barre(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let raccourci =
            |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let (annulable, retablissable, selection, ouverte) = match &self.capture {
            Some(c) => (
                c.edition.peut_annuler(),
                c.edition.peut_retablir(),
                c.edition.selection().is_some(),
                true,
            ),
            None => (false, false, false, false),
        };
        ui.add_space(4.0);
        // Première ligne : le fichier et l'historique ; seconde : de quoi dessiner.
        ui.horizontal(|ui| {
            if ui
                .button("Ouvrir…")
                .on_hover_text(raccourci(Key::O))
                .clicked()
            {
                self.dialogue_ouvrir();
            }
            if ui
                .add_enabled(ouverte, egui::Button::new("Enregistrer"))
                .on_hover_text(format!(
                    "{} — le document, modifiable, à côté de son image",
                    raccourci(Key::S)
                ))
                .clicked()
            {
                self.enregistrer();
            }
            if ui
                .add_enabled(ouverte, egui::Button::new("Exporter…"))
                .on_hover_text(format!("{} — l'image annotée, en PNG", raccourci(Key::E)))
                .clicked()
            {
                self.exporter();
            }
            if ui
                .add_enabled(ouverte, egui::Button::new("Copier"))
                .on_hover_text(format!(
                    "{} — l'image annotée, à coller ailleurs",
                    raccourci(Key::C)
                ))
                .clicked()
            {
                self.copier(&ctx);
            }
            ui.separator();
            if ui
                .add_enabled(annulable, egui::Button::new("Annuler"))
                .on_hover_text(raccourci(Key::Z))
                .clicked()
            {
                self.annuler();
            }
            if ui
                .add_enabled(retablissable, egui::Button::new("Rétablir"))
                .on_hover_text(ctx.format_shortcut(&KeyboardShortcut::new(
                    Modifiers::COMMAND | Modifiers::SHIFT,
                    Key::Z,
                )))
                .clicked()
            {
                self.retablir();
            }
            if ui
                .add_enabled(selection, egui::Button::new("Supprimer"))
                .on_hover_text("Touche Suppr ou ⌫")
                .clicked()
            {
                self.supprimer();
            }
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            for outil in Outil::TOUS {
                if ui
                    .selectable_label(self.outil == outil, outil.nom())
                    .on_hover_text(format!("Touche {}", outil.touche().to_ascii_uppercase()))
                    .clicked()
                {
                    self.choisir_outil(outil);
                }
            }
            ui.separator();
            for (nom, couleur) in PALETTE {
                let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                let peintre = ui.painter();
                let choisie = self.reglages.couleur == couleur;
                peintre.circle_filled(
                    cadre.center(),
                    8.0,
                    Color32::from_rgb(couleur.r, couleur.v, couleur.b),
                );
                peintre.circle_stroke(
                    cadre.center(),
                    if choisie { 10.0 } else { 8.0 },
                    Stroke::new(
                        if choisie { 2.0 } else { 1.0 },
                        if choisie { ACCENT } else { Color32::GRAY },
                    ),
                );
                if reponse.on_hover_text(nom).clicked() {
                    self.reglages.couleur = couleur;
                    if let Some(c) = &mut self.capture {
                        c.edition.colorer_selection(couleur);
                    }
                }
            }
            ui.separator();
            for taille in Taille::TOUTES {
                if ui
                    .selectable_label(self.reglages.taille == taille, taille.nom())
                    .clicked()
                {
                    self.reglages.taille = taille;
                    if let Some(c) = &mut self.capture {
                        c.edition.dimensionner_selection(&self.reglages);
                    }
                }
            }
            let masque_choisi = self.capture.as_ref().is_some_and(|c| {
                c.edition
                    .selection()
                    .and_then(|i| c.edition.document().annotations.get(i))
                    .is_some_and(Annotation::est_un_masque)
            });
            if self.outil == Outil::Masque || masque_choisi {
                ui.separator();
                for (motif, nom) in [(Motif::Mosaique, "Mosaïque"), (Motif::Aplat, "Aplat noir")] {
                    if ui
                        .selectable_label(self.reglages.motif == motif, nom)
                        .clicked()
                    {
                        self.reglages.motif = motif;
                        if let Some(c) = &mut self.capture {
                            c.edition.changer_motif_selection(&self.reglages);
                        }
                    }
                }
            }
        });
        ui.add_space(4.0);
    }

    fn etat(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(c) = &self.capture {
                let o = &c.ouvert.document.origine;
                ui.label(c.ouvert.nom());
                ui.weak(format!("{} × {} px", o.largeur, o.hauteur));
                ui.weak(format!(
                    "{} annotation(s)",
                    c.edition.document().annotations.len()
                ));
                if c.edition.est_modifie() {
                    ui.label("● non enregistré");
                }
            }
            if let Some(m) = &self.message
                && m.depuis.elapsed() < DUREE_MESSAGE
            {
                ui.separator();
                if m.erreur {
                    ui.colored_label(ROUGE, &m.texte);
                } else {
                    ui.label(&m.texte);
                }
                ui.ctx().request_repaint_after(DUREE_MESSAGE);
            }
        });
    }

    fn accueil(&mut self, ui: &mut egui::Ui) {
        let coller = ui
            .ctx()
            .format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::V));
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.heading("Capture-Craft");
            ui.add_space(8.0);
            ui.label("Ouvre une capture pour l'annoter.");
            ui.add_space(8.0);
            if ui.button("Ouvrir une image…").clicked() {
                self.dialogue_ouvrir();
            }
            ui.add_space(8.0);
            ui.weak(format!(
                "ou glisse un fichier PNG dans cette fenêtre, ou colle une image ({coller})"
            ));
        });
    }

    /// L'image, et ce que la souris y fait.
    fn toile(&mut self, ui: &mut egui::Ui) {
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
        let origine = &capture.ouvert.document.origine;
        let (largeur, hauteur) = (origine.largeur as f32, origine.hauteur as f32);
        let disponible = ui.available_rect_before_wrap();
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
        let cadre = Rect::from_min_size(coin, taille);
        capture.cadre = Some((cadre, s));
        let reponse = ui.allocate_rect(cadre, Sense::click_and_drag());
        let peintre = ui.painter_at(disponible);
        peintre.image(
            texture.id(),
            cadre,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        peintre.rect_stroke(
            cadre,
            0.0,
            Stroke::new(1.0, Color32::from_gray(90)),
            StrokeKind::Outside,
        );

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
                edition.appuyer(self.outil, vers_image(depart), tolerance);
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
                match self.outil {
                    Outil::Selection => edition.selectionner(edition.toucher(point, tolerance)),
                    Outil::Texte => {
                        edition.commencer_texte(point, &self.reglages, tolerance);
                        self.donner_le_focus_au_texte = true;
                    }
                    _ => {}
                }
            }
            if reponse.double_clicked()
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
            let survolee = reponse
                .hover_pos()
                .and_then(|pos| edition.toucher(vers_image(pos), tolerance));
            ctx.set_cursor_icon(match self.outil {
                Outil::Selection if edition.geste_en_cours() => CursorIcon::Grabbing,
                Outil::Selection if survolee.is_some() => CursorIcon::Grab,
                Outil::Selection => CursorIcon::Default,
                Outil::Texte => CursorIcon::Text,
                _ => CursorIcon::Crosshair,
            });
        }

        // Le cadre de la sélection, d'après le dernier aperçu : il suit un déplacement.
        if let Some(i) = edition.selection()
            && let Some(boite) = capture
                .demande
                .as_ref()
                .and_then(|d| d.annotations.get(i))
                .and_then(Annotation::boite)
        {
            let r = Rect::from_min_size(
                cadre.min + Vec2::new(boite.x * s, boite.y * s),
                Vec2::new(boite.largeur * s, boite.hauteur * s),
            )
            .expand(3.0);
            peintre.rect_stroke(r, 2.0, Stroke::new(3.0, Color32::WHITE), StrokeKind::Middle);
            peintre.rect_stroke(r, 2.0, Stroke::new(1.5, ACCENT), StrokeKind::Middle);
        }
    }

    /// Le champ où s'écrit le texte en cours, sous lui.
    fn saisie_de_texte(&mut self, ctx: &egui::Context) {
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
        egui::Area::new(Id::unique("saisie-du-texte"))
            .fixed_pos(dessous)
            .order(Order::Foreground)
            .show(ctx, |ui| {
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
                    ui.weak("Entrée : valider · Maj+Entrée : à la ligne · Échap : annuler");
                    if let Some(erreur) = &erreur {
                        ui.colored_label(ROUGE, erreur);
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
            None => "Capture-Craft".to_owned(),
        };
        if titre != self.titre {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titre.clone()));
            self.titre = titre;
        }
    }
}

impl eframe::App for Appli {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.reglages.echelle = ctx.pixels_per_point();
        self.recevoir_le_rendu(&ctx);
        self.fermeture(&ctx);
        self.fichiers_deposes(&ctx);
        self.clavier(&ctx);
        egui::Panel::top("outils").show(ui, |ui| self.barre(ui));
        egui::Panel::bottom("etat").show(ui, |ui| self.etat(ui));
        egui::CentralPanel::default().show(ui, |ui| self.toile(ui));
        self.saisie_de_texte(&ctx);
        self.confirmation(&ctx);
        self.demander_le_rendu(&ctx);
        self.titre(&ctx);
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
    #[test]
    fn l_horodatage_a_la_forme_attendue() {
        let h = super::horodatage();
        assert_eq!(h.len(), 15, "{h}");
        assert_eq!(&h[8..9], "-");
        assert!(h.starts_with("20"), "{h}");
    }
}
