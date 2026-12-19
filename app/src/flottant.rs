//! Les contrôles flottants (issue #83, ADR 0058) : ceux qu'on a sous la main pendant qu'on
//! capture et qu'on annote — la barre de l'éditeur, son état, la barre de la sélection. Ils
//! se posent sur la toile ou sur l'écran figé, sans bande derrière : chaque bouton a son
//! fond et son bord, et se lit seul.
//!
//! La forme est la même sous les trois systèmes. Le fond et l'encre viennent toujours du
//! système : son chrome, son encre, son accent. Chaque bouton y ajoute la couleur de son icône
//! ([`Vive`], issue #87, ADR 0062) : son fond en est teinté, son bord en est fait.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shadow, Shape, Stroke, StrokeKind, Ui, UiBuilder, UiStackInfo, Vec2, WidgetInfo,
};

use crate::apparence::{self, Jetons, melange};
use crate::composants;
use crate::icones::Icone;
use crate::icones::vives::{self, Boite, Vive};

/// Le côté d'un bouton d'icône.
pub const COTE: f32 = 34.0;
/// Le côté de son icône : elle remplit le bouton, à la marge de son bord près.
pub const ICONE: f32 = 23.0;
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

/// Les trois couleurs d'un bouton, et l'épaisseur de son bord.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teinte {
    pub fond: Color32,
    pub bord: Color32,
    pub encre: Color32,
    pub epaisseur: f32,
}

/// Un bouton de la couleur `c` : le chrome du système, teinté d'elle — un peu au repos,
/// davantage survolé, franchement choisi —, et un bord de son trait. L'outil en main se
/// reconnaît à son bord d'encre, deux fois plus épais, autant qu'à son fond : il se voit aussi
/// sans distinguer les couleurs. Éteint, un bouton n'en a plus.
pub fn teinte(j: &Jetons, c: Vive, e: Etat) -> Teinte {
    if e.eteint {
        return Teinte {
            fond: melange(j.chrome, j.texte, 0.02),
            bord: melange(j.chrome, j.texte, 0.16),
            encre: j.texte_eteint,
            epaisseur: 1.0,
        };
    }
    let part = if e.choisi {
        0.28 + 0.03 * e.survol + 0.03 * e.presse
    } else {
        0.13 + 0.06 * e.survol + 0.06 * e.presse
    };
    let (bord, epaisseur) = if e.choisi {
        (j.texte, 2.0)
    } else {
        (c.trait_(j.sombre), 1.0)
    };
    Teinte {
        fond: melange(j.chrome, c.plein(), part),
        bord,
        encre: j.texte,
        epaisseur,
    }
}

/// L'action principale, pleine de l'accent : une seule par barre.
pub fn teinte_principale(j: &Jetons, e: Etat) -> Teinte {
    if e.eteint {
        return teinte(j, Vive::Bleu, e);
    }
    let fond = j
        .accent
        .lerp_to_gamma(j.accent_survol, e.survol)
        .lerp_to_gamma(j.accent_presse, e.presse);
    Teinte {
        fond,
        bord: fond,
        encre: j.sur_accent,
        epaisseur: 1.0,
    }
}

// --- La matière, sur l'écran figé (ADR 0060, ADR 0062) ---------------------------------------

/// Ce qu'une pastille de texte posée sur l'écran figé cache de ce qu'il couvre.
const OPACITE_SUR_L_ECRAN: f32 = 0.78;
/// Ce que porte le contenu de [`sur_l_ecran`], et que cherchent les contrôles.
const SUR_L_ECRAN: &str = "controles-sur-l-ecran";

impl Teinte {
    /// Posée sur l'écran figé, une pastille de texte laisse voir ce qu'elle couvre ; son bord
    /// et son encre restent pleins. Les boutons, eux, ne passent pas par ici : à demi
    /// transparents, ils prenaient la teinte du voile et s'y perdaient (issue #87).
    pub fn sur_l_ecran(self) -> Teinte {
        Teinte {
            fond: self.fond.gamma_multiply(OPACITE_SUR_L_ECRAN),
            ..self
        }
    }
}

/// Montre `contenu`, dont les boutons flottants sont posés sur l'écran figé : une ombre les
/// détache de ce qu'ils couvrent, quel qu'il soit. Les menus qu'ils ouvrent ont la leur.
pub fn sur_l_ecran<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let marque = UiStackInfo::default().with_tag(SUR_L_ECRAN);
    ui.scope_builder(UiBuilder::new().ui_stack_info(marque), contenu)
        .inner
}

/// L'anneau de chrome autour du bord d'encre d'un bouton choisi : moins que l'écart entre deux
/// boutons.
const ANNEAU: f32 = 2.0;

/// L'ombre qui détache un bouton de l'écran figé. Choisi, il porte aussi un anneau de chrome :
/// sous un thème clair, son bord d'encre se perdrait dans le voile et dans l'ombre.
pub fn detacher(peintre: &Painter, cadre: Rect, j: &Jetons, choisi: bool) {
    let ombre = Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 1,
        color: Color32::from_black_alpha(130),
    };
    peintre.add(ombre.as_shape(cadre, CornerRadius::same(ARRONDI)));
    if choisi {
        let anneau = CornerRadius::same(ARRONDI + ANNEAU as u8);
        peintre.rect_filled(cadre.expand(ANNEAU), anneau, j.chrome);
    }
}

/// Pose un bouton de `ui` : sur l'écran figé, avec son ombre.
fn poser_le_bouton(ui: &Ui, cadre: Rect, j: &Jetons, t: &Teinte, choisi: bool) {
    if ui.stack().iter().any(|n| n.tags().contains(SUR_L_ECRAN)) {
        detacher(ui.painter(), cadre, j, choisi);
    }
    poser(ui.painter(), cadre, ARRONDI, t);
}

/// Avec quoi se peint l'icône d'un bouton : en couleurs, sauf sur l'accent et éteinte.
fn boite(j: &Jetons, t: &Teinte, principal: bool, eteint: bool) -> Boite {
    if principal || eteint {
        Boite::Encre {
            encre: t.encre,
            fond: t.fond,
        }
    } else {
        Boite::vive(j)
    }
}

// --- Les formes ----------------------------------------------------------------------------

/// Le fond et le bord d'un contrôle.
pub fn poser(peintre: &Painter, cadre: Rect, rayon: u8, t: &Teinte) {
    peintre.rect(
        cadre,
        CornerRadius::same(rayon),
        t.fond,
        Stroke::new(t.epaisseur, t.bord),
        StrokeKind::Inside,
    );
}

/// Le fond d'une pastille de texte : le chrome, bordé de l'accent.
pub fn pastille(j: &Jetons) -> Teinte {
    Teinte {
        fond: j.chrome,
        bord: j.accent,
        encre: j.texte,
        epaisseur: 1.0,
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
            teinte(&j, Vive::de(self.icone), etat)
        };
        poser_le_bouton(ui, cadre, &j, &t, self.choisi);
        let boite = boite(&j, &t, self.principal, etat.eteint);
        composants::dessiner_ou_confirmer(
            ui,
            self.cle,
            cadre,
            ICONE,
            etat.presse,
            self.icone,
            t.encre,
            t.fond,
            |carre| vives::dessiner(ui.painter(), carre, self.icone, boite, t.fond, etat.survol),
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
    let couleur = match &apercu {
        Apercu::Icone(icone) => Vive::de(*icone),
        // Le menu des couleurs est de celle de la palette.
        Apercu::Couleurs(_) => Vive::de(Icone::Theme),
    };
    let t = teinte(&j, couleur, etat);
    poser_le_bouton(ui, cadre, &j, &t, false);
    let place = Rect::from_min_size(
        cadre.min + Vec2::new(3.0, 0.0),
        Vec2::new(cadre.width() - CHEVRON - 3.0, cadre.height()),
    );
    match apercu {
        Apercu::Icone(icone) => vives::dessiner(
            ui.painter(),
            composants::cadre_d_icone(ui, place, ICONE, etat.presse),
            icone,
            Boite::vive(&j),
            t.fond,
            etat.survol,
        ),
        Apercu::Couleurs(couleurs) => {
            composants::disque(ui, place.center(), 9.0 - etat.presse, couleurs);
        }
    }
    let c = egui::pos2(cadre.right() - CHEVRON / 2.0 - 3.0, cadre.center().y + 0.5);
    chevron(ui.painter(), c, j.texte);
    composants::infobulle(reponse, nom, None)
}

/// Un bouton de texte de la hauteur d'une pastille : une bascule de la toile, l'échelle. Tous
/// de la couleur de ce qui aligne : ce sont les aides de la toile.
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
        let t = teinte(&j, Vive::de(Icone::Aligner(0)), etat);
        poser_le_bouton(ui, cadre, &j, &t, choisi);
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

    /// Les six jeux de teintes : trois systèmes, deux thèmes.
    fn jeux() -> impl Iterator<Item = (String, Jetons)> {
        [Systeme::MacOs, Systeme::Windows, Systeme::Linux]
            .into_iter()
            .flat_map(|s| {
                [false, true]
                    .map(|sombre| (format!("{s:?} sombre={sombre}"), Jetons::releves(s, sombre)))
            })
    }

    /// Les états d'un bouton qu'on peut presser.
    fn etats() -> impl Iterator<Item = Etat> {
        [false, true].into_iter().flat_map(|choisi| {
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)].map(|(survol, presse)| Etat {
                choisi,
                eteint: false,
                survol,
                presse,
            })
        })
    }

    /// Sous chaque allure, dans chaque thème et dans chaque couleur, un texte se lit sur son
    /// bouton à 4,5:1, et le trait d'une icône s'y distingue à 3:1 : au repos, survolé, pressé
    /// et choisi. L'outil en main se distingue de la toile par son bord, et de ses voisins par
    /// l'épaisseur de ce bord — sans compter sur l'écart de deux couleurs.
    #[test]
    fn les_teintes_se_lisent_et_le_choix_se_voit() {
        let mut echecs = Vec::new();
        for (jeu, j) in jeux() {
            let mut exiger = |nom: &str, a: Color32, b: Color32, plancher: f32| {
                let c = contraste(a, b);
                if c < plancher {
                    echecs.push(format!("{jeu} {nom} : {c:.2}:1"));
                }
            };
            for couleur in Vive::TOUTES {
                for etat in etats() {
                    let t = teinte(&j, couleur, etat);
                    let nom = format!("{couleur:?} {etat:?}");
                    exiger(&format!("texte, {nom}"), t.encre, t.fond, 4.5);
                    exiger(
                        &format!("icône, {nom}"),
                        couleur.trait_(j.sombre),
                        t.fond,
                        3.0,
                    );
                }
                let repos = teinte(&j, couleur, Etat::default());
                let choisi = Etat {
                    choisi: true,
                    ..Etat::default()
                };
                let choisi = teinte(&j, couleur, choisi);
                exiger("bord du choix sur la toile", choisi.bord, j.toile, 3.0);
                exiger("bord du choix sur son anneau", choisi.bord, j.chrome, 3.0);
                assert!(choisi.epaisseur >= 2.0 * repos.epaisseur);
            }
            exiger("pointillé sur la toile", j.accent, j.toile, 3.0);
            exiger("icône sur l'accent", j.sur_accent, j.accent, 3.0);
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// L'issue #87 : un bouton est coloré, et se détache de l'écran figé quoi qu'il couvre — le
    /// fond ou le bord s'écarte de tout gris d'au moins 2:1. À demi transparent, il suivrait ce
    /// gris ; sans couleur, il serait l'un d'eux.
    #[test]
    fn un_bouton_est_colore_et_se_detache_de_tout_ecran() {
        let vivacite = |c: Color32| c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b());
        let mut echecs = Vec::new();
        for (jeu, j) in jeux() {
            for couleur in Vive::TOUTES {
                for etat in etats() {
                    let t = teinte(&j, couleur, etat);
                    assert_eq!(t.fond.a(), 255, "{jeu} {couleur:?} laisse voir l'écran");
                    if vivacite(t.fond) < 15 || (!etat.choisi && vivacite(t.bord) < 60) {
                        echecs.push(format!("{jeu} {couleur:?} {etat:?} est terne : {t:?}"));
                    }
                    let (gris, pire) = (0..=255u8)
                        .map(|v| {
                            let ecran = Color32::from_gray(v);
                            (v, contraste(t.fond, ecran).max(contraste(t.bord, ecran)))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap();
                    if pire < 2.0 {
                        echecs.push(format!(
                            "{jeu} {couleur:?} {etat:?} sur {gris} : {pire:.2}:1"
                        ));
                    }
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Sur l'écran figé, la pastille de texte laisse voir ce qu'elle couvre, et se lit quoi
    /// qu'elle couvre : le pire est un écran noir sous un thème clair, ou blanc sous un thème
    /// sombre.
    #[test]
    fn sur_l_ecran_la_pastille_est_translucide_et_se_lit() {
        for (jeu, j) in jeux() {
            let pleine = pastille(&j);
            let t = pleine.sur_l_ecran();
            assert!(t.fond.a() < 230, "{jeu} ne laisse rien voir : {:?}", t.fond);
            assert_eq!((t.bord, t.encre), (pleine.bord, pleine.encre));
            for ecran in [Color32::BLACK, Color32::WHITE] {
                let c = contraste(t.encre, ecran.blend(t.fond));
                assert!(c >= 4.5, "{jeu} sur {ecran:?} : {c:.2}:1");
            }
        }
    }

    /// Posé sur l'écran figé, chaque bouton a son ombre ; sur la toile, aucun. Opaque dans les
    /// deux cas.
    #[test]
    fn une_ombre_detache_chaque_bouton_de_l_ecran() {
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        for (sur_ecran, ombres_attendues) in [(false, 0), (true, 4)] {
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
            let rects = || {
                sortie.shapes.iter().filter_map(|c| match &c.shape {
                    Shape::Rect(r) => Some(r),
                    _ => None,
                })
            };
            let ombres = rects().filter(|r| r.blur_width > 0.0).count();
            assert_eq!(ombres, ombres_attendues);
            let fonds: Vec<u8> = rects()
                .filter(|r| r.blur_width == 0.0)
                .filter(|r| r.rect.height() == COTE || r.rect.height() == HAUTEUR_PASTILLE)
                .map(|r| r.fill.a())
                .collect();
            assert_eq!(fonds, [255, 255, 255, 255]);
        }
    }

    /// Sur l'écran figé, l'outil en main a son anneau de chrome, et lui seul : sans lui, le
    /// bord d'encre d'un thème clair se perd dans le voile.
    #[test]
    fn sur_l_ecran_un_anneau_entoure_l_outil_en_main() {
        const { assert!(ANNEAU < ECART) };
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        for choisi in [false, true] {
            let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
                super::sur_l_ecran(ui, |ui| {
                    Bouton {
                        choisi,
                        ..Bouton::new(Icone::Fleche, "a")
                    }
                    .montrer(ui);
                });
            });
            sortie.textures_delta.clear();
            let chrome = apparence::jetons(&ctx).chrome;
            let anneaux = sortie.shapes.iter().filter(|c| {
                matches!(&c.shape, Shape::Rect(r) if r.blur_width == 0.0
                    && r.rect.height() == COTE + 2.0 * ANNEAU
                    && r.fill == chrome)
            });
            assert_eq!(anneaux.count(), usize::from(choisi));
        }
    }
}
