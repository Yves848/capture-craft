//! L’atelier est temporaire. Le projet privé, le lecteur et le compte rendu
//! ont chacun une destination explicite. Aucun original n’est conservé ici.
use crate::{
    composants::{annonce, bouton_principal},
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    langue::{Langue, courante, tr},
    mode_operatoire::Etape,
    selection::texture,
};
use ccraft_coeur::{
    Document, ImageRvba, OrigineChargee, SortieDeLImage, decoder_png, empreinte_sha256,
    relecture::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::{
    path::Path,
    sync::{Arc, mpsc},
};
#[path = "../../../commun/relecture.rs"]
mod disque;
mod tableau;
use tableau::{discussion, historique};
mod fichiers;
mod toile;
type Resultat<T> = Result<T, String>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Ouvrir,
    Sauver,
    Importer,
    Ajouter,
    Corriger,
    Lecteur,
    Rapport,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Onglet {
    #[default]
    Preparer,
    Retours,
    Sorties,
}
#[derive(Default)]
struct Recherche {
    rx: Option<mpsc::Receiver<(Vec<Zone>, bool)>>,
    resultats: Vec<Zone>,
    choisie: Option<Zone>,
    debut: Option<Pos2>,
}
#[derive(Default)]
struct Tableau {
    index: Option<usize>,
    auteur: String,
    priorite: usize,
    etat: usize,
    decision: usize,
    vue: usize,
    motif: String,
    signature: String,
    reponse: String,
    recherche: Recherche,
}
#[derive(Default)]
struct Interface {
    onglet: Onglet,
    vue: usize,
    zoom: bool,
    tableau: Tableau,
    textures: [Option<((usize, usize), egui::TextureHandle)>; 2],
    verifiees: Vec<bool>,
    discussions: bool,
    modifie: bool,
    fermer: bool,
    message: String,
    demande: Option<Action>,
    dialogue: Option<Dialogue<Action>>,
}
pub struct Atelier {
    generation: u64,
    ouverture: Option<mpsc::Receiver<Resultat<Dossier>>>,
    dossier: Option<Dossier>,
    etat: Interface,
}
fn erreur(e: Refus) -> String {
    let t = &tr().relecture;
    match e {
        Refus::Format => t.format,
        Refus::Limite => t.limite,
        Refus::Revision => t.revision,
        Refus::Collision => t.conflit,
        Refus::Cible => t.cible,
        Refus::Decision => t.requis,
        Refus::Destination => t.destination,
        Refus::Accord => t.confirme,
    }
    .into()
}
fn principal(ui: &mut egui::Ui, s: &str, ok: bool) -> bool {
    bouton_principal(ui, None, s, ok, None, None).clicked()
}
impl Atelier {
    fn lancer(
        c: &Partage,
        charger: impl FnOnce(&Partage) -> Resultat<Dossier> + Send + 'static,
    ) -> Box<Self> {
        let (tx, rx) = mpsc::channel();
        let generation = c.generation();
        let c = c.clone();
        std::thread::spawn(move || {
            let r = if c.profils().confidentiel() {
                Err(tr().instant.confidentiel.into())
            } else {
                charger(&c)
            };
            let _ = tx.send(r);
        });
        Box::new(Self {
            generation,
            ouverture: Some(rx),
            dossier: None,
            etat: Interface::default(),
        })
    }
    /// Quitter perdrait des retours, ou leurs réponses.
    pub fn a_perdre(&self) -> bool {
        self.etat.modifie
    }
    /// La question de quitter est à l'écran, à la place du reste.
    pub fn en_question(&self) -> bool {
        self.etat.fermer
    }
    pub fn demander_a_quitter(&mut self) {
        self.etat.fermer = true;
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().relecture;
        ui.visuals_mut().selection.stroke.color = crate::apparence::jetons().sur_accent;
        if c.profils().confidentiel() {
            return false;
        }
        if let Some(rx) = &self.ouverture {
            match rx.try_recv() {
                Ok(Ok(d)) => {
                    self.etat.verifiees = vec![false; d.vues.len()];
                    self.dossier = Some(d);
                    self.ouverture = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.spinner();
                    ui.label(t.lire);
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(100));
                    return !ui.button(t.retour).clicked();
                }
                autre => {
                    self.etat.message = if let Ok(Err(e)) = autre {
                        e
                    } else {
                        t.format.into()
                    };
                    self.ouverture = None
                }
            }
        }
        let Some(d) = &mut self.dossier else {
            ui.label(&self.etat.message);
            return !ui.button(t.retour).clicked();
        };
        let s = &mut self.etat;
        if s.fermer {
            ui.heading(t.confirmation);
            if ui.button(t.rester).clicked() {
                s.fermer = false
            }
            return !ui.button(t.quitter).clicked();
        }
        if let Some((a, Some(p))) = dialogues::suivre(&mut s.dialogue, ui.ctx(), Place::Fenetre) {
            s.message = match s.fichier(d, a, &p, c, self.generation) {
                Ok(m) => m,
                Err(e) => e,
            };
        }
        let mut retour = false;
        ui.add_enabled_ui(s.dialogue.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                retour = ui.button(t.retour).clicked();
                ui.heading(t.titre);
                ui.separator();
                for (onglet, label) in [
                    (Onglet::Preparer, t.preparer),
                    (Onglet::Retours, t.retours),
                    (Onglet::Sorties, t.sorties),
                ] {
                    if ui.selectable_value(&mut s.onglet, onglet, label).changed() {
                        s.message.clear();
                        s.zoom = false
                    }
                }
                ui.separator();
                s.bouton(ui, t.ouvrir, Action::Ouvrir);
                s.bouton(ui, t.sauver, Action::Sauver);
            });
            ui.separator();
            if self.generation != c.generation() {
                ui.label(t.generation);
            }
            annonce(ui, &s.message);
            if s.onglet == Onglet::Retours {
                s.filtres(ui, d)
            } else {
                s.navigation(ui, d)
            }
            ui.separator();
            let h = ui.available_height().max(120.);
            let w = ui.available_width();
            let droite = (w * 0.32).clamp(300., 425.);
            if w > 755. && h > 290. {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(w - droite - 22., h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| s.planche(ui, d, h),
                    );
                    ui.separator();
                    ui.allocate_ui_with_layout(
                        Vec2::new(droite, h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt(("panneau-relire", s.onglet as u8, s.vue, s.tableau.index))
                                .max_height(h)
                                .show(ui, |ui| {
                                    ui.set_width(droite - 22.);
                                    s.panneau(ui, d, c)
                                });
                        },
                    );
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("relecture")
                    .show(ui, |ui| {
                        s.planche(ui, d, 280.);
                        ui.separator();
                        s.panneau(ui, d, c)
                    });
            }
        });
        if let Some(a) = s.demande.take() {
            s.dialogue(a);
            ui.ctx().request_repaint()
        }
        if retour && s.modifie {
            s.fermer = true;
            return true;
        }
        !retour
    }
}
impl Interface {
    fn modifier(&mut self, d: &Dossier) {
        self.modifie = true;
        self.message.clear();
        self.verifiees = vec![false; d.vues.len()];
    }
    fn bouton(&mut self, ui: &mut egui::Ui, label: &str, a: Action) {
        if ui.button(label).clicked() {
            self.demande = Some(a)
        }
    }
    fn navigation(&mut self, ui: &mut egui::Ui, d: &Dossier) {
        let t = &tr().relecture;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.vue > 0, egui::Button::new("‹"))
                .clicked()
            {
                self.vue -= 1
            }
            ui.label(format!("{}/{}", self.vue + 1, d.vues.len()));
            if ui
                .add_enabled(self.vue + 1 < d.vues.len(), egui::Button::new("›"))
                .clicked()
            {
                self.vue += 1
            }
            ui.toggle_value(&mut self.zoom, "100 %");
            if self.onglet == Onglet::Preparer {
                self.bouton(ui, t.ajouter, Action::Ajouter);
                self.bouton(ui, t.corriger, Action::Corriger);
            } else {
                ui.strong(format!(
                    "{} / {}",
                    self.verifiees.iter().filter(|v| **v).count(),
                    d.vues.len()
                ));
                ui.label(t.confirme);
            }
        });
    }
    fn panneau(&mut self, ui: &mut egui::Ui, d: &mut Dossier, c: &Partage) {
        let t = &tr().relecture;
        if self.onglet == Onglet::Retours {
            self.retours(ui, d, c);
            return;
        }
        if self.onglet == Onglet::Preparer {
            ui.strong(t.dossier);
            let mut change = ui
                .add(egui::TextEdit::singleline(&mut d.titre).id_salt("titre-de-la-relecture"))
                .changed();
            ui.separator();
            ui.strong(t.nom);
            let v = &mut d.vues[self.vue];
            change |= ui
                .add(egui::TextEdit::singleline(&mut v.nom).id_salt("nom-de-la-vue"))
                .changed();
            ui.label(t.legende);
            change |= ui
                .add(
                    egui::TextEdit::multiline(&mut v.legende)
                        .id_salt("legende-de-la-vue")
                        .desired_rows(2),
                )
                .changed();
            if change {
                self.modifier(d)
            }
            if d.fils.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    let i = self.vue;
                    if ui.add_enabled(i > 0, egui::Button::new("↑")).clicked() {
                        d.vues.swap(i, i - 1);
                        self.vue -= 1;
                    }
                    if ui
                        .add_enabled(i + 1 < d.vues.len(), egui::Button::new("↓"))
                        .clicked()
                    {
                        d.vues.swap(i, i + 1);
                        self.vue += 1;
                    }
                    if self.vue != i {
                        self.modifier(d);
                        self.textures = [None, None]
                    }
                    if ui
                        .add_enabled(d.vues.len() > 1, egui::Button::new(t.retirer))
                        .clicked()
                    {
                        d.vues.remove(i);
                        self.vue = i.min(d.vues.len() - 1);
                        self.modifier(d);
                        self.textures = [None, None]
                    }
                });
            } else {
                ui.weak(t.choix);
            }
            ui.separator();
            for (i, v) in d.vues.iter().enumerate() {
                ui.selectable_value(
                    &mut self.vue,
                    i,
                    format!("{}. {} · V{}", i + 1, v.nom, v.images.len()),
                );
            }
            ui.separator();
            ui.weak(t.prive);
            ui.label(t.lecture);
        } else {
            let v = &d.vues[self.vue];
            ui.strong(&d.titre);
            ui.label(&v.nom);
            ui.label(&v.legende);
            if [&d.titre, &v.nom, &v.legende]
                .iter()
                .any(|a| !ccraft_coeur::exemples::relever(a).is_empty())
            {
                ui.colored_label(crate::apparence::jetons().erreur, t.alerte);
            }
            ui.separator();
            for f in d.fils.iter().filter(|f| f.initial.vue == self.vue) {
                discussion(ui, f);
                historique(ui, f);
                ui.separator();
            }
            ui.label(t.partage);
            if ui.checkbox(&mut self.discussions, t.fils).changed() {
                self.verifiees.fill(false)
            }
            if ui
                .checkbox(&mut self.verifiees[self.vue], t.controle)
                .changed()
                && self.verifiees[self.vue]
                && let Some(i) = self.verifiees.iter().position(|v| !*v)
            {
                self.vue = i;
            }
            let pret = self.verifiees.iter().all(|v| *v);
            if principal(ui, t.lecteur, pret) {
                self.demande = Some(Action::Lecteur)
            }
            if ui.add_enabled(pret, egui::Button::new(t.rapport)).clicked() {
                self.demande = Some(Action::Rapport)
            }
        }
    }
}

#[cfg(test)]
impl Atelier {
    pub fn changer_pour_l_essai(&mut self) {
        let d = self
            .dossier
            .as_ref()
            .unwrap_or_else(|| panic!("{}", self.etat.message));
        self.etat.modifier(d);
    }
    pub fn lu(&self) -> bool {
        self.dossier.is_some()
    }
}
#[cfg(test)]
mod tests;
