//! Le poste d'enregistrement : il attend que l'écran figé ait disparu, pose le contour et le
//! panneau, ouvre la source, et mène l'enregistrement jusqu'à sa fin.
//!
//! La panne silencieuse gardée ici : **nos propres commandes dans le fichier**. Sous macOS et
//! Windows, le système les exclut de l'image. Linux n'exclut aucune fenêtre : le panneau se tient
//! hors de la région, sur un autre écran s'il le faut, et ne se montre pas s'il n'y a de place
//! nulle part. La sélection l'a alors dit avant de commencer.

use super::contour::{Contour, ROUGE};
use super::depot::Depot;
use super::source::{self, Cible, Demande, Refus};
use super::{Avancement, Fini, Format, Reglages, Session, rayon};
use crate::apparence::{self, Jetons};
use crate::bibliotheque::Bibliotheque;
use crate::capture::Ecran;
use crate::capture::geometrie::zone_dans_le_repere;
use crate::capture::nos_fenetres::Ephemere;
use crate::composants;
use crate::flottant::{Bouton, Principal};
use crate::icones::{self, Icone};
use crate::langue::tr;
use crate::plateforme;
use crate::selection::verrou;
use ccraft_coeur::Horodatage;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Vec2,
    ViewportBuilder, ViewportCommand, ViewportId,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Le panneau, en points ; et quand il pose une question.
const TAILLE: Vec2 = Vec2::new(392.0, 48.0);
const TAILLE_DE_LA_QUESTION: Vec2 = Vec2::new(440.0, 132.0);

/// Entre la région, son contour et le panneau.
const ECART: f32 = 10.0;

/// Le temps que l'écran figé disparaisse, et que le panneau soit posé.
const DISPARITION: Duration = Duration::from_millis(250);
/// Au-delà, on commence sans lui : le système n'a pas ouvert sa fenêtre.
const PATIENCE: Duration = Duration::from_secs(2);

/// Où se tient le panneau quand on enregistre `zone` sur `ecran`, en points : dessous, dessus, ou à
/// côté. `dedans` : à défaut, sur la région, là où le système l'exclut de l'image.
pub fn place(ecran: Rect, zone: Rect, dedans: bool) -> Option<Rect> {
    let centre = zone.center();
    let demi = TAILLE / 2.0;
    let essais = [
        Pos2::new(centre.x, zone.bottom() + ECART + demi.y),
        Pos2::new(centre.x, zone.top() - ECART - demi.y),
        Pos2::new(zone.right() + ECART + demi.x, centre.y),
        Pos2::new(zone.left() - ECART - demi.x, centre.y),
    ];
    let libres = ecran.shrink(4.0);
    essais
        .into_iter()
        .filter_map(|c| dans(libres, c, TAILLE))
        .find(|p| !p.intersects(zone.expand(ECART - 1.0)))
        .or_else(|| {
            let bas = Pos2::new(centre.x, zone.bottom() - ECART - demi.y);
            dans(libres, bas, TAILLE).filter(|_| dedans)
        })
}

/// Un rectangle de cette taille, au plus près de `centre`, tout entier dans `ecran`.
fn dans(ecran: Rect, centre: Pos2, taille: Vec2) -> Option<Rect> {
    let reste = ecran.size() - taille;
    if reste.x < 0.0 || reste.y < 0.0 {
        return None;
    }
    let coin = (centre - taille / 2.0)
        .max(ecran.min)
        .min(ecran.min + reste);
    Some(Rect::from_min_size(coin, taille))
}

/// `0:07`, `12:40`, `1:02:03`.
pub fn duree_ecrite(duree: Duration) -> String {
    let s = duree.as_secs();
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Où va le fichier, et sous quel nom.
#[derive(Clone)]
pub struct Rangement {
    pub bibliotheque: Bibliotheque,
    pub quand: Horodatage,
    pub application: Option<String>,
}

/// Comment un enregistrement s'est terminé.
#[derive(Debug)]
pub enum Issue {
    Fini(Box<Fini>),
    Abandonne,
    Echec(String),
}

enum Etape {
    /// L'écran figé s'efface, le panneau se pose.
    Attente(Instant),
    Ouverture(Receiver<Result<EnRoute, Refus>>),
    /// Le son ne se capte pas : on demande quoi faire, rien n'est commencé.
    SansSon(String),
    EnCours(Session),
}

/// Une session que personne n'a encore reçue. On peut abandonner alors qu'elle est déjà lancée :
/// lâchée ici, elle ne garde rien. Une [`Session`] lâchée, elle, achève son fichier.
struct EnRoute(Option<Session>);

impl EnRoute {
    fn recevoir(mut self) -> Option<Session> {
        self.0.take()
    }
}

impl Drop for EnRoute {
    fn drop(&mut self) {
        if let Some(session) = &self.0 {
            session.abandonner();
        }
    }
}

/// Ce que demande un bouton du panneau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Geste {
    Arreter,
    Abandonner,
    SansLeSon,
}

/// Ce que montre le panneau.
#[derive(Clone, Debug, Default, PartialEq)]
enum Montre {
    #[default]
    Preparation,
    EnCours(Avancement),
    SansSon(String),
}

#[derive(Default)]
struct Contenu {
    montre: Montre,
    /// Une vidéo prend-elle le son ? `None` pour un GIF, qui n'en a jamais.
    son: Option<bool>,
    /// « Abandonner » a été pressé une fois : il reste à le confirmer.
    a_confirmer: bool,
    geste: Option<Geste>,
}

/// Une fenêtre du panneau : une autre s'ouvre quand sa taille change.
struct Fenetre {
    numero: u64,
    taille: Vec2,
    /// Son coin, dans le repère du système, et ce qu'un point y vaut.
    coin: [f64; 2],
    unite: f64,
    suivi: plateforme::Suivi,
    /// Le système l'exclut des captures, ou n'a pas à le faire.
    hors_de_l_image: bool,
}

impl Fenetre {
    fn nouvelle(place: Rect, unite: f64) -> Fenetre {
        static SUIVANT: AtomicU64 = AtomicU64::new(0);
        Fenetre {
            numero: SUIVANT.fetch_add(1, Ordering::Relaxed),
            taille: place.size(),
            coin: [place.min.x, place.min.y].map(|v| f64::from(v) * unite),
            unite,
            suivi: plateforme::Suivi::default(),
            hors_de_l_image: false,
        }
    }

    fn titre(&self) -> String {
        Ephemere::Panneau.titre(self.numero)
    }

    fn identifiant(&self) -> ViewportId {
        ViewportId::from_hash_of(("enregistrement", self.numero))
    }

    fn constructeur(&self) -> ViewportBuilder {
        let [x, y] = plateforme::vers_points(self.coin, self.unite as f32);
        ViewportBuilder::default()
            .with_title(self.titre())
            .with_app_id(plateforme::APPLICATION)
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_always_on_top()
            // On montre une autre application : elle garde le clavier.
            .with_active(false)
            .with_inner_size(self.taille)
            .with_position(egui::pos2(x, y))
    }
}

/// Un enregistrement, de la fermeture de la sélection à sa fin.
pub struct Poste {
    cible: Cible,
    voisins: Vec<Ecran>,
    reglages: Reglages,
    rangement: Rangement,
    /// Copier le fichier une fois rangé : le réglage de chaque capture.
    pub copier: bool,
    pub depuis_l_accueil: bool,
    etape: Etape,
    contour: Option<Contour>,
    fenetre: Option<Fenetre>,
    contenu: Arc<Mutex<Contenu>>,
    /// Celle du système ; un écran inventé a la sienne.
    pub source: Source,
}

/// Ce qui ouvre la source : celle du système, ou celle d'un essai.
pub type Source = fn(&Cible, Demande, &Depot) -> Result<source::Flux, Refus>;

impl Poste {
    pub fn nouveau(
        cible: Cible,
        voisins: Vec<Ecran>,
        reglages: Reglages,
        rangement: Rangement,
        copier: bool,
        depuis_l_accueil: bool,
    ) -> Poste {
        let contenu = Contenu {
            son: (reglages.format == Format::Mp4).then_some(reglages.son),
            ..Contenu::default()
        };
        let mut poste = Poste {
            cible,
            voisins,
            reglages,
            rangement,
            copier,
            depuis_l_accueil,
            etape: Etape::Attente(Instant::now()),
            contour: None,
            fenetre: None,
            contenu: Arc::new(Mutex::new(contenu)),
            source: source::ouvrir,
        };
        poste.fenetre = poste.fenetre_des_commandes();
        poste
    }

    /// Le panneau a-t-il une place, là où il n'entrera pas dans l'image ?
    fn fenetre_des_commandes(&self) -> Option<Fenetre> {
        let unite = self.cible.ecran.unite_par_point;
        let zone = en_points(self.zone()?, unite);
        let ici = |cadre: Option<[f64; 4]>, dedans| {
            place(en_points(cadre?, unite), zone, dedans).map(|p| Fenetre::nouvelle(p, unite))
        };
        let e = &self.cible.ecran;
        ici(e.zone_utile, false)
            .or_else(|| ici(e.cadre, false))
            .or_else(|| {
                if !cfg!(target_os = "linux") {
                    return ici(e.cadre, true);
                }
                self.voisins.iter().find_map(|v| {
                    let cadre = en_points(v.zone_utile.or(v.cadre)?, v.unite_par_point);
                    let bas = cadre.center_bottom() - Vec2::new(0.0, 2.0 * ECART + TAILLE.y / 2.0);
                    Some(Fenetre::nouvelle(
                        dans(cadre, bas, TAILLE)?,
                        v.unite_par_point,
                    ))
                })
            })
    }

    /// La question se pose au milieu de la région, même par-dessus : rien ne s'enregistre encore.
    fn fenetre_de_la_question(&self) -> Option<Fenetre> {
        let e = &self.cible.ecran;
        let unite = e.unite_par_point;
        let zone = en_points(self.zone()?, unite);
        let place = dans(
            en_points(e.cadre?, unite),
            zone.center(),
            TAILLE_DE_LA_QUESTION,
        )?;
        Some(Fenetre::nouvelle(place, unite))
    }

    /// La région, dans le repère du système.
    fn zone(&self) -> Option<[f64; 4]> {
        let c = &self.cible;
        Some(zone_dans_le_repere(c.zone, c.image, c.ecran.cadre?))
    }

    /// Ouvre la source dans un fil : le système peut la faire attendre.
    fn ouvrir(&mut self, ctx: &egui::Context) {
        let (envoi, recu) = channel();
        let (cible, reglages) = (self.cible.clone(), self.reglages);
        let (rangement, source) = (self.rangement.clone(), self.source);
        let panneau = self.fenetre.as_ref().map(Fenetre::identifiant);
        let ctx = ctx.clone();
        let reveiller = move || {
            if let Some(panneau) = panneau {
                ctx.request_repaint_of(panneau);
            }
            ctx.request_repaint_of(ViewportId::ROOT);
        };
        let lance = std::thread::Builder::new()
            .name("source".into())
            .spawn(move || {
                let session = lancer(source, &cible, reglages, rangement, reveiller.clone());
                // Si l'on a abandonné entre-temps, l'envoi échoue et la session se lâche.
                let _ = envoi.send(session.map(|s| EnRoute(Some(s))));
                reveiller();
            });
        self.etape = Etape::Ouverture(recu);
        if let Err(e) = lance {
            // Le canal est déjà fermé : `suivre` le verra, et le dira.
            eprintln!("{e}");
        }
        verrou(&self.contenu).montre = Montre::Preparation;
    }

    /// Fait avancer l'enregistrement ; à appeler à chaque passe. Rend sa fin, une fois.
    pub fn suivre(&mut self, ctx: &egui::Context) -> Option<Issue> {
        // Le verrou se rend ici : les gestes le reprennent.
        let geste = verrou(&self.contenu).geste.take();
        if let Some(geste) = geste {
            match geste {
                Geste::Arreter => self.arreter(),
                Geste::Abandonner => {
                    if let Some(issue) = self.abandonner() {
                        return Some(issue);
                    }
                }
                Geste::SansLeSon => {
                    self.reglages.son = false;
                    verrou(&self.contenu).son = Some(false);
                    self.fenetre = self.fenetre_des_commandes();
                    self.etape = Etape::Attente(Instant::now());
                }
            }
        }
        match &mut self.etape {
            Etape::Attente(depuis) => {
                let ecoule = depuis.elapsed();
                let pose = self.fenetre.as_ref().is_none_or(|f| f.hors_de_l_image);
                if ecoule < DISPARITION || (!pose && ecoule < PATIENCE) {
                    ctx.request_repaint_after(Duration::from_millis(30));
                    return None;
                }
                if self.contour.is_none()
                    && let Some(zone) = self.zone()
                {
                    // Sans contour, l'enregistrement reste bon : le panneau dit qu'il tourne.
                    self.contour = Contour::poser(&self.cible.ecran, zone).ok();
                }
                self.ouvrir(ctx);
                None
            }
            Etape::Ouverture(recu) => match recu.try_recv() {
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    Some(Issue::Echec(tr().enregistrement.interrompu.into()))
                }
                Ok(Err(Refus::Image(e))) => Some(Issue::Echec(e)),
                Ok(Err(Refus::Son(e))) => {
                    self.contour = None;
                    self.etape = Etape::SansSon(e.clone());
                    verrou(&self.contenu).montre = Montre::SansSon(e);
                    self.fenetre = self.fenetre_de_la_question();
                    ctx.request_repaint();
                    None
                }
                Ok(Ok(session)) => {
                    self.etape = Etape::EnCours(session.recevoir()?);
                    ctx.request_repaint();
                    None
                }
            },
            Etape::SansSon(e) => {
                // Sans fenêtre où le demander, on le dit et on ne commence pas.
                (self.fenetre.is_none()).then(|| Issue::Echec((tr().enregistrement.sans_son)(e)))
            }
            Etape::EnCours(session) => {
                let avancement = session.avancement();
                if avancement.finition {
                    self.contour = None;
                }
                verrou(&self.contenu).montre = Montre::EnCours(avancement);
                session.resultat().map(issue)
            }
        }
    }

    /// Arrête, et garde le fichier. Rien n'était commencé : il n'y a rien à garder.
    pub fn arreter(&mut self) {
        match &self.etape {
            Etape::EnCours(session) => session.arreter(),
            _ => verrou(&self.contenu).geste = Some(Geste::Abandonner),
        }
    }

    fn abandonner(&mut self) -> Option<Issue> {
        match &self.etape {
            Etape::EnCours(session) => {
                session.abandonner();
                None
            }
            _ => Some(Issue::Abandonne),
        }
    }

    /// Arrête et attend le fichier : l'application se ferme.
    pub fn finir(&mut self) -> Issue {
        match &mut self.etape {
            Etape::EnCours(session) => {
                session.arreter();
                issue(session.attendre())
            }
            _ => Issue::Abandonne,
        }
    }

    /// Montre le panneau pour cette passe. Rend vrai s'il en faut une autre.
    pub fn montrer(&mut self, ctx: &egui::Context) -> bool {
        let en_attente = matches!(self.etape, Etape::Attente(_));
        let Some(f) = &mut self.fenetre else {
            return en_attente;
        };
        let titre = f.titre();
        let mut encore = plateforme::tenir_a(&titre, f.coin, false, &mut f.suivi);
        let contenu = Arc::clone(&self.contenu);
        ctx.show_viewport_deferred(f.identifiant(), f.constructeur(), move |ui, _| {
            let mut c = verrou(&contenu);
            dessiner(ui, &mut c);
            if c.geste.is_some() {
                ui.ctx().request_repaint_of(ViewportId::ROOT);
            }
        });
        plateforme::carte_par_titre(&titre, en_attente);
        if !f.hors_de_l_image {
            match plateforme::exclure_des_captures(&titre) {
                plateforme::Pose::Posee => f.hors_de_l_image = true,
                plateforme::Pose::Attendue => encore = true,
                // Le système ne sait pas l'exclure : sur la région, il serait filmé.
                plateforme::Pose::Refusee(_) => {
                    let zone = self.cible.zone;
                    let c = zone_dans_le_repere(
                        zone,
                        self.cible.image,
                        self.cible.ecran.cadre.unwrap_or_default(),
                    );
                    let unite = f.unite;
                    let panneau = Rect::from_min_size(
                        Pos2::new((f.coin[0] / unite) as f32, (f.coin[1] / unite) as f32),
                        f.taille,
                    );
                    if en_points(c, unite).intersects(panneau) {
                        ctx.send_viewport_cmd_to(f.identifiant(), ViewportCommand::Close);
                        self.fenetre = None;
                    } else {
                        f.hors_de_l_image = true;
                    }
                }
            }
        }
        encore || en_attente
    }

    pub fn a_un_panneau(&self) -> bool {
        self.fenetre.is_some()
    }

    /// L'écran enregistré, et les cadres des autres : la carte en a besoin.
    pub fn ecrans(&self) -> (Ecran, Vec<[f64; 4]>) {
        let voisins = self.voisins.iter().filter_map(|e| e.cadre).collect();
        (self.cible.ecran.clone(), voisins)
    }
}

fn issue(resultat: Result<Option<Fini>, String>) -> Issue {
    match resultat {
        Ok(Some(fini)) => Issue::Fini(Box::new(fini)),
        Ok(None) => Issue::Abandonne,
        Err(e) => Issue::Echec(e),
    }
}

fn en_points([x, y, l, h]: [f64; 4], unite: f64) -> Rect {
    let p = |v: f64| (v / unite) as f32;
    Rect::from_min_size(Pos2::new(p(x), p(y)), Vec2::new(p(l), p(h)))
}

/// Ouvre la source, puis lance l'enregistrement.
fn lancer(
    source: Source,
    cible: &Cible,
    reglages: Reglages,
    rangement: Rangement,
    reveiller: impl Fn() + Send + 'static,
) -> Result<Session, Refus> {
    let depot = Depot::default();
    let demande = Demande {
        cadence: reglages.cadence,
        son: reglages.son,
    };
    let provisoire = rayon::provisoire(&rangement.bibliotheque)
        .map_err(|e| Refus::Image((tr().enregistrement.ecriture_impossible)(&e)))?;
    let flux = source(cible, demande, &depot)?;
    let ranger = Box::new(move |provisoire: &std::path::Path| {
        rayon::ranger(
            &rangement.bibliotheque,
            provisoire,
            rangement.quand,
            rangement.application.as_deref(),
            reglages.format,
        )
    });
    Session::lancer(reglages, depot, flux, provisoire, ranger, reveiller).map_err(Refus::Image)
}

// --- Le panneau ------------------------------------------------------------------------------

fn dessiner(ui: &mut egui::Ui, c: &mut Contenu) {
    let j = Jetons::NUIT;
    let cadre = ui.max_rect();
    ui.painter().rect_filled(cadre, 0.0, j.chrome);
    if ui.input(|i| i.viewport().close_requested()) {
        // Fermée par le système, la fenêtre emporterait la commande d'arrêt : on arrête.
        c.geste = Some(Geste::Arreter);
    }
    if let Montre::SansSon(raison) = &c.montre {
        c.geste = question(ui, cadre, raison).or(c.geste);
        return;
    }
    let dedans = cadre.shrink2(Vec2::new(14.0, 7.0));
    let ui = &mut ui.new_child(
        egui::UiBuilder::new()
            .max_rect(dedans)
            .layout(Layout::left_to_right(Align::Center)),
    );
    ui.spacing_mut().item_spacing.x = 8.0;
    let e = &tr().enregistrement;
    let m = apparence::mesures();
    let second = |texte: &str| RichText::new(texte).size(m.texte).color(j.texte_second);
    let mut geste = None;
    if c.a_confirmer {
        ui.label(RichText::new(e.tout_perdre).size(m.texte).color(j.texte));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if composants::bouton_secondaire(ui, e.continuer).clicked() {
                c.a_confirmer = false;
            }
            if composants::bouton_secondaire(ui, e.abandonner).clicked() {
                geste = Some(Geste::Abandonner);
            }
        });
        c.geste = geste.or(c.geste);
        return;
    }
    match &c.montre {
        Montre::EnCours(a) if !a.finition => {
            let (point, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            let [r, v, b] = ROUGE;
            ui.painter()
                .circle_filled(point.center(), 5.0, Color32::from_rgb(r, v, b));
            // Des chiffres de même largeur : rien ne bouge à chaque seconde.
            let texte = duree_ecrite(a.duree);
            let largeur = 9.0 * texte.len() as f32 + 6.0;
            let (place, reponse) =
                ui.allocate_exact_size(Vec2::new(largeur, dedans.height()), Sense::hover());
            reponse.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &texte));
            ui.painter().text(
                place.left_center(),
                Align2::LEFT_CENTER,
                texte,
                FontId::monospace(m.texte + 2.0),
                j.texte,
            );
            ui.label(second(&(e.poids)(a.octets)));
            match c.son {
                Some(true) => son(ui, a),
                Some(false) => muet(ui),
                None => {}
            }
        }
        Montre::EnCours(_) => {
            ui.label(second(e.finition));
            return;
        }
        _ => {
            ui.label(second(e.preparation));
        }
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let commence = matches!(c.montre, Montre::EnCours(_));
        let arreter = Bouton {
            principal: Principal::Ecrit,
            permis: commence,
            ..Bouton::new(Icone::Arreter, e.arreter)
        };
        if arreter.montrer(ui).clicked() {
            geste = Some(Geste::Arreter);
        }
        if Bouton::new(Icone::Supprimer, e.abandonner)
            .montrer(ui)
            .clicked()
        {
            if commence {
                c.a_confirmer = true;
            } else {
                geste = Some(Geste::Abandonner);
            }
        }
    });
    c.geste = geste.or(c.geste);
}

/// Une vidéo sans son se dit tant qu'on peut encore l'arrêter.
fn muet(ui: &mut egui::Ui) {
    let j = Jetons::NUIT;
    let e = &tr().enregistrement;
    let (place, reponse) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    icones::dessiner(ui.painter(), place, Icone::SonCoupe, j.icone, j.chrome);
    reponse.on_hover_text(e.muet_detail);
    ui.label(
        RichText::new(e.muet)
            .size(apparence::mesures().texte)
            .color(j.texte_second),
    )
    .on_hover_text(e.muet_detail);
}

/// Le son du bureau : ce qu'on en prend, en quatre barres ; ou qu'il s'est perdu.
fn son(ui: &mut egui::Ui, a: &Avancement) {
    let j = Jetons::NUIT;
    let e = &tr().enregistrement;
    let (place, reponse) = ui.allocate_exact_size(Vec2::new(44.0, 20.0), Sense::hover());
    let icone = Rect::from_min_size(place.min, Vec2::splat(20.0));
    let peintre = ui.painter();
    if let Some(raison) = &a.son_perdu {
        icones::dessiner(peintre, icone, Icone::SonCoupe, j.erreur, j.chrome);
        reponse.on_hover_text((e.son_perdu)(raison));
        return;
    }
    icones::dessiner(peintre, icone, Icone::Son, j.icone, j.chrome);
    // De -48 à 0 décibels, douze par barre.
    let allumees = ((20.0 * a.niveau.max(1e-6).log10() + 48.0) / 12.0).ceil();
    for n in 0..4u8 {
        let haut = 5.0 + 3.0 * f32::from(n);
        let x = icone.right() + 3.0 + 5.0 * f32::from(n);
        let barre = Rect::from_min_max(
            Pos2::new(x, place.bottom() - 3.0 - haut),
            Pos2::new(x + 3.0, place.bottom() - 3.0),
        );
        let couleur = if f32::from(n) < allumees {
            j.reussite
        } else {
            j.groupe
        };
        peintre.rect_filled(barre, 1.0, couleur);
    }
    reponse.on_hover_text((tr().selection.son_du_bureau)(true));
}

fn question(ui: &mut egui::Ui, cadre: Rect, raison: &str) -> Option<Geste> {
    let j = Jetons::NUIT;
    let m = apparence::mesures();
    let mut geste = None;
    let ui = &mut ui.new_child(
        egui::UiBuilder::new()
            .max_rect(cadre.shrink(16.0))
            .layout(Layout::top_down(Align::Min)),
    );
    let texte = (tr().enregistrement.sans_son)(raison);
    ui.label(RichText::new(texte).size(m.texte).color(j.texte));
    ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
        let e = &tr().enregistrement;
        if composants::bouton_principal(ui, None, e.sans_le_son, true, None, None).clicked() {
            geste = Some(Geste::SansLeSon);
        }
        if composants::bouton_secondaire(ui, tr().commun.annuler).clicked() {
            geste = Some(Geste::Abandonner);
        }
    });
    geste
}

#[cfg(test)]
mod tests {
    use super::super::{Format, Preferences};
    use super::*;
    use crate::capture::Placement;
    use crate::composants::banc::Fenetre as Vue;
    use ccraft_coeur::RectPx;

    const ECRAN: Rect = Rect {
        min: Pos2::ZERO,
        max: Pos2::new(1920.0, 1080.0),
    };

    fn rect(x: f32, y: f32, l: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(l, h))
    }

    /// Le panneau ne touche jamais la région, sauf là où le système l'exclut de l'image.
    #[test]
    fn le_panneau_se_tient_hors_de_la_region() {
        for (zone, attendu) in [
            (
                rect(400.0, 200.0, 800.0, 600.0),
                Some(rect(604.0, 810.0, 392.0, 48.0)),
            ),
            // Au ras du bas : au-dessus. Du haut en bas : à droite, puis à gauche.
            (
                rect(400.0, 400.0, 800.0, 680.0),
                Some(rect(604.0, 342.0, 392.0, 48.0)),
            ),
            (
                rect(0.0, 0.0, 1000.0, 1080.0),
                Some(rect(1010.0, 516.0, 392.0, 48.0)),
            ),
            (
                rect(900.0, 0.0, 1020.0, 1080.0),
                Some(rect(498.0, 516.0, 392.0, 48.0)),
            ),
            (ECRAN, None),
        ] {
            assert_eq!(place(ECRAN, zone, false), attendu, "{zone:?}");
        }
        // Dans un coin, il se décale sans sortir de l'écran ni entrer dans la région.
        let coin = rect(1800.0, 100.0, 120.0, 100.0);
        let p = place(ECRAN, coin, false).unwrap();
        assert!(ECRAN.contains_rect(p) && !p.intersects(coin), "{p:?}");
        let dedans = place(ECRAN, ECRAN, true).unwrap();
        assert!(ECRAN.contains_rect(dedans));
        assert!(dedans.top() > 900.0);
    }

    #[test]
    fn une_duree_s_ecrit_en_minutes_puis_en_heures() {
        for (s, attendu) in [(0, "0:00"), (7, "0:07"), (760, "12:40"), (3723, "1:02:03")] {
            assert_eq!(duree_ecrite(Duration::from_secs(s)), attendu);
        }
    }

    fn poste(nom: &str, reglages: Reglages) -> (Poste, Bibliotheque) {
        let racine = std::env::temp_dir().join(format!("cc-poste-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let bibliotheque = Bibliotheque::a(racine);
        let cible = Cible {
            ecran: Ecran {
                rang: 0,
                nom: "essai".into(),
                cadre: Some([0.0, 0.0, 1920.0, 1080.0]),
                zone_utile: None,
                unite_par_point: 1.0,
                placement: Placement::Moniteur(0),
            },
            zone: RectPx {
                x: 100,
                y: 100,
                largeur: 160,
                hauteur: 120,
            },
            image: [1920, 1080],
        };
        let rangement = Rangement {
            bibliotheque: bibliotheque.clone(),
            quand: Horodatage::new(2026, 12, 31, 14, 2, 11).unwrap(),
            application: Some("Safari".into()),
        };
        let mut poste = Poste::nouveau(cible, vec![], reglages, rangement, false, false);
        poste.source = source::factice;
        (poste, bibliotheque)
    }

    /// Mène le poste jusqu'à ce que `jusqu_a` le dise, ou qu'il finisse.
    fn mener(
        poste: &mut Poste,
        ctx: &egui::Context,
        jusqu_a: impl Fn(&Poste) -> bool,
    ) -> Option<Issue> {
        let debut = Instant::now();
        while !jusqu_a(poste) {
            assert!(debut.elapsed() < Duration::from_secs(20), "sans fin");
            // Sans fenêtre à l'écran : ce qu'un système ferait du panneau est fait.
            if let Some(f) = &mut poste.fenetre {
                f.hors_de_l_image = true;
            }
            if let Some(issue) = poste.suivre(ctx) {
                return Some(issue);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    fn duree(poste: &Poste) -> Duration {
        match &poste.etape {
            Etape::EnCours(s) => s.avancement().duree,
            _ => Duration::ZERO,
        }
    }

    fn fichiers(racine: &std::path::Path) -> Vec<String> {
        let mut noms = Vec::new();
        for entree in std::fs::read_dir(racine).into_iter().flatten().flatten() {
            if entree.path().is_dir() {
                noms.extend(fichiers(&entree.path()));
            } else {
                noms.push(entree.file_name().to_string_lossy().into_owned());
            }
        }
        noms
    }

    fn reglages(format: Format) -> Reglages {
        Preferences {
            son: true,
            ..Preferences::default()
        }
        .pour(format)
    }

    /// Du bouton au fichier rangé, qui se relit ; et rien d'autre ne reste.
    #[test]
    fn arreter_range_un_fichier_qui_se_relit() {
        for format in [Format::Gif, Format::Mp4] {
            let (mut poste, b) = poste(format.extension(), reglages(format));
            let ctx = egui::Context::default();
            let assez = |p: &Poste| duree(p) >= Duration::from_millis(600);
            assert!(mener(&mut poste, &ctx, assez).is_none());
            poste.arreter();
            let Some(Issue::Fini(fini)) = mener(&mut poste, &ctx, |_| false) else {
                panic!("rien de fini");
            };
            assert_eq!(fini.a_dire, None);
            assert_eq!(fini.taille, [160, 120]);
            let nom = format!("2026-12-31 14.02.11 Safari.{}", format.extension());
            assert_eq!(fichiers(b.racine()), [nom]);
            let lu = rayon::relire(&fini.fichier).unwrap();
            assert_eq!((lu.format, lu.taille), (format, fini.taille));
            assert!(lu.octets > 0 && lu.octets == fini.octets);
            let ecart = lu.duree.abs_diff(fini.duree);
            assert!(ecart <= Duration::from_millis(40), "{ecart:?}");
            std::fs::remove_dir_all(b.racine()).unwrap();
        }
    }

    /// Abandonné avant d'ouvrir, pendant, ou en route : aucun fichier.
    #[test]
    fn abandonner_ne_laisse_aucun_fichier() {
        type Moment = fn(&Poste) -> bool;
        let moments: [(&str, Moment); 4] = [
            ("avant", |_| true),
            ("pendant", |p| matches!(p.etape, Etape::Ouverture(_))),
            ("ouverte", |p| matches!(p.etape, Etape::Ouverture(_))),
            ("apres", |p| duree(p) >= Duration::from_millis(400)),
        ];
        for (nom, moment) in moments {
            let (mut poste, b) = poste(nom, reglages(Format::Mp4));
            let ctx = egui::Context::default();
            assert!(mener(&mut poste, &ctx, moment).is_none());
            if nom == "ouverte" {
                // L'enregistrement a commencé, mais le panneau ne le sait pas encore.
                while fichiers(b.racine()).is_empty() {
                    std::thread::sleep(Duration::from_millis(5));
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            verrou(&poste.contenu).geste = Some(Geste::Abandonner);
            let issue = mener(&mut poste, &ctx, |_| false);
            assert!(matches!(issue, Some(Issue::Abandonne)), "{nom} : {issue:?}");
            drop(poste);
            // Le fil d'une ouverture abandonnée finit de son côté.
            let debut = Instant::now();
            while !fichiers(b.racine()).is_empty() {
                assert!(debut.elapsed() < Duration::from_secs(10), "{nom}");
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = std::fs::remove_dir_all(b.racine());
        }
    }

    fn sans_son(cible: &Cible, demande: Demande, depot: &Depot) -> Result<source::Flux, Refus> {
        if demande.son {
            return Err(Refus::Son("aucune sortie".into()));
        }
        source::factice(cible, demande, depot)
    }

    /// Le son demandé ne se capte pas : on le dit, et rien ne commence sans qu'on l'ait choisi.
    #[test]
    fn un_son_impossible_se_dit_avant_de_commencer() {
        let e = &tr().enregistrement;
        for (bouton, commence) in [(e.sans_le_son, true), (tr().commun.annuler, false)] {
            let (mut poste, b) = poste(
                if commence { "muet" } else { "renonce" },
                reglages(Format::Mp4),
            );
            poste.source = sans_son;
            let mut vue = Vue::nouvelle();
            vue.taille = TAILLE_DE_LA_QUESTION;
            let ctx = vue.contexte();
            let demande = |p: &Poste| matches!(p.etape, Etape::SansSon(_));
            assert!(mener(&mut poste, &ctx, demande).is_none());
            assert!(poste.contour.is_none());
            assert_eq!(fichiers(b.racine()), Vec::<String>::new());
            assert_eq!(
                poste.fenetre.as_ref().unwrap().taille,
                TAILLE_DE_LA_QUESTION
            );
            let contenu = Arc::clone(&poste.contenu);
            let mut voir = |ui: &mut egui::Ui| dessiner(ui, &mut verrou(&contenu));
            vue.passe(vec![], &mut voir);
            assert!(vue.affiche(&(e.sans_son)("aucune sortie")));
            vue.cliquer(bouton, &mut voir);
            let assez = |p: &Poste| duree(p) >= Duration::from_millis(300);
            let issue = mener(&mut poste, &ctx, assez);
            assert_eq!(issue.is_none(), commence, "{issue:?}");
            if commence {
                assert_eq!(verrou(&poste.contenu).son, Some(false));
                let Issue::Fini(fini) = poste.finir() else {
                    panic!("rien de fini");
                };
                // Muette parce qu'on l'a voulu : rien à redire.
                assert_eq!(fini.a_dire, None);
            }
            let _ = std::fs::remove_dir_all(b.racine());
        }
    }

    /// Une bibliothèque où l'on ne peut pas écrire se dit, et l'enregistrement ne commence pas.
    #[test]
    fn un_echec_d_ecriture_se_dit() {
        let (mut poste, b) = poste("refus", reglages(Format::Gif));
        std::fs::write(b.racine(), "un fichier à la place du dossier").unwrap();
        let issue = mener(&mut poste, &egui::Context::default(), |_| false);
        assert!(matches!(issue, Some(Issue::Echec(e)) if !e.is_empty()));
        std::fs::remove_file(b.racine()).unwrap();
    }

    /// Le panneau : la durée, le poids, le son, et l'abandon qui se confirme.
    #[test]
    fn le_panneau_dit_ou_en_est_l_enregistrement() {
        let mut contenu = Contenu {
            son: Some(true),
            montre: Montre::EnCours(Avancement {
                duree: Duration::from_secs(62),
                octets: 1_240_000,
                niveau: 0.5,
                son_perdu: None,
                finition: false,
            }),
            ..Contenu::default()
        };
        let mut vue = Vue::nouvelle();
        vue.taille = TAILLE;
        let e = &tr().enregistrement;
        vue.passe(vec![], |ui| dessiner(ui, &mut contenu));
        for texte in ["1:02", &(e.poids)(1_240_000), e.arreter] {
            let place = vue.texte(texte).place;
            assert!(
                Rect::from_min_size(Pos2::ZERO, TAILLE).contains_rect(place),
                "{texte}"
            );
        }
        // Le bouton qui abandonne, juste avant « Arrêter ».
        let arreter = vue.texte(e.arreter).place;
        let corbeille = Pos2::new(arreter.left() - 62.0, TAILLE.y / 2.0);
        vue.cliquer_a(corbeille, |ui| dessiner(ui, &mut contenu));
        assert!(contenu.a_confirmer && contenu.geste.is_none());
        vue.cliquer(e.continuer, |ui| dessiner(ui, &mut contenu));
        assert!(!contenu.a_confirmer && contenu.geste.is_none());
        vue.cliquer_a(corbeille, |ui| dessiner(ui, &mut contenu));
        vue.cliquer(e.abandonner, |ui| dessiner(ui, &mut contenu));
        assert_eq!(contenu.geste, Some(Geste::Abandonner));
        contenu.a_confirmer = false;
        contenu.geste = None;
        vue.cliquer(e.arreter, |ui| dessiner(ui, &mut contenu));
        assert_eq!(contenu.geste, Some(Geste::Arreter));
    }

    /// Une vidéo sans son le dit pendant qu'elle s'enregistre, même longue et lourde ; un GIF, qui
    /// n'en a jamais, n'en parle pas.
    #[test]
    fn le_panneau_dit_qu_une_video_est_muette() {
        let e = &tr().enregistrement;
        let octets = 999_900_000;
        for (son, dit) in [(Some(false), true), (Some(true), false), (None, false)] {
            let mut contenu = Contenu {
                son,
                montre: Montre::EnCours(Avancement {
                    duree: Duration::from_secs(3_723),
                    octets,
                    ..Avancement::default()
                }),
                ..Contenu::default()
            };
            let mut vue = Vue::nouvelle();
            vue.taille = TAILLE;
            vue.passe(vec![], |ui| dessiner(ui, &mut contenu));
            assert_eq!(vue.affiche(e.muet), dit, "{son:?}");
            if dit {
                let muet = vue.texte(e.muet).place;
                assert!(muet.left() > vue.texte(&(e.poids)(octets)).place.right());
                // La corbeille commence là.
                assert!(muet.right() < vue.texte(e.arreter).place.left() - 78.0);
            }
        }
    }
}
