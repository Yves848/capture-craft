//! L'enregistreur n'emprunte ni le circuit des captures ordinaires, ni ses
//! destinations. Il ne voit que des points relatifs à des fenêtres choisies.
use super::*;
use crate::{
    actualisation::Prise,
    appli::partage,
    capture::ciblee::{self, Cible},
    modele::Reglages,
    styles::Styles,
};
use ccraft_coeur::{Annotation, ImageRvba, LigneLue, Outil, Point};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

type Repere = [f32; 2];
type Tuiles = Vec<(Rect, egui::TextureHandle)>;

#[derive(Clone)]
struct Geste {
    /// Absente quand la prise a échoué : le geste reste, à reprendre avec une autre image.
    image: Option<Arc<ImageRvba>>,
    taille: [f32; 2],
    de: Repere,
    vers: Repere,
    serie: u64,
    legende: String,
    nom: Option<String>,
}

impl Geste {
    fn nouveau(image: Arc<ImageRvba>, de: Repere, vers: Repere, serie: u64) -> Self {
        let taille = [image.largeur() as f32, image.hauteur() as f32];
        Self::de(Some(image), taille, de, vers, serie)
    }

    fn a_reprendre(e: &EnCours) -> Self {
        let [_, _, l, h] = e.cible.cadre;
        let vers = e.arrivee.unwrap_or(e.de);
        Self::de(None, [l as f32, h as f32], e.de, vers, e.serie)
    }

    fn de(
        image: Option<Arc<ImageRvba>>,
        taille: [f32; 2],
        de: Repere,
        vers: Repere,
        serie: u64,
    ) -> Self {
        let mut g = Self {
            image,
            taille,
            de,
            vers,
            serie,
            legende: String::new(),
            nom: None,
        };
        g.legende = g.consigne().into();
        g
    }

    fn consigne(&self) -> &'static str {
        let t = &tr().procedure;
        if self.glissement() { t.glisser } else { t.clic }
    }

    fn pixels(&self, p: Repere) -> Point {
        Point::new(p[0] * self.taille[0], p[1] * self.taille[1])
    }

    fn glissement(&self) -> bool {
        let (a, b) = (self.pixels(self.de), self.pixels(self.vers));
        (a.x - b.x).hypot(a.y - b.y) > 5.
    }

    // Aucun texte arbitraire du bureau ne devient une consigne. Il faut une
    // seule commande reconnue, isolée sur sa ligne, puis l'accord de l'auteur.
    fn libelle(&self, lignes: &[LigneLue]) -> Option<String> {
        let p = self.pixels(self.de);
        let mut proches = lignes.iter().filter(|l| {
            let [x, y, w, h] = l.cadre;
            p.x >= x - 6. && p.x <= x + w + 6. && p.y >= y - 6. && p.y <= y + h + 6.
        });
        let nom = proches.next()?.texte.trim();
        (proches.next().is_none()
            && tr()
                .procedure
                .libelles
                .split('|')
                .any(|s| s == nom.to_lowercase()))
        .then(|| nom.to_owned())
    }
    /// Le nom de la commande cliquée, lu dans l'image, puis dans son seul libellé.
    fn nommer(&self, lire: impl Fn(&ImageRvba) -> Vec<LigneLue>) -> Option<String> {
        let image = self.image.as_ref()?;
        self.libelle(&lire(image)).or_else(|| {
            let echelle = crate::cadres::echelle_de_la_capture(image.densite()).clamp(1., 3.);
            let zone = placement::libelle(image, self.pixels(self.de), echelle)?;
            let mut lignes = lire(&crate::capture::geometrie::rogner(image, zone).ok()?);
            for l in &mut lignes {
                l.cadre[0] += zone.x as f32;
                l.cadre[1] += zone.y as f32;
            }
            // Tout le libellé doit être cette commande : une seule ligne, sans rien d'autre.
            (lignes.len() == 1).then(|| self.libelle(&lignes))?
        })
    }
    fn annoter(&self, numero: u32, styles: &Styles) -> Result<Prise, String> {
        let image = self.image.as_ref().ok_or(tr().procedure.sans_image)?;
        let mut p = Prise::image(image)?;
        let n = styles.reglages_de(Outil::Numero, &Reglages::default());
        let f = styles.reglages_de(Outil::Fleche, &Reglages::default());
        let de = self.pixels(self.de);
        let vers = self.pixels(self.vers);
        let [w, h] = self.taille;
        let echelle = crate::cadres::echelle_de_la_capture(image.densite()).clamp(1., 3.);
        let taille = (n.taille_d_etape() * echelle)
            .min(w / 3.)
            .min(h / 3.)
            .max(1.);
        let mut trace = f.trait_();
        trace.epaisseur *= echelle;
        let gabarit = placement::Gabarit {
            echelle,
            taille,
            epaisseur: trace.epaisseur,
        };
        // Trop petite pour y chercher une place, l'image reçoit le numéro au plus près.
        let au_plus_pres = || {
            let marge = taille * 0.8;
            let cote = |v: f32, max: f32, ecart: f32| {
                (v + if v > max * 0.5 { -ecart } else { ecart })
                    .clamp(marge.min(max / 2.), (max - marge).max(max / 2.))
            };
            Point::new(cote(de.x, w, taille * 2.), cote(de.y, h, taille * 1.6))
        };
        let (centre, (depart, fin)) = if self.glissement() {
            let centre = placement::glissement(image, de, vers, &gabarit);
            (centre.unwrap_or_else(au_plus_pres), (de, vers))
        } else if let Some(r) = placement::clic(image, de, &gabarit) {
            (r.centre, r.fleche)
        } else {
            let centre = au_plus_pres();
            let (dx, dy) = (de.x - centre.x, de.y - centre.y);
            let k = (taille * 0.55 / dx.hypot(dy).max(1.)).min(0.35);
            let depart = Point::new(centre.x + dx * k, centre.y + dy * k);
            let fin = Point::new(de.x - dx * k * 0.65, de.y - dy * k * 0.65);
            (centre, (depart, fin))
        };
        if (fin.x - depart.x).hypot(fin.y - depart.y) > 2. {
            p.document.annotations.push(Annotation::Fleche {
                de: depart,
                vers: fin,
                trace,
                milieu: None,
                double: false,
                profil: f.profil,
                ombre: f.ombre,
            });
        }
        p.document.annotations.push(Annotation::Etape {
            numero,
            centre,
            taille,
            forme: n.forme,
            couleur: n.couleur,
            ombre: n.ombre,
        });
        Ok(p)
    }
}

#[derive(Clone)]
struct Groupe {
    gestes: Vec<Geste>,
    image: usize,
    legende: String,
}
impl Groupe {
    fn de(g: Geste) -> Self {
        Self {
            legende: g.legende.clone(),
            gestes: vec![g],
            image: 0,
        }
    }
    fn choix(&self) -> &Geste {
        &self.gestes[self.image]
    }
    fn lier(&self, suite: &Self) -> bool {
        self.gestes.len() == 1
            && suite.gestes.len() == 1
            && self.choix().serie == suite.choix().serie
    }
    fn doublon(&self, suite: &Self) -> bool {
        let (a, b) = (self.choix(), suite.choix());
        self.lier(suite)
            && a.de == b.de
            && a.vers == b.vers
            && a.image.is_some()
            && a.image == b.image
    }
    /// Un menu courant, puis une commande reconnue. Deux menus de suite sont un auteur qui
    /// cherche, pas un choix.
    fn menu_et_option(&self, suite: &Self) -> bool {
        let menu = |nom: &str| {
            let nom = nom.to_lowercase();
            tr().procedure.menus.split('|').any(|m| m == nom)
        };
        self.lier(suite)
            && self.choix().nom.as_deref().is_some_and(menu)
            && suite.choix().nom.as_deref().is_some_and(|n| !menu(n))
    }
    fn a_reprendre(&self) -> bool {
        self.choix().image.is_none()
    }
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Choix,
    Active,
    Pause,
    Relecture,
}

struct EnCours {
    cible: Cible,
    de: Repere,
    arrivee: Option<Repere>,
    pixels: Receiver<Result<ImageRvba, String>>,
    /// Lâché avec le geste : une prise qui attend encore son tour ne se fait plus.
    _attendue: Arc<()>,
    serie: u64,
}
#[derive(Default)]
pub(super) struct Session {
    phase: Phase,
    fenetres: Vec<Cible>,
    permises: Vec<Cible>,
    dernier_id: Option<String>,
    serie: u64,
    presse: bool,
    /// Les gestes dont l'image n'est pas encore là, dans leur ordre.
    en_cours: VecDeque<EnCours>,
    groupes: Vec<Groupe>,
    retraits: Vec<(usize, Groupe)>,
    propositions: bool,
    manuelle: Option<Arc<ImageRvba>>,
    /// L'étape à reprendre à laquelle va l'image choisie.
    reprise: Option<usize>,
    debut: Option<Repere>,
    vue: Option<(Arc<ImageRvba>, Tuiles)>,
    message: Option<String>,
    index: usize,
    /// On a demandé d'abandonner ces prises : la question est posée.
    a_confirmer: bool,
    /// C'est la fenêtre qu'on fermait, et ce qu'elle aurait perdu alors.
    retenue: Option<Contenu>,
}

/// Les gestes tels qu'ils sont : une consigne retouchée ou une image fournie comptent autant
/// qu'un geste de plus.
#[derive(PartialEq)]
struct Contenu {
    /// Pour chaque étape : sa consigne, l'image montrée, et l'image de chacun de ses gestes.
    groupes: Vec<(String, usize, Vec<Option<usize>>)>,
    manuelle: bool,
}

/// Les prises se suivent, même quand les gestes se pressent : les captures ciblées des
/// systèmes ne sont pas faites pour se chevaucher.
fn photographier(cible: Cible, attendue: Weak<()>) -> Receiver<Result<ImageRvba, String>> {
    static TOUR: Mutex<()> = Mutex::new(());
    let (tx, pixels) = mpsc::channel();
    // Un fil qui ne démarre pas ferme le canal : la prise compte pour manquée.
    let _ = std::thread::Builder::new().spawn(move || {
        let _tour = TOUR.lock().unwrap_or_else(PoisonError::into_inner);
        // La session s'est arrêtée entre-temps : plus rien ne se photographie.
        if attendue.upgrade().is_some() {
            let _ = tx.send(ciblee::prise(&cible));
        }
    });
    pixels
}

impl Session {
    /// Les gestes finis restent, à reprendre quand leur image n'est pas arrivée : l'auteur les a
    /// faits. Seul un appui encore en cours s'oublie.
    fn interrompre(&mut self, phase: Phase) {
        // Lâcher le récepteur invalide aussi une prise encore dans le système.
        for e in std::mem::take(&mut self.en_cours) {
            let Some(vers) = e.arrivee else { continue };
            self.ajouter(match e.pixels.try_recv() {
                Ok(Ok(image)) => Geste::nouveau(Arc::new(image), e.de, vers, e.serie),
                _ => Geste::a_reprendre(&e),
            });
        }
        self.dernier_id = None;
        self.presse = true;
        self.phase = phase;
        self.serie += 1;
    }

    /// Une erreur interrompt la prise. Les gestes dont l'image n'est pas venue restent, à
    /// reprendre : l'auteur les a faits, et rien ne dirait qu'il en manque un.
    fn echouer(&mut self, e: String) {
        for g in std::mem::take(&mut self.en_cours) {
            self.ajouter(Geste::a_reprendre(&g));
        }
        self.interrompre(Phase::Relecture);
        self.message = Some(e);
    }

    /// Ce que rien n'a encore écrit : les gestes, ceux dont l'image arrive, et l'image prise qui
    /// attend le sien.
    fn a_perdre(&self) -> usize {
        let gestes: usize = self.groupes.iter().map(|g| g.gestes.len()).sum();
        gestes + self.en_cours.len() + usize::from(self.manuelle.is_some())
    }

    fn contenu(&self) -> Contenu {
        let image = |g: &Geste| g.image.as_ref().map(|i| Arc::as_ptr(i) as usize);
        let groupe = |g: &Groupe| {
            let images = g.gestes.iter().map(image).collect();
            (g.legende.clone(), g.image, images)
        };
        Contenu {
            groupes: self.groupes.iter().map(groupe).collect(),
            manuelle: self.manuelle.is_some(),
        }
    }

    /// Vrai, une fois pour ce qui est là, si fermer le perdrait : le dialogue dit comment le
    /// garder et pose la question. Redemander pendant qu'elle est à l'écran l'abandonne.
    pub(super) fn retenir(&mut self) -> bool {
        let redemande = self.a_confirmer && self.retenue.as_ref() == Some(&self.contenu());
        if self.a_perdre() == 0 || redemande {
            return false;
        }
        let dit = tr().procedure.a_la_fermeture.to_owned();
        if matches!(self.phase, Phase::Active | Phase::Pause) {
            // Le panneau flottant n'a pas la place de le dire : on relit, et on le dit là.
            self.echouer(dit);
        } else {
            self.message = Some(dit);
        }
        self.a_confirmer = true;
        self.retenue = Some(self.contenu());
        true
    }

    /// Ces prises sont abandonnées alors que la fenêtre se fermait : elle se ferme.
    pub(super) fn ferme_la_fenetre(&self) -> bool {
        self.retenue.is_some()
    }

    /// « Abandonner la procédure » : aussitôt s'il n'y a rien à perdre, sinon la question.
    fn abandonner(&mut self) -> Action {
        if self.phase != Phase::Choix {
            self.interrompre(Phase::Relecture);
        }
        if self.a_perdre() == 0 {
            return Action::Abandonner;
        }
        self.message = None;
        self.a_confirmer = true;
        self.retenue = None;
        Action::Attendre
    }

    /// La réponse est de garder les prises : la fermeture demandée ne tient plus.
    fn garder(&mut self) {
        self.a_confirmer = false;
        self.retenue = None;
        self.message = None;
    }

    fn ajouter(&mut self, g: Geste) {
        self.index = self.groupes.len();
        self.groupes.push(Groupe::de(g));
    }
    /// Le geste montré sur une image choisie : une nouvelle étape, ou celle à reprendre, qui
    /// garde alors la consigne que l'auteur a écrite.
    fn placer(&mut self, mut g: Geste) {
        let Some(groupe) = self.reprise.take().and_then(|i| self.groupes.get_mut(i)) else {
            return self.ajouter(g);
        };
        let ancien = &mut groupe.gestes[groupe.image];
        if groupe.legende == ancien.consigne() {
            groupe.legende = g.legende.clone();
        }
        if ancien.legende != ancien.consigne() {
            g.legende = ancien.legende.clone();
        }
        g.serie = ancien.serie;
        *ancien = g;
    }
    /// Les étapes sans image ne se créent pas.
    fn a_reprendre(&self) -> usize {
        self.groupes.iter().filter(|g| g.a_reprendre()).count()
    }
    fn retirer(&mut self, i: usize) {
        if i < self.groupes.len() {
            self.retraits.push((i, self.groupes.remove(i)));
            self.index = i.min(self.groupes.len().saturating_sub(1));
        }
    }
    fn restaurer(&mut self) {
        if let Some((i, g)) = self.retraits.pop() {
            self.index = i.min(self.groupes.len());
            self.groupes.insert(self.index, g);
        }
    }
    fn reunir(&mut self, i: usize) {
        if i + 1 >= self.groupes.len() || !self.groupes[i].lier(&self.groupes[i + 1]) {
            return;
        }
        let mut suite = self.groupes.remove(i + 1);
        let g = &mut self.groupes[i];
        g.gestes[0].legende = g.legende.clone();
        suite.gestes[0].legende = suite.legende.clone();
        g.gestes.append(&mut suite.gestes);
        g.legende = format!("{} {}", g.legende, suite.legende);
        // L'option choisie montre d'ordinaire le menu ouvert, sauf si sa prise a manqué.
        g.image = usize::from(g.gestes[1].image.is_some());
    }
    fn separer(&mut self, i: usize) {
        if self.groupes[i].gestes.len() != 2 {
            return;
        }
        let mut groupe = self.groupes.remove(i);
        let originale = format!("{} {}", groupe.gestes[0].legende, groupe.gestes[1].legende);
        if originale != groupe.legende {
            groupe.gestes[groupe.image].legende = groupe.legende;
        }
        self.groupes
            .splice(i..i, groupe.gestes.into_iter().map(Groupe::de));
    }

    fn suivre(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.phase != Phase::Active {
            return Ok(());
        }
        let (point, appui) = ciblee::pointeur().ok_or(tr().procedure.indisponible)?;
        ctx.request_repaint_after(Duration::from_millis(20));
        self.pointer(point, appui, photographier)
    }

    fn pointer(
        &mut self,
        point: [f64; 2],
        appui: bool,
        prendre: impl FnOnce(Cible, Weak<()>) -> Receiver<Result<ImageRvba, String>>,
    ) -> Result<(), String> {
        let t = &tr().procedure;
        if appui && !self.presse {
            if let Some((f, de)) = self
                .permises
                .iter()
                .find_map(|f| Some((f.clone(), f.relatif(point)?)))
            {
                // Un double clic, ou un geste plus rapide que la prise : chacun attend son
                // image, et compte déjà pour elle.
                let images: Vec<usize> = self
                    .groupes
                    .iter()
                    .flat_map(|g| &g.gestes)
                    .chain(self.retraits.iter().flat_map(|(_, g)| &g.gestes))
                    .filter_map(|g| g.image.as_ref())
                    .map(|i| i.octets().len())
                    .collect();
                let attendues = self.en_cours.len() * images.iter().max().unwrap_or(&0);
                let plein = images.iter().sum::<usize>() + attendues >= 512 * 1024 * 1024;
                if self.dernier_id.as_ref() != Some(&f.id) {
                    self.serie += 1;
                    self.dernier_id = Some(f.id.clone());
                }
                let attendue = Arc::new(());
                self.en_cours.push_back(EnCours {
                    cible: f.clone(),
                    de,
                    arrivee: None,
                    pixels: if plein {
                        mpsc::channel().1
                    } else {
                        prendre(f, Arc::downgrade(&attendue))
                    },
                    _attendue: attendue,
                    serie: self.serie,
                });
                if plein {
                    return Err(t.memoire.into());
                }
            } else {
                self.dernier_id = None;
            }
        }
        self.presse = appui;
        if let Some(e) = self.en_cours.back_mut()
            && !appui
            && e.arrivee.is_none()
        {
            e.arrivee = Some(e.cible.relatif(point).ok_or(t.hors_perimetre)?);
        }
        while let Some(e) = self.en_cours.front()
            && let Some(vers) = e.arrivee
        {
            let image = match e.pixels.try_recv() {
                Ok(r) => r?,
                Err(TryRecvError::Disconnected) => return Err(t.indisponible.into()),
                Err(TryRecvError::Empty) => break,
            };
            let g = Geste::nouveau(Arc::new(image), e.de, vers, e.serie);
            self.en_cours.pop_front();
            self.ajouter(g);
        }
        Ok(())
    }
    fn convertir(&self, apres: usize, c: &Partage) -> Result<Vec<Etape>, String> {
        if c.profils().confidentiel() {
            return Err(tr().mode_operatoire.prive.into());
        }
        let profils = c.profils();
        let styles = profils
            .liste
            .get(profils.actif)
            .and_then(|p| p.styles.as_ref())
            .map(Styles::du_theme)
            .unwrap_or_default();
        self.groupes
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let numero = (apres + i + 1) as u32;
                let nom = format!("{} {numero}", tr().mode_operatoire.etape);
                let mut e = Etape::nouvelle(
                    versions::representation(Path::new(""), &nom, true, None),
                    nom,
                );
                e.variante = Some(g.choix().annoter(numero, &styles)?);
                e.legende = g.legende.clone();
                Ok(e)
            })
            .collect()
    }
}

#[derive(Default, PartialEq, Eq)]
enum Action {
    #[default]
    Attendre,
    Abandonner,
    Creer,
}

impl Session {
    fn compte(&self) -> String {
        let nombre: usize = self.groupes.iter().map(|g| g.gestes.len()).sum();
        format!(
            "{} · {nombre}    /    {}",
            tr().procedure.geste,
            (tr().mode_operatoire.nombre_d_etapes)(self.groupes.len())
        )
    }

    fn commandes(&mut self, ui: &mut egui::Ui) -> Action {
        let t = &tr().procedure;
        let mut action = Action::Attendre;
        let active = self.phase == Phase::Active;
        if ui.input(|i| i.viewport().close_requested() || i.viewport().minimized == Some(true)) {
            self.interrompre(Phase::Relecture);
            return action;
        }
        ui.heading(if active { t.actif } else { t.pause });
        ui.label(self.compte());
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if active { t.pause_action } else { t.reprendre })
                .clicked()
            {
                self.interrompre(if active { Phase::Pause } else { Phase::Active });
            }
            if ui.button(t.arret).clicked() {
                self.interrompre(Phase::Relecture)
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.groupes.is_empty(), egui::Button::new(t.retirer))
                .clicked()
            {
                self.retirer(self.groupes.len() - 1)
            }
            if ui
                .add_enabled(!self.retraits.is_empty(), egui::Button::new(t.restaurer))
                .clicked()
            {
                self.restaurer()
            }
            if ui.button(t.abandonner).clicked() {
                action = self.abandonner();
            }
        });
        ui.separator();
        ui.label(t.perimetre);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for f in &self.permises {
                ui.label(format!("{} · {}", f.application, f.titre));
            }
        });
        action
    }

    fn montrer(&mut self, ui: &mut egui::Ui, image: Arc<ImageRvba>, geste: Option<&Geste>) {
        if !self
            .vue
            .as_ref()
            .is_some_and(|(i, _)| Arc::ptr_eq(i, &image))
        {
            self.vue = Some((image.clone(), partage::charger(ui.ctx(), &image)));
        }
        let taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
        let zone = Vec2::new(
            ui.available_width(),
            (ui.ctx().content_rect().height() * 0.43).max(120.),
        );
        let k = (zone.x / taille.x).min(zone.y / taille.y);
        let (r, rep) = ui.allocate_exact_size(zone, Sense::click_and_drag());
        let cadre = Rect::from_center_size(r.center(), taille * k);
        let p = ui.painter().with_clip_rect(r);
        for (portion, texture) in &self.vue.as_ref().unwrap().1 {
            p.image(
                texture.id(),
                Rect::from_min_size(cadre.min + portion.min.to_vec2() * k, portion.size() * k),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let point = |pos: Pos2| {
            cadre.contains(pos).then(|| {
                [
                    (pos.x - cadre.min.x) / cadre.width(),
                    (pos.y - cadre.min.y) / cadre.height(),
                ]
            })
        };
        let place = |[x, y]: Repere| cadre.min + Vec2::new(x * cadre.width(), y * cadre.height());
        let dessiner = |de: Repere, vers: Repere| {
            let (a, b) = (place(de), place(vers));
            for (epaisseur, c) in [(5., Color32::WHITE), (2., Color32::from_rgb(206, 46, 57))] {
                p.circle_stroke(a, 9., Stroke::new(epaisseur, c));
                if a.distance(b) > 3. {
                    p.arrow(a, b - a, Stroke::new(epaisseur, c));
                }
            }
        };
        if let Some(g) = geste {
            dessiner(g.de, g.vers);
            return;
        }
        if rep.drag_started() {
            self.debut = ui.input(|i| i.pointer.press_origin()).and_then(point);
        }
        let fin = rep.interact_pointer_pos().and_then(point);
        if let (Some(a), Some(b)) = (self.debut, fin) {
            dessiner(a, b)
        }
        if rep.clicked() || rep.drag_stopped() {
            let debut = if rep.clicked() {
                fin
            } else {
                self.debut.take()
            };
            if let (Some(de), Some(vers)) = (debut, fin) {
                self.placer(Geste::nouveau(image, de, vers, self.serie));
                self.manuelle = None;
                self.message = None;
            }
        }
    }

    fn selection(&mut self, ui: &mut egui::Ui) {
        let t = &tr().procedure;
        ui.label(if cfg!(target_os = "linux") {
            t.sans_suivi
        } else {
            t.autorisation
        });
        if ui.button(t.choisir).clicked() {
            self.fenetres = ciblee::lister();
            self.permises.clear();
            self.message = self.fenetres.is_empty().then(|| t.indisponible.to_owned());
        }
        if !self.fenetres.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(164.)
                .id_salt("choix-fenetres")
                .show(ui, |ui| {
                    for f in &self.fenetres {
                        let mut choisie = self.permises.contains(f);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .checkbox(&mut choisie, format!("{} · {}", f.application, f.titre))
                                .changed()
                            {
                                if choisie {
                                    self.permises.push(f.clone())
                                } else {
                                    self.permises.retain(|a| a != f)
                                }
                            }
                            if choisie && ui.button(t.prendre).clicked() {
                                match ciblee::prise(f) {
                                    Ok(image) => {
                                        self.manuelle = Some(Arc::new(image));
                                        self.message = None;
                                        if self.dernier_id.as_ref() != Some(&f.id) {
                                            self.serie += 1;
                                            self.dernier_id = Some(f.id.clone());
                                        }
                                    }
                                    Err(e) => self.message = Some(e),
                                }
                            }
                        });
                    }
                });
            if !cfg!(target_os = "linux")
                && ui
                    .add_enabled(!self.permises.is_empty(), egui::Button::new(t.demarrer))
                    .clicked()
            {
                self.interrompre(Phase::Active);
                self.message = None;
            }
        }
    }

    /// L'image choisie dans la bibliothèque, à montrer pour y indiquer le geste.
    fn depuis_la_bibliotheque(&mut self, f: &Fiche, reprise: Option<usize>, c: &Partage) -> bool {
        match crate::comparaison::Source::pour_une_neuve(&f.visible, c) {
            Ok(image) => {
                self.manuelle = Some(image);
                self.reprise = reprise;
                self.message = None;
                self.phase = Phase::Relecture;
                true
            }
            Err(e) => {
                self.message = Some(e);
                false
            }
        }
    }

    fn relire(&mut self, ui: &mut egui::Ui, inv: &Inventaire, c: &Partage) {
        let t = &tr().procedure;
        let m = &tr().mode_operatoire;
        ui.horizontal_wrapped(|ui| {
            ui.strong(self.compte());
            ui.checkbox(&mut self.propositions, t.groupes);
            if ui
                .add_enabled(!self.retraits.is_empty(), egui::Button::new(t.restaurer))
                .clicked()
            {
                self.restaurer()
            }
        });
        if self.groupes.is_empty() {
            return;
        }
        egui::ScrollArea::horizontal()
            .id_salt("numeros")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for i in 0..self.groupes.len() {
                        let alerte = if self.groupes[i].a_reprendre() {
                            " !"
                        } else {
                            ""
                        };
                        ui.selectable_value(&mut self.index, i, format!("{}{alerte}", i + 1));
                    }
                });
            });
        let i = self.index;
        let g = self.groupes[i].choix().clone();
        if let Some(image) = &g.image {
            self.montrer(ui, image.clone(), Some(&g));
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(apparence::jetons().erreur, t.sans_image);
                if let Some(f) = revision::choix(ui, t.fournir, inv) {
                    self.depuis_la_bibliotheque(&f, Some(i), c);
                }
            });
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.groupes[i].legende)
                .id_salt(("geste", i))
                .desired_width(f32::INFINITY),
        );
        let suivant = self.groupes.get(i + 1);
        let lier = suivant.is_some_and(|b| self.groupes[i].lier(b));
        if self.propositions && lier {
            let b = suivant.unwrap();
            if self.groupes[i].doublon(b) {
                ui.label(t.meme_image);
            } else if self.groupes[i].menu_et_option(b) {
                ui.label(t.menu);
            }
            ui.label(format!("{} · {}", i + 2, b.legende));
        }
        ui.horizontal_wrapped(|ui| {
            if self.groupes[i].gestes.len() > 1 {
                if ui.button(t.choisir_image).clicked() {
                    self.groupes[i].image = 1 - self.groupes[i].image;
                }
                if ui.button(t.separer).clicked() {
                    self.separer(i)
                }
            } else {
                if g.image.is_some() && !g.glissement() && ui.button(t.proposer).clicked() {
                    let langue = c.langue_du_texte();
                    let nom = g.nommer(|i| {
                        crate::lecture::lire_les_mots(i, langue.as_deref()).unwrap_or_default()
                    });
                    self.message = nom.is_none().then(|| t.aucun.to_owned());
                    self.groupes[i].gestes[0].nom = nom;
                }
                if let Some(nom) = g.nom.as_deref() {
                    let texte = t.choix.replace("{}", nom);
                    if ui.button(&texte).clicked() {
                        self.groupes[i].legende = texte;
                    }
                }
                if lier && ui.button(t.grouper).clicked() {
                    self.reunir(i)
                }
            }
            if ui.add_enabled(i > 0, egui::Button::new(m.monter)).clicked() {
                self.groupes.swap(i, i - 1);
                self.index -= 1;
            }
            if ui
                .add_enabled(i + 1 < self.groupes.len(), egui::Button::new(m.descendre))
                .clicked()
            {
                self.groupes.swap(i, i + 1);
                self.index += 1;
            }
            if ui.button(m.retirer).clicked() {
                self.retirer(i);
            }
        });
    }

    fn panneau(&mut self, ui: &mut egui::Ui, inv: &Inventaire, c: &Partage) -> Action {
        let t = &tr().procedure;
        let mut action = Action::Attendre;
        ui.heading(t.titre);
        if self.a_confirmer && self.a_perdre() == 0 {
            self.garder();
        }
        if let Some(e) = &self.message {
            ui.colored_label(apparence::jetons().erreur, e);
        }
        if self.a_confirmer {
            composants::echec(ui, t.a_confirmer);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.garder).clicked() {
                    self.garder();
                }
                if ui.button(t.abandonner).clicked() {
                    action = Action::Abandonner;
                }
            });
            ui.separator();
            self.relire(ui, inv, c);
            return action;
        }
        if let Some(image) = &self.manuelle {
            ui.label(t.cible);
            self.montrer(ui, image.clone(), None);
            if ui.button(tr().commun.annuler).clicked() {
                self.manuelle = None;
                self.reprise = None;
                self.debut = None;
            }
            return action;
        }
        if self.phase == Phase::Choix {
            self.selection(ui);
        } else if ui.button(t.choisir).clicked() {
            self.phase = Phase::Choix;
            self.permises.clear();
            self.fenetres.clear();
        }
        ui.horizontal_wrapped(|ui| {
            if let Some(f) = revision::choix(ui, t.manuel, inv)
                && self.depuis_la_bibliotheque(&f, None, c)
            {
                // La provenance de la bibliothèque reste locale au brouillon.
                let source = f
                    .provenance
                    .and_then(|p| p.application)
                    .filter(|a| !a.is_empty())
                    .map(|a| format!("bibliotheque-{a}"));
                if source.is_none() || self.dernier_id != source {
                    self.serie += 1;
                }
                self.dernier_id = source;
            }
            if self.phase == Phase::Choix
                && !self.groupes.is_empty()
                && ui.button(t.terminer).clicked()
            {
                self.interrompre(Phase::Relecture)
            }
            if ui.button(t.abandonner).clicked() {
                action = self.abandonner();
            }
            let manquantes = self.a_reprendre();
            let pret = !self.groupes.is_empty() && manquantes == 0;
            if ui
                .add_enabled(pret, egui::Button::new(t.affecter))
                .clicked()
            {
                action = Action::Creer;
            }
            if manquantes > 0 {
                ui.label((t.images_manquantes)(manquantes));
            }
        });
        ui.weak(t.protection);
        ui.separator();
        self.relire(ui, inv, c);
        action
    }
}

impl Dialogue {
    pub(super) fn suivre_procedure(
        &mut self,
        ctx: &egui::Context,
        inv: &Inventaire,
        c: &Partage,
    ) -> bool {
        let Some(mut s) = self.atelier.procedure.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let mut action = Action::Attendre;
        if matches!(s.phase, Phase::Active | Phase::Pause) {
            action = ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("procedure-active"),
                crate::plateforme::panneau(tr().procedure.titre, true)
                    .with_inner_size([410., 236.])
                    .with_min_inner_size([328., 184.]),
                |ui, _| {
                    egui::CentralPanel::default()
                        .show(ui, |ui| s.commandes(ui))
                        .inner
                },
            );
            if let Err(e) = s.suivre(ctx) {
                s.echouer(e);
            }
            if s.phase == Phase::Relecture {
                ctx.request_repaint();
            }
        } else {
            egui::Modal::new(Id::unique("prise-de-procedure")).show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 90.).clamp(310., 800.));
                let hauteur = (ctx.content_rect().height() - 76.).max(200.);
                let taille = if s.manuelle.is_some() || !s.groupes.is_empty() {
                    hauteur
                } else if !s.fenetres.is_empty() {
                    hauteur.min(520.)
                } else {
                    hauteur.min(300.)
                };
                ui.set_height(taille);
                egui::ScrollArea::vertical()
                    .id_salt((s.manuelle.is_some(), s.groupes.is_empty()))
                    .max_height(taille)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        action = s.panneau(ui, inv, c);
                    });
            });
        }
        match action {
            Action::Abandonner => {
                if s.ferme_la_fenetre() {
                    self.reprendre_la_fermeture();
                }
            }
            Action::Creer => match s.convertir(self.etapes.len(), c) {
                Ok(etapes) => {
                    self.etapes.extend(etapes);
                    self.sauvegarder(ctx, c, false);
                }
                Err(e) => {
                    s.message = Some(e);
                    self.atelier.procedure = Some(s);
                }
            },
            Action::Attendre => self.atelier.procedure = Some(s),
        }
        true
    }
}

#[cfg(test)]
impl Session {
    pub(super) fn avec_une_prise() -> Self {
        let image = ImageRvba::new(200, 100, vec![255; 80000]).unwrap();
        let mut s = Session {
            phase: Phase::Relecture,
            ..Default::default()
        };
        s.ajouter(Geste::nouveau(Arc::new(image), [0.3; 2], [0.3; 2], 1));
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clic(serie: u64) -> Geste {
        Geste::nouveau(
            Arc::new(ImageRvba::new(200, 100, vec![255; 80000]).unwrap()),
            [0.3, 0.6],
            [0.3, 0.6],
            serie,
        )
    }
    #[test]
    fn une_illustration_a_revoir_ne_devient_pas_l_image_d_une_etape() {
        let racine =
            std::env::temp_dir().join(format!("ccraft-etape-retenue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let [illustree, pixelisee] = crate::comparaison::captures_a_retenir(&racine);
        let c = Partage::depuis(Ok(racine.join("reglages.json")));
        let mut s = Session::default();
        let mut choisir = |visible: PathBuf| {
            let mut f = versions::representation(Path::new(""), "a", true, None);
            f.visible = visible;
            (s.depuis_la_bibliotheque(&f, None, &c), s.message.take())
        };
        assert_eq!(
            choisir(illustree),
            (false, Some(tr().illustration.revoir.into()))
        );
        assert_eq!(choisir(pixelisee), (true, None));
        std::fs::remove_dir_all(&racine).unwrap();
    }
    #[test]
    fn deux_images_identiques_ne_suppriment_rien_et_une_pause_separe() {
        let mut s = Session::default();
        for serie in [1, 1, 2] {
            s.ajouter(clic(serie));
        }
        assert!(s.groupes[0].doublon(&s.groupes[1]));
        s.groupes[0].legende = "Format".into();
        s.groupes[1].legende = "CSV".into();
        s.reunir(0);
        assert_eq!(s.groupes.len(), 2);
        assert_eq!(s.groupes[0].legende, "Format CSV");
        s.retirer(0);
        s.restaurer();
        s.separer(0);
        assert_eq!(s.groupes[1].legende, "CSV");
        s.reunir(1);
        assert_eq!(s.groupes.len(), 3);
        assert_eq!(s.groupes[0].legende, "Format");
    }
    #[test]
    fn le_libelle_est_une_commande_isolee_sans_valeur_de_champ() {
        let g = clic(1);
        let mut l = LigneLue {
            texte: "Format".into(),
            cadre: [53., 53., 41., 16.],
            mots: vec![],
        };
        assert_eq!(g.libelle(&[l.clone()]).as_deref(), Some("Format"));
        assert!(g.libelle(&[l.clone(), l.clone()]).is_none());
        for v in ["Format alice@example.org", "Nom", "1234", ""] {
            l.texte = v.into();
            assert!(g.libelle(&[l.clone()]).is_none());
        }
    }
    /// Le moteur saute souvent un texte blanc sur un bouton coloré, ou le colle à la ligne d'à
    /// côté. Le libellé visé se relit seul, sur le fond de son bouton.
    #[test]
    fn un_libelle_blanc_sur_un_bouton_colore_se_lit_seul() {
        let elements = [
            Element::Texte([30., 90.], "Taille : 14 Ko"),
            Element::Bouton([300., 80., 140., 40.], "Fermer"),
        ];
        let ligne = |texte: &str, l: f32, h: f32| LigneLue {
            texte: texte.into(),
            cadre: [0., 0., l, h],
            mots: vec![],
        };
        for k in [1., 2.] {
            let (image, _) = ecran(k, [500., 200.], &elements);
            let g = |x, y| Geste::nouveau(Arc::new(image.clone()), [x, y], [x, y], 1);
            // L'image entière : une ligne qui mêle le champ et le bouton. Le bouton seul : son nom.
            let lire = |i: &ImageRvba| {
                let (l, h) = (i.largeur() as f32, i.hauteur() as f32);
                let bleu = i
                    .octets()
                    .chunks(4)
                    .filter(|p| p[..3] == [48, 98, 220])
                    .count();
                let seul = bleu as f32 > l * h * 0.4 && l < 90. * k && h < 30. * k;
                vec![ligne(
                    if seul {
                        "Fermer"
                    } else {
                        "Taille : 14 Ko Fermer"
                    },
                    l,
                    h,
                )]
            };
            assert_eq!(g(0.74, 0.5).nommer(lire).as_deref(), Some("Fermer"), "{k}×");
            // Une valeur de champ ne devient pas une commande.
            assert_eq!(g(0.1, 0.5).nommer(lire), None, "{k}×");
        }
    }
    enum Element {
        /// Un fond, son cadre, et son libellé, centré.
        Bouton([f32; 4], &'static str),
        /// Une rangée de menu, sans contour, sur le fond du menu.
        Option([f32; 4], &'static str),
        Texte([f32; 2], &'static str),
        Fond([f32; 4]),
    }
    /// Un écran d'essai à `k` pixels par point, et l'encre de chacun de ses textes.
    fn ecran(
        k: f32,
        [l, h]: [f32; 2],
        elements: &[Element],
    ) -> (ImageRvba, Vec<ccraft_coeur::RectPx>) {
        use serde_json::json;
        let (lp, hp) = ((l * k).round() as u32, (h * k).round() as u32);
        let fond = [245, 246, 250, 255].repeat((lp * hp) as usize);
        let mut p = Prise::image(&ImageRvba::new(lp, hp, fond).unwrap()).unwrap();
        let (mut aplats, mut textes) = (vec![], vec![]);
        for e in elements {
            let mut aplat = |[x, y, l, h]: [f32; 4], teinte: &str| {
                let zone = json!({ "x": x * k, "y": y * k, "largeur": l * k, "hauteur": h * k });
                aplats.push(json!({ "type": "rectangle", "zone": zone, "fond": teinte }));
            };
            let mut texte = |[x, y]: [f32; 2], t: &str, teinte: &str| {
                textes.push(json!({
                    "type": "texte", "position": [x * k, y * k], "texte": t,
                    "taille": 15. * k, "graisse": "normale", "couleur": teinte
                }));
            };
            match e {
                Element::Bouton(z, t) => {
                    aplat(*z, "#3062dc");
                    // Centré à l'œil : une lettre fait environ huit points de large.
                    let large = t.chars().count() as f32 * 8.;
                    let place = [z[0] + (z[2] - large) / 2., z[1] + z[3] / 2. - 9.];
                    texte(place, t, "#ffffff");
                }
                Element::Option([x, y, _, h], t) => {
                    texte([x + 14., y + h / 2. - 9.], t, "#1a1a1a");
                }
                Element::Texte(p, t) => texte(*p, t, "#1a1a1a"),
                Element::Fond(z) => aplat(*z, "#ffffff"),
            }
        }
        let mut rendre = |objets: Vec<serde_json::Value>| {
            p.document.annotations = serde_json::from_value(objets.into()).unwrap();
            let boites: Vec<_> = p.document.annotations.iter().map(|a| a.boite()).collect();
            (p.origine().unwrap().aplatir(&p.document).unwrap(), boites)
        };
        let rang = aplats.len();
        let (sans, _) = rendre(aplats.clone());
        let (avec, boites) = rendre(aplats.into_iter().chain(textes).collect());
        let encres = boites[rang..].iter().map(|b| {
            let b = b.unwrap();
            let mut encre = [u32::MAX, u32::MAX, 0, 0];
            for y in (b.y.max(0.) as u32)..((b.y + b.hauteur) as u32 + 1).min(hp) {
                for x in (b.x.max(0.) as u32)..((b.x + b.largeur) as u32 + 1).min(lp) {
                    if sans.pixel(x, y) != avec.pixel(x, y) {
                        let [a, b, c, d] = encre;
                        encre = [a.min(x), b.min(y), c.max(x), d.max(y)];
                    }
                }
            }
            let [x, y, c, d] = encre;
            ccraft_coeur::RectPx {
                x,
                y,
                largeur: c + 1 - x,
                hauteur: d + 1 - y,
            }
        });
        let encres = encres.collect();
        let ppp = f64::from(k) * crate::plateforme::PPP_DE_BASE;
        let densite = (k > 1.).then(|| ccraft_coeur::Densite::depuis_ppp(ppp));
        (avec.avec_densite(densite.flatten()), encres)
    }

    /// 109.2 : à 1× comme à 2×, le numéro et la flèche ont la même taille apparente, et aucun
    /// ne couvre un texte : ni le libellé visé, ni l'option voisine, ni une phrase à côté.
    #[test]
    fn les_reperes_suivent_la_densite_et_laissent_les_textes_lisibles() {
        use Element::{Bouton, Fond, Option, Texte};
        let boutons = vec![
            Texte([30., 20.], "Commandes du jour"),
            Texte([30., 90.], "Client : Camille Exemple"),
            Texte([30., 130.], "Total : 128,40 €"),
            Texte([30., 170.], "Statut : en attente depuis ce matin"),
            Bouton([500., 90., 140., 40.], "Exporter"),
            Bouton([500., 150., 140., 40.], "Archiver"),
            Bouton([640., 260., 100., 40.], "Suite"),
        ];
        let mut menus = vec![
            Texte([200., 90.], "Client : Camille Exemple"),
            Texte([200., 130.], "Total : 128,40 €"),
            Bouton([20., 20., 100., 34.], "Format"),
            Fond([20., 60., 150., 130.]),
            Fond([560., 60., 170., 124.]),
        ];
        let noms = ["Tableur", "Document PDF", "Texte brut", "Image"];
        for (i, nom) in noms.into_iter().enumerate() {
            menus.push(Option([20., 65. + 30. * i as f32, 150., 30.], nom));
        }
        for (i, nom) in noms.into_iter().take(3).enumerate() {
            menus.push(Option([560., 65. + 38. * i as f32, 170., 38.], nom));
        }
        let coin = vec![
            Bouton([0., 0., 90., 34.], "Fichier"),
            Bouton([92., 0., 90., 34.], "Edition"),
            Bouton([184., 0., 90., 34.], "Format"),
            Texte([12., 60.], "Aucun document ouvert pour le moment"),
        ];
        type Cibles = Vec<(&'static str, [f32; 2])>;
        let ecrans: [(Vec<Element>, Cibles); 3] = [
            (
                boutons,
                vec![
                    ("bouton", [570., 110.]),
                    ("bouton du dessous", [570., 170.]),
                    ("bouton au bord", [690., 280.]),
                    ("lien dans une phrase", [90., 180.]),
                ],
            ),
            (
                menus,
                vec![
                    ("option du menu de gauche", [70., 110.]),
                    ("première option", [610., 84.]),
                    ("option du milieu", [610., 122.]),
                    ("dernière option", [610., 160.]),
                ],
            ),
            (coin, vec![("bouton au coin", [45., 17.])]),
        ];
        let styles = Styles::default();
        let attendue = styles
            .reglages_de(Outil::Numero, &Reglages::default())
            .taille_d_etape();
        let taille = [740., 300.];
        let essayer = |k: f32, elements: &[Element], cibles: &[(&str, [f32; 2])]| {
            let (image, textes) = ecran(k, taille, elements);
            let image = Arc::new(image);
            let mut defauts = vec![];
            for (nom, [x, y]) in cibles {
                let mut defaut = |quoi: String| defauts.push(format!("{nom}, {k}× : {quoi}"));
                let de = [x / taille[0], y / taille[1]];
                let g = Geste::nouveau(image.clone(), de, de, 1);
                let p = g.annoter(3, &styles).unwrap();
                let rendu = p.origine().unwrap().aplatir(&p.document).unwrap();
                for z in &textes {
                    let couverts = (z.y..z.y + z.hauteur)
                        .flat_map(|y| (z.x..z.x + z.largeur).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            let (a, b) = (image.pixel(x, y), rendu.pixel(x, y));
                            (0..3).map(|i| a[i].abs_diff(b[i]) as u32).sum::<u32>() > 40
                        })
                        .count();
                    if couverts > 0 {
                        defaut(format!("{couverts} px de texte couverts"));
                    }
                }
                for a in &p.document.annotations {
                    match a {
                        Annotation::Etape {
                            taille: t, centre, ..
                        } => {
                            if (t - attendue * k).abs() > 0.1 {
                                defaut(format!("numéro de {t} px"));
                            }
                            let r = t / 2.;
                            let (l, h) = (image.largeur() as f32, image.hauteur() as f32);
                            if centre.x < r || centre.y < r || centre.x > l - r || centre.y > h - r
                            {
                                defaut("numéro coupé".into());
                            }
                        }
                        // La flèche dit encore de quoi elle parle.
                        Annotation::Fleche { vers, .. } => {
                            let loin = (vers.x / k - x).hypot(vers.y / k - y);
                            // De tous les textes, elle touche presque le sien, pas le voisin.
                            let a = |z: &ccraft_coeur::RectPx, x: f32, y: f32| {
                                let (g, h) = (z.x as f32 / k, z.y as f32 / k);
                                let (d, b) = (g + z.largeur as f32 / k, h + z.hauteur as f32 / k);
                                (x - x.clamp(g, d)).hypot(y - y.clamp(h, b))
                            };
                            let mut ecarts: Vec<_> = textes
                                .iter()
                                .map(|z| (a(z, *x, *y), a(z, vers.x / k, vers.y / k)))
                                .collect();
                            ecarts.sort_by(|a, b| a.0.total_cmp(&b.0));
                            let voisin = ecarts[1..].iter().map(|e| e.1).fold(f32::MAX, f32::min);
                            if ecarts[0].1 * 1.5 > voisin {
                                defaut(format!(
                                    "pointe à {:.0} points de son libellé, {voisin:.0} du voisin",
                                    ecarts[0].1
                                ));
                            }
                            if loin > 85. {
                                defaut(format!("pointe à {loin:.0} points"));
                            }
                        }
                        _ => {}
                    }
                }
            }
            defauts
        };
        let defauts: Vec<String> = std::thread::scope(|s| {
            let essayer = &essayer;
            let fils: Vec<_> = [1., 2.]
                .into_iter()
                .flat_map(|k| ecrans.iter().map(move |(e, c)| (k, e, c)))
                .map(|(k, e, c)| s.spawn(move || essayer(k, e, c)))
                .collect();
            fils.into_iter().flat_map(|f| f.join().unwrap()).collect()
        });
        assert!(defauts.is_empty(), "{defauts:#?}");
    }

    /// 108.3 : fermer pendant l'enregistrement perdait les prises et les gestes dont l'image
    /// n'est pas encore là.
    #[test]
    fn la_fermeture_retient_les_gestes_en_cours_et_les_montre() {
        let mut s = active();
        assert!(!s.retenir(), "rien n'est encore pris");
        assert!(s.phase == Phase::Active);
        cliquer(&mut s, [60., 60.]).unwrap().send(image()).unwrap();
        s.pointer([0., 0.], false, |_, _| unreachable!()).unwrap();
        let _attendue = cliquer(&mut s, [120., 20.]).unwrap();
        assert!(s.retenir());
        assert!(
            s.phase == Phase::Relecture,
            "le panneau rend la main au dialogue"
        );
        assert_eq!((s.groupes.len(), s.a_reprendre()), (2, 1));
        assert_eq!(s.message.as_deref(), Some(tr().procedure.a_la_fermeture));
        assert!(!s.retenir());
        // Une prise de plus se redit.
        s.ajouter(clic(3));
        assert!(s.retenir());
        // L'image prise sans son geste compte aussi.
        let mut s = Session {
            manuelle: clic(1).image,
            ..Default::default()
        };
        assert!(s.retenir());
        assert!(s.phase == Phase::Choix, "la liste des fenêtres reste");
    }

    /// 108.2 : sous Linux, l'enregistreur disait que les clics étaient retenus, puis qu'ils ne
    /// l'étaient pas.
    #[test]
    fn l_enregistreur_ne_dit_que_ce_que_ce_systeme_fait() {
        let ctx = egui::Context::default();
        crate::apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(Default::default(), |ui| Session::default().selection(ui));
        sortie.textures_delta.clear();
        let dit = |texte: &str| {
            sortie.shapes.iter().any(|s| match &s.shape {
                egui::Shape::Text(t) => t.galley.text() == texte,
                _ => false,
            })
        };
        let t = &tr().procedure;
        assert_ne!(dit(t.autorisation), dit(t.sans_suivi));
        assert_eq!(dit(t.sans_suivi), cfg!(target_os = "linux"));
    }

    /// 108.3 : « Abandonner la procédure » effaçait tout en un clic.
    #[test]
    fn abandonner_des_prises_se_confirme() {
        let mut vide = Session::default();
        assert!(vide.abandonner() == Action::Abandonner, "rien à perdre");
        let mut s = Session::avec_une_prise();
        assert!(s.abandonner() == Action::Attendre);
        assert!(s.a_confirmer);
        assert_eq!(s.groupes.len(), 1);
    }

    #[test]
    fn aucune_prise_en_pause_ni_apres_arret() {
        for phase in [Phase::Pause, Phase::Relecture] {
            let (tx, pixels) = mpsc::channel();
            let cible = Cible {
                id: "1".into(),
                pid: 1,
                application: String::new(),
                titre: String::new(),
                cadre: [0., 0., 100., 100.],
            };
            let mut s = Session {
                phase: Phase::Active,
                en_cours: VecDeque::from([EnCours {
                    cible,
                    de: [0.5; 2],
                    arrivee: None,
                    pixels,
                    _attendue: Arc::new(()),
                    serie: 0,
                }]),
                ..Default::default()
            };
            s.interrompre(phase);
            assert!(tx.send(Ok((*clic(1).image.unwrap()).clone())).is_err());
            assert!(s.suivre(&egui::Context::default()).is_ok());
            assert!(s.groupes.is_empty());
        }
    }
    type Envoi = mpsc::Sender<Result<ImageRvba, String>>;

    /// Une session active sur une fenêtre de 200 × 100, et de quoi appuyer et relâcher.
    fn active() -> Session {
        let cible = Cible {
            id: "1".into(),
            pid: 1,
            application: String::new(),
            titre: String::new(),
            cadre: [0., 0., 200., 100.],
        };
        Session {
            phase: Phase::Active,
            permises: vec![cible],
            ..Default::default()
        }
    }
    fn cliquer(s: &mut Session, p: [f64; 2]) -> Result<Envoi, String> {
        let (tx, rx) = mpsc::channel();
        s.pointer(p, true, |_, _| rx)?;
        s.pointer(p, false, |_, _| panic!("une prise par appui"))?;
        Ok(tx)
    }
    fn image() -> Result<ImageRvba, String> {
        Ok((*clic(1).image.unwrap()).clone())
    }

    /// 110.6 : un double clic, ou un geste plus rapide que la prise, n'arrête rien.
    #[test]
    fn un_second_appui_pendant_une_prise_attend_son_tour() {
        let mut s = active();
        let premier = cliquer(&mut s, [60., 60.]).unwrap();
        let second = cliquer(&mut s, [60., 60.]).unwrap();
        let ailleurs = cliquer(&mut s, [120., 20.]).unwrap();
        // Les images arrivent dans le désordre, les gestes restent dans le leur.
        ailleurs.send(image()).unwrap();
        second.send(image()).unwrap();
        s.pointer([0., 0.], false, |_, _| unreachable!()).unwrap();
        assert!(s.groupes.is_empty());
        premier.send(image()).unwrap();
        s.pointer([0., 0.], false, |_, _| unreachable!()).unwrap();
        assert!(s.phase == Phase::Active && s.en_cours.is_empty());
        let x: Vec<_> = s.groupes.iter().map(|g| g.choix().de[0]).collect();
        assert_eq!(x, [0.3, 0.3, 0.6]);
        // Le double clic se propose comme doublon. Rien ne se retire seul.
        assert!(s.groupes[0].doublon(&s.groupes[1]));
        assert!(!s.groupes[1].doublon(&s.groupes[2]));
    }

    /// 109.1 : une prise manquée interrompt la session, et le geste reste, à reprendre.
    #[test]
    fn une_prise_manquee_garde_le_geste_a_reprendre() {
        let mut s = active();
        cliquer(&mut s, [60., 60.]).unwrap().send(image()).unwrap();
        let ratee = cliquer(&mut s, [120., 20.]).unwrap();
        let _suivante = cliquer(&mut s, [20., 20.]).unwrap();
        ratee.send(Err("fermée".into())).unwrap();
        let e = s
            .pointer([0., 0.], false, |_, _| unreachable!())
            .unwrap_err();
        s.echouer(e);
        assert!(s.phase == Phase::Relecture);
        assert_eq!(s.message.as_deref(), Some("fermée"));
        let etat: Vec<_> = s
            .groupes
            .iter()
            .map(|g| (g.choix().de[0], g.a_reprendre()))
            .collect();
        assert_eq!(etat, [(0.3, false), (0.6, true), (0.1, true)]);

        // Relâché hors de la fenêtre : l'arrivée est inconnue, le départ reste.
        let mut s = active();
        let (_tx, rx) = mpsc::channel();
        s.pointer([60., 60.], true, |_, _| rx).unwrap();
        let e = s
            .pointer([900., 60.], false, |_, _| unreachable!())
            .unwrap_err();
        s.echouer(e);
        assert_eq!(s.groupes.len(), 1);
        assert!(s.groupes[0].a_reprendre());

        // Sans image, l'étape ne se crée pas. Celle qu'on fournit prend sa place, sous la
        // consigne déjà écrite.
        let c = Partage::depuis(Err("sans configuration".into()));
        assert_eq!(s.a_reprendre(), 1);
        assert!(s.convertir(0, &c).is_err());
        s.groupes[0].legende = "Ouvre Format.".into();
        s.reprise = Some(0);
        s.placer(clic(9));
        assert_eq!((s.groupes.len(), s.a_reprendre()), (1, 0));
        assert_eq!(s.groupes[0].legende, "Ouvre Format.");
        assert_eq!(s.convertir(0, &c).unwrap().len(), 1);
    }

    /// Pause, Arrêter, fermer le panneau, abandonner : les gestes finis dont l'image tardait
    /// encore disparaissaient, sans « ! » ni message.
    #[test]
    fn interrompre_garde_les_gestes_finis_que_leur_image_attend() {
        type Interruption = (&'static str, fn(&mut Session));
        let interruptions: [Interruption; 3] = [
            ("pause", |s| s.interrompre(Phase::Pause)),
            ("arrêt", |s| s.interrompre(Phase::Relecture)),
            ("abandon", |s| assert!(s.abandonner() == Action::Attendre)),
        ];
        let mut perdus = vec![];
        for (nom, interrompre) in interruptions {
            let mut s = active();
            let _premier = cliquer(&mut s, [60., 60.]).unwrap();
            let _second = cliquer(&mut s, [120., 20.]).unwrap();
            // Le bouton encore enfoncé n'a rien montré.
            let (_tx, rx) = mpsc::channel();
            s.pointer([20., 20.], true, |_, _| rx).unwrap();
            interrompre(&mut s);
            let etat: Vec<_> = (s.groupes.iter())
                .map(|g| (g.choix().de[0], g.a_reprendre()))
                .collect();
            if etat != [(0.3, true), (0.6, true)] {
                perdus.push((nom, etat));
            }
            assert!(s.en_cours.is_empty(), "{nom}");
        }
        assert!(perdus.is_empty(), "gestes perdus : {perdus:?}");
    }

    /// Un appui en cours n'est pas encore un geste : il n'y a rien à confirmer.
    #[test]
    fn abandonner_sur_un_appui_seul_ne_demande_rien() {
        let mut s = active();
        let (_tx, rx) = mpsc::channel();
        s.pointer([20., 20.], true, |_, _| rx).unwrap();
        assert!(s.abandonner() == Action::Abandonner);
        assert!(!s.a_confirmer);
    }

    /// La question ne se posait qu'une fois : des consignes tapées ensuite, ou « Garder les
    /// prises », et la fermeture suivante emportait tout sans un mot.
    #[test]
    fn la_question_de_la_fermeture_se_repose_apres_un_changement_ou_une_reponse() {
        let mut s = Session::avec_une_prise();
        assert!(s.retenir());
        assert!(!s.retenir(), "rien n'a changé : la redemande abandonne");
        let mut s = Session::avec_une_prise();
        assert!(s.retenir());
        s.groupes[0].legende = "Ouvre Format.".into();
        assert!(s.retenir(), "une consigne tapée depuis part sans un mot");
        let c = Partage::depuis(Err("sans configuration".into()));
        let inventaire = Inventaire::default();
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut panneau = |ui: &mut egui::Ui| {
            s.panneau(ui, &inventaire, &c);
        };
        f.passe(vec![], &mut panneau);
        assert!(f.affiche(tr().procedure.a_la_fermeture));
        f.cliquer(tr().procedure.garder, &mut panneau);
        assert!(!f.affiche(tr().procedure.a_la_fermeture));
        assert!(s.retenir(), "les prises gardées partent sans un mot");
    }

    /// 110.2 : un menu courant et son option se proposent ensemble, dans la même suite.
    #[test]
    fn un_menu_courant_et_son_option_se_proposent() {
        let paire = |a: Option<&str>, b: Option<&str>, serie: u64| {
            let groupe = |nom: Option<&str>, serie| {
                let mut g = clic(serie);
                g.nom = nom.map(str::to_owned);
                Groupe::de(g)
            };
            groupe(a, 1).menu_et_option(&groupe(b, serie))
        };
        for (menu, option) in [
            ("Format", "CSV"),
            ("Édition", "Copier"),
            ("Fichier", "Enregistrer"),
            ("Edit", "Copy"),
            ("File", "Export"),
        ] {
            assert!(paire(Some(menu), Some(option), 1), "{menu}, {option}");
            // Chaque nom est de ceux que la lecture reconnaît.
            for nom in [menu, option] {
                let nom = nom.to_lowercase();
                assert!(
                    tr().procedure.libelles.split('|').any(|l| l == nom),
                    "{nom}"
                );
            }
        }
        for (a, b) in [
            (Some("Copier"), Some("Coller")),
            (Some("Fichier"), Some("Édition")),
            (Some("Format"), None),
            (None, Some("CSV")),
        ] {
            assert!(!paire(a, b, 1), "{a:?}, {b:?}");
        }
        assert!(!paire(Some("Format"), Some("CSV"), 2));
    }

    #[test]
    fn les_objets_du_glissement_restent_editables_dans_la_revision_privee() {
        let dir = std::env::temp_dir().join(versions::identifiant());
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut s = Session::default();
        let mut g = clic(1);
        g.vers = [0.8, 0.1];
        s.ajouter(g);
        let etapes = s.convertir(2, &c).unwrap();
        let d = Dialogue::new(etapes.clone());
        assert!(!d.version_prete());
        assert!(!dir.exists());
        let v =
            versions::sauver(&c, "g".into(), None, "Notice".into(), &etapes, None, false).unwrap();
        let info = &v.guide.etapes[0];
        assert!(!v.guide.valide());
        assert_eq!(info.source, Path::new(ccraft_coeur::guide::INTERNE));
        let p = v.dossier.join(&info.id).join("capture.json");
        let ouvert = crate::fichiers::ouvrir(&p).unwrap();
        assert!(
            matches!(ouvert.document.annotations[0],Annotation::Fleche{de,vers,..} if (de.x-60.).abs()<0.01 && vers.x==160.)
        );
        assert!(matches!(
            ouvert.document.annotations[1],
            Annotation::Etape { numero: 3, .. }
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}
