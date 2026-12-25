//! Une seule prise en vol, demandée par le panneau visible. Il n'existe pas de
//! boucle autonome capable de poursuivre l'acquisition après sa fermeture.
use super::*;
use ccraft_coeur::instant::demo::Geste;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Mode {
    #[default]
    Manuel,
    Auto,
    Differe,
    Rafale,
    Intervalle,
    Demo,
}
#[derive(Clone, Copy)]
pub(super) struct Programme {
    pub mode: Mode,
    pub secondes: u64,
    pub delai: u64,
    pub pas: u64,
    pub nombre: usize,
}
impl Default for Programme {
    fn default() -> Self {
        Self {
            mode: Mode::Manuel,
            secondes: 5,
            delai: 0,
            pas: 200,
            nombre: 5,
        }
    }
}
impl Programme {
    fn limite(self) -> Option<usize> {
        match self.mode {
            Mode::Differe => Some(1),
            Mode::Rafale | Mode::Intervalle => Some(self.nombre),
            _ => None,
        }
    }
    fn horizon(self) -> u64 {
        if self.limite().is_some() {
            u64::MAX
        } else {
            self.secondes * 1000
        }
    }
    fn cadence(self, film: &Film) -> u64 {
        if self.limite().is_some() {
            self.pas
        } else {
            film.pas_ms(self.horizon(), self.pas)
        }
    }
}

pub(super) fn lire(i: &ImageRvba, langue: Option<&str>) -> Resultat<String> {
    crate::lecture::lire_le_texte(i, langue).map(|lu| lu.ecrire(false))
}

struct Echantillon {
    image: Arc<ImageRvba>,
    ms: u64,
    detecteur: Detecteur,
    declenche: Option<u64>,
    geste: Option<Geste>,
}
struct EnCours {
    rx: mpsc::Receiver<Resultat<Echantillon>>,
    annule: Arc<AtomicBool>,
}
impl Drop for EnCours {
    fn drop(&mut self) {
        self.annule.store(true, Ordering::Release)
    }
}

pub(super) struct Session {
    origine: Instant,
    depart: Instant,
    prochaine: Instant,
    pause: Option<Instant>,
    detecteur: Detecteur,
    en_cours: Option<EnCours>,
    pub evenement: Option<u64>,
    pub programme: Programme,
    apres: Option<u64>,
    simulation: Option<Film>,
    zone: Option<RectPx>,
    origine_image: Option<[u32; 2]>,
    bouton: bool,
    gestes: Vec<Geste>,
}
impl Session {
    pub fn nouvelle(programme: Programme) -> Self {
        let origine = Instant::now();
        let depart = origine + Duration::from_secs(programme.delai);
        Self {
            origine,
            depart,
            prochaine: depart,
            pause: None,
            detecteur: Detecteur::default(),
            en_cours: None,
            evenement: None,
            programme,
            apres: None,
            simulation: None,
            zone: None,
            origine_image: None,
            bouton: false,
            gestes: vec![],
        }
    }
    pub fn suspendue(&self) -> bool {
        self.pause.is_some()
    }
    pub fn suspendre(&mut self) {
        if let Some(p) = self.pause.take() {
            let delai = p.elapsed();
            self.origine += delai;
            self.prochaine += delai;
            self.depart += delai;
        } else {
            self.pause = Some(Instant::now());
            self.en_cours = None;
            self.detecteur = Detecteur::default();
        }
    }
    fn restant(&self) -> Duration {
        self.depart
            .saturating_duration_since(self.pause.unwrap_or_else(Instant::now))
    }
    /// Ce qui reste avant la prise suivante d'une série, quand l'intervalle est assez long pour
    /// qu'on se demande si elle continue.
    fn avant_la_prochaine(&self) -> Option<Duration> {
        let long = self.programme.mode == Mode::Intervalle && self.programme.pas >= 1000;
        let reste = self
            .prochaine
            .saturating_duration_since(self.pause.unwrap_or_else(Instant::now));
        (long && self.restant().is_zero() && !reste.is_zero()).then_some(reste)
    }
    // Une série programmée conserve toutes ses prises ou signale une
    // capacité insuffisante. L'historique glissant, lui, expire normalement.
    fn recevoir(&mut self, f: &mut Film, e: Echantillon) -> Resultat<bool> {
        if (self.programme.limite().is_some() || self.programme.mode == Mode::Demo)
            && f.octets() + e.image.octets().len() > BUDGET
            && f.vues().back().is_none_or(|v| v.image != e.image)
        {
            return Err(tr().instant.limite.into());
        }
        let demo = self.programme.mode == Mode::Demo;
        f.ajouter_arc(
            e.ms,
            e.image,
            if demo {
                u64::MAX
            } else {
                self.programme.horizon()
            },
        )
        .map_err(erreur)?;
        if let Some(mut geste) = e.geste {
            let presse = geste.clic;
            geste.clic = presse && !self.bouton;
            self.bouton = presse;
            self.gestes.push(geste);
        } else {
            self.bouton = false
        }
        self.detecteur = e.detecteur;
        self.prochaine = (if demo { self.depart } else { self.origine })
            + Duration::from_millis(e.ms + self.programme.cadence(f));
        let retour =
            self.evenement.is_some() && (self.detecteur.cible_quittee() || e.declenche.is_some());
        if self.evenement.is_none()
            && let Some(debut) = e.declenche
        {
            self.evenement = Some(debut);
            // Attendre la sortie du motif plutôt qu'un délai arbitraire.
            // Garder le début en mémoire si l'alerte ne disparaît jamais.
            let marge = self.programme.cadence(f).saturating_mul(2);
            let limite = debut + self.programme.horizon().saturating_sub(marge);
            self.apres = Some((e.ms + 2500).min(limite).max(e.ms + 1));
        }
        if let Some(ms) = self.evenement
            && f.index(ms).is_none()
        {
            return Err(tr().instant.expire.into());
        }
        Ok(retour
            || self.programme.limite().is_some_and(|n| f.nombre() >= n)
            || self.apres.is_some_and(|t| e.ms >= t))
    }
}

impl Atelier {
    /// Suit la fenêtre choisie là où elle est maintenant : la liste a pu vieillir.
    pub(super) fn retrouver(&mut self, pile: &[Cible]) {
        if let Some(c) = &mut self.cible
            && let Some(ici) = ciblee::suivre(c, pile)
        {
            *c = ici;
        }
    }
    pub(super) fn demarrer(&mut self) -> Resultat<()> {
        let t = &tr().instant;
        self.retrouver(&ciblee::lister());
        if self.cible.is_none() {
            return Err(t.vide.into());
        }
        if self.programme.mode == Mode::Auto {
            if self.regle.critere == Critere::Temoin && self.temoin.is_none() {
                return Err(t.manque.into());
            }
            if self.regle.critere == Critere::Texte && self.regle.texte.trim().is_empty() {
                return Err(t.invalide.into());
            }
            if self.regle.maintien_ms + 1000 >= self.programme.secondes * 1000 {
                return Err(t.expire.into());
            }
        }
        let simulation = if self.cible.as_ref().is_some_and(|c| c.pid == 0)
            && std::env::args_os().any(|a| a == "--factice")
        {
            Some(Self::film_exemple()?)
        } else {
            None
        };
        let zone = if self.programme.mode == Mode::Demo && self.limiter {
            Some(self.regle.zone.ok_or(t.invalide)?)
        } else {
            None
        };
        let origine_image = self.dimensions;
        if let Some(r) = zone {
            // Les protections de la vue de cadrage suivent les pixels conservés.
            let mut protections = vec![];
            for z in &self.regle.masques {
                let x = z.x.max(r.x);
                let y = z.y.max(r.y);
                let largeur = (z.x + z.largeur).min(r.x + r.largeur).saturating_sub(x);
                let hauteur = (z.y + z.hauteur).min(r.y + r.hauteur).saturating_sub(y);
                if largeur > 0 && hauteur > 0 {
                    protections.push(RectPx {
                        x: x - r.x,
                        y: y - r.y,
                        largeur,
                        hauteur,
                    })
                }
            }
            self.regle = Regle {
                masques: protections,
                ..Default::default()
            };
            self.temoin = None;
            self.dimensions = Some([r.largeur, r.hauteur]);
        }
        self.remplacer(Film::default(), 0);
        self.exemple = simulation.is_some();
        let mut session = Session::nouvelle(self.programme);
        session.simulation = simulation;
        session.zone = zone;
        session.origine_image = origine_image;
        self.session = Some(session);
        Ok(())
    }
    fn avancer(&mut self, c: &Partage, ctx: &egui::Context) -> Resultat<bool> {
        let s = self.session.as_mut().unwrap();
        if s.suspendue() {
            return Ok(false);
        }
        if s.programme.mode == Mode::Demo
            && s.depart.elapsed() >= Duration::from_secs(s.programme.secondes)
        {
            return Ok(true);
        }
        if let Some(en_cours) = &s.en_cours {
            let recu = match en_cours.rx.try_recv() {
                Ok(r) => r?,
                Err(mpsc::TryRecvError::Empty) => return Ok(false),
                Err(_) => return Err(tr().instant.perdu.into()),
            };
            s.en_cours = None;
            if s.recevoir(&mut self.film, recu)? {
                return Ok(true);
            }
        }
        if Instant::now() < s.prochaine {
            return Ok(false);
        }
        let cible = self.cible.clone().ok_or(tr().instant.perdu)?;
        let langue = c.langue_du_texte();
        let generation = self.generation;
        let config = c.clone();
        let origine = s.origine;
        let fictive = s.simulation.as_ref().and_then(|f| {
            let temps = s.depart.elapsed().as_millis() as u64 % 5200;
            f.vues()
                .iter()
                .rev()
                .find(|v| v.debut() <= temps)
                .map(|v| v.image.clone())
        });
        let auto = s.programme.mode == Mode::Auto;
        let demo = s.programme.mode == Mode::Demo;
        let depart = s.depart;
        let zone = s.zone;
        let origine_image = s.origine_image;
        let pointeur = demo && self.suivre_souris && fictive.is_none();
        let r = self.regle.clone();
        let temoin = self.temoin.clone();
        let derniere = self.film.vues().back().map(|v| v.image.clone());
        let dimensions = self.dimensions;
        let mut detecteur = std::mem::take(&mut s.detecteur);
        let (tx, rx) = mpsc::channel();
        let annule = Arc::new(AtomicBool::new(false));
        s.en_cours = Some(EnCours {
            rx,
            annule: annule.clone(),
        });
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .spawn(move || {
                let prendre = || -> Resultat<Echantillon> {
                    let verifier = || {
                        if annule.load(Ordering::Acquire)
                            || config.generation() != generation
                            || config.profils().confidentiel()
                        {
                            Err(tr().instant.confidentiel.to_owned())
                        } else {
                            Ok(())
                        }
                    };
                    verifier()?;
                    let position = if pointeur {
                        ciblee::pointeur().and_then(|(p, b)| Some((cible.relatif(p)?, b)))
                    } else {
                        None
                    };
                    let i = match fictive {
                        Some(v) => (*v).clone(),
                        None => ciblee::prise(&cible)?,
                    };
                    verifier()?;
                    if origine_image.is_some_and(|d| d != taille(&i)) {
                        return Err(tr().instant.perdu.into());
                    }
                    let cadre = zone.unwrap_or_else(|| cadre(&i));
                    let geste = position.and_then(|([x, y], clic)| {
                        let x = (x * i.largeur() as f32) as u32;
                        let y = (y * i.hauteur() as f32) as u32;
                        let point = [x.checked_sub(cadre.x)?, y.checked_sub(cadre.y)?];
                        (point[0] < cadre.largeur && point[1] < cadre.hauteur)
                            .then_some((point, clic))
                    });
                    let i = if zone.is_some() {
                        proteger(&i, &[], zone).map_err(erreur)?
                    } else {
                        i
                    };
                    let ms = if demo {
                        depart.elapsed().as_millis() as u64
                    } else {
                        origine.elapsed().as_millis() as u64
                    };
                    let geste = geste.map(|(point, clic)| Geste {
                        ms,
                        point,
                        clic,
                        manuel: false,
                    });
                    if dimensions.is_some_and(|d| d != taille(&i)) {
                        return Err(tr().instant.perdu.into());
                    }
                    let image = derniere.filter(|v| **v == i).unwrap_or_else(|| Arc::new(i));
                    let declenche = if auto {
                        detecteur
                            .observer(&r, temoin.as_deref(), &image, ms, |v| {
                                lire(v, langue.as_deref())
                            })
                            .map_err(probleme)?
                    } else {
                        None
                    };
                    verifier()?;
                    Ok(Echantillon {
                        image,
                        ms,
                        detecteur,
                        declenche,
                        geste,
                    })
                };
                let _ = tx.send(prendre());
                ctx.request_repaint_of(hote);
            })
            .map_err(|e| e.to_string())?;
        Ok(false)
    }

    pub(super) fn suivre(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().instant;
        let ctx = ui.ctx().clone();
        let mut arreter = ctx.input(|i| i.viewport().minimized == Some(true));
        let mut effacer = false;
        let s = self.session.as_mut().unwrap();
        let est_demo = s.programme.mode == Mode::Demo;
        let panneau = |ui: &mut egui::Ui, arreter: &mut bool, effacer: &mut bool| {
            let restant = s.restant();
            let etat = if s.suspendue() {
                t.suspendue.to_owned()
            } else if !restant.is_zero() {
                format!(
                    "{} {} s",
                    t.attente,
                    (tr().commun.decimal)(restant.as_secs_f32())
                )
            } else if s.evenement.is_some() {
                t.detecte.to_owned()
            } else {
                t.active.to_owned()
            };
            ui.horizontal(|ui| {
                ui.colored_label(
                    if s.suspendue() {
                        Color32::GRAY
                    } else {
                        Color32::LIGHT_RED
                    },
                    "●",
                );
                ui.strong(etat);
                if let Some(cible) = &self.cible {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&cible.application).weak()).truncate(),
                    );
                }
            });
            let demandees = s.programme.limite();
            ui.label(format!(
                "{} {}{}   ·   {}   ·   {} {}   ·   {} ms",
                t.nombre,
                self.film.nombre(),
                demandees.map_or_else(String::new, |n| format!(" / {n}")),
                (t.seconde)(self.film.duree()),
                (tr().commun.decimal)(self.film.octets() as f32 / 1048576.),
                t.unite,
                s.programme.cadence(&self.film)
            ));
            if let Some(reste) = s.avant_la_prochaine() {
                let duree = match reste.as_secs() {
                    0..60 => format!("{} s", (tr().commun.decimal)(reste.as_secs_f32())),
                    n => format!("{} min {:02} s", n / 60, n % 60),
                };
                ui.weak(format!("{} {duree}", t.prochaine));
            }
            if s.programme.mode == Mode::Demo {
                let temps = s
                    .pause
                    .unwrap_or_else(Instant::now)
                    .saturating_duration_since(s.depart)
                    .as_secs_f32();
                let total = s.programme.secondes as f32;
                ui.horizontal(|ui| {
                    ui.strong(format!(
                        "{} / {} s",
                        (tr().commun.decimal)((temps.min(total) * 10.).round() / 10.),
                        s.programme.secondes
                    ));
                    ui.add(
                        egui::ProgressBar::new((temps / total).min(1.))
                            .fill(crate::apparence::jetons().accent)
                            .desired_height(8.),
                    );
                });
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if s.suspendue() { t.reprendre } else { t.pause })
                    .clicked()
                {
                    s.suspendre()
                }
                if ui.button(t.arret).clicked() || ui.input(|i| i.key_pressed(egui::Key::Space)) {
                    *arreter = true
                }
                if ui.button(t.effacer).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    *effacer = true
                }
            });
        };
        let mut panneau = panneau;
        ui.label(t.indicateur);
        panneau(ui, &mut arreter, &mut effacer);
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("instant-actif"),
            crate::plateforme::panneau(t.titre, true)
                .with_inner_size([430., if est_demo { 162. } else { 126. }])
                .with_min_inner_size([340., if est_demo { 155. } else { 116. }]),
            |ui, _| {
                arreter |= ui.input(|i| {
                    i.viewport().close_requested() || i.viewport().minimized == Some(true)
                });
                egui::CentralPanel::default()
                    .show(ui, |ui| panneau(ui, &mut arreter, &mut effacer));
            },
        );
        if effacer {
            *self = Self::nouveau(c);
            ctx.request_repaint();
            return;
        }
        if !arreter {
            match self.avancer(c, &ctx) {
                Ok(fini) => arreter = fini,
                Err(e) => {
                    self.message = e;
                    arreter = true;
                    self.cible = None
                }
            }
        }
        if arreter {
            self.relire();
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(32))
        }
    }

    /// Les prises s'arrêtent : la série s'ouvre sur l'événement, ou sur la dernière vue.
    pub(super) fn relire(&mut self) {
        let Some(session) = self.session.take() else {
            return;
        };
        let evenement = session.evenement.and_then(|ms| self.film.index(ms));
        let apres = evenement
            .filter(|_| session.detecteur.cible_quittee())
            .and_then(|n| self.film.vues().len().checked_sub(1).filter(|k| *k > n));
        let i = evenement.unwrap_or_else(|| self.film.vues().len().saturating_sub(1));
        self.dimensions = self
            .film
            .vues()
            .front()
            .map(|v| taille(&v.image))
            .or(self.dimensions);
        self.choisir(i);
        if let Some(k) = apres {
            self.sequence[2] = Some(k)
        }
        self.evenements = evenement.into_iter().collect();
        if session.zone.is_some() {
            self.cible = None
        }
        if session.programme.mode == Mode::Demo && self.film.nombre() > 0 {
            self.gestes = session.gestes;
            let ecoule = session
                .pause
                .unwrap_or_else(Instant::now)
                .saturating_duration_since(session.depart)
                .as_millis() as u64;
            self.fin_demo = Some(ecoule.min(session.programme.secondes * 1000));
            if self.film.vues().len() >= 3 {
                self.choisir(self.film.vues().len() / 2)
            }
            self.onglet = Onglet::Demo;
            return;
        }
        self.onglet = if self.film.nombre() > 0 {
            Onglet::Film
        } else {
            Onglet::Prise
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prise(ms: u64, declenche: Option<u64>) -> Echantillon {
        Echantillon {
            image: Arc::new(ImageRvba::new(1, 1, vec![ms as u8; 4]).unwrap()),
            ms,
            detecteur: Detecteur::default(),
            declenche,
            geste: None,
        }
    }
    #[test]
    fn attendre_la_fin_d_une_alerte_de_1200_ms_meme_sur_fond_anime() {
        let mut s = Session::nouvelle(Programme {
            mode: Mode::Auto,
            ..Default::default()
        });
        let mut film = Film::default();
        let r = Regle {
            critere: Critere::Couleur,
            couleur: [200, 0, 0],
            tolerance: 0,
            ..Default::default()
        };
        for (ms, present) in [
            (0, false),
            (1000, true),
            (1200, true),
            (2000, true),
            (2200, false),
        ] {
            let mut e = prise(ms, None);
            e.image = Arc::new(
                ImageRvba::new(
                    2,
                    1,
                    vec![
                        if present { 200 } else { 0 },
                        0,
                        0,
                        255,
                        (ms / 100) as u8,
                        0,
                        0,
                        255,
                    ],
                )
                .unwrap(),
            );
            e.detecteur = std::mem::take(&mut s.detecteur);
            e.declenche = e
                .detecteur
                .observer(&r, None, &e.image, ms, |_| panic!())
                .unwrap();
            assert_eq!(s.recevoir(&mut film, e).unwrap(), ms == 2200);
        }
        assert_eq!(s.evenement, Some(1000));
        assert!(s.detecteur.cible_quittee());
    }
    #[test]
    fn programme_unique_rafale_et_intervalles() {
        for mode in [Mode::Differe, Mode::Rafale, Mode::Intervalle] {
            let p = Programme {
                mode,
                nombre: 3,
                delai: 2,
                ..Default::default()
            };
            let mut s = Session::nouvelle(p);
            let mut f = Film::default();
            assert!(s.restant() > Duration::from_secs(1));
            for i in 0..p.limite().unwrap() {
                assert_eq!(
                    s.recevoir(&mut f, prise(2000 + i as u64 * 40000, None))
                        .unwrap(),
                    i + 1 == p.limite().unwrap()
                );
            }
            assert_eq!(f.nombre(), p.limite().unwrap());
        }
    }
    #[test]
    fn l_arret_attend_la_vue_suivante_et_la_pause_suspend_le_decompte() {
        let mut s = Session::nouvelle(Programme {
            mode: Mode::Auto,
            delai: 1,
            ..Default::default()
        });
        s.suspendre();
        let reste = s.restant();
        assert_eq!(s.restant(), reste);
        s.suspendre();
        let mut f = Film::default();
        assert!(!s.recevoir(&mut f, prise(200, None)).unwrap());
        assert!(!s.recevoir(&mut f, prise(800, Some(800))).unwrap());
        assert!(!s.recevoir(&mut f, prise(1800, None)).unwrap());
        assert!(s.recevoir(&mut f, prise(3300, None)).unwrap());
        assert_eq!(f.index(s.evenement.unwrap()), Some(1));
    }

    #[test]
    fn demo_le_recadrage_conserve_la_partie_visible_du_masque() {
        let mut a = Atelier {
            cible: Some(Cible {
                id: String::new(),
                pid: 42,
                application: String::new(),
                titre: String::new(),
                cadre: [0., 0., 800., 278.],
            }),
            dimensions: Some([800, 278]),
            limiter: true,
            programme: Programme {
                mode: Mode::Demo,
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(a.demarrer().is_err());
        let zone = RectPx {
            x: 30,
            y: 20,
            largeur: 100,
            hauteur: 80,
        };
        a.regle.zone = Some(zone);
        a.regle.masques = vec![
            RectPx {
                x: 10,
                y: 30,
                largeur: 80,
                hauteur: 110,
            },
            RectPx {
                x: 200,
                y: 40,
                largeur: 50,
                hauteur: 50,
            },
        ];
        a.demarrer().unwrap();
        assert_eq!(a.dimensions, Some([100, 80]));
        assert_eq!(
            a.regle.masques,
            vec![RectPx {
                x: 0,
                y: 10,
                largeur: 60,
                hauteur: 70
            }]
        );
        let s = a.session.unwrap();
        assert_eq!(s.zone, Some(zone));
        assert_eq!(s.origine_image, Some([800, 278]));
    }
    /// Une série connaît son nombre de prises : le panneau dit où elle en est. Un historique,
    /// lui, n'a pas de fin.
    #[test]
    fn une_serie_affiche_ses_prises_sur_le_nombre_demande() {
        let dir = std::env::temp_dir().join(format!("cc-serie-{}", std::process::id()));
        let c = Partage::depuis(Ok(dir.join("c.json")));
        for (mode, voulu) in [
            (Mode::Rafale, "2 / 5"),
            (Mode::Intervalle, "2 / 5"),
            (Mode::Manuel, "2"),
        ] {
            let mut a = Atelier::nouveau(&c);
            a.cible = Some(Cible {
                id: "1".into(),
                pid: 1,
                application: String::new(),
                titre: String::new(),
                cadre: [0., 0., 10., 10.],
            });
            let mut s = Session::nouvelle(Programme {
                mode,
                delai: 60,
                ..Default::default()
            });
            for ms in [1, 101] {
                s.recevoir(&mut a.film, prise(ms, None)).unwrap();
            }
            a.session = Some(s);
            let mut f = crate::composants::banc::Fenetre::nouvelle();
            f.passe(vec![], |ui| a.afficher(ui, &c));
            let debut = format!("{} {voulu}   ·", tr().instant.nombre);
            assert!(
                f.textes.iter().any(|t| t.texte.starts_with(&debut)),
                "{debut}"
            );
        }
    }

    /// Un intervalle va jusqu'à une heure : sans l'attente à l'écran, la série paraît arrêtée.
    #[test]
    fn un_long_intervalle_dit_quand_vient_la_prochaine_prise() {
        let dir = std::env::temp_dir().join(format!("cc-intervalle-{}", std::process::id()));
        let c = Partage::depuis(Ok(dir.join("c.json")));
        // Entre la prise et la pause, l'essai laisse passer un instant : la durée commence par
        // l'un de ces nombres.
        for (mode, pas, voulues) in [
            (Mode::Intervalle, 30_000, &["30,0 s", "29,"][..]),
            (Mode::Intervalle, 3_630_000, &["60 min "][..]),
            (Mode::Intervalle, 500, &[][..]),
            (Mode::Manuel, 30_000, &[][..]),
        ] {
            let mut a = Atelier::nouveau(&c);
            let mut s = Session::nouvelle(Programme {
                mode,
                pas,
                delai: 0,
                ..Default::default()
            });
            s.recevoir(&mut a.film, prise(1, None)).unwrap();
            // En pause, l'attente se fige et aucune prise ne part.
            s.suspendre();
            a.session = Some(s);
            let mut f = crate::composants::banc::Fenetre::nouvelle();
            f.passe(vec![], |ui| a.afficher(ui, &c));
            let vue = f.textes.iter().find_map(|t| {
                let duree = t.texte.strip_prefix(tr().instant.prochaine)?;
                Some(duree.trim_start().to_owned())
            });
            assert_eq!(vue.is_some(), !voulues.is_empty(), "{mode:?} {pas}");
            if let Some(duree) = vue {
                assert!(voulues.iter().any(|v| duree.starts_with(v)), "{duree}");
            }
        }
    }
}
