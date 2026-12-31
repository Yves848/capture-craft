//! Navigation, requêtes et aperçus. Les outils de classement s'appliquent
//! uniquement à la sélection visible, dans l'ordre choisi.
use super::*;
use crate::catalogue::{self, Bilan, Fichiers, Motif, Plan};
use ccraft_coeur::classement::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
mod actions;
#[cfg(test)]
pub(super) mod essais;
mod essais_suivi;
mod requete;
mod saisie;
mod suivi;
pub(super) use suivi::motif;
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum VueCatalogue {
    #[default]
    Grille,
    Liste,
    Chronologie,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outil {
    Rechercher,
    Classer,
    Similaires,
    Suivi,
    Nettoyer,
}
type Retour = Receiver<Result<egui::ColorImage, String>>;
struct Rapide {
    chemin: PathBuf,
    signature: Option<Signature>,
    lecture: Option<Retour>,
    texture: Option<egui::TextureHandle>,
    erreur: bool,
    reel: bool,
    ancienne: Option<Version>,
}
#[derive(Default)]
pub(super) struct Panneau {
    pub(super) vue: VueCatalogue,
    pub(super) taille: Option<f32>,
    pub(super) criteres: Criteres,
    pub(super) reconstruire: bool,
    pub(super) visuel: bool,
    pub(super) progression: Arc<AtomicUsize>,
    pub(super) partiels: usize,
    pub(super) premiere: Option<PathBuf>,
    pub(super) ancre: Option<PathBuf>,
    pub(super) positions: HashMap<PathBuf, usize>,
    pub(super) sections: Vec<(usize, usize)>,
    pub(super) couvertures: HashMap<String, usize>,
    calcul: Option<Receiver<(Vec<usize>, Box<Panneau>)>>,
    selection_attendue: Vec<PathBuf>,
    nb: usize,
    etats: [usize; 4],
    deplie: bool,
    outil: Option<Outil>,
    rapide: Option<Rapide>,
    nom: String,
    etiquettes: String,
    ancienne: String,
    nouvelle: String,
    modif: Modification,
    /// La modification qu'on vient d'appliquer aux captures choisies : elle n'attend plus rien.
    appliquee: Option<Modification>,
    /// Les saisies d'autres captures, pas encore appliquées.
    attente: Vec<saisie::Saisie>,
    /// La question de la fermeture est à l'écran, pour ces saisies.
    fermeture: Option<Vec<saisie::Saisie>>,
    identites: Vec<PathBuf>,
    ajouter: String,
    retirer: String,
    /// Le plan de chaque capture ; sans plan, le rang des règles qui se contredisent.
    plans: Vec<(PathBuf, Result<Plan, Vec<usize>>)>,
    bilans: Vec<(PathBuf, Option<Bilan>)>,
    messages: Vec<(String, bool)>,
    /// Le lien rompu dont le retrait attend sa confirmation.
    a_detacher: Option<Usage>,
    image: Option<(Option<String>, Aspect)>,
    /// Le fichier d'où vient `image`, quand ce n'est pas une capture de la bibliothèque.
    requete: Option<requete::Requete>,
    dialogue: Option<Dialogue<Option<Lien>>>,
    portee: Option<Vec<PathBuf>>,
    suggestion: Option<String>,
    volumes: Option<Receiver<BTreeMap<String, catalogue::Volume>>>,
    montants: BTreeMap<String, catalogue::Volume>,
    /// La règle à activer, combien de captures elle classe, combien elle bloque, et les règles
    /// qui la contredisent.
    simulation: Option<(Regle, usize, usize, BTreeSet<usize>)>,
    distances: HashMap<String, u32>,

    proposees: Vec<(PathBuf, Proximite)>,
    analyse: Option<Receiver<Vec<(PathBuf, Proximite)>>>,
    generation: u64,
    signatures: Vec<(PathBuf, Option<Signature>)>,
}
impl Panneau {
    pub(super) fn calcul_en_cours(&self) -> bool {
        self.calcul.is_some()
    }
    pub(super) fn lancer_filtre(
        &mut self,
        inv: Arc<Inventaire>,
        vue: Vue,
        texte: String,
        selection: Vec<PathBuf>,
        ctx: egui::Context,
        hote: egui::ViewportId,
    ) {
        if self.calcul.is_none() {
            self.selection_attendue = selection
        }
        let (tx, rx) = mpsc::channel();
        self.calcul = Some(rx);
        self.sections.clear();
        self.positions.clear();
        let mut p = Box::new(Panneau {
            criteres: self.criteres.clone(),
            image: self.image.clone(),
            deplie: self.deplie,
            ..Default::default()
        });
        std::thread::spawn(move || {
            let rangs = p.filtrer(&inv, &vue, &texte);
            p.indexer(&rangs, &inv);
            if tx.send((rangs, p)).is_ok() {
                ctx.request_repaint_of(hote);
            }
        });
    }
    pub(super) fn oublier_filtre(&mut self, selection: &mut Vec<PathBuf>) {
        if self.calcul.take().is_some() {
            *selection = std::mem::take(&mut self.selection_attendue);
        }
    }
    pub(super) fn recevoir_filtre(&mut self) -> Option<(Vec<usize>, Vec<PathBuf>)> {
        let (rangs, p) = match self.calcul.as_ref()?.try_recv() {
            Ok(v) => v,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                self.calcul = None;
                self.partiels = 1;
                return Some((vec![], vec![]));
            }
        };
        self.calcul = None;
        self.sections = p.sections;
        self.positions = p.positions;
        self.couvertures = p.couvertures;
        self.nb = p.nb;
        self.partiels = p.partiels;
        self.distances = p.distances;
        self.etats = p.etats;
        self.selection_attendue
            .retain(|v| self.positions.contains_key(v));
        Some((rangs, std::mem::take(&mut self.selection_attendue)))
    }
    pub(super) fn ouvrir_nettoyage(&mut self) {
        self.outil = Some(Outil::Nettoyer);
    }
    pub(super) fn filtree(&self) -> bool {
        self.criteres != Criteres::default() || self.image.is_some()
    }
    pub(super) fn filtrer(&mut self, inv: &Inventaire, vue: &Vue, texte: &str) -> Vec<usize> {
        let mut c = self.criteres.clone();
        c.texte = texte.into();
        let q = c.preparer();
        let mut resultats = Vec::new();
        self.partiels = 0;
        self.etats = [0; 4];
        self.distances.clear();
        let vide = Infos::default();
        for (i, f) in inv.captures.iter().enumerate() {
            if !vue.montre(f) {
                continue;
            }
            let s = inv.registre.fiches.get(&f.cle);
            let r = q.examiner(
                &f.nom,
                f.projet.as_deref().unwrap_or(""),
                &f.mois,
                &f.releve,
                s.map_or(&vide, |s| &s.infos),
                s.is_some_and(|s| {
                    s.revoir(&f.releve) || s.usages.iter().any(|u| !u.document.is_file())
                }),
            );
            if r.incomplet {
                self.partiels += 1;
                self.etats[match f.releve.texte {
                    Lecture::Attente => 0,
                    Lecture::Perimee => 1,
                    Lecture::Indisponible => 2,
                    _ => 3,
                }] += 1;
            }
            if !r.retenu {
                continue;
            }
            if let Some((id, a)) = &self.image {
                let Some(b) = &f.releve.aspect else {
                    self.partiels += 1;
                    continue;
                };
                if id
                    .as_ref()
                    .is_some_and(|id| inv.registre.exclusions.contains(&paire(id, &f.id)))
                {
                    continue;
                }
                self.distances.insert(f.id.clone(), a.distance(b));
            }
            resultats.push(i);
        }
        if self.image.is_some() {
            resultats.sort_by_key(|&i| self.distances[&inv.captures[i].id]);
        }
        self.nb = resultats.len();
        self.couvertures.clear();
        if !self.deplie && !inv.registre.piles.is_empty() {
            let ids: HashSet<_> = resultats.iter().map(|&i| &inv.captures[i].id).collect();
            let mut caches = HashSet::new();
            for pile in &inv.registre.piles {
                let mut membres = pile.iter().filter(|id| ids.contains(id));
                if let Some(c) = membres.next() {
                    let n = caches.len();
                    caches.extend(membres);
                    if caches.len() > n {
                        self.couvertures.insert(c.clone(), caches.len() - n + 1);
                    }
                }
            }
            resultats.retain(|&i| !caches.contains(&inv.captures[i].id));
        }
        resultats
    }
    pub(super) fn indexer(&mut self, rangs: &[usize], inv: &Inventaire) {
        self.sections.clear();
        self.positions.clear();
        for (n, &i) in rangs.iter().enumerate() {
            let f = &inv.captures[i];
            self.positions.insert(f.visible.clone(), n);
            if n == 0 || self.image.is_none() && inv.captures[rangs[n - 1]].mois != f.mois {
                self.sections.push((n, n + 1));
            } else if let Some(s) = self.sections.last_mut() {
                s.1 = n + 1;
            }
        }
    }
}
fn champ(ui: &mut egui::Ui, t: &str, v: &mut String) -> bool {
    ui.horizontal(|ui| {
        let labels = &tr().classement;
        let indice = if t == labels.du || t == labels.au {
            labels.date
        } else if t == labels.couleur {
            labels.exemple_couleur
        } else {
            ""
        };
        let largeur = ui.available_width();
        if largeur > 244. {
            ui.allocate_ui_with_layout(
                egui::vec2(112., 26.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(t);
                },
            );
        } else {
            ui.label(t);
        }
        ui.add(
            egui::TextEdit::singleline(v)
                .id_salt(("classement", t))
                .hint_text(indice)
                .desired_width(ui.available_width().max(42.)),
        )
        .changed()
    })
    .inner
}
fn etiquettes(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
fn bouton(ui: &mut egui::Ui, actif: bool, nom: &str) -> bool {
    let mut txt = egui::RichText::new(nom);
    if actif {
        txt = txt.strong().color(Color32::WHITE)
    }
    ui.add(egui::Button::new(txt).selected(actif)).clicked()
}
impl Gestionnaire {
    fn invalidation(&mut self) {
        self.filtre.1 = u64::MAX;
        self.filtrer();
        self.ctx.request_repaint();
    }
    fn modifier_registre(&mut self, act: impl FnOnce(&mut Registre)) {
        if self.configuration.profils().confidentiel()
            || self
                .inventaire
                .as_ref()
                .is_none_or(|i| i.registre_illisible)
        {
            self.signaler(tr().classement.endommage);
            return;
        }
        let racine = self.bibliotheque.racine();
        let ancien = self.inventaire.as_ref().map(|i| &i.registre);
        match catalogue::modifier(racine, |reg| {
            if Some(&*reg) != ancien {
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            act(reg);
            Ok(reg.clone())
        }) {
            Ok(reg) => {
                if let Some(i) = &mut self.inventaire {
                    Arc::make_mut(i).registre = reg
                }
                // Il était celui de cette fenêtre, et elle montre ce qu'elle vient d'écrire.
                if self.lecture.is_none() {
                    self.registre_a_jour();
                }
                self.invalidation();
            }
            Err(_) => {
                self.signaler(tr().classement.conflit);
                self.relire();
            }
        }
    }
    pub(super) fn outils_catalogue(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        let tiroir = self.forme == Forme::Tiroir;
        let prive = self.configuration.profils().confidentiel();
        self.suivre_classement();
        let avant = (self.classement.vue, self.classement.taille);
        let ancienne = self.classement.criteres.clone();
        let petit = ui.available_width() < 480.;
        egui::Panel::top(("navigation-catalogue", tiroir))
            .resizable(false)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let mut vues = |ui: &mut egui::Ui| {
                        for (v, nom) in [
                            (VueCatalogue::Grille, t.grille),
                            (VueCatalogue::Liste, t.liste),
                            (VueCatalogue::Chronologie, t.chrono),
                        ] {
                            if bouton(ui, v == self.classement.vue, nom) {
                                self.classement.vue = v;
                            }
                        }
                        let mut taille = self.classement.taille.unwrap_or(TUILE_MIN);
                        ui.spacing_mut().slider_width = if petit { 64. } else { 76. };
                        if ui
                            .add(egui::Slider::new(&mut taille, 120.0..=300.).show_value(false))
                            .on_hover_text(t.taille)
                            .changed()
                        {
                            self.classement.taille = Some(taille)
                        }
                    };
                    if petit {
                        ui.menu_button(t.consultation, &mut vues);
                    } else {
                        vues(ui);
                    }
                    let actif = self.classement.criteres.favoris;
                    if bouton(ui, actif, if petit { "★" } else { t.favoris }) {
                        self.classement.criteres.favoris = !actif
                    }
                    if bouton(
                        ui,
                        self.classement.outil == Some(Outil::Rechercher),
                        t.chercher,
                    ) {
                        self.onglet(Outil::Rechercher)
                    }
                    if !tiroir && !prive {
                        if bouton(
                            ui,
                            self.classement.outil == Some(Outil::Classer),
                            t.classement,
                        ) {
                            self.onglet(Outil::Classer)
                        }
                        ui.menu_button("•••", |ui| {
                            for (outil, label) in [
                                (Outil::Similaires, t.similaires),
                                (Outil::Suivi, t.suivi),
                                (Outil::Nettoyer, t.nettoyer),
                            ] {
                                if ui.button(label).clicked() {
                                    self.onglet(outil);
                                    ui.close();
                                }
                            }
                            if ui.button(tr().relecture.titre).clicked() {
                                self.faire(Geste::Relire);
                                ui.close();
                            }
                            if ui.button(tr().diffusion.titre).clicked() {
                                self.faire(Geste::Diffusion);
                                ui.close();
                            }
                            if ui.button(tr().exemple.titre).clicked() {
                                self.faire(Geste::Exemple);
                                ui.close();
                            }
                            if ui.button(tr().direct.titre).clicked() {
                                self.faire(Geste::Direct);
                                ui.close();
                            }
                            if ui.button(tr().instant.titre).clicked() {
                                self.faire(Geste::Instant);
                                ui.close();
                            }
                            if ui.button(t.reconstruire).clicked() {
                                self.classement.reconstruire = true;
                                self.relire();
                                ui.close();
                            }
                        });
                    }
                    if self.classement.filtree() && ui.button(t.restaurer).clicked() {
                        self.ouvrir_collection(Criteres::default());
                    }
                    if self.lecture.is_some() {
                        ui.spinner();
                        ui.weak(format!(
                            "{} %",
                            self.classement.progression.load(Ordering::Relaxed)
                        ));
                    }
                });
                if !tiroir {
                    ui.horizontal_wrapped(|ui| {
                        let nom = match &self.vue {
                            Vue::Toutes => t.toutes,
                            Vue::Projet(p) => p.as_deref().unwrap_or(t.sans),
                            Vue::Enregistrements => tr().enregistrement.nom,
                        };
                        ui.strong(format!("{} · {nom}", t.consultation));
                        ui.weak(format!(
                            "{} · {}",
                            t.destination,
                            self.configuration.projet().as_deref().unwrap_or(t.sans)
                        ));
                        if let Some(inv) = &self.inventaire
                            && !inv.registre.piles.is_empty()
                        {
                            ui.weak(format!(
                                "{} / {} {}",
                                self.filtre.2.len(),
                                self.classement.nb,
                                t.affiches
                            ));
                            if ui
                                .checkbox(&mut self.classement.deplie, t.deplier)
                                .changed()
                            {
                                self.invalidation()
                            }
                        }
                        if self.classement.partiels > 0 {
                            ui.label(format!("{} · {}", t.partiels, self.classement.partiels));
                        }
                        if !self.choisies.is_empty()
                            && ui
                                .small_button(t.apercu)
                                .on_hover_text(t.aide_rapide)
                                .clicked()
                        {
                            self.demarrer_rapide(None)
                        }
                    });
                }
                if self.classement.vue == VueCatalogue::Chronologie {
                    egui::ScrollArea::horizontal()
                        .id_salt("periodes")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(inv) = &self.inventaire {
                                    for &(de, a) in &self.classement.sections {
                                        let f = &inv.captures[self.filtre.2[de]];
                                        if ui.button(format!("{} · {}", f.mois, a - de)).clicked()
                                        {
                                            self.classement.ancre = Some(f.visible.clone())
                                        }
                                    }
                                }
                            });
                        });
                }
            });
        if avant != (self.classement.vue, self.classement.taille) {
            self.classement.ancre = self
                .en_evidence()
                .cloned()
                .or_else(|| self.classement.premiere.clone());
        }
        if let Some(o) = self.classement.outil
            && (!prive && !tiroir || o == Outil::Rechercher)
        {
            let mut dessiner = |ui: &mut egui::Ui| {
                egui::ScrollArea::vertical()
                    .id_salt("outils-catalogue")
                    .show(ui, |ui| {
                        ui.set_min_width((ui.available_width() - 4.).max(60.));
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("×").on_hover_text(t.retour).clicked() {
                                self.classement.outil = None
                            }
                            ui.strong(match o {
                                Outil::Rechercher => t.chercher,
                                Outil::Classer => t.classement,
                                Outil::Similaires => t.similaires,
                                Outil::Suivi => t.suivi,
                                Outil::Nettoyer => t.nettoyer,
                            });
                        });
                        ui.separator();
                        match o {
                            Outil::Rechercher => self.champs(ui, prive),
                            Outil::Classer => {
                                self.saisies_en_attente(ui);
                                self.actions(ui)
                            }
                            Outil::Similaires => self.piles(ui),
                            Outil::Suivi => self.suivi_capture(ui),
                            Outil::Nettoyer => self.nettoyage(ui),
                        }
                    });
            };
            if petit || tiroir {
                egui::Panel::top("petit-classement")
                    .exact_size((ui.available_height() * 0.50).max(64.))
                    .show(ui, &mut dessiner);
            } else {
                egui::Panel::right("catalogue")
                    .exact_size(286.)
                    .resizable(false)
                    .show(ui, dessiner);
            }
        }
        if ancienne != self.classement.criteres {
            self.invalidation()
        }
    }
    fn onglet(&mut self, o: Outil) {
        self.classement.outil = (self.classement.outil != Some(o)).then_some(o);
        if matches!(o, Outil::Similaires | Outil::Classer) && !self.classement.visuel {
            self.classement.visuel = true;
            self.relire();
        }
        if o == Outil::Nettoyer {
            self.mesurer_espace()
        }
    }
    fn ouvrir_collection(&mut self, mut c: Criteres) {
        self.recherche = std::mem::take(&mut c.texte);
        self.classement.etiquettes = c.etiquettes.join(", ");
        self.classement.image = None;
        self.classement.criteres = c;
        self.vue = Vue::Toutes;
        if !self.classement.criteres.couleur.is_empty() {
            self.relire()
        }
        self.invalidation();
    }
    fn critere_actuel(&self) -> Criteres {
        let mut c = self.classement.criteres.clone();
        c.texte = self.recherche.clone();
        if let Vue::Projet(p) = &self.vue {
            c.projet = Some(p.clone().unwrap_or_default());
        }
        c
    }
    fn champs(&mut self, ui: &mut egui::Ui, prive: bool) {
        let t = &tr().classement;
        let c = &mut self.classement.criteres;
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut c.favoris, t.favoris);
            ui.checkbox(&mut c.a_revoir, t.revoir);
        });
        champ(ui, t.du, &mut c.du);
        champ(ui, t.au, &mut c.au);
        champ(ui, t.application, &mut c.application);
        champ(ui, t.fenetre, &mut c.fenetre);
        ui.horizontal_wrapped(|ui| {
            ui.label(t.projet);
            egui::ComboBox::from_id_salt("projet-cherche")
                .selected_text(
                    c.projet
                        .as_deref()
                        .map_or(t.toutes, |s| if s.is_empty() { t.sans } else { s }),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut c.projet, None, t.toutes);
                    ui.selectable_value(&mut c.projet, Some(String::new()), t.sans);
                    if let Some(i) = &self.inventaire {
                        for p in &i.projets {
                            ui.selectable_value(&mut c.projet, Some(p.clone()), p);
                        }
                    }
                });
        });
        if champ(ui, t.etiquettes, &mut self.classement.etiquettes) {
            c.etiquettes = etiquettes(&self.classement.etiquettes);
        }
        for (label, v) in [(t.largeur, &mut c.largeur), (t.hauteur, &mut c.hauteur)] {
            ui.horizontal(|ui| {
                ui.label(label);
                let mut n = v.unwrap_or_default();
                if ui.add(egui::DragValue::new(&mut n)).changed() {
                    *v = (n > 0).then_some(n)
                }
                if ui.small_button("×").clicked() {
                    *v = None
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            for (v, s) in [
                (None, t.toutes),
                (Some(true), t.annotee),
                (Some(false), t.vierge),
            ] {
                if bouton(ui, c.annotee == v, s) {
                    c.annotee = v;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(t.annotation);
            let choisi = match c.annotation.as_str() {
                "" => t.tout_type,
                nom => suivi::nom_du_type(nom),
            };
            egui::ComboBox::from_id_salt("type-cherche")
                .selected_text(choisi.to_owned())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut c.annotation, String::new(), t.tout_type);
                    for nom in suivi::TYPES {
                        let texte = suivi::nom_du_type(nom);
                        ui.selectable_value(&mut c.annotation, nom.into(), texte);
                    }
                });
        });
        let couleur =
            champ(ui, t.couleur, &mut c.couleur) && c.couleur.trim_start_matches('#').len() == 6;
        ui.collapsing(t.champs, |ui| {
            ui.checkbox(&mut c.champs.identite, t.identite);
            ui.checkbox(&mut c.champs.ocr, t.ocr);
            ui.checkbox(&mut c.champs.annotations, t.textes);
            ui.checkbox(&mut c.champs.notes, t.notes);
        });
        if couleur || ui.small_button(t.analyser).clicked() {
            self.classement.visuel = true;
            self.relire();
        }
        for (label, n) in [t.attente, t.perime, t.indisponible, t.echec]
            .into_iter()
            .zip(self.classement.etats)
        {
            if n > 0 {
                ui.weak(format!("{label} · {n}"));
            }
        }
        if prive {
            return;
        }
        ui.separator();
        ui.strong(t.collections);
        champ(ui, t.nom, &mut self.classement.nom);
        let nom = self.classement.nom.trim().to_owned();
        if ui
            .add_enabled(!nom.is_empty(), egui::Button::new(t.enregistrer))
            .clicked()
        {
            let c = self.critere_actuel();
            self.modifier_registre(|r| {
                r.collections.insert(nom, c);
            });
        }
        let Some(i) = &self.inventaire else { return };
        let (collections, mut historique, recentes) = (
            i.registre.collections.clone(),
            i.registre.historique,
            i.registre.recentes.clone(),
        );
        for (n, c) in collections {
            ui.horizontal_wrapped(|ui| {
                if ui.button(&n).clicked() {
                    self.classement.nom = n.clone();
                    self.ouvrir_collection(c);
                }
                if ui.small_button("×").on_hover_text(t.effacer).clicked() {
                    self.modifier_registre(|r| {
                        r.collections.remove(&n);
                    });
                }
            });
        }
        if ui.checkbox(&mut historique, t.historique).changed() {
            self.modifier_registre(|r| r.historique = historique);
        }
        if historique {
            if ui.button(t.retenir).clicked() {
                let c = self.critere_actuel();
                self.modifier_registre(|r| r.retenir(&c));
            }
            for (n, c) in recentes.into_iter().enumerate() {
                if ui.button(format!("{} {}", t.recherche, n + 1)).clicked() {
                    self.ouvrir_collection(c)
                }
            }
        }
        if ui.small_button(t.effacer).clicked() {
            self.modifier_registre(|r| r.recentes.clear());
        }
    }
}
impl Gestionnaire {
    fn demarrer_rapide(&mut self, ancienne: Option<Version>) {
        let Some(f) = self.choisies.last().or_else(|| self.en_evidence()).cloned() else {
            return;
        };
        if !self.classement.positions.contains_key(&f) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = self.ctx.clone();
        let hote = self.hote;
        let r = self.bibliotheque.racine().to_path_buf();
        let signature = apercus::signature_protegee(&f);
        let reel = self.classement.rapide.as_ref().is_some_and(|p| p.reel);
        self.classement.rapide = Some(Rapide {
            chemin: f.clone(),
            signature,
            lecture: Some(rx),
            texture: None,
            erreur: false,
            reel,
            ancienne: ancienne.clone(),
        });
        std::thread::spawn(move || {
            let charger = || -> Result<egui::ColorImage, String> {
                let image = if let Some(v) = ancienne {
                    let lire = || -> std::io::Result<_> {
                        let fichiers = Fichiers::de(&r, &f)?;
                        let reg = catalogue::lire(&r)?;
                        let s = reg
                            .fiches
                            .get(&fichiers.cle)
                            .ok_or(std::io::ErrorKind::NotFound)?;
                        catalogue::image_version(&r, &fichiers, s, &v)
                    };
                    lire().map_err(|e| e.to_string())?
                } else {
                    apercus::protegee(&f)?
                };
                if apercus::signature_protegee(&f) != signature {
                    return Err(String::new());
                }
                Ok(egui::ColorImage::from_rgba_unmultiplied(
                    [image.largeur() as usize, image.hauteur() as usize],
                    image.octets(),
                ))
            };
            let _ = tx.send(charger());
            ctx.request_repaint_of(hote);
        });
    }
    pub(super) fn rapide(&mut self, ui: &mut egui::Ui) -> bool {
        let ctx = ui.ctx().clone();
        let t = &tr().classement;
        let touche = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if self.mode_operatoire.is_some() || self.classement.dialogue.is_some() {
            return false;
        }
        if self.classement.rapide.is_none() {
            if ctx.egui_wants_keyboard_input() || !touche(Key::Space) {
                return false;
            }
            if self.choisies.is_empty() {
                self.deplacer(0);
            }
            self.demarrer_rapide(None);
        } else if touche(Key::Escape) || touche(Key::Space) {
            self.classement.rapide = None;
            self.defiler_vers_la_choisie = true;
            ctx.request_repaint();
            return true;
        }
        let Some(p) = &self.classement.rapide else {
            return false;
        };
        if !self.classement.positions.contains_key(&p.chemin) {
            self.classement.rapide = None;
            return false;
        }
        if p.signature != apercus::signature_protegee(&p.chemin) {
            self.demarrer_rapide(p.ancienne.clone());
        }
        let mut pas = if touche(Key::ArrowLeft) || touche(Key::ArrowUp) {
            -1
        } else if touche(Key::ArrowRight) || touche(Key::ArrowDown) {
            1
        } else {
            0
        };
        let mut fermer = false;
        let mut favori = false;
        let Some(p) = &mut self.classement.rapide else {
            return false;
        };
        if let Some(rx) = &p.lecture {
            match rx.try_recv() {
                Ok(Ok(image)) => {
                    p.lecture = None;
                    p.texture =
                        Some(ctx.load_texture("rapide", image, egui::TextureOptions::LINEAR))
                }
                Ok(Err(_)) | Err(TryRecvError::Disconnected) => {
                    p.lecture = None;
                    p.erreur = true;
                }
                _ => {}
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(350));
        let reg = self.inventaire.as_ref().map(|i| &i.registre);
        let cle = catalogue::cle(self.bibliotheque.racine(), &p.chemin).unwrap_or_default();
        let actif = reg
            .and_then(|r| r.fiches.get(&cle))
            .is_some_and(|s| s.infos.favori);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                fermer = ui.button(t.retour).clicked();
                if ui.button("←").clicked() {
                    pas = -1
                }
                if ui.button("→").clicked() {
                    pas = 1
                }
                if ui.button(if p.reel { t.adapter } else { "1:1" }).clicked() {
                    p.reel = !p.reel
                }
                if !self.configuration.profils().confidentiel() {
                    favori = bouton(ui, actif, t.favori);
                }
                ui.strong(&cle);
            });
            ui.weak(t.aide_rapide);
            if let Some(tex) = &p.texture {
                let s = tex.size_vec2();
                let taille = ui.available_size();
                let zoom = if p.reel {
                    1. / ctx.pixels_per_point()
                } else {
                    (taille.x / s.x).min(taille.y / s.y)
                };
                egui::ScrollArea::both().id_salt(&cle).show(ui, |ui| {
                    ui.image((tex.id(), s * zoom));
                });
            } else if p.erreur {
                ui.label(t.protection);
            } else {
                ui.spinner();
            }
        });
        if favori {
            self.modifier_registre(|r| {
                let i = &mut r.suivi(&cle).infos;
                i.favori = !actif;
                i.manuel = true;
            });
        }
        if pas != 0 {
            self.deplacer(pas);
            self.demarrer_rapide(None);
        }
        if fermer {
            self.classement.rapide = None;
            self.defiler_vers_la_choisie = true;
            ctx.request_repaint();
        }
        true
    }
}
