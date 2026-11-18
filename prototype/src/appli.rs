//! L'interface du prototype : une fenêtre de sélection par écran, sur des images figées,
//! puis une vignette d'où l'on copie, glisse-dépose, et où l'on essaie la saisie d'accents.
//!
//! La vignette est la fenêtre racine : c'est la seule dont egui donne la poignée système,
//! et le glisser-déposer en a besoin.

use crate::capture::Ecran;
use crate::geometrie::{ImageRvba, RectPx, reduire, rogner, selection_en_pixels};
use crate::plateforme;
use crate::rapport::{Rapport, RapportSelection, RapportVue};
use eframe::egui;
use egui::{Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const TITRE_SELECTION: &str = "ccraft-selection";

/// Comment les fenêtres de sélection sont posées sur les écrans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Une fenêtre sans bordure, placée et dimensionnée d'après la géométrie de l'écran.
    Fenetre,
    /// Le plein écran sans bordure de la boîte à outils, sur l'écran de rang donné.
    Moniteur,
}

impl Mode {
    pub fn nom(self) -> &'static str {
        match self {
            Mode::Fenetre => "fenetre",
            Mode::Moniteur => "moniteur",
        }
    }
}

pub struct EcranFige {
    pub ecran: Ecran,
    pub image: ImageRvba,
    texture: Option<egui::TextureHandle>,
    debut: Option<Pos2>,
    vue_notee: bool,
}

impl EcranFige {
    pub fn new(ecran: Ecran, image: ImageRvba) -> Self {
        Self { ecran, image, texture: None, debut: None, vue_notee: false }
    }
}

enum Etape {
    Selection,
    Vignette,
    Terminee,
}

enum Action {
    Rien,
    Annulee,
    Choisie(RectPx),
}

struct Vignette {
    image: ImageRvba,
    texture: egui::TextureHandle,
    fichier: PathBuf,
    apercu: PathBuf,
}

pub struct Appli {
    depart: Instant,
    dossier: PathBuf,
    mode: Mode,
    ecrans: Vec<EcranFige>,
    etape: Etape,
    passes: u32,
    rapport: Rapport,
    a_ecrire: bool,
    vignette: Option<Vignette>,
    texte: String,
    journal_glisser: Arc<Mutex<Vec<String>>>,
    presse_papiers: Option<arboard::Clipboard>,
}

impl Appli {
    pub fn new(depart: Instant, dossier: PathBuf, mode: Mode, ecrans: Vec<EcranFige>, rapport: Rapport) -> Self {
        Self {
            depart,
            dossier,
            mode,
            ecrans,
            etape: Etape::Selection,
            passes: 0,
            rapport,
            a_ecrire: true,
            vignette: None,
            texte: String::new(),
            journal_glisser: Arc::new(Mutex::new(Vec::new())),
            presse_papiers: None,
        }
    }

    fn constructeur_de_vue(&self, indice: usize) -> egui::ViewportBuilder {
        let ecran = &self.ecrans[indice].ecran;
        let base = egui::ViewportBuilder::default()
            .with_title(format!("{TITRE_SELECTION}-{}", ecran.rang))
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_has_shadow(false)
            .with_always_on_top();
        match (self.mode, ecran.origine_points, ecran.taille_points) {
            (Mode::Fenetre, Some(origine), Some(taille)) => base.with_position(origine).with_inner_size(taille),
            // Sans géométrie connue, il ne reste que le plein écran de la boîte à outils.
            _ => base.with_monitor(ecran.rang),
        }
    }

    fn passer_a_la_vignette(&mut self, ctx: &egui::Context, indice: usize, zone: RectPx) {
        let resultat = (|| -> Result<Vignette, String> {
            let image = rogner(&self.ecrans[indice].image, zone)?;
            let fichier = self.dossier.join("selection.png");
            let apercu = self.dossier.join("selection-apercu.png");
            enregistrer_png(&fichier, &image)?;
            enregistrer_png(&apercu, &reduire(&image, 192))?;
            let affichee = reduire(&image, 1024);
            let texture = ctx.load_texture(
                "vignette",
                egui::ColorImage::from_rgba_unmultiplied(
                    [affichee.largeur as usize, affichee.hauteur as usize],
                    &affichee.octets,
                ),
                egui::TextureOptions::LINEAR,
            );
            // Le glisser-déposer exige des chemins absolus.
            let fichier = std::fs::canonicalize(&fichier).unwrap_or(fichier);
            let apercu = std::fs::canonicalize(&apercu).unwrap_or(apercu);
            Ok(Vignette { image, texture, fichier, apercu })
        })();
        match resultat {
            Ok(vignette) => {
                self.rapport.selection = Some(RapportSelection {
                    rang_ecran: self.ecrans[indice].ecran.rang,
                    zone_pixels: zone,
                    fichier: vignette.fichier.display().to_string(),
                });
                self.vignette = Some(vignette);
                self.etape = Etape::Vignette;
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            Err(e) => {
                self.rapport.erreurs.push(format!("découpe de la sélection : {e}"));
                self.etape = Etape::Terminee;
            }
        }
        // Les images des écrans ne servent plus : les fenêtres de sélection se ferment
        // dès qu'on cesse de les montrer.
        self.ecrans.clear();
        self.a_ecrire = true;
    }

    fn ui_vignette(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // On ne garde aucun emprunt de `self.vignette` : la suite modifie `self`.
        let Some((texture, dimensions, fichier, apercu)) = self.vignette.as_ref().map(|v| {
            (v.texture.clone(), [v.image.largeur, v.image.hauteur], v.fichier.clone(), v.apercu.clone())
        }) else {
            return;
        };
        let mut copier = false;
        let mut glisser = false;
        let mut fermer = ui.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Frame::central_panel(ui.style()).show(ui, |ui| {
            ui.heading("Capture-Craft — prototype");
            ui.label(format!("{} × {} pixels", dimensions[0], dimensions[1]));
            ui.add_space(4.0);

            let image = egui::Image::new(egui::load::SizedTexture::from_handle(&texture))
                .max_size(Vec2::new(360.0, 180.0))
                .sense(egui::Sense::click_and_drag());
            let reponse = ui.add(image).on_hover_text("Glisse cette image vers une autre application");
            if reponse.drag_started() {
                glisser = true;
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                copier = ui.button("Copier").clicked();
                fermer |= ui.button("Terminer").clicked();
            });

            ui.separator();
            ui.label("Accents — tape : é è ê ë à ç ù ô î ï ñ");
            if ui.add(egui::TextEdit::singleline(&mut self.texte).desired_width(f32::INFINITY)).changed() {
                self.a_ecrire = true;
            }
            ui.monospace(points_de_code(&self.texte).join(" "));

            ui.separator();
            if let Some(etat) = &self.rapport.presse_papiers {
                ui.small(format!("Presse-papiers : {etat}"));
            }
            for ligne in &self.rapport.glisser_deposer {
                ui.small(ligne);
            }
            ui.small(format!("Rapport : {}", self.dossier.join("rapport.json").display()));
        });

        if copier {
            let etat = self.copier();
            self.rapport.presse_papiers = Some(etat);
            self.a_ecrire = true;
        }
        if glisser {
            // Noté avant l'appel : sous Windows il ne rend la main qu'une fois l'image
            // déposée, et le journal doit rester dans l'ordre des faits.
            self.noter_glisser("glisser demandé".into());
            if let Err(e) =
                plateforme::glisser_fichier(frame, fichier, apercu, self.journal_glisser.clone(), ctx.clone())
            {
                self.noter_glisser(format!("glisser refusé : {e}"));
            }
        }
        // Le dépôt est signalé depuis le système, hors de la boucle d'egui : on recopie.
        if self.recopier_le_glisser() {
            self.a_ecrire = true;
        }
        if fermer {
            self.etape = Etape::Terminee;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn noter_glisser(&self, ligne: String) {
        if let Ok(mut journal) = self.journal_glisser.lock() {
            journal.push(ligne);
        }
    }

    /// Verse dans le rapport ce que le glisser-déposer a noté. Dit s'il y avait du nouveau.
    fn recopier_le_glisser(&mut self) -> bool {
        let Ok(journal) = self.journal_glisser.lock() else { return false };
        if journal.len() == self.rapport.glisser_deposer.len() {
            return false;
        }
        self.rapport.glisser_deposer = journal.clone();
        true
    }

    fn ecrire_le_rapport(&mut self) {
        self.recopier_le_glisser();
        self.rapport.saisie.texte = self.texte.clone();
        self.rapport.saisie.points_de_code = points_de_code(&self.texte);
        if let Err(e) = self.rapport.ecrire(&self.dossier) {
            eprintln!("rapport non écrit : {e}");
        }
        self.a_ecrire = false;
    }

    fn copier(&mut self) -> String {
        let Some(vignette) = &self.vignette else { return "rien à copier".into() };
        if self.presse_papiers.is_none() {
            match arboard::Clipboard::new() {
                Ok(p) => self.presse_papiers = Some(p),
                Err(e) => return format!("presse-papiers inaccessible : {e}"),
            }
        }
        let donnees = arboard::ImageData {
            width: vignette.image.largeur as usize,
            height: vignette.image.hauteur as usize,
            bytes: std::borrow::Cow::Borrowed(&vignette.image.octets),
        };
        match self.presse_papiers.as_mut().map(|p| p.set_image(donnees)) {
            Some(Ok(())) => format!("image de {}×{} copiée", vignette.image.largeur, vignette.image.hauteur),
            Some(Err(e)) => format!("copie refusée : {e}"),
            None => "presse-papiers inaccessible".into(),
        }
    }
}

impl eframe::App for Appli {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.passes += 1;

        match self.etape {
            Etape::Selection => {
                egui::Frame::central_panel(ui.style()).show(ui, |ui| {
                    ui.heading("Capture-Craft — prototype");
                    ui.label("Sélection en cours sur les écrans figés.");
                    ui.label("Glisser : une zone · E : l'écran entier · Échap : annuler");
                });

                let mut choix = None;
                // Le clavier va à la fenêtre qui a le focus, et ce peut être celle-ci
                // plutôt qu'une fenêtre de sélection : Échap doit annuler d'où qu'il vienne.
                let mut annulee = ui.input(|i| i.key_pressed(egui::Key::Escape));
                for indice in 0..self.ecrans.len() {
                    let constructeur = self.constructeur_de_vue(indice);
                    let identifiant = egui::ViewportId::from_hash_of(("selection", indice));
                    let (ecran, rapport, depart) = (&mut self.ecrans[indice], &mut self.rapport, self.depart);
                    let action = ctx.show_viewport_immediate(identifiant, constructeur, |ui, _classe| {
                        vue_de_selection(ui, ecran, rapport, depart)
                    });
                    match action {
                        Action::Choisie(zone) => choix = Some((indice, zone)),
                        Action::Annulee => annulee = true,
                        Action::Rien => {}
                    }
                }

                // Les fenêtres n'existent qu'après leur premier affichage : on les élève
                // aux premières passes, et on garde le plus grand nombre trouvé.
                if self.passes <= 5 {
                    if let Some(n) = plateforme::elever_fenetres(TITRE_SELECTION)
                        && Some(n) > self.rapport.fenetres_elevees
                    {
                        self.rapport.fenetres_elevees = Some(n);
                        self.a_ecrire = true;
                    }
                    ctx.request_repaint();
                }

                if let Some((indice, zone)) = choix {
                    self.passer_a_la_vignette(&ctx, indice, zone);
                } else if annulee {
                    self.rapport.erreurs.push("sélection annulée par Échap".into());
                    self.etape = Etape::Terminee;
                    self.a_ecrire = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Etape::Vignette => self.ui_vignette(ui, frame),
            Etape::Terminee => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        if self.a_ecrire {
            self.ecrire_le_rapport();
        }
    }

    /// Dernière écriture, à la sortie — y compris quand la fenêtre est fermée par le système
    /// plutôt que par « Terminer ». Ce qui est arrivé depuis la dernière passe de
    /// l'interface, fin d'un glisser ou avertissement d'une bibliothèque, y entre ici.
    fn on_exit(&mut self) {
        self.ecrire_le_rapport();
    }
}

fn points_de_code(texte: &str) -> Vec<String> {
    texte.chars().map(|c| format!("U+{:04X}", c as u32)).collect()
}

fn en_tableau(r: Rect) -> [f32; 4] {
    [r.min.x, r.min.y, r.max.x, r.max.y]
}

fn enregistrer_png(chemin: &Path, image: &ImageRvba) -> Result<(), String> {
    image::save_buffer(chemin, &image.octets, image.largeur, image.hauteur, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("écriture de {} : {e}", chemin.display()))
}

/// Une fenêtre de sélection : l'image figée d'un écran, plein cadre, et le tracé.
fn vue_de_selection(ui: &mut egui::Ui, fige: &mut EcranFige, rapport: &mut Rapport, depart: Instant) -> Action {
    let ctx = ui.ctx().clone();
    let cadre = ui.max_rect();
    let cote_maximal = ctx.input(|i| i.max_texture_side);

    if fige.texture.is_none() {
        // Une image plus grande que ce que la carte graphique accepte ferait échouer la
        // création de la texture : on la réduit, et on le dit.
        let source = if fige.image.largeur.max(fige.image.hauteur) as usize > cote_maximal {
            rapport.erreurs.push(format!(
                "écran {} : image de {}×{} réduite, la texture est limitée à {cote_maximal} pixels de côté",
                fige.ecran.rang, fige.image.largeur, fige.image.hauteur
            ));
            reduire(&fige.image, cote_maximal as u32)
        } else {
            fige.image.clone()
        };
        fige.texture = Some(ctx.load_texture(
            format!("ecran-{}", fige.ecran.rang),
            egui::ColorImage::from_rgba_unmultiplied(
                [source.largeur as usize, source.hauteur as usize],
                &source.octets,
            ),
            egui::TextureOptions::NEAREST,
        ));
    }

    let taille_image = [fige.image.largeur, fige.image.hauteur];
    let mesure = [taille_image[0] as f32 / cadre.width(), taille_image[1] as f32 / cadre.height()];

    if !fige.vue_notee && cadre.width() > 1.0 && cadre.height() > 1.0 {
        let densite_egui = ctx.pixels_per_point();
        let (exterieur, interieur, densite_fenetre, moniteur, plein_ecran) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.native_pixels_per_point, v.monitor_size, v.fullscreen)
        });
        let reference = densite_fenetre.unwrap_or(densite_egui);
        let juste = |m: f32| (m / reference - 1.0).abs() < 0.01;
        rapport.vues.push(RapportVue {
            rang_ecran: fige.ecran.rang,
            premier_affichage_ms: depart.elapsed().as_secs_f64() * 1000.0,
            taille_vue_points: [cadre.width(), cadre.height()],
            taille_image_pixels: taille_image,
            pixels_par_point_mesures: mesure,
            densite_de_la_fenetre: densite_fenetre,
            densite_egui,
            un_pixel_pour_un: juste(mesure[0]) && juste(mesure[1]),
            rectangle_exterieur: exterieur.map(en_tableau),
            rectangle_interieur: interieur.map(en_tableau),
            taille_du_moniteur_points: moniteur.map(|m| [m.x, m.y]),
            plein_ecran,
            cote_maximal_de_texture: cote_maximal,
        });
        fige.vue_notee = true;
    }

    let (pointeur, pressee, enfoncee, relachee, echap, ecran_entier) = ui.input(|i| {
        let lettre_e = i
            .events
            .iter()
            .any(|e| matches!(e, egui::Event::Text(t) if t.eq_ignore_ascii_case("e")));
        (
            i.pointer.latest_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.key_pressed(egui::Key::Escape),
            lettre_e,
        )
    });

    let mut action = Action::Rien;
    if echap {
        action = Action::Annulee;
    } else if ecran_entier {
        action = Action::Choisie(RectPx { x: 0, y: 0, largeur: taille_image[0], hauteur: taille_image[1] });
    } else if pressee {
        fige.debut = pointeur;
    } else if relachee
        && let (Some(debut), Some(fin)) = (fige.debut.take(), pointeur)
    {
        let (d, f) = (debut - cadre.min, fin - cadre.min);
        if let Some(zone) = selection_en_pixels([d.x, d.y, f.x, f.y], [cadre.width(), cadre.height()], taille_image) {
            action = Action::Choisie(zone);
        }
    }

    let peintre = ui.painter();
    if let Some(texture) = &fige.texture {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        peintre.image(texture.id(), cadre, tout, Color32::WHITE);

        let voile = Color32::from_black_alpha(110);
        let trait_clair = Stroke::new(1.0, Color32::WHITE);
        match (fige.debut, pointeur, enfoncee) {
            (Some(debut), Some(fin), true) => {
                let zone = Rect::from_two_pos(debut, fin).intersect(cadre);
                // Quatre bandes de voile autour de la zone, qui reste intacte.
                peintre.rect_filled(Rect::from_min_max(cadre.min, Pos2::new(cadre.max.x, zone.min.y)), 0.0, voile);
                peintre.rect_filled(Rect::from_min_max(Pos2::new(cadre.min.x, zone.max.y), cadre.max), 0.0, voile);
                peintre.rect_filled(Rect::from_min_max(Pos2::new(cadre.min.x, zone.min.y), Pos2::new(zone.min.x, zone.max.y)), 0.0, voile);
                peintre.rect_filled(Rect::from_min_max(Pos2::new(zone.max.x, zone.min.y), Pos2::new(cadre.max.x, zone.max.y)), 0.0, voile);
                peintre.rect_stroke(zone, 0.0, trait_clair, StrokeKind::Outside);
                let d = zone.min - cadre.min;
                let f = zone.max - cadre.min;
                if let Some(px) = selection_en_pixels([d.x, d.y, f.x, f.y], [cadre.width(), cadre.height()], taille_image) {
                    etiquette(peintre, zone.left_top() + Vec2::new(0.0, -26.0), &format!("{} × {} px", px.largeur, px.hauteur));
                }
            }
            _ => {
                peintre.rect_filled(cadre, 0.0, Color32::from_black_alpha(40));
                if let Some(p) = pointeur {
                    peintre.hline(cadre.x_range(), p.y, trait_clair);
                    peintre.vline(p.x, cadre.y_range(), trait_clair);
                }
            }
        }

        if let Some(p) = pointeur.filter(|p| cadre.contains(*p)) {
            loupe(peintre, texture.id(), cadre, p, taille_image);
        }
    }
    etiquette(
        peintre,
        cadre.left_top() + Vec2::new(16.0, 16.0),
        &format!(
            "{} — {}×{} px — glisser : une zone · E : l'écran entier · Échap : annuler",
            fige.ecran.nom, taille_image[0], taille_image[1]
        ),
    );
    ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
    action
}

fn etiquette(peintre: &egui::Painter, position: Pos2, texte: &str) {
    let galere = peintre.layout_no_wrap(texte.to_owned(), FontId::proportional(15.0), Color32::WHITE);
    let fond = Rect::from_min_size(position, galere.size()).expand2(Vec2::new(8.0, 4.0));
    peintre.rect_filled(fond, 4.0, Color32::from_black_alpha(200));
    peintre.galley(position, galere, Color32::WHITE);
}

/// Un agrandissement ×8 des pixels sous le pointeur. Il se dessine avec la texture déjà
/// chargée : c'est ce que les écrans figés rendent gratuit.
fn loupe(peintre: &egui::Painter, texture: egui::TextureId, cadre: Rect, pointeur: Pos2, taille_image: [u32; 2]) {
    const PIXELS_VUS: f32 = 21.0;
    const COTE: f32 = 168.0;
    let (l, h) = (taille_image[0] as f32, taille_image[1] as f32);
    let centre = Pos2::new(
        (pointeur.x - cadre.min.x) / cadre.width() * l,
        (pointeur.y - cadre.min.y) / cadre.height() * h,
    );
    let demi = PIXELS_VUS / 2.0;
    let uv = Rect::from_min_max(
        Pos2::new((centre.x - demi) / l, (centre.y - demi) / h),
        Pos2::new((centre.x + demi) / l, (centre.y + demi) / h),
    );
    let mut coin = pointeur + Vec2::new(24.0, 24.0);
    if coin.x + COTE > cadre.max.x {
        coin.x = pointeur.x - 24.0 - COTE;
    }
    if coin.y + COTE > cadre.max.y {
        coin.y = pointeur.y - 24.0 - COTE;
    }
    let zone = Rect::from_min_size(coin, Vec2::splat(COTE));
    peintre.rect_filled(zone, 0.0, Color32::BLACK);
    peintre.image(texture, zone, uv, Color32::WHITE);
    peintre.rect_stroke(zone, 0.0, Stroke::new(2.0, Color32::WHITE), StrokeKind::Outside);
    let milieu = zone.center();
    let trait_fin = Stroke::new(1.0, Color32::from_rgb(255, 80, 80));
    peintre.hline(zone.x_range(), milieu.y, trait_fin);
    peintre.vline(milieu.x, zone.y_range(), trait_fin);
}
