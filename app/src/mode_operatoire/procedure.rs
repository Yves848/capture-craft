//! L'enregistreur n'emprunte ni le circuit des captures ordinaires, ni ses
//! destinations. Il ne voit que des points relatifs à des fenêtres choisies.
use super::*;
use crate::{
    actualisation::Prise,
    appli::partage,
    capture::ciblee::{self, Cible},
    modele::Reglages,
    styles::Styles,
};
use ccraft_coeur::{Annotation, ImageRvba, LigneLue, Outil, Point};
use std::sync::Arc;
use std::time::Duration;

type Repere = [f32; 2];
type Tuiles = Vec<(Rect, egui::TextureHandle)>;

#[derive(Clone)]
struct Geste {
    image: Arc<ImageRvba>,
    de: Repere,
    vers: Repere,
    serie: u64,
    legende: String,
    nom: Option<String>,
}

impl Geste {
    fn nouveau(image: Arc<ImageRvba>, de: Repere, vers: Repere, serie: u64) -> Self {
        let t = &tr().procedure;
        let mut g = Self {
            image,
            de,
            vers,
            serie,
            legende: String::new(),
            nom: None,
        };
        g.legende = if g.glissement() { t.glisser } else { t.clic }.into();
        g
    }

    fn pixels(&self, p: Repere) -> Point {
        Point::new(
            p[0] * self.image.largeur() as f32,
            p[1] * self.image.hauteur() as f32,
        )
    }

    fn glissement(&self) -> bool {
        let (a, b) = (self.pixels(self.de), self.pixels(self.vers));
        (a.x - b.x).hypot(a.y - b.y) > 5.
    }

    // Aucun texte arbitraire du bureau ne devient une consigne. Il faut une
    // seule commande reconnue, isolée sur sa ligne, puis l'accord de l'auteur.
    fn libelle(&self, lignes: &[LigneLue]) -> Option<String> {
        let p = self.pixels(self.de);
        let mut proches = lignes.iter().filter(|l| {
            let [x, y, w, h] = l.cadre;
            p.x >= x - 6. && p.x <= x + w + 6. && p.y >= y - 6. && p.y <= y + h + 6.
        });
        let nom = proches.next()?.texte.trim();
        (proches.next().is_none()
            && tr()
                .procedure
                .libelles
                .split('|')
                .any(|s| s == nom.to_lowercase()))
        .then(|| nom.to_owned())
    }
    fn annoter(&self, numero: u32, styles: &Styles) -> Result<Prise, String> {
        let mut p = Prise::image(&self.image)?;
        let n = styles.reglages_de(Outil::Numero, &Reglages::default());
        let f = styles.reglages_de(Outil::Fleche, &Reglages::default());
        let de = self.pixels(self.de);
        let vers = self.pixels(self.vers);
        let w = self.image.largeur() as f32;
        let h = self.image.hauteur() as f32;
        let echelle = (self.image.densite().map_or(1., |d| d.ppp() as f32 / 96.)).clamp(1., 3.);
        let taille = (n.taille_d_etape() * echelle)
            .min(w / 3.)
            .min(h / 3.)
            .max(1.);
        let marge = taille * 0.8;
        let centre = Point::new(
            (de.x
                + if de.x > w * 0.5 {
                    -taille * 2.
                } else {
                    taille * 2.
                })
            .clamp(marge.min(w / 2.), (w - marge).max(w / 2.)),
            (de.y
                + if de.y > h * 0.5 {
                    -taille * 1.6
                } else {
                    taille * 1.6
                })
            .clamp(marge.min(h / 2.), (h - marge).max(h / 2.)),
        );
        let mut trace = f.trait_();
        trace.epaisseur *= echelle;
        let (depart, fin) = if self.glissement() {
            (de, vers)
        } else {
            let dx = de.x - centre.x;
            let dy = de.y - centre.y;
            let k = (taille * 0.55 / dx.hypot(dy).max(1.)).min(0.35);
            (
                Point::new(centre.x + dx * k, centre.y + dy * k),
                Point::new(de.x - dx * k * 0.65, de.y - dy * k * 0.65),
            )
        };
        if (fin.x - depart.x).hypot(fin.y - depart.y) > 2. {
            p.document.annotations.push(Annotation::Fleche {
                de: depart,
                vers: fin,
                trace,
                milieu: None,
                double: false,
                profil: f.profil,
                ombre: f.ombre,
            });
        }
        p.document.annotations.push(Annotation::Etape {
            numero,
            centre,
            taille,
            forme: n.forme,
            couleur: n.couleur,
            ombre: n.ombre,
        });
        Ok(p)
    }
}

#[derive(Clone)]
struct Groupe {
    gestes: Vec<Geste>,
    image: usize,
    legende: String,
}
impl Groupe {
    fn de(g: Geste) -> Self {
        Self {
            legende: g.legende.clone(),
            gestes: vec![g],
            image: 0,
        }
    }
    fn choix(&self) -> &Geste {
        &self.gestes[self.image]
    }
    fn lier(&self, suite: &Self) -> bool {
        self.gestes.len() == 1
            && suite.gestes.len() == 1
            && self.choix().serie == suite.choix().serie
    }
    fn doublon(&self, suite: &Self) -> bool {
        let (a, b) = (self.choix(), suite.choix());
        self.lier(suite) && a.de == b.de && a.vers == b.vers && a.image == b.image
    }
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Choix,
    Active,
    Pause,
    Relecture,
}

struct EnCours {
    cible: Cible,
    de: Repere,
    arrivee: Option<Repere>,
    pixels: Receiver<Result<ImageRvba, String>>,
}
#[derive(Default)]
pub(super) struct Session {
    phase: Phase,
    fenetres: Vec<Cible>,
    permises: Vec<Cible>,
    dernier_id: Option<String>,
    serie: u64,
    presse: bool,
    en_cours: Option<EnCours>,
    groupes: Vec<Groupe>,
    retraits: Vec<(usize, Groupe)>,
    propositions: bool,
    manuelle: Option<Arc<ImageRvba>>,
    debut: Option<Repere>,
    vue: Option<(Arc<ImageRvba>, Tuiles)>,
    message: Option<String>,
    index: usize,
}

impl Session {
    fn interrompre(&mut self, phase: Phase) {
        // Fermer le récepteur invalide aussi une prise encore dans le système.
        self.en_cours = None;
        self.dernier_id = None;
        self.presse = true;
        self.phase = phase;
        self.serie += 1;
    }

    fn ajouter(&mut self, g: Geste) {
        self.index = self.groupes.len();
        self.groupes.push(Groupe::de(g));
    }
    fn retirer(&mut self, i: usize) {
        if i < self.groupes.len() {
            self.retraits.push((i, self.groupes.remove(i)));
            self.index = i.min(self.groupes.len().saturating_sub(1));
        }
    }
    fn restaurer(&mut self) {
        if let Some((i, g)) = self.retraits.pop() {
            self.index = i.min(self.groupes.len());
            self.groupes.insert(self.index, g);
        }
    }
    fn reunir(&mut self, i: usize) {
        if i + 1 >= self.groupes.len() || !self.groupes[i].lier(&self.groupes[i + 1]) {
            return;
        }
        let mut suite = self.groupes.remove(i + 1);
        let g = &mut self.groupes[i];
        g.gestes[0].legende = g.legende.clone();
        suite.gestes[0].legende = suite.legende.clone();
        g.gestes.append(&mut suite.gestes);
        g.legende = format!("{} {}", g.legende, suite.legende);
        g.image = 1;
    }
    fn separer(&mut self, i: usize) {
        if self.groupes[i].gestes.len() != 2 {
            return;
        }
        let mut groupe = self.groupes.remove(i);
        let originale = format!("{} {}", groupe.gestes[0].legende, groupe.gestes[1].legende);
        if originale != groupe.legende {
            groupe.gestes[groupe.image].legende = groupe.legende;
        }
        self.groupes
            .splice(i..i, groupe.gestes.into_iter().map(Groupe::de));
    }

    fn suivre(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.phase != Phase::Active {
            return Ok(());
        }
        let t = &tr().procedure;
        let (point, appui) = ciblee::pointeur().ok_or(t.indisponible)?;
        ctx.request_repaint_after(Duration::from_millis(20));
        if appui && !self.presse {
            if let Some((f, de)) = self
                .permises
                .iter()
                .find_map(|f| Some((f.clone(), f.relatif(point)?)))
            {
                if self.en_cours.is_some() {
                    return Err(t.hors_perimetre.into());
                }
                let memoire: usize = self
                    .groupes
                    .iter()
                    .flat_map(|g| &g.gestes)
                    .chain(self.retraits.iter().flat_map(|(_, g)| &g.gestes))
                    .map(|g| g.image.octets().len())
                    .sum();
                if memoire >= 512 * 1024 * 1024 {
                    return Err(t.memoire.into());
                }
                if self.dernier_id.as_ref() != Some(&f.id) {
                    self.serie += 1;
                    self.dernier_id = Some(f.id.clone());
                }
                let (tx, pixels) = mpsc::channel();
                let cible = f.clone();
                std::thread::Builder::new()
                    .spawn(move || {
                        let _ = tx.send(ciblee::prise(&f));
                    })
                    .map_err(|_| t.indisponible)?;
                self.en_cours = Some(EnCours {
                    cible,
                    de,
                    arrivee: None,
                    pixels,
                });
            } else {
                self.dernier_id = None;
            }
        }
        self.presse = appui;
        if let Some(e) = &mut self.en_cours {
            if !appui && e.arrivee.is_none() {
                e.arrivee = Some(e.cible.relatif(point).ok_or(t.hors_perimetre)?);
            }
            if let Some(vers) = e.arrivee {
                let image = match e.pixels.try_recv() {
                    Ok(r) => r?,
                    Err(TryRecvError::Disconnected) => return Err(t.indisponible.into()),
                    Err(TryRecvError::Empty) => return Ok(()),
                };
                let g = Geste::nouveau(Arc::new(image), e.de, vers, self.serie);
                self.en_cours = None;
                self.ajouter(g);
            }
        }
        Ok(())
    }
    fn convertir(&self, apres: usize, c: &Partage) -> Result<Vec<Etape>, String> {
        if c.profils().confidentiel() {
            return Err(tr().mode_operatoire.prive.into());
        }
        let profils = c.profils();
        let styles = profils
            .liste
            .get(profils.actif)
            .and_then(|p| p.styles.as_ref())
            .map(Styles::du_theme)
            .unwrap_or_default();
        self.groupes
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let numero = (apres + i + 1) as u32;
                let nom = format!("{} {numero}", tr().mode_operatoire.etape);
                let mut e = Etape::nouvelle(
                    versions::representation(Path::new(""), &nom, true, None),
                    nom,
                );
                e.variante = Some(g.choix().annoter(numero, &styles)?);
                e.legende = g.legende.clone();
                Ok(e)
            })
            .collect()
    }
}

#[derive(Default, PartialEq, Eq)]
enum Action {
    #[default]
    Attendre,
    Abandonner,
    Creer,
}

impl Session {
    fn compte(&self) -> String {
        let nombre: usize = self.groupes.iter().map(|g| g.gestes.len()).sum();
        format!(
            "{} · {nombre}    /    {}",
            tr().procedure.geste,
            (tr().mode_operatoire.nombre_d_etapes)(self.groupes.len())
        )
    }

    fn commandes(&mut self, ui: &mut egui::Ui) -> Action {
        let t = &tr().procedure;
        let mut action = Action::Attendre;
        let active = self.phase == Phase::Active;
        if ui.input(|i| i.viewport().close_requested() || i.viewport().minimized == Some(true)) {
            self.interrompre(Phase::Relecture);
            return action;
        }
        ui.heading(if active { t.actif } else { t.pause });
        ui.label(self.compte());
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if active { t.pause_action } else { t.reprendre })
                .clicked()
            {
                self.interrompre(if active { Phase::Pause } else { Phase::Active });
            }
            if ui.button(t.arret).clicked() {
                self.interrompre(Phase::Relecture)
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.groupes.is_empty(), egui::Button::new(t.retirer))
                .clicked()
            {
                self.retirer(self.groupes.len() - 1)
            }
            if ui
                .add_enabled(!self.retraits.is_empty(), egui::Button::new(t.restaurer))
                .clicked()
            {
                self.restaurer()
            }
            if ui.button(t.abandonner).clicked() {
                action = Action::Abandonner;
                self.interrompre(Phase::Relecture);
            }
        });
        ui.separator();
        ui.label(t.perimetre);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for f in &self.permises {
                ui.label(format!("{} · {}", f.application, f.titre));
            }
        });
        action
    }

    fn montrer(&mut self, ui: &mut egui::Ui, image: Arc<ImageRvba>, geste: Option<&Geste>) {
        if !self
            .vue
            .as_ref()
            .is_some_and(|(i, _)| Arc::ptr_eq(i, &image))
        {
            self.vue = Some((image.clone(), partage::charger(ui.ctx(), &image)));
        }
        let taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
        let zone = Vec2::new(
            ui.available_width(),
            (ui.ctx().content_rect().height() * 0.43).max(120.),
        );
        let k = (zone.x / taille.x).min(zone.y / taille.y);
        let (r, rep) = ui.allocate_exact_size(zone, Sense::click_and_drag());
        let cadre = Rect::from_center_size(r.center(), taille * k);
        let p = ui.painter().with_clip_rect(r);
        for (portion, texture) in &self.vue.as_ref().unwrap().1 {
            p.image(
                texture.id(),
                Rect::from_min_size(cadre.min + portion.min.to_vec2() * k, portion.size() * k),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let point = |pos: Pos2| {
            cadre.contains(pos).then(|| {
                [
                    (pos.x - cadre.min.x) / cadre.width(),
                    (pos.y - cadre.min.y) / cadre.height(),
                ]
            })
        };
        let place = |[x, y]: Repere| cadre.min + Vec2::new(x * cadre.width(), y * cadre.height());
        let dessiner = |de: Repere, vers: Repere| {
            let (a, b) = (place(de), place(vers));
            for (epaisseur, c) in [(5., Color32::WHITE), (2., Color32::from_rgb(206, 46, 57))] {
                p.circle_stroke(a, 9., Stroke::new(epaisseur, c));
                if a.distance(b) > 3. {
                    p.arrow(a, b - a, Stroke::new(epaisseur, c));
                }
            }
        };
        if let Some(g) = geste {
            dessiner(g.de, g.vers);
            return;
        }
        if rep.drag_started() {
            self.debut = ui.input(|i| i.pointer.press_origin()).and_then(point);
        }
        let fin = rep.interact_pointer_pos().and_then(point);
        if let (Some(a), Some(b)) = (self.debut, fin) {
            dessiner(a, b)
        }
        if rep.clicked() || rep.drag_stopped() {
            let debut = if rep.clicked() {
                fin
            } else {
                self.debut.take()
            };
            if let (Some(de), Some(vers)) = (debut, fin) {
                self.ajouter(Geste::nouveau(image, de, vers, self.serie));
                self.manuelle = None;
                self.message = None;
            }
        }
    }

    fn selection(&mut self, ui: &mut egui::Ui) {
        let t = &tr().procedure;
        ui.label(t.autorisation);
        if cfg!(target_os = "linux") {
            ui.label(t.sans_suivi);
        }
        if ui.button(t.choisir).clicked() {
            self.fenetres = ciblee::lister();
            self.permises.clear();
            self.message = self.fenetres.is_empty().then(|| t.indisponible.to_owned());
        }
        if !self.fenetres.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(164.)
                .id_salt("choix-fenetres")
                .show(ui, |ui| {
                    for f in &self.fenetres {
                        let mut choisie = self.permises.contains(f);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .checkbox(&mut choisie, format!("{} · {}", f.application, f.titre))
                                .changed()
                            {
                                if choisie {
                                    self.permises.push(f.clone())
                                } else {
                                    self.permises.retain(|a| a != f)
                                }
                            }
                            if choisie && ui.button(t.prendre).clicked() {
                                match ciblee::prise(f) {
                                    Ok(image) => {
                                        self.manuelle = Some(Arc::new(image));
                                        self.message = None;
                                        if self.dernier_id.as_ref() != Some(&f.id) {
                                            self.serie += 1;
                                            self.dernier_id = Some(f.id.clone());
                                        }
                                    }
                                    Err(e) => self.message = Some(e),
                                }
                            }
                        });
                    }
                });
            if !cfg!(target_os = "linux")
                && ui
                    .add_enabled(!self.permises.is_empty(), egui::Button::new(t.demarrer))
                    .clicked()
            {
                self.interrompre(Phase::Active);
                self.message = None;
            }
        }
    }

    fn relire(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().procedure;
        let m = &tr().mode_operatoire;
        ui.horizontal_wrapped(|ui| {
            ui.strong(self.compte());
            ui.checkbox(&mut self.propositions, t.groupes);
            if ui
                .add_enabled(!self.retraits.is_empty(), egui::Button::new(t.restaurer))
                .clicked()
            {
                self.restaurer()
            }
        });
        if self.groupes.is_empty() {
            return;
        }
        egui::ScrollArea::horizontal()
            .id_salt("numeros")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..self.groupes.len() {
                        ui.selectable_value(&mut self.index, i, format!("{}", i + 1));
                    }
                });
            });
        let i = self.index;
        let g = self.groupes[i].choix().clone();
        self.montrer(ui, g.image.clone(), Some(&g));
        ui.add(
            egui::TextEdit::singleline(&mut self.groupes[i].legende).desired_width(f32::INFINITY),
        );
        let suivant = self.groupes.get(i + 1);
        let lier = suivant.is_some_and(|b| self.groupes[i].lier(b));
        if self.propositions && lier {
            let b = suivant.unwrap();
            if self.groupes[i].doublon(b) {
                ui.label(t.meme_image);
            } else if g
                .nom
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case("format"))
                && b.choix().nom.is_some()
            {
                ui.label(t.menu);
            }
            ui.label(format!("{} · {}", i + 2, b.legende));
        }
        ui.horizontal_wrapped(|ui| {
            if self.groupes[i].gestes.len() > 1 {
                if ui.button(t.choisir_image).clicked() {
                    self.groupes[i].image = 1 - self.groupes[i].image;
                }
                if ui.button(t.separer).clicked() {
                    self.separer(i)
                }
            } else {
                if !g.glissement() && ui.button(t.proposer).clicked() {
                    let nom =
                        crate::lecture::lire_les_mots(&g.image, c.langue_du_texte().as_deref())
                            .ok()
                            .and_then(|l| g.libelle(&l));
                    self.message = nom.is_none().then(|| t.aucun.to_owned());
                    self.groupes[i].gestes[0].nom = nom;
                }
                if let Some(nom) = g.nom.as_deref() {
                    let texte = t.choix.replace("{}", nom);
                    if ui.button(&texte).clicked() {
                        self.groupes[i].legende = texte;
                    }
                }
                if lier && ui.button(t.grouper).clicked() {
                    self.reunir(i)
                }
            }
            if ui.add_enabled(i > 0, egui::Button::new(m.monter)).clicked() {
                self.groupes.swap(i, i - 1);
                self.index -= 1;
            }
            if ui
                .add_enabled(i + 1 < self.groupes.len(), egui::Button::new(m.descendre))
                .clicked()
            {
                self.groupes.swap(i, i + 1);
                self.index += 1;
            }
            if ui.button(m.retirer).clicked() {
                self.retirer(i);
            }
        });
    }

    fn panneau(&mut self, ui: &mut egui::Ui, inv: &Inventaire, c: &Partage) -> Action {
        let t = &tr().procedure;
        let mut action = Action::Attendre;
        ui.heading(t.titre);
        if let Some(e) = &self.message {
            ui.colored_label(apparence::jetons().erreur, e);
        }
        if let Some(image) = &self.manuelle {
            ui.label(t.cible);
            self.montrer(ui, image.clone(), None);
            if ui.button(tr().commun.annuler).clicked() {
                self.manuelle = None;
                self.debut = None;
            }
            return action;
        }
        if self.phase == Phase::Choix {
            self.selection(ui);
        } else if ui.button(t.choisir).clicked() {
            self.phase = Phase::Choix;
            self.permises.clear();
            self.fenetres.clear();
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(f) = revision::choix(ui, t.manuel, inv) {
                match crate::comparaison::Source::fichier(&f.visible, c) {
                    Ok(s) => {
                        self.manuelle = Some(s.image);
                        self.message = None;
                        self.phase = Phase::Relecture;
                        // La provenance de la bibliothèque reste locale au brouillon.
                        let source = f
                            .provenance
                            .and_then(|p| p.application)
                            .filter(|a| !a.is_empty())
                            .map(|a| format!("bibliotheque-{a}"));
                        if source.is_none() || self.dernier_id != source {
                            self.serie += 1;
                        }
                        self.dernier_id = source;
                    }
                    Err(e) => self.message = Some(e),
                }
            }
            if self.phase == Phase::Choix
                && !self.groupes.is_empty()
                && ui.button(t.terminer).clicked()
            {
                self.interrompre(Phase::Relecture)
            }
            if ui.button(t.abandonner).clicked() {
                action = Action::Abandonner;
            }
            if ui
                .add_enabled(!self.groupes.is_empty(), egui::Button::new(t.affecter))
                .clicked()
            {
                action = Action::Creer;
            }
        });
        ui.weak(t.protection);
        ui.separator();
        self.relire(ui, c);
        action
    }
}

impl Dialogue {
    pub(super) fn suivre_procedure(
        &mut self,
        ctx: &egui::Context,
        inv: &Inventaire,
        c: &Partage,
    ) -> bool {
        let Some(mut s) = self.atelier.procedure.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let mut action = Action::Attendre;
        if matches!(s.phase, Phase::Active | Phase::Pause) {
            action = ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("procedure-active"),
                egui::ViewportBuilder::default()
                    .with_title(tr().procedure.titre)
                    .with_always_on_top()
                    .with_inner_size([410., 236.])
                    .with_min_inner_size([328., 184.]),
                |ui, _| {
                    egui::CentralPanel::default()
                        .show(ui, |ui| s.commandes(ui))
                        .inner
                },
            );
            if let Err(e) = s.suivre(ctx) {
                s.interrompre(Phase::Relecture);
                s.message = Some(e);
            }
            if s.phase == Phase::Relecture {
                ctx.request_repaint();
            }
        } else {
            egui::Modal::new(Id::unique("prise-de-procedure")).show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 90.).clamp(310., 800.));
                let hauteur = (ctx.content_rect().height() - 76.).max(200.);
                let taille = if s.manuelle.is_some() || !s.groupes.is_empty() {
                    hauteur
                } else if !s.fenetres.is_empty() {
                    hauteur.min(520.)
                } else {
                    hauteur.min(300.)
                };
                ui.set_height(taille);
                egui::ScrollArea::vertical()
                    .id_salt((s.manuelle.is_some(), s.groupes.is_empty()))
                    .max_height(taille)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        action = s.panneau(ui, inv, c);
                    });
            });
        }
        match action {
            Action::Abandonner => {}
            Action::Creer => match s.convertir(self.etapes.len(), c) {
                Ok(etapes) => {
                    self.etapes.extend(etapes);
                    self.sauvegarder(ctx, c, false);
                }
                Err(e) => {
                    s.message = Some(e);
                    self.atelier.procedure = Some(s);
                }
            },
            Action::Attendre => self.atelier.procedure = Some(s),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clic(serie: u64) -> Geste {
        Geste::nouveau(
            Arc::new(ImageRvba::new(200, 100, vec![255; 80000]).unwrap()),
            [0.3, 0.6],
            [0.3, 0.6],
            serie,
        )
    }
    #[test]
    fn deux_images_identiques_ne_suppriment_rien_et_une_pause_separe() {
        let mut s = Session::default();
        for serie in [1, 1, 2] {
            s.ajouter(clic(serie));
        }
        assert!(s.groupes[0].doublon(&s.groupes[1]));
        s.groupes[0].legende = "Format".into();
        s.groupes[1].legende = "CSV".into();
        s.reunir(0);
        assert_eq!(s.groupes.len(), 2);
        assert_eq!(s.groupes[0].legende, "Format CSV");
        s.retirer(0);
        s.restaurer();
        s.separer(0);
        assert_eq!(s.groupes[1].legende, "CSV");
        s.reunir(1);
        assert_eq!(s.groupes.len(), 3);
        assert_eq!(s.groupes[0].legende, "Format");
    }
    #[test]
    fn le_libelle_est_une_commande_isolee_sans_valeur_de_champ() {
        let g = clic(1);
        let mut l = LigneLue {
            texte: "Format".into(),
            cadre: [53., 53., 41., 16.],
            mots: vec![],
        };
        assert_eq!(g.libelle(&[l.clone()]).as_deref(), Some("Format"));
        assert!(g.libelle(&[l.clone(), l.clone()]).is_none());
        for v in ["Format alice@example.org", "Nom", "1234", ""] {
            l.texte = v.into();
            assert!(g.libelle(&[l.clone()]).is_none());
        }
    }
    #[test]
    fn aucune_prise_en_pause_ni_apres_arret() {
        for phase in [Phase::Pause, Phase::Relecture] {
            let (tx, pixels) = mpsc::channel();
            let cible = Cible {
                id: "1".into(),
                pid: 1,
                application: String::new(),
                titre: String::new(),
                cadre: [0., 0., 100., 100.],
            };
            let mut s = Session {
                phase: Phase::Active,
                en_cours: Some(EnCours {
                    cible,
                    de: [0.5; 2],
                    arrivee: None,
                    pixels,
                }),
                ..Default::default()
            };
            s.interrompre(phase);
            assert!(tx.send(Ok((*clic(1).image).clone())).is_err());
            assert!(s.suivre(&egui::Context::default()).is_ok());
            assert!(s.groupes.is_empty());
        }
    }
    #[test]
    fn les_objets_du_glissement_restent_editables_dans_la_revision_privee() {
        let dir = std::env::temp_dir().join(versions::identifiant());
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut s = Session::default();
        let mut g = clic(1);
        g.vers = [0.8, 0.1];
        s.ajouter(g);
        let etapes = s.convertir(2, &c).unwrap();
        let d = Dialogue::new(etapes.clone());
        assert!(!d.version_prete());
        assert!(!dir.exists());
        let v =
            versions::sauver(&c, "g".into(), None, "Notice".into(), &etapes, None, false).unwrap();
        let info = &v.guide.etapes[0];
        assert!(!v.guide.valide());
        assert_eq!(info.source, Path::new(ccraft_coeur::guide::INTERNE));
        let p = v.dossier.join(&info.id).join("capture.json");
        let ouvert = crate::fichiers::ouvrir(&p).unwrap();
        assert!(
            matches!(ouvert.document.annotations[0],Annotation::Fleche{de,vers,..} if (de.x-60.).abs()<0.01 && vers.x==160.)
        );
        assert!(matches!(
            ouvert.document.annotations[1],
            Annotation::Etape { numero: 3, .. }
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}
