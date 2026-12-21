//! Une seule prise en vol, demandée par le panneau visible. Il n'existe pas de
//! boucle autonome capable de poursuivre l'acquisition après sa fermeture.
use super::*;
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
    // Une série programmée conserve toutes ses prises ou signale une
    // capacité insuffisante. L'historique glissant, lui, expire normalement.
    fn recevoir(&mut self, f: &mut Film, e: Echantillon) -> Resultat<bool> {
        if self.programme.limite().is_some()
            && f.octets() + e.image.octets().len() > BUDGET
            && f.vues().back().is_none_or(|v| v.image != e.image)
        {
            return Err(tr().instant.limite.into());
        }
        f.ajouter_arc(e.ms, e.image, self.programme.horizon())
            .map_err(erreur)?;
        self.detecteur = e.detecteur;
        self.prochaine = self.origine + Duration::from_millis(e.ms + self.programme.cadence(f));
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
    pub(super) fn demarrer(&mut self) -> Resultat<()> {
        let t = &tr().instant;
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
        self.remplacer(Film::default(), 0);
        self.exemple = simulation.is_some();
        let mut session = Session::nouvelle(self.programme);
        session.simulation = simulation;
        self.session = Some(session);
        Ok(())
    }
    fn avancer(&mut self, c: &Partage, ctx: &egui::Context) -> Resultat<bool> {
        let s = self.session.as_mut().unwrap();
        if s.suspendue() {
            return Ok(false);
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
                    let i = match fictive {
                        Some(v) => (*v).clone(),
                        None => ciblee::prise(&cible)?,
                    };
                    verifier()?;
                    let ms = origine.elapsed().as_millis() as u64;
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
                    ui.label(egui::RichText::new(&cible.application).weak());
                }
            });
            ui.label(format!(
                "{} {}   ·   {}   ·   {} {}   ·   {} ms",
                t.nombre,
                self.film.nombre(),
                (t.seconde)(self.film.duree()),
                (tr().commun.decimal)(self.film.octets() as f32 / 1048576.),
                t.unite,
                s.programme.cadence(&self.film)
            ));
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
            egui::ViewportBuilder::default()
                .with_title(t.titre)
                .with_always_on_top()
                .with_inner_size([430., 126.])
                .with_min_inner_size([340., 116.]),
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
            let session = self.session.take().unwrap();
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
            self.onglet = if self.film.nombre() > 0 {
                Onglet::Film
            } else {
                Onglet::Prise
            };
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(32))
        }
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
}
