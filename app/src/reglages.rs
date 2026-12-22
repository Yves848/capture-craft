//! La fenêtre des réglages — issue #21 : la « configuration » de Capture-Craft. Elle règle
//! la langue de l'application (issue #27), ses mises à jour (issue #28), les captures — leur
//! densité, les fenêtres détourées, le cadre de chacune (issue #42) —, ce qui les suit et les
//! préréglages (issue #34), et le filigrane : où il se pose — à la copie, à l'enregistrement
//! —, ce qu'il dit — un texte, un logo —, son allure et sa place.
//!
//! Dix rubriques à gauche, une page à la fois (issue #89, ADR 0066) : tout à la suite, les
//! derniers réglages ne se trouvaient pas. L'aperçu n'est là que pour le filigrane.
//!
//! Le raccourci d'un préréglage se choisit dans deux listes, pas en appuyant sur les touches
//! (ADR 0035) : un raccourci hors des règles du § 6 ne s'y trouve pas, et un raccourci déjà
//! enregistré n'a pas à être suspendu pour qu'on le choisisse.
//!
//! La langue choisie s'enregistre comme le reste, mais ne prend qu'au prochain lancement
//! (ADR 0025) : la fenêtre le dit tant que la langue en vigueur n'est pas celle qui sera
//! prise.
//!
//! Un réglage s'applique dès qu'on le touche, comme dans les réglages de macOS et de
//! Windows : la copie suivante le porte. Il s'enregistre un instant après, dans le fichier de
//! configuration (ADR 0019). Un réglage qui ne se dessine pas — un caractère absent de la
//! police — ne s'applique pas : le filigrane d'avant reste en vigueur, et la fenêtre le dit.
//!
//! L'aperçu est rendu par le cœur, comme la copie (ADR 0004) : ce qu'il montre est ce que
//! l'image portera.

use std::time::{Duration, Instant};

use ccraft_coeur::{
    ANGLE, Accord, Actions, Ancre, Configuration, CoteDeLaVignette, Couleur,
    DELAI_DU_PRESSE_PAPIERS, DELAIS_DU_PRESSE_PAPIERS, Disposition, ECART, Filigrane, Graisse,
    Hauteur, ImageRvba, Logo, MARGE, ModeDeCapture, ModeDeMiseAJour, Modificateur, NOM_MAX,
    NOM_MAX_DE_THEME, OCTETS_MAX_LOGO, OPACITE, PIXELS, POURCENT, PREREGLAGES_MAX, Prereglage,
    THEME_PAR_DEFAUT, Touche,
};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextureOptions, UiBuilder, Vec2,
};

use crate::apparence;
use crate::cadres::{self, ReglagesCadre, Style};
use crate::composants::{self, Message};
use crate::configuration::Partage;
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::flottant;
use crate::formulaire::{
    self, Echelle, avertir, bloc, glissiere, interrupteur, ligne, note, segments, separer, titre,
};
use crate::icones::Icone;
use crate::langue::{self, Langue, Origine, tr};
use crate::mise_a_jour::{self, Inactive, MiseAJour};
use crate::modele::{Taille, palette};
use crate::plateforme;
use crate::raccourci::{self, Systeme};
use crate::styles::refus_du_nom;
use crate::textes::{self, Textes};

/// Le temps qu'on laisse passer après un changement avant d'écrire le fichier : un curseur
/// qu'on fait glisser ne l'écrit pas à chaque image.
const DELAI_D_ENREGISTREMENT: Duration = Duration::from_millis(600);
/// La capture inventée de l'aperçu.
const EXEMPLE: (u32, u32) = (1280, 800);
/// La hauteur d'une rubrique ; la place de son badge avant son nom, et l'air après lui.
const RUBRIQUE: f32 = 38.0;
const AVANT_LE_NOM: f32 = 45.0;
const APRES_LE_NOM: f32 = 8.0;
/// L'air des rubriques, de part et d'autre de leur colonne.
const AIR_DES_RUBRIQUES: f32 = 10.0;
/// La largeur d'une page au plus, et celle du filigrane, qui laisse la place de son aperçu.
const LARGEUR_D_UNE_PAGE: f32 = 560.0;
const LARGEUR_DU_FILIGRANE: f32 = 374.0;
const MARGE_DE_LA_PAGE: f32 = 22.0;
/// La plus petite largeur de la fenêtre : le filigrane et son aperçu y tiennent.
const LARGEUR_MIN: f32 = 940.0;

/// La colonne des rubriques : plus large où le texte est plus grand, pour que le plus long de
/// leurs noms y tienne.
fn largeur_des_rubriques(m: &apparence::Mesures) -> f32 {
    if m.texte > 13.0 { 264.0 } else { 240.0 }
}

/// Une page des réglages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Rubrique {
    #[default]
    Langue,
    MisesAJour,
    Captures,
    Cadre,
    ApresLaCapture,
    Prereglages,
    Themes,
    Vignette,
    Filigrane,
    TexteReconnu,
}

impl Rubrique {
    const TOUTES: [Rubrique; 10] = [
        Rubrique::Langue,
        Rubrique::MisesAJour,
        Rubrique::Captures,
        Rubrique::Cadre,
        Rubrique::ApresLaCapture,
        Rubrique::Prereglages,
        Rubrique::Themes,
        Rubrique::Vignette,
        Rubrique::Filigrane,
        Rubrique::TexteReconnu,
    ];

    fn nom(self) -> &'static str {
        self.nom_dans(tr())
    }

    fn nom_dans(self, t: &'static Textes) -> &'static str {
        let r = &t.reglages;
        match self {
            Rubrique::Langue => r.langue,
            Rubrique::MisesAJour => t.mise_a_jour.titre,
            Rubrique::Captures => r.captures,
            Rubrique::Cadre => r.cadre_de_chaque_capture,
            Rubrique::ApresLaCapture => r.apres_la_capture,
            Rubrique::Prereglages => r.prereglages,
            Rubrique::Themes => t.themes.groupe,
            Rubrique::Vignette => r.vignette,
            Rubrique::Filigrane => r.filigrane,
            Rubrique::TexteReconnu => r.texte_reconnu,
        }
    }

    /// Ce que règle la page, sous son nom.
    fn detail(self) -> Option<&'static str> {
        let r = &tr().reglages;
        match self {
            Rubrique::MisesAJour => Some(tr().mise_a_jour.detail),
            Rubrique::ApresLaCapture => Some(r.apres_la_capture_detail),
            Rubrique::Prereglages => Some(r.prereglages_detail),
            Rubrique::Themes => Some(tr().themes.detail),
            Rubrique::Filigrane => Some(r.filigrane_pose_sur),
            _ => None,
        }
    }

    fn icone(self) -> (Icone, Color32) {
        use flottant::{BLEU, GRIS, MENTHE, SARCELLE, VIOLET};
        match self {
            Rubrique::Langue => (Icone::Phylactere, VIOLET),
            Rubrique::MisesAJour => (Icone::Enregistrer, MENTHE),
            Rubrique::Captures => (Icone::Viseur, BLEU),
            Rubrique::Cadre => (Icone::Cadre, SARCELLE),
            Rubrique::ApresLaCapture => (Icone::CopierEtFermer, BLEU),
            Rubrique::Prereglages => (Icone::Numero, MENTHE),
            Rubrique::Themes => (Icone::Theme, VIOLET),
            Rubrique::Vignette => (Icone::Fenetre, BLEU),
            Rubrique::Filigrane => (Icone::Tampon, GRIS),
            Rubrique::TexteReconnu => (Icone::Texte, VIOLET),
        }
    }
}

/// Le nom des réglages, comme chaque système nomme les siens.
pub fn nom() -> &'static str {
    if cfg!(target_os = "macos") {
        tr().reglages.nom_macos
    } else {
        tr().reglages.nom_ailleurs
    }
}

/// Le nom d'une des neuf places d'un filigrane seul.
fn nom_d_ancre(ancre: Ancre) -> &'static str {
    let rang = Ancre::TOUTES.iter().position(|a| *a == ancre).unwrap_or(0);
    tr().reglages.ancres[rang]
}

/// Le texte d'une couleur de la palette, ou son code.
fn nom_de_couleur(couleur: Couleur) -> String {
    palette()
        .iter()
        .find(|(_, c)| *c == couleur)
        .map_or_else(|| couleur.to_string(), |(nom, _)| (*nom).to_owned())
}

fn vers_egui(c: Couleur) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.v, c.b, c.a)
}

pub struct FenetreDesReglages {
    ctx: egui::Context,
    rubrique: Rubrique,
    configuration: Partage,
    mise_a_jour: MiseAJour,
    /// Ce que la chaîne sait des raccourcis des préréglages.
    raccourcis: raccourci::Etats,
    /// Ce que montrent les contrôles : la configuration en vigueur, et ce qu'on vient d'y
    /// changer — qui peut ne pas se dessiner.
    brouillon: Configuration,
    /// Le dernier brouillon proposé à la configuration, pour ne pas le proposer à chaque
    /// image.
    propose: Configuration,
    /// La génération de la configuration que le brouillon a vue : une autre, c'est qu'une
    /// autre fenêtre l'a écrite — l'éditeur, ses thèmes (issue #64).
    generation: u64,
    /// Pourquoi le brouillon ne s'applique pas.
    refus: Option<String>,
    /// Quand écrire le fichier : un peu après le dernier changement appliqué.
    a_enregistrer: Option<Instant>,
    /// L'échec du dernier enregistrement.
    echec_d_enregistrement: Option<String>,
    /// Les valeurs qu'un choix quitté retrouve : la marge en passant de la mosaïque à une
    /// ancre, la hauteur en pixels en revenant de la hauteur relative.
    memoire: Memoire,
    exemple: ImageRvba,
    apercu: Option<egui::TextureHandle>,
    /// Le filigrane que montre l'aperçu.
    apercu_de: Option<Filigrane>,
    logo: Option<(Logo, egui::TextureHandle, (u32, u32))>,
    message: Option<Message>,
    /// Le dialogue qui choisit le logo du filigrane, ouvert.
    choix_du_logo: Option<Dialogue<()>>,
    /// La page, où se montrent les messages.
    zone_de_la_page: Option<Rect>,
    fermer: bool,
}

struct Memoire {
    /// Le cadre d'office qu'on retrouve en revenant de « Aucun ».
    cadre: ReglagesCadre,
    /// Les modificateurs choisis pour chaque préréglage, qu'il ait une touche ou non.
    modificateurs: Vec<Modificateur>,
    /// Un raccourci choisi qu'on n'a pas pu poser, sous son préréglage : ⇧⌘4.
    refus_de_raccourci: Option<(usize, String)>,
    marge: f32,
    ecart: f32,
    ancre: Ancre,
    pourcent: f32,
    pixels: f32,
}

impl FenetreDesReglages {
    pub fn new(
        ctx: &egui::Context,
        configuration: Partage,
        mise_a_jour: MiseAJour,
        raccourcis: raccourci::Etats,
    ) -> FenetreDesReglages {
        let generation = configuration.generation();
        let brouillon = configuration.configuration();
        let mut fenetre = FenetreDesReglages {
            ctx: ctx.clone(),
            rubrique: Rubrique::default(),
            propose: brouillon.clone(),
            generation,
            brouillon,
            refus: None,
            a_enregistrer: None,
            echec_d_enregistrement: None,
            memoire: Memoire {
                cadre: ReglagesCadre::default().vers(Style::Filet),
                modificateurs: Vec::new(),
                refus_de_raccourci: None,
                marge: 2.0,
                ecart: 8.0,
                ancre: Ancre::BasDroite,
                pourcent: 4.0,
                pixels: 32.0,
            },
            exemple: exemple(),
            apercu: None,
            apercu_de: None,
            logo: None,
            message: None,
            choix_du_logo: None,
            zone_de_la_page: None,
            fermer: false,
            configuration,
            mise_a_jour,
            raccourcis,
        };
        fenetre.retenir();
        fenetre
    }

    pub fn identifiant() -> egui::ViewportId {
        egui::ViewportId::from_hash_of("reglages")
    }

    pub fn fenetre() -> egui::ViewportBuilder {
        apparence::barre_de_titre(
            egui::ViewportBuilder::default()
                .with_title(textes::titre_de_fenetre(nom()))
                .with_app_id(plateforme::APPLICATION)
                .with_inner_size([1060.0, 700.0])
                .with_min_inner_size([LARGEUR_MIN, 580.0]),
        )
    }

    /// Reprend la configuration en vigueur — à la réouverture de la fenêtre.
    pub fn relire(&mut self) {
        if self.a_enregistrer.is_none() && self.refus.is_none() {
            self.generation = self.configuration.generation();
            self.brouillon = self.configuration.configuration();
            self.propose = self.brouillon.clone();
            self.retenir();
        }
    }

    /// Ce qu'une autre fenêtre a écrit dans la configuration — l'éditeur, ses thèmes (issue
    /// #64) ; le menu de l'icône, le projet en cours (issue #68) — entre dans le brouillon :
    /// sans quoi le réglage suivant, proposé de lui, l'effacerait sans rien dire. Un brouillon
    /// en attente, ou que la configuration refuse, garde ce qu'on y tape ; les thèmes et le
    /// projet y sont ceux de la configuration.
    fn suivre_la_configuration(&mut self) {
        let generation = self.configuration.generation();
        if generation == self.generation {
            return;
        }
        self.generation = generation;
        let en_vigueur = self.configuration.configuration();
        if self.brouillon == self.propose && self.refus.is_none() {
            self.brouillon = en_vigueur.clone();
            self.propose = en_vigueur;
        } else {
            for c in [&mut self.brouillon, &mut self.propose] {
                c.themes = en_vigueur.themes.clone();
                c.theme = en_vigueur.theme.clone();
                c.projet = en_vigueur.projet.clone();
                c.profils = en_vigueur.profils.clone();
            }
        }
    }

    /// Garde de quoi retrouver les valeurs d'un choix qu'on quitte.
    fn retenir(&mut self) {
        if let Some(cadre) = &self.brouillon.cadre {
            self.memoire.cadre = ReglagesCadre::d_office(cadre);
        }
        self.memoire.modificateurs = self
            .brouillon
            .prereglages
            .iter()
            .map(|p| p.raccourci.map_or(Modificateur::Commande, Accord::avec))
            .collect();
        self.memoire.refus_de_raccourci = None;
        let dessin = &self.brouillon.filigrane.dessin;
        match dessin.disposition {
            Disposition::Ancre { ancre, marge } => {
                self.memoire.ancre = ancre;
                self.memoire.marge = marge;
            }
            Disposition::Mosaique { ecart } => self.memoire.ecart = ecart,
        }
        match dessin.hauteur {
            Hauteur::Relative { pourcent } => self.memoire.pourcent = pourcent,
            Hauteur::Fixe { pixels } => self.memoire.pixels = pixels,
        }
    }

    /// Propose le brouillon à la configuration s'il a changé, et écrit le fichier quand son
    /// heure est venue.
    fn appliquer(&mut self) {
        if self.brouillon != self.propose {
            self.propose = self.brouillon.clone();
            match self.configuration.appliquer(self.brouillon.clone()) {
                Ok(()) => {
                    // Ce qu'on vient d'appliquer, le brouillon l'a déjà.
                    self.generation = self.configuration.generation();
                    self.refus = None;
                    self.a_enregistrer = Some(Instant::now() + DELAI_D_ENREGISTREMENT);
                    // La chaîne enregistre les raccourcis des préréglages, même cachée.
                    self.ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
                Err(raison) => self.refus = Some(raison),
            }
        }
        if let Some(quand) = self.a_enregistrer {
            let maintenant = Instant::now();
            if maintenant >= quand || self.fermer {
                self.enregistrer();
            } else {
                self.ctx.request_repaint_after_for(
                    quand - maintenant,
                    FenetreDesReglages::identifiant(),
                );
            }
        }
    }

    fn enregistrer(&mut self) {
        self.a_enregistrer = None;
        match self.configuration.enregistrer() {
            Ok(mise_de_cote) => {
                self.echec_d_enregistrement = None;
                if let Some(cote) = mise_de_cote {
                    self.message = Some(Message::info((tr().reglages.ancienne_gardee)(
                        &cote.file_name().unwrap_or_default().to_string_lossy(),
                    )));
                }
            }
            Err(e) => self.echec_d_enregistrement = Some(e),
        }
    }

    /// Rend l'aperçu à nouveau si le filigrane a changé et qu'il se dessine.
    fn rafraichir_l_apercu(&mut self) {
        let dessin = &self.brouillon.filigrane.dessin;
        if self.apercu.is_some() && self.apercu_de.as_ref() == Some(dessin) {
            return;
        }
        let image = match dessin.preparer() {
            Ok(pret) => match pret.poser(&self.exemple) {
                Ok(image) => image,
                Err(_) => return,
            },
            // L'aperçu d'avant reste ; la raison se lit sous lui.
            Err(_) if self.apercu.is_some() => return,
            Err(_) => self.exemple.clone(),
        };
        self.apercu = Some(self.ctx.load_texture(
            "apercu-du-filigrane",
            egui::ColorImage::from_rgba_unmultiplied(
                [image.largeur() as usize, image.hauteur() as usize],
                image.octets(),
            ),
            TextureOptions::LINEAR,
        ));
        self.apercu_de = Some(dessin.clone());
    }

    fn choisir_un_logo(&mut self) {
        let demande = Demande::ouvrir(
            tr().reglages.choisir_le_logo,
            tr().commun.image_png,
            &["png"],
        );
        self.choix_du_logo
            .get_or_insert_with(|| Dialogue::nouveau(demande, ()));
    }

    /// Ouvre le dialogue du logo s'il est demandé, et prend l'image qu'on y choisit.
    fn recevoir_le_logo(&mut self, ctx: &egui::Context) {
        let choisi = dialogues::suivre(&mut self.choix_du_logo, ctx, Place::Fenetre);
        let Some(((), Some(chemin))) = choisi else {
            return;
        };
        let lu = std::fs::metadata(&chemin)
            .map_err(|e| e.to_string())
            .and_then(|m| {
                if m.len() as usize > OCTETS_MAX_LOGO {
                    Err((tr().reglages.logo_trop_lourd)(
                        (m.len() / 1024) as usize,
                        OCTETS_MAX_LOGO / 1024,
                    ))
                } else {
                    std::fs::read(&chemin).map_err(|e| e.to_string())
                }
            })
            .and_then(|png| Logo::depuis_png(png).map_err(|e| e.to_string()));
        match lu {
            Ok(logo) => self.brouillon.filigrane.dessin.logo = Some(logo),
            Err(e) => {
                self.message = Some(Message::echec((tr().reglages.pas_un_logo)(
                    &chemin.file_name().unwrap_or_default().to_string_lossy(),
                    &e,
                )))
            }
        }
    }

    /// La vignette du logo choisi, et ses dimensions.
    fn vignette_du_logo(&mut self) -> Option<(egui::TextureId, (u32, u32))> {
        let logo = self.brouillon.filigrane.dessin.logo.as_ref()?;
        if self.logo.as_ref().is_none_or(|(l, _, _)| l != logo) {
            let image = logo.image().ok()?;
            let texture = self.ctx.load_texture(
                "logo-du-filigrane",
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.largeur() as usize, image.hauteur() as usize],
                    image.octets(),
                ),
                TextureOptions::LINEAR,
            );
            self.logo = Some((logo.clone(), texture, (image.largeur(), image.hauteur())));
        }
        self.logo.as_ref().map(|(_, t, d)| (t.id(), *d))
    }

    /// Dessine la fenêtre. Rend faux quand elle doit se fermer.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.fermer = true;
        }
        self.suivre_la_configuration();
        plateforme::fondre_les_barres_de_titre();
        flottant::poser_la_fenetre(ui.painter(), ui.max_rect());
        egui::Panel::left("rubriques-des-reglages")
            .exact_size(largeur_des_rubriques(apparence::mesures()))
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin::symmetric(AIR_DES_RUBRIQUES as i8, 0)))
            .show(ui, |ui| self.rubriques(ui));
        flottant::poser_la_toile(ui.painter(), ui.available_rect_before_wrap(), false);
        egui::CentralPanel::default()
            .frame(Frame::new())
            .show(ui, |ui| self.page(ui));

        self.recevoir_le_logo(&ctx);
        self.appliquer();
        self.rafraichir_l_apercu();
        if let Some(zone) = self.zone_de_la_page {
            composants::bandeau(&ctx, zone, &mut self.message, "reglages");
        }
        if self.fermer && self.a_enregistrer.is_some() {
            self.enregistrer();
        }
        !self.fermer
    }

    /// La colonne des rubriques, et dessous, où s'enregistrent les réglages.
    fn rubriques(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let m = apparence::mesures();
        let colonne = ui.max_rect();
        let haut = if m.barre_fondue { 48.0 } else { 20.0 };
        composants::barre_de_titre(ui, colonne.with_max_y(colonne.top() + haut + 24.0));
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add_space(haut);
        let titre = ui
            .painter()
            .layout_no_wrap(nom().to_owned(), apparence::gras(19.0), j.texte);
        let (cadre, reponse) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
        reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, nom()));
        let place = cadre.left_center() + Vec2::new(9.0, -titre.size().y / 2.0);
        ui.painter().galley(place, titre, j.texte);
        ui.add_space(10.0);
        for rubrique in Rubrique::TOUTES {
            let choisie = self.rubrique == rubrique;
            let nom = rubrique.nom();
            let (rect, reponse, _) = composants::rangee(ui, RUBRIQUE, 9, choisie, nom);
            let y = rect.center().y;
            let badge =
                Rect::from_center_size(egui::pos2(rect.left() + 20.0, y), Vec2::splat(26.0));
            let (icone, teinte) = rubrique.icone();
            flottant::badge(ui.painter(), badge, icone, teinte);
            let police = if choisie {
                apparence::gras(m.texte)
            } else {
                FontId::proportional(m.texte)
            };
            let x = rect.left() + AVANT_LE_NOM;
            let largeur = rect.right() - APRES_LE_NOM - x;
            let galee = composants::ligne_coupee(ui.ctx(), nom, police, j.texte, largeur);
            ui.painter()
                .galley(egui::pos2(x, y - galee.size().y / 2.0), galee, j.texte);
            if reponse.clicked() {
                self.rubrique = rubrique;
            }
        }
        let pied = Rect::from_min_max(
            egui::pos2(colonne.left() + 9.0, colonne.bottom() - 34.0),
            egui::pos2(colonne.right() - 9.0, colonne.bottom() - 10.0),
        );
        if let Ok(texte) = self.etat() {
            let petite = FontId::proportional(m.petit);
            let largeur = pied.width();
            let galee = composants::ligne_coupee(ui.ctx(), &texte, petite, j.texte_second, largeur);
            let coupe = galee.elided;
            let reponse = ui.interact(pied, ui.scope_id().with("etat"), Sense::hover());
            reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &texte));
            ui.painter().galley(
                pied.left_center() - Vec2::new(0.0, galee.size().y / 2.0),
                galee,
                j.texte_second,
            );
            if coupe {
                reponse.on_hover_text(texte);
            }
        }
    }

    /// La page de la rubrique choisie. Ce qui empêche un réglage de s'appliquer ou de
    /// s'enregistrer se lit en tête, quelle que soit la page.
    fn page(&mut self, ui: &mut egui::Ui) {
        let zone = ui.max_rect();
        self.zone_de_la_page = Some(zone);
        let dedans = zone.shrink2(Vec2::new(MARGE_DE_LA_PAGE, 0.0));
        let filigrane = self.rubrique == Rubrique::Filigrane;
        let largeur = if filigrane {
            LARGEUR_DU_FILIGRANE
        } else {
            dedans.width().min(LARGEUR_D_UNE_PAGE)
        };
        let formulaire = dedans.with_max_x(dedans.left() + largeur);
        // Jusqu'à la marge : la barre de défilement s'y tient, hors des blocs.
        let defile = formulaire.with_max_x(formulaire.right() + MARGE_DE_LA_PAGE / 2.0);
        ui.scope_builder(UiBuilder::new().max_rect(defile), |ui| {
            ScrollArea::vertical()
                .id_salt(self.rubrique)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(largeur);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.add_space(18.0);
                    formulaire::tete(
                        ui,
                        self.rubrique.icone(),
                        self.rubrique.nom(),
                        self.rubrique.detail(),
                    );
                    ui.add_space(4.0);
                    if let Err(echec) = self.etat() {
                        bloc(ui, |ui| avertir(ui, &echec));
                    }
                    match self.rubrique {
                        Rubrique::Langue => self.langue(ui),
                        Rubrique::MisesAJour => self.mises_a_jour(ui),
                        Rubrique::Captures => self.captures(ui),
                        Rubrique::Cadre => self.cadre_d_office(ui),
                        Rubrique::ApresLaCapture => self.apres_la_capture(ui),
                        Rubrique::Prereglages => self.prereglages(ui),
                        Rubrique::Themes => self.themes(ui),
                        Rubrique::Vignette => self.vignette(ui),
                        Rubrique::Filigrane => self.filigrane(ui),
                        Rubrique::TexteReconnu => self.texte_reconnu(ui),
                    }
                    ui.add_space(22.0);
                });
        });
        if filigrane {
            let apercu = dedans.with_min_x(formulaire.right() + MARGE_DE_LA_PAGE);
            ui.scope_builder(UiBuilder::new().max_rect(apercu), |ui| self.apercu(ui));
        }
    }

    /// Où en sont les réglages : où ils s'enregistrent, ou ce qui l'empêche.
    fn etat(&self) -> Result<String, String> {
        let r = &tr().reglages;
        if let Some(refus) = &self.refus {
            Err((r.refus)(refus))
        } else if let Err(e) = self.configuration.fichier() {
            // Avant l'attente d'un enregistrement : il n'aboutira pas.
            Err((r.nulle_part)(&e))
        } else if let Some(echec) = &self.echec_d_enregistrement {
            Err((r.pas_enregistre)(echec))
        } else if let Some(illisible) = self.configuration.illisible() {
            Err((r.rien_n_est_applique)(&illisible))
        } else if self.a_enregistrer.is_some() {
            Ok(r.enregistrement.to_owned())
        } else {
            match self.configuration.fichier() {
                Ok(fichier) => Ok((r.enregistres_dans)(&fichier.display().to_string())),
                Err(e) => Err((r.nulle_part)(&e)),
            }
        }
    }

    /// La langue de l'application : celle du système, ou une qu'on choisit. Elle prend au
    /// prochain lancement : la section dit laquelle sera prise, et pourquoi.
    fn langue(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let actif = self
            .brouillon
            .langue
            .as_deref()
            .and_then(|code| Langue::TOUTES.iter().position(|l| l.code() == code))
            .map_or(0, |rang| rang + 1);
        let mut choix = vec![r.langue_du_systeme];
        choix.extend(Langue::TOUTES.iter().map(|l| l.nom_propre()));
        bloc(ui, |ui| {
            match segments(ui, "langue", &choix, actif) {
                Some(0) => self.brouillon.langue = None,
                Some(rang) => {
                    self.brouillon.langue = Some(Langue::TOUTES[rang - 1].code().to_owned())
                }
                None => {}
            }
            // Ce que le prochain lancement prendra, d'après les langues du système lues à
            // celui-ci : les changer d'ici là, c'est aussi changer la réponse.
            let prise = langue::resoudre(
                self.brouillon.langue.as_deref(),
                langue::du_systeme_au_lancement(),
            );
            let nom = (r.nom_dans_la_phrase)(prise.langue);
            match &prise.origine {
                Origine::Choisie => {}
                Origine::Systeme => note(ui, &(r.suit_le_systeme)(nom)),
                Origine::ParDefaut => note(ui, &(r.par_defaut)(nom)),
                Origine::Inconnue(code) => avertir(ui, &(r.langue_inconnue)(code, nom)),
            }
            if prise.langue != langue::courante() {
                avertir(ui, r.au_prochain_lancement);
            }
        });
    }

    /// La langue du texte reconnu (issue #35, ADR 0039) : celle que cherche le moteur du
    /// système, ou une qu'on choisit. Une langue écrite à la main dans la configuration, que
    /// le formulaire ne propose pas, y paraît sous son code : elle reste choisie.
    fn texte_reconnu(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let langue = &mut self.brouillon.texte_reconnu.langue;
        let mut codes: Vec<String> = Langue::TOUTES.iter().map(|l| l.code().to_owned()).collect();
        if let Some(autre) = langue.as_ref().filter(|c| !codes.contains(c)) {
            codes.push(autre.clone());
        }
        let mut choix = vec![r.langue_automatique.to_owned()];
        choix.extend(codes.iter().map(|code| {
            Langue::TOUTES
                .iter()
                .find(|l| l.code() == code)
                .map_or_else(|| code.clone(), |l| l.nom_propre().to_owned())
        }));
        let choix: Vec<&str> = choix.iter().map(String::as_str).collect();
        let actif = langue
            .as_ref()
            .and_then(|code| codes.iter().position(|c| c == code))
            .map_or(0, |rang| rang + 1);
        bloc(ui, |ui| {
            match segments(ui, "langue-du-texte", &choix, actif) {
                Some(0) => *langue = None,
                Some(rang) => *langue = codes.get(rang - 1).cloned(),
                None => {}
            }
            let detail = if cfg!(target_os = "macos") {
                r.langue_du_texte_macos
            } else if cfg!(target_os = "windows") {
                r.langue_du_texte_windows
            } else {
                r.langue_du_texte_linux
            };
            note(ui, detail);
            if langue.is_some() {
                note(ui, r.langue_du_texte_choisie);
            }
        });
    }

    /// Les mises à jour (ADR 0026) : le mode, ce que la mise à jour fait, et où elle en est.
    fn mises_a_jour(&mut self, ui: &mut egui::Ui) {
        let m = &tr().mise_a_jour;
        let rang = |mode| {
            ModeDeMiseAJour::TOUS
                .iter()
                .position(|m| *m == mode)
                .unwrap_or(0)
        };
        bloc(ui, |ui| {
            if let Some(choisi) = segments(
                ui,
                "mise-a-jour",
                &m.modes,
                rang(self.brouillon.mise_a_jour),
            ) {
                self.brouillon.mise_a_jour = ModeDeMiseAJour::TOUS[choisi];
            }
            note(ui, m.modes_detail[rang(self.brouillon.mise_a_jour)]);
        });
        ui.add_space(8.0);
        bloc(ui, |ui| self.etat_de_la_mise_a_jour(ui));
    }

    /// La version installée, où en est sa mise à jour, et de quoi la lancer.
    fn etat_de_la_mise_a_jour(&mut self, ui: &mut egui::Ui) {
        let m = &tr().mise_a_jour;

        titre(ui, concat!("Capture-Craft · ", env!("CARGO_PKG_AUTHORS")));
        let version = self.mise_a_jour.version().to_string();
        let etat = self.mise_a_jour.etat();
        match etat {
            mise_a_jour::Etat::Inactive(Inactive::Essai) => {
                return note(ui, &(m.version_d_essai)(&version));
            }
            mise_a_jour::Etat::Inactive(Inactive::SansVersionPubliee) => {
                return note(ui, &(m.sans_version_publiee)(&version));
            }
            _ => {}
        }
        match self.mise_a_jour.reelle() {
            Some(reelle) => avertir(ui, &(m.version_simulee)(&version, &reelle.to_string())),
            None => note(ui, &(m.version_installee)(&version)),
        }
        if self.configuration.illisible().is_some() {
            avertir(ui, m.configuration_illisible);
        }
        let (texte, echec) = match &etat {
            mise_a_jour::Etat::Inactive(_) | mise_a_jour::Etat::Attente => {
                (m.pas_encore.to_owned(), false)
            }
            mise_a_jour::Etat::Recherche => (m.recherche.to_owned(), false),
            mise_a_jour::Etat::AJour { quand } => ((m.a_jour)(&mise_a_jour::quand(*quand)), false),
            mise_a_jour::Etat::Disponible(p) => ((m.disponible)(&p.version.to_string()), false),
            mise_a_jour::Etat::Telechargement(v) => ((m.telechargement)(&v.to_string()), false),
            mise_a_jour::Etat::Installee(v) => ((m.installee)(&v.to_string()), false),
            mise_a_jour::Etat::Echec { raison, quand, .. } => {
                ((m.echec)(raison, &mise_a_jour::quand(*quand)), true)
            }
        };
        if echec {
            avertir(ui, &texte);
        } else {
            note(ui, &texte);
        }
        ui.horizontal(|ui| {
            if matches!(etat, mise_a_jour::Etat::Installee(_)) {
                if composants::bouton_secondaire(ui, m.relancer).clicked() {
                    self.mise_a_jour.demander_la_relance();
                }
                return;
            }
            let libre = !etat.occupe();
            if ui
                .add_enabled_ui(libre, |ui| composants::bouton_secondaire(ui, m.rechercher))
                .inner
                .clicked()
            {
                self.mise_a_jour.rechercher();
            }
            if libre
                && etat.a_installer().is_some()
                && composants::bouton_secondaire(ui, m.installer).clicked()
            {
                self.mise_a_jour.installer();
            }
        });
        // Une recherche ou une installation en cours se suit sans qu'on bouge la souris.
        if etat.occupe() {
            self.ctx.request_repaint_after_for(
                Duration::from_millis(500),
                FenetreDesReglages::identifiant(),
            );
        }
    }

    /// Le cadre posé d'office sur chaque capture (issue #42) : un style de cadre de l'éditeur
    /// et les réglages que ce style montre dans l'éditeur.
    fn cadre_d_office(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let mut choisis = match &self.brouillon.cadre {
            Some(cadre) => ReglagesCadre::d_office(cadre),
            None => ReglagesCadre {
                style: Style::Aucun,
                ..self.memoire.cadre.clone()
            },
        };
        bloc(ui, |ui| {
            // Le fond dégradé n'y est pas : la configuration ne le connaît pas.
            let rang = Style::D_OFFICE
                .iter()
                .position(|s| *s == choisis.style)
                .unwrap_or(0);
            if let Some(n) = segments(ui, "style-du-cadre", &r.styles_du_cadre, rang) {
                let style = Style::D_OFFICE[n];
                choisis = if choisis.style == Style::Aucun {
                    ReglagesCadre {
                        style,
                        ..self.memoire.cadre.vers(style)
                    }
                } else {
                    choisis.vers(style)
                };
            }
            let style = choisis.style;
            if style != Style::Aucun {
                note(ui, style.description());
                let options = style.options();
                if options.taille {
                    separer(ui);
                    let tailles = [style.taille(0), style.taille(1), style.taille(2)];
                    let actuelle = Taille::TOUTES
                        .iter()
                        .position(|t| *t == choisis.taille)
                        .unwrap_or(1);
                    if let Some(n) = segments(ui, "taille-du-cadre", &tailles, actuelle) {
                        choisis.taille = Taille::TOUTES[n];
                    }
                }
                if options.couleur {
                    separer(ui);
                    ligne(ui, r.couleur, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (nom, couleur) in cadres::palette_du_cadre() {
                            if composants::pastille(
                                ui,
                                vers_egui(couleur),
                                choisis.couleur == couleur,
                                nom,
                            )
                            .clicked()
                            {
                                choisis.couleur = couleur;
                            }
                        }
                    });
                }
                let o = &tr().outils;
                if options.coins {
                    separer(ui);
                    interrupteur(ui, &mut choisis.coins, o.coins_arrondis, None);
                }
                if options.fond {
                    separer(ui);
                    interrupteur(ui, &mut choisis.fond_blanc, o.fond_blanc, None);
                }
                if options.relief {
                    separer(ui);
                    interrupteur(ui, &mut choisis.creux, o.en_creux, None);
                }
                if options.cotes {
                    for (rang, nom) in o.cotes_dechires.iter().enumerate() {
                        separer(ui);
                        interrupteur(ui, &mut choisis.cotes[rang], nom, None);
                    }
                    // Une déchirure a un côté au moins : le dernier ne se décoche pas.
                    if !choisis.cotes.contains(&true) {
                        choisis.cotes = self.memoire.cadre.cotes;
                    }
                }
                self.memoire.cadre = choisis.clone();
            }
        });
        note(ui, r.cadre_de_chaque_capture_detail);
        self.brouillon.cadre = choisis.vers_la_configuration();
    }

    /// Ce qui suit chaque capture (issue #34, ADR 0035).
    fn apres_la_capture(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        titre(ui, &(r.chaque_capture)(raccourci::etiquette()));
        bloc(ui, |ui| {
            cases_des_actions(ui, &mut self.brouillon.apres_capture);
        });
        note(ui, r.chaque_capture_detail);
    }

    /// Les préréglages : des captures qui ont leur raccourci, et ce qui les suit (issue #34).
    fn prereglages(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let nombre = self.brouillon.prereglages.len();
        self.memoire
            .modificateurs
            .resize(nombre, Modificateur::Commande);
        let mut a_retirer = None;
        for rang in 0..nombre {
            ui.push_id(("prereglage", rang), |ui| {
                ui.add_space(2.0);
                if bloc(ui, |ui| self.prereglage(ui, rang)) {
                    a_retirer = Some(rang);
                }
            });
        }
        if let Some(rang) = a_retirer {
            self.brouillon.prereglages.remove(rang);
            self.memoire.modificateurs.remove(rang);
            self.memoire.refus_de_raccourci = None;
        }
        ui.add_space(4.0);
        if nombre < PREREGLAGES_MAX {
            if composants::bouton_secondaire(ui, r.ajouter_un_prereglage).clicked() {
                self.brouillon.prereglages.push(Prereglage {
                    profil: None,
                    nom: (r.nouveau_prereglage)(nombre + 1),
                    raccourci: None,
                    mode: ModeDeCapture::Zone,
                    actions: Actions {
                        sur_l_ecran: false,
                        vignette: false,
                        copier: true,
                        annoter: false,
                    },
                });
                self.memoire.modificateurs.push(Modificateur::Commande);
            }
        } else {
            note(ui, &(r.trop_de_prereglages)(PREREGLAGES_MAX));
        }
        note(
            ui,
            &(r.regle_des_raccourcis)(
                &raccourci::modificateurs(Modificateur::Commande, Systeme::ICI),
                &raccourci::modificateurs(Modificateur::Option, Systeme::ICI),
            ),
        );
    }

    /// Les thèmes (issue #64, ADR 0046) : celui où s'ouvre l'éditeur, et ceux qu'on y a
    /// enregistrés, à renommer ou à retirer. Ils se créent dans l'éditeur.
    fn themes(&mut self, ui: &mut egui::Ui) {
        let t = &tr().themes;
        if self.brouillon.themes.is_empty() {
            bloc(ui, |ui| note(ui, t.aucun));
            return;
        }
        let mut choisi = self.brouillon.theme.clone();
        bloc(ui, |ui| {
            ui.horizontal(|ui| {
                // Plus longue qu'un nom de ligne : à sa largeur, la liste après elle.
                let j = apparence::jetons();
                ui.label(RichText::new(t.ouvrir_sur).color(j.texte_second));
                let en_vigueur = choisi.clone();
                let en_vigueur = en_vigueur.as_deref().unwrap_or(THEME_PAR_DEFAUT);
                formulaire::liste(ui, "theme-en-cours", en_vigueur, 200.0, |ui| {
                    ui.selectable_value(&mut choisi, None, THEME_PAR_DEFAUT);
                    for theme in &self.brouillon.themes {
                        ui.selectable_value(&mut choisi, Some(theme.nom.clone()), &theme.nom);
                    }
                });
            });
        });
        ui.add_space(8.0);
        self.brouillon.theme = choisi;
        let mut a_retirer = None;
        bloc(ui, |ui| {
            for rang in 0..self.brouillon.themes.len() {
                if rang > 0 {
                    separer(ui);
                }
                ui.push_id(("theme", rang), |ui| {
                    let avant = self.brouillon.themes[rang].nom.clone();
                    ligne(ui, t.nom, |ui| {
                        let largeur = (ui.available_width() - 96.0).max(80.0);
                        let id = ui.scope_id().with("nom-du-theme");
                        let nom = &mut self.brouillon.themes[rang].nom;
                        formulaire::champ(ui, id, nom, NOM_MAX_DE_THEME, largeur);
                        if composants::bouton_secondaire(ui, tr().reglages.retirer).clicked() {
                            a_retirer = Some(rang);
                        }
                    });
                    // Renommé, le thème en cours le reste.
                    let nom = self.brouillon.themes[rang].nom.clone();
                    if nom != avant && self.brouillon.theme.as_deref() == Some(avant.as_str()) {
                        self.brouillon.theme = Some(nom.clone());
                    }
                    let autres: Vec<_> = self
                        .brouillon
                        .themes
                        .iter()
                        .enumerate()
                        .filter(|(n, _)| *n != rang)
                        .map(|(_, t)| t.clone())
                        .collect();
                    match refus_du_nom(&nom, &autres, None) {
                        Some(raison) => avertir(ui, &raison),
                        None if self.brouillon.theme.as_deref() == Some(nom.as_str()) => {
                            note(ui, t.en_cours)
                        }
                        None => {}
                    }
                });
            }
        });
        if let Some(rang) = a_retirer {
            let retire = self.brouillon.themes.remove(rang);
            if self.brouillon.theme.as_deref() == Some(retire.nom.as_str()) {
                self.brouillon.theme = None;
            }
        }
    }

    /// Un préréglage : son nom, son raccourci et ce qu'on en sait, son mode, ses actions.
    /// Rend vrai quand on demande de le retirer.
    fn prereglage(&mut self, ui: &mut egui::Ui, rang: usize) -> bool {
        let r = &tr().reglages;
        let mut retirer = false;
        ligne(ui, r.nom_du_prereglage, |ui| {
            let largeur = (ui.available_width() - 96.0).max(80.0);
            let id = ui.scope_id().with("nom-du-prereglage");
            let nom = &mut self.brouillon.prereglages[rang].nom;
            formulaire::champ(ui, id, nom, NOM_MAX, largeur);
            retirer = composants::bouton_secondaire(ui, r.retirer).clicked();
        });
        separer(ui);

        // Le raccourci : les modificateurs, puis la touche.
        let actuel = self.brouillon.prereglages[rang].raccourci;
        let avec = actuel.map_or(self.memoire.modificateurs[rang], Accord::avec);
        let mut choisi: Option<(Modificateur, Option<Touche>)> = None;
        ligne(ui, r.raccourci, |ui| {
            let noms: Vec<String> = Modificateur::TOUS
                .iter()
                .map(|m| raccourci::modificateurs(*m, Systeme::ICI))
                .collect();
            let noms: Vec<&str> = noms.iter().map(String::as_str).collect();
            let rang_avec = Modificateur::TOUS
                .iter()
                .position(|m| *m == avec)
                .unwrap_or(0);
            if let Some(n) = segments(ui, "modificateurs", &noms, rang_avec) {
                choisi = Some((Modificateur::TOUS[n], actuel.map(Accord::touche)));
            }
            let nom_de =
                |touche: Option<Touche>| touche.map_or(r.aucune_touche.to_owned(), Touche::nom);
            let en_vigueur = nom_de(actuel.map(Accord::touche));
            formulaire::liste(ui, "touche", &en_vigueur, 92.0, |ui| {
                for touche in std::iter::once(None).chain(Touche::toutes().into_iter().map(Some)) {
                    // ⇧⌘4 reste à la capture : il ne se propose pas.
                    let permise = touche.is_none_or(|t| Accord::nouveau(avec, t).is_ok());
                    let est = actuel.map(Accord::touche) == touche;
                    if ui
                        .add_enabled(permise, egui::Button::selectable(est, nom_de(touche)))
                        .clicked()
                        && !est
                    {
                        choisi = Some((avec, touche));
                    }
                }
            });
        });
        if let Some((avec, touche)) = choisi {
            self.memoire.modificateurs[rang] = avec;
            self.memoire.refus_de_raccourci = None;
            self.brouillon.prereglages[rang].raccourci = match touche {
                None => None,
                Some(touche) => match Accord::nouveau(avec, touche) {
                    Ok(accord) => Some(accord),
                    Err(_) => {
                        let essai = raccourci::modificateurs(avec, Systeme::ICI) + &touche.nom();
                        self.memoire.refus_de_raccourci =
                            Some((rang, (r.raccourci_reserve)(&essai)));
                        None
                    }
                },
            };
        }
        self.etat_du_raccourci(ui, rang);
        separer(ui);
        ligne(ui, r.mode, |ui| {
            let s = &tr().selection;
            let mode = &mut self.brouillon.prereglages[rang].mode;
            let actif = ModeDeCapture::TOUS
                .iter()
                .position(|m| m == mode)
                .unwrap_or(0);
            if let Some(n) = segments(ui, "mode", &[s.zone, s.fenetre], actif) {
                *mode = ModeDeCapture::TOUS[n];
            }
        });
        separer(ui);
        let t = &tr().profils;
        ligne(ui, t.prereglage, |ui| {
            let profils = &self.brouillon.profils;
            let choix = &mut self.brouillon.prereglages[rang].profil;
            let nom = |i| crate::appli::nom_du_profil(profils, i);
            let actuel = choix.map_or(t.dernier, nom);
            formulaire::liste(ui, "profil", actuel, 200.0, |ui| {
                ui.selectable_value(choix, None, t.dernier);
                for i in 0..profils.liste.len() {
                    ui.selectable_value(choix, Some(i), nom(i));
                }
            });
        });
        separer(ui);
        cases_des_actions(ui, &mut self.brouillon.prereglages[rang].actions);
        retirer
    }

    /// Ce qu'on sait du raccourci d'un préréglage : rien à savoir sans raccourci, le même
    /// qu'un autre, prêt, ou ce qui l'empêche de marcher.
    fn etat_du_raccourci(&self, ui: &mut egui::Ui, rang: usize) {
        let r = &tr().reglages;
        if let Some((refuse, raison)) = &self.memoire.refus_de_raccourci
            && *refuse == rang
        {
            return avertir(ui, raison);
        }
        let prereglage = &self.brouillon.prereglages[rang];
        let Some(accord) = prereglage.raccourci else {
            return note(ui, r.sans_raccourci);
        };
        if let Some(autre) = self
            .brouillon
            .prereglages
            .iter()
            .enumerate()
            .find(|(n, p)| *n != rang && p.raccourci == Some(accord))
        {
            return avertir(ui, &(r.meme_raccourci)(&autre.1.nom));
        }
        let touche = raccourci::etiquette_de(accord, Systeme::ICI);
        // Le verdict vient de la chaîne, qui enregistre une fois la configuration appliquée.
        let applique = self.propose == self.brouillon && self.refus.is_none();
        match self.raccourcis.verdict(accord).filter(|_| applique) {
            // Refusé : la barre d'état dit pourquoi rien ne s'applique.
            None if self.refus.is_some() => {}
            None => note(ui, r.raccourci_en_attente),
            Some(verdict) if verdict.est_pret() => {
                note(ui, &verdict.phrase_de_prereglage(&prereglage.nom, &touche))
            }
            Some(verdict) => avertir(ui, &verdict.phrase_de_prereglage(&prereglage.nom, &touche)),
        }
    }

    /// La réduction à 1× (ADR 0028), qui vaut pour toutes les sorties à la fois, et les fenêtres
    /// détourées (issue #41).
    fn captures(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let b = &mut self.brouillon;
        bloc(ui, |ui| {
            let detail = if b.reduire_a_1x {
                r.reduire_a_1x_detail
            } else {
                r.sans_reduction_detail
            };
            interrupteur(ui, &mut b.reduire_a_1x, r.reduire_a_1x, Some(detail));
            separer(ui);
            let detail = if b.fenetres_detourees {
                r.fenetres_detourees_detail
            } else {
                r.fenetres_brutes_detail
            };
            let nom = r.fenetres_detourees;
            interrupteur(ui, &mut b.fenetres_detourees, nom, Some(detail));
        });
    }

    /// La vignette : son coin (issue #33), ce qui la ferme, et le temps que reste celle d'une
    /// capture faite pour le presse-papiers seulement (issue #73).
    fn vignette(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        bloc(ui, |ui| {
            let rang = match self.brouillon.vignette.cote {
                CoteDeLaVignette::Gauche => 0,
                CoteDeLaVignette::Droite => 1,
            };
            let cotes = &r.cotes_de_la_vignette;
            if let Some(choisi) = segments(ui, "cote-de-la-vignette", cotes, rang) {
                self.brouillon.vignette.cote =
                    [CoteDeLaVignette::Gauche, CoteDeLaVignette::Droite][choisi.min(1)];
            }
            note(ui, r.cote_de_la_vignette_detail);
            separer(ui);
            interrupteur(
                ui,
                &mut self.brouillon.vignette.fermer_apres_glisser,
                r.fermer_apres_glisser,
                Some(r.fermer_apres_glisser_detail),
            );
        });
        titre(ui, r.delai_du_presse_papiers);
        bloc(ui, |ui| {
            // Au défaut, rien ne s'écrit — la 0.11.0 lit encore le fichier ; une valeur écrite à la
            // main ne change que si on touche au curseur.
            let mut secondes = self.brouillon.vignette.secondes_du_presse_papiers();
            let (min, max) = DELAIS_DU_PRESSE_PAPIERS;
            let touche = ligne(ui, r.delai, |ui| {
                let echelle = Echelle::entiere(r.suffixe_secondes);
                glissiere(ui, &mut secondes, min..=max, echelle)
            });
            if touche {
                self.brouillon.vignette.delai_du_presse_papiers =
                    (secondes != DELAI_DU_PRESSE_PAPIERS).then_some(secondes);
            }
            let ctrl = ui.ctx().format_modifiers(egui::Modifiers::CTRL);
            note(ui, &(r.delai_du_presse_papiers_detail)(&ctrl));
        });
    }

    /// Le filigrane : où il se pose, ce qu'il dit, son allure et sa place.
    fn filigrane(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        titre(ui, r.ou_le_poser);
        bloc(ui, |ui| {
            let reglage = &mut self.brouillon.filigrane;
            let detail = Some(r.a_la_copie_detail);
            interrupteur(ui, &mut reglage.a_la_copie, r.a_la_copie, detail);
            separer(ui);
            let detail = Some(r.a_l_enregistrement_detail);
            let nom = r.a_l_enregistrement;
            interrupteur(ui, &mut reglage.a_l_enregistrement, nom, detail);
            if !reglage.a_la_copie && !reglage.a_l_enregistrement {
                avertir(ui, r.pose_nulle_part);
            } else if reglage.dessin.est_vide() {
                avertir(ui, r.ni_texte_ni_logo);
            }
        });

        titre(ui, r.ce_qu_il_dit);
        bloc(ui, |ui| self.ce_que_dit_le_filigrane(ui));
        titre(ui, r.son_allure);
        bloc(ui, |ui| self.allure_du_filigrane(ui));
        titre(ui, r.sa_place);
        bloc(ui, |ui| self.place_du_filigrane(ui));
        note(ui, r.encadree_detail);
    }

    fn ce_que_dit_le_filigrane(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let r = &tr().reglages;
        let dessin = &mut self.brouillon.filigrane.dessin;
        let id = egui::Id::unique("texte-du-filigrane");
        formulaire::champ_multiligne(ui, id, &mut dessin.texte, r.invite_du_texte);
        separer(ui);
        ligne(ui, r.graisse, |ui| {
            let grasse = dessin.graisse == Graisse::Grasse;
            match segments(ui, "graisse", &[r.normale, r.grasse], usize::from(grasse)) {
                Some(0) => dessin.graisse = Graisse::Normale,
                Some(_) => dessin.graisse = Graisse::Grasse,
                None => {}
            }
        });
        separer(ui);
        ligne(ui, r.couleur, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (nom, couleur) in palette() {
                if composants::pastille(ui, vers_egui(couleur), dessin.couleur == couleur, nom)
                    .clicked()
                {
                    dessin.couleur = couleur;
                }
            }
        });
        if !palette().iter().any(|(_, c)| *c == dessin.couleur) {
            note(ui, &(r.couleur_du_fichier)(&nom_de_couleur(dessin.couleur)));
        }
        separer(ui);
        ligne(ui, r.lisere, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if pastille_aucune(ui, dessin.lisere.is_none()).clicked() {
                dessin.lisere = None;
            }
            for (nom, couleur) in palette() {
                if composants::pastille(ui, vers_egui(couleur), dessin.lisere == Some(couleur), nom)
                    .clicked()
                {
                    dessin.lisere = Some(couleur);
                }
            }
        });
        if let Some(lisere) = dessin.lisere
            && !palette().iter().any(|(_, c)| *c == lisere)
        {
            note(ui, &(r.lisere_du_fichier)(&nom_de_couleur(lisere)));
        }

        let mut choisir = false;
        let mut retirer = false;
        let vignette = self.vignette_du_logo();
        let dessin = &mut self.brouillon.filigrane.dessin;
        separer(ui);
        ligne(ui, r.logo, |ui| {
            if let Some((texture, (l, h))) = vignette {
                let echelle = (28.0 / h as f32).min(120.0 / l as f32);
                ui.add(egui::Image::new((
                    texture,
                    Vec2::new(l as f32 * echelle, h as f32 * echelle),
                )));
                ui.label(
                    RichText::new(format!("{l} × {h}"))
                        .size(apparence::mesures().petit)
                        .color(j.texte_second),
                );
                retirer = composants::bouton_secondaire(ui, r.retirer).clicked();
            }
            let texte = if dessin.logo.is_some() {
                r.changer
            } else {
                r.choisir_une_image
            };
            choisir = composants::bouton_secondaire(ui, texte).clicked();
        });
        note(ui, r.logo_detail);
        if retirer {
            self.brouillon.filigrane.dessin.logo = None;
        }
        if choisir {
            self.choisir_un_logo();
        }
    }

    fn allure_du_filigrane(&mut self, ui: &mut egui::Ui) {
        let r = &tr().reglages;
        let pourcent = tr().commun.suffixe_pourcent;
        let dessin = &mut self.brouillon.filigrane.dessin;
        ligne(ui, r.opacite, |ui| {
            let plage = OPACITE.0..=OPACITE.1;
            glissiere(ui, &mut dessin.opacite, plage, Echelle::entiere(pourcent));
        });
        separer(ui);
        ligne(ui, r.hauteur, |ui| {
            let relative = matches!(dessin.hauteur, Hauteur::Relative { .. });
            match segments(
                ui,
                "hauteur",
                &[r.selon_l_image, r.en_pixels],
                usize::from(!relative),
            ) {
                Some(0) if !relative => {
                    dessin.hauteur = Hauteur::Relative {
                        pourcent: self.memoire.pourcent,
                    }
                }
                Some(1) if relative => {
                    dessin.hauteur = Hauteur::Fixe {
                        pixels: self.memoire.pixels,
                    }
                }
                _ => {}
            }
        });
        ligne(ui, "", |ui| match &mut dessin.hauteur {
            Hauteur::Relative { pourcent } => {
                pourcents(ui, pourcent, POURCENT);
                self.memoire.pourcent = *pourcent;
            }
            Hauteur::Fixe { pixels } => {
                let echelle = Echelle {
                    logarithmique: true,
                    ..Echelle::entiere(" px")
                };
                glissiere(ui, pixels, PIXELS.0..=PIXELS.1, echelle);
                self.memoire.pixels = *pixels;
            }
        });
        note(ui, r.hauteur_detail);
        separer(ui);
        ligne(ui, r.angle, |ui| {
            let plage = ANGLE.0..=ANGLE.1;
            glissiere(ui, &mut dessin.angle, plage, Echelle::entiere("°"));
        });
        if dessin.angle != 0.0 {
            ligne(ui, "", |ui| {
                if composants::bouton_secondaire(ui, r.droit).clicked() {
                    dessin.angle = 0.0;
                }
            });
        }
    }

    fn place_du_filigrane(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let r = &tr().reglages;
        let dessin = &mut self.brouillon.filigrane.dessin;
        let choisie = match dessin.disposition {
            Disposition::Ancre { ancre, .. } => Some(ancre),
            Disposition::Mosaique { .. } => None,
        };
        ligne(ui, "", |ui| {
            match segments(
                ui,
                "disposition",
                &[r.un_seul, r.en_mosaique],
                usize::from(choisie.is_none()),
            ) {
                Some(0) if choisie.is_none() => {
                    dessin.disposition = Disposition::Ancre {
                        ancre: self.memoire.ancre,
                        marge: self.memoire.marge,
                    }
                }
                Some(1) if choisie.is_some() => {
                    dessin.disposition = Disposition::Mosaique {
                        ecart: self.memoire.ecart,
                    }
                }
                _ => {}
            }
        });
        match &mut dessin.disposition {
            Disposition::Ancre { ancre, marge } => {
                separer(ui);
                ligne(ui, r.coin, |ui| {
                    if let Some(nouvelle) = grille_des_ancres(ui, Some(*ancre)) {
                        *ancre = nouvelle;
                    }
                    ui.label(RichText::new(nom_d_ancre(*ancre)).color(j.texte_second));
                });
                separer(ui);
                ligne(ui, r.marge, |ui| {
                    pourcents(ui, marge, MARGE);
                });
                note(ui, r.marge_detail);
                self.memoire.marge = *marge;
                self.memoire.ancre = *ancre;
            }
            Disposition::Mosaique { ecart } => {
                separer(ui);
                ligne(ui, r.ecart, |ui| {
                    pourcents(ui, ecart, ECART);
                });
                note(ui, r.ecart_detail);
                self.memoire.ecart = *ecart;
            }
        }
    }

    fn apercu(&mut self, ui: &mut egui::Ui) {
        let j = apparence::jetons();
        let Some(texture) = &self.apercu else {
            return;
        };
        let disponible = ui.available_size() - Vec2::new(0.0, 64.0);
        let (l, h) = (EXEMPLE.0 as f32, EXEMPLE.1 as f32);
        let echelle = (disponible.x / l).min(disponible.y / h).max(0.05);
        let reglage = &self.brouillon.filigrane;
        let m = apparence::mesures();
        ui.add_space(22.0);
        ui.vertical_centered(|ui| {
            let image = egui::Image::new((texture.id(), Vec2::new(l * echelle, h * echelle)))
                .corner_radius(CornerRadius::same(12));
            let reponse = ui.add(image);
            ui.painter().rect_stroke(
                reponse.rect,
                CornerRadius::same(12),
                Stroke::new(1.0, j.filet),
                StrokeKind::Outside,
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new((tr().reglages.apercu)(
                    EXEMPLE.0,
                    EXEMPLE.1,
                    reglage.a_la_copie,
                    reglage.a_l_enregistrement,
                ))
                .size(m.petit)
                .color(j.texte_second),
            );
        });
    }
}

/// Un nombre en pourcents, à une décimale.
fn pourcents(ui: &mut egui::Ui, valeur: &mut f32, (min, max): (f32, f32)) {
    let echelle = Echelle {
        pas: 0.5,
        decimal: true,
        ..Echelle::entiere(tr().commun.suffixe_pourcent)
    };
    glissiere(ui, valeur, min..=max, echelle);
}

/// La pastille « aucun liseré » : un cercle barré, comme « aucune couleur » sous macOS.
fn pastille_aucune(ui: &mut egui::Ui, choisie: bool) -> egui::Response {
    let j = apparence::jetons();
    let (cadre, reponse) = ui.allocate_exact_size(composants::PASTILLE, Sense::click());
    reponse.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, true, choisie, tr().commun.aucun)
    });
    let t = composants::survol(ui, &reponse, true);
    let centre = cadre.center();
    let rayon = 7.5 + 0.8 * t;
    let peintre = ui.painter();
    peintre.circle_stroke(centre, rayon, Stroke::new(1.0, j.texte_second));
    let biais = Vec2::new(rayon, -rayon) * std::f32::consts::FRAC_1_SQRT_2;
    peintre.line_segment([centre - biais, centre + biais], Stroke::new(1.5, j.erreur));
    if choisie {
        peintre.circle_stroke(centre, 12.0, Stroke::new(2.0, Color32::WHITE));
    } else if t > 0.0 {
        peintre.circle_stroke(
            centre,
            12.0,
            Stroke::new(1.0, j.texte_second.gamma_multiply(t)),
        );
    }
    reponse.on_hover_text(tr().commun.aucun)
}

/// Ce qui suit une capture : la bibliothèque, toujours — un oui qu'on ne change pas —, puis
/// l'annotation sur l'écran figé, la vignette, la copie, l'éditeur.
fn cases_des_actions(ui: &mut egui::Ui, actions: &mut Actions) {
    let r = &tr().reglages;
    formulaire::toujours(ui, r.ranger_dans_la_bibliotheque);
    for (action, nom) in [
        (&mut actions.sur_l_ecran, r.annoter_sur_l_ecran),
        (&mut actions.vignette, r.montrer_la_vignette),
        (&mut actions.copier, r.copier_l_image),
        (&mut actions.annoter, r.ouvrir_dans_l_editeur),
    ] {
        separer(ui);
        interrupteur(ui, action, nom, None);
    }
    if actions.aucune() {
        note(ui, r.rien_que_ranger);
    }
}

/// Les neuf places d'un filigrane seul, en trois rangées : rend celle qu'on vient de choisir.
fn grille_des_ancres(ui: &mut egui::Ui, choisie: Option<Ancre>) -> Option<Ancre> {
    let j = apparence::jetons();
    let case = Vec2::new(30.0, 22.0);
    let ecart = 4.0;
    let taille = Vec2::new(case.x * 3.0 + ecart * 2.0, case.y * 3.0 + ecart * 2.0);
    let (cadre, _) = ui.allocate_exact_size(taille, Sense::hover());
    let mut cliquee = None;
    for ancre in Ancre::TOUTES {
        let (colonne, ligne) = ancre.place();
        let coin = cadre.min
            + Vec2::new(
                colonne as f32 * (case.x + ecart),
                ligne as f32 * (case.y + ecart),
            );
        let rect = egui::Rect::from_min_size(coin, case);
        let reponse = ui
            .interact(
                rect,
                ui.scope_id().with(("ancre", ancre.place())),
                Sense::click(),
            )
            .on_hover_text(nom_d_ancre(ancre));

        let t = composants::survol(ui, &reponse, true);
        let arrondi = CornerRadius::same(4);
        let peintre = ui.painter();
        if choisie == Some(ancre) {
            peintre.rect_filled(rect, arrondi, j.accent);
            peintre.circle_filled(rect.center(), 3.0, j.sur_accent);
        } else {
            peintre.rect_filled(rect, arrondi, j.groupe);
            if t > 0.0 {
                peintre.rect_filled(rect, arrondi, j.survol.gamma_multiply(t));
            }
            peintre.rect_stroke(rect, arrondi, Stroke::new(1.0, j.filet), StrokeKind::Inside);
        }
        if reponse.clicked() {
            cliquee = Some(ancre);
        }
    }
    cliquee
}

/// Une capture inventée, pour l'aperçu : une fenêtre sombre et une page claire, sur un
/// bureau clair — pour voir le filigrane sur les deux.
fn exemple() -> ImageRvba {
    let (largeur, hauteur) = EXEMPLE;
    let mut octets = Vec::with_capacity((largeur * hauteur * 4) as usize);
    let dans = |x: u32, y: u32, x0: u32, y0: u32, x1: u32, y1: u32| {
        (x0..x1).contains(&x) && (y0..y1).contains(&y)
    };
    for y in 0..hauteur {
        for x in 0..largeur {
            let pixel: [u8; 3] = if !dans(x, y, 48, 40, 1232, 760) {
                [0xe9, 0xec, 0xf2]
            } else if y < 84 {
                if [(76, 62), (100, 62), (124, 62)]
                    .iter()
                    .any(|&(cx, cy): &(i32, i32)| {
                        let (dx, dy) = (x as i32 - cx, y as i32 - cy);
                        dx * dx + dy * dy <= 49
                    })
                {
                    [0xff, 0x5f, 0x57]
                } else {
                    [0x2b, 0x2f, 0x38]
                }
            } else if x < 360 {
                // La barre latérale sombre, et ses entrées.
                let rang = (y - 84) / 44;
                if (y - 84) % 44 >= 16
                    && (y - 84) % 44 < 28
                    && x >= 80
                    && x < 200 + (rang * 37 % 110)
                {
                    [0x8a, 0x94, 0xa6]
                } else if rang == 2 && dans(x, y, 60, 172, 340, 216) {
                    [0x3a, 0x40, 0x4d]
                } else {
                    [0x1e, 0x21, 0x28]
                }
            } else {
                // La page claire, et ses lignes de texte.
                let rang = (y - 84) / 34;
                let fin = 600 + (rang * 157 % 560);
                if (y - 84) % 34 >= 14 && (y - 84) % 34 < 24 && x >= 400 && x < fin.min(1190) {
                    if rang == 0 {
                        [0x1d, 0x23, 0x30]
                    } else {
                        [0x5b, 0x63, 0x73]
                    }
                } else if dans(x, y, 400, 470, 820, 690) {
                    [0xd6, 0xe4, 0xff]
                } else {
                    [0xf8, 0xf9, 0xfb]
                }
            };
            octets.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
    }
    ImageRvba::new(largeur, hauteur, octets).expect("l'exemple a la taille annoncée")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fenetre() -> FenetreDesReglages {
        let partage = Partage::depuis(Err("pas de fichier".into()));
        FenetreDesReglages::new(
            &egui::Context::default(),
            partage.clone(),
            MiseAJour::demarrer(partage, || {}),
            raccourci::Etats::default(),
        )
    }

    /// Une fenêtre où chaque page a de quoi régler : un préréglage, un thème, un cadre.
    fn garnie() -> FenetreDesReglages {
        let mut f = fenetre();
        f.brouillon.prereglages = vec![Prereglage {
            profil: None,
            nom: "Zone et copie".into(),
            // Sans touche, changer de modificateurs n'écrit rien : il n'y a pas de raccourci.
            raccourci: Accord::nouveau(Modificateur::Commande, Touche::Fonction(6)).ok(),
            mode: ModeDeCapture::Zone,
            actions: Actions::default(),
        }];
        f.brouillon.themes = vec![ccraft_coeur::Theme::nomme("Charte")];
        f.brouillon.cadre = ReglagesCadre {
            style: Style::Relief,
            ..f.memoire.cadre.vers(Style::Relief)
        }
        .vers_la_configuration();
        f.appliquer();
        assert!(f.refus.is_none(), "{:?}", f.refus);
        f
    }

    /// Un contrôle de la fenêtre, tel que le lit un lecteur d'écran.
    #[derive(Clone, Debug)]
    struct Controle {
        nom: String,
        role: egui::accesskit::Role,
        place: Rect,
        /// On peut le cliquer, et le cliquer changerait quelque chose.
        agit: bool,
    }

    /// Une passe de la fenêtre, assez haute pour que rien n'y défile.
    fn passe(
        ctx: &egui::Context,
        f: &mut FenetreDesReglages,
        evenements: Vec<egui::Event>,
    ) -> Vec<Controle> {
        use egui::accesskit::{Role, Toggled};
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(LARGEUR_MIN, 2400.0),
            )),
            events: evenements,
            ..Default::default()
        };
        let mut sortie = ctx.run_ui(entree, |ui| {
            f.afficher(ui);
        });
        sortie.textures_delta.clear();
        let maj = sortie.platform_output.accesskit_update.expect("accesskit");
        maj.nodes
            .iter()
            .filter_map(|(_, n)| {
                let b = n.bounds()?;
                let coche = n.toggled() == Some(Toggled::True);
                Some(Controle {
                    nom: n.label().unwrap_or_default().to_owned(),
                    role: n.role(),
                    place: Rect::from_min_max(
                        egui::pos2(b.x0 as f32, b.y0 as f32),
                        egui::pos2(b.x1 as f32, b.y1 as f32),
                    ),
                    agit: !n.is_disabled() && !(n.role() == Role::RadioButton && coche),
                })
            })
            .collect()
    }

    fn cliquer(ctx: &egui::Context, f: &mut FenetreDesReglages, la: egui::Pos2) {
        let bouton = |pressed| egui::Event::PointerButton {
            pos: la,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        passe(ctx, f, vec![egui::Event::PointerMoved(la)]);
        passe(ctx, f, vec![bouton(true)]);
        passe(ctx, f, vec![bouton(false)]);
    }

    /// La fenêtre ouverte sur une page par un clic dans la colonne, et les contrôles de la page.
    fn ouverte(rubrique: Rubrique) -> (egui::Context, FenetreDesReglages, Vec<Controle>) {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        ctx.enable_accesskit();
        let mut f = garnie();
        passe(&ctx, &mut f, vec![]);
        let colonne = largeur_des_rubriques(apparence::mesures());
        let rangee = passe(&ctx, &mut f, vec![])
            .into_iter()
            .find(|c| c.nom == rubrique.nom() && c.place.right() < colonne)
            .unwrap_or_else(|| panic!("{rubrique:?} n'est pas dans la colonne"));
        cliquer(&ctx, &mut f, rangee.place.center());
        assert_eq!(f.rubrique, rubrique, "le clic n'ouvre pas la page");
        passe(&ctx, &mut f, vec![]);
        let page = passe(&ctx, &mut f, vec![])
            .into_iter()
            .filter(|c| c.place.left() > colonne)
            .collect();
        (ctx, f, page)
    }

    /// Les dix pages s'ouvrent, et chaque interrupteur, chaque choix qu'elles montrent change le
    /// réglage : un contrôle redessiné qui ne ferait rien ne se verrait pas autrement.
    #[test]
    fn chaque_controle_de_chaque_page_change_un_reglage() {
        use egui::accesskit::Role;
        for rubrique in Rubrique::TOUTES {
            let (ctx, mut f, page) = ouverte(rubrique);
            let depart = f.brouillon.clone();
            let actifs: Vec<_> = page
                .iter()
                .filter(|c| c.agit && matches!(c.role, Role::CheckBox | Role::RadioButton))
                .collect();
            assert_eq!(
                actifs.is_empty(),
                rubrique == Rubrique::Themes,
                "{rubrique:?} : {page:?}"
            );
            for controle in actifs {
                // La même page, remise au départ : le clic d'avant peut l'avoir changée.
                f.brouillon = depart.clone();
                f.appliquer();
                passe(&ctx, &mut f, vec![]);
                cliquer(&ctx, &mut f, controle.place.center());
                assert!(
                    f.brouillon != depart,
                    "{rubrique:?} : « {} » ne change rien",
                    controle.nom
                );
            }
        }
    }

    /// Sans fichier où les enregistrer, la page le dit du début à la fin : un avertissement qui
    /// s'efface le temps d'un enregistrement la ferait sauter sous la souris.
    #[test]
    fn sans_fichier_l_avertissement_reste() {
        let mut f = fenetre();
        let dit = f.etat();
        assert!(dit.is_err(), "{dit:?}");
        f.brouillon.filigrane.a_la_copie ^= true;
        f.appliquer();
        assert_eq!(f.etat(), dit, "en attendant d'enregistrer");
        f.enregistrer();
        assert_eq!(f.etat(), dit, "une fois l'enregistrement refusé");
    }

    /// À la plus petite largeur de la fenêtre, rien d'une page n'en dépasse le bord.
    #[test]
    fn chaque_page_tient_dans_la_plus_petite_fenetre() {
        for rubrique in Rubrique::TOUTES {
            let (_, _, page) = ouverte(rubrique);
            for c in page {
                assert!(
                    c.place.right() <= LARGEUR_MIN,
                    "{rubrique:?} : « {} » finit à {}",
                    c.nom,
                    c.place.right()
                );
            }
        }
    }

    /// Le nom de chaque rubrique s'écrit en entier dans la colonne, choisi donc gras, sous les
    /// trois systèmes et dans les deux langues.
    #[test]
    fn le_nom_de_chaque_rubrique_tient_dans_la_colonne() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            use apparence::Systeme::{Linux, MacOs, Windows};
            for systeme in [MacOs, Windows, Linux] {
                let m = apparence::Mesures::de(systeme);
                let place = largeur_des_rubriques(&m)
                    - 2.0 * AIR_DES_RUBRIQUES
                    - AVANT_LE_NOM
                    - APRES_LE_NOM;
                for langue in Langue::TOUTES {
                    for rubrique in Rubrique::TOUTES {
                        let nom = rubrique.nom_dans(langue.textes()).to_owned();
                        let large = ui
                            .painter()
                            .layout_no_wrap(nom.clone(), apparence::gras(m.texte), Color32::WHITE)
                            .size()
                            .x;
                        assert!(large <= place, "{systeme:?} : « {nom} », {large} > {place}");
                    }
                }
            }
        });
        sortie.textures_delta.clear();
    }

    /// Un réglage qui se dessine s'applique aussitôt : la copie suivante le porte.
    #[test]
    fn un_reglage_s_applique_des_qu_on_le_touche() {
        let mut f = fenetre();
        f.brouillon.filigrane.a_la_copie = true;
        f.brouillon.filigrane.dessin.texte = "Confidentiel".into();
        f.appliquer();
        assert!(f.refus.is_none());
        assert!(
            f.configuration
                .tampon(ccraft_coeur::SortieDeLImage::Copie)
                .porte_un_filigrane()
        );
    }

    /// Un texte que la police ne dessine pas ne s'applique pas : le filigrane d'avant reste,
    /// et la fenêtre dit pourquoi.
    #[test]
    fn un_reglage_qui_ne_se_dessine_pas_laisse_le_precedent() {
        let mut f = fenetre();
        f.brouillon.filigrane.a_la_copie = true;
        f.brouillon.filigrane.dessin.texte = "Confidentiel".into();
        f.appliquer();
        let en_vigueur = f.configuration.configuration();
        f.brouillon.filigrane.dessin.texte = "機密".into();
        f.appliquer();
        assert!(
            f.refus.as_deref().is_some_and(|r| r.contains('機')),
            "{:?}",
            f.refus
        );
        assert_eq!(f.configuration.configuration(), en_vigueur);
    }

    /// Un thème que l'éditeur enregistre pendant que la fenêtre est ouverte entre dans son
    /// brouillon : le réglage suivant ne l'efface pas (issue #64). Ce qu'on tape et que la
    /// configuration refuse encore reste dans le brouillon.
    #[test]
    fn un_theme_enregistre_ailleurs_survit_au_reglage_suivant() {
        use ccraft_coeur::Theme;
        let mut f = fenetre();
        f.brouillon.reduire_a_1x = !f.brouillon.reduire_a_1x;
        f.appliquer();
        // L'éditeur écrit un thème, et en fait le thème en cours.
        let mut ecrite = f.configuration.configuration();
        ecrite.themes.push(Theme::nomme("Charte"));
        ecrite.theme = Some("Charte".into());
        f.configuration.appliquer(ecrite.clone()).unwrap();
        // Une passe de la fenêtre, puis un réglage.
        f.suivre_la_configuration();
        f.brouillon.fenetres_detourees = !f.brouillon.fenetres_detourees;
        f.appliquer();
        let en_vigueur = f.configuration.configuration();
        assert_eq!(en_vigueur.themes, ecrite.themes, "le thème est effacé");
        assert_eq!(en_vigueur.theme.as_deref(), Some("Charte"));

        // Un nom de préréglage vidé, refusé, reste à retaper malgré un thème écrit entre-temps.
        f.brouillon.prereglages = vec![Prereglage {
            profil: None,
            nom: "  ".into(),
            raccourci: None,
            mode: ModeDeCapture::Zone,
            actions: Actions::default(),
        }];
        f.appliquer();
        assert!(f.refus.is_some());
        let mut ecrite = f.configuration.configuration();
        ecrite.themes.push(Theme::nomme("Démo"));
        f.configuration.appliquer(ecrite.clone()).unwrap();
        f.suivre_la_configuration();
        assert_eq!(f.brouillon.prereglages[0].nom, "  ");
        assert_eq!(f.brouillon.themes, ecrite.themes);

        // Le projet choisi dans le menu de l'icône (issue #68), le brouillon toujours refusé :
        // le nom corrigé, le réglage suivant garde le projet.
        let mut ecrite = f.configuration.configuration();
        ecrite.projet = Some("Client A".into());
        f.configuration.appliquer(ecrite).unwrap();
        f.suivre_la_configuration();
        f.brouillon.prereglages[0].nom = "Zone".into();
        f.appliquer();
        assert!(f.refus.is_none(), "{:?}", f.refus);
        assert_eq!(
            f.configuration.configuration().projet.as_deref(),
            Some("Client A"),
            "le réglage a remis l'ancien projet"
        );
    }

    #[test]
    fn l_exemple_montre_un_fond_clair_et_un_fond_sombre() {
        let image = exemple();
        assert_eq!((image.largeur(), image.hauteur()), EXEMPLE);
        let clair = image.pixel(900, 300);
        let sombre = image.pixel(200, 600);
        assert!(clair[0] > 200 && sombre[0] < 60, "{clair:?} {sombre:?}");
    }
}
