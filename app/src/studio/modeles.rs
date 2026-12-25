//! Les modèles du projet, dans l'onglet Charte : les voir, les nommer, les classer, les
//! dupliquer, les modifier, et en tirer une composition neuve (ADR 0082).
use super::rangement::{Modele, Rayon, Refus};
use super::*;
use std::collections::BTreeMap;

/// La plus grande vignette, en points : elle laisse la place du nom dans le panneau étroit.
const VIGNETTE: [f32; 2] = [96., 72.];
const RELECTURE: Duration = Duration::from_millis(750);

fn refus(r: Refus) -> &'static str {
    let t = &tr().studio;
    match r {
        Refus::Prive => t.modele_prive,
        Refus::Bibliotheque => t.modele_bibliotheque,
        Refus::Projet => t.modele_projet,
        Refus::Nom => t.modele_nom,
        Refus::Pris => t.modele_pris,
        Refus::Change => t.modele_change,
        Refus::Occupe => t.modele_occupe,
        Refus::Disque => t.modele_disque,
    }
}
/// Ce que la fenêtre a lu du dossier, et quand.
struct Lecture {
    projet: String,
    modeles: Vec<Modele>,
    marques: Vec<(PathBuf, Option<crate::bibliotheque::Signature>)>,
    refus: Option<Refus>,
    date: Instant,
}
/// Le nom et la catégorie en cours de frappe.
struct Fiche {
    /// Le modèle à renommer ; `None` pour en ranger un nouveau.
    modele: Option<Modele>,
    nom: String,
    categorie: String,
}
/// Un geste qui remplace ou réécrit la composition ouverte. Il attend la passe suivante :
/// pendant l'affichage, il passerait pour une modification, et l'ancienne composition
/// entrerait dans l'historique de la nouvelle.
enum Geste {
    Utiliser(Modele),
    Modifier(Modele),
    Enregistrer,
}
#[derive(Default)]
pub(super) struct Modeles {
    lecture: Option<Lecture>,
    vignettes: BTreeMap<String, egui::TextureHandle>,
    fiche: Option<Fiche>,
    /// Le modèle qu'on modifie, et le projet où il est rangé.
    ouvert: Option<(String, Modele)>,
    geste: Option<Geste>,
    refus: Option<Refus>,
}
impl Modeles {
    /// La composition ouverte n'est plus un modèle.
    pub(super) fn refermer(&mut self) {
        self.ouvert = None;
        self.refus = None;
    }
}
/// La composition porte-t-elle un travail qu'un modèle ne garde pas ?
fn remplie(c: &Composition) -> bool {
    let blocs = c.pages.iter().flat_map(|p| &p.blocs).chain(&c.communs);
    let mut blocs = blocs.filter(|b| {
        let ecrit = |c: &Contenu| c.ressource.is_some() || !c.texte.is_empty();
        !b.adresse.is_empty() || b.contenus.iter().any(ecrit)
    });
    let mut reglages = c.variantes.iter().flat_map(|v| &v.corrections);
    !c.ressources.is_empty() || blocs.next().is_some() || reglages.next().is_some()
}
impl Atelier {
    fn rayon(&self) -> Result<Rayon, Refus> {
        Ok(Rayon {
            racine: self.bibliotheque.clone().ok_or(Refus::Bibliotheque)?,
            projet: self.projet.actuel.projet.clone(),
        })
    }
    /// Toute écriture passe par ici : le profil Confidentiel n'écrit rien, pas même un verrou.
    fn ecrire<T>(&self, geste: impl FnOnce(&Rayon) -> Result<T, Refus>) -> Result<T, Refus> {
        if self.prive {
            return Err(Refus::Prive);
        }
        geste(&self.rayon()?)
    }
    /// Relit le dossier quand le projet change, après une écriture, ou quand une autre
    /// fenêtre y a touché.
    fn relire_les_modeles(&mut self) {
        let projet = &self.projet.actuel.projet;
        if let Some(l) = self
            .modeles
            .lecture
            .as_mut()
            .filter(|l| l.projet == *projet)
        {
            if l.date.elapsed() < RELECTURE {
                return;
            }
            l.date = Instant::now();
        }
        let rayon = self.rayon();
        let marques = rayon.as_ref().map_err(|r| *r).and_then(Rayon::marques);
        let (marques, manque) = marques.map_or_else(|r| (vec![], Some(r)), |m| (m, None));
        if self
            .modeles
            .lecture
            .as_ref()
            .is_some_and(|l| l.projet == *projet && l.marques == marques && l.refus == manque)
        {
            return;
        }
        let modeles = rayon.and_then(|r| r.lire());
        self.modeles.lecture = Some(Lecture {
            projet: projet.clone(),
            marques,
            refus: modeles.as_ref().err().copied(),
            modeles: modeles.unwrap_or_default(),
            date: Instant::now(),
        });
        let lus = self.modeles.lecture.iter().flat_map(|l| &l.modeles);
        let lues: BTreeSet<_> = lus.map(|m| m.empreinte.clone()).collect();
        self.modeles.vignettes.retain(|e, _| lues.contains(e));
    }
    /// Remplace la composition ouverte, et tout ce qui la concernait.
    pub(super) fn installer(&mut self, projet: Projet, racine: PathBuf, fichier: Option<PathBuf>) {
        self.projet = projet;
        self.racine = racine;
        self.fichier = fichier;
        self.parentes = None;
        self.modeles.refermer();
        self.page = 0;
        self.format = 0;
        self.langue = 0;
        self.debut = None;
        self.selection.clear();
        self.actualiser();
        self.fermer = false;
        self.retenue = false;
        self.modifie = false;
        self.avis = None;
    }
    /// Le geste choisi à la passe précédente.
    pub(super) fn suivre_les_modeles(&mut self) {
        let Some(geste) = self.modeles.geste.take() else {
            return;
        };
        let (modele, modifier) = match geste {
            Geste::Utiliser(m) => (m, false),
            Geste::Modifier(m) => (m, true),
            Geste::Enregistrer => return self.reviser(),
        };
        let Some(c) = &modele.composition else { return };
        let nom = self.projet.actuel.projet.clone();
        self.installer(c.depuis_le_modele(&nom), PathBuf::new(), None);
        self.modeles.ouvert = modifier.then_some((nom, modele));
    }
    fn reviser(&mut self) {
        let Some((projet, m)) = &self.modeles.ouvert else {
            return;
        };
        let projet = projet.clone();
        match self.ecrire(|r| r.reviser(m, &self.projet.actuel)) {
            Ok(m) => {
                self.projet.actuel.revision_modele = m.revision();
                self.modeles.ouvert = Some((projet, m));
                self.modeles.refus = None;
                // Un texte d'essai n'est pas dans le modèle : fermer le perdrait sans le dire.
                self.modifie = remplie(&self.projet.actuel);
                self.fermer = false;
                self.avis = Some(tr().studio.ecrit);
            }
            Err(r) => self.modeles.refus = Some(r),
        }
        self.modeles.lecture = None;
    }
    fn texture(&mut self, ui: &egui::Ui, m: &Modele) -> Option<egui::TextureHandle> {
        if let Some(t) = self.modeles.vignettes.get(&m.empreinte) {
            return Some(t.clone());
        }
        // Un pixel de l'image par pixel de l'écran.
        let max = VIGNETTE.map(|v| (v * ui.ctx().pixels_per_point()).round() as u32);
        let image = m.composition.as_ref()?.vignette(max)?;
        let taille = [image.largeur() as usize, image.hauteur() as usize];
        let image = egui::ColorImage::from_rgba_unmultiplied(taille, image.octets());
        let options = egui::TextureOptions::LINEAR;
        let t = ui.ctx().load_texture("studio-modele", image, options);
        self.modeles
            .vignettes
            .insert(m.empreinte.clone(), t.clone());
        Some(t)
    }
    pub(super) fn modeles_ui(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        self.relire_les_modeles();
        ui.strong(t.modeles);
        if self.prive {
            ui.weak(t.modele_prive);
        }
        self.modele_ouvert(ui);
        let Some(l) = &self.modeles.lecture else {
            return;
        };
        let (modeles, manque) = (l.modeles.clone(), l.refus);
        if let Some(r) = manque {
            ui.label(refus(r));
        } else if modeles.is_empty() && self.modeles.fiche.is_none() {
            ui.weak(t.aucun_modele);
        }
        // Comme « Ouvrir » : rien ne remplace un travail non enregistré.
        let libre = !self.modifie || self.fermer;
        if !libre && !modeles.is_empty() {
            ui.weak(t.modele_en_attente);
        }
        let classes = modeles.iter().any(|m| m.categorie.is_some());
        let mut precedente = None;
        for m in &modeles {
            if classes && precedente != Some(&m.categorie) {
                ui.add_space(4.);
                ui.weak(m.categorie.as_deref().unwrap_or(t.sans_categorie));
            }
            precedente = Some(&m.categorie);
            ui.push_id(&m.chemin, |ui| self.ligne(ui, m, libre));
            // Sans cet écart, un bouton semble appartenir au modèle d'au-dessous.
            ui.add_space(8.);
        }
        if manque.is_none() {
            let nouvelle = self
                .modeles
                .fiche
                .as_ref()
                .is_some_and(|f| f.modele.is_none());
            if nouvelle {
                ui.weak(t.modele_sans_contenu);
                self.fiche(ui);
            } else if bouton(ui, t.modele_ranger, !self.prive) {
                self.modeles.refus = None;
                self.modeles.fiche = Some(Fiche {
                    modele: None,
                    nom: String::new(),
                    categorie: String::new(),
                });
            }
        }
        if let Some(r) = self.modeles.refus {
            ui.colored_label(apparence::jetons().erreur, refus(r));
        }
        ui.separator();
    }
    /// Le modèle ouvert pour être modifié, et ce qu'une autre fenêtre en a fait depuis.
    fn modele_ouvert(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let projet = &self.projet.actuel.projet;
        let Some((_, m)) = self.modeles.ouvert.as_ref().filter(|o| o.0 == *projet) else {
            return;
        };
        ui.label((t.modele_ouvert)(&m.nom, m.revision()));
        let lus = self.modeles.lecture.iter().flat_map(|l| &l.modeles);
        let mut lus = lus.filter(|l| l.chemin == m.chemin);
        if lus.next().is_none_or(|l| l.empreinte != m.empreinte) {
            ui.colored_label(apparence::jetons().erreur, t.modele_change);
        } else if bouton(
            ui,
            t.modele_enregistrer,
            !self.prive && m.differe(&self.projet.actuel),
        ) {
            self.modeles.geste = Some(Geste::Enregistrer);
            ui.ctx().request_repaint();
        }
        ui.add_space(4.);
    }
    fn ligne(&mut self, ui: &mut egui::Ui, m: &Modele, libre: bool) {
        let t = &tr().studio;
        let texture = self.texture(ui, m);
        ui.horizontal_top(|ui| {
            let (place, _) = ui.allocate_exact_size(VIGNETTE.into(), Sense::hover());
            if let Some(tex) = texture {
                let ppp = ui.ctx().pixels_per_point();
                let taille = tex.size_vec2() / ppp;
                let coin = (place.center() - taille / 2.) * ppp;
                let pixel = coin.round() / ppp;
                ui.painter().image(
                    tex.id(),
                    Rect::from_min_size(pixel, taille),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
            } else {
                let bord = ui.visuals().widgets.noninteractive.bg_stroke;
                ui.painter()
                    .rect_stroke(place, 4., bord, StrokeKind::Inside);
            }
            ui.vertical(|ui| {
                let nom = egui::RichText::new(&m.nom).strong();
                ui.add(egui::Label::new(nom).truncate())
                    .on_hover_text(&m.nom);
                if m.composition.is_none() {
                    ui.weak(t.modele_illisible);
                    return;
                }
                ui.weak((t.revision)(m.revision()));
                if bouton(ui, t.modele_utiliser, libre) {
                    self.modeles.geste = Some(Geste::Utiliser(m.clone()));
                    ui.ctx().request_repaint();
                }
            });
        });
        if m.composition.is_none() {
            return;
        }
        if let Some(f) = &self.modeles.fiche
            && f.modele.as_ref().is_some_and(|n| n.chemin == m.chemin)
        {
            self.fiche(ui);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.modele_modifier, libre && !self.prive) {
                self.modeles.geste = Some(Geste::Modifier(m.clone()));
                ui.ctx().request_repaint();
            }
            if bouton(ui, t.copier, !self.prive) {
                self.modeles.refus = self.ecrire(|r| r.dupliquer(m)).err();
                self.modeles.lecture = None;
                ui.ctx().request_repaint();
            }
            if bouton(ui, t.modele_classer, !self.prive) {
                self.modeles.refus = None;
                self.modeles.fiche = Some(Fiche {
                    modele: Some(m.clone()),
                    nom: m.nom.clone(),
                    categorie: m.categorie.clone().unwrap_or_default(),
                });
            }
        });
    }
    /// Le nom et la catégorie, pour ranger un modèle ou en renommer un.
    fn fiche(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let Some(mut f) = self.modeles.fiche.take() else {
            return;
        };
        for (libelle, v) in [(t.nom, &mut f.nom), (t.categorie, &mut f.categorie)] {
            ui.horizontal_wrapped(|ui| {
                ui.label(libelle);
                ui.add(
                    egui::TextEdit::singleline(v)
                        .id_salt(("modele", libelle))
                        .desired_width(152.),
                );
            });
        }
        let categorie = f.categorie.is_empty() || nom_rangeable(&f.categorie);
        let admis = nom_rangeable(&f.nom) && categorie;
        if !categorie || !f.nom.is_empty() && !admis {
            ui.weak(t.modele_nom);
        }
        let mut garder = true;
        ui.horizontal_wrapped(|ui| {
            let valider = if f.modele.is_some() {
                t.accepter
            } else {
                t.modele_ranger
            };
            if bouton(ui, valider, admis && !self.prive) {
                let fait = self.ecrire(|r| match &f.modele {
                    Some(m) => r.classer(m, &f.nom, &f.categorie).map(Some),
                    None => r
                        .ranger(&self.projet.actuel, &f.nom, &f.categorie)
                        .map(|()| None),
                });
                garder = fait.is_err();
                self.modeles.refus = fait.as_ref().err().copied();
                // Le modèle ouvert garde sa fiche sous son nouveau nom.
                if let (Ok(Some(n)), Some(m)) = (fait, &f.modele)
                    && let Some((_, o)) = &mut self.modeles.ouvert
                    && o.chemin == m.chemin
                {
                    *o = n;
                }
                self.modeles.lecture = None;
                ui.ctx().request_repaint();
            }
            if ui.button(t.modele_renoncer).clicked() {
                garder = false;
                self.modeles.refus = None;
            }
        });
        if garder {
            self.modeles.fiche = Some(f);
        }
    }
}
