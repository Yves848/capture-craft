//! Une reprise se fait dans un projet neuf. Chaque opération reste
//! désactivée jusqu'à une décision, y compris si un seul voisin correspond.
use super::*;
use ccraft_coeur::{Point, actualisation};
pub(super) struct Choix {
    operation: Operation,
    pub possibles: Vec<RectPx>,
    deja: bool,
    pub reprendre: bool,
}
/// Ce que la nouvelle capture laisse voir d'une retouche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Le contrôle la trouve déjà en place.
    Faite,
    /// Un seul endroit ressemble au composant d'origine.
    Une,
    Plusieurs,
    Aucune,
}
impl Choix {
    pub fn place(&self) -> Place {
        match self.possibles.len() {
            _ if self.deja => Place::Faite,
            0 => Place::Aucune,
            1 => Place::Une,
            _ => Place::Plusieurs,
        }
    }
}
pub(super) struct Reprise {
    pub choix: Vec<Choix>,
    masques: bool,
    tuiles: Tuiles,
}
fn centre(z: RectPx, a: RectPx) -> Point {
    Point::new(
        z.x as f32 - a.x as f32 + z.largeur as f32 / 2.,
        z.y as f32 - a.y as f32 + z.hauteur as f32 / 2.,
    )
}
fn placer(o: &mut Operation, r: RectPx) {
    let avant = o.source;
    o.source = r;
    let d = &mut o.destination;
    d.x = (i64::from(d.x) + i64::from(r.x) - i64::from(avant.x)).clamp(0, 1_000_000) as u32;
    d.y = (i64::from(d.y) + i64::from(r.y) - i64::from(avant.y)).clamp(0, 1_000_000) as u32;
}
impl Atelier {
    pub(super) fn preparer_reprise(&mut self) -> Resultat<()> {
        let n = self.nouvelle.as_ref().ok_or(Refus::Source)?;
        let bilan = self.scene.controler(self.etat(), n, &self.regles)?;
        let a = self.scene.zone();
        let b = n.zone();
        let k = b.largeur as f32 / a.largeur as f32;
        let k = if matches!(k, 2.0 | 0.5) && (b.hauteur as f32 / a.hauteur as f32 - k).abs() < 0.001
        {
            k
        } else {
            1.
        };
        let adapter = |r: RectPx| RectPx {
            x: b.x + ((r.x.saturating_sub(a.x)) as f32 * k).round() as u32,
            y: b.y + ((r.y.saturating_sub(a.y)) as f32 * k).round() as u32,
            largeur: ((r.largeur as f32 * k).round() as u32).max(1),
            hauteur: ((r.hauteur as f32 * k).round() as u32).max(1),
        };
        let mut choix = vec![];
        for (i, o) in self
            .etat()
            .operations
            .iter()
            .enumerate()
            .filter(|(_, o)| o.active)
        {
            let mut op = o.clone();
            op.source = adapter(o.source);
            op.destination = adapter(o.destination);
            op.taille = ((op.taille as f32 * k).round() as u32).clamp(4, 512);
            op.superposer = false;
            let mut constats = bilan
                .criteres
                .iter()
                .filter(|c| c.operation == i + 1)
                .peekable();
            let deja =
                constats.peek().is_some() && constats.all(|c| c.verdict == Verdict::Conforme);
            // Cherchées dans tous les cas : le contrôle peut se tromper, l'auteur tranche.
            let possibles = actualisation::par_voisinage(
                centre(o.source, a),
                self.scene.protegee(),
                n.protegee(),
                k,
            )
            .into_iter()
            .map(|p| RectPx {
                x: b.x + (p.point.x - op.source.largeur as f32 / 2.).round().max(0.) as u32,
                y: b.y + (p.point.y - op.source.hauteur as f32 / 2.).round().max(0.) as u32,
                ..op.source
            })
            .filter(|r| n.libre(*r))
            .take(8)
            .collect();
            choix.push(Choix {
                operation: op,
                possibles,
                deja,
                reprendre: false,
            });
        }
        self.reprise = Some(Reprise {
            choix,
            masques: false,
            tuiles: vec![],
        });
        Ok(())
    }
    fn basculer(&mut self, scene: Arc<Scene>, projet: Projet, index: usize) {
        self.scene = scene;
        self.projet = projet;
        self.active = index;
        self.reference = 0;
        self.vue = Vue::Proposee;
        self.selection = None;
        self.nouvelle = None;
        self.candidats.clear();
        self.repere = None;
        self.a_revoir.clear();
        self.detecter = None;
        self.invalider();
        self.modifie = true;
    }
    fn mettre_de_cote(&mut self, nouvelle: bool) -> Precedent {
        Precedent {
            scene: self.scene.clone(),
            projet: self.projet.clone(),
            active: self.active,
            retirees: std::mem::take(&mut self.retirees),
            nouvelle,
        }
    }
    pub(super) fn revenir(&mut self) {
        if let Some(p) = self.precedent.take() {
            let ici = self.mettre_de_cote(!p.nouvelle);
            self.basculer(p.scene, p.projet, p.active);
            self.retirees = p.retirees;
            self.precedent = Some(ici);
        }
    }
    pub(super) fn reprendre(&mut self, ui: &mut egui::Ui) {
        let t = &tr().maquette;
        let mut r = self.reprise.take().unwrap();
        let Some(n) = &self.nouvelle else { return };
        let mut conserver = false;
        let mut annuler = false;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.suite);
            annuler = ui.button(t.annuler).clicked();
            ui.checkbox(&mut r.masques, t.masques);
        });
        let mut e = EtatPrive::default();
        let place = ui.available_size();
        let largeur = (place.x - 370.).max(100.);
        ui.horizontal_top(|ui| {
            egui::ScrollArea::vertical()
                .id_salt("choix-reprise")
                .max_width(330.)
                .max_height(place.y - 5.)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        for (i, c) in r.choix.iter_mut().enumerate() {
                            ui.push_id(i, |ui| {
                                ui.separator();
                                ui.strong(format!("{} · {}", i + 1, nom(c.operation.action)));
                                ui.label(match c.place() {
                                    Place::Faite => t.deja,
                                    Place::Une => t.pertinente,
                                    Place::Plusieurs => t.ambigue,
                                    Place::Aucune => t.incertain,
                                });
                                ui.horizontal_wrapped(|ui| {
                                    for &z in &c.possibles {
                                        if ui.button(format!("{}, {}", z.x, z.y)).clicked() {
                                            placer(&mut c.operation, z);
                                            c.reprendre = false;
                                            r.tuiles.clear();
                                        }
                                    }
                                });
                                let mut z = c.operation.source;
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut z.x)
                                            .range(0..=1_000_000)
                                            .prefix("x "),
                                    );
                                    ui.add(
                                        egui::DragValue::new(&mut z.y)
                                            .range(0..=1_000_000)
                                            .prefix("y "),
                                    );
                                });
                                if z != c.operation.source {
                                    placer(&mut c.operation, z);
                                    c.reprendre = false;
                                    r.tuiles.clear()
                                }
                                if ui.checkbox(&mut c.reprendre, t.garder).changed() {
                                    r.tuiles.clear()
                                }
                                if c.reprendre {
                                    e.operations.push(c.operation.clone())
                                }
                            });
                        }
                    })
                });
            ui.vertical(|ui| {
                if r.tuiles.is_empty() {
                    match n.rendre(&e, true) {
                        Ok(image) => r.tuiles = partage::charger(ui.ctx(), &image),
                        Err(err) => {
                            ui.colored_label(apparence::jetons().erreur, motif(err));
                        }
                    }
                }
                let z = n.zone();
                let k =
                    (largeur / z.largeur as f32).min((place.y - 100.).max(80.) / z.hauteur as f32);
                let (cadre, _) = ui.allocate_exact_size(
                    Vec2::new(z.largeur as f32 * k, z.hauteur as f32 * k),
                    Sense::hover(),
                );
                toile::peindre(ui, &r.tuiles, cadre, k);
                conserver = ui
                    .add_enabled(
                        !r.tuiles.is_empty() && r.masques,
                        egui::Button::new(t.suite),
                    )
                    .clicked();
            });
        });
        if conserver {
            let mut p = Projet::nouveau(n.document());
            p.variantes[0].modifier(e);
            let n = n.clone();
            self.precedent = Some(self.mettre_de_cote(false));
            self.basculer(n, p, 0);
        } else if !annuler {
            self.reprise = Some(r)
        }
    }
}
