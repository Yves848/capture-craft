//! Un seul repère (celui du fichier), même après rognage ou zoom.
//! Les traits deviennent des cotations uniquement sur demande.
mod couleurs;
mod essais;
mod regles;
mod toile;
use crate::{
    apparence,
    appli::partage,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    formulaire::{Decimales, a_la_virgule},
    langue::tr,
};
use ccraft_coeur::{
    Couleur, Document, OrigineChargee, RectPx, illustration, mesures::*, studio::projet_du_studio,
};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Onglet {
    Cotes,
    Couleurs,
    Contraste,
    Composants,
    Regles,
}
#[derive(Clone, Copy)]
enum Fichier {
    Ouvrir,
    Sauver,
    Candidat,
    Rapport,
}
struct Vue {
    doc: Document,
    photo: Observation,
    contexte: Contexte,
    /// La dernière zone lue : l'écran se repeint bien plus souvent qu'elle ne change.
    lue: Option<(RectPx, Option<Typographie>)>,
}
impl Vue {
    /// L'image regardée et son recadrage : ce que désignent les points d'un contrôle.
    fn capture(&self) -> (String, RectPx) {
        (self.doc.origine.sha256.clone(), self.photo.zone())
    }
}
/// Une revue de la session, et de quoi reconnaître la capture contrôlée. Son nom reste dans la
/// fenêtre : l'export n'écrit que la revue.
struct Passee {
    revue: Revue,
    capture: (String, RectPx),
    nom: String,
    heure: String,
}
struct Groupe {
    cadre: RectPx,
    exclu: bool,
}
pub struct Inspecteur {
    vue: Vue,
    depart: Option<Vue>,
    prive: bool,
    onglet: Onglet,
    zoom: f32,
    tuiles: Tuiles,
    selection: Cote,
    cotes: Vec<Cote>,
    active: Option<usize>,
    point: usize,
    accroche: bool,
    ambigu: bool,
    guides: [bool; 2],
    ajuster: bool,
    etalonnage: f64,
    couleurs: [Couleur; 2],
    cible: usize,
    echantillons: [Option<Echantillon>; 2],
    styles: [bool; 2],
    palette: Vec<Nuance>,
    gradient: Option<(RectPx, Degrade)>,
    vision: Vision,
    usage: Option<Usage>,
    fond: bool,
    taille: u32,
    groupe: Vec<Groupe>,
    suggestions: Vec<RectPx>,
    repere: Position,
    axe: usize,
    projet: Projet,
    brouillon: Option<(Option<usize>, Regle)>,
    historique: Vec<Passee>,
    revue: Option<usize>,
    dialogue: Option<Dialogue<Fichier>>,
    message: Option<&'static str>,
    modifie: bool,
    sortir: bool,
}
fn bouton(ui: &mut egui::Ui, texte: &str, permis: bool) -> bool {
    ui.add_enabled(permis, egui::Button::new(texte)).clicked()
}
fn nom_du_systeme(s: Systeme) -> &'static str {
    match s {
        Systeme::Macos => "macOS",
        Systeme::Windows => tr().mesures.windows,
        Systeme::Linux => tr().mesures.linux,
    }
}
fn systeme(ui: &mut egui::Ui, s: &mut Option<Systeme>) -> bool {
    let t = &tr().mesures;
    let avant = *s;
    ui.horizontal_wrapped(|ui| {
        ui.label(t.systeme);
        for v in [
            None,
            Some(Systeme::Macos),
            Some(Systeme::Windows),
            Some(Systeme::Linux),
        ] {
            ui.selectable_value(s, v, v.map_or("?", nom_du_systeme));
        }
    });
    avant != *s
}
fn editer(ui: &mut egui::Ui, p: &mut Position, z: RectPx) {
    ui.add(
        egui::DragValue::new(&mut p[0])
            .prefix("x ")
            .range(z.x..=z.x + z.largeur),
    );
    ui.add(
        egui::DragValue::new(&mut p[1])
            .prefix("y ")
            .range(z.y..=z.y + z.hauteur),
    );
}
/// Le vide entre deux composants, dans une direction. `None` s'ils se recouvrent dans cette
/// direction : côte à côte, ils n'ont pas d'espacement en hauteur.
fn vide(a: RectPx, b: RectPx, en_hauteur: bool) -> Option<u32> {
    let bornes = |z: RectPx| match en_hauteur {
        true => (z.y, z.y + z.hauteur),
        false => (z.x, z.x + z.largeur),
    };
    let (a, b) = (bornes(a), bornes(b));
    b.0.checked_sub(a.1).or_else(|| a.0.checked_sub(b.1))
}
/// Une cote telle qu'elle se lit et se copie : sa mesure à la virgule de l'interface, son libellé
/// comme il a été tapé.
fn lue(c: &Cote) -> String {
    let mesure = a_la_virgule(c.mesure());
    if c.libelle.is_empty() {
        mesure
    } else {
        format!("{} · {mesure}", c.libelle)
    }
}
fn cote_initiale(z: RectPx) -> Cote {
    let a = [z.x + z.largeur / 4, z.y + z.hauteur / 2];
    Cote {
        a,
        b: [z.x + z.largeur - z.largeur / 4, a[1]],
        c: [a[0], z.y + z.hauteur / 4],
        axe: Axe::Horizontal,
        echelle: None,
        libelle: String::new(),
    }
}
impl Inspecteur {
    /// Quitter perdrait des cotes ou des règles.
    pub fn a_perdre(&self) -> bool {
        self.modifie || self.cotes != self.vue.doc.cotes
    }
    /// La question de quitter est à l'écran.
    pub fn en_question(&self) -> bool {
        self.sortir
    }
    pub fn demander_a_quitter(&mut self) {
        self.sortir = true;
    }
    #[cfg(test)]
    pub fn changer_pour_l_essai(&mut self) {
        self.cotes.push(self.selection.clone());
    }
    pub fn nouveau(
        d: &Document,
        o: &OrigineChargee,
        prive: bool,
        c: &Partage,
        direct: bool,
    ) -> Option<Self> {
        let photo = Observation::nouvelle(d, o).ok()?;
        let z = photo.zone();
        let systeme = direct.then_some(if cfg!(target_os = "macos") {
            Systeme::Macos
        } else if cfg!(target_os = "windows") {
            Systeme::Windows
        } else {
            Systeme::Linux
        });
        let echelle = systeme.and_then(|s| s.facteur(photo.image().densite()?));
        let mut selection = cote_initiale(z);
        for rang in [4, 2, 6, 1, 7, 3, 5] {
            let y = z.y + z.hauteur / 8 * rang;
            selection.a[1] = y;
            selection.b[1] = y;
            if photo.visible(rectangle(selection.a, selection.b)) {
                break;
            }
        }
        // Le même nom que dans le Studio : deux projets accentués ne se confondent pas.
        let projet = c
            .projet()
            .map_or_else(|| "local".into(), |n| projet_du_studio(&n));
        Some(Self {
            vue: Vue {
                doc: d.clone(),
                photo,
                contexte: Contexte {
                    systeme,
                    echelle,
                    ..Default::default()
                },
                lue: None,
            },
            depart: None,
            prive,
            onglet: Onglet::Cotes,
            zoom: 1.,
            tuiles: vec![],
            selection,
            cotes: d.cotes.clone(),
            active: None,
            point: 1,
            accroche: true,
            ambigu: false,
            guides: [false; 2],
            ajuster: false,
            etalonnage: echelle.unwrap_or(1.),
            couleurs: [
                Couleur::opaque(118, 118, 118),
                Couleur::opaque(255, 255, 255),
            ],
            cible: 0,
            echantillons: [None, None],
            styles: [true, true],
            palette: vec![],
            gradient: None,
            vision: Vision::Original,
            usage: None,
            fond: false,
            taille: 1,
            groupe: vec![],
            suggestions: vec![],
            repere: [z.x, z.y],
            axe: 0,
            projet: Projet::nouveau(projet),
            brouillon: None,
            historique: vec![],
            revue: None,
            dialogue: None,
            message: None,
            modifie: false,
            sortir: false,
        })
    }
    fn zone(&self) -> RectPx {
        rectangle(self.selection.a, self.selection.b)
    }
    fn choisir(&mut self, z: RectPx) {
        self.selection.a = [z.x, z.y];
        self.selection.b = [z.x + z.largeur, z.y + z.hauteur];
        self.selection.axe = Axe::Zone;
        self.active = None;
    }
    fn densite(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        let contexte = &mut self.vue.contexte;
        if systeme(ui, &mut contexte.systeme) {
            contexte.echelle = contexte
                .systeme
                .and_then(|s| s.facteur(self.vue.photo.image().densite()?));
            self.etalonnage = contexte.echelle.unwrap_or(1.);
            self.selection.echelle = None;
        }
        if let Some(k) = contexte.echelle {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!(
                    "{}  {}×",
                    t.densite,
                    a_la_virgule(format_args!("{k:.3}"))
                ));
                let mut logique = self.selection.echelle.is_some();
                if ui.checkbox(&mut logique, t.logique).changed() {
                    self.selection.echelle = logique.then_some(k);
                }
            });
        } else {
            ui.weak(t.inconnu);
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.etalonnage)
                    .speed(0.01)
                    .range(0.01..=100.)
                    .suffix("×")
                    .decimales(),
            );
            if ui.button(t.etalonnage).clicked() {
                contexte.echelle = Some(self.etalonnage);
                self.selection.echelle = contexte.echelle;
            }
        });
    }
    fn points(&mut self, ui: &mut egui::Ui) {
        let z = self.vue.photo.zone();
        let t = &tr().mesures;
        let angle = self.selection.axe == Axe::Angle;
        if angle {
            ui.weak(t.angle_indice);
        } else if self.point == 2 {
            self.point = 1;
        }
        for (i, p) in [
            &mut self.selection.a,
            &mut self.selection.b,
            &mut self.selection.c,
        ]
        .into_iter()
        .enumerate()
        .take(if angle { 3 } else { 2 })
        {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.point, i, ["A", "B", "C"][i]);
                editer(ui, p, z);
            });
        }
        ui.checkbox(&mut self.accroche, t.accroche);
        if self.ambigu {
            ui.colored_label(apparence::jetons().erreur, t.ambigu);
        }
    }
    fn coter(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        let z = self.vue.photo.zone();
        ui.horizontal_wrapped(|ui| {
            for (axe, nom) in [
                (Axe::Horizontal, t.largeur),
                (Axe::Vertical, t.hauteur),
                (Axe::Libre, t.libre),
                (Axe::Zone, t.zone),
                (Axe::Angle, t.angle),
            ] {
                ui.selectable_value(&mut self.selection.axe, axe, nom);
            }
        });
        if self.selection.axe == Axe::Horizontal {
            self.selection.b[1] = self.selection.a[1]
        }
        if self.selection.axe == Axe::Vertical {
            self.selection.b[0] = self.selection.a[0]
        }
        let valeur = lue(&self.selection);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&valeur).size(20.).strong());
            if ui.button(t.copier).clicked() {
                ui.ctx().copy_text(valeur);
            }
        });
        ui.separator();
        self.points(ui);
        self.densite(ui);
        ui.add(
            egui::TextEdit::singleline(&mut self.selection.libelle)
                .id_salt("libelle-de-la-cote")
                .hint_text(t.libelle)
                .char_limit(96),
        );
        let valable = self
            .selection
            .valide(self.vue.doc.origine.largeur, self.vue.doc.origine.hauteur)
            && self
                .selection
                .lignes()
                .iter()
                .all(|&(a, b)| a != b && self.vue.photo.visible(rectangle(a, b)));
        if !valable {
            ui.weak(t.partiel);
        }
        if self.depart.is_none() {
            ui.horizontal_wrapped(|ui| {
                if crate::composants::bouton_principal(
                    ui,
                    None,
                    if self.active.is_some() {
                        t.modifier
                    } else {
                        t.garder
                    },
                    valable && (self.active.is_some() || self.cotes.len() < 512),
                    None,
                    None,
                )
                .clicked()
                {
                    if let Some(i) = self.active {
                        self.cotes[i] = self.selection.clone()
                    } else {
                        self.cotes.push(self.selection.clone());
                        self.active = Some(self.cotes.len() - 1)
                    }
                }
                if ui.button(t.nouvelle).clicked() {
                    self.active = None;
                    self.selection = cote_initiale(z);
                }
            });
            let mut supprimer = None;
            for (i, c) in self.cotes.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(self.active == Some(i), lue(c))
                        .clicked()
                    {
                        self.active = Some(i);
                        self.selection = c.clone();
                    }
                    if ui.small_button("×").on_hover_text(t.supprimer).clicked() {
                        supprimer = Some(i)
                    }
                });
            }
            if let Some(i) = supprimer {
                self.cotes.remove(i);
                self.active = None;
            }
        }
        ui.separator();
        ui.weak(t.aide_cote);
    }
    fn composants(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        self.selection.axe = Axe::Zone;
        self.points(ui);
        if ui.button(t.detecter).clicked() {
            let image = self.vue.photo.image();
            let d = &self.vue.doc;
            let style = illustration::Style {
                palette: illustration::palette(d, image),
                ..Default::default()
            };
            self.suggestions = illustration::propositions(d, image, &[], &style)
                .into_iter()
                .map(|o| o.cadre)
                .take(100)
                .collect();
            if self.suggestions.is_empty() {
                self.message = Some(t.absent);
            }
        }
        let z = self.zone();
        if !self.vue.photo.visible(z) {
            ui.label(t.partiel);
            return;
        }
        ui.strong(format!("{} × {} px", z.largeur, z.hauteur));
        let fmt = |v: Option<f64>| {
            v.map_or_else(
                || t.indetermine.to_owned(),
                |v| a_la_virgule(format_args!("{v:.1} px")),
            )
        };
        ui.label(format!("{} · {}", t.rayon, fmt(self.vue.photo.rayon(z))));
        ui.strong(t.typo);
        if self.vue.lue.as_ref().is_none_or(|(lue, _)| *lue != z) {
            self.vue.lue = Some((z, self.vue.photo.typographie(z)));
        }
        if let Some((_, Some(f))) = &self.vue.lue {
            // Deux corps possibles se montrent tous les deux : l'image ne les départage pas.
            let tailles: Vec<_> = f
                .tailles
                .iter()
                .map(|v| a_la_virgule(format_args!("{v:.1}")))
                .collect();
            let taille = if tailles.is_empty() {
                t.indetermine.to_owned()
            } else {
                format!("{} px", tailles.join(&format!(" {} ", t.ou)))
            };
            let graisse = match f.grasse {
                Some(true) => t.grasse,
                Some(false) => t.normale,
                None => t.indetermine,
            };
            ui.label(format!(
                "{} ≈ {taille} · {} ≈ {graisse}",
                t.taille, t.graisse
            ));
            ui.label(format!(
                "{} ≈ {} · {} ≈ {} px",
                t.interligne,
                fmt(f.interligne),
                t.base,
                f.base
            ));
            ui.label(format!(
                "{} · {}",
                t.famille,
                match f.monospace {
                    Some(true) => t.mono,
                    Some(false) => t.proportionnel,
                    None => t.indetermine,
                }
            ));
        } else {
            ui.label(t.indetermine);
        }
        ui.weak(t.incertain);
        ui.separator();
        ui.strong(t.groupe);
        ui.horizontal_wrapped(|ui| {
            ui.label(t.repere);
            editer(ui, &mut self.repere, self.vue.photo.zone());
        });
        ui.horizontal_wrapped(|ui| {
            for (i, n) in [
                t.gauche,
                t.haut,
                t.a_droite,
                t.bas,
                t.centre,
                t.centre_haut,
                t.espacement,
                t.espacement_haut,
            ]
            .into_iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.axe, i, n);
            }
        });
        if ui.button(t.observer).clicked() {
            self.groupe.push(Groupe {
                cadre: z,
                exclu: false,
            })
        }
        let mut liste = vec![];
        let mut choix = None;
        let mut precedent = None;
        for (i, g) in self.groupe.iter_mut().enumerate() {
            let z = g.cadre;
            let [x, y] = self.repere;
            let valeur = match self.axe {
                0 => Some(z.x.abs_diff(x)),
                1 => Some(z.y.abs_diff(y)),
                2 => Some((z.x + z.largeur).abs_diff(x)),
                3 => Some((z.y + z.hauteur).abs_diff(y)),
                4 => Some((z.x + z.largeur / 2).abs_diff(x)),
                5 => Some((z.y + z.hauteur / 2).abs_diff(y)),
                axe => precedent.and_then(|p| vide(p, z, axe == 7)),
            };
            let lue = valeur.map_or_else(|| "—".to_owned(), |v| format!("{v} px"));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        z == rectangle(self.selection.a, self.selection.b),
                        format!("{} · {lue}", i + 1),
                    )
                    .clicked()
                {
                    choix = Some(z)
                }
                ui.checkbox(&mut g.exclu, t.exclure);
                if ui.small_button(t.modifier).clicked() {
                    g.cadre = rectangle(self.selection.a, self.selection.b);
                }
            });
            if !g.exclu {
                liste.extend(valeur);
                precedent = Some(z);
            }
        }
        if let Some(z) = choix {
            self.choisir(z)
        }
        if let Some(v) = frequent(liste) {
            ui.strong(format!("{} · {v} px", t.hypothese));
        }
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> Option<Option<Vec<Cote>>> {
        self.prive |= c.profils().confidentiel();
        self.suivre(ui, c);
        let t = &tr().mesures;
        let mut fin = None;
        let demandees = self.sortir.then(|| self.cotes.clone());
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            for (vue, nom) in [
                (Onglet::Cotes, t.cotes),
                (Onglet::Couleurs, t.couleurs),
                (Onglet::Contraste, t.contraste),
                (Onglet::Composants, t.composants),
                (Onglet::Regles, t.regles),
            ] {
                if ui.selectable_value(&mut self.onglet, vue, nom).changed() {
                    self.message = None;
                    if vue != Onglet::Contraste && self.vision != Vision::Original {
                        self.vision = Vision::Original;
                        self.tuiles.clear();
                    }
                }
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=12.)
                    .suffix("×")
                    .logarithmic(true)
                    .decimales(),
            );
        });
        ui.separator();
        let hauteur = (ui.available_height() - 84.).max(100.);
        let largeur = ui.available_width();
        let panneau = (largeur * 0.29).clamp(242., 354.);
        let place = Vec2::new((largeur - panneau - 18.).max(100.), hauteur);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.dessiner(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, hauteur),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("inspection", self.onglet as u8))
                        .auto_shrink([false, false])
                        .max_height(hauteur)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match self.onglet {
                                Onglet::Cotes => self.coter(ui),
                                Onglet::Couleurs => self.pipette(ui),
                                Onglet::Contraste => self.contraste(ui),
                                Onglet::Composants => self.composants(ui),
                                Onglet::Regles => self.regles(ui),
                            }
                        });
                },
            );
        });
        // La question portait sur d'autres cotes : elle se repose.
        if demandees.is_some_and(|c| c != self.cotes) {
            self.sortir = false;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if crate::composants::bouton_principal(
                ui,
                None,
                t.appliquer,
                self.dialogue.is_none(),
                None,
                None,
            )
            .clicked()
            {
                if self.modifie && !self.sortir {
                    self.sortir = true
                } else {
                    fin = Some(Some(self.cotes.clone()));
                }
            }
            if bouton(
                ui,
                if self.sortir {
                    t.confirmation
                } else {
                    t.annuler
                },
                self.dialogue.is_none(),
            ) {
                if !self.sortir && self.a_perdre() {
                    self.sortir = true
                } else {
                    fin = Some(None)
                }
            }
            if self.depart.is_some() && ui.button(t.revenir).clicked() {
                self.revenir();
            }
            if self.sortir {
                if self.modifie {
                    ui.strong(t.regles_perdues);
                }
                if self.cotes != self.vue.doc.cotes {
                    ui.strong(t.cotes_perdues);
                }
            } else if let Some(s) = self.message {
                ui.label(s);
            } else if self.prive {
                ui.weak(t.prive);
            } else {
                ui.weak(if self.onglet == Onglet::Cotes {
                    t.non_conserve
                } else {
                    t.version
                });
            }
        });
        fin
    }
}
