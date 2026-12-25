//! Présentation depuis la bibliothèque. La seule image accessible au second
//! viewport est celle qui a passé les contrôles de partage.
mod interface;
mod retenue;
mod scene;
#[cfg(test)]
mod tests;
use super::*;
use ccraft_coeur::{Annotation, Couleur, Point};
use scene::{Fond, Mode, Scene, Stylet};
use std::time::{Duration, Instant};

pub(crate) enum Suite {
    Fermer,
    Attendre,
    Demo(Box<Atelier>),
}
const DUREE: u64 = 30_000;

#[derive(Default)]
struct Enregistrement {
    debut: Option<u64>,
    fin: u64,
    film: Film,
}
impl Enregistrement {
    fn ajouter(&mut self, ms: u64, image: Arc<ImageRvba>) -> Resultat<()> {
        let Some(debut) = self.debut else {
            return Ok(());
        };
        let temps = (ms - debut).min(DUREE);
        self.fin = temps;
        if self
            .film
            .vues()
            .back()
            .is_none_or(|v| temps >= v.fin() + self.film.pas_ms(DUREE, 100))
        {
            self.film.ajouter_arc(temps, image, DUREE).map_err(erreur)?;
        }
        if temps == DUREE {
            self.debut = None;
        }
        Ok(())
    }
    fn arreter(&mut self, ms: u64) {
        if let Some(debut) = self.debut.take() {
            self.fin = (ms - debut).min(DUREE);
        }
    }
    fn ouvrir(&mut self, c: &Partage) -> Option<Box<Atelier>> {
        let mut a = Atelier::nouveau(c);
        a.dimensions = Some(taille(&self.film.vues().front()?.image));
        let milieu = self.film.vues().len() / 2;
        a.remplacer(std::mem::take(&mut self.film), milieu);
        a.fin_demo = Some(self.fin.max(100));
        a.onglet = Onglet::Demo;
        Some(Box::new(a))
    }
}

type Image = Arc<ImageRvba>;
struct Controle {
    reception: mpsc::Receiver<Resultat<(Image, Image)>>,
    depuis: Instant,
}

pub(crate) struct Presentation {
    generation: u64,
    origine: Instant,
    fenetres: Vec<Cible>,
    cible: Option<Cible>,
    exemple: Option<Film>,
    echec: bool,
    prise: Option<mpsc::Receiver<Resultat<Image>>>,
    prochaine: u64,
    derniere: u64,
    // Après le tableau ou le gel, ne rien reprendre de la fenêtre tant
    // que son identité, sa géométrie et sa visibilité restent à confirmer.
    attendre_source: bool,
    // La référence brute n'est conservée que pendant le réglage privé.
    prive: Option<Image>,
    masques: Vec<RectPx>,
    verifie: bool,
    direct: bool,
    gel: bool,
    fenetre_public: bool,
    source: Option<Scene>,
    tableau: Option<Scene>,
    fond: Option<Fond>,
    etapes: Vec<Scene>,
    revue: Option<usize>,
    titre: String,
    stylet: Stylet,
    palette: bool,
    reduite: bool,
    suivi: crate::plateforme::Suivi,
    /// La palette était à l'écran à la passe d'avant.
    palette_montree: bool,
    /// Où la palette s'ouvre. Elle est ensuite à qui la déplace.
    place_de_la_palette: Option<[f64; 2]>,
    a_recalculer: bool,
    vue: Option<egui::TextureHandle>,
    public: Option<egui::TextureHandle>,
    controle: Option<Controle>,
    suivante: Option<Image>,
    montree: Option<Image>,
    enregistrement: Enregistrement,
    message: String,
    quitter: bool,
    retenue: retenue::Retenue,
}
impl Presentation {
    pub(crate) fn nouvelle(c: &Partage) -> Self {
        Self {
            generation: c.generation(),
            origine: Instant::now(),
            fenetres: vec![],
            cible: None,
            exemple: None,
            echec: true,
            prise: None,
            prochaine: 0,
            derniere: 0,
            attendre_source: false,
            prive: None,
            masques: vec![],
            verifie: false,
            direct: false,
            gel: false,
            fenetre_public: false,
            source: None,
            tableau: None,
            fond: None,
            etapes: vec![],
            revue: None,
            titre: tr().direct.titre.into(),
            stylet: Stylet::default(),
            palette: false,
            reduite: false,
            suivi: Default::default(),
            palette_montree: false,
            place_de_la_palette: None,
            a_recalculer: false,
            vue: None,
            public: None,
            controle: None,
            suivante: None,
            montree: None,
            enregistrement: Enregistrement::default(),
            message: String::new(),
            quitter: false,
            retenue: Default::default(),
        }
    }
    fn ms(&self) -> u64 {
        self.origine.elapsed().as_millis() as u64
    }
    fn autorise(&self, c: &Partage) -> bool {
        self.generation == c.generation() && !c.profils().confidentiel()
    }
    fn scene(&self) -> Option<&Scene> {
        if let Some(i) = self.revue {
            self.etapes.get(i)
        } else if self.fond.is_some() {
            self.tableau.as_ref()
        } else {
            self.source.as_ref()
        }
    }
    fn scene_mut(&mut self) -> Option<&mut Scene> {
        if let Some(i) = self.revue {
            self.etapes.get_mut(i)
        } else if self.fond.is_some() {
            self.tableau.as_mut()
        } else {
            self.source.as_mut()
        }
    }
    fn choisir(&mut self, mode: Mode) {
        self.stylet.choisir(mode);
        self.a_recalculer = true;
    }
    fn transition(&mut self) {
        self.choisir(Mode::Main);
        self.vue = None;
        self.prise = None;
        self.controle = None;
        self.suivante = None;
        self.prochaine = 0;
        self.derniere = self.ms();
        self.attendre_source = self.cible.is_some() && self.fond.is_none() && !self.gel;
    }
    pub(crate) fn suspendre(&mut self) {
        self.direct = false;
        self.verifie = false;
        self.public = None;
        self.montree = None;
        self.enregistrement.arreter(self.ms());
        self.transition();
    }
    fn perdre(&mut self, raison: String) {
        self.suspendre();
        self.prive = None;
        self.source = None;
        self.fond = None;
        self.gel = false;
        self.cible = None;
        self.masques.clear();
        self.message = format!("{} {raison}", tr().direct.perdu);
    }
    fn changer(&mut self) {
        self.suspendre();
        self.gel = false;
        self.fond = None;
        self.tableau = None;
        self.revue = None;
        self.masques.clear();
        self.attendre_source = false;
        self.prive = None;
        self.cible = None;
        self.source = None;
        self.exemple = None;
        self.message.clear();
    }
    fn simuler(&mut self) -> Resultat<()> {
        self.changer();
        let film = Atelier::film_exemple()?;
        self.echec = true;
        self.masques.push(RectPx {
            x: 26,
            y: 76,
            largeur: 330,
            hauteur: 59,
        });
        self.prive = Some(film.vues()[3].image.clone());
        self.exemple = Some(film);
        self.occultation()
    }
    fn entrer(&mut self, image: Image) -> Resultat<()> {
        if let Some(s) = &self.source
            && (taille(&image) != taille(&s.base) || image.densite() != s.base.densite())
        {
            return Err(tr().instant.perdu.into());
        }
        self.derniere = self.ms();
        if self.direct {
            self.a_recalculer |= self.attendre_source;
            self.attendre_source = false;
            let base = Arc::new(proteger(&image, &self.masques, None).map_err(erreur)?);
            if let Some(s) = self.source.as_mut()
                && s.base.octets() != base.octets()
            {
                s.base = base;
                self.a_recalculer = true;
            }
        } else {
            self.prive = Some(image);
            self.occultation()?;
        }
        Ok(())
    }
    fn occultation(&mut self) -> Resultat<()> {
        self.verifie = false;
        let image = self.prive.as_ref().ok_or(tr().direct.perdu)?;
        let base = Arc::new(proteger(image, &self.masques, None).map_err(erreur)?);
        if let Some(s) = &mut self.source {
            s.base = base
        } else {
            self.source = Some(Scene::nouvelle(base))
        }
        self.a_recalculer = true;
        Ok(())
    }
    fn apercu(&mut self) {
        self.suspendre();
        self.revue = None;
        self.fond = None;
        self.gel = false;
        if let Some(film) = &self.exemple {
            self.prive = Some(film.vues()[if self.echec { 3 } else { 4 }].image.clone());
            if let Err(e) = self.occultation() {
                self.perdre(e)
            }
        } else if self.cible.is_some() {
            self.capturer();
        }
    }
    fn montrer(&mut self, c: &Partage) {
        if !self.autorise(c)
            || !self.verifie
            || self.source.is_none()
            || self.revue.is_some()
            || self.prise.is_some()
        {
            return;
        }
        self.transition();
        self.prive = None;
        self.direct = true;
        self.fenetre_public = true;
        self.message.clear();
    }
    fn figer(&mut self) {
        if self.gel {
            self.gel = false;
            self.transition();
            self.actualiser_exemple();
        } else {
            self.gel = true;
            self.transition();
        }
    }
    fn tableau(&mut self, fond: Option<Fond>) -> Resultat<()> {
        if let Some(f) = fond {
            let base = f.creer(&self.source.as_ref().ok_or(tr().direct.perdu)?.base)?;
            if let Some(s) = &mut self.tableau {
                s.base = base
            } else {
                self.tableau = Some(Scene::nouvelle(base))
            }
        }
        self.fond = fond;
        self.transition();
        self.actualiser_exemple();
        Ok(())
    }
    fn actualiser_exemple(&mut self) {
        if !self.gel
            && self.fond.is_none()
            && self.revue.is_none()
            && let Some(f) = &self.exemple
        {
            let image = f.vues()[if self.echec { 3 } else { 4 }].image.clone();
            if let Err(e) = self.entrer(image) {
                self.perdre(e)
            }
        }
    }
    fn garder(&mut self) -> Resultat<()> {
        let scene = self.scene().ok_or(tr().direct.perdu)?;
        let poids = self
            .etapes
            .iter()
            .map(|s| s.base.octets().len())
            .sum::<usize>();
        if poids + scene.base.octets().len() > BUDGET || self.etapes.len() >= 100 {
            return Err(tr().direct.limite.into());
        }
        self.etapes.push(scene.garder());
        Ok(())
    }
    fn guide(&mut self, c: &Partage) -> Resultat<()> {
        self.suspendre();
        if !self.autorise(c) {
            return Err(tr().direct.confidentiel.into());
        }
        let prises = self
            .etapes
            .iter()
            .map(Scene::prise)
            .collect::<Resultat<_>>()?;
        crate::mode_operatoire::enregistrer_presentation(c, self.titre.clone(), prises)?;
        self.noter_le_brouillon();
        Ok(())
    }
    /// La fenêtre choisie dans une liste qui a pu vieillir depuis.
    fn prendre_pour_source(&mut self, choisie: &Cible, pile: Vec<Cible>) {
        self.changer();
        self.fenetres = pile;
        self.cible = ciblee::suivre(choisie, &self.fenetres);
        if self.cible.is_some() {
            self.capturer();
        } else {
            self.message = tr().instant.perdu.into();
        }
    }
    fn capturer(&mut self) {
        let Some(cible) = self.cible.clone() else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.prise = Some(rx);
        self.prochaine = self.ms() + 120;
        std::thread::spawn(move || {
            let _ = tx.send(ciblee::prise(&cible).map(Arc::new));
        });
    }
    fn avancer(&mut self, ms: u64) -> Resultat<()> {
        if let Some(rx) = &self.prise {
            match rx.try_recv() {
                Ok(image) => {
                    self.prise = None;
                    self.entrer(image?)?
                }
                Err(mpsc::TryRecvError::Disconnected) => return Err(tr().instant.perdu.into()),
                Err(mpsc::TryRecvError::Empty) => (),
            }
        }
        if self.direct && !self.gel && self.fond.is_none() && self.cible.is_some() {
            if ms.saturating_sub(self.derniere) > 3000 {
                return Err(tr().instant.perdu.into());
            }
            if self.prise.is_none() && ms >= self.prochaine {
                self.capturer()
            }
            if self.stylet.suivre && self.stylet.mode.effet() {
                let suivi = ciblee::pointeur()
                    .and_then(|(p, appuye)| {
                        let [x, y] = self.cible.as_ref()?.relatif(p)?;
                        let [w, h] = taille(&self.source.as_ref()?.base);
                        Some((Some(Point::new(x * w as f32, y * h as f32)), appuye))
                    })
                    .unwrap_or_default();
                if suivi != (self.stylet.pointeur, self.stylet.appuye) {
                    self.stylet.pointer(ms, suivi.0, suivi.1);
                    self.a_recalculer = true;
                }
            }
        }
        if (!self.gel || self.fond.is_some())
            && let Some(s) = self.scene_mut()
            && s.expirer(ms)
        {
            self.a_recalculer = true;
        }
        self.a_recalculer |= self.stylet.animer(ms);
        Ok(())
    }
    fn verifier(c: &Partage, image: Image) -> Resultat<(Image, Image)> {
        let tampon = c.tampon(SortieDeLImage::Enregistrement);
        if tampon.alerte() || c.profils().confidentiel() {
            return Err(tr().partage.verification_requise.into());
        }
        let sortie = if tampon.change_l_image() {
            Arc::new(tampon.poser(&image)?)
        } else {
            image.clone()
        };
        crate::appli::partage::verifier_sortie(c, None, &sortie)?;
        Ok((image, sortie))
    }
    fn rendre(&mut self, ctx: &egui::Context, c: &Partage, ms: u64) -> Resultat<()> {
        if self.a_recalculer {
            self.a_recalculer = false;
            if let Some(s) = self.scene() {
                let image = self.stylet.composer(s, ms)?;
                self.vue = Some(crate::selection::texture(ctx, "direct", &image));
                if self.direct && !self.attendre_source {
                    self.suivante = Some(image);
                }
            }
        }
        if !self.direct || !self.autorise(c) {
            return Ok(());
        }
        if let Some(controle) = &self.controle {
            match controle.reception.try_recv() {
                Ok(resultat) => {
                    self.controle = None;
                    let (image, sortie) = resultat?;
                    self.montree = Some(image);
                    self.public = Some(crate::selection::texture(ctx, "public", &sortie));
                }
                Err(mpsc::TryRecvError::Empty)
                    if controle.depuis.elapsed() < Duration::from_secs(8) => {}
                _ => return Err(tr().partage.verification_requise.into()),
            }
        }
        // Un seul contrôle à la fois, sans file de vues périmées. L'abandon du
        // récepteur à chaque suspension empêche tout retour tardif à l'écran.
        if self.controle.is_none()
            && let Some(image) = self.suivante.take()
        {
            if !c.profils().controle_requis()
                && !c.tampon(SortieDeLImage::Enregistrement).change_l_image()
            {
                let (image, sortie) = Self::verifier(c, image)?;
                self.public = if Arc::ptr_eq(&image, &sortie) {
                    self.vue.clone()
                } else {
                    Some(crate::selection::texture(ctx, "public", &sortie))
                };
                self.montree = Some(image);
            } else {
                let (tx, reception) = mpsc::channel();
                let c = c.clone();
                self.controle = Some(Controle {
                    reception,
                    depuis: Instant::now(),
                });
                std::thread::spawn(move || {
                    let _ = tx.send(Self::verifier(&c, image));
                });
            }
        }
        if let Some(image) = &self.montree {
            self.enregistrement.ajouter(ms, image.clone())?
        }
        Ok(())
    }
}
