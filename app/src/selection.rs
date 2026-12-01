//! La sélection : une fenêtre par écran, plein cadre, sur l'image figée de cet écran. On y
//! trace une zone, ou on y choisit une fenêtre ; `Échap` annule, depuis n'importe laquelle.
//!
//! **Trois modes**, partagés par toutes les fenêtres de sélection (spécification, § 3 et
//! § 6 : un seul raccourci global, le mode se choisit dans la sélection) :
//!
//! - **zone**, par défaut : on trace un rectangle ;
//! - **fenêtre** (issue #9) : la fenêtre sous le pointeur s'éclaire, un clic la prend. `F`
//!   y fait passer, et `Espace` aussi — le geste de ⇧⌘4 puis Espace sous macOS ; la même
//!   touche ramène à la zone ;
//! - **texte** (issue #35) : on trace une zone, qui devient du texte dans le presse-papiers.
//!   `T` y fait passer, et y ramène à la zone. ⇧ tenue au moment de lâcher met le texte sur
//!   une seule ligne : le second raccourci de CleanShot X, ici dans le même geste.
//!
//! Une **barre des modes**, en bas de l'écran du pointeur, les montre et se clique — ce que
//! fait la barre de ⇧⌘5 sous macOS.
//!
//! **La couleur sous le pointeur** (issue #66) : en zone et en texte, une loupe suit le
//! pointeur, et écrit dessous la couleur du pixel qu'elle cerne, `#rrvvbb` — l'écriture des
//! couleurs du document et de la configuration. `C` la copie, comme Snipaste et PixPin :
//! rien ne se capture, la sélection se ferme. Elle se lit dans l'image figée entière, pas
//! dans la texture, que la carte graphique peut avoir reçue réduite. Sans loupe — en mode
//! fenêtre, sur la barre —, `C` ne fait rien : on ne copie pas une couleur qu'on n'a pas vue.
//!
//! **Plusieurs écrans** (issue #23) : la sélection commence sur l'écran où est le pointeur
//! au moment du raccourci — sa fenêtre prend le clavier, et la barre des modes y paraît
//! dès la première image —, et elle suit le pointeur d'un écran à l'autre. Sous macOS, la
//! fenêtre où il entre passe au premier plan : AppKit ne règle le curseur que dans celle-là,
//! et sans les mouvements du pointeur, que les autres reçoivent par une zone de suivi
//! (`plateforme::poser_au_dessus_de_tout`), l'écran où l'on voulait capturer restait inerte.
//!
//! Une fenêtre se découpe dans l'image figée de l'écran, comme une zone : ce qu'on voit
//! éclairé est ce qu'on obtient, menus ouverts et fenêtres posées devant compris
//! (ADR 0013). Une zone, comme une fenêtre, s'arrête au bord de l'écran où on la choisit :
//! la composer sur deux écrans de densités différentes demanderait de rééchantillonner l'un
//! des deux, et l'image serait floue d'un côté.
//!
//! Ces fenêtres sont « différées » : eframe les dessine à part, à leurs propres événements.
//! Une fenêtre « immédiate » se dessine dans la passe de la fenêtre principale ; or celle-ci
//! est cachée pendant la capture, et eframe 0.37, quand il la réveille sur une minuterie, ne
//! sait pas y créer de fenêtre fille — il s'arrête net (« the user callback was never
//! called »). Une fenêtre différée est créée ailleurs, là où il a la boucle d'événements.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ccraft_coeur::{Couleur, ImageRvba, RectPx};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Pos2, Rect, Stroke, StrokeKind,
    TextureOptions, Vec2, ViewportBuilder, ViewportId,
};

use crate::apparence;
use crate::capture::geometrie::{
    densite_de_la_capture, fenetre_sous, reduire, selection_en_pixels, zone_dans_l_image,
};
use crate::capture::{Ecran, Fenetre, Placement};
use crate::icones::{self, Icone};
use crate::langue::tr;
use crate::plateforme;

/// Le début du titre des fenêtres de sélection : c'est par lui que macOS les retrouve pour
/// les passer au-dessus de la barre des menus.
const TITRE: &str = "capture-craft-selection";

/// Une fenêtre à l'écran au moment du raccourci, vue depuis un écran figé.
#[derive(Clone, Debug, PartialEq)]
pub struct FenetreVue {
    /// Ce qu'elle occupe dans l'image de l'écran, rogné à ses bords.
    pub zone: RectPx,
    /// Son rang dans la liste des fenêtres de la préparation : d'où vient la provenance.
    pub rang: usize,
    pub application: Option<String>,
}

/// Un écran figé : l'écran, son image, les fenêtres qu'il montrait, et ce qu'on y fait.
#[derive(Clone)]
pub struct EcranFige {
    pub ecran: Ecran,
    /// Partagée entre la chaîne, qui y découpe la zone, et la fenêtre qui la montre.
    pub image: Arc<ImageRvba>,
    /// De la plus en avant à la plus en arrière, comme le système les liste.
    pub fenetres: Vec<FenetreVue>,
    texture: Option<egui::TextureHandle>,
    /// Où le bouton a été enfoncé, et sur quoi.
    appui: Option<Appui>,
}

#[derive(Clone, Copy, Debug)]
enum Appui {
    /// Le début d'une zone.
    Zone(Pos2),
    /// Sur une fenêtre, par son indice dans [`EcranFige::fenetres`] ; `None` sur le bureau.
    Fenetre(Option<usize>),
    /// Sur un mode de la barre ; `None` hors de ses boutons.
    Barre(Option<Mode>),
}

impl EcranFige {
    /// `fenetres` : celles de tout le système, dans le repère de [`Ecran::cadre`]. Seules
    /// celles qui paraissent sur cet écran sont gardées.
    ///
    /// L'image reçoit la densité de l'écran, que garde toute zone qu'on y découpe : une
    /// capture d'un écran Rétina s'affichera ailleurs à sa taille (ADR 0028).
    pub fn new(ecran: Ecran, image: ImageRvba, fenetres: &[Fenetre]) -> Self {
        let taille = [image.largeur(), image.hauteur()];
        let image = image.avec_densite(densite_de_la_capture(
            taille,
            ecran.cadre,
            ecran.unite_par_point,
            crate::plateforme::PPP_DE_BASE,
        ));
        let vues = match ecran.cadre {
            Some(cadre_ecran) => fenetres
                .iter()
                .enumerate()
                .filter_map(|(rang, f)| {
                    let zone = zone_dans_l_image(f.cadre, taille, cadre_ecran)?;
                    // Une bande de quelques pixels n'est pas une fenêtre qu'on vise.
                    (zone.largeur >= 8 && zone.hauteur >= 8).then(|| FenetreVue {
                        zone,
                        rang,
                        application: f.application.clone(),
                    })
                })
                .collect(),
            None => Vec::new(),
        };
        EcranFige {
            ecran,
            image: Arc::new(image),
            fenetres: vues,
            texture: None,
            appui: None,
        }
    }

    pub fn identifiant(&self) -> ViewportId {
        identifiant(self.ecran.rang)
    }

    /// Le titre de la fenêtre : c'est par lui que macOS la retrouve.
    pub fn titre(&self) -> String {
        format!("{TITRE}-{}", self.ecran.rang)
    }

    pub fn constructeur(&self) -> ViewportBuilder {
        let base = ViewportBuilder::default()
            .with_title(self.titre())
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_has_shadow(false)
            .with_always_on_top();
        match self.ecran.placement {
            Placement::Geometrie { origine, taille } => {
                base.with_position(origine).with_inner_size(taille)
            }
            Placement::Moniteur(rang) => base.with_monitor(rang),
        }
    }
}

fn identifiant(rang: usize) -> ViewportId {
    ViewportId::from_hash_of(("selection", rang))
}

/// Ce qu'on capture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Zone,
    Fenetre,
    Texte,
}

impl Mode {
    /// Dans l'ordre de la barre des modes.
    const TOUS: [Mode; 3] = [Mode::Zone, Mode::Fenetre, Mode::Texte];

    /// Le mode où mène sa touche : y passer, ou, si l'on y est déjà, revenir à la zone.
    fn bascule(self, vers: Mode) -> Mode {
        if self == vers { Mode::Zone } else { vers }
    }

    /// Une zone se trace : en mode zone comme en mode texte.
    fn trace(self) -> bool {
        self != Mode::Fenetre
    }
}

/// Ce qui s'est passé dans une fenêtre de sélection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Rien,
    Annulee,
    /// Une zone tracée, en pixels de l'image de l'écran.
    Choisie(RectPx),
    /// Une fenêtre choisie : ce qu'elle occupe dans l'image, et son rang dans la liste des
    /// fenêtres de la préparation.
    Fenetre {
        zone: RectPx,
        rang: usize,
    },
    /// Une zone à lire (issue #35), en pixels de l'image de l'écran ; son texte sur une seule
    /// ligne si ⇧ était tenue en lâchant.
    Texte {
        zone: RectPx,
        sur_une_ligne: bool,
    },
    /// La couleur du pixel sous le pointeur, que `C` copie (issue #66) : rien ne se capture.
    Couleur(Couleur),
}

/// Ce que les fenêtres de sélection partagent : le mode, l'écran où est le pointeur, et la
/// décision que la chaîne attend.
#[derive(Debug, Default)]
pub struct Commun {
    pub mode: Mode,
    /// Ce qu'une fenêtre de sélection a décidé, et sur quel écran ; la chaîne le prend.
    pub issue: Option<(usize, Action)>,
    /// L'écran où le pointeur a été vu en dernier — au départ, celui où il était au moment
    /// du raccourci : seul celui-là montre la barre des modes.
    ecran_du_pointeur: usize,
    /// La fenêtre où entre le pointeur passe au premier plan : sous macOS seulement
    /// ([`plateforme::LE_PREMIER_PLAN_SUIT_LE_POINTEUR`]).
    premier_plan_suit_le_pointeur: bool,
    /// Les fenêtres à repeindre quand le mode change.
    identifiants: Vec<ViewportId>,
}

/// L'état commun, partagé entre les fenêtres de sélection et la chaîne.
pub type Partage = Arc<Mutex<Commun>>;

/// L'état commun des fenêtres de sélection de ces écrans ; `ecran_du_pointeur` est l'indice
/// de l'écran où était le pointeur au moment du raccourci.
pub fn partage(ecrans: &[EcranFige], ecran_du_pointeur: usize) -> Partage {
    Arc::new(Mutex::new(Commun {
        identifiants: ecrans.iter().map(EcranFige::identifiant).collect(),
        ecran_du_pointeur,
        premier_plan_suit_le_pointeur: plateforme::LE_PREMIER_PLAN_SUIT_LE_POINTEUR,
        ..Commun::default()
    }))
}

/// Un verrou, même empoisonné : une fenêtre qui a paniqué ne doit pas bloquer les autres.
pub fn verrou<T>(partage: &Mutex<T>) -> MutexGuard<'_, T> {
    partage.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Montre la fenêtre de sélection de l'écran `indice` pour cette passe. Une décision est
/// rangée dans l'état commun, et la fenêtre principale est réveillée pour la lire.
pub fn montrer(ctx: &egui::Context, indice: usize, fige: &Arc<Mutex<EcranFige>>, commun: &Partage) {
    let (identifiant, constructeur) = {
        let f = verrou(fige);
        (f.identifiant(), f.constructeur())
    };
    let (fige, commun) = (Arc::clone(fige), Arc::clone(commun));
    ctx.show_viewport_deferred(identifiant, constructeur, move |ui, _| {
        let action = vue(ui, indice, &mut verrou(&fige), &commun);
        if !matches!(action, Action::Rien) {
            verrou(&commun).issue = Some((indice, action));
            ui.ctx().request_repaint_of(ViewportId::ROOT);
        }
    });
}

/// La barre des modes, telle qu'elle se pose sur un écran.
struct Barre {
    cadre: Rect,
    modes: [(Mode, Rect); 3],
    consigne: Pos2,
}

const HAUTEUR_BARRE: f32 = 40.0;
const ESPACE_BARRE: f32 = 96.0;

fn libelle(mode: Mode) -> &'static str {
    match mode {
        Mode::Zone => tr().selection.zone,
        Mode::Fenetre => tr().selection.fenetre,
        Mode::Texte => tr().selection.texte,
    }
}

fn consigne(mode: Mode) -> &'static str {
    match mode {
        Mode::Zone => tr().selection.consigne_zone,
        Mode::Fenetre => tr().selection.consigne_fenetre,
        Mode::Texte => tr().selection.consigne_texte,
    }
}

/// Où se pose la barre des modes : centrée, en bas de l'écran comme celle de ⇧⌘5 et de
/// GNOME, ou en haut comme celle de l'Outil Capture de Windows.
fn barre(ctx: &egui::Context, cadre: Rect, mode: Mode) -> Barre {
    let m = apparence::mesures();
    let largeur_texte = |t: &str, taille: f32| {
        ctx.fonts_mut(|f| {
            f.layout_no_wrap(t.to_owned(), FontId::proportional(taille), Color32::WHITE)
                .size()
                .x
        })
    };
    let bouton = |mode: Mode| 10.0 + 18.0 + 6.0 + largeur_texte(libelle(mode), m.texte) + 12.0;
    let texte = largeur_texte(consigne(mode), m.petit);
    let boutons: f32 = Mode::TOUS.iter().map(|m| bouton(*m) + 2.0).sum();
    let largeur = 4.0 + boutons + 12.0 + texte + 16.0;
    let centre_y = if m.barre_des_modes_en_haut {
        cadre.top() + 24.0 + HAUTEUR_BARRE / 2.0
    } else {
        (cadre.bottom() - ESPACE_BARRE).max(cadre.top() + HAUTEUR_BARRE + 8.0) - HAUTEUR_BARRE / 2.0
    };
    let cadre_barre = Rect::from_center_size(
        egui::pos2(cadre.center().x, centre_y),
        Vec2::new(largeur, HAUTEUR_BARRE),
    );
    let mut x = cadre_barre.left() + 4.0;
    let mut modes = Mode::TOUS.map(|m| (m, Rect::NOTHING));
    for (mode, r) in &mut modes {
        let l = bouton(*mode);
        *r = Rect::from_min_size(
            egui::pos2(x, cadre_barre.top() + 4.0),
            Vec2::new(l, HAUTEUR_BARRE - 8.0),
        );
        x += l + 2.0;
    }
    Barre {
        cadre: cadre_barre,
        modes,
        consigne: egui::pos2(x + 14.0, cadre_barre.center().y),
    }
}

/// Une fenêtre de sélection : l'image figée de l'écran, plein cadre, la zone ou la fenêtre
/// qu'on vise, et la barre des modes.
pub fn vue(
    ui: &mut egui::Ui,
    indice: usize,
    fige: &mut EcranFige,
    commun: &Mutex<Commun>,
) -> Action {
    let ctx = ui.ctx().clone();
    let cadre = ui.max_rect();
    let cote_maximal = ctx.input(|i| i.max_texture_side);

    if fige.texture.is_none() {
        // Une image plus grande que ce que la carte graphique accepte ferait échouer la
        // création de la texture : on montre une réduction. La découpe, elle, se fait
        // toujours dans l'image entière.
        let reduite;
        let source: &ImageRvba =
            if fige.image.largeur().max(fige.image.hauteur()) as usize > cote_maximal {
                reduite = reduire(&fige.image, cote_maximal as u32);
                &reduite
            } else {
                &fige.image
            };
        fige.texture = Some(ctx.load_texture(
            format!("ecran-{}", fige.ecran.rang),
            egui::ColorImage::from_rgba_unmultiplied(
                [source.largeur() as usize, source.hauteur() as usize],
                source.octets(),
            ),
            TextureOptions::NEAREST,
        ));
    }

    let taille_image = [fige.image.largeur(), fige.image.hauteur()];
    let vue = [cadre.width(), cadre.height()];
    let (pointeur, pressee, enfoncee, relachee, echap, vers, maj, copier) = ui.input(|i| {
        let vers = if i.key_pressed(egui::Key::F) || i.key_pressed(egui::Key::Space) {
            Some(Mode::Fenetre)
        } else if i.key_pressed(egui::Key::T) {
            Some(Mode::Texte)
        } else {
            None
        };
        (
            i.pointer.latest_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.key_pressed(egui::Key::Escape),
            vers,
            i.modifiers.shift,
            // ⌘C et Ctrl+C arrivent en `Event::Copy`, pas en touche : seul C copie.
            i.key_pressed(egui::Key::C),
        )
    });
    let dedans = pointeur.filter(|p| cadre.contains(*p));
    let en_pixels = |a: Pos2, b: Pos2| {
        let (d, f) = (a - cadre.min, b - cadre.min);
        selection_en_pixels([d.x, d.y, f.x, f.y], vue, taille_image)
    };
    let (ex, ey) = (
        taille_image[0] as f32 / vue[0].max(1.0),
        taille_image[1] as f32 / vue[1].max(1.0),
    );
    let vers_image = |p: Pos2| [(p.x - cadre.min.x) * ex, (p.y - cadre.min.y) * ey];
    let vers_vue = |z: RectPx| {
        Rect::from_min_size(
            cadre.min + Vec2::new(z.x as f32 / ex, z.y as f32 / ey),
            Vec2::new(z.largeur as f32 / ex, z.hauteur as f32 / ey),
        )
    };

    // L'état commun : le mode, et l'écran qui porte la barre.
    let (mut mode, montre_la_barre, suivre) = {
        let mut c = verrou(commun);
        if dedans.is_some() && c.ecran_du_pointeur != indice {
            c.ecran_du_pointeur = indice;
            // L'écran quitté doit retirer sa barre : il ne se repeint pas de lui-même.
            for &id in &c.identifiants {
                ctx.request_repaint_of(id);
            }
        }
        (
            c.mode,
            c.ecran_du_pointeur == indice,
            c.premier_plan_suit_le_pointeur,
        )
    };
    // Le pointeur est sur cet écran : sa fenêtre passe au premier plan, pour le curseur et
    // le clavier.
    if suivre && dedans.is_some() && ctx.input(|i| i.viewport().focused) == Some(false) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
    let changer_de_mode = |nouveau: Mode| {
        let mut c = verrou(commun);
        c.mode = nouveau;
        for &id in &c.identifiants {
            ctx.request_repaint_of(id);
        }
    };
    let la_barre = montre_la_barre.then(|| barre(&ctx, cadre, mode));
    let mode_sous = |p: Pos2| {
        la_barre
            .as_ref()
            .and_then(|b| b.modes.iter().find(|(_, r)| r.contains(p)).map(|(m, _)| *m))
    };
    let sur_la_barre = |p: Pos2| la_barre.as_ref().is_some_and(|b| b.cadre.contains(p));
    let fenetre_visee = || {
        let zones: Vec<RectPx> = fige.fenetres.iter().map(|f| f.zone).collect();
        dedans.and_then(|p| fenetre_sous(vers_image(p), &zones))
    };
    // Sur l'écran, hors de la barre : là où se dessinent le réticule et la loupe.
    let pointeur_libre = dedans.filter(|p| !sur_la_barre(*p));
    // La loupe se montre, et sa couleur se copie, là où une zone se trace.
    let sous_la_loupe = |mode: Mode| pointeur_libre.filter(|_| mode.trace());

    let mut action = Action::Rien;
    if echap {
        action = Action::Annulee;
    } else if copier && let Some(p) = sous_la_loupe(mode) {
        action = Action::Couleur(couleur_sous(&fige.image, cadre, p));
    } else if let Some(vers) = vers {
        mode = mode.bascule(vers);
        fige.appui = None;
        changer_de_mode(mode);
    } else {
        if pressee {
            fige.appui = match pointeur {
                Some(p) if sur_la_barre(p) => Some(Appui::Barre(mode_sous(p))),
                Some(p) if mode.trace() => Some(Appui::Zone(p)),
                Some(_) => Some(Appui::Fenetre(fenetre_visee())),
                None => None,
            };
        }
        // Pas `else` : un tap du pavé tactile, appui et relâché, peut tenir dans une passe.
        if relachee {
            match (fige.appui.take(), pointeur) {
                (Some(Appui::Barre(Some(choisi))), Some(p)) if mode_sous(p) == Some(choisi) => {
                    if choisi != mode {
                        mode = choisi;
                        changer_de_mode(mode);
                    }
                }
                (Some(Appui::Zone(debut)), Some(fin)) => {
                    if let Some(zone) = en_pixels(debut, fin) {
                        action = if mode == Mode::Texte {
                            Action::Texte {
                                zone,
                                sur_une_ligne: maj,
                            }
                        } else {
                            Action::Choisie(zone)
                        };
                    }
                }
                // Un clic, pas un glisser d'une fenêtre à l'autre.
                (Some(Appui::Fenetre(Some(appuyee))), Some(_))
                    if fenetre_visee() == Some(appuyee) =>
                {
                    let f = &fige.fenetres[appuyee];
                    action = Action::Fenetre {
                        zone: f.zone,
                        rang: f.rang,
                    };
                }
                _ => {}
            }
        }
    }

    let j = apparence::jetons(&ctx);
    let peintre = ui.painter();
    let voile_leger = Color32::from_black_alpha(36);
    let voile = Color32::from_black_alpha(110);
    let trait_clair = Stroke::new(1.0, Color32::WHITE);
    let hors_de = |zone: Rect, couleur: Color32| {
        for bande in [
            Rect::from_min_max(cadre.min, Pos2::new(cadre.max.x, zone.min.y)),
            Rect::from_min_max(Pos2::new(cadre.min.x, zone.max.y), cadre.max),
            Rect::from_min_max(
                Pos2::new(cadre.min.x, zone.min.y),
                Pos2::new(zone.min.x, zone.max.y),
            ),
            Rect::from_min_max(
                Pos2::new(zone.max.x, zone.min.y),
                Pos2::new(cadre.max.x, zone.max.y),
            ),
        ] {
            peintre.rect_filled(bande, 0.0, couleur);
        }
    };
    if let Some(texture) = &fige.texture {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        peintre.image(texture.id(), cadre, tout, Color32::WHITE);

        match mode {
            Mode::Zone | Mode::Texte => match (fige.appui, pointeur, enfoncee) {
                (Some(Appui::Zone(debut)), Some(fin), true) => {
                    // La zone s'arrête au bord de cet écran.
                    let zone = Rect::from_two_pos(debut, fin).intersect(cadre);
                    hors_de(zone, voile);
                    peintre.rect_stroke(zone, 0.0, trait_clair, StrokeKind::Outside);
                    if let Some(px) = en_pixels(zone.min, zone.max) {
                        etiquette_au_dessus(
                            peintre,
                            cadre,
                            zone,
                            &format!("{} × {}", px.largeur, px.hauteur),
                        );
                    }
                }
                _ => {
                    peintre.rect_filled(cadre, 0.0, voile_leger);
                    if let Some(p) = pointeur_libre {
                        peintre.hline(cadre.x_range(), p.y, trait_clair);
                        peintre.vline(p.x, cadre.y_range(), trait_clair);
                    }
                }
            },
            Mode::Fenetre => match fenetre_visee().filter(|_| pointeur_libre.is_some()) {
                Some(i) => {
                    let f = &fige.fenetres[i];
                    let zone = vers_vue(f.zone).intersect(cadre);
                    hors_de(zone, voile);
                    peintre.rect_filled(zone, 0.0, j.accent.gamma_multiply(0.22));
                    peintre.rect_stroke(zone, 0.0, Stroke::new(2.0, j.accent), StrokeKind::Inside);
                    let dimensions = format!("{} × {}", f.zone.largeur, f.zone.hauteur);
                    let texte = match &f.application {
                        Some(a) => format!("{a} · {dimensions}"),
                        None => dimensions,
                    };
                    etiquette_au_dessus(peintre, cadre, zone, &texte);
                }
                None => {
                    peintre.rect_filled(cadre, 0.0, voile_leger);
                }
            },
        }
    }
    if let Some(b) = &la_barre {
        dessiner_la_barre(
            ui,
            b,
            mode,
            pointeur,
            matches!(fige.appui, Some(Appui::Barre(_))),
        );
    }
    // Par-dessus la barre : sa couleur ne s'y cache pas quand le pointeur est juste au-dessus
    // d'elle. Sur la barre, il n'y a pas de loupe.
    if let (Some(texture), Some(p)) = (&fige.texture, sous_la_loupe(mode)) {
        let couleur = couleur_sous(&fige.image, cadre, p);
        loupe(peintre, texture.id(), cadre, p, taille_image, couleur);
    }
    ctx.set_cursor_icon(match (mode, pointeur_libre) {
        (_, None) => CursorIcon::Default,
        (Mode::Zone, Some(_)) => CursorIcon::Crosshair,
        (Mode::Texte, Some(_)) => CursorIcon::Text,
        (Mode::Fenetre, Some(_)) => CursorIcon::PointingHand,
    });
    action
}

/// Une étiquette posée au-dessus du coin haut-gauche de `zone`, ou dedans s'il n'y a pas la
/// place.
fn etiquette_au_dessus(peintre: &egui::Painter, cadre: Rect, zone: Rect, texte: &str) {
    let au_dessus = zone.left_top() + Vec2::new(0.0, -28.0);
    let position = if au_dessus.y < cadre.top() + 4.0 {
        zone.left_top() + Vec2::new(6.0, 6.0)
    } else {
        au_dessus
    };
    etiquette(peintre, position, texte);
}

fn etiquette(peintre: &egui::Painter, position: Pos2, texte: &str) {
    let galee =
        peintre.layout_no_wrap(texte.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let fond = Rect::from_min_size(position, galee.size()).expand2(Vec2::new(8.0, 4.0));
    peintre.rect_filled(fond, 6.0, Color32::from_black_alpha(200));
    peintre.galley(position, galee, Color32::WHITE);
}

/// La barre des modes. Sous macOS et GNOME, sombre dans les deux thèmes, comme celle de
/// ⇧⌘5 et de la capture d'écran de GNOME ; sous Windows, une carte de Fluent qui suit le
/// thème, comme celle de l'Outil Capture. Le mode en cours sur une pastille.
fn dessiner_la_barre(ui: &egui::Ui, b: &Barre, mode: Mode, pointeur: Option<Pos2>, appuyee: bool) {
    let ctx = ui.ctx();
    let peintre = ui.painter();
    let j = apparence::jetons(ctx);
    let m = apparence::mesures();
    let carte = m.dialogue == apparence::Dialogue::Contenu;
    let (fond, encre, consigne_encre, bord, choisi, survol) = if carte {
        (
            j.fenetre,
            j.texte,
            j.texte_second,
            j.filet,
            apparence::pose_sur(j.fenetre, j.presse.gamma_multiply(2.5)),
            j.survol,
        )
    } else {
        (
            Color32::from_rgba_unmultiplied(30, 30, 32, 236),
            Color32::from_rgb(0xf5, 0xf5, 0xf7),
            Color32::from_white_alpha(170),
            Color32::from_white_alpha(34),
            Color32::from_white_alpha(if appuyee { 70 } else { 52 }),
            Color32::from_white_alpha(22),
        )
    };
    let rayon = match m.dialogue {
        apparence::Dialogue::Alerte => 14,
        apparence::Dialogue::Contenu => m.arrondi_fenetre,
        apparence::Dialogue::Adwaita => (HAUTEUR_BARRE / 2.0) as u8,
    };
    let pastille_rayon = match m.dialogue {
        apparence::Dialogue::Adwaita => ((HAUTEUR_BARRE - 8.0) / 2.0) as u8,
        _ => rayon.saturating_sub(4),
    };
    peintre.add(
        egui::Shadow {
            offset: [0, if carte { 8 } else { 6 }],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(if carte { 46 } else { 60 }),
        }
        .as_shape(b.cadre, CornerRadius::same(rayon)),
    );
    peintre.rect_filled(b.cadre, rayon, fond);
    peintre.rect_stroke(b.cadre, rayon, Stroke::new(1.0, bord), StrokeKind::Inside);
    for &(mode_ici, r) in &b.modes {
        let survole = pointeur.is_some_and(|p| r.contains(p));
        let t = ctx.animate_bool_with_time(
            egui::Id::unique(("barre-des-modes", libelle(mode_ici))),
            survole,
            apparence::duree(0.18),
        );
        crate::composants::relancer(ctx, survole, t);
        let pastille = if mode_ici == mode {
            choisi
        } else {
            survol.gamma_multiply(t)
        };
        peintre.rect_filled(r, CornerRadius::same(pastille_rayon), pastille);
        let icone = match mode_ici {
            Mode::Zone => Icone::Viseur,
            Mode::Fenetre => Icone::Fenetre,
            Mode::Texte => Icone::Texte,
        };
        let carre = Rect::from_min_size(
            egui::pos2(r.left() + 10.0, r.center().y - 9.0),
            Vec2::splat(18.0),
        );
        icones::dessiner(peintre, carre, icone, encre, fond, t);
        peintre.text(
            egui::pos2(carre.right() + 6.0, r.center().y),
            Align2::LEFT_CENTER,
            libelle(mode_ici),
            FontId::proportional(m.texte),
            encre,
        );
    }
    let filet_x = b.modes[b.modes.len() - 1].1.right() + 7.0;
    peintre.vline(
        filet_x,
        (b.cadre.top() + 10.0)..=(b.cadre.bottom() - 10.0),
        Stroke::new(
            1.0,
            if carte {
                j.filet
            } else {
                Color32::from_white_alpha(40)
            },
        ),
    );
    peintre.text(
        b.consigne,
        Align2::LEFT_CENTER,
        consigne(mode),
        FontId::proportional(m.petit),
        consigne_encre,
    );
}

/// Le pixel de l'image sous le pointeur : celui que la loupe cerne en son milieu. Le bord
/// droit et le bas du cadre comptent encore comme l'écran (`Rect::contains`) : ils donnent
/// la dernière colonne et la dernière ligne, pas un pixel hors de l'image.
fn pixel_sous(pointeur: Pos2, cadre: Rect, taille_image: [u32; 2]) -> [u32; 2] {
    let axe = |p: f32, debut: f32, etendue: f32, taille: u32| {
        let i = ((p - debut) / etendue.max(1.0) * taille as f32).floor();
        // `as` sature, et rend 0 pour NaN.
        (i as u32).min(taille.saturating_sub(1))
    };
    [
        axe(pointeur.x, cadre.min.x, cadre.width(), taille_image[0]),
        axe(pointeur.y, cadre.min.y, cadre.height(), taille_image[1]),
    ]
}

/// La couleur du pixel sous le pointeur, lue dans l'image figée entière (issue #66). Un
/// écran est opaque : son opacité n'y est pas.
fn couleur_sous(image: &ImageRvba, cadre: Rect, pointeur: Pos2) -> Couleur {
    let [x, y] = pixel_sous(pointeur, cadre, [image.largeur(), image.hauteur()]);
    let [r, v, b, _] = image.pixel(x, y);
    Couleur::opaque(r, v, b)
}

/// Un agrandissement ×8 des pixels sous le pointeur, dessiné avec la texture déjà chargée,
/// et dessous, la couleur de celui du milieu (issue #66). La loupe avance d'un pixel
/// entier : le pixel du milieu, cerné, est exactement celui dont la couleur s'écrit — sans
/// quoi la croix tomberait entre deux pixels, et l'on ne saurait pas lequel est copié.
fn loupe(
    peintre: &egui::Painter,
    texture: egui::TextureId,
    cadre: Rect,
    pointeur: Pos2,
    taille_image: [u32; 2],
    couleur: Couleur,
) {
    const PIXELS_VUS: f32 = 21.0;
    const COTE: f32 = 168.0;
    const ECART: f32 = 6.0;
    const BANDE: f32 = 28.0;
    let (l, h) = (taille_image[0] as f32, taille_image[1] as f32);
    let [px, py] = pixel_sous(pointeur, cadre, taille_image);
    let centre = Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
    let demi = PIXELS_VUS / 2.0;
    let uv = Rect::from_min_max(
        Pos2::new((centre.x - demi) / l, (centre.y - demi) / h),
        Pos2::new((centre.x + demi) / l, (centre.y + demi) / h),
    );
    // La loupe et sa bande tiennent ensemble dans l'écran.
    let hauteur = COTE + ECART + BANDE;
    let mut coin = pointeur + Vec2::new(24.0, 24.0);
    if coin.x + COTE > cadre.max.x {
        coin.x = pointeur.x - 24.0 - COTE;
    }
    if coin.y + hauteur > cadre.max.y {
        coin.y = pointeur.y - 24.0 - hauteur;
    }
    let zone = Rect::from_min_size(coin, Vec2::splat(COTE));
    let vue = zone.shrink(1.0);
    peintre.rect_filled(zone, 6.0, Color32::BLACK);
    peintre.image(texture, vue, uv, Color32::WHITE);
    peintre.rect_stroke(
        zone,
        6.0,
        Stroke::new(2.0, Color32::WHITE),
        StrokeKind::Outside,
    );
    // La croix s'arrête au pixel du milieu, qu'elle cerne sans le couvrir : c'est sa
    // couleur qu'on lit.
    let milieu = zone.center();
    let cerne = Rect::from_center_size(milieu, Vec2::splat(vue.width() / PIXELS_VUS));
    let trait_fin = Stroke::new(1.0, Color32::from_rgb(255, 80, 80));
    peintre.hline(zone.left()..=cerne.left(), milieu.y, trait_fin);
    peintre.hline(cerne.right()..=zone.right(), milieu.y, trait_fin);
    peintre.vline(milieu.x, zone.top()..=cerne.top(), trait_fin);
    peintre.vline(milieu.x, cerne.bottom()..=zone.bottom(), trait_fin);
    peintre.rect_stroke(
        cerne,
        0.0,
        Stroke::new(1.0, Color32::BLACK),
        StrokeKind::Outside,
    );
    peintre.rect_stroke(
        cerne.expand(1.0),
        0.0,
        Stroke::new(1.0, Color32::WHITE),
        StrokeKind::Outside,
    );

    let bande = Rect::from_min_size(
        zone.left_bottom() + Vec2::new(0.0, ECART),
        Vec2::new(COTE, BANDE),
    );
    peintre.rect_filled(bande, 6.0, Color32::from_black_alpha(200));
    let pastille = Rect::from_center_size(
        Pos2::new(bande.left() + 15.0, bande.center().y),
        Vec2::splat(14.0),
    );
    let teinte = Color32::from_rgb(couleur.r, couleur.v, couleur.b);
    peintre.rect_filled(pastille, 3.0, teinte);
    peintre.rect_stroke(
        pastille,
        3.0,
        Stroke::new(1.0, Color32::from_white_alpha(170)),
        StrokeKind::Outside,
    );
    peintre.text(
        Pos2::new(pastille.right() + 7.0, bande.center().y),
        Align2::LEFT_CENTER,
        couleur.to_string(),
        FontId::monospace(13.0),
        Color32::WHITE,
    );
    peintre.text(
        Pos2::new(bande.right() - 8.0, bande.center().y),
        Align2::RIGHT_CENTER,
        tr().selection.copier_la_couleur,
        FontId::proportional(apparence::mesures().petit),
        Color32::from_white_alpha(170),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::factice::mire;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, RawInput};

    /// L'écran A de la capture factice, 1280 × 720 points à la densité 1, et deux fenêtres :
    /// une petite, devant, sur une grande qui passe sous la barre des modes.
    fn ecran() -> EcranFige {
        let ecran = Ecran {
            rang: 0,
            nom: "A".into(),
            cadre: Some([0.0, 0.0, 1280.0, 720.0]),
            zone_utile: None,
            unite_par_point: 1.0,
            placement: Placement::Geometrie {
                origine: [0.0, 0.0],
                taille: [1280.0, 720.0],
            },
        };
        let fenetres = [
            Fenetre {
                application: Some("Notes".into()),
                titre: None,
                cadre: [400.0, 200.0, 200.0, 100.0],
            },
            Fenetre {
                application: Some("Mire".into()),
                titre: None,
                cadre: [100.0, 100.0, 1000.0, 580.0],
            },
            // Ailleurs : sur un autre écran.
            Fenetre {
                application: Some("Loin".into()),
                titre: None,
                cadre: [3000.0, 0.0, 100.0, 100.0],
            },
        ];
        EcranFige::new(ecran, mire(1280, 720, [70, 110, 180]), &fenetres)
    }

    /// Une fenêtre de sélection et son état commun, qu'on fait vivre passe après passe.
    struct Banc {
        ctx: egui::Context,
        fige: EcranFige,
        commun: Partage,
        /// Ce que le système dit de la fenêtre : au premier plan, ou non, ou rien.
        au_premier_plan: Option<bool>,
        /// La fenêtre a demandé le premier plan à la dernière passe.
        premier_plan_demande: bool,
        /// Les textes dessinés à la dernière passe.
        textes: Vec<String>,
    }

    /// Une image dont chaque pixel dit où il est : rouge, la colonne ; vert, la ligne ; bleu,
    /// leurs bits de poids fort. Une couleur lue désigne un seul pixel.
    fn image_codee(largeur: u32, hauteur: u32) -> ImageRvba {
        let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
        for y in 0..hauteur {
            for x in 0..largeur {
                let fort = ((x >> 8) << 4 | (y >> 8)) as u8;
                octets.extend_from_slice(&[x as u8, y as u8, fort, 255]);
            }
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    /// L'écran de [`ecran`], 1280 × 720 points, son image codée à `densite` pixels par point.
    fn ecran_code(densite: u32) -> EcranFige {
        let mut fige = ecran();
        fige.ecran.unite_par_point = f64::from(densite);
        EcranFige::new(fige.ecran, image_codee(1280 * densite, 720 * densite), &[])
    }

    fn couleur_du_pixel(fige: &EcranFige, x: u32, y: u32) -> Couleur {
        let [r, v, b, _] = fige.image.pixel(x, y);
        Couleur::opaque(r, v, b)
    }

    impl Banc {
        fn new() -> Banc {
            Banc::sur(ecran())
        }

        fn sur(fige: EcranFige) -> Banc {
            let commun = partage(std::slice::from_ref(&fige), 0);
            Banc {
                ctx: egui::Context::default(),
                fige,
                commun,
                au_premier_plan: None,
                premier_plan_demande: false,
                textes: Vec::new(),
            }
        }

        /// Une passe, avec ces événements ; rend ce que la fenêtre a décidé.
        fn passe(&mut self, evenements: Vec<Event>) -> Action {
            self.passe_sur(0, evenements)
        }

        /// Une passe de la fenêtre de l'écran `indice`.
        fn passe_sur(&mut self, indice: usize, evenements: Vec<Event>) -> Action {
            self.passe_complete(indice, evenements, Modifiers::NONE)
        }

        /// Une passe, ces touches de modification tenues.
        fn passe_complete(
            &mut self,
            indice: usize,
            evenements: Vec<Event>,
            modifiers: Modifiers,
        ) -> Action {
            let mut evenements = evenements;
            evenements.insert(0, Event::ModifiersChanged(modifiers));
            let mut entree = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
                events: evenements,
                ..RawInput::default()
            };
            entree
                .viewports
                .entry(ViewportId::ROOT)
                .or_default()
                .focused = self.au_premier_plan;
            let mut action = Action::Rien;
            let (fige, commun) = (&mut self.fige, &self.commun);
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                assert_eq!(ui.max_rect().size(), Vec2::new(1280.0, 720.0));
                action = vue(ui, indice, fige, commun);
            });
            sortie.textures_delta.clear();
            self.premier_plan_demande =
                sortie
                    .viewport_output
                    .get(&ViewportId::ROOT)
                    .is_some_and(|v| {
                        v.commands
                            .iter()
                            .any(|c| matches!(c, egui::ViewportCommand::Focus))
                    });
            fn textes(forme: &egui::Shape, vers: &mut Vec<String>) {
                match forme {
                    egui::Shape::Text(t) => vers.push(t.galley.text().to_owned()),
                    egui::Shape::Vec(formes) => formes.iter().for_each(|f| textes(f, vers)),
                    _ => {}
                }
            }
            self.textes.clear();
            for c in &sortie.shapes {
                textes(&c.shape, &mut self.textes);
            }
            action
        }

        fn montre_la_barre(&self) -> bool {
            self.textes.iter().any(|t| t == consigne(self.mode()))
        }

        fn touche(&mut self, touche: Key) -> Action {
            self.passe(vec![Event::Key {
                key: touche,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }])
        }

        fn bouton(pos: Pos2, enfonce: bool) -> Event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: enfonce,
                modifiers: Modifiers::NONE,
            }
        }

        /// Un clic, sans bouger, en trois passes : survol, appui, relâche.
        fn clic(&mut self, pos: Pos2) -> Action {
            self.passe(vec![Event::PointerMoved(pos)]);
            let appui = self.passe(vec![Banc::bouton(pos, true)]);
            assert_eq!(appui, Action::Rien);
            self.passe(vec![Banc::bouton(pos, false)])
        }

        fn mode(&self) -> Mode {
            verrou(&self.commun).mode
        }
    }

    #[test]
    fn seules_les_fenetres_de_l_ecran_sont_gardees() {
        let fige = ecran();
        let noms: Vec<_> = fige
            .fenetres
            .iter()
            .map(|f| (f.application.as_deref().unwrap(), f.rang))
            .collect();
        assert_eq!(noms, [("Notes", 0), ("Mire", 1)]);
    }

    /// Le geste de l'issue #9 : F, ou Espace comme sous macOS, fait passer à la fenêtre ;
    /// la même touche ramène à la zone.
    #[test]
    fn f_ou_espace_basculent_entre_zone_et_fenetre() {
        let mut banc = Banc::new();
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Fenetre);
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::Space);
        assert_eq!(banc.mode(), Mode::Fenetre);
    }

    /// L'issue #35 : T fait passer au texte, d'où la même touche ramène à la zone ; F et T
    /// mènent l'une à l'autre sans repasser par la zone.
    #[test]
    fn t_passe_au_texte_et_y_ramene_a_la_zone() {
        let mut banc = Banc::new();
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Texte);
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Zone);
        banc.touche(Key::T);
        banc.touche(Key::F);
        assert_eq!(banc.mode(), Mode::Fenetre);
        banc.touche(Key::T);
        assert_eq!(banc.mode(), Mode::Texte);
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
    }

    /// En mode texte, un tracé donne sa zone à lire, avec ses sauts de ligne ; ⇧ tenue en
    /// lâchant la met sur une ligne. Un clic sans tracé ne lit rien.
    #[test]
    fn en_mode_texte_un_trace_se_lit_et_maj_le_met_sur_une_ligne() {
        let attendue = RectPx {
            x: 10,
            y: 20,
            largeur: 100,
            hauteur: 50,
        };
        for (modifiers, sur_une_ligne) in [(Modifiers::NONE, false), (Modifiers::SHIFT, true)] {
            let mut banc = Banc::new();
            banc.touche(Key::T);
            assert_eq!(banc.clic(Pos2::new(150.0, 150.0)), Action::Rien);
            banc.passe(vec![Event::PointerMoved(Pos2::new(10.0, 20.0))]);
            banc.passe(vec![Banc::bouton(Pos2::new(10.0, 20.0), true)]);
            banc.passe(vec![Event::PointerMoved(Pos2::new(110.0, 70.0))]);
            let action = banc.passe_complete(
                0,
                vec![Banc::bouton(Pos2::new(110.0, 70.0), false)],
                modifiers,
            );
            assert_eq!(
                action,
                Action::Texte {
                    zone: attendue,
                    sur_une_ligne
                }
            );
        }
    }

    /// La barre porte le mode texte, en troisième, et il se clique.
    #[test]
    fn la_barre_des_modes_porte_le_texte() {
        let mut banc = Banc::new();
        banc.passe(Vec::new());
        let b = barre(
            &banc.ctx,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            Mode::Zone,
        );
        assert_eq!(b.modes.map(|(m, _)| m), Mode::TOUS);
        assert!(b.modes[2].1.left() > b.modes[1].1.right());
        assert!(b.consigne.x > b.modes[2].1.right());
        assert!(b.cadre.contains_rect(b.modes[2].1));
        assert_eq!(banc.clic(b.modes[2].1.center()), Action::Rien);
        assert_eq!(banc.mode(), Mode::Texte);
    }

    /// Un clic en mode fenêtre prend la fenêtre qu'on voit sous le pointeur — la grande,
    /// hors de la petite posée devant elle —, entière, et pas une zone vide.
    #[test]
    fn un_clic_prend_la_fenetre_sous_le_pointeur() {
        let mut banc = Banc::new();
        banc.touche(Key::F);
        let action = banc.clic(Pos2::new(150.0, 150.0));
        assert_eq!(
            action,
            Action::Fenetre {
                zone: RectPx {
                    x: 100,
                    y: 100,
                    largeur: 1000,
                    hauteur: 580
                },
                rang: 1
            }
        );
        // Sur la petite, c'est elle.
        let action = banc.clic(Pos2::new(450.0, 250.0));
        assert!(
            matches!(action, Action::Fenetre { rang: 0, .. }),
            "{action:?}"
        );
        // Sur le bureau, rien.
        assert_eq!(banc.clic(Pos2::new(1200.0, 700.0)), Action::Rien);
    }

    /// Un tap du pavé tactile : l'appui et le relâché arrivent dans la même passe. Il prend
    /// la fenêtre comme un clic, et change de mode sur la barre comme un clic.
    #[test]
    fn un_tap_dans_une_seule_passe_compte_comme_un_clic() {
        let mut banc = Banc::new();
        banc.touche(Key::F);
        let ici = Pos2::new(450.0, 250.0);
        banc.passe(vec![Event::PointerMoved(ici)]);
        let action = banc.passe(vec![Banc::bouton(ici, true), Banc::bouton(ici, false)]);
        assert!(
            matches!(action, Action::Fenetre { rang: 0, .. }),
            "{action:?}"
        );

        let b = barre(
            &banc.ctx,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            Mode::Fenetre,
        );
        let zone = b.modes[0].1.center();
        banc.passe(vec![Event::PointerMoved(zone)]);
        banc.passe(vec![Banc::bouton(zone, true), Banc::bouton(zone, false)]);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    /// En mode zone, un clic sans tracé ne prend rien ; un tracé prend sa zone.
    #[test]
    fn en_mode_zone_un_trace_prend_sa_zone() {
        let mut banc = Banc::new();
        assert_eq!(banc.clic(Pos2::new(150.0, 150.0)), Action::Rien);
        banc.passe(vec![Event::PointerMoved(Pos2::new(10.0, 20.0))]);
        banc.passe(vec![Banc::bouton(Pos2::new(10.0, 20.0), true)]);
        banc.passe(vec![Event::PointerMoved(Pos2::new(110.0, 70.0))]);
        let action = banc.passe(vec![Banc::bouton(Pos2::new(110.0, 70.0), false)]);
        assert_eq!(
            action,
            Action::Choisie(RectPx {
                x: 10,
                y: 20,
                largeur: 100,
                hauteur: 50
            })
        );
    }

    /// La barre des modes se clique, et un clic sur elle ne capture rien de ce qu'elle
    /// couvre — ici, la grande fenêtre.
    #[test]
    fn la_barre_des_modes_change_de_mode_sans_rien_capturer() {
        let mut banc = Banc::new();
        // Les polices ne sont là qu'après une première passe.
        banc.passe(Vec::new());
        let b = barre(
            &banc.ctx,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            Mode::Zone,
        );
        let zones: Vec<_> = banc.fige.fenetres.iter().map(|f| f.zone).collect();
        assert_eq!(
            fenetre_sous([b.cadre.center().x, b.cadre.center().y], &zones),
            Some(1),
            "la barre doit couvrir une fenêtre pour que le test dise quelque chose"
        );
        let fenetre = b.modes[1].1.center();
        assert_eq!(banc.clic(fenetre), Action::Rien);
        assert_eq!(banc.mode(), Mode::Fenetre);
        let zone = b.modes[0].1.center();
        assert_eq!(banc.clic(zone), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
        // Hors de ses boutons, sur la consigne : rien ne change.
        assert_eq!(banc.clic(b.consigne + Vec2::new(4.0, 0.0)), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    /// L'issue #23 : sur deux écrans, la barre des modes paraît d'emblée sur celui où était
    /// le pointeur au moment du raccourci — avant qu'il ait bougé —, et pas sur le premier.
    #[test]
    fn la_barre_des_modes_parait_d_abord_sur_l_ecran_du_pointeur() {
        let mut banc = Banc::new();
        let mut b = ecran();
        b.ecran.rang = 1;
        banc.commun = partage(&[banc.fige.clone(), b], 1);
        banc.passe_sur(0, Vec::new());
        assert!(!banc.montre_la_barre(), "{:?}", banc.textes);
        banc.passe_sur(1, Vec::new());
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
        // Le pointeur passe sur le premier écran : la barre le suit.
        banc.passe_sur(0, vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(banc.montre_la_barre(), "{:?}", banc.textes);
    }

    /// L'écran que le pointeur quitte retire sa barre : il est repeint, faute de quoi il la
    /// garderait jusqu'à son prochain événement.
    #[test]
    fn l_ecran_que_le_pointeur_quitte_est_repeint() {
        let mut banc = Banc::new();
        let mut b = ecran();
        b.ecran.rang = 1;
        let quitte = banc.fige.identifiant();
        banc.commun = partage(&[banc.fige.clone(), b], 0);
        // Ce qu'eframe reçoit pour repeindre une fenêtre : egui oublie en fin de passe les
        // fenêtres qu'il n'a pas montrées, et leurs demandes avec.
        let repeintes = Arc::new(Mutex::new(Vec::new()));
        let vers = Arc::clone(&repeintes);
        banc.ctx
            .set_request_repaint_callback(move |r| verrou(&vers).push(r.viewport_id));
        banc.passe_sur(1, Vec::new());
        assert!(!verrou(&repeintes).contains(&quitte));
        banc.passe_sur(1, vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(verrou(&repeintes).contains(&quitte));
    }

    /// Sous macOS, la fenêtre de l'écran où est le pointeur passe au premier plan : AppKit
    /// n'y règle le curseur, et n'y envoie le clavier, qu'à elle (issue #23).
    #[test]
    fn la_fenetre_ou_est_le_pointeur_passe_au_premier_plan() {
        let mut banc = Banc::new();
        verrou(&banc.commun).premier_plan_suit_le_pointeur = true;
        banc.au_premier_plan = Some(false);
        // Le pointeur hors de la fenêtre : rien.
        banc.passe(vec![Event::PointerGone]);
        assert!(!banc.premier_plan_demande);
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(banc.premier_plan_demande);
        // Déjà au premier plan : on ne le redemande pas.
        banc.au_premier_plan = Some(true);
        banc.passe(vec![Event::PointerMoved(Pos2::new(650.0, 360.0))]);
        assert!(!banc.premier_plan_demande);
    }

    /// Ailleurs que sous macOS, la fenêtre sous le pointeur reçoit pointeur et curseur sans
    /// être au premier plan, et y passer coûterait sous Windows un faux appui sur `Alt`.
    #[test]
    fn ailleurs_le_premier_plan_ne_suit_pas_le_pointeur() {
        let mut banc = Banc::new();
        assert_eq!(
            verrou(&banc.commun).premier_plan_suit_le_pointeur,
            cfg!(target_os = "macos")
        );
        verrou(&banc.commun).premier_plan_suit_le_pointeur = false;
        banc.au_premier_plan = Some(false);
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        assert!(!banc.premier_plan_demande);
    }

    /// L'issue #66 : la loupe écrit la couleur du pixel sous le pointeur, et C la copie, sans
    /// rien capturer. Sur un écran de densité 2, c'est un pixel de l'image entière, pas un
    /// point de l'écran : le point (100,7 ; 50,2) tombe sur le pixel (201, 100).
    #[test]
    fn la_loupe_ecrit_la_couleur_sous_le_pointeur_et_c_la_copie() {
        for (densite, pixel) in [(1, [100, 50]), (2, [201, 100])] {
            let mut banc = Banc::sur(ecran_code(densite));
            let attendue = couleur_du_pixel(&banc.fige, pixel[0], pixel[1]);
            banc.passe(vec![Event::PointerMoved(Pos2::new(100.7, 50.2))]);
            assert!(
                banc.textes.contains(&attendue.to_string()),
                "densité {densite} : {attendue} attendue dans {:?}",
                banc.textes
            );
            assert!(
                banc.textes
                    .iter()
                    .any(|t| t == tr().selection.copier_la_couleur)
            );
            assert_eq!(
                banc.touche(Key::C),
                Action::Couleur(attendue),
                "densité {densite}"
            );
            assert_eq!(banc.mode(), Mode::Zone);
        }
        // En mode texte aussi, où une zone se trace de même.
        let mut banc = Banc::sur(ecran_code(1));
        banc.touche(Key::T);
        banc.passe(vec![Event::PointerMoved(Pos2::new(300.0, 200.0))]);
        assert_eq!(
            banc.touche(Key::C),
            Action::Couleur(couleur_du_pixel(&banc.fige, 300, 200))
        );
    }

    /// La couleur se peint par-dessus la barre des modes : le pointeur juste au-dessus d'elle,
    /// la loupe descend sur la barre, et c'est sa bande qu'on doit lire.
    #[test]
    fn la_couleur_se_peint_par_dessus_la_barre() {
        let mut banc = Banc::sur(ecran_code(1));
        banc.passe(Vec::new());
        let b = barre(
            &banc.ctx,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            Mode::Zone,
        );
        let ici = Pos2::new(b.cadre.center().x, b.cadre.top() - 120.0);
        banc.passe(vec![Event::PointerMoved(ici)]);
        let couleur = couleur_du_pixel(&banc.fige, ici.x as u32, ici.y as u32).to_string();
        let rang = |texte: &str| {
            banc.textes
                .iter()
                .position(|t| t == texte)
                .unwrap_or_else(|| panic!("« {texte} » absent de {:?}", banc.textes))
        };
        assert!(
            rang(&couleur) > rang(consigne(Mode::Zone)),
            "{:?}",
            banc.textes
        );
    }

    /// Le bas et la droite de l'écran sont encore l'écran : le dernier pixel, pas une
    /// lecture hors de l'image — qui ferait tomber la sélection.
    #[test]
    fn au_bord_de_l_ecran_c_copie_le_dernier_pixel() {
        for densite in [1, 2] {
            let mut banc = Banc::sur(ecran_code(densite));
            let dernier = couleur_du_pixel(&banc.fige, 1280 * densite - 1, 720 * densite - 1);
            banc.passe(vec![Event::PointerMoved(Pos2::new(1280.0, 720.0))]);
            assert_eq!(
                banc.touche(Key::C),
                Action::Couleur(dernier),
                "densité {densite}"
            );
        }
    }

    /// Sans loupe, pas de couleur : C ne fait rien en mode fenêtre, sur la barre des modes,
    /// ni pointeur hors de l'écran — et la sélection reste ouverte, dans son mode.
    #[test]
    fn sans_loupe_c_ne_copie_rien() {
        let mut banc = Banc::new();
        banc.passe(vec![Event::PointerMoved(Pos2::new(640.0, 360.0))]);
        banc.touche(Key::F);
        assert_eq!(banc.touche(Key::C), Action::Rien);
        assert_eq!(banc.mode(), Mode::Fenetre);
        assert!(
            !banc.textes.iter().any(|t| t.starts_with('#')),
            "{:?}",
            banc.textes
        );

        banc.touche(Key::F);
        let b = barre(
            &banc.ctx,
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            Mode::Zone,
        );
        banc.passe(vec![Event::PointerMoved(b.consigne + Vec2::new(4.0, 0.0))]);
        assert_eq!(banc.touche(Key::C), Action::Rien);

        banc.passe(vec![Event::PointerGone]);
        assert_eq!(banc.touche(Key::C), Action::Rien);
        assert_eq!(banc.mode(), Mode::Zone);
    }

    #[test]
    fn echap_annule_dans_les_deux_modes() {
        let mut banc = Banc::new();
        assert_eq!(banc.touche(Key::Escape), Action::Annulee);
        banc.touche(Key::F);
        assert_eq!(banc.touche(Key::Escape), Action::Annulee);
    }
}
