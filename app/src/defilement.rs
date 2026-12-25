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
use carte::{Carte, Desaccord};
use ccraft_coeur::{Horodatage, ImageRvba, Provenance, RectPx, defilement::*};
use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, Vec2};
pub use pages::{LectureDesPages, Pagination};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
/// Rien tant qu'elle continue ; à la fin, la prise à ouvrir, ou `None` si on l'abandonne.
type Reponse = Option<Option<Prise>>;
fn erreur(e: Incident) -> &'static str {
    let t = &tr().defilement;
    match e {
        Incident::AucunRepere => t.manque,
        Incident::Ambigu => t.doute,
        Incident::Modifie => t.change,
        Incident::Trou => t.trou,
        Incident::Budget => t.budget,
        Incident::Surface => t.image_pleine,
        Incident::Morceaux => t.trop_de_morceaux,
        Incident::PdfTropLourd => t.pdf_trop_lourd,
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
/// Ce qui reste avant une limite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marge {
    Libre,
    /// Moins d'un cinquième.
    Etroite,
    Passee,
}
fn marge(pris: u64, limite: u64) -> Marge {
    if pris > limite {
        Marge::Passee
    } else if pris * 5 >= limite * 4 {
        Marge::Etroite
    } else {
        Marge::Libre
    }
}
struct Travail {
    planche: Option<Planche>,
    image: Arc<ImageRvba>,
    resultat: Resultat<Raccord>,
    /// L'aperçu de la carte, avec les bandes ou sans.
    apercu: Option<(ImageRvba, bool)>,
    /// La vue attendait depuis un saut : elle se retente après chaque ajout.
    mise_de_cote: bool,
}
/// Un geste fait pendant une vue ou un raccord, qui ne peut rien avant leur fin.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Demande {
    Ouvrir,
    Reprendre,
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
    /// La dernière vue qui ne touchait rien, pendant le retour après un saut.
    ecartee: Option<Arc<ImageRvba>>,
    paire: Option<Arc<ImageRvba>>,
    incident: Option<Incident>,
    message: String,
    capture: Option<mpsc::Receiver<Result<ImageRvba, String>>>,
    calcul: Option<mpsc::Receiver<Travail>>,
    carte: Option<Carte>,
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
    /// La lecture des pages fermées : elle sert à les rouvrir.
    lecture: pages::Lecture,
    /// L'endroit cliqué sur la carte, en fraction de l'image, à montrer dès que la planche
    /// est là.
    vise: Option<Vec2>,
    detail: Option<(RectPx, egui::TextureHandle)>,
    desaccord: Option<Desaccord>,
    demande: Option<Demande>,
    /// La question est à l'écran : fermer pour cela perdrait l'assemblage.
    question: Option<Sortie>,
    /// Ce que l'accueil avait à dire pendant cette prise.
    relaye: String,
}
/// Ce qu'on demandait, et qui fermerait la capture défilante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sortie {
    /// La croix de son panneau.
    Repos,
    Accueil,
    Quitter,
}
impl Session {
    /// L'assemblage ne vit qu'ici : une vue suffit pour que fermer le perde.
    pub fn a_perdre(&self) -> bool {
        self.carte.is_some() || self.planche.is_some() || self.pages.is_some()
    }

    /// Vrai si ce qu'on demande perdrait l'assemblage : la prise se suspend, et la question se
    /// pose. La même demande, pendant que la question est à l'écran, y répond : on abandonne.
    pub fn retenir(&mut self, vers: Sortie) -> bool {
        if !self.a_perdre() || self.question == Some(vers) {
            return false;
        }
        self.suspendre();
        self.question = Some(vers);
        true
    }

    /// Ce qu'on demandait, tant que la question est à l'écran.
    pub fn vers(&self) -> Option<Sortie> {
        self.question
    }

    /// Un message de l'accueil : s'y montrer fermerait la prise. Vrai s'il se lit ici.
    pub fn relayer(&mut self, texte: String) -> bool {
        if !self.a_perdre() {
            return false;
        }
        self.relaye = texte;
        true
    }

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
            ecartee: None,
            paire: None,
            incident: None,
            message: String::new(),
            capture: None,
            calcul: None,
            carte: None,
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
            lecture: pages::Lecture::default(),
            vise: None,
            detail: None,
            desaccord: None,
            demande: None,
            question: None,
            relaye: String::new(),
        }
    }
    pub fn suspendre(&mut self) {
        self.demande = None;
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
                    let image = ciblee::prise_autour(&cible, zone)?;
                    let taille = [image.largeur(), image.hauteur()];
                    let r = zone_dans_l_image(zone, taille, cible.cadre)
                        .ok_or(tr().defilement.cible)?;
                    if u64::from(r.largeur) * u64::from(r.hauteur) > LIMITE_VUE {
                        return Err(tr().defilement.vue_trop_grande.into());
                    }
                    rogner(&image, r)
                };
                let _ = tx.send(prendre());
                ctx.request_repaint();
            });
    }
    fn joindre(&mut self, ctx: &egui::Context, image: Arc<ImageRvba>, mise_de_cote: bool) {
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
                let apercu = planche
                    .as_ref()
                    .map(|p| (p.apercu_de_la_carte(garder), garder));
                let _ = tx.send(Travail {
                    planche,
                    image,
                    resultat,
                    apercu,
                    mise_de_cote,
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
        // Revenir après un saut passe par des vues qui ne touchent rien : inutile de retenter
        // celle qu'on vient d'écarter.
        if self.ecartee.as_ref() == Some(&image) {
            self.paire = None;
            self.essais = 0;
            self.message = t.revenir.into();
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
                self.message = t.bouge.into()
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
        self.joindre(ctx, image, false)
    }
    /// Relève la carte de l'assemblage tel qu'il est.
    fn relever(&mut self, ctx: &egui::Context, apercu: Option<ImageRvba>) {
        self.carte = self.planche.as_ref().map(|p| {
            let apercu = apercu.unwrap_or_else(|| p.apercu_de_la_carte(self.garder));
            let conflit = self.desaccord.as_ref().map(|d| &d.conflit);
            Carte::de(ctx, p, self.garder, &apercu, conflit)
        });
    }
    /// Le détail à taille réelle de l'endroit visé, si la planche est là.
    fn montrer_le_detail(&mut self, ctx: &egui::Context) {
        let Some(p) = &self.planche else { return };
        let Some(point) = self.vise.take() else {
            return;
        };
        let [w, h] = p.dimensions(self.garder);
        let (largeur, hauteur) = (w.min(410), h.min(210));
        let debut = |f: f32, total: u32, n: u32| {
            ((f * total as f32) as u32)
                .saturating_sub(n / 2)
                .min(total - n)
        };
        let r = RectPx {
            x: debut(point.x, w, largeur),
            y: debut(point.y, h, hauteur),
            largeur,
            hauteur,
        };
        self.detail = p
            .region(r, self.garder)
            .ok()
            .map(|img| (r, miniature(ctx, &img)));
    }
    fn raccord(&mut self, ctx: &egui::Context, travail: Travail) {
        let t = &tr().defilement;
        let apercu = travail
            .apercu
            .and_then(|(a, garder)| (garder == self.garder).then_some(a));
        self.planche = travail.planche;
        let ancre = self.carte.as_ref().map(|c| c.ancre);
        // Le retour après un saut : la vue ne touche rien, on continue sans s'arrêter.
        let muette = matches!(
            travail.resultat,
            Err(Incident::AucunRepere | Incident::Ambigu)
        );
        if muette && self.actif && (travail.mise_de_cote || self.attente.is_some()) {
            if travail.mise_de_cote {
                self.attente = Some(travail.image);
                self.message = t.vue_de_cote.into();
            } else {
                self.ecartee = Some(travail.image);
                self.message = t.revenir.into();
            }
            self.montrer_le_detail(ctx);
            return;
        }
        match travail.resultat {
            Ok(r) => {
                self.derniere = Some(travail.image);
                self.ecartee = None;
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
                self.relever(ctx, apercu);
                if let Some(attente) = self.attente.take() {
                    self.joindre(ctx, attente, true);
                } else {
                    self.piloter = self.actif && self.automatique;
                }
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
                self.relever(ctx, apercu);
            }
        }
        // Un pixel acquis ne change plus : le détail reste juste tant que rien ne s'ajoute
        // au-dessus ni à gauche.
        if ancre != self.carte.as_ref().map(|c| c.ancre) {
            self.detail = None;
        }
        self.montrer_le_detail(ctx);
    }
    fn suivre(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.capture {
            match rx.try_recv() {
                Ok(r) => {
                    self.capture = None;
                    match r {
                        Ok(image) => self.recue(ctx, image),
                        Err(e) if self.actif => {
                            self.suspendre();
                            self.message = e;
                        }
                        // Partie avant la pause : son résultat ne compte plus.
                        Err(_) => {}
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
                    self.message = tr().defilement.perdue.into();
                    self.oublier();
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
    /// Repart de rien : l'assemblage est perdu ou annulé.
    fn oublier(&mut self) {
        self.planche = None;
        self.carte = None;
        self.derniere = None;
        self.detail = None;
        self.vise = None;
        self.decider();
    }
    /// Il n'y a plus de vue à vérifier.
    fn decider(&mut self) {
        self.attente = None;
        self.ecartee = None;
        self.vues = None;
        self.desaccord = None;
        self.incident = None;
    }
    /// Renonce à la vue refusée : la prise repart de ce qui est vérifié.
    fn garder_la_portion(&mut self, ctx: &egui::Context) {
        if let Some(p) = &self.planche {
            self.bandes = p.bandes()
        }
        self.decider();
        self.message.clear();
        self.relever(ctx, None);
    }
    /// S'en tient à la plus grande partie sans trou, ou revient à la prise entière.
    fn limiter(&mut self, ctx: &egui::Context, oui: bool) {
        if let Some(p) = &mut self.planche
            && p.limiter(oui)
        {
            self.detail = None;
            self.garder_la_portion(ctx);
        }
    }
    /// Retire la dernière vue acquise, et celle qui attendait. La seule vue d'une prise s'en
    /// va aussi : tout recommence.
    fn annuler(&mut self, ctx: &egui::Context) {
        self.question = None;
        let Some(p) = &mut self.planche else { return };
        self.message.clear();
        if p.vues().count() == 1 {
            self.oublier();
            return;
        }
        self.detail = None;
        p.annuler();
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
        self.decider();
        self.relever(ctx, None);
    }
    /// Pourquoi la prise ne s'ouvre pas encore dans l'éditeur.
    fn refus(&self) -> Option<&'static str> {
        let t = &tr().defilement;
        let Some(c) = &self.carte else {
            return Some(t.refus_vide);
        };
        if self.attente.is_some() || self.incident.is_some() {
            Some(t.refus_attente)
        } else if !c.entiere {
            Some(t.refus_trou)
        } else if marge(c.pixels(), LIMITE_IMAGE) == Marge::Passee {
            Some(t.image_pleine)
        } else {
            None
        }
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
    /// La fenêtre est transparente sous Linux, pour l'accueil : le panneau et ses pages
    /// peignent leur propre fond.
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> Reponse {
        egui::CentralPanel::default()
            .show(ui, |ui| self.panneau(ui, c))
            .inner
    }
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage) -> Reponse {
        let ctx = ui.ctx().clone();
        let t = &tr().defilement;
        self.prive |= c.profils().confidentiel();
        if !self.relaye.is_empty() {
            ui.strong(&self.relaye);
        }
        if self.question.is_some() {
            let mut posee = self.a_perdre();
            let (oui, non) = (tr().synthese.abandon, tr().direct.rester);
            if posee && crate::composants::question(ui, &mut posee, t.a_perdre, oui, non) {
                return Some(None);
            }
            if !posee {
                self.question = None;
                ctx.request_repaint();
            }
        }
        if let Some(pages) = &mut self.pages {
            if !pages.afficher(ui, c)
                && let Some((p, lecture)) = pages.recuperer()
            {
                self.planche = Some(p);
                self.lecture = lecture;
                self.pages = None;
                ctx.request_repaint();
            }
            return None;
        }
        let occupe = self.capture.is_some() || self.calcul.is_some();
        let demande = self.demande.take_if(|_| !occupe);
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
                .button(if self.carte.is_some() {
                    t.reprendre
                } else {
                    t.depart
                })
                .clicked()
            {
                if occupe {
                    self.demande = Some(Demande::Reprendre);
                } else {
                    self.demarrer(&ctx);
                }
            } else if demande == Some(Demande::Reprendre) {
                self.demarrer(&ctx);
            }
            fermer = ui.button(t.abandon).clicked();
        });
        if fermer {
            return Some(None);
        }
        let refus = self.refus();
        ui.horizontal_wrapped(|ui| {
            let bouton = crate::composants::bouton_principal(
                ui,
                None,
                t.terminer,
                refus.is_none(),
                None,
                refus,
            );
            terminer = bouton.clicked();
            if occupe {
                ui.spinner();
            }
            if self.calcul.is_some() {
                ui.weak(t.raccord_en_cours);
            }
            let annulable = self
                .planche
                .as_ref()
                .is_some_and(|p| p.vues().count() > 1 || self.incident.is_some());
            if !self.actif && !occupe && annulable && ui.button(t.annuler).clicked() {
                self.annuler(&ctx);
            }
        });
        if !self.actif && !occupe {
            self.sorties(ui, &ctx, c);
            if self.pages.is_some() {
                return None;
            }
        }
        if terminer && occupe {
            self.suspendre();
            self.demande = Some(Demande::Ouvrir);
        } else if refus.is_none() && (terminer || demande == Some(Demande::Ouvrir)) {
            self.suspendre();
            match self.terminer() {
                Ok(prise) => return Some(Some(prise)),
                Err(e) => self.message = e,
            }
        }
        self.suivre(&ctx);
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| self.suivi(ui, &ctx, occupe));
        None
    }
    /// Suit la fenêtre visée là où elle est maintenant, et la zone avec elle. Rend faux si ce
    /// n'est plus la même.
    fn retrouver(&mut self, pile: &[Cible]) -> bool {
        let Some(ici) = ciblee::suivre(&self.cible, pile) else {
            return false;
        };
        let [x, y, l, h] = self.cible.cadre;
        if ici.cadre[2..] != [l, h] {
            return false;
        }
        self.zone[0] += ici.cadre[0] - x;
        self.zone[1] += ici.cadre[1] - y;
        self.cible = ici;
        true
    }
    /// Lance la prise, ou la reprend.
    fn demarrer(&mut self, ctx: &egui::Context) {
        let pile = ciblee::lister();
        if !pile.is_empty() && !self.retrouver(&pile) {
            self.message = tr().defilement.autre_fenetre.into();
            return;
        }
        self.question = None;
        self.relaye.clear();
        // La prise continue sur l'assemblage entier.
        self.limiter(ctx, false);
        self.actif = true;
        self.debut = Instant::now();
        self.prochain = self.debut;
        self.immobile = 0;
        self.essais = 0;
        self.ecartee = None;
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
            self.joindre(ctx, a, false);
        }
    }
    /// À l'arrêt : s'en tenir à la partie complète, ou découper en pages.
    fn sorties(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, c: &Partage) {
        let t = &tr().defilement;
        let Some(carte) = &self.carte else { return };
        let (portion, limitee) = (carte.portion, carte.limitee);
        ui.horizontal_wrapped(|ui| {
            if let Some([l, h]) = portion
                && ui.button((t.garder_complete)(l, h)).clicked()
            {
                self.limiter(ctx, true);
            }
            if limitee && ui.button(t.tout_revoir).clicked() {
                self.limiter(ctx, false);
            }
            if self.attente.is_none()
                && self.incident.is_none()
                && self.planche.as_ref().is_some_and(Planche::complete)
                && ui.button(t.pages).clicked()
                && let Some(p) = self.planche.take()
            {
                let lecture = std::mem::take(&mut self.lecture);
                self.pages = Some(Pagination::planche(p, self.garder, c, self.prive, lecture));
                ctx.request_repaint();
            }
        });
    }
    /// Les limites de l'image et de la mémoire, dites avant d'être atteintes.
    fn limites(&self, ui: &mut egui::Ui) {
        let t = &tr().defilement;
        let Some(c) = &self.carte else { return };
        // Une prise sans trou remplit les deux du même pas : une phrase suffit alors. La
        // mémoire ne prend les devants qu'avec des vues éparses.
        match marge(c.pixels(), LIMITE_IMAGE) {
            Marge::Libre => {
                if marge(c.octets as u64, BUDGET as u64) != Marge::Libre
                    && self.incident != Some(Incident::Budget)
                {
                    ui.label(t.memoire_proche);
                }
            }
            Marge::Etroite => {
                ui.label(t.image_proche);
            }
            Marge::Passee => {
                ui.colored_label(apparence::jetons().erreur, t.image_pleine);
            }
        }
    }
    fn suivi(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, occupe: bool) {
        let t = &tr().defilement;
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
        self.limites(ui);
        if let Some(d) = &mut self.desaccord {
            d.afficher(ui);
        } else if let Some([a, b]) = &self.vues {
            ui.columns(2, |colonnes| {
                for (u, (nom, tex)) in colonnes.iter_mut().zip([(t.fiable, a), (t.conflit, b)]) {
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
                        self.joindre(ctx, image, false);
                    } else if let Some(img) = self.attente.take() {
                        self.joindre(ctx, img, false)
                    }
                }
                if ui.button(t.portion).clicked() {
                    self.garder_la_portion(ctx);
                }
            });
        }
        let une_vue = self.planche.as_ref().is_none_or(|p| p.vues().count() == 1);
        ui.add_enabled_ui(!self.actif && !occupe && une_vue, |ui| {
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
        });
        // Pendant un raccord, la planche est ailleurs : la carte suivra à son retour.
        if ui.checkbox(&mut self.garder, t.garder).changed() && self.planche.is_some() {
            self.detail = None;
            self.relever(ctx, None);
        }
        let Some(carte) = &mut self.carte else { return };
        let decimal = tr().commun.decimal;
        let [w, h] = carte.taille;
        ui.label((t.mesures)(
            w,
            h,
            &decimal(carte.pixels() as f32 / 1e6),
            &decimal(carte.octets as f32 / 1048576.),
        ));
        ui.strong(t.carte);
        if let Some(vise) = carte.dessiner(ui, self.attente.is_some()) {
            self.vise = Some(vise);
            self.montrer_le_detail(ctx);
        }
        if let Some((r, texture)) = &self.detail {
            ui.label(format!("1:1 · {}, {}", r.x, r.y));
            let taille = texture.size_vec2() / ctx.pixels_per_point();
            ui.add(egui::Image::new(texture).fit_to_exact_size(taille));
        }
    }
}

#[cfg(test)]
mod essais;
#[cfg(test)]
mod tests;

/// Une session et ce nombre de vues assemblées, pour les essais de la chaîne.
#[cfg(test)]
pub fn pour_l_essai(ctx: &egui::Context, vues: u32) -> Session {
    let mut s = tests::session();
    for i in 0..vues {
        tests::prendre(&mut s, ctx, &tests::vue(&tests::page(600), i * 60));
    }
    s
}
