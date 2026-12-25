//! Atelier temporaire de la bibliothèque. Ni l'historique de capture ni
//! les destinations automatiques ne reçoivent les échantillons.
mod demo;
pub(crate) mod direct;
mod exemple;
mod retenue;
mod session;
mod sorties;
#[cfg(test)]
mod tests;
mod vue;

use crate::{
    capture::ciblee::{self, Cible},
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    langue::tr,
};
use ccraft_coeur::{ImageRvba, RectPx, SortieDeLImage, instant::*};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use session::{Mode, Programme, Session};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
type Resultat<T> = Result<T, String>;

fn erreur(e: Refus) -> String {
    let t = &tr().instant;
    match e {
        Refus::Limite => t.limite,
        Refus::Temoin => t.manque,
        Refus::Taille => t.perdu,
        _ => t.invalide,
    }
    .into()
}
fn probleme(e: Probleme) -> String {
    match e {
        Probleme::Refus(r) => erreur(r),
        Probleme::Lecture(e) => e,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Onglet {
    #[default]
    Prise,
    Film,
    Regle,
    Sequence,
    Demo,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Outil {
    #[default]
    Zone,
    Ignorer,
    Masque,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sortie {
    Png,
    Ticket,
    Guide,
    Animation,
    DossierDemo,
    Regle,
    Ouvrir,
}
struct Analyse {
    reponse: mpsc::Receiver<Resultat<Vec<usize>>>,
    annule: Arc<AtomicBool>,
}
impl Drop for Analyse {
    fn drop(&mut self) {
        self.annule.store(true, Ordering::Release)
    }
}

#[derive(Default)]
pub struct Atelier {
    generation: u64,
    fenetres: Vec<Cible>,
    cible: Option<Cible>,
    programme: Programme,
    session: Option<Session>,
    demo: demo::Demo,
    gestes: Vec<ccraft_coeur::instant::demo::Geste>,
    fin_demo: Option<u64>,
    limiter: bool,
    suivre_souris: bool,
    film: Film,
    dimensions: Option<[u32; 2]>,
    temoin: Option<Arc<ImageRvba>>,
    regle: Regle,
    evenements: Vec<usize>,
    analyse: Option<Analyse>,
    courant: usize,
    sequence: [Option<usize>; 3],
    valide: bool,
    onglet: Onglet,
    outil: Outil,
    exemple: bool,
    protege: bool,
    donnees: Option<Box<exemple::Travail>>,
    vue: vue::Affichage,
    message: String,
    dialogue: Option<Dialogue<Sortie>>,
    retenue: retenue::Retenue,
}
impl Atelier {
    pub fn nouveau(c: &Partage) -> Self {
        Self {
            generation: c.generation(),
            ..Default::default()
        }
    }
    fn lister() -> Vec<Cible> {
        // Le banc graphique lance explicitement --factice. Aucune fenêtre du
        // bureau ne peut être énumérée ni substituée à cette source synthétique.
        if std::env::args_os().any(|a| a == "--factice") {
            return vec![Cible {
                id: String::new(),
                pid: 0,
                application: tr().instant.exemple.into(),
                titre: tr().instant.transfert.into(),
                cadre: [0., 0., 800., 278.],
            }];
        }
        ciblee::lister()
    }
    /// Ce qui se dit d'une liste qu'on vient d'actualiser.
    fn constat(fenetres: &[Cible], refus: Option<String>) -> String {
        if fenetres.is_empty() {
            refus.unwrap_or_else(|| tr().instant.perdu.into())
        } else {
            String::new()
        }
    }
    fn choisir(&mut self, i: usize) {
        self.courant = i;
        self.vue.aller = true;
        if !matches!(self.onglet, Onglet::Sequence | Onglet::Demo) || self.sequence[1].is_none() {
            self.sequence = self.film.sequence(i);
            self.valide = false;
        }
    }
    fn invalider(&mut self) {
        self.demo = demo::Demo::default();
        self.vue = vue::Affichage::default();
        self.analyse = None;
        self.valide = false;
        self.message.clear();
        self.evenements.clear();
    }
    fn remplacer(&mut self, film: Film, i: usize) {
        self.retenue = Default::default();
        self.protege = false;
        self.invalider();
        self.gestes.clear();
        self.fin_demo = None;
        self.limiter = false;
        self.film = film;
        self.sequence = self.film.sequence(i);
        self.choisir(i);
    }
    fn simuler(&mut self, c: &Partage, ctx: &egui::Context) {
        let film = self.film.clone();
        let regle = self.regle.clone();
        let temoin = self.temoin.clone();
        let langue = c.langue_du_texte();
        let (tx, rx) = mpsc::channel();
        let fin = Arc::new(AtomicBool::new(false));
        self.analyse = Some(Analyse {
            reponse: rx,
            annule: fin.clone(),
        });
        self.evenements.clear();
        self.message.clear();
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let resultat = film
                .rejouer_jusqua(
                    &regle,
                    temoin.as_deref(),
                    |im| session::lire(im, langue.as_deref()),
                    || fin.load(Ordering::Acquire),
                )
                .map_err(probleme);
            let _ = tx.send(resultat);
            ctx.request_repaint_of(hote);
        });
    }
    fn recevoir(&mut self) {
        let Some(a) = &self.analyse else { return };
        let resultat = match a.reponse.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(tr().instant.invalide.into()),
            Ok(r) => r,
        };
        self.analyse = None;
        match resultat {
            Ok(v) => {
                if let Some(&i) = v.first() {
                    self.choisir(i)
                } else {
                    self.message = tr().instant.aucune.into()
                }
                self.evenements = v;
            }
            Err(e) => self.message = e,
        }
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        if c.profils().confidentiel() || self.generation != c.generation() {
            return false;
        }
        if self.question(ui) {
            return false;
        }
        if let Some(mut atelier) = self.donnees.take() {
            let depuis_film = self.film.nombre() > 0;
            match atelier.afficher(ui, c, self.generation) {
                exemple::Suite::Fermer => return depuis_film,
                exemple::Suite::Continuer => self.donnees = Some(atelier),
                exemple::Suite::Film(a) => {
                    atelier.demo = Some(a);
                    self.donnees = Some(atelier);
                }
            }
            return true;
        }
        if self.session.is_some() {
            self.suivre(ui, c);
            return true;
        }
        self.recevoir();
        if let Some((action, Some(p))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            self.sortir(c, action, &p);
        }
        let mut continuer = true;
        ui.add_enabled_ui(self.dialogue.is_none(), |ui| {
            continuer = self.contenu(ui, c)
        });
        continuer
    }
    fn sortir(&mut self, c: &Partage, action: Sortie, p: &Path) {
        self.message = match self.executer(c, action, p) {
            Ok(()) => {
                self.noter_la_sortie(action);
                let t = &tr().instant;
                if action == Sortie::Ouvrir {
                    t.charge
                } else {
                    t.succes
                }
                .into()
            }
            Err(e) => e,
        };
    }
    // Une série fictive rend l'atelier accessible sans ouvrir la capture du
    // système. Les pixels et l'OCR suivent ensuite le même chemin que les prises.
    fn film_exemple() -> Resultat<Film> {
        Self::transfert(false)
    }
    fn transfert(court: bool) -> Resultat<Film> {
        use ccraft_coeur::{Alignement, Annotation, Couleur, Graisse, Point};
        let t = &tr().instant;
        let mut film = Film::default();
        let rouge = Couleur::opaque(181, 33, 50);
        let bleu = Couleur::opaque(26, 52, 90);
        let etats = if court {
            [
                (0, 900, 12, t.envoi),
                (1000, 1900, 31, t.envoi),
                (2000, 2300, 49, t.envoi),
                (2400, 2700, 68, t.alerte),
                (2800, 5000, 68, t.reprise),
            ]
        } else {
            [
                (0, 800, 12, t.envoi),
                (1000, 1800, 31, t.envoi),
                (2000, 2800, 49, t.envoi),
                (3000, 4000, 68, t.alerte),
                (4200, 5000, 68, t.reprise),
            ]
        };
        for (ms, fin, pct, legende) in etats {
            let mut pixels = [248, 250, 255, 255].repeat(800 * 278);
            let incident = ms == if court { 2400 } else { 3000 };
            let mut bande = |y: usize, h: usize, l: usize, c: [u8; 4]| {
                for ligne in y..y + h {
                    for pixel in pixels[(ligne * 800 + 36) * 4..(ligne * 800 + 36 + l) * 4]
                        .as_chunks_mut::<4>()
                        .0
                    {
                        pixel.copy_from_slice(&c)
                    }
                }
            };
            bande(148, 7, 728, [215, 222, 238, 255]);
            bande(148, 7, 728 * pct / 100, [24, 112, 224, 255]);
            bande(
                180,
                72,
                728,
                if incident {
                    [255, 226, 228, 255]
                } else {
                    [228, 237, 251, 255]
                },
            );
            let mut p = crate::actualisation::Prise::image(
                &ImageRvba::new(800, 278, pixels).map_err(|e| e.to_string())?,
            )?;
            let mut texte = |x, y, texte, taille, couleur| {
                p.document.annotations.push(Annotation::Texte {
                    position: Point::new(x, y),
                    texte,
                    taille,
                    couleur,
                    graisse: Graisse::Grasse,
                    contour: None,
                    fond: None,
                    pointe: None,
                    alignement: Alignement::Gauche,
                    forme: None,
                    queue: None,
                    bord: None,
                    ombre: false,
                    rotation: 0.,
                })
            };
            texte(36., 20., t.transfert.into(), 34., bleu);
            texte(
                if court && ms >= 2800 { 358. } else { 36. },
                86.,
                t.archive.into(),
                26.,
                bleu,
            );
            texte(678., 86., format!("{pct} %"), 26., bleu);
            let phrase = if incident {
                format!("{legende}   E42")
            } else {
                legende.into()
            };
            texte(55., 199., phrase, 28., if incident { rouge } else { bleu });
            let i = Arc::new(
                p.origine()?
                    .aplatir(&p.document)
                    .map_err(|e| e.to_string())?,
            );
            for ms in (ms..=fin).step_by(if court { 100 } else { 200 }) {
                film.ajouter_arc(ms, i.clone(), 5000).map_err(erreur)?
            }
        }
        Ok(film)
    }
    fn exemple_demo(&mut self) -> Resultat<()> {
        let film = Self::transfert(true)?;
        self.cible = None;
        self.fenetres.clear();
        self.dimensions = Some([800, 278]);
        self.exemple = true;
        self.temoin = None;
        self.regle = Regle {
            zone: Some(RectPx {
                x: 36,
                y: 180,
                largeur: 728,
                hauteur: 72,
            }),
            masques: vec![RectPx {
                x: 28,
                y: 76,
                largeur: 314,
                hauteur: 60,
            }],
            ..Default::default()
        };
        self.remplacer(film, 3);
        self.onglet = Onglet::Demo;
        Ok(())
    }
    fn demonstration(&mut self) -> Resultat<()> {
        let film = Self::film_exemple()?;
        self.cible = None;
        self.fenetres.clear();
        self.dimensions = Some([800, 278]);
        self.exemple = true;
        self.temoin = None;
        self.regle = Regle {
            critere: Critere::Couleur,
            couleur: [255, 226, 228],
            tolerance: 4,
            zone: Some(RectPx {
                x: 36,
                y: 180,
                largeur: 728,
                hauteur: 72,
            }),
            ..Default::default()
        };
        self.remplacer(film, 3);
        self.onglet = Onglet::Regle;
        Ok(())
    }
}
