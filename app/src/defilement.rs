//! Une session appartient à une seule fenêtre. Une seule prise peut être
//! en vol et le pilotage n'envoie jamais une file de gestes à l'avance.
mod carte;
mod pages;
use crate::{
    actualisation::Prise,
    apparence,
    appli::partage,
    capture::{
        ciblee::{self, Cible},
        geometrie::{rogner, zone_dans_l_image},
    },
    configuration::Partage,
    langue::tr,
    volante::Volante,
};
use carte::Desaccord;
use ccraft_coeur::{Horodatage, ImageRvba, Provenance, RectPx, defilement::*};
use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, Vec2};
pub use pages::Pagination;
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
type Reponse = Option<Result<Option<Prise>, String>>;
fn erreur(e: Incident) -> &'static str {
    let t = &tr().defilement;
    match e {
        Incident::AucunRepere => t.manque,
        Incident::Ambigu => t.doute,
        Incident::Modifie => t.change,
        Incident::Trou => t.trou,
        Incident::Budget => t.budget,
        Incident::Dimensions => t.taille,
    }
}
fn miniature(ctx: &egui::Context, image: &ImageRvba) -> egui::TextureHandle {
    let pas = image.largeur().max(image.hauteur()).div_ceil(480);
    let mut pixels = vec![];
    for y in (0..image.hauteur()).step_by(pas as usize) {
        for x in (0..image.largeur()).step_by(pas as usize) {
            pixels.extend(image.pixel(x, y));
        }
    }
    let taille = [
        image.largeur().div_ceil(pas) as usize,
        image.hauteur().div_ceil(pas) as usize,
    ];
    ctx.load_texture(
        "raccord",
        egui::ColorImage::from_rgba_unmultiplied(taille, &pixels),
        egui::TextureOptions::LINEAR,
    )
}
struct Travail {
    planche: Option<Planche>,
    image: Arc<ImageRvba>,
    resultat: Resultat<Raccord>,
    apercu: Option<ImageRvba>,
}
pub struct Session {
    cible: Cible,
    zone: [f64; 4],
    quand: Horodatage,
    provenance: Provenance,
    prive: bool,
    bandes: Bandes,
    garder: bool,
    estimer: bool,
    planche: Option<Planche>,
    derniere: Option<Arc<ImageRvba>>,
    attente: Option<Arc<ImageRvba>>,
    paire: Option<Arc<ImageRvba>>,
    incident: Option<Incident>,
    message: String,
    capture: Option<mpsc::Receiver<Result<ImageRvba, String>>>,
    calcul: Option<mpsc::Receiver<Travail>>,
    tuiles: Option<egui::TextureHandle>,
    vues: Option<[egui::TextureHandle; 2]>,
    actif: bool,
    automatique: bool,
    piloter: bool,
    horizontal: bool,
    pas: i32,
    immobile: u8,
    /// Le contenu a déjà bougé dans cette session : en hauteur, de côté.
    avance: [bool; 2],
    essais: u8,
    prochain: Instant,
    debut: Instant,
    duree: u32,
    pages: Option<Pagination>,
    detail: Option<(RectPx, egui::TextureHandle)>,
    desaccord: Option<Desaccord>,
}
impl Session {
    pub fn nouvelle(
        cible: Cible,
        zone: [f64; 4],
        quand: Horodatage,
        provenance: Provenance,
        prive: bool,
    ) -> Self {
        Self {
            cible,
            zone,
            quand,
            provenance,
            prive,
            bandes: Bandes::default(),
            garder: true,
            estimer: false,
            planche: None,
            derniere: None,
            attente: None,
            paire: None,
            incident: None,
            message: String::new(),
            capture: None,
            calcul: None,
            tuiles: None,
            vues: None,
            actif: false,
            automatique: false,
            piloter: false,
            horizontal: false,
            pas: 3,
            immobile: 0,
            avance: [false; 2],
            essais: 0,
            prochain: Instant::now(),
            debut: Instant::now(),
            duree: 120,
            pages: None,
            detail: None,
            desaccord: None,
        }
    }
    pub fn suspendre(&mut self) {
        self.actif = false;
        self.piloter = false;
        self.paire = None;
    }
    fn lancer(&mut self, ctx: &egui::Context) {
        let cible = self.cible.clone();
        let zone = self.zone;
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.capture = Some(rx);
        let _ = std::thread::Builder::new()
            .name("prise-defilante".into())
            .spawn(move || {
                let prendre = || {
                    let image = ciblee::prise(&cible)?;
                    let taille = [image.largeur(), image.hauteur()];
                    let r = zone_dans_l_image(zone, taille, cible.cadre)
                        .ok_or(tr().defilement.cible)?;
                    if u64::from(r.largeur) * u64::from(r.hauteur) > LIMITE_VUE {
                        return Err(tr().defilement.budget.into());
                    }
                    rogner(&image, r)
                };
                let _ = tx.send(prendre());
                ctx.request_repaint();
            });
    }
    fn joindre(&mut self, ctx: &egui::Context, image: Arc<ImageRvba>) {
        let (tx, rx) = mpsc::channel();
        self.calcul = Some(rx);
        let ctx = ctx.clone();
        let mut planche = self.planche.take();
        let bandes = self.bandes;
        let garder = self.garder;
        let _ = std::thread::Builder::new()
            .name("raccord".into())
            .spawn(move || {
                let resultat = if let Some(p) = &mut planche {
                    p.ajouter(&image)
                } else {
                    Planche::commencer(&image, bandes, BUDGET).map(|p| {
                        let pixels = u64::from(image.largeur()) * u64::from(image.hauteur());
                        planche = Some(p);
                        Raccord::Ajout {
                            dx: 0,
                            dy: 0,
                            pixels,
                        }
                    })
                };
                let apercu = planche.as_ref().map(|p| p.apercu(480, garder));
                let _ = tx.send(Travail {
                    planche,
                    image,
                    resultat,
                    apercu,
                });
                ctx.request_repaint()
            });
    }
    fn recue(&mut self, ctx: &egui::Context, image: ImageRvba) {
        if !self.actif {
            return;
        }
        let image = Arc::new(image);
        let t = &tr().defilement;
        if self.derniere.as_ref() == Some(&image) {
            self.paire = None;
            self.essais = 0;
            self.message = t.stable.into();
            if self.automatique {
                self.immobile += 1;
                if self.immobile >= 6 {
                    self.suspendre();
                    self.message = if self.avance[usize::from(self.horizontal)] {
                        t.fin
                    } else {
                        t.ne_defile_pas
                    }
                    .into()
                }
            }
            return;
        }
        // Deux observations identiques avant de tenter le raccord. Les
        // chargements intermédiaires ne déclenchent pas de nouvelle molette.
        if self.paire.as_ref() != Some(&image) {
            self.paire = Some(image);
            self.essais += 1;
            self.message = t.attente.into();
            if self.essais >= 12 {
                self.suspendre();
                self.message = t.change.into()
            }
            return;
        }
        self.paire = None;
        self.essais = 0;
        if self.estimer
            && self.planche.as_ref().is_some_and(|p| p.vues().count() == 1)
            && let Some(a) = &self.derniere
        {
            // Un déplacement ne montre que les bandes de son axe : l'autre garde son réglage.
            let estimation = Bandes::estimer(a, &image);
            let bandes = estimation.map_or(self.bandes, |e| {
                self.estimer = false;
                if e.horizontal {
                    Bandes {
                        gauche: e.bandes.gauche,
                        ..self.bandes
                    }
                } else {
                    Bandes {
                        gauche: self.bandes.gauche,
                        ..e.bandes
                    }
                }
            });
            if let Some(e) = estimation
                && bandes != self.bandes
            {
                self.bandes = bandes;
                self.attente = Some(image.clone());
                self.vues = Some([miniature(ctx, a), miniature(ctx, &image)]);
                self.suspendre();
                self.message = if e.horizontal {
                    (t.colonne_estimee)(bandes.gauche)
                } else {
                    (t.entete_estime)(bandes.haut, bandes.bas)
                };
                return;
            }
        }
        self.joindre(ctx, image)
    }
    fn raccord(&mut self, ctx: &egui::Context, travail: Travail) {
        let t = &tr().defilement;
        self.detail = None;
        self.planche = travail.planche;
        self.tuiles = travail.apercu.as_ref().map(|a| miniature(ctx, a));
        match travail.resultat {
            Ok(r) => {
                self.derniere = Some(travail.image);
                self.incident = None;
                self.vues = None;
                self.desaccord = None;
                self.immobile = 0;
                self.message = match r {
                    Raccord::Ajout { dx, dy, pixels } => {
                        self.avance[0] |= dy != 0;
                        self.avance[1] |= dx != 0;
                        if dx != 0 || dy != 0 {
                            let taille = if self.horizontal {
                                self.derniere.as_ref().unwrap().largeur()
                            } else {
                                self.derniere.as_ref().unwrap().hauteur()
                            };
                            let deplacement = dx.unsigned_abs().max(dy.unsigned_abs());
                            if deplacement * 2 > taille {
                                self.pas = (self.pas - 1).max(1)
                            } else if deplacement * 4 < taille {
                                self.pas = (self.pas + 1).min(8)
                            }
                        }
                        format!("{} · {dx:+}, {dy:+} · {pixels} px", t.ajout)
                    }
                    Raccord::Retour => t.retour.into(),
                    Raccord::Immobile => t.stable.into(),
                };
                if let Some(attente) = self.attente.take() {
                    self.joindre(ctx, attente);
                    return;
                }
                self.piloter = self.actif && self.automatique;
            }
            Err(e) => {
                self.suspendre();
                self.pas = (self.pas / 2).max(1);
                self.incident = Some(e);
                self.message = erreur(e).into();
                self.desaccord = self
                    .planche
                    .as_ref()
                    .and_then(|p| Desaccord::de(p, &travail.image));
                if let Some(a) = &self.derniere {
                    self.vues = Some([miniature(ctx, a), miniature(ctx, &travail.image)]);
                    if self.attente.is_none() {
                        self.attente = Some(travail.image)
                    }
                }
            }
        }
    }
    fn suivre(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.capture {
            match rx.try_recv() {
                Ok(r) => {
                    self.capture = None;
                    match r {
                        Ok(image) => self.recue(ctx, image),
                        Err(e) => {
                            self.suspendre();
                            self.message = e;
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.capture = None;
                    self.suspendre();
                    self.message = tr().defilement.cible.into()
                }
                _ => {}
            }
        }
        if let Some(rx) = &self.calcul {
            match rx.try_recv() {
                Ok(t) => {
                    self.calcul = None;
                    self.raccord(ctx, t)
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.calcul = None;
                    self.suspendre();
                    self.message = tr().defilement.budget.into()
                }
                _ => {}
            }
        }
        if !self.actif {
            return;
        }
        if self.debut.elapsed() > Duration::from_secs(u64::from(self.duree)) {
            let t = &tr().defilement;
            let arrive =
                self.automatique && self.immobile == 0 && self.avance[usize::from(self.horizontal)];
            self.suspendre();
            self.message = if arrive { t.sans_fin } else { t.limite }.into();
            return;
        }
        let maintenant = Instant::now();
        if self.capture.is_none() && self.calcul.is_none() && maintenant >= self.prochain {
            let attente = if self.automatique && self.piloter {
                self.piloter = false;
                if !ciblee::avancer(&self.cible, self.zone, self.horizontal, self.pas) {
                    self.suspendre();
                    self.automatique = false;
                    self.message = tr().defilement.pilotage.into();
                    return;
                }
                280
            } else {
                self.lancer(ctx);
                if self.immobile > 0 { 350 } else { 140 }
            };
            self.prochain = maintenant + Duration::from_millis(attente);
        }
        ctx.request_repaint_after(Duration::from_millis(70));
    }
    /// Renonce à la vue refusée : la prise repart de ce qui est vérifié.
    fn garder_la_portion(&mut self) {
        if let Some(p) = &self.planche {
            self.bandes = p.bandes()
        }
        self.attente = None;
        self.vues = None;
        self.desaccord = None;
        self.incident = None;
        self.message.clear();
    }
    fn terminer(&self) -> Result<Prise, String> {
        let p = self.planche.as_ref().ok_or(tr().defilement.manque)?;
        if self.attente.is_some() || self.incident.is_some() {
            return Err(tr().defilement.manque.into());
        }
        let image = p.rendu(self.garder).map_err(erreur)?;
        let v = Volante::nouvelle(&image, self.quand, self.provenance.clone(), |_| None)?;
        let mut prise = Prise::de(v, None);
        prise.prive = self.prive;
        Ok(prise)
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> Reponse {
        let ctx = ui.ctx().clone();
        let t = &tr().defilement;
        self.prive |= c.profils().confidentiel();
        ui.visuals_mut().selection.stroke.color = apparence::jetons().sur_accent;
        if let Some(pages) = &mut self.pages {
            if !pages.afficher(ui, c)
                && let Some(p) = pages.recuperer()
            {
                self.planche = Some(p);
                self.pages = None
            }
            return None;
        }
        let occupe = self.capture.is_some() || self.calcul.is_some();
        let mut fermer = false;
        let mut terminer = false;
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.suspendre()
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            if self.actif {
                if ui.button(t.pause).clicked() {
                    self.suspendre()
                }
            } else if ui
                .add_enabled(
                    !occupe,
                    egui::Button::new(if self.planche.is_some() {
                        t.reprendre
                    } else {
                        t.depart
                    }),
                )
                .clicked()
            {
                self.actif = true;
                self.debut = Instant::now();
                self.prochain = self.debut;
                self.immobile = 0;
                self.essais = 0;
                if self.attente.is_some() {
                    self.automatique = false
                }
                self.piloter = self.automatique && self.planche.is_some();
                if self
                    .planche
                    .as_ref()
                    .is_some_and(|p| p.vues().count() == 1 && p.bandes() != self.bandes)
                    && let Some(a) = self.derniere.clone()
                {
                    self.planche = None;
                    self.piloter = false;
                    self.joindre(&ctx, a);
                }
            }
            fermer = ui.button(t.abandon).clicked();
        });
        if fermer {
            return Some(Ok(None));
        }
        let fiable = self.planche.as_ref().is_some_and(|p| {
            p.complete() && {
                let [w, h] = p.dimensions(self.garder);
                u64::from(w) * u64::from(h) <= LIMITE_IMAGE
            }
        });
        ui.horizontal_wrapped(|ui| {
            terminer = crate::composants::bouton_principal(
                ui,
                None,
                t.terminer,
                !occupe && fiable && self.attente.is_none() && self.incident.is_none(),
                None,
                None,
            )
            .clicked();
            if occupe {
                ui.spinner();
            }
            if !self.actif
                && !occupe
                && self.planche.as_ref().is_some_and(|p| p.vues().count() > 1)
                && ui.button(t.annuler).clicked()
            {
                let p = self.planche.as_mut().unwrap();
                self.detail = None;
                p.annuler();
                self.tuiles = Some(miniature(&ctx, &p.apercu(480, self.garder)));
                let v = p.derniere();
                let a = p.cadre();
                if let Ok(image) = p.region(
                    RectPx {
                        x: (v.x - a.x) as u32,
                        y: (v.y - a.y) as u32,
                        largeur: v.largeur,
                        hauteur: v.hauteur,
                    },
                    false,
                ) {
                    self.derniere = Some(Arc::new(image))
                }
                self.message.clear();
                self.attente = None;
                self.incident = None;
                self.vues = None;
                self.desaccord = None;
            }
        });
        if !self.actif
            && !occupe
            && self.attente.is_none()
            && self.incident.is_none()
            && self.planche.as_ref().is_some_and(Planche::complete)
            && ui.button(t.pages).clicked()
            && let Some(p) = self.planche.take()
        {
            self.pages = Some(Pagination::planche(p, self.garder, c, self.prive));
            return None;
        }
        if terminer {
            self.suspendre();
            return Some(self.terminer().map(Some));
        }
        self.suivre(&ctx);
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(t.parcours);
            ui.add_enabled_ui(!self.actif && !occupe, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.automatique, false, t.manuel);
                    ui.add_enabled_ui(ciblee::pilotage(), |ui| {
                        ui.selectable_value(&mut self.automatique, true, t.auto);
                    });
                    if self.automatique {
                        ui.selectable_value(&mut self.horizontal, false, t.vertical);
                        ui.selectable_value(&mut self.horizontal, true, t.horizontal);
                    }
                    ui.add(
                        egui::DragValue::new(&mut self.duree)
                            .range(5..=900)
                            .suffix(" s"),
                    );
                });
                if !ciblee::pilotage() {
                    ui.label(t.pilotage);
                }
            });
            if !self.message.is_empty() {
                ui.strong(&self.message);
            }
            if let Some(d) = &mut self.desaccord {
                d.afficher(ui);
            } else if let Some([a, b]) = &self.vues {
                ui.columns(2, |colonnes| {
                    for (u, (nom, tex)) in colonnes.iter_mut().zip([(t.fiable, a), (t.conflit, b)])
                    {
                        u.strong(nom);
                        u.add(egui::Image::new(tex).max_size(Vec2::new(u.available_width(), 120.)));
                    }
                });
            }
            if self.attente.is_some() && !occupe && !self.actif {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t.reessayer).clicked() {
                        if let Some(p) = &self.planche
                            && p.vues().count() == 1
                            && p.bandes() != self.bandes
                            && let Some(image) = &self.derniere
                        {
                            let image = image.clone();
                            self.planche = None;
                            self.joindre(&ctx, image);
                        } else if let Some(img) = self.attente.take() {
                            self.joindre(&ctx, img)
                        }
                    }
                    if ui.button(t.portion).clicked() {
                        self.garder_la_portion();
                    }
                });
            }
            ui.add_enabled_ui(
                !self.actif
                    && !occupe
                    && self.planche.as_ref().is_none_or(|p| p.vues().count() == 1),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(t.bandes);
                        ui.checkbox(&mut self.estimer, t.estimer);
                    });
                    if self.estimer {
                        ui.weak(t.aide_estimer);
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (nom, n) in [
                            (t.haut, &mut self.bandes.haut),
                            (t.gauche, &mut self.bandes.gauche),
                            (t.bas, &mut self.bandes.bas),
                        ] {
                            ui.label(nom);
                            ui.add(egui::DragValue::new(n).range(0..=8192));
                        }
                    });
                },
            );
            if ui.checkbox(&mut self.garder, t.garder).changed()
                && let Some(p) = &self.planche
            {
                self.detail = None;
                self.tuiles = Some(miniature(&ctx, &p.apercu(480, self.garder)))
            }
            if let Some(p) = &self.planche {
                let [w, h] = p.dimensions(self.garder);
                ui.label(format!(
                    "{w} × {h} px · {} · {} / 192 {}",
                    t.memoire,
                    (tr().commun.decimal)(p.octets() as f32 / 1048576.),
                    t.unite
                ));
                if u64::from(w) * u64::from(h) > LIMITE_IMAGE {
                    ui.label(t.budget);
                }
                if let Some(tex) = &self.tuiles {
                    ui.strong(t.carte);
                    let conflit = self.desaccord.as_ref().map(|d| &d.conflit);
                    let (place, rep) = carte::dessiner(ui, p, self.garder, tex, conflit);
                    if (rep.clicked() || rep.dragged())
                        && let Some(souris) = rep.interact_pointer_pos()
                    {
                        let point = (place.clamp(souris) - place.min) / place.size();
                        let largeur = w.min(410);
                        let hauteur = h.min(210);
                        let x = ((point.x * w as f32) as u32)
                            .saturating_sub(largeur / 2)
                            .min(w - largeur);
                        let y = ((point.y * h as f32) as u32)
                            .saturating_sub(hauteur / 2)
                            .min(h - hauteur);
                        let r = RectPx {
                            x,
                            y,
                            largeur,
                            hauteur,
                        };
                        self.detail = p
                            .region(r, self.garder)
                            .ok()
                            .map(|img| (r, miniature(&ctx, &img)));
                    }
                    if let Some((r, texture)) = &self.detail {
                        ui.label(format!("1:1 · {}, {}", r.x, r.y));
                        let taille = texture.size_vec2() / ctx.pixels_per_point();
                        ui.add(egui::Image::new(texture).fit_to_exact_size(taille));
                    }
                }
            }
        });
        None
    }
}

#[cfg(test)]
mod tests;
