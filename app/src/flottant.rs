//! Les contrôles flottants (issue #83, ADR 0058) : ceux qu'on a sous la main pendant qu'on
//! capture et qu'on annote — la barre de l'éditeur, son état, la barre de la sélection. Ils
//! se posent sur la toile ou sur l'écran figé, sans bande derrière : chaque bouton a son
//! fond et son bord, et se lit seul.
//!
//! La forme est la même sous les trois systèmes. Les teintes, elles, viennent toujours du
//! système : ce sont des mélanges de son encre et de son chrome, et son accent. Rien ici ne
//! nomme une couleur à lui.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, UiStackInfo, Vec2, WidgetInfo,
};

use crate::apparence::{self, Jetons, melange};
use crate::composants;
use crate::icones::{self, Icone};

/// Le côté d'un bouton d'icône.
pub const COTE: f32 = 34.0;
/// Le côté de son icône.
const ICONE: f32 = 18.0;
pub const ARRONDI: u8 = 8;
/// Entre deux boutons d'un même groupe.
pub const ECART: f32 = 3.0;
/// Entre deux groupes, leur filet au milieu.
pub const ENTRE_GROUPES: f32 = 13.0;
/// Ce qu'un menu ajoute à un bouton : son chevron.
const CHEVRON: f32 = 10.0;
/// Ce que la barre et l'état laissent entre eux et les bords de la fenêtre.
pub const MARGE: f32 = 12.0;
/// La rangée de la barre de l'éditeur, air compris.
pub const HAUTEUR_OUTILS: f32 = 56.0;
/// La pastille de l'état, et la rangée où elle se tient.
pub const HAUTEUR_PASTILLE: f32 = 30.0;
pub const HAUTEUR_ETAT: f32 = 46.0;
pub const ARRONDI_PASTILLE: u8 = 10;
/// Le côté d'une poignée, et l'écart entre son centre et le bord qu'elle tire.
pub const POIGNEE: f32 = 12.0;
pub const RETRAIT_DE_LA_POIGNEE: f32 = 7.0;

// --- Les teintes ---------------------------------------------------------------------------

/// Où en est un bouton.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Etat {
    /// L'outil en main, le mode en cours.
    pub choisi: bool,
    pub eteint: bool,
    /// L'avancement du survol et de l'enfoncement, de 0 à 1.
    pub survol: f32,
    pub presse: f32,
}

/// Les trois couleurs d'un bouton.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teinte {
    pub fond: Color32,
    pub bord: Color32,
    pub encre: Color32,
}

/// Un bouton : le chrome du système, voilé de son encre — un rien au repos, davantage
/// survolé, franchement choisi —, et un bord de la même encre. L'outil en main se reconnaît
/// à son bord plein autant qu'à son fond : il se voit aussi sans distinguer les gris.
pub fn teinte(j: &Jetons, e: Etat) -> Teinte {
    let encre_a = |t: f32| melange(j.chrome, j.texte, t);
    if e.eteint {
        return Teinte {
            fond: encre_a(0.02),
            bord: encre_a(0.16),
            encre: j.texte_eteint,
        };
    }
    let (fond, bord) = if e.choisi {
        (0.18 + 0.04 * e.survol + 0.04 * e.presse, 1.0)
    } else {
        (
            0.04 + 0.05 * e.survol + 0.07 * e.presse,
            0.36 + 0.24 * e.survol,
        )
    };
    Teinte {
        fond: encre_a(fond),
        bord: encre_a(bord),
        encre: j.texte,
    }
}

/// L'action principale, pleine de l'accent : une seule par barre.
pub fn teinte_principale(j: &Jetons, e: Etat) -> Teinte {
    if e.eteint {
        return teinte(j, e);
    }
    let fond = j
        .accent
        .lerp_to_gamma(j.accent_survol, e.survol)
        .lerp_to_gamma(j.accent_presse, e.presse);
    Teinte {
        fond,
        bord: fond,
        encre: j.sur_accent,
    }
}

// --- La matière, sur l'écran figé (ADR 0060) ------------------------------------------------

/// Ce qu'un contrôle posé sur l'écran figé cache de ce qu'il couvre.
const OPACITE_SUR_L_ECRAN: f32 = 0.78;
/// Ce que porte le contenu de [`sur_l_ecran`], et que cherchent les contrôles.
const SUR_L_ECRAN: &str = "controles-sur-l-ecran";

impl Teinte {
    /// Posé sur l'écran figé, un contrôle laisse voir ce qu'il couvre. Son bord et son encre
    /// restent pleins, et l'action principale aussi : elle ne passe pas par ici.
    pub fn sur_l_ecran(self) -> Teinte {
        Teinte {
            fond: self.fond.gamma_multiply(OPACITE_SUR_L_ECRAN),
            ..self
        }
    }
}

/// Montre `contenu`, dont les contrôles flottants sont posés sur l'écran figé : translucides.
/// Les menus qu'ils ouvrent restent pleins — on y lit des listes.
pub fn sur_l_ecran<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let marque = UiStackInfo::default().with_tag(SUR_L_ECRAN);
    ui.scope_builder(UiBuilder::new().ui_stack_info(marque), contenu)
        .inner
}

/// La teinte d'un contrôle de `ui` : pleine sur la toile de l'éditeur, translucide sur
/// l'écran figé.
fn teinte_dans(ui: &Ui, j: &Jetons, e: Etat) -> Teinte {
    let t = teinte(j, e);
    if ui.stack().iter().any(|n| n.tags().contains(SUR_L_ECRAN)) {
        t.sur_l_ecran()
    } else {
        t
    }
}

// --- Les formes ----------------------------------------------------------------------------

/// Le fond et le bord d'un contrôle.
pub fn poser(peintre: &Painter, cadre: Rect, rayon: u8, t: &Teinte) {
    peintre.rect(
        cadre,
        CornerRadius::same(rayon),
        t.fond,
        Stroke::new(1.0, t.bord),
        StrokeKind::Inside,
    );
}

/// Le fond d'une pastille de texte : le chrome, bordé de l'accent.
pub fn pastille(j: &Jetons) -> Teinte {
    Teinte {
        fond: j.chrome,
        bord: j.accent,
        encre: j.texte,
    }
}

pub fn poser_la_pastille(peintre: &Painter, cadre: Rect, j: &Jetons) {
    poser(peintre, cadre, ARRONDI_PASTILLE, &pastille(j));
}

/// Un pointillé de l'accent au-dehors de `zone`, sans en couvrir un pixel : il cerne ce qui
/// sera copié. Un filet sombre dessous, si `sur_une_image` : l'accent s'y perdrait sur une
/// image de sa couleur.
pub fn cerner(peintre: &Painter, zone: Rect, accent: Color32, sur_une_image: bool) {
    let r = zone.expand(1.0);
    if sur_une_image {
        peintre.rect_stroke(
            zone,
            0.0,
            Stroke::new(2.0, Color32::from_black_alpha(120)),
            StrokeKind::Outside,
        );
    }
    let trait_ = Stroke::new(1.0, accent);
    for cote in [
        [r.left_top(), r.right_top()],
        [r.right_top(), r.right_bottom()],
        [r.left_bottom(), r.right_bottom()],
        [r.left_top(), r.left_bottom()],
    ] {
        peintre.extend(Shape::dashed_line(&cote, trait_, 4.0, 3.0));
    }
}

/// Une poignée : un carré blanc bordé de l'accent, lisible sur toute image.
pub fn poignee(peintre: &Painter, centre: Pos2, cote: f32, accent: Color32) {
    peintre.rect(
        Rect::from_center_size(centre, Vec2::splat(cote)),
        CornerRadius::same(3),
        Color32::WHITE,
        Stroke::new(2.0, accent),
        StrokeKind::Inside,
    );
}

/// Une poignée d'une zone : le côté qu'elle tire sur chaque axe, -1 le gauche ou le haut, 1
/// le droit ou le bas, 0 aucun — ce qu'attend [`crate::capture::geometrie::etirer`].
pub type Prise = [i8; 2];

/// Les huit poignées d'une zone, hors d'elle pour ne pas couvrir ce qu'elle montre ; les
/// coins seuls si son rapport est imposé. Sur un petit côté, celle du milieu couvrirait
/// celles des coins : elle n'y est pas.
pub fn poignees(zone: Rect, coins_seuls: bool) -> Vec<(Pos2, Prise)> {
    let dehors = zone.expand(RETRAIT_DE_LA_POIGNEE);
    let mut toutes = Vec::with_capacity(8);
    for v in [-1i8, 0, 1] {
        for h in [-1i8, 0, 1] {
            if (h, v) == (0, 0) || (coins_seuls && (h == 0 || v == 0)) {
                continue;
            }
            let trop_court = |cote: f32| cote < 2.0 * POIGNEE;
            if (h == 0 && trop_court(zone.width())) || (v == 0 && trop_court(zone.height())) {
                continue;
            }
            let p = dehors.center() + Vec2::new(f32::from(h), f32::from(v)) * dehors.size() / 2.0;
            toutes.push((p, [h, v]));
        }
    }
    toutes
}

/// Les huit poignées d'une zone, ramenées dans `ecran` quand elle en touche le bord : hors de
/// l'écran, on ne les attraperait pas.
pub fn poignees_dans(zone: Rect, ecran: Rect) -> Vec<(Pos2, Prise)> {
    ramener(poignees(zone, false), ecran)
}

pub fn ramener(mut poignees: Vec<(Pos2, Prise)>, ecran: Rect) -> Vec<(Pos2, Prise)> {
    let dedans = ecran.shrink(POIGNEE / 2.0 + 1.0);
    for (centre, _) in &mut poignees {
        *centre = dedans.clamp(*centre);
    }
    poignees
}

/// Celle de `poignees` qui est sous `p`, une marge autour d'elle : elle se vise sans
/// précision.
pub fn prise_sous(p: Pos2, poignees: &[(Pos2, Prise)]) -> Option<Prise> {
    let portee = POIGNEE / 2.0 + 3.0;
    poignees
        .iter()
        .filter(|(c, _)| (p.x - c.x).abs() <= portee && (p.y - c.y).abs() <= portee)
        .min_by(|a, b| a.0.distance_sq(p).total_cmp(&b.0.distance_sq(p)))
        .map(|&(_, prise)| prise)
}

pub fn curseur_de_la_prise(prise: Prise) -> CursorIcon {
    match prise {
        [0, _] => CursorIcon::ResizeVertical,
        [_, 0] => CursorIcon::ResizeHorizontal,
        [h, v] if h == v => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// Le filet entre deux groupes, à l'abscisse `x`, plus court que les boutons qu'il sépare.
pub fn filet(peintre: &Painter, x: f32, y: egui::Rangef, j: &Jetons) {
    peintre.vline(
        x,
        egui::Rangef::new(y.min + 6.0, y.max - 6.0),
        Stroke::new(1.0, melange(j.toile, j.texte, 0.22)),
    );
}

/// Un chevron de menu, la pointe en bas.
pub fn chevron(peintre: &Painter, centre: Pos2, couleur: Color32) {
    peintre.line(
        vec![
            centre + Vec2::new(-3.0, -1.5),
            centre + Vec2::new(0.0, 1.5),
            centre + Vec2::new(3.0, -1.5),
        ],
        Stroke::new(1.4, couleur),
    );
}

// --- Les contrôles d'egui ----------------------------------------------------------------------

/// Un bouton d'icône.
pub struct Bouton<'a> {
    pub icone: Icone,
    /// Son nom pour l'accessibilité.
    pub nom: &'a str,
    /// Sa bulle ; à défaut, son nom.
    pub detail: Option<&'a str>,
    pub raccourci: Option<&'a str>,
    pub choisi: bool,
    pub permis: bool,
    /// Plein de l'accent.
    pub principal: bool,
    /// La clé de la confirmation qu'il montre ([`composants::cle`]).
    pub cle: Option<Id>,
}

impl<'a> Bouton<'a> {
    pub fn new(icone: Icone, nom: &'a str) -> Bouton<'a> {
        Bouton {
            icone,
            nom,
            detail: None,
            raccourci: None,
            choisi: false,
            permis: true,
            principal: false,
            cle: None,
        }
    }

    pub fn montrer(self, ui: &mut Ui) -> Response {
        let j = apparence::jetons(ui.ctx());
        let sens = if self.permis {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(COTE), sens);
        reponse
            .widget_info(|| WidgetInfo::selected(Role::Button, self.permis, self.choisi, self.nom));
        if !ui.is_rect_visible(cadre) {
            return reponse;
        }
        let etat = Etat {
            choisi: self.choisi,
            eteint: !self.permis,
            survol: composants::survol(ui, &reponse, self.permis),
            presse: composants::enfoncement(ui, &reponse, self.permis),
        };
        let t = if self.principal {
            teinte_principale(&j, etat)
        } else {
            teinte_dans(ui, &j, etat)
        };
        poser(ui.painter(), cadre, ARRONDI, &t);
        composants::dessiner_icone(
            ui,
            self.cle,
            cadre,
            ICONE,
            etat.presse,
            self.icone,
            t.encre,
            t.fond,
            etat.survol,
        );
        composants::infobulle(reponse, self.detail.unwrap_or(self.nom), self.raccourci)
    }
}

/// Ce que montre le bouton d'un menu, avant son chevron.
pub enum Apercu<'a> {
    Icone(Icone),
    Couleurs(&'a [Color32]),
}

/// La largeur du bouton d'un menu.
pub const LARGEUR_DE_MENU: f32 = COTE + CHEVRON;

/// Le bouton d'un menu : ce qui est en vigueur — une icône, une pastille — et un chevron.
/// Menu ouvert, il reste comme survolé.
pub fn menu(ui: &mut Ui, apercu: Apercu, nom: &str) -> Response {
    let j = apparence::jetons(ui.ctx());
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::new(LARGEUR_DE_MENU, COTE), Sense::click());
    reponse.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, nom));
    if !ui.is_rect_visible(cadre) {
        return reponse;
    }
    let ouvert = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&reponse));
    let etat = Etat {
        survol: composants::survol(ui, &reponse, true).max(if ouvert { 1.0 } else { 0.0 }),
        presse: composants::enfoncement(ui, &reponse, true),
        ..Etat::default()
    };
    let t = teinte_dans(ui, &j, etat);
    poser(ui.painter(), cadre, ARRONDI, &t);
    let place = Rect::from_min_size(
        cadre.min + Vec2::new(3.0, 0.0),
        Vec2::new(cadre.width() - CHEVRON - 3.0, cadre.height()),
    );
    match apercu {
        Apercu::Icone(icone) => icones::dessiner(
            ui.painter(),
            composants::cadre_d_icone(ui, place, ICONE, etat.presse),
            icone,
            t.encre,
            t.fond,
            etat.survol,
        ),
        Apercu::Couleurs(couleurs) => {
            composants::disque(ui, place.center(), 7.5 - etat.presse, couleurs);
        }
    }
    let c = egui::pos2(cadre.right() - CHEVRON / 2.0 - 3.0, cadre.center().y + 0.5);
    chevron(ui.painter(), c, j.texte_second);
    composants::infobulle(reponse, nom, None)
}

/// Un bouton de texte de la hauteur d'une pastille : une bascule de la toile, l'échelle.
pub fn bouton_texte(ui: &mut Ui, texte: &str, choisi: bool) -> Response {
    let j = apparence::jetons(ui.ctx());
    let police = FontId::proportional(apparence::mesures().etat);
    let galee = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police.clone(), j.texte);
    let taille = Vec2::new(galee.size().x + 2.0 * 9.0, HAUTEUR_PASTILLE);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    reponse.widget_info(|| WidgetInfo::selected(Role::Button, true, choisi, texte));
    if ui.is_rect_visible(cadre) {
        let etat = Etat {
            choisi,
            eteint: false,
            survol: composants::survol(ui, &reponse, true),
            presse: composants::enfoncement(ui, &reponse, true),
        };
        let t = teinte_dans(ui, &j, etat);
        poser(ui.painter(), cadre, ARRONDI, &t);
        ui.painter().text(
            cadre.center(),
            Align2::CENTER_CENTER,
            texte,
            police,
            t.encre,
        );
    }
    reponse
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::{Systeme, contraste};

    /// Sous chaque allure et dans chaque thème, une icône se lit sur son bouton, au repos,
    /// survolé, pressé et choisi ; et l'outil en main se distingue de la toile et de ses
    /// voisins par son bord seul, à 3:1 — sans compter sur l'écart de deux gris.
    #[test]
    fn les_teintes_se_lisent_et_le_choix_se_voit() {
        let mut echecs = Vec::new();
        for s in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
            for sombre in [false, true] {
                let j = Jetons::releves(s, sombre);
                let mut exiger = |nom: &str, a: Color32, b: Color32, plancher: f32| {
                    let c = contraste(a, b);
                    if c < plancher {
                        echecs.push(format!("{s:?} sombre={sombre} {nom} : {c:.2}:1"));
                    }
                };
                for choisi in [false, true] {
                    for (survol, presse) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
                        let t = teinte(
                            &j,
                            Etat {
                                choisi,
                                eteint: false,
                                survol,
                                presse,
                            },
                        );
                        exiger("icône sur son bouton", t.encre, t.fond, 4.5);
                    }
                }
                let repos = teinte(&j, Etat::default());
                let choisi = teinte(
                    &j,
                    Etat {
                        choisi: true,
                        ..Etat::default()
                    },
                );
                exiger("bord du choix sur la toile", choisi.bord, j.toile, 3.0);
                exiger("bord du choix et du repos", choisi.bord, repos.bord, 3.0);
                exiger("pointillé sur la toile", j.accent, j.toile, 3.0);
                exiger("icône sur l'accent", j.sur_accent, j.accent, 3.0);
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Sur l'écran figé, un contrôle laisse voir ce qu'il couvre, et se lit quoi qu'il couvre :
    /// le pire est un écran noir sous un thème clair, ou blanc sous un thème sombre. À 4,5:1
    /// au repos et survolé ; l'icône d'un outil choisi ou pressé, à 3:1, ce que demande une
    /// icône.
    #[test]
    fn sur_l_ecran_les_controles_sont_translucides_et_se_lisent() {
        let mut echecs = Vec::new();
        for s in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
            for sombre in [false, true] {
                let j = Jetons::releves(s, sombre);
                let mut teintes = vec![("la pastille", pastille(&j), 4.5)];
                for choisi in [false, true] {
                    for (survol, presse) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
                        let etat = Etat {
                            choisi,
                            survol,
                            presse,
                            ..Etat::default()
                        };
                        let plancher = if choisi || presse > 0.0 { 3.0 } else { 4.5 };
                        teintes.push(("un bouton", teinte(&j, etat), plancher));
                    }
                }
                for (nom, pleine, plancher) in teintes {
                    let t = pleine.sur_l_ecran();
                    assert!(t.fond.a() < 230, "{nom} ne laisse rien voir : {:?}", t.fond);
                    assert_eq!((t.bord, t.encre), (pleine.bord, pleine.encre));
                    for ecran in [Color32::BLACK, Color32::WHITE] {
                        let c = contraste(t.encre, ecran.blend(t.fond));
                        if c < plancher {
                            echecs.push(format!(
                                "{s:?} sombre={sombre} {nom} sur {ecran:?} : {c:.2}:1"
                            ));
                        }
                    }
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Ce qui est posé sur l'écran figé se peint translucide, et la même chose sur la toile,
    /// pleine — le bouton principal, plein dans les deux cas.
    #[test]
    fn la_matiere_suit_le_contenu_de_l_ecran() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut fonds = Vec::new();
        for sur_ecran in [false, true] {
            let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
                let contenu = |ui: &mut Ui| {
                    ui.horizontal(|ui| {
                        Bouton::new(Icone::Copier, "a").montrer(ui);
                        menu(ui, Apercu::Icone(Icone::Theme), "b");
                        bouton_texte(ui, "c", false);
                        Bouton {
                            principal: true,
                            ..Bouton::new(Icone::Copier, "d")
                        }
                        .montrer(ui);
                    });
                };
                if sur_ecran {
                    super::sur_l_ecran(ui, contenu);
                } else {
                    contenu(ui);
                }
            });
            sortie.textures_delta.clear();
            let alphas: Vec<u8> = sortie
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    Shape::Rect(r)
                        if r.rect.height() == COTE || r.rect.height() == HAUTEUR_PASTILLE =>
                    {
                        Some(r.fill.a())
                    }
                    _ => None,
                })
                .collect();
            fonds.push(alphas);
        }
        assert_eq!(fonds[0], [255, 255, 255, 255]);
        let a = (255.0 * OPACITE_SUR_L_ECRAN).round() as u8;
        assert_eq!(fonds[1], [a, a, a, 255]);
    }
}
