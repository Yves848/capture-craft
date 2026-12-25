//! L'épingle reste utilisable pendant la manipulation de la fenêtre cible.
//! Seule une prise demandée par la personne peut alimenter une mesure.
mod bureau;
mod preuves;
mod toile;
use crate::{
    actualisation::Prise,
    apparence,
    appli::partage,
    capture::ciblee::{self, Cible},
    comparaison::Source,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    epingle::{Partagee, atelier},
    formulaire::{Decimales, a_la_virgule},
    langue::tr,
    plateforme,
    selection::{DerniereZone, Reprise, verrou},
};
use ccraft_coeur::{
    ImageRvba, RectPx, diffusion::Cible as Destination, empreinte_sha256, recette::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use preuves::Suivi;
pub(crate) use preuves::dossier_neuf;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

pub fn prendre(cible: Cible) -> Result<Prise, String> {
    let erreur = || tr().recette.limite.to_owned();
    let actuelle = atelier::suivre(&cible, &ciblee::lister()).ok_or_else(erreur)?;
    if actuelle.cadre[2..] != cible.cadre[2..] {
        return Err(erreur());
    }
    let perimetre = ciblee::Perimetre::proposer(actuelle).ok_or_else(erreur)?;
    let k = perimetre.echelle;
    let image = perimetre.controler().map_err(|_| erreur())?.avec_densite(
        ccraft_coeur::Densite::depuis_ppp(k * plateforme::PPP_DE_BASE),
    );
    Prise::image(&image)
}
fn echelle(i: &ImageRvba) -> f64 {
    i.densite()
        .map_or(1., |d| {
            ((d.ppp() / plateforme::PPP_DE_BASE) * 100.).round() / 100.
        })
        .clamp(0.25, 8.)
}
fn motif(m: Motif) -> &'static str {
    tr().recette.motifs[m as usize]
}
fn verdict(e: Etat) -> &'static str {
    tr().recette.verdicts[e as usize]
}
fn cadre(r: RectPx) -> String {
    format!("{}, {} · {} × {}", r.x, r.y, r.largeur, r.hauteur)
}
fn bouton(ui: &mut egui::Ui, texte: &str, oui: bool) -> bool {
    ui.add_enabled(oui, egui::Button::new(texte)).clicked()
}
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
enum Fichier {
    Observation,
    Preuves,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Epingles,
    Calage,
    Zones,
    Resultats,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Image {
    Reference,
    Observation,
    Superposition,
    Preuve,
}

pub struct Atelier {
    a: Source,
    b: Option<Source>,
    generation: u64,
    empreinte: String,
    page: Page,
    vue: Image,
    tuiles: [Tuiles; 2],
    zoom: f32,
    opacite: f32,
    selection: RectPx,
    /// La règle que la sélection corrige.
    choisie: Option<usize>,
    depart: Option<Point>,
    pose: Option<usize>,
    points: [Option<Point>; 2],
    plan: Plan,
    densite_observation: Option<f64>,
    regle: Regle,
    tolerance: u8,
    choix: usize,
    calcul: Option<mpsc::Receiver<Result<Revue, Motif>>>,
    revue: Option<Revue>,
    incident: Option<Motif>,
    dialogue: Option<Dialogue<Fichier>>,
    message: String,
    demande: bool,
    date: String,
    destination: Destination,
    derniere_cible: Option<Cible>,
    pub cible_demandee: Option<Cible>,
    derniere: Option<DerniereZone>,
    bureau: bureau::Panneau,
    suivi: Suivi,
}
impl Atelier {
    pub fn nouveau(a: Source, c: &Partage) -> Self {
        let selection = entier(&a.image);
        let empreinte = empreinte_sha256(a.image.octets());
        let mut plan = Plan::default();
        plan.echelles[0] = echelle(&a.image);
        let suivi = Suivi::charger(c, &empreinte, selection);
        Self {
            a,
            b: None,
            generation: c.generation(),
            empreinte,
            page: Page::Epingles,
            vue: Image::Reference,
            tuiles: Default::default(),
            zoom: 1.,
            opacite: 0.5,
            selection,
            choisie: None,
            depart: None,
            pose: None,
            points: [None; 2],
            plan,
            densite_observation: None,
            regle: Regle::Geometrie,
            tolerance: 2,
            choix: 0,
            calcul: None,
            revue: None,
            incident: None,
            dialogue: None,
            message: String::new(),
            demande: false,
            date: String::new(),
            destination: Destination::GitLab,
            derniere_cible: None,
            cible_demandee: None,
            derniere: None,
            bureau: bureau::Panneau::nouveau(c),
            suivi,
        }
    }
    fn invalider(&mut self) {
        self.calcul = None;
        self.revue = None;
        self.incident = None;
        self.choix = 0;
        self.vue = Image::Reference;
        self.tuiles = Default::default();
        self.message = tr().recette.perime.into();
    }
    pub fn observer(&mut self, b: Source) {
        self.invalider();
        self.date = chrono::Local::now().to_rfc3339();
        self.derniere_cible = None;
        self.derniere = b.prise.clone();
        let densite = echelle(&b.image);
        // Une correction manuelle reste valable pour la même densité source.
        // Un changement de densité réelle impose un nouvel étalonnage.
        if self.densite_observation.is_some_and(|k| k != densite)
            || (self.densite_observation.is_none() && self.suivi.base.is_none())
        {
            self.plan.echelles[1] = densite;
        }
        self.densite_observation = Some(densite);
        self.b = Some(b);
        self.page = Page::Calage;
        self.message.clear();
    }
    fn demander(&mut self, ctx: &egui::Context, cible: Option<Cible>, reprendre: bool) {
        self.invalider();
        self.b = None;
        if !reprendre {
            self.derniere = None
        }
        self.demande = true;
        self.derniere_cible = cible.clone();
        self.cible_demandee = cible;
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    pub fn demande_de_prise(&mut self) -> Option<Reprise> {
        std::mem::take(&mut self.demande).then(|| Reprise {
            zone: self.derniere.clone(),
            taille: Some([self.a.image.largeur(), self.a.image.hauteur()]),
        })
    }
    pub fn recevoir(&mut self, r: Option<Result<Prise, String>>, c: &Partage, ctx: &egui::Context) {
        self.cible_demandee = None;
        match r.map(|p| {
            p.and_then(|p| {
                if p.prive || c.profils().confidentiel() {
                    Err(tr().recette.confidentiel.to_owned())
                } else {
                    p.comparer(c)
                }
            })
        }) {
            Some(Ok(b)) => {
                let cible = self.derniere_cible.take();
                self.observer(b);
                self.derniere_cible = cible;
                self.verifier(ctx)
            }
            Some(Err(e)) => {
                self.incident = Some(Motif::Reperes);
                self.message = e;
            }
            None => self.message = tr().recette.attente.into(),
        }
    }
    fn verifier(&mut self, ctx: &egui::Context) {
        if self.calcul.is_some() {
            return;
        }
        self.invalider();
        self.page = Page::Resultats;
        let Some(b) = &self.b else {
            self.message = tr().recette.attente.into();
            return;
        };
        let (a, b, plan) = (self.a.image.clone(), b.image.clone(), self.plan.clone());
        let (tx, rx) = mpsc::channel();
        self.calcul = Some(rx);
        let contexte = ctx.clone();
        let id = ctx.viewport_id();
        std::thread::spawn(move || {
            let _ = tx.send(verifier(&a, &b, &plan));
            contexte.request_repaint_of(id);
        });
    }
    fn suivre(&mut self, ctx: &egui::Context, c: &Partage) {
        if let Some(rx) = &self.calcul {
            match rx.try_recv() {
                Ok(Ok(revue)) => {
                    self.points = revue.bilan.reperes.map_or([None; 2], |ab| ab.map(Some));
                    self.choix = revue
                        .bilan
                        .mesures
                        .iter()
                        .position(|m| matches!(m.etat, Etat::Ecart | Etat::NonVerifie))
                        .unwrap_or(0);
                    if let Some(ab) = revue.bilan.reperes {
                        self.points = ab.map(Some);
                    }
                    self.revue = Some(revue);
                    self.calcul = None;
                    self.message.clear();
                    self.changer_vue(Image::Superposition);
                }
                Ok(Err(m)) => {
                    self.incident = Some(m);
                    self.calcul = None;
                    self.message = motif(m).into();
                    self.page = Page::Calage
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.calcul = None;
                    self.message = tr().recette.limite.into()
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100))
                }
            }
        }
        if let Some((action, Some(p))) = dialogues::suivre(&mut self.dialogue, ctx, Place::Fenetre)
        {
            match action {
                Fichier::Observation => match Source::fichier(&p, c) {
                    Ok(b) => self.observer(b),
                    Err(e) => {
                        self.invalider();
                        self.b = None;
                        self.message = e
                    }
                },
                Fichier::Preuves => {
                    self.message = match self.exporter(c, &p) {
                        Ok(d) => d.display().to_string(),
                        Err(e) => e,
                    }
                }
            }
        }
    }
    fn changer_vue(&mut self, v: Image) {
        self.vue = v;
        self.tuiles = Default::default()
    }
    fn calage(&mut self, ui: &mut egui::Ui) {
        let t = &tr().recette;
        let mut mode = match self.plan.calage {
            Calage::Automatique => 0,
            Calage::Reperes(_) => 1,
            Calage::Manuel(_) => 2,
        };
        for (i, nom) in t.calages.iter().enumerate() {
            if ui.selectable_value(&mut mode, i, *nom).changed() {
                self.pose = None;
                self.plan.calage = match mode {
                    0 => Calage::Automatique,
                    1 => {
                        self.pose = Some(0);
                        Calage::Reperes(self.points.map(|p| p.unwrap_or_default()))
                    }
                    _ => {
                        Calage::Manuel(self.revue.as_ref().map_or([0; 2], |r| r.bilan.translation))
                    }
                };
            }
        }
        match &mut self.plan.calage {
            Calage::Reperes(_) => {
                ui.label(t.placer);
                for i in 0..2 {
                    let nom = if i == 0 { "A" } else { "B" };
                    let p = self.points[i]
                        .map(|[x, y]| format!("{x}, {y}"))
                        .unwrap_or_else(|| "—".into());
                    if ui
                        .selectable_label(self.pose == Some(i), format!("{nom}   {p}"))
                        .clicked()
                    {
                        self.pose = Some(i);
                        self.changer_vue(Image::Reference)
                    }
                }
            }
            Calage::Manuel(d) => {
                ui.label(t.independant);
                ui.horizontal_wrapped(|ui| {
                    for (x, v) in crate::textes::AXES_RECETTE.into_iter().zip(d) {
                        ui.add(
                            egui::DragValue::new(v)
                                .prefix(x)
                                .range(-65536..=65536)
                                .suffix(" px"),
                        );
                    }
                });
            }
            _ => {
                ui.label(t.placer);
            }
        }
        ui.separator();
        ui.strong(t.densite);
        for (nom, k) in t.densites.iter().zip(&mut self.plan.echelles) {
            ui.horizontal_wrapped(|ui| {
                ui.label(*nom);
                ui.add(
                    egui::DragValue::new(k)
                        .fixed_decimals(2)
                        .speed(0.01)
                        .range(0.25..=8.)
                        .suffix("×")
                        .decimales(),
                );
            });
        }
        if let Some(r) = &self.revue {
            ui.label(format!("{}   {:?} px", t.translation, r.bilan.translation));
        }
    }
    /// La règle que « Mettre à jour » remplace : celle du même cadre, ou celle qu'on a
    /// choisie, tant que la sélection la recoupe encore. Deux règles ne se chevauchent pas :
    /// la même sélection ne pourrait pas en ajouter une autre.
    fn corrigee(&self) -> Option<usize> {
        let s = self.selection;
        let recoupe = |z: RectPx| {
            s.x < z.x + z.largeur
                && z.x < s.x + s.largeur
                && s.y < z.y + z.hauteur
                && z.y < s.y + s.hauteur
        };
        let zones = &self.plan.zones;
        let meme = zones.iter().position(|z| z.cadre == s);
        meme.or(self
            .choisie
            .filter(|&n| zones.get(n).is_some_and(|z| recoupe(z.cadre))))
    }
    fn zones(&mut self, ui: &mut egui::Ui) {
        let t = &tr().recette;
        ui.label(t.zone);
        self.coordonnees(ui);
        ui.horizontal_wrapped(|ui| {
            for r in Regle::TOUTES {
                ui.selectable_value(&mut self.regle, r, t.types[r as usize]);
            }
        });
        ui.label(t.aides[self.regle as usize]);
        if !matches!(
            self.regle,
            Regle::Ignoree | Regle::Confidentielle | Regle::Stricte
        ) {
            ui.add(egui::Slider::new(&mut self.tolerance, 0..=255).text(t.tolerance));
        }
        let meme = self.corrigee();
        if ui
            .button(if meme.is_some() {
                t.actualiser
            } else {
                t.ajouter
            })
            .clicked()
        {
            let zone = Zone {
                cadre: self.selection,
                regle: self.regle,
                tolerance: if self.regle == Regle::Stricte {
                    0
                } else {
                    self.tolerance
                },
            };
            let mut nouvelle = self.plan.clone();
            if let Some(n) = meme {
                nouvelle.zones[n] = zone;
            } else {
                nouvelle.zones.push(zone);
            }
            match verifier_plan(&nouvelle, entier(&self.a.image)) {
                Ok(()) => {
                    self.choisie = meme.or(Some(self.plan.zones.len()));
                    self.plan = nouvelle
                }
                Err(m) => self.message = motif(m).into(),
            }
        }
        ui.separator();
        ui.strong(t.regles);
        if self.plan.zones.is_empty() {
            ui.label(t.automatique);
        }
        let corrigee = self.corrigee();
        let mut supprimer = None;
        for (n, z) in self.plan.zones.iter().enumerate() {
            ui.push_id(n, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(
                            corrigee == Some(n),
                            format!("{} · {}", n + 1, t.types[z.regle as usize]),
                        )
                        .clicked()
                    {
                        self.selection = z.cadre;
                        self.choisie = Some(n);
                        self.regle = z.regle;
                        self.tolerance = z.tolerance
                    }
                    if ui.small_button(t.retirer).clicked() {
                        supprimer = Some(n)
                    }
                });
                ui.small(format!("{}  ±{}", cadre(z.cadre), z.tolerance));
            });
        }
        if let Some(n) = supprimer {
            self.plan.zones.remove(n);
            self.choisie = self
                .choisie
                .filter(|&c| c != n)
                .map(|c| if c > n { c - 1 } else { c });
        }
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        if c.profils().confidentiel() || c.generation() != self.generation {
            return false;
        }
        let ctx = ui.ctx().clone();
        self.suivre(&ctx, c);
        self.suivre_palette(&ctx);
        let t = &tr().recette;
        let mut ouvert = true;
        if !ctx.egui_wants_keyboard_input()
            && self.dialogue.is_none()
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            if self.pose.take().is_none() && self.depart.take().is_none() {
                return false;
            }
        }
        let avant = self.plan.clone();
        ui.visuals_mut().selection.stroke.color = apparence::jetons().sur_accent;
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr().commun.fermer).clicked() {
                ouvert = false
            }
            ui.heading(t.titre);
            for (p, nom) in [Page::Epingles, Page::Calage, Page::Zones, Page::Resultats]
                .into_iter()
                .zip(t.onglets)
            {
                if ui.selectable_value(&mut self.page, p, nom).changed() {
                    self.pose = None;
                    self.message.clear();
                    if p != Page::Resultats {
                        self.changer_vue(Image::Reference)
                    }
                }
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.ouvrir, self.dialogue.is_none()) {
                self.dialogue = Some(Dialogue::nouveau(
                    Demande::ouvrir(t.ouvrir, crate::textes::TYPES_RECETTE, &["png", "json"]),
                    Fichier::Observation,
                ))
            }
            if ui.button(t.prendre).clicked() {
                self.demander(&ctx, None, false)
            }
            if ui
                .add_enabled(
                    self.b.is_some() && self.calcul.is_none(),
                    egui::Button::new(t.verifier).fill(apparence::jetons().choisi),
                )
                .clicked()
            {
                self.verifier(&ctx)
            }
            if self.calcul.is_some() {
                ui.spinner();
                ui.label(t.calcul);
            }
            if self.b.is_some() {
                ui.separator();
                ui.small(t.derniere);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (v, nom) in [
                Image::Reference,
                Image::Observation,
                Image::Superposition,
                Image::Preuve,
            ]
            .into_iter()
            .zip(t.source)
            {
                if v != Image::Reference
                    && self.revue.is_none()
                    && (v != Image::Observation
                        || self.b.is_none()
                        || self
                            .plan
                            .zones
                            .iter()
                            .any(|z| z.regle == Regle::Confidentielle))
                {
                    continue;
                }
                if ui.selectable_label(self.vue == v, nom).clicked() {
                    self.changer_vue(v);
                    self.pose = None
                }
            }
            if self.vue == Image::Superposition {
                ui.add(egui::Slider::new(&mut self.opacite, 0.0..=1.0).show_value(false));
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=12.)
                    .logarithmic(true)
                    .suffix("×")
                    .decimales(),
            );
            if ui.small_button(t.plein).clicked() {
                self.zoom = 1.
            }
        });
        ui.separator();
        let h = (ui.available_height() - 54.).max(95.);
        let w = ui.available_width();
        let panneau = (w * 0.32).clamp(236., 356.).min(w * 0.55);
        let place = Vec2::new((w - panneau - 18.).max(70.), h);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.toile(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("recette", self.page as u8))
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 7.;
                            match self.page {
                                Page::Epingles => self.epingles(ui, c),
                                Page::Calage => self.calage(ui),
                                Page::Zones => self.zones(ui),
                                Page::Resultats => self.resultats(ui, c),
                            }
                        });
                },
            );
        });
        if avant != self.plan {
            self.invalider();
            ctx.request_repaint()
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if self.incident.is_some() {
                ui.strong(verdict(Etat::NonVerifie));
            } else if let Some(r) = &self.revue {
                ui.strong(verdict(r.bilan.etat));
            }
            if !self.message.is_empty() {
                ui.label(&self.message);
            } else {
                ui.label(&self.a.nom);
                if let Some(b) = &self.b {
                    ui.label("→");
                    ui.label(&b.nom);
                }
            }
        });
        ouvert
    }
}
