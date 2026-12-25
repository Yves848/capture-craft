//! L'aperçu et le dossier neuf lisent la même découpe du rendu protégé.
//! Le texte reconnu reste en mémoire et ne passe jamais dans le PDF.
mod export;
mod lecture;
use super::*;
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::formulaire::Decimales;
use ccraft_coeur::{Document, LigneLue, OrigineChargee, SortieDeLImage, decouper, encoder_png};
pub(super) use export::Ecriture;
pub(super) use lecture::Lecture;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
/// Sous cette largeur, l'aperçu prend toute la fenêtre et le reste passe dessous.
const LARGE: f32 = 700.;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Png,
    Pieces,
    Pdf,
}
fn erreur_de_page(e: Incident) -> &'static str {
    match e {
        Incident::Surface => tr().defilement.page_trop_grande,
        e => erreur(e),
    }
}
pub(super) enum Source {
    Rendu {
        image: ImageRvba,
        doc: Box<Document>,
    },
    Tuiles(Planche, bool),
}
impl Source {
    fn dimensions(&self) -> [u32; 2] {
        match self {
            Self::Rendu { image, .. } => [image.largeur(), image.hauteur()],
            Self::Tuiles(p, f) => p.dimensions(*f),
        }
    }
    /// Le point du contenu que rien ne déplace.
    fn ancre(&self) -> [i32; 2] {
        match self {
            Self::Rendu { .. } => [0, 0],
            Self::Tuiles(p, f) => p.ancre(*f),
        }
    }
    /// Deux fois la même : l'image n'a pas changé. Celle de l'éditeur ne change pas tant que
    /// ses pages sont ouvertes.
    fn version(&self) -> (u64, bool) {
        match self {
            Self::Rendu { .. } => (0, false),
            Self::Tuiles(p, f) => (p.version(), *f),
        }
    }
    fn region(&self, r: RectPx) -> Resultat<ImageRvba> {
        match self {
            Self::Rendu { image, .. } => decouper(image, Some(r)).map_err(|_| Incident::Dimensions),
            Self::Tuiles(p, f) => p.region(r, *f),
        }
    }
    fn page(&self, d: &Decoupe, i: usize) -> Resultat<ImageRvba> {
        d.page(i, |r| self.region(r))
    }
    /// La raison d'un refus, puis où aller : l'éditeur, ou la prise d'où l'on vient.
    fn renvoyer(&self, raison: &str) -> String {
        let t = &tr().defilement;
        let ou = match self {
            Self::Rendu { .. } => t.depuis_l_editeur,
            Self::Tuiles(..) => t.depuis_la_prise,
        };
        format!("{raison} {ou}")
    }
    /// Pourquoi ces pages ne s'exportent pas, si rien ne le permet.
    fn refus(&self, c: &Partage, generation: u64, prive: bool) -> Option<String> {
        let t = &tr().defilement;
        let tampon = c.tampon(SortieDeLImage::Enregistrement);
        if prive || c.profils().confidentiel() {
            Some(self.renvoyer(t.prive))
        } else if c.generation() != generation {
            Some(t.reglages_changes.into())
        } else if tampon.alerte() {
            Some(t.filigrane_illisible.into())
        } else if matches!(self, Self::Tuiles(..)) && tampon.change_l_image() {
            Some(t.filigrane_prise.into())
        } else {
            None
        }
    }
}
/// La page montrée : sa taille, et ses pixels en tuiles.
type Apercu = (Vec2, Vec<(Rect, egui::TextureHandle)>);
pub struct Pagination {
    source: Arc<Source>,
    format: Format,
    pub(super) taille: [u32; 2],
    gauche: u32,
    haut: u32,
    pub(super) decoupe: Resultat<Decoupe>,
    /// Les coupures et la page montrée, gardées pendant qu'on regarde le PNG entier.
    a_part: Option<(Resultat<Decoupe>, usize)>,
    rang: usize,
    zoom: f32,
    apercu: Resultat<Apercu>,
    /// L'aperçu ne montre plus la page choisie : il se refait à la passe suivante.
    perime: bool,
    message: String,
    /// La page affichée est coupée à travers du contenu : en bas, à droite.
    tranche: [bool; 2],
    pub(super) lecture: Lecture,
    pub(super) dialogue: Option<Dialogue<()>>,
    pub(super) ecriture: Option<Ecriture>,
    generation: u64,
    prive: bool,
}
impl Drop for Pagination {
    fn drop(&mut self) {
        self.lecture.stop.store(true, Ordering::Relaxed);
        if let Some(e) = &self.ecriture {
            e.stop.store(true, Ordering::Relaxed)
        }
    }
}
impl Pagination {
    /// Les pages d'une capture ouverte dans l'éditeur, avec la lecture qu'on en a déjà.
    pub fn nouvelle(
        d: &Document,
        o: &OrigineChargee,
        c: &Partage,
        prive: bool,
        lecture: LectureDesPages,
    ) -> Result<Self, String> {
        let image = c
            .tampon(SortieDeLImage::Enregistrement)
            .aplatir(o, d)
            .map_err(|e| e.to_string())?;
        let source = Source::Rendu {
            image,
            doc: Box::new(d.clone()),
        };
        let mut p = Self::de(source, c, prive);
        p.lecture = lecture.0;
        Ok(p)
    }
    pub(super) fn planche(
        p: Planche,
        fixes: bool,
        c: &Partage,
        prive: bool,
        lecture: Lecture,
    ) -> Self {
        let mut p = Self::de(Source::Tuiles(p, fixes), c, prive);
        p.lecture = lecture;
        p
    }
    /// Rend l'assemblage et la lecture qui en est faite, une fois les fils finis.
    pub(super) fn recuperer(&mut self) -> Option<(Planche, Lecture)> {
        if self.ecriture.is_some() || self.lecture.en_cours() {
            return None;
        }
        let source = Arc::get_mut(&mut self.source)?;
        if let Source::Tuiles(p, _) = source {
            let petit = ImageRvba::new(3, 3, vec![255; 36]).ok()?;
            let vide = Planche::commencer(&petit, Bandes::default(), BUDGET).ok()?;
            let planche = std::mem::replace(p, vide);
            return Some((planche, std::mem::take(&mut self.lecture)));
        }
        None
    }
    /// La lecture faite dans l'éditeur, pour rouvrir les pages plus tard.
    pub fn garder_la_lecture(&mut self) -> LectureDesPages {
        let mut lecture = std::mem::take(&mut self.lecture);
        // L'image peut changer d'ici là : ses pixels diront ce qui se garde.
        lecture.de = None;
        LectureDesPages(lecture)
    }
    pub(super) fn de(source: Source, c: &Partage, prive: bool) -> Self {
        let [l, h] = source.dimensions();
        let taille = [l.min(2400), h.min(1600)];
        let b = match &source {
            Source::Tuiles(p, true) => p.bandes(),
            _ => Bandes::default(),
        };
        let decoupe = Decoupe::nouvelle([l, h], taille, b.gauche, b.haut);
        Self {
            source: Arc::new(source),
            format: Format::Pieces,
            taille,
            gauche: b.gauche,
            haut: b.haut,
            decoupe,
            a_part: None,
            rang: 0,
            zoom: 1.,
            apercu: Err(Incident::Dimensions),
            perime: true,
            message: String::new(),
            tranche: [false; 2],
            lecture: Lecture::default(),
            dialogue: None,
            ecriture: None,
            generation: c.generation(),
            prive,
        }
    }
    pub(super) fn recalculer(&mut self) {
        self.rang = 0;
        self.perime = true;
        self.message.clear();
        let taille = self.source.dimensions();
        self.decoupe = Decoupe::nouvelle(taille, self.taille, self.gauche, self.haut);
    }
    /// Images et PDF partagent leurs coupures. Le PNG entier n'en a pas : il les met à part.
    fn choisir(&mut self, format: Format) {
        let avant = std::mem::replace(&mut self.format, format);
        self.message.clear();
        if format == avant {
            return;
        }
        if format == Format::Png {
            let taille = self.source.dimensions();
            let entiere = Decoupe::nouvelle(taille, taille, 0, 0);
            self.a_part = Some((std::mem::replace(&mut self.decoupe, entiere), self.rang));
            self.rang = 0;
            self.perime = true;
        } else if let Some((decoupe, rang)) = self.a_part.take() {
            (self.decoupe, self.rang) = (decoupe, rang);
            self.perime = true;
        }
    }
    fn lire(&mut self, ctx: &egui::Context, c: &Partage) {
        let source = self.source.clone();
        if let Err(e) = self.lecture.lancer(ctx, source, c.langue_du_texte()) {
            self.message = e.into();
        }
    }
    fn suivre_lecture(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let (ligne, lire) = self.lecture.afficher(ui);
        if let Some([x, y, ..]) = ligne
            && let Ok(d) = &self.decoupe
        {
            self.rang = d.rang(x.max(0.) as u32, y.max(0.) as u32);
            self.perime = true;
        }
        if lire {
            self.lire(ui.ctx(), c)
        }
    }
    pub(super) fn destination(&mut self, parent: PathBuf, c: &Partage, ctx: &egui::Context) {
        let Ok(d) = self.decoupe.clone() else { return };
        if let Some(refus) = self.source.refus(c, self.generation, self.prive) {
            self.message = refus;
            return;
        }
        self.message.clear();
        self.ecriture = Some(Ecriture::lancer(
            ctx,
            parent,
            self.source.clone(),
            d,
            self.format,
            (c.clone(), self.generation),
        ));
    }
    /// Refait l'aperçu quand la page a changé. Un refus ne se retente pas à chaque passe.
    fn montrer(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.perime) {
            return;
        }
        let Ok(d) = &self.decoupe else { return };
        self.tranche = d
            .tranche(self.rang, |z| self.source.region(z))
            .unwrap_or_default();
        self.apercu = self.source.page(d, self.rang).map(|page| {
            (
                Vec2::new(page.largeur() as f32, page.hauteur() as f32),
                partage::charger(ctx, &page),
            )
        });
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().defilement;
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        self.prive |= c.profils().confidentiel();
        ui.visuals_mut().selection.stroke.color = j.sur_accent;
        if let Some((_, Some(parent))) = dialogues::suivre(&mut self.dialogue, &ctx, Place::Fenetre)
        {
            self.destination(parent, c, &ctx)
        }
        if let Some(r) = self.ecriture.as_ref().and_then(Ecriture::finie) {
            self.message = r.map(|_| t.ecrit.to_owned()).unwrap_or_else(|e| e);
            self.ecriture = None;
        }
        if let Some(e) = self.lecture.relever() {
            self.message = e;
        }
        // Une image reprise depuis la dernière lecture : seules ses zones neuves se relisent.
        // Une lecture arrêtée en route ne repart pas d'elle-même.
        if self.lecture.perimee(self.source.version()) {
            if self.lecture.complete {
                self.lire(&ctx, c);
            } else {
                self.lecture.recommencer(0);
            }
        }
        let large = ui.available_width() >= LARGE;
        let reste = if large {
            self.largement(ui, c)
        } else {
            let hauteur = ui.available_height();
            egui::ScrollArea::vertical()
                .id_salt("pages-repliees")
                .auto_shrink([false, false])
                .show(ui, |ui| self.replie(ui, c, hauteur))
                .inner
        };
        if self.perime {
            ctx.request_repaint();
        }
        reste
    }
    /// L'aperçu et, à côté, les coupures et la lecture.
    fn largement(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        if !self.entete(ui, true) {
            return false;
        }
        self.decoupage(ui);
        self.montrer(ui.ctx());
        self.navigation(ui, c);
        ui.separator();
        let disponible = ui.available_size();
        let panneau = (disponible.x * 0.32).clamp(158., 290.);
        let place = Vec2::new(
            (disponible.x - panneau - 15.).max(90.),
            disponible.y.max(95.),
        );
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.page(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, place.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("coupures")
                        .max_height(place.y)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.coupures(ui);
                            ui.separator();
                            self.suivre_lecture(ui, c);
                        });
                },
            );
        });
        true
    }
    /// Dans la petite fenêtre du panneau : la page d'abord, et le reste en dessous.
    fn replie(&mut self, ui: &mut egui::Ui, c: &Partage, hauteur: f32) -> bool {
        let haut = ui.cursor().top();
        if !self.entete(ui, false) {
            return false;
        }
        self.montrer(ui.ctx());
        self.navigation(ui, c);
        // La suite dépasse un peu : on voit qu'il y en a une.
        let pris = ui.cursor().top() - haut;
        let place = Vec2::new(ui.available_width(), (hauteur - pris - 40.).max(180.));
        ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
            self.page(ui, place)
        });
        self.decoupage(ui);
        self.coupures(ui);
        ui.separator();
        self.suivre_lecture(ui, c);
        true
    }
    /// Le titre, les dimensions et les trois sorties. Rend `false` quand on ferme.
    fn entete(&mut self, ui: &mut egui::Ui, large: bool) -> bool {
        let t = &tr().defilement;
        let [w, h] = self.source.dimensions();
        let pixels = u64::from(w) * u64::from(h);
        let trop_grand = (pixels > LIMITE_IMAGE).then(|| {
            // Arrondi au-dessus : 32,01 Mpx ne se lit pas « 32,0, et la limite est de 32 ».
            let mpx = (pixels as f32 / 1e5).ceil() / 10.;
            (t.png_trop_grand)(&(tr().commun.decimal)(mpx))
        });
        let libre = self.ecriture.is_none();
        let fermable = libre && !self.lecture.en_cours() && self.dialogue.is_none();
        let titre = |ui: &mut egui::Ui| {
            ui.heading(t.paginer);
            ui.label(format!("{w} × {h} px"));
        };
        let mut choix = self.format;
        let mut sorties = |ui: &mut egui::Ui| {
            for (f, nom) in [
                (Format::Png, t.png),
                (Format::Pieces, t.pieces),
                (Format::Pdf, t.pdf),
            ] {
                let refus = trop_grand.as_deref().filter(|_| f == Format::Png);
                let bouton = ui.add_enabled(
                    libre && refus.is_none(),
                    egui::Button::selectable(choix == f, nom),
                );
                if bouton.clicked() {
                    choix = f;
                }
                if let Some(refus) = refus {
                    bouton.on_disabled_hover_text(refus);
                }
            }
        };
        let mut fermer = false;
        let mut sortir = |ui: &mut egui::Ui| {
            fermer = ui
                .add_enabled(fermable, egui::Button::new(t.fermer))
                .clicked();
        };
        rangee(ui, |ui| {
            titre(ui);
            if large {
                sorties(ui);
            }
            sortir(ui);
        });
        if !large {
            rangee(ui, sorties);
        }
        if let Some(refus) = &trop_grand {
            ui.label(refus);
        }
        if choix != self.format {
            self.choisir(choix);
        }
        !fermer
    }
    /// La taille des pages et les bandes à répéter.
    fn decoupage(&mut self, ui: &mut egui::Ui) {
        let t = &tr().defilement;
        if self.format == Format::Png {
            return;
        }
        let dimensions = self.source.dimensions();
        let mut modifier = false;
        ui.add_enabled_ui(self.ecriture.is_none(), |ui| {
            rangee(ui, |ui| {
                for (i, nom) in [t.largeur, t.hauteur].iter().enumerate() {
                    ui.label(*nom);
                    modifier |= ui
                        .add(
                            egui::DragValue::new(&mut self.taille[i])
                                .range(1..=dimensions[i])
                                .suffix(" px"),
                        )
                        .changed();
                }
                ui.label(t.repeter);
                for (nom, n) in [(t.haut, &mut self.haut), (t.gauche, &mut self.gauche)] {
                    ui.label(nom);
                    modifier |= ui.add(egui::DragValue::new(n).range(0..=8192)).changed();
                }
            });
        });
        if modifier {
            self.recalculer()
        }
    }
    /// La page choisie, le zoom et l'export, puis ce qu'il y a à en dire.
    fn navigation(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().defilement;
        let j = apparence::jetons();
        let nombre = match &self.decoupe {
            Ok(d) => d.nombre(),
            Err(e) => {
                ui.colored_label(j.erreur, erreur_de_page(*e));
                return;
            }
        };
        let refus = self.source.refus(c, self.generation, self.prive);
        rangee(ui, |ui| {
            ui.strong(t.page);
            let mut n = self.rang + 1;
            ui.add(egui::DragValue::new(&mut n).range(1..=nombre));
            ui.label(format!("/ {nombre}"));
            for (s, sens) in [("←", -1), ("→", 1)] {
                if ui.button(s).clicked() {
                    n = n.saturating_add_signed(sens).clamp(1, nombre);
                }
            }
            if n - 1 != self.rang {
                self.rang = n - 1;
                self.perime = true;
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=6.)
                    .suffix("×")
                    .decimales(),
            );
            if let Some(e) = &self.ecriture {
                e.afficher(ui);
            } else if crate::composants::bouton_principal(
                ui,
                None,
                t.exporter,
                refus.is_none() && self.apercu.is_ok() && self.dialogue.is_none(),
                None,
                refus.as_deref(),
            )
            .clicked()
            {
                self.dialogue = Some(Dialogue::nouveau(Demande::dossier(t.exporter), ()));
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if let Some(refus) = refus.filter(|r| *r != self.message) {
            ui.colored_label(j.erreur, refus);
        }
        if let Err(e) = &self.apercu {
            ui.colored_label(j.erreur, erreur_de_page(*e));
        }
        for (tranche, texte) in self.tranche.into_iter().zip([t.bloc, t.bloc_droite]) {
            if tranche {
                ui.label(texte);
            }
        }
    }
    fn page(&self, ui: &mut egui::Ui, place: Vec2) {
        let Ok((taille, tuiles)) = &self.apercu else {
            return;
        };
        let k = (place.x / taille.x).min(place.y / taille.y).min(1.) * self.zoom;
        ui.label(format!("{} × {} px", taille.x, taille.y));
        egui::ScrollArea::both()
            .id_salt("page-pixels")
            .max_width(place.x)
            .max_height((place.y - 32.).max(80.))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, _) = ui.allocate_exact_size(*taille * k, egui::Sense::hover());
                let p = ui.painter();
                for (z, tex) in tuiles {
                    p.image(
                        tex.id(),
                        Rect::from_min_size(r.min + z.min.to_vec2() * k, z.size() * k),
                        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                        Color32::WHITE,
                    );
                }
            });
    }
    /// Une position par coupure, à glisser ou à taper.
    fn coupures(&mut self, ui: &mut egui::Ui) {
        let t = &tr().defilement;
        let Ok(d) = &mut self.decoupe else { return };
        if d.nombre() < 2 {
            return;
        }
        // Un identifiant à elles : celui d'un contrôle d'egui compte ceux qui le précèdent, et
        // l'avertissement qui paraît au-dessus lâcherait la coupure qu'on tient.
        let id = egui::Id::unique(("coupures-des-pages", ui.ctx().viewport_id()));
        let libre = self.ecriture.is_none();
        ui.scope_builder(egui::UiBuilder::new().scope_id(id), |ui| {
            if !libre {
                ui.disable();
            }
            ui.strong(t.coupures);
            if ui.button(t.espaces).clicked() {
                d.ajuster(|z| self.source.region(z));
                self.perime = true;
            }
            let ligne = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
            for axe in [false, true] {
                for i in 0..d.coupures(axe).len() {
                    // Jusqu'à 4 096 pages : seules les coupures visibles se dessinent.
                    let place = Rect::from_min_size(ui.cursor().min, ligne);
                    let Some(marge) = d.marge(axe, i).filter(|_| ui.is_rect_visible(place)) else {
                        ui.allocate_exact_size(ligne, egui::Sense::hover());
                        continue;
                    };
                    let mut pos = d.coupures(axe)[i];
                    // Pendant la frappe, « 1 » puis « 14 » ne sont pas encore la position : elle
                    // vaut une fois validée.
                    let champ = egui::DragValue::new(&mut pos)
                        .range(marge)
                        .update_while_editing(false)
                        .prefix(if axe { "x " } else { "y " })
                        .suffix(" px");
                    if ui.push_id((axe, i), |ui| ui.add(champ)).inner.changed()
                        && d.deplacer(axe, i, pos)
                    {
                        self.perime = true;
                    }
                }
            }
        });
    }
}
/// La lecture que l'éditeur garde pour une capture, entre deux ouvertures de ses pages.
#[derive(Default)]
pub struct LectureDesPages(Lecture);

/// Une rangée qui passe à la ligne entre ses contrôles, jamais au milieu d'un mot.
fn rangee(ui: &mut egui::Ui, contenu: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        contenu(ui)
    });
}
