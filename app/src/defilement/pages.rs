//! L'aperçu et le dossier neuf lisent la même découpe du rendu protégé.
//! Le texte reconnu reste en mémoire et ne passe jamais dans le PDF.
use super::*;
use crate::dialogues::{self, Demande, Dialogue, Place};
use crate::formulaire::Decimales;
use ccraft_coeur::{Document, LigneLue, OrigineChargee, SortieDeLImage, decouper, encoder_png};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Png,
    Pieces,
    Pdf,
}
enum Source {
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
    fn region(&self, r: RectPx) -> Resultat<ImageRvba> {
        match self {
            Self::Rendu { image, .. } => decouper(image, Some(r)).map_err(|_| Incident::Dimensions),
            Self::Tuiles(p, f) => p.region(r, *f),
        }
    }
    fn page(&self, d: &Decoupe, i: usize) -> Resultat<ImageRvba> {
        d.page(i, |r| self.region(r))
    }
}
enum Releve {
    Lu(usize, RectPx, Vec<LigneLue>),
    Erreur(String),
    Fin,
}
struct Lecture {
    index: Index,
    lignes: Vec<LigneLue>,
    requete: String,
    recu: Option<mpsc::Receiver<Releve>>,
    stop: Arc<AtomicBool>,
    fait: usize,
    total: usize,
    complete: bool,
}
impl Default for Lecture {
    fn default() -> Self {
        Self {
            index: Index::default(),
            lignes: vec![],
            requete: String::new(),
            recu: None,
            stop: Arc::new(AtomicBool::new(false)),
            fait: 0,
            total: 0,
            complete: false,
        }
    }
}
struct Ecriture {
    stop: Arc<AtomicBool>,
    recu: mpsc::Receiver<Result<(), String>>,
}
pub struct Pagination {
    source: Arc<Source>,
    format: Format,
    taille: [u32; 2],
    gauche: u32,
    haut: u32,
    decoupe: Resultat<Decoupe>,
    rang: usize,
    zoom: f32,
    apercu: Option<(Vec2, Vec<(Rect, egui::TextureHandle)>)>,
    message: String,
    /// La page affichée est coupée à travers du contenu : en bas, à droite.
    tranche: [bool; 2],
    lecture: Lecture,
    dialogue: Option<Dialogue<()>>,
    ecriture: Option<Ecriture>,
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
    pub fn nouvelle(
        d: &Document,
        o: &OrigineChargee,
        c: &Partage,
        prive: bool,
    ) -> Result<Self, String> {
        let image = c
            .tampon(SortieDeLImage::Enregistrement)
            .aplatir(o, d)
            .map_err(|e| e.to_string())?;
        let source = Source::Rendu {
            image,
            doc: Box::new(d.clone()),
        };
        Ok(Self::de(source, c, prive))
    }
    pub(super) fn planche(p: Planche, fixes: bool, c: &Partage, prive: bool) -> Self {
        Self::de(Source::Tuiles(p, fixes), c, prive)
    }
    pub(super) fn recuperer(&mut self) -> Option<Planche> {
        if self.ecriture.is_some()
            || self.lecture.recu.is_some()
            || Arc::strong_count(&self.source) > 1
        {
            return None;
        }
        let source = Arc::get_mut(&mut self.source)?;
        if let Source::Tuiles(p, _) = source {
            let petit = ImageRvba::new(3, 3, vec![255; 36]).ok()?;
            return Some(std::mem::replace(
                p,
                Planche::commencer(&petit, Bandes::default(), BUDGET).ok()?,
            ));
        }
        None
    }
    fn de(source: Source, c: &Partage, prive: bool) -> Self {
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
            rang: 0,
            zoom: 1.,
            apercu: None,
            message: String::new(),
            tranche: [false; 2],
            lecture: Lecture::default(),
            dialogue: None,
            ecriture: None,
            generation: c.generation(),
            prive,
        }
    }
    fn recalculer(&mut self) {
        self.rang = 0;
        self.apercu = None;
        self.message.clear();
        let taille = self.source.dimensions();
        self.decoupe = if self.format == Format::Png {
            Decoupe::nouvelle(taille, taille, 0, 0)
        } else {
            Decoupe::nouvelle(taille, self.taille, self.gauche, self.haut)
        }
    }
    fn lire(&mut self, ctx: &egui::Context, c: &Partage) {
        let t = &tr().defilement;
        let [l, h] = self.source.dimensions();
        let zones = plages(l, h);
        if zones.is_empty() {
            self.message = t.budget.into();
            return;
        }
        let source = self.source.clone();
        let ctx = ctx.clone();
        let id = ctx.viewport_id();
        let langue = c.langue_du_texte();
        let (tx, rx) = mpsc::sync_channel(2);
        self.lecture = Lecture {
            recu: Some(rx),
            total: zones.len(),
            ..Default::default()
        };
        let stop = self.lecture.stop.clone();
        let _ = std::thread::Builder::new()
            .name("lecture-zones".into())
            .spawn(move || {
                for (i, z) in zones.into_iter().enumerate() {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let r = source
                        .region(z)
                        .map_err(|e| erreur(e).to_owned())
                        .and_then(|image| crate::lecture::lire_les_mots(&image, langue.as_deref()));
                    match r {
                        Ok(lignes) => {
                            if tx.send(Releve::Lu(i, z, lignes)).is_err() {
                                return;
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Releve::Erreur(e));
                            break;
                        }
                    }
                    ctx.request_repaint_of(id);
                }
                drop(source);
                let _ = tx.send(Releve::Fin);
                ctx.request_repaint_of(id);
            });
    }
    fn suivre_lecture(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().defilement;
        let l = &mut self.lecture;
        while let Some(rx) = &l.recu {
            match rx.try_recv() {
                Ok(Releve::Lu(i, z, lignes)) => {
                    l.index.remplacer(z, lignes);
                    l.fait = i + 1;
                }
                Ok(Releve::Erreur(s)) => self.message = s,
                Ok(Releve::Fin) | Err(mpsc::TryRecvError::Disconnected) => {
                    l.complete = l.fait == l.total;
                    l.recu = None;
                    l.lignes = l.index.lignes()
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        if l.recu.is_some() {
            ui.label(format!("{} · {}/{}", t.partiel, l.fait, l.total));
            if ui.button(t.arreter).clicked() {
                l.stop.store(true, Ordering::Relaxed)
            }
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        } else {
            if l.total > 0 {
                ui.label(if !l.complete {
                    t.partiel
                } else if l.lignes.is_empty() {
                    t.vide
                } else {
                    t.complet
                });
            }
            if !l.lignes.is_empty() {
                ui.strong(t.suivi);
                ui.add(
                    egui::TextEdit::singleline(&mut l.requete)
                        .hint_text(t.recherche)
                        .desired_width(f32::INFINITY),
                );
                let q = l.requete.to_lowercase();
                for ligne in l
                    .lignes
                    .iter()
                    .filter(|l| l.texte.to_lowercase().contains(&q))
                    .take(80)
                {
                    if ui.button(&ligne.texte).clicked()
                        && let Ok(d) = &self.decoupe
                    {
                        self.rang =
                            d.rang(ligne.cadre[0].max(0.) as u32, ligne.cadre[1].max(0.) as u32);
                        self.apercu = None;
                    }
                }
            }
            if ui.button(t.lire).clicked() {
                self.lire(ui.ctx(), c)
            }
        }
    }
    fn destination(&mut self, parent: PathBuf, c: &Partage, ctx: &egui::Context) {
        let Ok(d) = self.decoupe.clone() else { return };
        if self.prive || self.generation != c.generation() {
            self.message = tr().partage.verification_requise.into();
            return;
        }
        let source = self.source.clone();
        let format = self.format;
        let generation = self.generation;
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.ecriture = Some(Ecriture {
            recu: rx,
            stop: stop.clone(),
        });
        let c = c.clone();
        let ctx = ctx.clone();
        let id = ctx.viewport_id();
        let _ = std::thread::Builder::new()
            .name("export-pages".into())
            .spawn(move || {
                let r = ecrire(parent, &source, &d, format, &c, generation, &stop);
                drop(source);
                let _ = tx.send(r);
                ctx.request_repaint_of(id);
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
        if let Some(e) = &self.ecriture {
            match e.recu.try_recv() {
                Ok(r) => {
                    self.message = r.map(|_| t.ecrit.to_owned()).unwrap_or_else(|e| e);
                    self.ecriture = None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.message = t.existe.into();
                    self.ecriture = None
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        if ui.button(t.interrompre).clicked() {
                            e.stop.store(true, Ordering::Relaxed)
                        }
                    });
                    ctx.request_repaint_after(Duration::from_millis(150));
                    return true;
                }
            }
        }
        let mut fermer = false;
        let [w, h] = self.source.dimensions();
        let mut modifier = false;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.paginer);
            ui.label(format!("{w} × {h} px"));
            for (f, nom) in [
                (Format::Png, t.png),
                (Format::Pieces, t.pieces),
                (Format::Pdf, t.pdf),
            ] {
                modifier |= ui
                    .add_enabled_ui(
                        f != Format::Png || u64::from(w) * u64::from(h) <= LIMITE_IMAGE,
                        |ui| ui.selectable_value(&mut self.format, f, nom).changed(),
                    )
                    .inner;
            }
            fermer = ui
                .add_enabled(
                    self.lecture.recu.is_none() && self.dialogue.is_none(),
                    egui::Button::new(t.fermer),
                )
                .clicked();
        });
        if fermer {
            return false;
        }
        if self.format != Format::Png {
            ui.horizontal_wrapped(|ui| {
                for (i, nom) in [t.largeur, t.hauteur].iter().enumerate() {
                    ui.label(*nom);
                    modifier |= ui
                        .add(
                            egui::DragValue::new(&mut self.taille[i])
                                .range(1..=[w, h][i])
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
        }
        if modifier {
            self.recalculer()
        }
        let d = match &mut self.decoupe {
            Ok(d) => d,
            Err(e) => {
                ui.colored_label(j.erreur, erreur(*e));
                return true;
            }
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.page);
            let mut n = self.rang + 1;
            if ui
                .add(egui::DragValue::new(&mut n).range(1..=d.nombre()))
                .changed()
            {
                self.rang = n - 1;
                self.apercu = None
            }
            ui.label(format!("/ {}", d.nombre()));
            for (s, sens) in [("←", -1), ("→", 1)] {
                if ui.button(s).clicked() {
                    self.rang = self.rang.saturating_add_signed(sens).min(d.nombre() - 1);
                    self.apercu = None
                }
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=6.)
                    .suffix("×")
                    .decimales(),
            );
            if crate::composants::bouton_principal(
                ui,
                None,
                t.exporter,
                !self.prive
                    && self.apercu.is_some()
                    && self.dialogue.is_none()
                    && c.generation() == self.generation,
                None,
                None,
            )
            .clicked()
            {
                self.dialogue = Some(Dialogue::nouveau(Demande::dossier(t.exporter), ()));
            }
        });
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if self.prive || c.generation() != self.generation {
            ui.colored_label(j.erreur, tr().partage.verification_requise);
        }
        if self.apercu.is_none() {
            match self.source.page(d, self.rang) {
                Ok(page) => {
                    self.tranche = d
                        .tranche(self.rang, |z| self.source.region(z))
                        .unwrap_or_default();
                    self.apercu = Some((
                        Vec2::new(page.largeur() as f32, page.hauteur() as f32),
                        partage::charger(&ctx, &page),
                    ));
                }
                Err(e) => {
                    ui.colored_label(j.erreur, erreur(e));
                }
            }
        }
        for (tranche, texte) in self.tranche.into_iter().zip([t.bloc, t.bloc_droite]) {
            if tranche {
                ui.label(texte);
            }
        }
        ui.separator();
        let disponible = ui.available_size();
        let panneau = (disponible.x * 0.32).clamp(158., 290.);
        let place = Vec2::new(
            (disponible.x - panneau - 15.).max(90.),
            disponible.y.max(95.),
        );
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                if let Some((taille, tuiles)) = &self.apercu {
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
                            if let Ok(d) = &mut self.decoupe
                                && d.nombre() > 1
                            {
                                ui.strong(t.coupures);
                                if ui.button(t.espaces).clicked() {
                                    d.ajuster(|z| self.source.region(z));
                                    self.apercu = None
                                }
                                for axe in [false, true] {
                                    for i in 0..d.coupures(axe).len() {
                                        let mut pos = d.coupures(axe)[i];
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut pos)
                                                    .prefix(if axe { "x " } else { "y " })
                                                    .suffix(" px"),
                                            )
                                            .changed()
                                            && d.deplacer(axe, i, pos)
                                        {
                                            self.apercu = None
                                        }
                                    }
                                }
                            }
                            ui.separator();
                            self.suivre_lecture(ui, c);
                        });
                },
            );
        });
        true
    }
}
fn ecrire(
    parent: PathBuf,
    source: &Source,
    d: &Decoupe,
    format: Format,
    c: &Partage,
    generation: u64,
    stop: &AtomicBool,
) -> Result<(), String> {
    let t = &tr().defilement;
    let valide = || {
        !stop.load(Ordering::Relaxed) && c.generation() == generation && !c.profils().confidentiel()
    };
    let tampon = c.tampon(SortieDeLImage::Enregistrement);
    if !valide()
        || tampon.alerte()
        || matches!(source, Source::Tuiles(..)) && tampon.change_l_image()
    {
        return Err(tr().partage.verification_requise.into());
    }
    let cible = parent.join("capture-pages");
    if cible.exists() {
        return Err(t.existe.into());
    }
    let temp = parent.join(format!(
        ".capture-pages-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&temp).map_err(|_| t.existe)?;
    let publier = || -> Result<(), String> {
        let page = |i| {
            if !valide() {
                return Err(t.interrompre.to_owned());
            }
            let image = source.page(d, i).map_err(erreur)?;
            let doc = match source {
                Source::Rendu { doc, .. } => Some(&**doc),
                _ => None,
            };
            partage::verifier_sortie(c, doc, &image)?;
            Ok(image)
        };
        if format == Format::Pdf {
            let mut erreur_sortie = None;
            let flux = pdf(d.nombre(), |i| {
                page(i).map_err(|e| {
                    erreur_sortie = Some(e);
                    Incident::Trou
                })
            })
            .map_err(|e| erreur_sortie.unwrap_or_else(|| erreur(e).into()))?;
            crate::disque::ecrire(&temp.join("capture.pdf"), &flux).map_err(|_| t.existe)?;
        } else {
            for i in 0..d.nombre() {
                let image = page(i)?;
                let nom = if format == Format::Png {
                    "capture.png".into()
                } else {
                    format!("{:04}.png", i + 1)
                };
                crate::disque::ecrire(&temp.join(nom), &encoder_png(&image).map_err(|_| t.existe)?)
                    .map_err(|_| t.existe)?;
            }
        }
        if !valide() || cible.exists() {
            return Err(t.interrompre.into());
        }
        crate::disque::renommer(&temp, &cible).map_err(|_| t.existe.to_owned())
    };
    let r = publier();
    if r.is_err() {
        let _ = fs::remove_dir_all(&temp);
    }
    r
}
