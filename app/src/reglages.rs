//! La fenêtre des réglages — issue #21 : la « configuration » de Capture-Craft. Elle règle
//! la langue de l'application (issue #27), ses mises à jour (issue #28), les captures — leur
//! densité, les fenêtres détourées, le cadre de chacune (issue #42) —, ce qui les suit et les
//! préréglages (issue #34), et le filigrane : où il se pose — à la copie, à l'enregistrement
//! —, ce qu'il dit — un texte, un logo —, son allure et sa place.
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
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, TextureOptions, Vec2,
};

use crate::apparence::{self, Jetons};
use crate::cadres::{self, ReglagesCadre, Style};
use crate::composants::{self, Message};
use crate::configuration::Partage;
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::icones::{self, Icone};
use crate::langue::{self, Langue, Origine, tr};
use crate::mise_a_jour::{self, Inactive, MiseAJour};
use crate::modele::{Taille, palette};
use crate::raccourci::{self, Systeme};
use crate::styles::refus_du_nom;
use crate::textes;

/// Le temps qu'on laisse passer après un changement avant d'écrire le fichier : un curseur
/// qu'on fait glisser ne l'écrit pas à chaque image.
const DELAI_D_ENREGISTREMENT: Duration = Duration::from_millis(600);
/// La capture inventée de l'aperçu.
const EXEMPLE: (u32, u32) = (1280, 800);
const LARGEUR_DU_FORMULAIRE: f32 = 410.0;
/// La colonne des noms de réglage : « Opacité », « Couleur »… tiennent aussi dans le texte
/// plus grand de Windows et de GNOME.
const LARGEUR_DES_ETIQUETTES: f32 = 72.0;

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
    zone_apercu: Option<egui::Rect>,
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
            zone_apercu: None,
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
        egui::ViewportBuilder::default()
            .with_title(textes::titre_de_fenetre(nom()))
            .with_app_id(crate::plateforme::APPLICATION)
            .with_inner_size([1060.0, 700.0])
            .with_min_inner_size([820.0, 560.0])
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
        let j = apparence::jetons(&ctx);
        let m = apparence::mesures();
        let chrome = Frame::new().fill(j.chrome);
        egui::Panel::top("titre-des-reglages")
            .exact_size(m.hauteur_outils + 12.0)
            .frame(chrome.inner_margin(Margin::symmetric(22, 0)))
            .show(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (carre, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    icones::dessiner(ui.painter(), carre, Icone::Reglages, j.texte, j.chrome, 0.0);
                    ui.label(
                        RichText::new(nom())
                            .font(apparence::gras(m.titre))
                            .color(j.texte),
                    );
                });
            });
        egui::Panel::bottom("etat-des-reglages")
            .exact_size(m.hauteur_etat)
            .frame(chrome.inner_margin(Margin::symmetric(14, 0)))
            .show(ui, |ui| self.etat(ui, &j));
        egui::Panel::left("formulaire-des-reglages")
            .exact_size(LARGEUR_DU_FORMULAIRE)
            .resizable(false)
            .frame(chrome.inner_margin(Margin::symmetric(22, 14)))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.formulaire(ui, &j));
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(j.toile).inner_margin(Margin::same(22)))
            .show(ui, |ui| self.apercu(ui, &j));

        self.recevoir_le_logo(&ctx);
        self.appliquer();
        self.rafraichir_l_apercu();
        if let Some(zone) = self.zone_apercu {
            let forme = composants::FormeDuBandeau::Systeme;
            composants::bandeau(&ctx, zone, &mut self.message, "reglages", forme);
        }
        if self.fermer && self.a_enregistrer.is_some() {
            self.enregistrer();
        }
        !self.fermer
    }

    /// La barre d'état. Un échec s'y dit par l'icône d'alerte, le texte dans l'encre
    /// ordinaire : le rouge du système ne se lit pas assez en texte.
    fn etat(&self, ui: &mut egui::Ui, j: &Jetons) {
        let r = &tr().reglages;
        let (texte, echec, couleur) = if let Some(refus) = &self.refus {
            ((r.refus)(refus), true, j.texte)
        } else if let Some(echec) = &self.echec_d_enregistrement {
            ((r.pas_enregistre)(echec), true, j.texte)
        } else if let Some(illisible) = self.configuration.illisible() {
            ((r.rien_n_est_applique)(&illisible), true, j.texte)
        } else if self.a_enregistrer.is_some() {
            (r.enregistrement.to_owned(), false, j.texte_second)
        } else {
            match self.configuration.fichier() {
                Ok(fichier) => (
                    (r.enregistres_dans)(&fichier.display().to_string()),
                    false,
                    j.texte_second,
                ),
                Err(e) => ((r.nulle_part)(&e), true, j.texte),
            }
        };
        let taille = apparence::mesures().etat;
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if echec {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (carre, _) =
                    ui.allocate_exact_size(Vec2::splat((taille + 3.0).round()), Sense::hover());
                icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.chrome, 0.0);
            }
            ui.add(egui::Label::new(RichText::new(texte).size(taille).color(couleur)).truncate());
        });
    }

    /// La langue de l'application : celle du système, ou une qu'on choisit. Elle prend au
    /// prochain lancement : la section dit laquelle sera prise, et pourquoi.
    fn langue(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let r = &tr().reglages;
        groupe(ui, j, r.langue, None);
        let actif = self
            .brouillon
            .langue
            .as_deref()
            .and_then(|code| Langue::TOUTES.iter().position(|l| l.code() == code))
            .map_or(0, |rang| rang + 1);
        let mut choix = vec![r.langue_du_systeme];
        choix.extend(Langue::TOUTES.iter().map(|l| l.nom_propre()));
        match segments(ui, j, "langue", &choix, actif) {
            Some(0) => self.brouillon.langue = None,
            Some(rang) => self.brouillon.langue = Some(Langue::TOUTES[rang - 1].code().to_owned()),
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
            Origine::Systeme => note(ui, j, &(r.suit_le_systeme)(nom)),
            Origine::ParDefaut => note(ui, j, &(r.par_defaut)(nom)),
            Origine::Inconnue(code) => avertir(ui, j, &(r.langue_inconnue)(code, nom)),
        }
        if prise.langue != langue::courante() {
            avertir(ui, j, r.au_prochain_lancement);
        }
    }

    /// La langue du texte reconnu (issue #35, ADR 0039) : celle que cherche le moteur du
    /// système, ou une qu'on choisit. Une langue écrite à la main dans la configuration, que
    /// le formulaire ne propose pas, y paraît sous son code : elle reste choisie.
    fn texte_reconnu(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let r = &tr().reglages;
        groupe(ui, j, r.texte_reconnu, None);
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
        match segments(ui, j, "langue-du-texte", &choix, actif) {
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
        note(ui, j, detail);
        if langue.is_some() {
            note(ui, j, r.langue_du_texte_choisie);
        }
    }

    /// Les mises à jour (ADR 0026) : le mode, ce que la mise à jour fait, et où elle en est.
    fn mises_a_jour(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let m = &tr().mise_a_jour;
        groupe(ui, j, m.titre, Some(m.detail));
        let rang = |mode| {
            ModeDeMiseAJour::TOUS
                .iter()
                .position(|m| *m == mode)
                .unwrap_or(0)
        };
        if let Some(choisi) = segments(
            ui,
            j,
            "mise-a-jour",
            &m.modes,
            rang(self.brouillon.mise_a_jour),
        ) {
            self.brouillon.mise_a_jour = ModeDeMiseAJour::TOUS[choisi];
        }
        note(ui, j, m.modes_detail[rang(self.brouillon.mise_a_jour)]);

        let version = self.mise_a_jour.version().to_string();
        let etat = self.mise_a_jour.etat();
        match etat {
            mise_a_jour::Etat::Inactive(Inactive::Essai) => {
                return note(ui, j, &(m.version_d_essai)(&version));
            }
            mise_a_jour::Etat::Inactive(Inactive::SansVersionPubliee) => {
                return note(ui, j, &(m.sans_version_publiee)(&version));
            }
            _ => {}
        }
        match self.mise_a_jour.reelle() {
            Some(reelle) => avertir(ui, j, &(m.version_simulee)(&version, &reelle.to_string())),
            None => note(ui, j, &(m.version_installee)(&version)),
        }
        if self.configuration.illisible().is_some() {
            avertir(ui, j, m.configuration_illisible);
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
            avertir(ui, j, &texte);
        } else {
            note(ui, j, &texte);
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
    fn cadre_d_office(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let r = &tr().reglages;
        let mut choisis = match &self.brouillon.cadre {
            Some(cadre) => ReglagesCadre::d_office(cadre),
            None => ReglagesCadre {
                style: Style::Aucun,
                ..self.memoire.cadre.clone()
            },
        };
        section(ui, j, r.cadre_de_chaque_capture);
        // Six styles ne tiennent pas sur une ligne de la colonne : deux rangées de trois. Le
        // fond dégradé n'y est pas : la configuration ne le connaît pas.
        let rang = Style::D_OFFICE
            .iter()
            .position(|s| *s == choisis.style)
            .unwrap_or(0);
        for debut in [0, 3] {
            let actif = rang.checked_sub(debut).filter(|n| *n < 3);
            if let Some(n) = segments(
                ui,
                j,
                &format!("style-du-cadre-{debut}"),
                &r.styles_du_cadre[debut..debut + 3],
                actif.unwrap_or(usize::MAX),
            ) {
                let style = Style::D_OFFICE[debut + n];
                choisis = if choisis.style == Style::Aucun {
                    ReglagesCadre {
                        style,
                        ..self.memoire.cadre.vers(style)
                    }
                } else {
                    choisis.vers(style)
                };
            }
        }
        let style = choisis.style;
        if style != Style::Aucun {
            note(ui, j, style.description());
            let options = style.options();
            if options.taille {
                let tailles = [style.taille(0), style.taille(1), style.taille(2)];
                let actuelle = Taille::TOUTES
                    .iter()
                    .position(|t| *t == choisis.taille)
                    .unwrap_or(1);
                if let Some(n) = segments(ui, j, "taille-du-cadre", &tailles, actuelle) {
                    choisis.taille = Taille::TOUTES[n];
                }
            }
            if options.couleur {
                ui.horizontal(|ui| {
                    etiquette(ui, j, r.couleur);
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
                ui.checkbox(&mut choisis.coins, o.coins_arrondis);
            }
            if options.fond {
                ui.checkbox(&mut choisis.fond_blanc, o.fond_blanc);
            }
            if options.relief {
                ui.checkbox(&mut choisis.creux, o.en_creux);
            }
            if options.cotes {
                for (rang, nom) in o.cotes_dechires.iter().enumerate() {
                    ui.checkbox(&mut choisis.cotes[rang], *nom);
                }
                // Une déchirure a un côté au moins : le dernier ne se décoche pas.
                if !choisis.cotes.contains(&true) {
                    choisis.cotes = self.memoire.cadre.cotes;
                }
            }
            self.memoire.cadre = choisis.clone();
        }
        note(ui, j, r.cadre_de_chaque_capture_detail);
        self.brouillon.cadre = choisis.vers_la_configuration();
    }

    /// Ce qui suit chaque capture, et les préréglages (issue #34, ADR 0035).
    fn apres_la_capture(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let r = &tr().reglages;
        groupe(ui, j, r.apres_la_capture, Some(r.apres_la_capture_detail));
        section(ui, j, &(r.chaque_capture)(raccourci::etiquette()));
        cases_des_actions(ui, j, &mut self.brouillon.apres_capture);
        note(ui, j, r.chaque_capture_detail);

        section(ui, j, r.prereglages);
        note(ui, j, r.prereglages_detail);
        note(
            ui,
            j,
            &(r.regle_des_raccourcis)(
                &raccourci::modificateurs(Modificateur::Commande, Systeme::ICI),
                &raccourci::modificateurs(Modificateur::Option, Systeme::ICI),
            ),
        );
        let nombre = self.brouillon.prereglages.len();
        self.memoire
            .modificateurs
            .resize(nombre, Modificateur::Commande);
        let mut a_retirer = None;
        for rang in 0..nombre {
            ui.push_id(("prereglage", rang), |ui| {
                // Un filet seul : les boutons et les champs ont la teinte d'un fond de groupe.
                Frame::new()
                    .stroke(Stroke::new(1.0, j.filet))
                    .corner_radius(CornerRadius::same(apparence::mesures().arrondi))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if self.prereglage(ui, j, rang) {
                            a_retirer = Some(rang);
                        }
                    });
            });
        }
        if let Some(rang) = a_retirer {
            self.brouillon.prereglages.remove(rang);
            self.memoire.modificateurs.remove(rang);
            self.memoire.refus_de_raccourci = None;
        }
        if nombre < PREREGLAGES_MAX {
            if composants::bouton_secondaire(ui, r.ajouter_un_prereglage).clicked() {
                self.brouillon.prereglages.push(Prereglage {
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
            note(ui, j, &(r.trop_de_prereglages)(PREREGLAGES_MAX));
        }
    }

    /// Les thèmes (issue #64, ADR 0046) : celui où s'ouvre l'éditeur, et ceux qu'on y a
    /// enregistrés, à renommer ou à retirer. Ils se créent dans l'éditeur.
    fn themes(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        let t = &tr().themes;
        groupe(ui, j, t.groupe, Some(t.detail));
        if self.brouillon.themes.is_empty() {
            note(ui, j, t.aucun);
            return;
        }
        let mut choisi = self.brouillon.theme.clone();
        ui.horizontal(|ui| {
            // Plus longue qu'une étiquette de rangée : à sa largeur, la liste après elle.
            ui.label(
                RichText::new(t.ouvrir_sur)
                    .font(egui::FontId::proportional(apparence::mesures().texte))
                    .color(j.texte),
            );
            egui::ComboBox::from_id_salt("theme-en-cours")
                .selected_text(choisi.as_deref().unwrap_or(THEME_PAR_DEFAUT))
                .width(200.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut choisi, None, THEME_PAR_DEFAUT);
                    for theme in &self.brouillon.themes {
                        ui.selectable_value(&mut choisi, Some(theme.nom.clone()), &theme.nom);
                    }
                });
        });
        self.brouillon.theme = choisi;
        let mut a_retirer = None;
        for rang in 0..self.brouillon.themes.len() {
            ui.push_id(("theme", rang), |ui| {
                let avant = self.brouillon.themes[rang].nom.clone();
                ui.horizontal(|ui| {
                    etiquette(ui, j, t.nom);
                    let largeur = (ui.available_width() - 110.0).max(80.0);
                    Frame::new()
                        .fill(j.champ)
                        .stroke(Stroke::new(1.0, j.bord_champ))
                        .corner_radius(CornerRadius::same(apparence::mesures().arrondi))
                        .inner_margin(Margin::symmetric(6, 4))
                        .show(ui, |ui| {
                            ui.add(
                                TextEdit::singleline(&mut self.brouillon.themes[rang].nom)
                                    .frame(Frame::NONE)
                                    .char_limit(NOM_MAX_DE_THEME)
                                    .desired_width(largeur),
                            );
                        });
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
                    Some(raison) => avertir(ui, j, &raison),
                    None if self.brouillon.theme.as_deref() == Some(nom.as_str()) => {
                        note(ui, j, t.en_cours)
                    }
                    None => {}
                }
            });
        }
        if let Some(rang) = a_retirer {
            let retire = self.brouillon.themes.remove(rang);
            if self.brouillon.theme.as_deref() == Some(retire.nom.as_str()) {
                self.brouillon.theme = None;
            }
        }
    }

    /// Un préréglage : son nom, son raccourci et ce qu'on en sait, son mode, ses actions.
    /// Rend vrai quand on demande de le retirer.
    fn prereglage(&mut self, ui: &mut egui::Ui, j: &Jetons, rang: usize) -> bool {
        let r = &tr().reglages;
        let mut retirer = false;
        ui.horizontal(|ui| {
            etiquette(ui, j, r.nom_du_prereglage);
            let largeur = (ui.available_width() - 110.0).max(80.0);
            Frame::new()
                .fill(j.champ)
                .stroke(Stroke::new(1.0, j.bord_champ))
                .corner_radius(CornerRadius::same(apparence::mesures().arrondi))
                .inner_margin(Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.brouillon.prereglages[rang].nom)
                            .frame(Frame::NONE)
                            .char_limit(NOM_MAX)
                            .desired_width(largeur),
                    );
                });
            retirer = composants::bouton_secondaire(ui, r.retirer).clicked();
        });

        // Le raccourci : les modificateurs, puis la touche.
        let actuel = self.brouillon.prereglages[rang].raccourci;
        let avec = actuel.map_or(self.memoire.modificateurs[rang], Accord::avec);
        let mut choisi: Option<(Modificateur, Option<Touche>)> = None;
        ui.horizontal(|ui| {
            etiquette(ui, j, r.raccourci);
            let noms: Vec<String> = Modificateur::TOUS
                .iter()
                .map(|m| raccourci::modificateurs(*m, Systeme::ICI))
                .collect();
            let noms: Vec<&str> = noms.iter().map(String::as_str).collect();
            let rang_avec = Modificateur::TOUS
                .iter()
                .position(|m| *m == avec)
                .unwrap_or(0);
            if let Some(n) = segments(ui, j, "modificateurs", &noms, rang_avec) {
                choisi = Some((Modificateur::TOUS[n], actuel.map(Accord::touche)));
            }
            let nom_de =
                |touche: Option<Touche>| touche.map_or(r.aucune_touche.to_owned(), Touche::nom);
            egui::ComboBox::from_id_salt("touche")
                .selected_text(nom_de(actuel.map(Accord::touche)))
                .width(92.0)
                .height(320.0)
                .show_ui(ui, |ui| {
                    for touche in
                        std::iter::once(None).chain(Touche::toutes().into_iter().map(Some))
                    {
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
        self.etat_du_raccourci(ui, j, rang);

        ui.horizontal(|ui| {
            etiquette(ui, j, r.mode);
            let s = &tr().selection;
            let mode = &mut self.brouillon.prereglages[rang].mode;
            let actif = ModeDeCapture::TOUS
                .iter()
                .position(|m| m == mode)
                .unwrap_or(0);
            if let Some(n) = segments(ui, j, "mode", &[s.zone, s.fenetre], actif) {
                *mode = ModeDeCapture::TOUS[n];
            }
        });
        cases_des_actions(ui, j, &mut self.brouillon.prereglages[rang].actions);
        retirer
    }

    /// Ce qu'on sait du raccourci d'un préréglage : rien à savoir sans raccourci, le même
    /// qu'un autre, prêt, ou ce qui l'empêche de marcher.
    fn etat_du_raccourci(&self, ui: &mut egui::Ui, j: &Jetons, rang: usize) {
        let r = &tr().reglages;
        if let Some((refuse, raison)) = &self.memoire.refus_de_raccourci
            && *refuse == rang
        {
            return avertir(ui, j, raison);
        }
        let prereglage = &self.brouillon.prereglages[rang];
        let Some(accord) = prereglage.raccourci else {
            return note(ui, j, r.sans_raccourci);
        };
        if let Some(autre) = self
            .brouillon
            .prereglages
            .iter()
            .enumerate()
            .find(|(n, p)| *n != rang && p.raccourci == Some(accord))
        {
            return avertir(ui, j, &(r.meme_raccourci)(&autre.1.nom));
        }
        let touche = raccourci::etiquette_de(accord, Systeme::ICI);
        // Le verdict vient de la chaîne, qui enregistre une fois la configuration appliquée.
        let applique = self.propose == self.brouillon && self.refus.is_none();
        match self.raccourcis.verdict(accord).filter(|_| applique) {
            // Refusé : la barre d'état dit pourquoi rien ne s'applique.
            None if self.refus.is_some() => {}
            None => note(ui, j, r.raccourci_en_attente),
            Some(verdict) if verdict.est_pret() => note(
                ui,
                j,
                &verdict.phrase_de_prereglage(&prereglage.nom, &touche),
            ),
            Some(verdict) => avertir(
                ui,
                j,
                &verdict.phrase_de_prereglage(&prereglage.nom, &touche),
            ),
        }
    }

    fn formulaire(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.spacing_mut().slider_width = 170.0;
        let r = &tr().reglages;
        self.langue(ui, j);
        self.mises_a_jour(ui, j);

        // La réduction à 1× (ADR 0028) : elle vaut pour toutes les sorties à la fois.
        groupe(ui, j, r.captures, None);
        ui.checkbox(&mut self.brouillon.reduire_a_1x, r.reduire_a_1x);
        note(
            ui,
            j,
            if self.brouillon.reduire_a_1x {
                r.reduire_a_1x_detail
            } else {
                r.sans_reduction_detail
            },
        );
        // Les fenêtres détourées (issue #41).
        ui.checkbox(&mut self.brouillon.fenetres_detourees, r.fenetres_detourees);
        note(
            ui,
            j,
            if self.brouillon.fenetres_detourees {
                r.fenetres_detourees_detail
            } else {
                r.fenetres_brutes_detail
            },
        );
        self.cadre_d_office(ui, j);

        // Ce qui suit chaque capture, et les préréglages (issue #34).
        self.apres_la_capture(ui, j);

        // Les thèmes de l'éditeur (issue #64).
        self.themes(ui, j);

        // La vignette (issue #33).
        groupe(ui, j, r.vignette, None);
        let cotes = r.cotes_de_la_vignette;
        let rang = match self.brouillon.vignette.cote {
            CoteDeLaVignette::Gauche => 0,
            CoteDeLaVignette::Droite => 1,
        };
        if let Some(choisi) = segments(ui, j, "cote-de-la-vignette", &cotes, rang) {
            self.brouillon.vignette.cote =
                [CoteDeLaVignette::Gauche, CoteDeLaVignette::Droite][choisi.min(1)];
        }
        note(ui, j, r.cote_de_la_vignette_detail);
        ui.checkbox(
            &mut self.brouillon.vignette.fermer_apres_glisser,
            r.fermer_apres_glisser,
        );
        note(ui, j, r.fermer_apres_glisser_detail);
        // La carte d'une capture faite pour le presse-papiers seulement (issue #73) : le temps
        // qu'elle reste. Au défaut, rien ne s'écrit — la 0.11.0 lit encore le fichier ; une
        // valeur écrite à la main ne change que si on touche au curseur.
        let mut secondes = self.brouillon.vignette.secondes_du_presse_papiers();
        let (min, max) = DELAIS_DU_PRESSE_PAPIERS;
        section(ui, j, r.delai_du_presse_papiers);
        let touche = ui
            .horizontal(|ui| {
                etiquette(ui, j, r.delai);
                ui.add(
                    egui::Slider::new(&mut secondes, min..=max)
                        .suffix(r.suffixe_secondes)
                        .integer(),
                )
                .changed()
            })
            .inner;
        if touche {
            self.brouillon.vignette.delai_du_presse_papiers =
                (secondes != DELAI_DU_PRESSE_PAPIERS).then_some(secondes);
        }
        let ctrl = ui.ctx().format_modifiers(egui::Modifiers::CTRL);
        note(ui, j, &(r.delai_du_presse_papiers_detail)(&ctrl));

        self.texte_reconnu(ui, j);

        groupe(ui, j, r.filigrane, Some(r.filigrane_pose_sur));

        let reglage = &mut self.brouillon.filigrane;
        section(ui, j, r.ou_le_poser);
        ui.checkbox(&mut reglage.a_la_copie, r.a_la_copie);
        note(ui, j, r.a_la_copie_detail);
        ui.checkbox(&mut reglage.a_l_enregistrement, r.a_l_enregistrement);
        note(ui, j, r.a_l_enregistrement_detail);
        if !reglage.a_la_copie && !reglage.a_l_enregistrement {
            avertir(ui, j, r.pose_nulle_part);
        } else if reglage.dessin.est_vide() {
            avertir(ui, j, r.ni_texte_ni_logo);
        }

        section(ui, j, r.ce_qu_il_dit);
        let dessin = &mut reglage.dessin;
        champ_multiligne(ui, j, &mut dessin.texte, r.invite_du_texte);
        ui.horizontal(|ui| {
            etiquette(ui, j, r.graisse);
            let grasse = dessin.graisse == Graisse::Grasse;
            match segments(
                ui,
                j,
                "graisse",
                &[r.normale, r.grasse],
                usize::from(grasse),
            ) {
                Some(0) => dessin.graisse = Graisse::Normale,
                Some(_) => dessin.graisse = Graisse::Grasse,
                None => {}
            }
        });
        ui.horizontal(|ui| {
            etiquette(ui, j, r.couleur);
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
            note(
                ui,
                j,
                &(r.couleur_du_fichier)(&nom_de_couleur(dessin.couleur)),
            );
        }
        ui.horizontal(|ui| {
            etiquette(ui, j, r.lisere);
            ui.spacing_mut().item_spacing.x = 2.0;
            if pastille_aucune(ui, j, dessin.lisere.is_none()).clicked() {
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
            note(ui, j, &(r.lisere_du_fichier)(&nom_de_couleur(lisere)));
        }

        let mut choisir = false;
        let mut retirer = false;
        let vignette = self.vignette_du_logo();
        let dessin = &mut self.brouillon.filigrane.dessin;
        ui.horizontal(|ui| {
            etiquette(ui, j, r.logo);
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
        note(ui, j, r.logo_detail);

        section(ui, j, r.son_allure);
        let pourcent = tr().commun.suffixe_pourcent;
        let dessin = &mut self.brouillon.filigrane.dessin;
        ui.horizontal(|ui| {
            etiquette(ui, j, r.opacite);
            ui.add(egui::Slider::new(&mut dessin.opacite, OPACITE.0..=OPACITE.1).suffix(pourcent));
        });
        ui.horizontal(|ui| {
            etiquette(ui, j, r.hauteur);
            let relative = matches!(dessin.hauteur, Hauteur::Relative { .. });
            match segments(
                ui,
                j,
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
        ui.horizontal(|ui| {
            etiquette(ui, j, "");
            match &mut dessin.hauteur {
                Hauteur::Relative { pourcent } => {
                    ui.add(decimal(pourcent, POURCENT));
                    self.memoire.pourcent = *pourcent;
                }
                Hauteur::Fixe { pixels } => {
                    ui.add(
                        egui::Slider::new(pixels, PIXELS.0..=PIXELS.1)
                            .suffix(" px")
                            .logarithmic(true)
                            .integer(),
                    );
                    self.memoire.pixels = *pixels;
                }
            }
        });
        note(ui, j, r.hauteur_detail);
        ui.horizontal(|ui| {
            etiquette(ui, j, r.angle);
            ui.add(
                egui::Slider::new(&mut dessin.angle, ANGLE.0..=ANGLE.1)
                    .suffix("°")
                    .step_by(1.0)
                    .integer(),
            );
            if dessin.angle != 0.0 && composants::bouton_secondaire(ui, r.droit).clicked() {
                dessin.angle = 0.0;
            }
        });

        section(ui, j, r.sa_place);
        let choisie = match dessin.disposition {
            Disposition::Ancre { ancre, .. } => Some(ancre),
            Disposition::Mosaique { .. } => None,
        };
        ui.horizontal(|ui| {
            etiquette(ui, j, "");
            match segments(
                ui,
                j,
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
                ui.horizontal(|ui| {
                    etiquette(ui, j, r.coin);
                    if let Some(nouvelle) = grille_des_ancres(ui, j, Some(*ancre)) {
                        *ancre = nouvelle;
                    }
                    ui.label(RichText::new(nom_d_ancre(*ancre)).color(j.texte_second));
                });
                ui.horizontal(|ui| {
                    etiquette(ui, j, r.marge);
                    ui.add(decimal(marge, MARGE));
                });
                note(ui, j, r.marge_detail);
                self.memoire.marge = *marge;
                self.memoire.ancre = *ancre;
            }
            Disposition::Mosaique { ecart } => {
                ui.horizontal(|ui| {
                    etiquette(ui, j, r.ecart);
                    ui.add(decimal(ecart, ECART));
                });
                note(ui, j, r.ecart_detail);
                self.memoire.ecart = *ecart;
            }
        }
        note(ui, j, r.encadree_detail);
        ui.add_space(12.0);
        if retirer {
            self.brouillon.filigrane.dessin.logo = None;
        }
        if choisir {
            self.choisir_un_logo();
        }
    }

    fn apercu(&mut self, ui: &mut egui::Ui, j: &Jetons) {
        self.zone_apercu = Some(ui.max_rect());
        let Some(texture) = &self.apercu else {
            return;
        };
        let disponible = ui.available_size() - Vec2::new(0.0, 64.0);
        let (l, h) = (EXEMPLE.0 as f32, EXEMPLE.1 as f32);
        let echelle = (disponible.x / l).min(disponible.y / h).max(0.05);
        let reglage = &self.brouillon.filigrane;
        let m = apparence::mesures();
        ui.vertical_centered(|ui| {
            let image = egui::Image::new((texture.id(), Vec2::new(l * echelle, h * echelle)))
                .corner_radius(CornerRadius::same(m.arrondi));
            let reponse = ui.add(image);
            ui.painter().rect_stroke(
                reponse.rect,
                CornerRadius::same(m.arrondi),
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
            if let Some(refus) = &self.refus {
                composants::echec(ui, &(tr().reglages.ne_s_applique_pas)(refus));
            }
        });
    }
}

/// Le titre d'un groupe de réglages — la langue, le filigrane —, et ce qu'il règle. Un filet
/// le sépare du groupe d'avant.
fn groupe(ui: &mut egui::Ui, j: &Jetons, titre: &str, detail: Option<&str>) {
    let premier = ui.min_rect().height() < 1.0;
    if !premier {
        ui.add_space(14.0);
        let largeur = ui.available_width();
        let (filet, _) = ui.allocate_exact_size(Vec2::new(largeur, 1.0), Sense::hover());
        ui.painter().rect_filled(filet, 0.0, j.filet);
        ui.add_space(6.0);
    }
    ui.label(
        RichText::new(titre)
            .font(apparence::gras(apparence::mesures().titre))
            .color(j.texte),
    );
    if let Some(detail) = detail {
        ui.label(RichText::new(detail).color(j.texte_second));
    }
}

/// Le titre d'une partie du formulaire.
fn section(ui: &mut egui::Ui, j: &Jetons, titre: &str) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(titre)
            .font(apparence::gras(apparence::mesures().texte))
            .color(j.texte),
    );
}

/// Un champ de plusieurs lignes à l'allure de ceux du système, comme le champ de recherche
/// de la bibliothèque : le fond et le bord des champs ; quand il a la main, l'anneau
/// d'accent de macOS et de GNOME, le bas d'accent de Fluent. Le cadre d'egui n'en a pas :
/// sous macOS, le champ se confondait avec la fenêtre.
fn champ_multiligne(ui: &mut egui::Ui, j: &Jetons, texte: &mut String, invite: &str) {
    let m = apparence::mesures();
    let systeme = apparence::systeme();
    let id = egui::Id::unique("texte-du-filigrane");
    let focalise = ui.ctx().memory(|mem| mem.has_focus(id));
    let arrondi = CornerRadius::same(m.arrondi);
    let (fond, bord) = match systeme {
        apparence::Systeme::MacOs => (j.champ, Some(j.bord_champ)),
        apparence::Systeme::Windows => (
            if focalise { j.fenetre } else { j.champ },
            Some(j.bord_champ),
        ),
        apparence::Systeme::Linux => (j.champ, None),
    };
    let cadre = Frame::new()
        .fill(fond)
        .corner_radius(arrondi)
        .stroke(bord.map_or(Stroke::NONE, |b| Stroke::new(1.0, b)))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.add(
                TextEdit::multiline(texte)
                    .id(id)
                    .frame(Frame::NONE)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text(RichText::new(invite).color(j.texte_second)),
            );
        })
        .response
        .rect;
    let peintre = ui.painter();
    match systeme {
        apparence::Systeme::Windows => {
            let (epaisseur, couleur) = if focalise {
                (2.0, j.accent)
            } else {
                (1.0, j.texte_second)
            };
            let r = f32::from(arrondi.sw) * 0.5;
            peintre.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(cadre.left() + r, cadre.bottom() - epaisseur),
                    egui::pos2(cadre.right() - r, cadre.bottom()),
                ),
                CornerRadius::ZERO,
                couleur,
            );
        }
        _ if focalise => {
            let linux = systeme == apparence::Systeme::Linux;
            let anneau = cadre.expand(if linux { 1.0 } else { 2.0 });
            peintre.rect_stroke(
                anneau,
                CornerRadius::same(m.arrondi.saturating_add(2)),
                Stroke::new(if linux { 2.0 } else { 3.0 }, j.accent.gamma_multiply(0.5)),
                StrokeKind::Inside,
            );
        }
        _ => {}
    }
}

/// Le nom d'un réglage, dans une colonne de largeur fixe : les contrôles s'alignent.
fn etiquette(ui: &mut egui::Ui, j: &Jetons, texte: &str) {
    let m = apparence::mesures();
    let (cadre, _) = ui.allocate_exact_size(
        Vec2::new(LARGEUR_DES_ETIQUETTES, m.hauteur_bouton.max(28.0)),
        Sense::hover(),
    );
    ui.painter().text(
        cadre.left_center(),
        egui::Align2::LEFT_CENTER,
        texte,
        egui::FontId::proportional(m.texte),
        j.texte,
    );
}

/// Un curseur décimal en pourcents, écrit comme dans la langue de l'interface : la virgule
/// à la française.
fn decimal<'a>(valeur: &'a mut f32, (min, max): (f32, f32)) -> egui::Slider<'a> {
    let c = &tr().commun;
    egui::Slider::new(valeur, min..=max)
        .step_by(0.5)
        .suffix(c.suffixe_pourcent)
        .custom_formatter(|v, _| (c.decimal)(v as f32))
        .custom_parser(|texte| (c.lire_un_decimal)(texte))
}

/// Des choix exclusifs côte à côte, comme le contrôle segmenté de macOS : rend celui qu'on
/// vient de cliquer. Le choix en vigueur se marque comme l'outil en main de l'éditeur.
fn segments(
    ui: &mut egui::Ui,
    j: &Jetons,
    nom: &str,
    choix: &[&str],
    actif: usize,
) -> Option<usize> {
    let m = apparence::mesures();
    let police = egui::FontId::proportional(m.texte);
    let largeurs: Vec<f32> = choix
        .iter()
        .map(|texte| {
            ui.painter()
                .layout_no_wrap((*texte).to_owned(), police.clone(), j.texte)
                .size()
                .x
                + 24.0
        })
        .collect();
    let hauteur = m.hauteur_bouton.max(28.0);
    let (cadre, _) = ui.allocate_exact_size(
        Vec2::new(largeurs.iter().sum::<f32>() + 4.0, hauteur),
        Sense::hover(),
    );
    let arrondi = apparence::arrondi_de(cadre, m.arrondi);
    ui.painter().rect_filled(cadre, arrondi, j.groupe);
    ui.painter().rect_stroke(
        cadre,
        arrondi,
        Stroke::new(1.0, j.filet),
        StrokeKind::Inside,
    );
    let mut x = cadre.left() + 2.0;
    let mut clique = None;
    for (rang, (texte, largeur)) in choix.iter().zip(&largeurs).enumerate() {
        let case = egui::Rect::from_min_size(
            egui::pos2(x, cadre.top() + 2.0),
            Vec2::new(*largeur, hauteur - 4.0),
        );
        x += largeur;
        let reponse = ui.interact(case, ui.scope_id().with((nom, rang)), Sense::click());
        reponse.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::RadioButton, true, rang == actif, *texte)
        });
        let t = composants::survol(ui, &reponse, rang != actif);
        let interieur = apparence::arrondi_de(case, m.arrondi_actif);
        let couleur = if rang == actif {
            ui.painter().rect_filled(case, interieur, j.actif);
            j.sur_actif
        } else {
            if t > 0.0 {
                ui.painter()
                    .rect_filled(case, interieur, j.survol.gamma_multiply(t));
            }
            j.texte
        };
        ui.painter().text(
            case.center(),
            egui::Align2::CENTER_CENTER,
            *texte,
            police.clone(),
            couleur,
        );
        if reponse.clicked() && rang != actif {
            clique = Some(rang);
        }
    }
    clique
}

/// La pastille « aucun liseré » : un cercle barré, comme « aucune couleur » sous macOS.
fn pastille_aucune(ui: &mut egui::Ui, j: &Jetons, choisie: bool) -> egui::Response {
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(24.0, 28.0), Sense::click());
    reponse.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, true, choisie, tr().commun.aucun)
    });
    let t = composants::survol(ui, &reponse, true);
    let centre = cadre.center();
    let rayon = 7.5 + 0.8 * t;
    let peintre = ui.painter();
    peintre.circle_stroke(centre, rayon, Stroke::new(1.0, j.bord_bouton));
    let biais = Vec2::new(rayon, -rayon) * std::f32::consts::FRAC_1_SQRT_2;
    peintre.line_segment([centre - biais, centre + biais], Stroke::new(1.5, j.erreur));
    if choisie {
        peintre.circle_stroke(centre, 10.6, Stroke::new(2.0, j.accent));
    } else if t > 0.0 {
        peintre.circle_stroke(
            centre,
            10.6,
            Stroke::new(1.0, j.texte_second.gamma_multiply(t)),
        );
    }
    reponse.on_hover_text(tr().commun.aucun)
}

/// Ce qui suit une capture : la bibliothèque, toujours — une case cochée qu'on ne décoche
/// pas —, puis l'annotation sur l'écran figé, la vignette, la copie, l'éditeur.
fn cases_des_actions(ui: &mut egui::Ui, j: &Jetons, actions: &mut Actions) {
    let r = &tr().reglages;
    ui.add_enabled(
        false,
        egui::Checkbox::new(&mut true, r.ranger_dans_la_bibliotheque),
    );
    ui.checkbox(&mut actions.sur_l_ecran, r.annoter_sur_l_ecran);
    ui.checkbox(&mut actions.vignette, r.montrer_la_vignette);
    ui.checkbox(&mut actions.copier, r.copier_l_image);
    ui.checkbox(&mut actions.annoter, r.ouvrir_dans_l_editeur);
    if actions.aucune() {
        note(ui, j, r.rien_que_ranger);
    }
}

/// Une phrase d'explication, sous un réglage.
fn note(ui: &mut egui::Ui, j: &Jetons, texte: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(texte)
                .size(apparence::mesures().petit)
                .color(j.texte_second),
        )
        .wrap(),
    );
}

fn avertir(ui: &mut egui::Ui, j: &Jetons, texte: &str) {
    ui.horizontal_top(|ui| {
        let (carre, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        icones::dessiner(ui.painter(), carre, Icone::Alerte, j.erreur, j.chrome, 0.0);
        ui.add(
            egui::Label::new(
                RichText::new(texte)
                    .size(apparence::mesures().petit)
                    .color(j.texte),
            )
            .wrap(),
        );
    });
}

/// Les neuf places d'un filigrane seul, en trois rangées : rend celle qu'on vient de choisir.
fn grille_des_ancres(ui: &mut egui::Ui, j: &Jetons, choisie: Option<Ancre>) -> Option<Ancre> {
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
