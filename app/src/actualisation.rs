//! Une nouvelle prise reste en mémoire le temps de revoir les objets. Les
//! recherches lisent les rendus masqués et recadrés, sans cadres décoratifs.
use crate::{
    appli::partage,
    configuration::Partage,
    dialogues::{self, Dialogue, Place},
    langue::tr,
    modele, plateforme,
    selection::DerniereZone,
    volante::Volante,
};
use ccraft_coeur::{
    Annotation, Document, ImageRvba, OrigineChargee, Point, Provenance, RectPx, SortieDeLImage,
    actualisation::{self, Proposition},
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use std::sync::{Arc, mpsc};

#[derive(Clone, Debug)]
pub struct Prise {
    pub document: Document,
    pub png: Arc<Vec<u8>>,
    pub zone: Option<DerniereZone>,
    pub prive: bool,
}

impl Prise {
    pub fn de(v: Volante, zone: Option<DerniereZone>) -> Self {
        Self {
            document: v.document,
            png: v.png,
            zone,
            prive: false,
        }
    }
    pub fn origine(&self) -> Result<OrigineChargee, String> {
        OrigineChargee::charger(&self.document.origine, &self.png).map_err(|e| e.to_string())
    }
    pub fn comparer(self, c: &Partage) -> Result<crate::comparaison::Source, String> {
        let image = c
            .tampon(SortieDeLImage::Enregistrement)
            .aplatir(&self.origine()?, &self.document)
            .map_err(|e| e.to_string())?;
        let mut s = crate::comparaison::Source::nouvelle(
            image,
            tr().comparaison.apres.into(),
            Some(self.document),
        );
        s.prise = self.zone;
        Ok(s)
    }
    pub(crate) fn image(image: &ImageRvba) -> Result<Self, String> {
        let (quand, date) = crate::chaine::instant(&chrono::Local::now());
        let v = Volante::nouvelle(
            image,
            quand,
            Provenance {
                date,
                application: None,
                fenetre: None,
            },
            |_| None,
        )?;
        Ok(Self::de(v, None))
    }
    fn fichier(p: &std::path::Path, c: &Partage) -> Result<Self, String> {
        // Une autre capture annotée n'apporte jamais son original sous les masques.
        let s = crate::comparaison::Source::fichier(p, c)?;
        Self::image(&s.image)
    }

    fn rendu(&self, analyse: bool) -> Result<ImageRvba, String> {
        let mut doc = self.document.clone();
        doc.cadre = None;
        if analyse {
            doc.illustration = None;
            doc.annotations.retain(Annotation::est_un_masque);
            doc.objets.clear();
            // Même un masque pixelisé devient opaque pour la recherche.
            for objet in &mut doc.annotations {
                if let Annotation::Masque { motif, .. } = objet {
                    *motif = ccraft_coeur::GenreMasque::Aplat {
                        couleur: ccraft_coeur::Couleur::opaque(0, 0, 0),
                    };
                }
            }
        }
        self.origine()?.aplatir(&doc).map_err(|e| e.to_string())
    }
}

struct Indices {
    libelle: Option<String>,
    choix: Vec<Proposition>,
}

struct Analyse {
    placements: Vec<(u64, Vec<Point>)>,
    indices: Vec<Indices>,
    ocr: bool,
    translation: Option<(i32, i32)>,
}
fn analyser(a: Prise, b: Prise, k: f32, langue: Option<String>) -> Result<Analyse, String> {
    let avant = a.rendu(true)?;
    let apres = b.rendu(true)?;
    let ocr_a = crate::lecture::lire_les_mots(&avant, langue.as_deref());
    let ocr_b = crate::lecture::lire_les_mots(&apres, langue.as_deref());
    let ocr = ocr_a.is_ok() && ocr_b.is_ok();
    let (a_texte, b_texte) = (ocr_a.unwrap_or_default(), ocr_b.unwrap_or_default());
    let ancien = a.document.zone_gardee();
    let nouveau = b.document.zone_gardee();
    let indices = a
        .document
        .annotations
        .iter()
        .map(|objet| {
            let mut info = Indices {
                libelle: None,
                choix: vec![],
            };
            if objet.est_un_masque() {
                return info;
            }
            let Some(mut p) = actualisation::cible(objet) else {
                return info;
            };
            p.x -= ancien.x as f32;
            p.y -= ancien.y as f32;
            if !(0.0..avant.largeur() as f32).contains(&p.x)
                || !(0.0..avant.hauteur() as f32).contains(&p.y)
            {
                return info;
            }
            if let Some((l, choix)) = actualisation::par_texte(p, &a_texte, &b_texte, k) {
                info.libelle = Some(l);
                info.choix = choix;
            } else {
                info.choix = actualisation::par_voisinage(p, &avant, &apres, k);
            }
            for proposition in &mut info.choix {
                proposition.point.x += nouveau.x as f32;
                proposition.point.y += nouveau.y as f32;
            }
            info
        })
        .collect();
    let regles = ccraft_coeur::comparaison::Regles {
        calage: ccraft_coeur::comparaison::Calage::Automatique,
        ..Default::default()
    };
    let translation = ccraft_coeur::comparaison::comparer(&avant, &apres, &regles)
        .ok()
        // Mesuré sur l'ancienne image, appliqué sur la nouvelle.
        .map(|b| [b.transformation.dx, b.transformation.dy].map(|d| (d as f32 * k) as i32))
        .map(|[dx, dy]| (dx, dy))
        .filter(|&t| t != (0, 0));
    let mut placements = vec![];
    if let Some(i) = &a.document.illustration {
        for objet in i.objets.iter().take(128) {
            let r = objet.cadre;
            if !ccraft_coeur::illustration::contient(ancien, r)
                || ccraft_coeur::illustration::masques(&a.document)
                    .any(|m| ccraft_coeur::illustration::touche(m, r))
            {
                continue;
            }
            let point = Point::new(
                (r.x - ancien.x) as f32 + r.largeur as f32 / 2.,
                (r.y - ancien.y) as f32 + r.hauteur as f32 / 2.,
            );
            let candidats = actualisation::par_texte(point, &a_texte, &b_texte, k)
                .map(|p| p.1)
                .unwrap_or_else(|| actualisation::par_voisinage(point, &avant, &apres, k));
            let points = candidats
                .into_iter()
                .map(|p| Point::new(p.point.x + nouveau.x as f32, p.point.y + nouveau.y as f32))
                .filter(|p| {
                    !ccraft_coeur::illustration::masques(&b.document)
                        .any(|m| ccraft_coeur::illustration::dans(m, *p))
                })
                .take(4)
                .collect();
            placements.push((objet.id, points));
        }
    }
    Ok(Analyse {
        placements,
        indices,
        ocr,
        translation,
    })
}

#[derive(Default)]
pub(crate) struct Vue {
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    taille: Vec2,
}
impl Vue {
    pub(crate) fn montrer(
        &mut self,
        ui: &mut egui::Ui,
        prise: &Prise,
        repere: Option<Point>,
        place: Vec2,
        modifiable: bool,
    ) -> Result<Option<Point>, String> {
        if self.tuiles.is_empty() {
            let image = prise.rendu(false)?;
            self.taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
            self.tuiles = partage::charger(ui.ctx(), &image);
        }
        let (r, reponse) = ui.allocate_exact_size(
            place,
            if modifiable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let k = (r.width() / self.taille.x)
            .min(r.height() / self.taille.y)
            .max(0.001);
        let zone = Rect::from_center_size(r.center(), self.taille * k);
        let p = ui.painter().with_clip_rect(r);
        for (portion, texture) in &self.tuiles {
            let destination =
                Rect::from_min_size(zone.min + portion.min.to_vec2() * k, portion.size() * k);
            p.image(
                texture.id(),
                destination,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let z = prise.document.zone_gardee();
        let depart = Vec2::new(z.x as f32, z.y as f32);
        if let Some(pt) = repere {
            let pos = zone.min + (Vec2::new(pt.x, pt.y) - depart) * k;
            p.circle_stroke(pos, 10., (4., Color32::BLACK));
            p.circle_stroke(pos, 10., (2., Color32::YELLOW));
        }
        Ok(reponse
            .clicked()
            .then(|| reponse.interact_pointer_pos())
            .flatten()
            .filter(|v| zone.contains(*v))
            .map(|pos| {
                let point = (pos - zone.min) / k + depart;
                Point::new(point.x, point.y)
            }))
    }
}

pub enum Issue {
    Fermer,
    Accepter(Prise),
    Sauter,
    Pause,
    Arreter,
}
pub struct Actualisation {
    avant: Prise,
    apres: Option<Prise>,
    initial: Vec<Annotation>,
    annuler: Vec<(usize, Annotation)>,
    vues: [Vue; 2],
    fichier: Option<Dialogue<()>>,
    recapturer: Option<Option<DerniereZone>>,
    lecture: Option<mpsc::Receiver<Result<Analyse, String>>>,
    analyse: Option<Analyse>,
    echelle: f32,
    pub rang: usize,
    verifies: Vec<bool>,
    pub legende: Option<String>,
    pub titre: Option<String>,
    pub lot: bool,
    erreur: Option<String>,
}

impl Actualisation {
    pub fn nouvelle(avant: Prise) -> Self {
        Self {
            avant,
            apres: None,
            initial: vec![],
            annuler: vec![],
            vues: Default::default(),
            fichier: None,
            recapturer: None,
            lecture: None,
            analyse: None,
            echelle: 1.,
            rang: 0,
            verifies: vec![],
            legende: None,
            titre: None,
            lot: false,
            erreur: None,
        }
    }

    pub fn demande_de_prise(&mut self) -> Option<Option<DerniereZone>> {
        self.recapturer.take()
    }

    pub fn recevoir(&mut self, prise: Result<Prise, String>, c: &Partage, ctx: &egui::Context) {
        self.apres = None;
        self.erreur = None;
        self.lecture = None;
        self.analyse = None;
        self.vues[1] = Vue::default();
        self.annuler.clear();
        self.rang = 0;
        if let Err(e) = prise.and_then(|p| self.preparer(p, c, ctx)) {
            self.erreur = Some(e);
        }
    }

    fn preparer(&mut self, mut b: Prise, c: &Partage, ctx: &egui::Context) -> Result<(), String> {
        b.prive |= self.avant.prive || c.profils().confidentiel();
        let ancien = &self.avant.document;
        let mut d = ancien.clone();
        d.provenance = b.document.provenance.take();
        d.origine = b.document.origine;
        let k = d.origine.largeur as f32 / ancien.origine.largeur as f32;
        self.echelle = if (k == 2. || k == 0.5)
            && k == d.origine.hauteur as f32 / ancien.origine.hauteur as f32
        {
            k
        } else {
            1.
        };
        actualisation::adapter(&mut d, self.echelle);
        d.valider().map_err(|e| e.to_string())?;
        self.initial = d.annotations.clone();
        self.verifies = vec![false; self.initial.len()];
        b.document = d;
        self.rang = self
            .initial
            .iter()
            .position(Annotation::est_un_masque)
            .unwrap_or(0);
        self.apres = Some(b);
        ctx.request_repaint();
        Ok(())
    }

    /// Ce qui manque encore pour créer la révision ; `None` : rien.
    fn attente(&self) -> Option<String> {
        let t = &tr().actualisation;
        let b = self.apres.as_ref()?;
        let restants = self.verifies.iter().filter(|v| !**v).count();
        if b.prive && self.legende.is_some() {
            Some(t.prive.into())
        } else if let Some(e) = &self.erreur {
            Some(e.clone())
        } else if restants > 0 {
            Some((t.reste_a_verifier)(restants))
        } else if self.lecture.is_some()
            || (self.analyse.is_none() && !self.initial.iter().all(Annotation::est_un_masque))
        {
            Some(t.chercher.into())
        } else {
            b.document.valider().err().map(|e| e.to_string())
        }
    }

    fn masque_en_attente(&self) -> bool {
        self.initial
            .iter()
            .zip(&self.verifies)
            .any(|(a, v)| a.est_un_masque() && !*v)
    }

    fn lancer_analyse(&mut self, ctx: &egui::Context, c: &Partage) {
        if self.lecture.is_some()
            || self.analyse.is_some()
            || self.erreur.is_some()
            || self.masque_en_attente()
            || (self.initial.iter().all(Annotation::est_un_masque)
                && self.avant.document.illustration.is_none())
        {
            return;
        }
        let Some(apres) = self.apres.clone() else {
            return;
        };
        let (envoi, recu) = mpsc::channel();
        let a = self.avant.clone();
        let k = self.echelle;
        let langue = c.langue_du_texte();
        let id = ctx.viewport_id();
        let ctx = ctx.clone();
        let travail = std::thread::Builder::new()
            .name("cibles".into())
            .spawn(move || {
                let _ = envoi.send(analyser(a, apres, k, langue));
                ctx.request_repaint_of(id);
            });
        match travail {
            Ok(_) => self.lecture = Some(recu),
            Err(e) => self.erreur = Some(e.to_string()),
        }
    }

    fn remplacer(&mut self, a: Annotation) {
        let Some(b) = &mut self.apres else { return };
        let Some(objet) = b.document.annotations.get_mut(self.rang) else {
            return;
        };
        if objet.est_un_masque() {
            self.lecture = None;
            self.analyse = None;
        }
        self.annuler.push((self.rang, std::mem::replace(objet, a)));
        self.verifies[self.rang] = false;
        self.vues[1] = Vue::default();
    }
    fn deplacer(&mut self, point: Point) {
        let Some(b) = &self.apres else { return };
        let Some(objet) = b.document.annotations.get(self.rang) else {
            return;
        };
        let Some(p) = actualisation::cible(objet) else {
            return;
        };
        let taille = (b.document.origine.largeur, b.document.origine.hauteur);
        let mut a = objet.clone();
        match &mut a {
            Annotation::Fleche { vers, .. }
            | Annotation::Texte {
                pointe: Some(vers), ..
            } => *vers = point,
            Annotation::Loupe { zone, .. } => {
                zone.x = (point.x - zone.largeur as f32 * 0.5)
                    .round()
                    .clamp(0., taille.0.saturating_sub(zone.largeur) as f32)
                    as u32;
                zone.y = (point.y - zone.hauteur as f32 * 0.5)
                    .round()
                    .clamp(0., taille.1.saturating_sub(zone.hauteur) as f32)
                    as u32;
            }
            _ => a = modele::deplacee(objet, point.x - p.x, point.y - p.y, taille),
        }
        self.remplacer(a);
    }
}

fn coupe(a: &Annotation, z: RectPx) -> bool {
    a.boite().is_some_and(|r| {
        r.x < z.x as f32
            || r.y < z.y as f32
            || r.x + r.largeur > (z.x + z.largeur) as f32
            || r.y + r.hauteur > (z.y + z.hauteur) as f32
    })
}
fn chevauche(a: &Annotation, b: &Annotation) -> bool {
    a.boite().zip(b.boite()).is_some_and(|(a, b)| {
        a.x < b.x + b.largeur
            && b.x < a.x + a.largeur
            && a.y < b.y + b.hauteur
            && b.y < a.y + a.hauteur
    })
}

impl Actualisation {
    fn suivre(&mut self, ctx: &egui::Context, c: &Partage) {
        if c.profils().confidentiel() {
            self.avant.prive = true;
            if let Some(b) = &mut self.apres {
                b.prive = true;
            }
        }
        if let Some(((), Some(p))) = dialogues::suivre(&mut self.fichier, ctx, Place::Fenetre) {
            self.recevoir(Prise::fichier(&p, c), c, ctx);
        }
        self.lancer_analyse(ctx, c);
        if let Some(recu) = &self.lecture {
            let resultat = match recu.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Err(tr().actualisation.ocr_indisponible.into())
                }
            };
            self.lecture = None;
            match resultat {
                Ok(a) => self.analyse = Some(a),
                Err(e) => self.erreur = Some(e),
            }
        }
    }

    fn outils(&mut self, ui: &mut egui::Ui, c: &Partage) -> Option<Issue> {
        let ctx = ui.ctx().clone();
        let t = &tr().actualisation;
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr().commun.annuler).clicked() {
                action = Some(Issue::Fermer);
            }
            ui.heading(self.titre.as_deref().unwrap_or(t.actualiser));
            if ui.button(t.ouvrir_image).clicked() {
                self.fichier = Some(Dialogue::nouveau(
                    dialogues::Demande::ouvrir(
                        t.ouvrir_image,
                        tr().editeur.capture_ou_document,
                        &["png", "json"],
                    ),
                    (),
                ));
            }
            if ui.button(t.coller_image).clicked() {
                let prise = plateforme::lire_le_presse_papiers().and_then(|p| match p {
                    plateforme::DuPressePapiers::Fichier(p) => Prise::fichier(&p, c),
                    plateforme::DuPressePapiers::Image(i) => Prise::image(&i),
                });
                self.recevoir(prise, c, &ctx);
            }
            if ui
                .button(if self.avant.zone.is_some() {
                    tr().comparaison.rejouer_zone
                } else {
                    t.vue
                })
                .clicked()
            {
                self.recapturer = Some(self.avant.zone.clone());
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            if self.avant.zone.is_some() && ui.button(t.choix_zone).clicked() {
                self.recapturer = Some(None);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            if self.lot {
                if ui.button(t.suspendre).clicked() {
                    action = Some(Issue::Pause)
                }
                if ui.button(t.passer).clicked() {
                    action = Some(Issue::Sauter)
                }
                if ui.button(t.arreter).clicked() {
                    action = Some(Issue::Arreter)
                }
            }
        });
        if let Some(e) = &self.erreur {
            ui.colored_label(crate::apparence::jetons().erreur, e);
        }
        if self.avant.document.annotations.is_empty() {
            ui.label(t.original_seul);
        }
        if let Some(b) = &self.apres {
            let d = &b.document.origine;
            let a = &self.avant.document.origine;
            if a.largeur != d.largeur || a.hauteur != d.hauteur {
                ui.label(format!(
                    "{}  {} × {} → {} × {}   ·   {} ×{}",
                    t.taille_change,
                    a.largeur,
                    a.hauteur,
                    d.largeur,
                    d.hauteur,
                    t.echelle,
                    self.echelle
                ));
            }
        }
        action
    }

    fn objets(&mut self, ui: &mut egui::Ui) {
        let t = &tr().actualisation;
        let j = crate::apparence::jetons();
        if self.masque_en_attente() {
            self.lecture = None;
            self.analyse = None;
            ui.colored_label(j.erreur, t.pas_de_lecture);
        }
        if self.lecture.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t.chercher);
            });
        }
        if self.analyse.as_ref().is_some_and(|a| !a.ocr) {
            ui.label(t.ocr_indisponible);
        }
        if self.initial.is_empty() {
            return;
        }
        let n = self.initial.len();
        ui.horizontal_wrapped(|ui| {
            if ui.button("←").clicked() {
                self.rang = (self.rang + n - 1) % n;
            }
            ui.strong(format!("{}  {} / {n}", t.objet, self.rang + 1));
            if ui.button("→").clicked() {
                self.rang = (self.rang + 1) % n;
            }
            if ui.button(t.precedente_position).clicked() {
                self.remplacer(self.initial[self.rang].clone());
            }
            if ui
                .add_enabled(!self.annuler.is_empty(), egui::Button::new(t.retour))
                .clicked()
                && let Some((i, a)) = self.annuler.pop()
            {
                self.rang = i;
                if let Some(b) = &mut self.apres {
                    b.document.annotations[i] = a;
                    self.verifies[i] = false;
                    self.vues[1] = Vue::default();
                }
            }
        });
        let Some(b) = &self.apres else { return };
        let objet = b.document.annotations[self.rang].clone();
        let mut modifie = objet.clone();
        let masque = objet.est_un_masque();
        let z = b.document.zone_gardee();
        let mut poser = None;
        if !masque
            && let Some((dx, dy)) = self.analyse.as_ref().and_then(|a| a.translation)
            && let Some(pt) = actualisation::cible(&self.initial[self.rang])
            && ui
                .button(format!("{}   ({dx}, {dy})", tr().comparaison.calages[1]))
                .clicked()
        {
            poser = Some(Point::new(pt.x + dx as f32, pt.y + dy as f32));
        }
        if coupe(&objet, z) {
            ui.colored_label(j.erreur, t.coupure);
        }
        if b.document.annotations.iter().enumerate().any(|(i, a)| {
            i != self.rang
                && chevauche(&objet, a)
                && !chevauche(&self.initial[self.rang], &self.initial[i])
        }) {
            ui.label(t.chevauche);
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(mut pt) = actualisation::cible(&objet) {
                ui.label(t.cible);
                let x = ui.add(egui::DragValue::new(&mut pt.x).prefix("x ").speed(1.));
                let y = ui.add(egui::DragValue::new(&mut pt.y).prefix("y ").speed(1.));
                if x.changed() || y.changed() {
                    poser = Some(pt);
                }
            }
            if let Annotation::Loupe { centre, .. } = &mut modifie {
                ui.label(t.lentille);
                ui.add(egui::DragValue::new(&mut centre.x).prefix("x "));
                ui.add(egui::DragValue::new(&mut centre.y).prefix("y "));
            }
            ui.label(t.replacer);
        });
        if let Some(indices) = self.analyse.as_ref().and_then(|a| a.indices.get(self.rang))
            && !masque
        {
            ui.horizontal_wrapped(|ui| {
                if indices.choix.is_empty() {
                    ui.label(t.aucune_cible);
                } else {
                    ui.label(t.choix);
                }
                for candidat in &indices.choix {
                    let p = candidat.point;
                    if candidat.renomme {
                        ui.colored_label(j.lien, t.renomme);
                    }
                    if ui
                        .button(format!(
                            "{}  ({:.0}, {:.0})",
                            candidat.libelle.as_deref().unwrap_or("◉"),
                            p.x,
                            p.y
                        ))
                        .clicked()
                    {
                        poser = Some(p);
                    }
                    if candidat.renomme
                        && let (Some(a), Some(b)) = (&indices.libelle, &candidat.libelle)
                    {
                        ui.label(format!("{a} → {b}"));
                        for s in [
                            &mut self.legende.as_mut(),
                            &mut match &mut modifie {
                                Annotation::Texte { texte, .. } => Some(texte),
                                _ => None,
                            },
                        ]
                        .into_iter()
                        .filter_map(|s| s.take())
                        {
                            if let Some(position) = s.find(a.as_str())
                                && ui.button(format!("{} · {s}", t.correction)).clicked()
                            {
                                s.replace_range(position..position + a.len(), b);
                            }
                        }
                    }
                }
            });
        }
        if let Annotation::Texte { texte, .. } = &mut modifie {
            ui.add(
                egui::TextEdit::multiline(texte)
                    .desired_rows(1)
                    .desired_width(f32::INFINITY),
            );
        }
        if modifie != objet {
            self.remplacer(modifie);
        }
        if let Some(p) = poser {
            self.deplacer(p);
        }
        ui.horizontal_wrapped(|ui| {
            let label = if masque {
                t.masque
            } else {
                t.examiner_placement
            };
            if ui.checkbox(&mut self.verifies[self.rang], label).changed()
                && self.verifies[self.rang]
                && let Some(i) = self.verifies.iter().position(|v| !*v)
            {
                self.rang = i;
            }
            ui.label(format!(
                "{}  {} / {n}",
                tr().mode_operatoire.progression,
                self.verifies.iter().filter(|v| !**v).count()
            ));
        });
    }

    fn formes(&mut self, ui: &mut egui::Ui) {
        if self.masque_en_attente() {
            return;
        }
        let Some(b) = self.apres.as_mut() else { return };
        let Some(i) = &mut b.document.illustration else {
            return;
        };
        let t = &tr().illustration;
        let mut change = false;
        ui.collapsing(t.trouver, |ui| {
            ui.label(t.alerte);
            for o in &mut i.objets {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} · {}", t.objets, o.id));
                    if let Some((_, points)) = self
                        .analyse
                        .as_ref()
                        .and_then(|a| a.placements.iter().find(|(id, _)| *id == o.id))
                    {
                        for p in points {
                            if ui
                                .button(format!("{} ({:.0}, {:.0})", t.proposition, p.x, p.y))
                                .clicked()
                            {
                                let r = &mut o.cadre;
                                r.x = ((p.x - r.largeur as f32 / 2.).round() as u32)
                                    .min(b.document.origine.largeur.saturating_sub(r.largeur));
                                r.y = ((p.y - r.hauteur as f32 / 2.).round() as u32)
                                    .min(b.document.origine.hauteur.saturating_sub(r.hauteur));
                                o.a_revoir = true;
                                change = true;
                            }
                        }
                    }
                    let mut confirme = !o.a_revoir;
                    if ui.checkbox(&mut confirme, t.verifier).changed() {
                        o.a_revoir = !confirme;
                    }
                });
            }
        });
        if change {
            self.vues[1] = Vue::default();
        }
    }

    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> Option<Issue> {
        self.suivre(ui.ctx(), c);
        let t = &tr().actualisation;
        if let Some(issue) = self.outils(ui, c) {
            return Some(issue);
        }
        ui.separator();
        let hauteur = (ui.available_height() - if self.apres.is_some() { 300. } else { 80. })
            .clamp(100., 520.);
        let place = Vec2::new((ui.available_width() - 20.).max(40.) / 2., hauteur);
        let mut destination = None;
        ui.columns(2, |colonnes| {
            for (i, s) in [Some(&self.avant), self.apres.as_ref()]
                .into_iter()
                .enumerate()
            {
                let ui = &mut colonnes[i];
                let nom = if i == 0 {
                    tr().comparaison.avant
                } else {
                    tr().comparaison.apres
                };
                ui.strong(nom);
                if let Some(prise) = s {
                    let point = prise
                        .document
                        .annotations
                        .get(self.rang)
                        .and_then(actualisation::cible);
                    match self.vues[i].montrer(ui, prise, point, place, i == 1) {
                        Ok(Some(p)) => destination = Some(p),
                        Ok(None) => {}
                        Err(e) => self.erreur = Some(e),
                    }
                }
            }
        });
        if let Some(p) = destination {
            self.deplacer(p);
        }
        if self.apres.is_none() {
            return None;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if let Some(l) = &mut self.legende {
                ui.label(t.consigne);
                ui.add(
                    egui::TextEdit::multiline(l)
                        .desired_width((ui.available_width() - 220.).max(120.))
                        .desired_rows(1),
                );
            }
        });
        let mut adopter = false;
        ui.scope(|ui| {
            // Dans une petite fenêtre, la case à cocher passe sous le bord : la barre reste
            // visible, sinon rien ne dit qu'il y a une suite.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .id_salt("choix-objets")
                .max_height((ui.available_height() - 48.).max(60.))
                .show(ui, |ui| {
                    self.objets(ui);
                    self.formes(ui);
                });
        });
        ui.horizontal_wrapped(|ui| {
            let attente = self.attente();
            adopter = ui
                .add_enabled(attente.is_none(), egui::Button::new(t.conserver_objets))
                .clicked();
            if let Some(raison) = attente {
                ui.label(raison);
            }
        });
        if adopter {
            return self.apres.take().map(Issue::Accepter);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{GenreMasque, ZoneMasque};
    fn prise(l: u32) -> Prise {
        Prise::image(&ImageRvba::new(l, l, [242, 22, 18, 255].repeat((l * l) as usize)).unwrap())
            .unwrap()
    }
    fn privee() -> Prise {
        let mut p = prise(80);
        p.document.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 5,
                y: 5,
                largeur: 20,
                hauteur: 12,
            }),
            motif: GenreMasque::Pixelisation { grain: 4 },
        });
        p
    }
    #[test]
    fn aucune_lecture_avant_la_verification_du_masque_et_aucun_original_modifie() {
        let avant = privee();
        let original = avant.document.clone();
        let c = Partage::depuis(Err("sans configuration".into()));
        let mut a = Actualisation::nouvelle(avant);
        let ctx = egui::Context::default();
        a.recevoir(Ok(prise(160)), &c, &ctx);
        assert!(a.masque_en_attente());
        a.suivre(&ctx, &c);
        assert!(a.lecture.is_none());
        let b = a.apres.as_ref().unwrap();
        assert_eq!(a.echelle, 2.);
        assert_eq!(b.rendu(true).unwrap().pixel(11, 11), [0, 0, 0, 255]);
        assert_eq!(
            b.origine().unwrap().image().pixel(11, 11),
            [242, 22, 18, 255]
        );
        a.verifies[0] = true;
        a.deplacer(Point::new(72., 74.));
        assert!(a.masque_en_attente());
        assert_eq!(a.avant.document, original);
        a.recevoir(Err("capture absente".into()), &c, &ctx);
        assert!(a.apres.is_none());
    }
    /// Le décalage d'ensemble se propose dans les pixels de la nouvelle image, où vivent les
    /// objets : à une autre densité, il n'est pas celui de l'ancienne.
    #[test]
    fn le_decalage_d_ensemble_suit_la_densite() {
        let points: Vec<_> = (0..40usize)
            .map(|i| (4 + (i * 37) % 80, 4 + (i * 53) % 80))
            .collect();
        let vue = |k: usize, dx: usize, dy: usize| {
            let cote = 100 * k;
            let mut p = [12, 13, 14, 255u8].repeat(cote * cote);
            for (x, y) in &points {
                for i in 0..k * k {
                    let (x, y) = ((x + dx) * k + i % k, (y + dy) * k + i / k);
                    p[(y * cote + x) * 4] = 250;
                }
            }
            let image = ImageRvba::new(cote as u32, cote as u32, p)
                .unwrap()
                .avec_densite(ccraft_coeur::Densite::depuis_ppp(96. * k as f64));
            Prise::image(&image).unwrap()
        };
        for (a, b, k, attendu) in [
            (vue(1, 0, 0), vue(1, 3, 2), 1., (3, 2)),
            (vue(1, 0, 0), vue(2, 3, 2), 2., (6, 4)),
            (vue(2, 0, 0), vue(1, 3, 2), 0.5, (3, 2)),
        ] {
            assert_eq!(analyser(a, b, k, None).unwrap().translation, Some(attendu));
        }
    }

    /// 103.1 : « Créer la révision » ne reste jamais gris sans dire ce qui manque.
    #[test]
    fn la_revision_dit_ce_qu_elle_attend() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let ctx = egui::Context::default();
        let t = &tr().actualisation;
        let mut avant = privee();
        for x in [20., 60.] {
            avant.document.annotations.push(Annotation::Etape {
                numero: 1,
                centre: Point::new(x, 60.),
                taille: 12.,
                forme: ccraft_coeur::FormeEtape::Cercle,
                couleur: ccraft_coeur::Couleur::opaque(0, 0, 0),
                ombre: false,
            });
        }
        let mut a = Actualisation::nouvelle(avant);
        a.recevoir(Ok(prise(80)), &c, &ctx);
        assert_eq!(a.attente(), Some((t.reste_a_verifier)(3)));
        a.verifies = vec![true, true, false];
        assert_eq!(a.attente(), Some((t.reste_a_verifier)(1)));
        a.verifies = vec![true; 3];
        assert_eq!(a.attente().as_deref(), Some(t.chercher));
        a.analyse = Some(Analyse {
            placements: vec![],
            indices: vec![],
            ocr: false,
            translation: None,
        });
        assert_eq!(a.attente(), None);
        a.legende = Some(String::new());
        a.apres.as_mut().unwrap().prive = true;
        assert_eq!(a.attente().as_deref(), Some(t.prive));
    }
    #[test]
    fn une_capture_privee_ne_change_pas_de_statut_en_changeant_de_source() {
        let mut p = prise(80);
        p.prive = true;
        let c = Partage::depuis(Err("sans configuration".into()));
        let mut a = Actualisation::nouvelle(p);
        a.recevoir(Ok(prise(80)), &c, &egui::Context::default());
        assert!(a.apres.unwrap().prive);
    }
}
