//! L'atelier conserve une scène en lecture seule. La maquette et ses
//! variantes ont leur historique propre et ne rejoignent jamais l'original.
mod edition;
mod fichiers;
mod reprise;
mod toile;
use crate::{
    apparence,
    appli::partage,
    comparaison::{Comparaison, Source},
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    formulaire::Decimales,
    langue::tr,
};
use ccraft_coeur::{
    Alignement, Couleur, Document, Graisse, ImageRvba, OrigineChargee, RectPx, SortieDeLImage,
    comparaison::{Calage, Regles},
    illustration,
    maquette::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use std::sync::{Arc, mpsc};
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vue {
    Observee,
    Proposee,
    Nouvelle,
}
#[derive(Clone, Copy)]
enum Demarche {
    Ouvrir,
    Sauver,
    Candidate,
    Exporter,
}
struct Candidat {
    zone: RectPx,
    texte: Option<String>,
}
struct Detection {
    objets: Vec<Candidat>,
    lecture: bool,
}
#[derive(Default)]
struct Toile {
    tuiles: Tuiles,
    debut: Option<(Pos2, Option<usize>, bool)>,
}
struct Apercu {
    dossier: Dossier,
    images: Vec<(ImageRvba, Tuiles)>,
    index: usize,
    largeur: f32,
    /// Le Markdown qui sortira. Celui d'un contrôle se corrige ici.
    texte: String,
}
pub struct Atelier {
    scene: Arc<Scene>,
    projet: Projet,
    relecture: Option<Box<crate::relecture::Atelier>>,
    active: usize,
    selection: Option<usize>,
    outil: Action,
    vue: Vue,
    zoom: f32,
    toile: Toile,
    prive: bool,
    modifie: bool,
    sortir: bool,
    message: Option<String>,
    refus: Option<Refus>,
    detecter: Option<mpsc::Receiver<Detection>>,
    candidats: Vec<Candidat>,
    dialogue: Option<Dialogue<(Demarche, u64)>>,
    apercu: Option<Apercu>,
    comparaison: Option<Comparaison>,
    nouvelle: Option<Arc<Scene>>,
    regles: Regles,
    reference: usize,
    reprise: Option<reprise::Reprise>,
    precedent: Option<(Arc<Scene>, Projet, usize)>,
    /// Le composant repéré sur lequel aligner ; sans lui, la première retouche.
    repere: Option<RectPx>,
    /// Les variantes qui étaient validées avant un changement de protection.
    a_revoir: Vec<u64>,
}
/// Le ticket s'écrit dans la langue de l'interface.
fn en() -> bool {
    crate::langue::courante() == crate::langue::Langue::Anglais
}
fn motif(e: Refus) -> &'static str {
    let t = &tr().maquette;
    match e {
        Refus::Fichier | Refus::Rendu => t.illisible,
        Refus::Source => t.autre,
        Refus::Protection | Refus::Selection => t.conflit,
        Refus::Fond => t.texture,
        Refus::Libelle => t.deborde,
        Refus::Collision => t.chevauche,
        Refus::Revision => t.alerte,
        Refus::AucunChangement => t.vide,
        Refus::Confidentiel => t.confidentiel,
    }
}
fn nom(a: Action) -> &'static str {
    let t = &tr().maquette;
    match a {
        Action::Effacer => t.gomme,
        Action::Deplacer => t.deplacer,
        Action::Dupliquer => t.copier,
        Action::Libelle => t.libelle,
        Action::Aspect => t.aspect,
    }
}
impl Atelier {
    pub fn nouveau(d: &Document, o: OrigineChargee, prive: bool) -> Result<Self, &'static str> {
        let scene = Arc::new(Scene::nouvelle(d, o).map_err(motif)?);
        Ok(Self {
            scene,
            projet: Projet::nouveau(d),
            relecture: None,
            active: 0,
            selection: None,
            outil: Action::Effacer,
            vue: Vue::Proposee,
            zoom: 1.,
            toile: Toile::default(),
            prive,
            modifie: false,
            sortir: false,
            message: None,
            refus: None,
            detecter: None,
            candidats: vec![],
            dialogue: None,
            apercu: None,
            comparaison: None,
            nouvelle: None,
            regles: Regles::default(),
            reference: 0,
            reprise: None,
            precedent: None,
            repere: None,
            a_revoir: vec![],
        })
    }
    fn variante(&self) -> &Variante {
        &self.projet.variantes[self.active]
    }
    fn etat(&self) -> &EtatPrive {
        self.variante().etat()
    }
    /// La variante était validée avant que la protection du document change, et ne l'est plus.
    fn a_revoir(&self, v: &Variante) -> bool {
        self.a_revoir.contains(&v.id) && v.etat().accord.is_none()
    }
    /// Ce qui se lit sous la toile : le refus du rendu, puis le dernier message ; sans rien à
    /// dire, le rappel.
    fn annonces(&self) -> Vec<(egui::Color32, &str)> {
        let (t, j) = (&tr().maquette, apparence::jetons());
        let refus = self.refus.map(motif);
        let mut v: Vec<_> = refus.map(|s| (j.erreur, s)).into_iter().collect();
        if let Some(s) = self.message.as_deref().filter(|s| refus != Some(s)) {
            v.push((j.texte, s))
        }
        if v.is_empty() {
            let rappel = if self.prive {
                t.confidentiel
            } else {
                t.avertir
            };
            v.push((j.texte_second, rappel))
        }
        v
    }
    fn invalider(&mut self) {
        self.toile = Toile::default();
        self.refus = None;
        self.message = None;
        self.selection = self.selection.filter(|&i| i < self.etat().operations.len());
    }
    fn modifier(&mut self, mut e: EtatPrive) {
        e.suivre(self.etat(), en());
        if *self.etat() != e {
            self.projet.variantes[self.active].modifier(e);
            self.modifie = true;
            self.vue = Vue::Proposee;
            self.invalider();
        }
    }
    fn essayer(&mut self, r: Resultat<()>) {
        if let Err(e) = r {
            self.message = Some(motif(e).into())
        }
    }
    fn detecter(&mut self, ui: &egui::Ui, c: &Partage) {
        let s = self.scene.clone();
        let langue = c.langue_du_texte();
        let ctx = ui.ctx().clone();
        let hote = ctx.viewport_id();
        let (tx, rx) = mpsc::channel();
        self.detecter = Some(rx);
        let _ = std::thread::Builder::new()
            .name("composants".into())
            .spawn(move || {
                let image = s.protegee();
                let lecture = crate::lecture::lire_les_mots(image, langue.as_deref());
                let ok = lecture.is_ok();
                let lignes = lecture.unwrap_or_default();
                let mut objets: Vec<_> =
                    illustration::propositions(s.document(), image, &lignes, &Default::default())
                        .into_iter()
                        .filter(|o| s.libre(o.cadre))
                        .map(|o| Candidat {
                            zone: o.cadre,
                            texte: None,
                        })
                        .collect();
                for l in &lignes {
                    let [x, y, w, h] = l.cadre;
                    let zone = RectPx {
                        x: s.zone().x.saturating_add(x.max(0.) as u32),
                        y: s.zone().y.saturating_add(y.max(0.) as u32),
                        largeur: w.ceil() as u32,
                        hauteur: h.ceil() as u32,
                    };
                    if s.libre(zone) && !Operation::texte_sensible(&l.texte) {
                        objets.push(Candidat {
                            zone,
                            texte: Some(l.texte.clone()),
                        });
                    }
                }
                objets.sort_by_key(|o| {
                    (
                        u64::from(o.zone.largeur) * u64::from(o.zone.hauteur),
                        o.texte.is_none(),
                    )
                });
                let _ = tx.send(Detection {
                    objets,
                    lecture: ok,
                });
                ctx.request_repaint_of(hote);
            });
    }
    fn entete(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().maquette;
        let mut ouvert = true;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            let ancien = self.active;
            egui::ComboBox::from_id_salt("variante")
                .selected_text(format!(
                    "{} {} · {}",
                    t.variante,
                    self.variante().id,
                    self.variante().nom.chars().take(24).collect::<String>()
                ))
                .width(176.)
                .show_ui(ui, |ui| {
                    for (i, v) in self.projet.variantes.iter().enumerate() {
                        let mut nom = format!("{} · {}", v.id, v.nom);
                        if self.a_revoir(v) {
                            nom.push_str(&format!(" · {}", t.a_revoir))
                        }
                        ui.selectable_value(&mut self.active, i, nom);
                    }
                });
            if self.a_revoir(self.variante()) {
                ui.colored_label(apparence::jetons().erreur, t.a_revoir);
            }
            if ui.button(t.creer).clicked()
                && let Ok(i) = self.projet.dupliquer(self.active)
            {
                self.reference = self.active;
                self.active = i;
                self.modifie = true;
            }
            if ancien != self.active {
                self.selection = None;
                self.invalider()
            }
            if ui.button(t.ouvrir).clicked() {
                self.demander(Demarche::Ouvrir, c)
            }
            if ui
                .add_enabled(!self.prive, egui::Button::new(t.enregistrer))
                .clicked()
            {
                self.demander(Demarche::Sauver, c)
            }
            if ui.button(t.quitter).clicked() {
                if self.modifie {
                    self.sortir = true
                } else {
                    ouvert = false
                }
            }
        });
        if self.sortir {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.abandonner).clicked() {
                    ouvert = false
                }
                if ui.button(t.annuler).clicked() {
                    self.sortir = false
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            for (vue, label) in [
                (Vue::Observee, t.observer),
                (Vue::Proposee, t.proposer),
                (Vue::Nouvelle, t.nouvelle),
            ] {
                if vue == Vue::Nouvelle && self.nouvelle.is_none() {
                    continue;
                }
                if ui.selectable_value(&mut self.vue, vue, label).changed() {
                    self.invalider()
                }
            }
            ui.separator();
            for a in [
                Action::Effacer,
                Action::Deplacer,
                Action::Dupliquer,
                Action::Libelle,
                Action::Aspect,
            ] {
                if ui.selectable_value(&mut self.outil, a, nom(a)).changed() {
                    self.selection = None;
                    self.vue = Vue::Proposee;
                    self.invalider()
                }
            }
            ui.separator();
            for (retour, label, actif) in [
                (true, t.avant, self.variante().position > 0),
                (
                    false,
                    t.apres,
                    self.variante().position + 1 < self.variante().historique.len(),
                ),
            ] {
                let raccourci = ui.input(|i| {
                    i.modifiers.command
                        && i.key_pressed(egui::Key::Z)
                        && i.modifiers.shift != retour
                });
                if (ui.add_enabled(actif, egui::Button::new(label)).clicked() || raccourci) && actif
                {
                    let v = &mut self.projet.variantes[self.active];
                    if retour {
                        v.annuler()
                    } else {
                        v.retablir()
                    }
                    self.invalider();
                    self.modifie = true;
                }
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=6.)
                    .logarithmic(true)
                    .suffix("×")
                    .decimales(),
            );
        });
        ouvert
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().maquette;
        let j = apparence::jetons();
        ui.visuals_mut().selection.stroke.color = j.sur_accent;
        self.prive |= c.profils().confidentiel();
        if let Some(a) = &mut self.relecture {
            if !a.afficher(ui, c) {
                self.relecture = None
            }
            return true;
        }
        self.suivre_dialogue(ui, c);
        if let Some(comp) = &mut self.comparaison {
            if !comp.afficher(ui, c) {
                self.comparaison = None
            }
            return true;
        }
        if self.reprise.is_some() {
            self.reprendre(ui);
            return true;
        }
        if self.apercu.is_some() {
            self.montrer_apercu(ui, c);
            return true;
        }
        if let Some(rx) = &self.detecter {
            match rx.try_recv() {
                Ok(d) => {
                    self.candidats = d.objets;
                    self.message = if !d.lecture {
                        Some(t.limite.into())
                    } else if self.candidats.is_empty() {
                        Some(t.aucun.into())
                    } else {
                        None
                    };
                    self.detecter = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.detecter = None;
                    self.message = Some(t.analyse_erreur.into())
                }
                _ => {}
            }
        }
        if !self.entete(ui, c) {
            return false;
        }
        ui.separator();
        let largeur = ui.available_width();
        // Sous la toile : un trait, les boutons, et ce qu'il y a à dire en entier.
        let police = egui::TextStyle::Body.resolve(ui.style());
        let dire: f32 = self
            .annonces()
            .into_iter()
            .map(|(couleur, texte)| {
                let lignes = ui
                    .painter()
                    .layout(texte.into(), police.clone(), couleur, largeur);
                lignes.size().y + ui.spacing().item_spacing.y
            })
            .sum();
        let hauteur = (ui.available_height() - 53. - dire).max(118.);
        let panneau = (largeur * 0.28).clamp(240., 330.);
        let place = Vec2::new((largeur - panneau - 16.).max(110.), hauteur);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.dessiner(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, hauteur),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("proprietes-maquette")
                        .max_height(hauteur)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.proprietes(ui, c);
                        });
                },
            );
        });
        ui.separator();
        let mut r = Ok(());
        ui.horizontal_wrapped(|ui| {
            let valide = self.etat().accord.is_some();
            if crate::composants::bouton_principal(
                ui,
                None,
                if valide { t.approuve } else { t.valider },
                !valide,
                None,
                None,
            )
            .clicked()
            {
                r = self.projet.valider(self.active, &self.scene);
                if r.is_ok() {
                    self.modifie = true;
                    self.message = None;
                }
            }
            if ui
                .add_enabled(valide && !self.prive, egui::Button::new(t.apercu))
                .clicked()
            {
                r = self.preparer(ui, Sortie::Ticket)
            }
            if ui
                .add_enabled(
                    valide && !self.prive,
                    egui::Button::new(tr().relecture.titre),
                )
                .clicked()
            {
                let mut vues = Vec::new();
                for v in &self.projet.variantes {
                    if v.etat().accord.is_none() {
                        continue;
                    }
                    match self.projet.produire(
                        v.id,
                        &self.scene,
                        Sortie::Rendu,
                        None,
                        &self.regles,
                        en(),
                    ) {
                        Ok(d) => vues.push((v.nom.clone(), d.fichiers[0].octets.clone())),
                        Err(e) => {
                            r = Err(e);
                            break;
                        }
                    }
                }
                if r.is_ok() {
                    self.relecture = Some(crate::relecture::Atelier::variantes(c, vues))
                }
            }
            if ui.button(t.suivi).clicked() {
                self.demander(Demarche::Candidate, c)
            }
            if self.nouvelle.is_some() {
                if ui
                    .add_enabled(valide && !self.prive, egui::Button::new(t.controle))
                    .clicked()
                {
                    r = self.preparer(ui, Sortie::Controle)
                }
                if ui.button(t.reprendre).clicked() {
                    r = self.preparer_reprise()
                }
            }
            if self.precedent.is_some() && ui.button(t.original).clicked() {
                self.revenir()
            }
        });
        self.essayer(r);
        for (couleur, texte) in self.annonces() {
            ui.colored_label(couleur, texte);
        }
        true
    }
}

#[cfg(test)]
mod tests;
