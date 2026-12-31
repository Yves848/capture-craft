//! La vignette en carte (issue #39) : l'image de la capture, seule, et ses actions au survol.
//! Les vignettes s'empilent (issue #40) : chaque carte est une fenêtre à elle (`pile.rs`).
//!
//! Une zone lue (issue #35) a sa carte aussi, de la même allure : le texte copié à la place de
//! l'image, et au survol, *Copier* et l'autre façon de l'écrire — sur une ligne, ou ligne à
//! ligne.
//!
//! La fenêtre de la vignette a la taille de la carte : ses coins arrondis et son ombre sont
//! ceux du système — DWM sous Windows, le calque de la vue sous macOS (ADR 0030). egui ne
//! dessine que ce qui est dedans : l'image, le voile du survol, ses boutons, et le message.
//!
//! Un clic droit, n'importe où sur la carte, ouvre son menu (issue #60) : la pile le fait,
//! celui du système sous macOS et Windows, comme celui d'une épingle (ADR 0038).
//!
//! La carte d'une capture faite pour le presse-papiers seulement (issue #73, ADR 0053) a la
//! même allure. Déjà copiée, elle offre au survol *Annoter* et *Enregistrer* ; elle ne se
//! glisse ni ne s'épingle — rien d'elle n'est sur le disque —, et un fil, au bas de la
//! carte, dit le temps qu'il lui reste.

use eframe::egui;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Id, PointerButton, Rect, Response, Role,
    Sense, Stroke, TextFormat, TextureId, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::apparence;
use crate::icones::{self, Icone};
use crate::langue::tr;

/// L'image tient dans cette boîte, en points, sans être agrandie.
pub const BOITE: [f32; 2] = [280.0, 172.0];

/// La plus petite carte : de quoi poser ses boutons au survol. Une image plus
/// petite s'y centre, sur le fond de la fenêtre.
pub const MINIMUM: [f32; 2] = [208.0, 132.0];

/// Le rayon des coins de la carte sous macOS, en points. Sous Windows 11, DWM pose le sien.
#[cfg(target_os = "macos")]
pub const RAYON_MACOS: f64 = 12.0;

/// La carte d'une zone lue, en points : la boîte d'une image, un peu moins haute.
const LECTURE: [f32; 2] = [BOITE[0], 148.0];

/// La durée de l'entrée de la carte, en secondes.
pub const ENTREE: f32 = 0.24;

/// Une pilule du voile et l’écart entre les deux rangées.
const BOUTON: [f32; 2] = [116.0, 28.0];
const ENTRE_BOUTONS: f32 = 8.0;
/// Le bouton qui ferme, rond, dans le coin haut gauche ; celui qui épingle, de même taille,
/// dans le coin haut droit (issue #36).
pub const ROND: f32 = 22.0;
/// *Tout fermer*, à gauche du bouton qui épingle, quand d'autres cartes sont empilées.
const TOUT_FERMER: [f32; 2] = [92.0, 22.0];
/// L'écart entre *Tout fermer* et le bouton qui épingle.
const ENTRE_RONDS: f32 = 6.0;
const RETRAIT: f32 = 8.0;
/// La bande du bas, où se lisent le message et la légende.
const BANDE: f32 = 24.0;
/// L'épaisseur du fil de la minuterie, au bas de la carte du presse-papiers.
const FIL: f32 = 3.0;

/// Ce que porte la carte d'une image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sorte<'a> {
    /// Une capture rangée.
    Rangee,
    /// Une capture faite pour le presse-papiers seulement (issue #73), et ce qu'il lui reste
    /// de son délai, de 1 à 0 — `None` : elle n'a pas de délai, elle reste.
    Volante { reste: Option<f32> },
    /// Un enregistrement (issue #317), et sa durée : il se lit, il ne s'annote pas.
    Enregistrement { duree: &'a str },
}

/// La taille de la carte, et celle de l'image qu'elle porte, en points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimensions {
    pub carte: Vec2,
    pub image: Vec2,
}

/// Les dimensions de la carte d'une image de `largeur` × `hauteur` pixels : l'image réduite à
/// la boîte, jamais agrandie, et la carte jamais plus petite que [`MINIMUM`].
pub fn dimensions(largeur: u32, hauteur: u32) -> Dimensions {
    let (l, h) = (largeur.max(1) as f32, hauteur.max(1) as f32);
    let echelle = (BOITE[0] / l).min(BOITE[1] / h).min(1.0);
    let image = vec2((l * echelle).max(1.0), (h * echelle).max(1.0));
    Dimensions {
        carte: image.max(Vec2::from(MINIMUM)),
        image,
    }
}

/// Les dimensions de la carte d'une zone lue : toujours les mêmes, quel que soit le texte.
pub fn dimensions_de_la_lecture() -> Dimensions {
    let carte = Vec2::from(LECTURE);
    Dimensions {
        carte,
        image: carte,
    }
}

/// Ce que la carte demande, à cette passe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gestes {
    pub copier: bool,
    pub copier_et_fermer: bool,
    pub annoter: bool,
    pub fermer: bool,
    pub glisser: bool,
    /// Fermer toute la pile (issue #40).
    pub tout_fermer: bool,
    /// Copier le texte lu de l'autre façon : sur une ligne, ou ligne à ligne (issue #35).
    pub autre_variante: bool,
    /// Épingler l'image au-dessus de tout (issue #36).
    pub epingler: bool,
    /// Un clic droit sur la carte, sur l'image comme sur un bouton : son menu (issue #60).
    pub menu: bool,
    /// Ranger dans la bibliothèque la capture faite pour le presse-papiers (issue #73).
    pub ranger: bool,
    /// Lire l'enregistrement (issue #317).
    pub lire: bool,
}

/// Un clic droit dans la carte `zone`. Il se lit au pointeur, pas à une réponse d'egui : un
/// bouton du voile le prendrait pour lui, et le menu ne s'ouvrirait pas sur lui.
fn clic_droit(ui: &Ui, zone: Rect) -> bool {
    ui.rect_contains_pointer(zone)
        && ui
            .ctx()
            .input(|i| i.pointer.button_clicked(PointerButton::Secondary))
}

/// Ce que montre la carte d'une zone lue.
#[derive(Clone, Copy, Debug)]
pub enum Corps<'a> {
    EnCours,
    /// Le texte copié.
    Texte(&'a str),
    /// Pourquoi rien n'a été copié.
    Echec(&'a str),
}

/// Un message posé sur la carte, survolée ou non : une confirmation, ou un échec.
#[derive(Clone, Copy, Debug)]
pub struct Message<'a> {
    pub texte: &'a str,
    pub echec: bool,
}

/// Où se posent, dans la carte `carte`, les boutons du voile et celui qui ferme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    pub copier: Rect,
    pub copier_et_fermer: Rect,
    pub annoter: Rect,
    pub fermer: Rect,
    pub epingler: Rect,
    pub tout_fermer: Rect,
    /// La rangée de la bande du bas, sur toute la largeur.
    pub bande: Rect,
}

pub fn places(carte: Rect) -> Places {
    let haut = carte.center().y - BOUTON[1] - ENTRE_BOUTONS / 2.0;
    let largeur_copier = 66.0;
    let gauche = carte.center().x - (largeur_copier + ENTRE_BOUTONS + BOUTON[0]) / 2.0;
    let copier = Rect::from_min_size(pos2(gauche, haut), vec2(largeur_copier, BOUTON[1]));
    let copier_et_fermer = Rect::from_min_size(
        pos2(copier.right() + ENTRE_BOUTONS, haut),
        Vec2::from(BOUTON),
    );
    let epingler = Rect::from_min_size(
        pos2(carte.max.x - RETRAIT - ROND, carte.min.y + RETRAIT),
        Vec2::splat(ROND),
    );
    Places {
        copier,
        copier_et_fermer,
        annoter: Rect::from_min_size(
            pos2(
                carte.center().x - BOUTON[0] / 2.0,
                haut + BOUTON[1] + ENTRE_BOUTONS,
            ),
            Vec2::from(BOUTON),
        ),
        fermer: Rect::from_min_size(carte.min + vec2(RETRAIT, RETRAIT), Vec2::splat(ROND)),
        epingler,
        tout_fermer: Rect::from_min_size(
            pos2(
                epingler.min.x - ENTRE_RONDS - TOUT_FERMER[0],
                carte.min.y + RETRAIT,
            ),
            Vec2::from(TOUT_FERMER),
        ),
        bande: Rect::from_min_max(
            pos2(carte.min.x, carte.max.y - RETRAIT - BANDE),
            pos2(carte.max.x, carte.max.y - RETRAIT),
        ),
    }
}

/// La carte, dans toute la place de `ui`. `legende` se lit au survol, faute de message.
/// `cle` : ce qui la distingue des autres cartes de la pile — l'état d'egui est commun à
/// toutes les fenêtres. `pile` : d'autres cartes sont posées, et *Tout fermer* paraît au
/// survol. `sorte` : une capture rangée, ou faite pour le presse-papiers.
#[allow(clippy::too_many_arguments)]
pub fn carte(
    ui: &mut Ui,
    cle: u64,
    texture: TextureId,
    dimensions: Dimensions,
    message: Option<Message>,
    legende: &str,
    pile: bool,
    sorte: Sorte,
) -> Gestes {
    let ctx = ui.ctx().clone();
    let j = apparence::jetons();
    let zone = Rect::from_min_size(ui.max_rect().min, dimensions.carte);
    let peintre = ui.painter().clone();
    let id = Id::unique(("vignette-carte", cle));
    let volante = matches!(sorte, Sorte::Volante { .. });
    let enregistrement = matches!(sorte, Sorte::Enregistrement { .. });

    // La carte entière se glisse ; un double-clic l'annote. Les boutons, posés après, la
    // couvrent : ils prennent aussi les glissers, pour qu'aucun ne parte d'eux. Celle du
    // presse-papiers n'a pas de fichier à déposer : elle ne se glisse pas.
    let sens = if volante {
        Sense::click()
    } else {
        Sense::click_and_drag()
    };
    let fond = ui.interact(zone, id, sens);
    peintre.rect_filled(zone, CornerRadius::ZERO, j.chrome);
    let image = Rect::from_center_size(zone.center(), dimensions.image);
    egui::Image::new(egui::load::SizedTexture::new(texture, dimensions.image)).paint_at(ui, image);

    // Le pointeur parti, egui garde sa dernière position jusqu'à la passe d'après, qui peut ne
    // jamais venir : la carte quittée resterait voilée, ses boutons dessus.
    let survolee = ui.rect_contains_pointer(zone) && ctx.input(|i| i.pointer.has_pointer());
    let t = ctx.animate_bool_with_time(id.with("voile"), survolee, apparence::duree(0.12));
    // Le glisser ne part que du bouton principal : un clic droit un peu tremblé ouvre le
    // menu, il n'envoie pas la capture ailleurs.
    let mut gestes = Gestes {
        glisser: fond.drag_started_by(PointerButton::Primary),
        annoter: fond.double_clicked() && !enregistrement,
        lire: fond.double_clicked() && enregistrement,
        menu: clic_droit(ui, zone),
        ..Gestes::default()
    };
    if t > 0.0 {
        peintre.rect_filled(
            zone,
            CornerRadius::ZERO,
            Color32::from_black_alpha((115.0 * t) as u8),
        );
    }
    let places = places(zone);
    if survolee && volante {
        // Déjà copiée : Annoter prend la place du bouton de copie simple.
        gestes.annoter |= pilule(
            ui,
            id.with("annoter"),
            places.copier,
            tr().commun.annoter,
            tr().commun.annoter,
            t,
        )
        .clicked();
        gestes.ranger = pilule(
            ui,
            id.with("ranger"),
            places.annoter,
            tr().vignette.enregistrer,
            tr().vignette.ranger_dans_la_bibliotheque,
            t,
        )
        .clicked();
    } else if survolee {
        let copie = ctx.format_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND,
            egui::Key::C,
        ));
        let copier = format!("{} ({copie})", tr().commun.copier);
        gestes.copier = pilule(
            ui,
            id.with("copier"),
            places.copier,
            tr().commun.copier,
            &copier,
            t,
        )
        .clicked();
        let (nom, demande) = if enregistrement {
            (tr().enregistrement.lire, &mut gestes.lire)
        } else {
            (tr().commun.annoter, &mut gestes.annoter)
        };
        *demande |= pilule(ui, id.with("annoter"), places.annoter, nom, nom, t).clicked();
    }
    if survolee {
        gestes.copier_et_fermer = bouton_copier_et_fermer(ui, id, places.copier_et_fermer, t);
        let fermer = format!("{} ({})", tr().commun.fermer, tr().commun.touche_echap);
        gestes.fermer = rond(
            ui,
            id.with("fermer"),
            places.fermer,
            Icone::Fermer,
            &fermer,
            t,
        )
        .clicked();
        if !volante && !enregistrement {
            gestes.epingler = rond(
                ui,
                id.with("epingler"),
                places.epingler,
                Icone::Epingle,
                tr().epingle.epingler,
                t,
            )
            .clicked();
        }
        if pile {
            gestes.tout_fermer = pilule(
                ui,
                id.with("tout-fermer"),
                places.tout_fermer,
                tr().vignette.tout_fermer,
                tr().vignette.tout_fermer,
                t,
            )
            .clicked();
        }
    }
    if !volante && !gestes.glisser && fond.hovered() {
        ctx.set_cursor_icon(CursorIcon::Grab);
    }
    // Pas d'infobulle : dans une fenêtre de la taille de la carte, elle la couvrirait. Ce
    // qu'elle dirait est l'étiquette de la carte, pour qui lit l'écran autrement.
    let etiquette = if volante {
        tr().vignette.copiee_seulement
    } else if enregistrement {
        tr().enregistrement.glisse_le_fichier
    } else {
        tr().vignette.glisse_l_image
    };
    fond.widget_info(|| WidgetInfo::labeled(Role::Image, true, etiquette));

    match message {
        Some(m) => bandeau(ui, zone, m.texte, m.echec, 1.0),
        None if t > 0.0 => bandeau(ui, zone, legende, false, t),
        None => {}
    }
    if let Sorte::Volante { reste: Some(reste) } = sorte {
        fil(&peintre, zone, reste, j.accent);
    }
    if let Sorte::Enregistrement { duree } = sorte
        && message.is_none()
        && t < 1.0
    {
        plaque_de_la_duree(&peintre, zone, duree, 1.0 - t);
    }
    gestes
}

/// Ce qui dit, dans le coin bas gauche de `image`, qu'elle se lit, et combien de temps : sans
/// elle, rien ne distinguerait un enregistrement d'une capture.
pub fn plaque_de_la_duree(peintre: &egui::Painter, image: Rect, duree: &str, opacite: f32) {
    let blanc = Color32::WHITE.gamma_multiply(opacite);
    let texte = peintre.layout_no_wrap(duree.to_owned(), FontId::proportional(12.0), blanc);
    let taille = vec2(6.0 + 16.0 + 4.0 + texte.size().x + 8.0, 22.0);
    let coin = pos2(image.min.x + RETRAIT, image.max.y - RETRAIT - taille.y);
    let plaque = Rect::from_min_size(coin, taille);
    let fond = Color32::from_black_alpha((170.0 * opacite) as u8);
    peintre.rect_filled(plaque, CornerRadius::same(6), fond);
    let icone = Rect::from_min_size(coin + vec2(6.0, 3.0), Vec2::splat(16.0));
    icones::dessiner(peintre, icone, Icone::Lire, blanc, fond);
    let place = pos2(icone.max.x + 4.0, plaque.center().y - texte.size().y / 2.0);
    peintre.galley(place, texte, blanc);
}

/// Le fil de la minuterie, au ras du bas de la carte : sa longueur dit ce qu'il reste du
/// délai, `reste`, de 1 à 0. Il se vide vers la gauche, sur un rail sombre : sans lui, la
/// couleur d'accent se perd sur une capture de la même teinte — vu sur l'écran virtuel.
fn fil(peintre: &egui::Painter, carte: Rect, reste: f32, couleur: Color32) {
    let rail = Rect::from_min_max(pos2(carte.min.x, carte.max.y - FIL), carte.max);
    peintre.rect_filled(rail, CornerRadius::ZERO, Color32::from_black_alpha(150));
    let largeur = carte.width() * reste.clamp(0.0, 1.0);
    if largeur <= 0.0 {
        return;
    }
    let fil = Rect::from_min_size(rail.min, vec2(largeur, FIL));
    peintre.rect_filled(fil, CornerRadius::ZERO, couleur);
}

/// La carte d'une zone lue, dans toute la place de `ui` : le texte copié, ce qu'elle lit
/// encore, ou pourquoi elle n'a rien copié. Au survol, *Copier* et, s'il y a lieu,
/// `variante` — l'autre façon d'écrire le texte. Elle ne se glisse ni ne s'annote : il n'y a
/// pas d'image. `cle` et `pile` : comme [`carte`].
pub fn carte_de_lecture(
    ui: &mut Ui,
    cle: u64,
    corps: Corps,
    message: Option<Message>,
    legende: &str,
    variante: Option<&str>,
    pile: bool,
) -> Gestes {
    let ctx = ui.ctx().clone();
    let j = apparence::jetons();
    let zone = Rect::from_min_size(ui.max_rect().min, dimensions_de_la_lecture().carte);
    let peintre = ui.painter().clone();
    let id = Id::unique(("vignette-lecture", cle));
    let fond = ui.interact(zone, id, Sense::click());
    peintre.rect_filled(zone, CornerRadius::ZERO, j.fenetre);

    // Le texte, sous la rangée du bouton qui ferme et au-dessus de la bande du bas.
    let places = places(zone);
    let page = Rect::from_min_max(
        pos2(zone.min.x + 16.0, places.fermer.max.y + 6.0),
        pos2(zone.max.x - 16.0, places.bande.min.y - 4.0),
    );
    let taille = 13.0;
    match corps {
        Corps::EnCours => {
            let galee = peintre.layout_no_wrap(
                tr().lecture.en_cours.to_owned(),
                FontId::proportional(taille),
                j.texte_second,
            );
            let roue = 16.0;
            let largeur = roue + 8.0 + galee.size().x;
            let debut = pos2(zone.center().x - largeur / 2.0, zone.center().y);
            ui.put(
                Rect::from_center_size(pos2(debut.x + roue / 2.0, debut.y), Vec2::splat(roue)),
                egui::Spinner::new().size(roue).color(j.texte_second),
            );
            peintre.galley(
                pos2(debut.x + roue + 8.0, debut.y - galee.size().y / 2.0),
                galee,
                j.texte_second,
            );
        }
        Corps::Texte(texte) | Corps::Echec(texte) => {
            let echec = matches!(corps, Corps::Echec(_));
            let icone = if echec { 16.0 } else { 0.0 };
            let ecart = if echec { 8.0 } else { 0.0 };
            let rangee = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(taille)));
            let mut tache = LayoutJob::single_section(
                texte.to_owned(),
                TextFormat::simple(FontId::proportional(taille), j.texte),
            );
            tache.wrap = TextWrapping {
                max_width: (page.width() - icone - ecart).max(10.0),
                max_rows: ((page.height() / rangee).floor() as usize).max(1),
                break_anywhere: false,
                overflow_character: Some('…'),
            };
            let galee = peintre.layout_job(tache);
            if echec {
                let carre = Rect::from_min_size(page.min, Vec2::splat(icone));
                icones::dessiner(&peintre, carre, Icone::Alerte, j.erreur, j.fenetre);
            }
            peintre.galley(pos2(page.min.x + icone + ecart, page.min.y), galee, j.texte);
        }
    }

    let survolee = ui.rect_contains_pointer(zone) && ctx.input(|i| i.pointer.has_pointer());
    let t = ctx.animate_bool_with_time(id.with("voile"), survolee, apparence::duree(0.12));
    let mut gestes = Gestes {
        menu: clic_droit(ui, zone),
        ..Gestes::default()
    };
    if t > 0.0 {
        peintre.rect_filled(
            zone,
            CornerRadius::ZERO,
            Color32::from_black_alpha((115.0 * t) as u8),
        );
    }
    if survolee {
        if let Corps::Texte(_) = corps {
            let copie = ctx.format_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::C,
            ));
            let copier = format!("{} ({copie})", tr().commun.copier);
            gestes.copier = pilule(
                ui,
                id.with("copier"),
                places.copier,
                tr().commun.copier,
                &copier,
                t,
            )
            .clicked();
            gestes.copier_et_fermer = bouton_copier_et_fermer(ui, id, places.copier_et_fermer, t);
            if let Some(variante) = variante {
                gestes.autre_variante = pilule(
                    ui,
                    id.with("variante"),
                    places.annoter,
                    variante,
                    variante,
                    t,
                )
                .clicked();
            }
        }
        let fermer = format!("{} ({})", tr().commun.fermer, tr().commun.touche_echap);
        gestes.fermer = rond(
            ui,
            id.with("fermer"),
            places.fermer,
            Icone::Fermer,
            &fermer,
            t,
        )
        .clicked();
        if pile {
            gestes.tout_fermer = pilule(
                ui,
                id.with("tout-fermer"),
                places.tout_fermer,
                tr().vignette.tout_fermer,
                tr().vignette.tout_fermer,
                t,
            )
            .clicked();
        }
    }
    let lu = match corps {
        Corps::EnCours => tr().lecture.en_cours.to_owned(),
        Corps::Texte(texte) => crate::textes::deux_points(tr().lecture.texte_lu, texte),
        Corps::Echec(raison) => raison.to_owned(),
    };
    fond.widget_info(|| WidgetInfo::labeled(Role::Label, true, &lu));

    match message {
        Some(m) => bandeau(ui, zone, m.texte, m.echec, 1.0),
        None if t > 0.0 && !legende.is_empty() => bandeau(ui, zone, legende, false, t),
        None => {}
    }
    gestes
}

fn bouton_copier_et_fermer(ui: &mut Ui, id: Id, place: Rect, t: f32) -> bool {
    let libelle = tr().commun.copier_et_fermer;
    pilule(ui, id.with("copier-et-fermer"), place, libelle, libelle, t).clicked()
}

/// Un bouton du voile : une pilule claire, son texte en blanc. `etiquette` : ce qu'il dit à
/// qui lit l'écran autrement, raccourci compris.
fn pilule(ui: &mut Ui, id: Id, place: Rect, texte: &str, etiquette: &str, t: f32) -> Response {
    let reponse = ui.interact(place, id, Sense::click_and_drag());
    let fond = if reponse.is_pointer_button_down_on() {
        46.0
    } else if reponse.hovered() {
        72.0
    } else {
        52.0
    };
    let peintre = ui.painter();
    peintre.rect(
        place,
        CornerRadius::same((place.height() / 2.0) as u8),
        Color32::from_white_alpha((fond * t) as u8),
        Stroke::new(1.0, Color32::from_white_alpha((60.0 * t) as u8)),
        egui::StrokeKind::Inside,
    );
    peintre.text(
        place.center(),
        Align2::CENTER_CENTER,
        texte,
        FontId::proportional(13.0),
        Color32::from_white_alpha((255.0 * t) as u8),
    );
    if reponse.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, true, etiquette));
    reponse
}

/// Un bouton rond, sombre, son icône en blanc : celui qui ferme, celui qui épingle. `nom` :
/// ce qu'il dit à qui lit l'écran autrement.
pub(crate) fn rond(ui: &mut Ui, id: Id, place: Rect, icone: Icone, nom: &str, t: f32) -> Response {
    let reponse = ui.interact(place, id, Sense::click_and_drag());
    let opacite = if reponse.hovered() { 200.0 } else { 150.0 };
    let peintre = ui.painter();
    let fond = Color32::from_black_alpha((opacite * t) as u8);
    peintre.circle(
        place.center(),
        place.width() / 2.0,
        fond,
        Stroke::new(1.0, Color32::from_white_alpha((70.0 * t) as u8)),
    );
    icones::dessiner(
        peintre,
        Rect::from_center_size(place.center(), Vec2::splat(14.0)),
        icone,
        Color32::from_white_alpha((255.0 * t) as u8),
        fond,
    );
    if reponse.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    reponse.widget_info(|| WidgetInfo::labeled(Role::Button, true, nom));
    reponse
}

/// Une ligne de texte sur une bande sombre, en bas de la carte : un message, ou la légende
/// au survol. Un échec porte l'icône d'alerte. L'épingle s'en sert aussi.
pub(crate) fn bandeau(ui: &Ui, carte: Rect, texte: &str, echec: bool, t: f32) {
    let j = apparence::jetons();
    let peintre = ui.painter();
    let icone = if echec { 14.0 } else { 0.0 };
    let largeur_max = carte.width() - 2.0 * RETRAIT - 20.0 - if echec { icone + 6.0 } else { 0.0 };
    let mut tache = LayoutJob::single_section(
        texte.to_owned(),
        TextFormat::simple(
            FontId::proportional(12.0),
            Color32::from_white_alpha((255.0 * t) as u8),
        ),
    );
    tache.wrap = TextWrapping {
        max_width: largeur_max.max(10.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galee = peintre.layout_job(tache);
    let largeur = galee.size().x + 20.0 + if echec { icone + 6.0 } else { 0.0 };
    let rangee = places(carte).bande;
    let bande = Rect::from_center_size(rangee.center(), vec2(largeur, rangee.height()));
    peintre.rect_filled(
        bande,
        CornerRadius::same(12),
        Color32::from_black_alpha((175.0 * t) as u8),
    );
    let mut x = bande.min.x + 10.0;
    if echec {
        let carre =
            Rect::from_min_size(pos2(x, bande.center().y - icone / 2.0), Vec2::splat(icone));
        icones::dessiner(peintre, carre, Icone::Alerte, j.erreur, Color32::BLACK);
        x += icone + 6.0;
    }
    peintre.galley(
        pos2(x, bande.center().y - galee.size().y / 2.0),
        galee,
        Color32::WHITE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    /// Une image n'est jamais agrandie, et la carte garde toujours la place de ses boutons :
    /// une capture minuscule, ou très étirée, ne fait pas une carte où ils débordent.
    #[test]
    fn la_carte_garde_la_place_de_ses_boutons() {
        for (l, h) in [
            (1, 1),
            (24, 24),
            (2000, 30),
            (30, 2000),
            (1440, 900),
            (280, 172),
        ] {
            let d = dimensions(l, h);
            assert!(
                d.image.x <= l as f32 && d.image.y <= h as f32,
                "{l}×{h} agrandie"
            );
            assert!(d.image.x <= BOITE[0] + 0.01 && d.image.y <= BOITE[1] + 0.01);
            assert!(d.carte.x >= d.image.x && d.carte.y >= d.image.y);
            let carte = Rect::from_min_size(egui::Pos2::ZERO, d.carte);
            let p = places(carte);
            let zones = [
                p.copier,
                p.copier_et_fermer,
                p.annoter,
                p.fermer,
                p.epingler,
                p.tout_fermer,
                p.bande,
            ];
            for (i, zone) in zones.iter().enumerate() {
                assert!(
                    carte.contains_rect(*zone),
                    "{l}×{h} : {zone:?} hors de {carte:?}"
                );
                for autre in &zones[..i] {
                    assert!(
                        !zone.intersects(*autre),
                        "{l}×{h} : {zone:?} couvre {autre:?}"
                    );
                }
            }
        }
        // Une capture d'écran ordinaire remplit sa carte : pas de bande autour.
        let d = dimensions(1440, 900);
        assert_eq!(d.carte, d.image);
    }

    /// Une passe de la carte, avec ce message : ses gestes, et les textes qu'elle a écrits.
    fn passe_avec(
        ctx: &egui::Context,
        evenements: Vec<Event>,
        message: Option<Message>,
        pile: bool,
    ) -> (Gestes, Vec<String>) {
        let (gestes, textes, _) = passe_de(ctx, evenements, message, pile, Sorte::Rangee);
        (gestes, textes)
    }

    /// Une passe de la carte de cette sorte : ses gestes, ses textes, et les rectangles
    /// pleins qu'elle a peints.
    fn passe_de(
        ctx: &egui::Context,
        evenements: Vec<Event>,
        message: Option<Message>,
        pile: bool,
        sorte: Sorte,
    ) -> (Gestes, Vec<String>, Vec<(Rect, Color32)>) {
        let d = dimensions(1440, 900);
        let entree = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, d.carte)),
            events: evenements,
            ..Default::default()
        };
        let mut gestes = Gestes::default();
        let mut sortie = ctx.run_ui(entree, |ui| {
            gestes = carte(
                ui,
                7,
                TextureId::Managed(0),
                d,
                message,
                "1440 × 900",
                pile,
                sorte,
            );
        });
        sortie.textures_delta.clear();
        let textes = sortie
            .shapes
            .iter()
            .filter_map(|forme| match &forme.shape {
                egui::Shape::Text(texte) => Some(texte.galley.job.text.clone()),
                _ => None,
            })
            .collect();
        let pleins = sortie
            .shapes
            .iter()
            .filter_map(|forme| match &forme.shape {
                egui::Shape::Rect(r) => Some((r.rect, r.fill)),
                _ => None,
            })
            .collect();
        (gestes, textes, pleins)
    }

    /// L'état d'egui — l'animation du voile — est commun à toutes les fenêtres : la carte
    /// survolée ne voile pas les autres de la pile, ni n'y fait lire sa légende.
    #[test]
    fn le_survol_d_une_carte_ne_voile_pas_les_autres() {
        let ctx = egui::Context::default();
        let d = dimensions(1440, 900);
        let passe_de = |cle: u64, evenements: Vec<Event>| -> Vec<String> {
            let entree = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, d.carte)),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                carte(
                    ui,
                    cle,
                    TextureId::Managed(0),
                    d,
                    None,
                    "1440 × 900",
                    true,
                    Sorte::Rangee,
                );
            });
            sortie.textures_delta.clear();
            sortie
                .shapes
                .iter()
                .filter_map(|forme| match &forme.shape {
                    egui::Shape::Text(texte) => Some(texte.galley.job.text.clone()),
                    _ => None,
                })
                .collect()
        };
        for _ in 0..3 {
            passe_de(1, vec![bouger(pos2(60.0, 60.0))]);
        }
        assert!(passe_de(1, vec![]).iter().any(|t| t == "1440 × 900"));
        let autre = passe_de(2, vec![Event::PointerGone]);
        assert!(autre.is_empty(), "la carte voisine est voilée : {autre:?}");
    }

    /// Un échec se lit sur la carte sans la survoler : sinon, une copie ratée passerait pour
    /// réussie à qui ne passe pas la souris dessus. La légende, elle, n'est qu'au survol.
    #[test]
    fn un_echec_se_lit_sans_survoler_la_carte() {
        let ctx = egui::Context::default();
        let echec = Message {
            texte: "Copie impossible : presse-papiers occupé",
            echec: true,
        };
        for _ in 0..2 {
            let (_, textes) = passe_avec(&ctx, vec![], Some(echec), true);
            assert!(
                textes.iter().any(|t| t == echec.texte),
                "l'échec n'est pas écrit : {textes:?}"
            );
            assert!(!textes.iter().any(|t| t == "1440 × 900"), "{textes:?}");
        }
        // Sans message ni survol, rien n'est écrit sur l'image.
        let ctx = egui::Context::default();
        let (_, textes) = passe_avec(&ctx, vec![], None, true);
        assert!(textes.is_empty(), "{textes:?}");
    }

    fn bouger(p: egui::Pos2) -> Event {
        Event::PointerMoved(p)
    }

    fn bouton_de(p: egui::Pos2, presse: bool, button: PointerButton) -> Event {
        Event::PointerButton {
            pos: p,
            button,
            pressed: presse,
            modifiers: Modifiers::NONE,
        }
    }

    /// Ce que fait un geste de `de` à `vers`, bouton enfoncé en `de`, relâché en `vers`, sur
    /// une carte posée sur d'autres.
    fn geste(de: egui::Pos2, vers: egui::Pos2) -> Gestes {
        geste_sur(de, vers, true)
    }

    fn geste_sur(de: egui::Pos2, vers: egui::Pos2, pile: bool) -> Gestes {
        geste_du(de, vers, pile, PointerButton::Primary)
    }

    /// Le même geste, de ce bouton de la souris.
    fn geste_du(de: egui::Pos2, vers: egui::Pos2, pile: bool, button: PointerButton) -> Gestes {
        geste_de(de, vers, pile, button, Sorte::Rangee)
    }

    /// Le même geste, sur une carte de cette sorte.
    fn geste_de(
        de: egui::Pos2,
        vers: egui::Pos2,
        pile: bool,
        button: PointerButton,
        sorte: Sorte,
    ) -> Gestes {
        // Une passe de la carte, avec ces événements, posée sur d'autres si `pile`.
        let passe = |ctx: &egui::Context, evenements: Vec<Event>, pile: bool| {
            passe_de(ctx, evenements, None, pile, sorte).0
        };
        let ctx = egui::Context::default();
        let mut tout = Gestes::default();
        let mut cumuler = |g: Gestes| {
            tout.copier |= g.copier;
            tout.copier_et_fermer |= g.copier_et_fermer;
            tout.annoter |= g.annoter;
            tout.fermer |= g.fermer;
            tout.glisser |= g.glisser;
            tout.tout_fermer |= g.tout_fermer;
            tout.epingler |= g.epingler;
            tout.autre_variante |= g.autre_variante;
            tout.menu |= g.menu;
            tout.ranger |= g.ranger;
        };
        // Le survol d'abord : les boutons ne paraissent qu'avec lui.
        cumuler(passe(&ctx, vec![bouger(de)], pile));
        cumuler(passe(&ctx, vec![bouger(de)], pile));
        cumuler(passe(&ctx, vec![bouton_de(de, true, button)], pile));
        let pas = (vers - de) / 4.0;
        for i in 1..=4 {
            cumuler(passe(&ctx, vec![bouger(de + pas * i as f32)], pile));
        }
        cumuler(passe(&ctx, vec![bouton_de(vers, false, button)], pile));
        cumuler(passe(&ctx, vec![], pile));
        tout
    }

    /// Un clic sur un bouton du voile fait son geste, et lui seul ; un glisser parti de la
    /// carte la glisse ; un glisser parti d'un bouton ne glisse rien — sans quoi viser
    /// « Copier » d'une main mal assurée enverrait la capture ailleurs.
    #[test]
    fn les_boutons_du_voile_ne_lancent_pas_de_glisser() {
        let carte = Rect::from_min_size(egui::Pos2::ZERO, dimensions(1440, 900).carte);
        let p = places(carte);

        let copier = geste(p.copier.center(), p.copier.center());
        assert_eq!(
            copier,
            Gestes {
                copier: true,
                ..Gestes::default()
            }
        );
        assert_eq!(
            geste(p.copier_et_fermer.center(), p.copier_et_fermer.center()),
            Gestes {
                copier_et_fermer: true,
                ..Gestes::default()
            }
        );
        let annoter = geste(p.annoter.center(), p.annoter.center());
        assert_eq!(
            annoter,
            Gestes {
                annoter: true,
                ..Gestes::default()
            }
        );
        let fermer = geste(p.fermer.center(), p.fermer.center());
        assert_eq!(
            fermer,
            Gestes {
                fermer: true,
                ..Gestes::default()
            }
        );

        let depuis_la_carte = geste(
            pos2(30.0, carte.max.y - 30.0),
            pos2(90.0, carte.max.y - 10.0),
        );
        assert_eq!(
            depuis_la_carte,
            Gestes {
                glisser: true,
                ..Gestes::default()
            }
        );

        let epingler = geste(p.epingler.center(), p.epingler.center());
        assert_eq!(
            epingler,
            Gestes {
                epingler: true,
                ..Gestes::default()
            }
        );

        let tout_fermer = geste(p.tout_fermer.center(), p.tout_fermer.center());
        assert_eq!(
            tout_fermer,
            Gestes {
                tout_fermer: true,
                ..Gestes::default()
            }
        );
        // Seule sur l'écran, la carte n'a pas de « Tout fermer » : son coin se glisse.
        assert_eq!(
            geste_sur(p.tout_fermer.center(), p.tout_fermer.center(), false),
            Gestes::default()
        );

        for depart in [
            p.copier.center(),
            p.copier_et_fermer.center(),
            p.annoter.center(),
            p.fermer.center(),
            p.epingler.center(),
            p.tout_fermer.center(),
        ] {
            let g = geste(depart, depart + vec2(60.0, 40.0));
            assert_eq!(
                g,
                Gestes::default(),
                "un glisser parti de {depart:?} : {g:?}"
            );
        }
    }

    /// Un clic droit sur la carte, sur l'image comme sur un bouton du voile, demande son menu
    /// (issue #60), et rien d'autre. Un glisser du bouton droit ne glisse pas la capture :
    /// un clic droit tremblé ouvrirait sinon un glisser-déposer au lieu du menu.
    #[test]
    fn un_clic_droit_demande_le_menu_et_rien_d_autre() {
        let carte = Rect::from_min_size(egui::Pos2::ZERO, dimensions(1440, 900).carte);
        let p = places(carte);
        let menu = Gestes {
            menu: true,
            ..Gestes::default()
        };
        let image = pos2(30.0, carte.max.y - 30.0);
        for ici in [
            image,
            p.copier.center(),
            p.copier_et_fermer.center(),
            p.annoter.center(),
            p.fermer.center(),
        ] {
            assert_eq!(
                geste_du(ici, ici, true, PointerButton::Secondary),
                menu,
                "clic droit en {ici:?}"
            );
        }
        assert_eq!(
            geste_du(
                image,
                pos2(90.0, carte.max.y - 10.0),
                true,
                PointerButton::Secondary
            ),
            Gestes::default(),
            "un glisser du bouton droit"
        );
        // Le bouton principal n'ouvre pas le menu.
        assert_eq!(geste(image, image), Gestes::default());
    }

    // --- La carte du presse-papiers (issue #73, ADR 0053) --------------------------------

    const VOLANTE: Sorte = Sorte::Volante { reste: Some(1.0) };

    /// Déjà copiée, la carte du presse-papiers offre *Annoter* en haut, *Enregistrer* en bas ;
    /// ni *Copier*, ni l'épingle. Un double-clic l'annote, comme une autre.
    #[test]
    fn la_carte_du_presse_papiers_s_annote_ou_se_range() {
        let carte = Rect::from_min_size(egui::Pos2::ZERO, dimensions(1440, 900).carte);
        let p = places(carte);
        let clic = |ici| geste_de(ici, ici, true, PointerButton::Primary, VOLANTE);
        assert_eq!(
            clic(p.copier.center()),
            Gestes {
                annoter: true,
                ..Gestes::default()
            }
        );
        assert_eq!(
            clic(p.annoter.center()),
            Gestes {
                ranger: true,
                ..Gestes::default()
            }
        );
        assert_eq!(
            clic(p.copier_et_fermer.center()),
            Gestes {
                copier_et_fermer: true,
                ..Gestes::default()
            }
        );
        assert_eq!(
            clic(p.epingler.center()),
            Gestes::default(),
            "elle ne s'épingle pas"
        );
        assert_eq!(
            clic(p.fermer.center()),
            Gestes {
                fermer: true,
                ..Gestes::default()
            }
        );
    }

    /// Rien d'elle n'est sur le disque : la carte du presse-papiers ne se glisse pas.
    #[test]
    fn la_carte_du_presse_papiers_ne_se_glisse_pas() {
        let carte = Rect::from_min_size(egui::Pos2::ZERO, dimensions(1440, 900).carte);
        let image = pos2(30.0, carte.max.y - 30.0);
        let vers = pos2(200.0, carte.max.y - 10.0);
        assert!(geste(image, vers).glisser, "la carte rangée se glisse");
        assert!(!geste_de(image, vers, true, PointerButton::Primary, VOLANTE).glisser);
    }

    /// Le fil de la minuterie dit ce qu'il reste du délai : la moitié de la largeur à mi-temps,
    /// collé au bas de la carte ; sans délai, pas de fil.
    #[test]
    fn le_fil_dit_le_temps_qui_reste() {
        let d = dimensions(1440, 900);
        let fils = |sorte| {
            let ctx = egui::Context::default();
            let (_, _, pleins) = passe_de(&ctx, vec![], None, true, sorte);
            let accent = apparence::jetons().accent;
            pleins
                .into_iter()
                .filter(|(r, couleur)| *couleur == accent && r.height() == FIL)
                .map(|(r, _)| r)
                .collect::<Vec<_>>()
        };
        let moitie = fils(Sorte::Volante { reste: Some(0.5) });
        assert_eq!(moitie.len(), 1, "{moitie:?}");
        assert_eq!(moitie[0].width(), d.carte.x / 2.0);
        assert_eq!(moitie[0].max.y, d.carte.y);
        assert!(fils(Sorte::Volante { reste: None }).is_empty());
        assert!(fils(Sorte::Rangee).is_empty());
    }
}
