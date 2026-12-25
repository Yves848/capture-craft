//! Une nouvelle prise reste en mémoire le temps de revoir les objets. Les
//! recherches lisent les rendus masqués et recadrés, sans cadres décoratifs.
mod formes;
mod libelles;
use crate::{
    appli::partage,
    composants::fixe,
    configuration::Partage,
    dialogues::{self, Dialogue, Place},
    formulaire::{Decimales, a_la_virgule},
    langue::tr,
    modele,
    plateforme::{self, PPP_DE_BASE},
    selection::{DerniereZone, Reprise},
    volante::Volante,
};
use ccraft_coeur::{
    Annotation, Densite, Document, ImageRvba, OrigineChargee, Point, Provenance, RectPx,
    SortieDeLImage,
    actualisation::{self, Proposition},
    echelle::{self, Echelle, Mesuree},
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use std::{
    collections::BTreeMap,
    sync::{Arc, mpsc},
};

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
    fn reprise(&self) -> Reprise {
        Reprise::de(self.zone.clone(), &self.document.origine)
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
        Self::image(&*crate::comparaison::Source::pour_une_neuve(p, c)?)
    }

    /// Une capture à 1× n'écrit pas sa densité (ADR 0028). Celle dont on connaît l'écran l'a
    /// donc à 1× ; d'une image venue d'ailleurs, on ne sait rien.
    fn mesuree(&self) -> Result<Mesuree, String> {
        let mut m = Mesuree::from(self.origine()?.image());
        if self.zone.is_some() {
            m.densite = m.densite.or(Densite::depuis_ppp(PPP_DE_BASE));
        }
        Ok(m)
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

struct Analyse {
    suivi: actualisation::Suivi,
    /// Les positions proposées pour chaque annotation.
    indices: Vec<Vec<Proposition>>,
    /// Les libellés que l'étape désigne ou cite, et qui ont changé.
    renommes: Vec<actualisation::Renomme>,
    ocr: bool,
    translation: Option<(i32, i32)>,
}
fn analyser(
    a: Prise,
    b: Prise,
    k: f32,
    consigne: Option<&str>,
    langue: Option<&str>,
) -> Result<Analyse, String> {
    let avant = a.rendu(true)?;
    let apres = b.rendu(true)?;
    let ocr_a = crate::lecture::lire_avec_les_boutons(&avant, langue);
    let ocr_b = crate::lecture::lire_avec_les_boutons(&apres, langue);
    let ocr = ocr_a.is_ok() && ocr_b.is_ok();
    let (a_texte, b_texte) = (ocr_a.unwrap_or_default(), ocr_b.unwrap_or_default());
    let ancien = a.document.zone_gardee();
    let nouveau = b.document.zone_gardee();
    let indices = a
        .document
        .annotations
        .iter()
        .map(|objet| {
            if objet.est_un_masque() {
                return vec![];
            }
            let Some(mut p) = actualisation::cible(objet) else {
                return vec![];
            };
            p.x -= ancien.x as f32;
            p.y -= ancien.y as f32;
            if !(0.0..avant.largeur() as f32).contains(&p.x)
                || !(0.0..avant.hauteur() as f32).contains(&p.y)
            {
                return vec![];
            }
            let (_, mut choix) =
                actualisation::chercher(p, (&avant, &a_texte), (&apres, &b_texte), k);
            for proposition in &mut choix {
                proposition.point.x += nouveau.x as f32;
                proposition.point.y += nouveau.y as f32;
            }
            choix
        })
        .collect();
    let regles = ccraft_coeur::comparaison::Regles {
        calage: ccraft_coeur::comparaison::Calage::Automatique,
        ..Default::default()
    };
    let translation = ccraft_coeur::comparaison::comparer(&avant, &apres, &regles)
        .ok()
        .filter(|b| b.facteur() == k)
        // Mesuré sur l'ancienne image, appliqué sur la nouvelle.
        .map(|b| [b.transformation.dx, b.transformation.dy].map(|d| (d as f32 * k) as i32))
        .map(|[dx, dy]| (dx, dy))
        .filter(|&t| t != (0, 0));
    let suivi = actualisation::suivre(
        &a.document,
        (&avant, &a_texte),
        &b.document,
        (&apres, &b_texte),
        k,
    );
    // Une seule des deux lectures ferait passer chaque libellé pour disparu.
    let renommes = if ocr {
        let cites: Vec<_> = (a.document.annotations.iter())
            .filter_map(libelles::texte)
            .chain(consigne)
            .collect();
        actualisation::renommes(&a.document, &cites, &a_texte, &b_texte, k)
    } else {
        vec![]
    };
    Ok(Analyse {
        suivi,
        indices,
        renommes,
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

/// Les échelles d'affichage courantes, d'un écran à l'autre.
const ECHELLES: [f32; 9] = [0.5, 0.75, 1., 1.25, 1.5, 1.75, 2., 2.5, 3.];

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
    /// L'annotation dont on tire une coordonnée : le geste entier ne fait qu'un pas.
    tiree: Option<usize>,
    vues: [Vue; 2],
    fichier: Option<Dialogue<()>>,
    recapturer: Option<Reprise>,
    lecture: Option<mpsc::Receiver<Result<Analyse, String>>>,
    analyse: Option<Analyse>,
    echelle: Echelle,
    /// Le document d'avant, posé sur la nouvelle image et pas encore mis à l'échelle.
    modele: Option<Document>,
    pub rang: usize,
    verifies: Vec<bool>,
    pub legende: Option<String>,
    gardes: libelles::Gardes,
    /// La consigne avant et après l'écriture d'un nouveau libellé : il ne vaut que pour l'image
    /// où il a été lu.
    recrite: Option<[String; 2]>,
    pub titre: Option<String>,
    pub lot: bool,
    /// Les étapes et les langues qui montrent la même capture : elles aussi sont à revoir.
    pub usages: Vec<String>,
    /// La forme survolée dans la liste, à sa place d'avant et à celle d'après.
    montree: Option<[Option<Point>; 2]>,
    erreur: Option<String>,
    avis: Option<&'static str>,
}

impl Actualisation {
    pub fn nouvelle(avant: Prise) -> Self {
        Self {
            avant,
            apres: None,
            initial: vec![],
            annuler: vec![],
            tiree: None,
            vues: Default::default(),
            fichier: None,
            recapturer: None,
            lecture: None,
            analyse: None,
            echelle: Echelle {
                k: 1.,
                sure: true,
                meme_cadrage: true,
            },
            modele: None,
            rang: 0,
            verifies: vec![],
            legende: None,
            gardes: Default::default(),
            recrite: None,
            titre: None,
            lot: false,
            usages: vec![],
            montree: None,
            erreur: None,
            avis: None,
        }
    }

    pub fn demande_de_prise(&mut self) -> Option<Reprise> {
        self.recapturer.take()
    }

    #[cfg(test)]
    pub fn acceptable(&self) -> bool {
        self.apres.is_some() && self.attente().is_none()
    }

    /// Dit pourquoi la fenêtre ne s'est pas fermée. Pas une erreur : elle interdirait
    /// d'accepter la prise, ce que l'avis demande.
    pub fn avertir(&mut self, avis: &'static str) {
        self.avis = Some(avis);
    }

    /// Une nouvelle prise est là, que rien n'a encore écrite.
    pub fn prise_recue(&self) -> bool {
        self.apres.is_some()
    }

    /// L'analyse des cibles reste en cours tant que l'essai garde ce qui est rendu : sans cela,
    /// ce que montre l'écran dépend de la vitesse de la machine.
    #[cfg(test)]
    pub(crate) fn retenir_l_analyse(&mut self) -> impl Sized + use<> {
        let (envoi, recu) = mpsc::channel();
        self.lecture = Some(recu);
        envoi
    }
    pub fn recevoir(&mut self, prise: Result<Prise, String>, c: &Partage, ctx: &egui::Context) {
        self.apres = None;
        self.erreur = None;
        self.avis = None;
        self.lecture = None;
        self.analyse = None;
        self.vues[1] = Vue::default();
        self.annuler.clear();
        self.gardes.clear();
        if let Some([avant, apres]) = self.recrite.take()
            && self.legende.as_ref() == Some(&apres)
        {
            self.legende = Some(avant);
        }
        self.rang = 0;
        if let Err(e) = prise.and_then(|p| self.preparer(p, c, ctx)) {
            self.erreur = Some(e);
        }
    }

    fn preparer(&mut self, mut b: Prise, c: &Partage, ctx: &egui::Context) -> Result<(), String> {
        b.prive |= self.avant.prive || c.profils().confidentiel();
        let mut d = self.avant.document.clone();
        d.provenance = b.document.provenance.take();
        d.origine = b.document.origine.clone();
        self.echelle = echelle::echelle(self.avant.mesuree()?, b.mesuree()?);
        b.document = self.adapte(&d, self.echelle)?;
        self.modele = Some(d);
        self.initial = b.document.annotations.clone();
        self.verifies = vec![false; self.initial.len()];
        self.rang = self
            .initial
            .iter()
            .position(Annotation::est_un_masque)
            .unwrap_or(0);
        self.apres = Some(b);
        ctx.request_repaint();
        Ok(())
    }

    fn adapte(&self, modele: &Document, e: Echelle) -> Result<Document, String> {
        let mut d = modele.clone();
        actualisation::adapter(&mut d, e.k);
        if e.meme_cadrage {
            actualisation::border(&mut d);
        }
        d.valider().map_err(|e| e.to_string())?;
        Ok(d)
    }

    /// L'auteur a le dernier mot sur l'échelle. Les places et les textes déjà corrigés restent ;
    /// tout est à revérifier, puisque tout a changé de taille.
    fn mettre_a_l_echelle(&mut self, k: f32) -> Result<(), String> {
        let (Some(modele), Some(b)) = (&self.modele, &self.apres) else {
            return Ok(());
        };
        let choisie = Echelle {
            k,
            sure: true,
            meme_cadrage: echelle::se_recouvrent(self.avant.mesuree()?, b.mesuree()?, k),
        };
        let mut d = self.adapte(modele, choisie)?;
        let initial = d.annotations.clone();
        let taille = (d.origine.largeur, d.origine.hauteur);
        for ((objet, avant), pose) in d
            .annotations
            .iter_mut()
            .zip(&self.initial)
            .zip(&b.document.annotations)
        {
            if avant != pose {
                reporter(objet, pose, taille);
            }
        }
        self.echelle = choisie;
        self.initial = initial;
        self.verifies = vec![false; self.initial.len()];
        self.annuler.clear();
        self.lecture = None;
        self.analyse = None;
        self.vues[1] = Vue::default();
        if let Some(b) = &mut self.apres {
            b.document = d;
        }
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
        } else if self.lecture.is_some() || (self.analyse.is_none() && self.a_analyser()) {
            Some(t.chercher.into())
        } else if let Some(r) = self.a_decider().next() {
            Some((t.libelle_a_decider)(&r.ancien))
        } else {
            b.document.valider().err().map(|e| e.to_string())
        }
    }

    /// Il y a des annotations à replacer, ou une consigne qui peut citer un libellé changé.
    fn a_analyser(&self) -> bool {
        !self.initial.iter().all(Annotation::est_un_masque)
            || self.legende.as_ref().is_some_and(|l| !l.trim().is_empty())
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
            || !(self.a_analyser() || self.avant.document.illustration.is_some())
        {
            return;
        }
        let Some(apres) = self.apres.clone() else {
            return;
        };
        let (envoi, recu) = mpsc::channel();
        let a = self.avant.clone();
        let k = self.echelle.k;
        let langue = c.langue_du_texte();
        let consigne = self.legende.clone();
        let id = ctx.viewport_id();
        let ctx = ctx.clone();
        let travail = std::thread::Builder::new()
            .name("cibles".into())
            .spawn(move || {
                let lue = analyser(a, apres, k, consigne.as_deref(), langue.as_deref());
                let _ = envoi.send(lue);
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
        let ancien = std::mem::replace(objet, a);
        if self.tiree != Some(self.rang) {
            self.annuler.push((self.rang, ancien));
        }
        self.verifies[self.rang] = false;
        self.vues[1] = Vue::default();
    }
    fn deplacer(&mut self, point: Point) {
        let Some(b) = &self.apres else { return };
        let Some(objet) = b.document.annotations.get(self.rang) else {
            return;
        };
        let taille = (b.document.origine.largeur, b.document.origine.hauteur);
        let mut a = objet.clone();
        viser(&mut a, point, taille);
        self.remplacer(a);
    }
}

/// Amène la cible d'un objet sur ce point. Une flèche garde son départ : c'est sa pointe qui
/// se trompe.
fn viser(a: &mut Annotation, point: Point, taille: (u32, u32)) {
    let Some(p) = actualisation::cible(a) else {
        return;
    };
    match a {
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
        _ => *a = modele::deplacee(a, point.x - p.x, point.y - p.y, taille),
    }
}

/// Reprend d'un objet corrigé par l'auteur sa cible, son texte et la place de sa lentille.
fn reporter(objet: &mut Annotation, pose: &Annotation, taille: (u32, u32)) {
    if let Some(p) = actualisation::cible(pose) {
        viser(objet, p, taille);
    }
    match (objet, pose) {
        (Annotation::Texte { texte, .. }, Annotation::Texte { texte: ecrit, .. }) => {
            texte.clone_from(ecrit)
        }
        (Annotation::Loupe { centre, .. }, Annotation::Loupe { centre: choisi, .. }) => {
            *centre = *choisi
        }
        _ => {}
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
                self.recapturer = Some(self.avant.reprise());
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            if self.avant.zone.is_some() && ui.button(t.choix_zone).clicked() {
                self.recapturer = Some(Reprise {
                    zone: None,
                    ..self.avant.reprise()
                });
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
        for texte in self.erreur.as_deref().into_iter().chain(self.avis) {
            ui.colored_label(crate::apparence::jetons().erreur, texte);
        }
        if self.avant.document.annotations.is_empty() {
            ui.label(t.original_seul);
        }
        self.taille(ui);
        action
    }

    /// Ce qui a changé de taille, et l'échelle des objets, que l'auteur peut toujours reprendre.
    fn taille(&mut self, ui: &mut egui::Ui) {
        let t = &tr().actualisation;
        let Some(b) = &self.apres else { return };
        let (a, d) = (&self.avant.document.origine, &b.document.origine);
        let e = self.echelle;
        let change = a.largeur != d.largeur || a.hauteur != d.hauteur;
        if !change && e.sure && e.k == 1. {
            return;
        }
        let nom = |k: f32| format!("×{}", a_la_virgule(k));
        let mut k = e.k;
        ui.horizontal_wrapped(|ui| {
            if change {
                ui.label(format!(
                    "{}  {} × {} → {} × {}",
                    t.taille_change, a.largeur, a.hauteur, d.largeur, d.hauteur
                ));
            }
            let titre = ui.label(t.echelle);
            let mut valeurs = ECHELLES.to_vec();
            if !valeurs.contains(&k) {
                valeurs.push(k);
                valeurs.sort_by(f32::total_cmp);
            }
            egui::ComboBox::from_id_salt("echelle-des-objets")
                .selected_text(nom(k))
                .width(70.)
                // Toutes d'un coup : ×2, le choix courant, se cachait sous la liste.
                .height(400.)
                .show_ui(ui, |ui| {
                    for v in valeurs {
                        ui.selectable_value(&mut k, v, nom(v));
                    }
                })
                .response
                .labelled_by(titre.id);
            if !e.sure {
                ui.label(t.echelle_a_verifier);
            }
        });
        if k != e.k {
            self.erreur = self.mettre_a_l_echelle(k).err();
        }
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
        let mut tire = false;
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
        fixe(ui, "place-de-l-objet", |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(mut pt) = actualisation::cible(&objet) {
                    ui.label(t.cible);
                    let x = ui.add(
                        egui::DragValue::new(&mut pt.x)
                            .prefix("x ")
                            .speed(1.)
                            .decimales(),
                    );
                    let y = ui.add(
                        egui::DragValue::new(&mut pt.y)
                            .prefix("y ")
                            .speed(1.)
                            .decimales(),
                    );
                    if x.changed() || y.changed() {
                        poser = Some(pt);
                    }
                    tire = x.dragged() || y.dragged();
                }
                if let Annotation::Loupe { centre, .. } = &mut modifie {
                    ui.label(t.lentille);
                    for (nom, v) in [("x ", &mut centre.x), ("y ", &mut centre.y)] {
                        tire |= ui
                            .add(egui::DragValue::new(v).prefix(nom).decimales())
                            .dragged();
                    }
                }
                ui.label(t.replacer);
            });
        });
        if let Some(choix) = self.analyse.as_ref().and_then(|a| a.indices.get(self.rang))
            && !masque
        {
            let actuelle = actualisation::cible(&objet);
            ui.horizontal_wrapped(|ui| {
                if choix.is_empty() {
                    ui.label(t.aucune_cible);
                } else {
                    ui.label(t.choix);
                }
                for (i, candidat) in choix.iter().enumerate() {
                    let p = candidat.point;
                    if candidat.renomme {
                        ui.colored_label(j.lien, t.renomme);
                    }
                    let prise = actuelle.is_some_and(|c| (c.x - p.x).hypot(c.y - p.y) < 1.);
                    let coche = if prise { "✓ " } else { "" };
                    let nom = match &candidat.libelle {
                        Some(libelle) => libelle.clone(),
                        None => format!("{} {}", t.position, i + 1),
                    };
                    let nom = format!("{coche}{nom} · ({:.0}, {:.0})", p.x, p.y);
                    let bouton = egui::Button::selectable(prise, nom).frame_when_inactive(true);
                    if ui.add(bouton).clicked() && !prise {
                        poser = Some(p);
                    }
                }
            });
        }
        if let Annotation::Texte { texte, .. } = &mut modifie {
            ui.add(
                egui::TextEdit::multiline(texte)
                    .id_salt("texte-de-l-objet")
                    .desired_rows(1)
                    .desired_width(f32::INFINITY),
            );
        }
        let modifiee = modifie != objet;
        if modifiee {
            self.remplacer(modifie);
        }
        if let Some(p) = poser {
            self.deplacer(p);
        }
        // Le premier déplacement du geste a gardé la place de départ.
        let commence = self.tiree == Some(self.rang) || modifiee || poser.is_some();
        self.tiree = (tire && commence).then_some(self.rang);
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
                    let point = match self.montree {
                        Some(places) => places[i],
                        None => prise
                            .document
                            .annotations
                            .get(self.rang)
                            .and_then(actualisation::cible),
                    };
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
                        .id_salt("consigne")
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
                    self.libelles(ui);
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
    /// Le document de la capture choisie ne suit pas la nouvelle prise : ce qu'il retenait se
    /// refuse avant, sinon plus rien ne l'arrêterait à la sortie.
    #[test]
    fn une_capture_retenue_ne_sort_pas_en_devenant_une_nouvelle_prise() {
        let racine =
            std::env::temp_dir().join(format!("ccraft-prise-retenue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let [illustree, pixelisee] = crate::comparaison::captures_a_retenir(&racine);
        let c = Partage::depuis(Ok(racine.join("reglages.json")));
        let refus = |p, c: &Partage| Prise::fichier(p, c).map(drop).err();
        assert_eq!(refus(&illustree, &c), Some(tr().illustration.revoir.into()));
        assert_eq!(refus(&pixelisee, &c), None);
        let mut bloquant = ccraft_coeur::Configuration::default();
        let actif = bloquant.profils.actif;
        bloquant.profils.liste[actif].partage.pixelisation = true;
        c.appliquer(bloquant).unwrap();
        let exige = tr().partage.verification_requise.to_owned();
        assert_eq!(refus(&pixelisee, &c), Some(exige));
        std::fs::remove_dir_all(&racine).unwrap();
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
        assert_eq!(a.echelle.k, 2.);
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
            assert_eq!(
                analyser(a, b, k, None, None).unwrap().translation,
                Some(attendu)
            );
        }
    }

    /// Un écran avec un bouton bleu écrit en blanc, tel qu'une application le dessine.
    fn ecran(bouton: &str) -> Prise {
        let mut p = Prise::image(&ImageRvba::new(520, 260, [255; 520 * 260 * 4].to_vec()).unwrap())
            .unwrap();
        let texte = |x: f32, y: f32, texte: &str, couleur: &str| {
            serde_json::json!({ "type": "texte", "position": [x, y], "texte": texte,
                "taille": 16.0, "couleur": couleur, "graisse": "grasse" })
        };
        for a in [
            texte(60., 30., "Factures", "#1d2433"),
            texte(60., 180., "Montant", "#1d2433"),
            serde_json::json!({ "type": "rectangle", "fond": "#1c63e4",
                "zone": { "x": 300., "y": 60., "largeur": 170., "hauteur": 44. } }),
            texte(334., 72., bouton, "#ffffff"),
        ] {
            p.document
                .annotations
                .push(serde_json::from_value(a).unwrap());
        }
        Prise::image(&p.origine().unwrap().aplatir(&p.document).unwrap()).unwrap()
    }

    /// 120.3 : le bouton s'appelle autrement. L'ancien et le nouveau libellé se montrent, et la
    /// consigne qui le cite attend une décision.
    #[test]
    fn un_bouton_renomme_demande_une_decision_sur_la_consigne() {
        let (mut avant, apres) = (ecran("Exporter"), ecran("Enregistrer"));
        if let Err(e) = crate::lecture::lire_les_mots(&avant.rendu(true).unwrap(), None) {
            eprintln!("non éprouvé, le moteur ne lit pas : {e}");
            return;
        }
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "rectangle", "trace": { "couleur": "#e5484d", "epaisseur": 3.0 },
                "zone": { "x": 292., "y": 52., "largeur": 186., "hauteur": 60. }
            }))
            .unwrap(),
        );
        let c = Partage::depuis(Err("vierge".into()));
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut a = Actualisation::nouvelle(avant.clone());
        a.legende = Some("Clique sur Exporter.".into());
        a.recevoir(Ok(apres.clone()), &c, &egui::Context::default());
        a.lecture = None;
        let consigne = a.legende.clone();
        a.analyse = Some(analyser(avant, apres, 1., consigne.as_deref(), None).unwrap());
        a.verifies = vec![true];
        assert!(
            a.attente().is_some(),
            "la consigne reste périmée en silence"
        );
        let t = &tr().actualisation;
        f.passe(vec![], |ui| a.libelles(ui));
        assert!(f.affiche(&(t.libelle_change)("Exporter", "Enregistrer")));
        // Garder un texte est une décision, elle aussi.
        let garder = (t.garder_libelle)("Exporter");
        let ecrire = (t.ecrire_libelle)("Enregistrer");
        f.cliquer(&garder, |ui| a.libelles(ui));
        assert_eq!(a.attente(), None);
        assert_eq!(a.legende.as_deref(), Some("Clique sur Exporter."));
        f.cliquer(t.revenir_au_choix, |ui| a.libelles(ui));
        assert!(a.attente().is_some());
        // Une consigne réécrite à la main se relit depuis le début.
        f.cliquer(&garder, |ui| a.libelles(ui));
        a.legende = Some("Pour exporter, clique sur Exporter.".into());
        assert!(a.attente().is_some());
        // Chaque citation se décide à part : ici, le verbe reste et le bouton change.
        f.cliquer(&garder, |ui| a.libelles(ui));
        assert!(a.attente().is_some());
        f.cliquer(&ecrire, |ui| a.libelles(ui));
        let decide = "Pour exporter, clique sur Enregistrer.";
        assert_eq!(a.legende.as_deref(), Some(decide));
        assert_eq!(a.attente(), None);
        f.passe(vec![], |ui| a.libelles(ui));
        assert!(!f.affiche(&garder));
        // Une autre image arrive : le libellé écrit venait de la précédente.
        a.recevoir(Ok(ecran("Exporter")), &c, &egui::Context::default());
        let rendue = "Pour exporter, clique sur Exporter.";
        assert_eq!(a.legende.as_deref(), Some(rendue));
        // Ce que l'auteur a tapé lui-même reste.
        a.legende = Some("Exporte la liste.".into());
        a.recevoir(Ok(ecran("Exporter")), &c, &egui::Context::default());
        assert_eq!(a.legende.as_deref(), Some("Exporte la liste."));
    }

    /// Tirer une coordonnée est un seul geste : « Annuler le déplacement » le défait d'un coup.
    #[test]
    fn une_coordonnee_tiree_ne_fait_qu_un_pas() {
        let mut avant = Prise::image(&page(&[(40, 40, 1)])).unwrap();
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 54.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        let c = Partage::depuis(Err("vierge".into()));
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut a = Actualisation::nouvelle(avant.clone());
        a.recevoir(Ok(avant), &c, &egui::Context::default());
        a.lecture = None;
        f.passe(vec![], |ui| a.objets(ui));
        let x = f.textes.iter().find(|t| t.texte.starts_with("x ")).unwrap();
        let depart = x.place.center();
        let bouton = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        f.passe(vec![egui::Event::PointerMoved(depart)], |ui| a.objets(ui));
        f.passe(vec![bouton(depart, true)], |ui| a.objets(ui));
        let mut ici = depart;
        for _ in 0..6 {
            ici.x += 10.;
            f.passe(vec![egui::Event::PointerMoved(ici)], |ui| a.objets(ui));
        }
        f.passe(vec![bouton(ici, false)], |ui| a.objets(ui));
        let place = |a: &Actualisation| {
            let b = a.apres.as_ref().unwrap();
            actualisation::cible(&b.document.annotations[0]).unwrap().x
        };
        assert!(place(&a) > 80., "{}", place(&a));
        assert_eq!(a.annuler.len(), 1);
        f.cliquer(tr().actualisation.retour, |ui| a.objets(ui));
        assert_eq!(place(&a), 54.);
    }

    /// 120.3 : de deux positions proposées, on voit laquelle est prise.
    #[test]
    fn la_position_prise_se_distingue_des_autres() {
        let mut avant = Prise::image(&page(&[(40, 40, 1)])).unwrap();
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 54.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        let apres = Prise::image(&page(&[(400, 230, 1), (240, 40, 1)])).unwrap();
        let c = Partage::depuis(Err("vierge".into()));
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut a = Actualisation::nouvelle(avant.clone());
        a.recevoir(Ok(apres.clone()), &c, &egui::Context::default());
        a.lecture = None;
        a.analyse = Some(analyser(avant, apres, 1., None, None).unwrap());
        f.passe(vec![], |ui| a.objets(ui));
        let positions = |f: &crate::composants::banc::Fenetre| -> Vec<String> {
            let textes = f.textes.iter().map(|t| t.texte.clone());
            textes
                .filter(|t| t.ends_with(')') && t.contains(", "))
                .collect()
        };
        let avant = positions(&f);
        assert_eq!(avant.len(), 2, "{avant:?}");
        assert!(avant.iter().all(|t| !t.starts_with('✓')));
        for i in [1, 0] {
            let texte = positions(&f)[i].clone();
            f.cliquer(&texte, |ui| a.objets(ui));
            let prises: Vec<_> = positions(&f).iter().map(|t| t.starts_with('✓')).collect();
            assert_eq!(prises, [i == 0, i == 1], "{:?}", positions(&f));
        }
    }

    fn unie(l: u32, h: u32, ppp: Option<f64>) -> Prise {
        let image = ImageRvba::new(l, h, [240, 242, 246, 255].repeat((l * h) as usize)).unwrap();
        Prise::image(&image.avec_densite(ppp.and_then(ccraft_coeur::Densite::depuis_ppp))).unwrap()
    }
    fn flechee(mut p: Prise) -> Prise {
        p.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 60.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        p
    }
    fn fleche(a: &Actualisation) -> (Point, f32) {
        match &a.apres.as_ref().unwrap().document.annotations[0] {
            Annotation::Fleche { vers, trace, .. } => (*vers, trace.epaisseur),
            a => panic!("{a:?}"),
        }
    }

    /// 103.6, 104.6 : la même zone, retracée à la main sur un écran à 2×, n'est jamais le
    /// double exact. Les objets suivent quand même la densité.
    #[test]
    fn les_objets_suivent_la_densite_d_une_zone_retracee_a_la_main() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let ctx = egui::Context::default();
        for (l, h) in [(1380, 822), (1380, 819), (1376, 826)] {
            let mut a = Actualisation::nouvelle(flechee(unie(690, 410, None)));
            a.recevoir(Ok(unie(l, h, Some(192.))), &c, &ctx);
            assert_eq!(fleche(&a), (Point::new(108., 120.), 8.), "{l} × {h}");
        }
    }

    /// 103.6 : quand rien ne dit l'échelle, l'auteur la choisit. Ce qu'il avait déjà corrigé
    /// reste, et tout est à revoir.
    #[test]
    fn l_auteur_reprend_l_echelle_sans_perdre_ses_corrections() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let ctx = egui::Context::default();
        let mut avant = flechee(unie(690, 410, None));
        let deux = avant.document.annotations[0].clone();
        avant.document.annotations.push(deux);
        let mut a = Actualisation::nouvelle(avant);
        // Deux images sans densité, et une zone bien plus grande.
        a.recevoir(Ok(unie(1500, 700, None)), &c, &ctx);
        assert_eq!(
            (fleche(&a), a.echelle.sure),
            ((Point::new(54., 60.), 4.), false)
        );
        a.rang = 1;
        a.deplacer(Point::new(300., 310.));
        a.verifies = vec![true; 2];
        a.mettre_a_l_echelle(2.).unwrap();
        assert_eq!(fleche(&a), (Point::new(108., 120.), 8.));
        let objets = &a.apres.as_ref().unwrap().document.annotations;
        assert!(
            matches!(&objets[1], Annotation::Fleche { de, vers, trace, .. }
                if *de == Point::new(300., 300.) && *vers == Point::new(300., 310.) && trace.epaisseur == 8.),
            "{objets:?}"
        );
        assert_eq!(a.verifies, [false; 2]);
        assert!(a.echelle.sure && a.annuler.is_empty());
    }

    /// 103.6 : la zone gardée d'une étape rognée suit une image de quelques pixels plus petite.
    #[test]
    fn un_rognage_jusqu_au_bord_suit_une_image_un_peu_plus_petite() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let mut avant = flechee(unie(690, 410, None));
        avant.document.rognage = Some(RectPx {
            x: 10,
            y: 10,
            largeur: 680,
            hauteur: 400,
        });
        let mut a = Actualisation::nouvelle(avant);
        a.recevoir(
            Ok(unie(1376, 816, Some(192.))),
            &c,
            &egui::Context::default(),
        );
        assert_eq!(a.erreur, None);
        let z = a.apres.as_ref().unwrap().document.zone_gardee();
        assert_eq!((z.x, z.y, z.largeur, z.hauteur), (20, 20, 1356, 796));
    }

    /// 112.2, ailleurs : « Objet coupé » apparaît au-dessus de la position dès qu'elle sort de
    /// l'image. Les chiffres suivants arrivent quand même dans le champ.
    #[test]
    fn une_position_se_tape_en_entier_quand_un_message_apparait() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let mut a = Actualisation::nouvelle(flechee(unie(690, 410, None)));
        a.recevoir(Ok(unie(690, 410, None)), &c, &egui::Context::default());
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut panneau = |ui: &mut egui::Ui| a.objets(ui);
        f.cliquer("54", &mut panneau);
        f.taper("1234", &mut panneau);
        assert!(f.affiche(tr().actualisation.coupure));
        assert_eq!(fleche(&a).0.x, 1234.);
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
            suivi: Default::default(),
            indices: vec![],
            renommes: vec![],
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

    /// Une page unie et un dessin par place : un damier irrégulier, propre à son `motif`.
    fn page(dessins: &[(u32, u32, u32)]) -> ImageRvba {
        let (l, h) = (480_u32, 300_u32);
        let mut pixels = [250, 251, 253, 255].repeat((l * h) as usize);
        for &(x, y, motif) in dessins {
            for v in 0..28 {
                for u in 0..28 {
                    let n = (u / 4 * 7 + v / 4 * 13 + motif * 5) * (motif + 3) % 11;
                    let i = (((y + v) * l + x + u) * 4) as usize;
                    let c = if n < 5 { [24, 86, 196] } else { [255; 3] };
                    pixels[i..i + 3].copy_from_slice(&c);
                }
            }
        }
        ImageRvba::new(l, h, pixels).unwrap()
    }
    fn textes(sortie: &egui::FullOutput) -> Vec<String> {
        fn lire(forme: &egui::Shape, vers: &mut Vec<String>) {
            match forme {
                egui::Shape::Text(t) => vers.push(t.galley.text().to_owned()),
                egui::Shape::Vec(formes) => formes.iter().for_each(|f| lire(f, vers)),
                _ => {}
            }
        }
        let mut v = vec![];
        for c in &sortie.shapes {
            lire(&c.shape, &mut v);
        }
        v
    }

    /// Une forme déménage à l'autre bout de l'écran, une disparaît, une reste, et la dernière
    /// couvre un aplat : le panneau dit laquelle est laquelle, et ce qui vient d'arriver.
    #[test]
    fn le_panneau_dit_ce_que_chaque_forme_est_devenue() {
        use ccraft_coeur::illustration::{Forme, Illustration, Objet};
        let mut avant = Prise::image(&page(&[(40, 40, 1), (120, 40, 2), (200, 40, 3)])).unwrap();
        let apres = Prise::image(&page(&[(400, 230, 1), (200, 40, 3), (60, 220, 6)])).unwrap();
        let forme = |id, x, y| {
            let cadre = RectPx {
                x,
                y,
                largeur: 28,
                hauteur: 28,
            };
            Objet::nouveau(id, cadre, Forme::Image, 2)
        };
        avant.document.illustration = Some(Illustration {
            objets: vec![
                forme(1, 40, 40),
                forme(2, 120, 40),
                forme(3, 200, 40),
                forme(4, 320, 140),
            ],
            ..Default::default()
        });
        let c = Partage::depuis(Err("sans configuration".into()));
        let ctx = egui::Context::default();
        crate::apparence::installer(&ctx);
        let mut a = Actualisation::nouvelle(avant.clone());
        a.usages = vec!["Étape 4 (EN)".into()];
        a.recevoir(Ok(apres), &c, &ctx);
        a.analyse = Some(analyser(avant, a.apres.clone().unwrap(), 1., None, None).unwrap());
        let mut sortie = ctx.run_ui(Default::default(), |ui| a.formes(ui));
        sortie.textures_delta.clear();
        let vus = textes(&sortie);
        let t = &tr().actualisation;
        for (rang, n) in [(0, 1), (1, 1), (3, 1), (4, 1)] {
            let attendu = format!("{} · {n}", t.bilan_formes[rang]);
            assert!(vus.contains(&attendu), "{attendu} manque : {vus:?}");
        }
        assert!(vus.contains(&t.forme_sans_indice.to_owned()));
        assert!(!vus.contains(&t.forme_non_cherchee.to_owned()));
        // Le dessin arrivé peut compter pour plusieurs éléments ; rien d'autre n'est neuf.
        let apparues = &a.analyse.as_ref().unwrap().suivi.apparues;
        let dessin = Rect::from_min_size(Pos2::new(60., 220.), Vec2::splat(28.)).expand(8.);
        assert!(!apparues.is_empty());
        for r in apparues {
            assert!(dessin.contains(Pos2::new(r.x as f32, r.y as f32)), "{r:?}");
        }
        let titre = format!("{} · {}", t.apparues, apparues.len());
        assert!(vus.contains(&titre), "{vus:?}");
        assert!(vus.iter().any(|v| v.ends_with("Étape 4 (EN)")), "{vus:?}");
    }

    /// Une flèche garde sa cible quand la commande est passée à l'autre bout de l'écran.
    #[test]
    fn la_cible_d_une_fleche_se_cherche_sur_tout_l_ecran() {
        let mut avant = Prise::image(&page(&[(40, 40, 1)])).unwrap();
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 54.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        let apres = Prise::image(&page(&[(400, 230, 1)])).unwrap();
        let r = analyser(avant, apres, 1., None, None).unwrap();
        let points: Vec<_> = r.indices[0].iter().map(|p| p.point).collect();
        assert_eq!(points, [Point::new(414., 244.)]);
    }

    /// Une position trouvée au dessin n'a pas de texte à montrer : son rang la nomme, et la
    /// police a tous ses signes.
    #[test]
    fn une_position_sans_texte_se_montre_par_un_signe_de_la_police() {
        let mut avant = Prise::image(&page(&[(40, 40, 1)])).unwrap();
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 54.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        let apres = Prise::image(&page(&[(400, 230, 1)])).unwrap();
        let ctx = egui::Context::default();
        crate::apparence::installer(&ctx);
        let mut a = Actualisation::nouvelle(avant.clone());
        a.recevoir(
            Ok(apres.clone()),
            &Partage::depuis(Err("vierge".into())),
            &ctx,
        );
        a.analyse = Some(analyser(avant, apres, 1., None, None).unwrap());
        let mut sortie = ctx.run_ui(Default::default(), |ui| a.objets(ui));
        sortie.textures_delta.clear();
        let vus = textes(&sortie);
        let position = vus.iter().find(|v| v.ends_with("(414, 244)")).unwrap();
        let police = egui::FontId::proportional(14.);
        let absents: String = position
            .chars()
            .filter(|c| !ctx.fonts_mut(|f| f.has_glyph(&police, *c)))
            .collect();
        assert_eq!(absents, "");
    }
}
