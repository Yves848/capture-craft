//! Les contrôles flottants (issue #83, ADR 0058) : ceux qu'on a sous la main pendant qu'on
//! capture et qu'on annote — la barre de l'éditeur, son état, la barre de la sélection. Ils
//! se posent sur la toile ou sur l'écran figé, sans bande derrière : chaque bouton a son
//! fond et son bord, et se lit seul.
//!
//! La forme est la même sous les trois systèmes. Le fond et l'encre viennent toujours du
//! système : son chrome, son encre, son accent. Les boutons sont opaques et neutres ; la couleur
//! vient de leur icône, une image ([`images`], issue #87, ADR 0063).

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response,
    Role, Sense, Shadow, Shape, Stroke, StrokeKind, Ui, UiBuilder, UiStackInfo, Vec2, WidgetInfo,
};

use crate::apparence::{self, Jetons, melange};
use crate::composants;
use crate::icones::{self, Icone, images};

/// Le côté d'un bouton d'icône.
pub const COTE: f32 = 34.0;
/// Le côté de son icône : elle remplit le bouton, à la marge de son bord près.
pub const ICONE: f32 = 24.0;
/// Le côté du dessin d'un réglage, au trait.
const REGLAGE: f32 = 20.0;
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
/// Entre une zone et les contrôles qui se tiennent contre elle : ses poignées, et un peu d'air.
pub const ECART_DE_LA_ZONE: f32 = RETRAIT_DE_LA_POIGNEE + POIGNEE;

// --- La place, sur l'écran figé ----------------------------------------------------------------

/// Où se tient une barre de `taille` qui sert `zone` (issue #87) : contre elle et centrée sur
/// elle, dessous, ou dessus si le bas manque. `utile` est ce que la barre peut occuper de
/// l'écran. Une zone qui tient toute la hauteur a forcément la barre sur elle : en haut. Sans
/// zone — vide, ou pas encore connue —, en haut aussi, au milieu.
pub fn contre_la_zone(utile: Rect, zone: Rect, taille: Vec2) -> Rect {
    let taille = Vec2::new(taille.x.min(utile.width()), taille.y);
    let (centre, y) = if zone.is_finite() && zone.is_positive() {
        let dessous = zone.bottom() + ECART_DE_LA_ZONE;
        let dessus = zone.top() - ECART_DE_LA_ZONE - taille.y;
        let y = if dessous + taille.y <= utile.bottom() {
            dessous.max(utile.top())
        } else if dessus >= utile.top() {
            dessus
        } else {
            utile.top()
        };
        (zone.center().x, y)
    } else {
        (utile.center().x, utile.top())
    };
    let gauche = (centre - taille.x / 2.0)
        .min(utile.right() - taille.x)
        .max(utile.left());
    Rect::from_min_size(egui::pos2(gauche, y), taille)
}

/// Où se tient la pastille de texte, de `taille`, au milieu de l'écran : en bas de `utile`, ou
/// en haut, du côté que ni la barre ni la zone ne prennent. La zone cède la première : la
/// pastille s'efface devant le geste, la barre non.
pub fn place_de_la_pastille(utile: Rect, barre: Rect, zone: Rect, taille: Vec2) -> Rect {
    let x = utile.center().x - taille.x / 2.0;
    let en = |y: f32| Rect::from_min_size(egui::pos2(x, y), taille);
    let cotes = [en(utile.bottom() - taille.y), en(utile.top())];
    let libre_de = |r: Rect, de: Rect| !r.intersects(de.expand(4.0));
    cotes
        .into_iter()
        .find(|r| libre_de(*r, barre) && libre_de(*r, zone))
        .or_else(|| cotes.into_iter().find(|r| libre_de(*r, barre)))
        .unwrap_or(cotes[0])
}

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

/// Un bouton : le chrome du système, opaque, et un bord de son encre. L'outil en main se
/// reconnaît à son bord d'accent, deux fois plus épais, autant qu'à son fond teinté : il se voit
/// aussi sans distinguer les couleurs.
pub fn teinte(j: &Jetons, e: Etat) -> Teinte {
    let encre_a = |t: f32| melange(j.chrome, j.texte, t);
    let bord = if j.sombre { 0.34 } else { 0.26 };
    if e.eteint {
        return Teinte {
            fond: encre_a(0.02),
            bord: encre_a(bord / 2.0),
            encre: j.texte_eteint,
            epaisseur: 1.0,
        };
    }
    if e.choisi {
        let part = if j.sombre { 0.18 } else { 0.12 };
        return Teinte {
            fond: melange(j.chrome, j.accent, part + 0.04 * e.survol + 0.04 * e.presse),
            bord: j.accent,
            encre: j.texte,
            epaisseur: 2.0,
        };
    }
    Teinte {
        fond: encre_a(0.05 * e.survol + 0.06 * e.presse),
        bord: encre_a(bord + 0.24 * e.survol),
        encre: j.texte,
        epaisseur: 1.0,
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

/// L'ombre qui détache un bouton de l'écran figé.
pub fn detacher(peintre: &Painter, cadre: Rect) {
    let ombre = Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 1,
        color: Color32::from_black_alpha(130),
    };
    peintre.add(ombre.as_shape(cadre, CornerRadius::same(ARRONDI)));
}

/// Pose un bouton de `ui` : sur l'écran figé, avec son ombre.
fn poser_le_bouton(ui: &Ui, cadre: Rect, t: &Teinte) {
    if ui.stack().iter().any(|n| n.tags().contains(SUR_L_ECRAN)) {
        detacher(ui.painter(), cadre);
    }
    poser(ui.painter(), cadre, ARRONDI, t);
}

/// Peint l'icône d'un bouton : son image ou, pour un réglage, son dessin au trait, de l'encre
/// du bouton.
fn peindre(peintre: &Painter, carre: Rect, icone: Icone, j: &Jetons, t: &Teinte, e: Etat) {
    if images::existe(icone) {
        images::dessiner(peintre, carre, icone, j.sombre, e.eteint, e.survol);
    } else {
        let cote = carre.width() * REGLAGE / ICONE;
        let carre = Rect::from_center_size(carre.center(), Vec2::splat(cote));
        icones::dessiner(peintre, carre, icone, t.encre, t.fond, e.survol);
    }
}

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
            teinte(&j, etat)
        };
        poser_le_bouton(ui, cadre, &t);
        composants::dessiner_ou_confirmer(
            ui,
            self.cle,
            cadre,
            ICONE,
            etat.presse,
            self.icone,
            t.encre,
            t.fond,
            |carre| peindre(ui.painter(), carre, self.icone, &j, &t, etat),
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
    let t = teinte(&j, etat);
    poser_le_bouton(ui, cadre, &t);
    let place = Rect::from_min_size(
        cadre.min + Vec2::new(3.0, 0.0),
        Vec2::new(cadre.width() - CHEVRON - 3.0, cadre.height()),
    );
    match apercu {
        Apercu::Icone(icone) => peindre(
            ui.painter(),
            composants::cadre_d_icone(ui, place, ICONE, etat.presse),
            icone,
            &j,
            &t,
            etat,
        ),
        Apercu::Couleurs(couleurs) => {
            composants::disque(ui, place.center(), 9.0 - etat.presse, couleurs);
        }
    }
    let c = egui::pos2(cadre.right() - CHEVRON / 2.0 - 3.0, cadre.center().y + 0.5);
    chevron(ui.painter(), c, j.texte);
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
        let t = teinte(&j, etat);
        poser_le_bouton(ui, cadre, &t);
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

    /// L'issue #87 : sur un grand écran, la barre se tient contre la zone, dans l'écran, sans la
    /// toucher tant qu'un côté est libre ; la pastille ne passe jamais dessous.
    #[test]
    fn la_barre_se_tient_contre_la_zone() {
        let utile = Rect::from_min_max(egui::pos2(0.0, 48.0), egui::pos2(2560.0, 1428.0));
        let taille = Vec2::new(1100.0, COTE);
        let zone = |x, y, l, h| Rect::from_min_size(egui::pos2(x, y), Vec2::new(l, h));
        for (z, dessous) in [
            (zone(900.0, 500.0, 400.0, 300.0), true),
            (zone(0.0, 0.0, 200.0, 100.0), true),
            (zone(2400.0, 1200.0, 160.0, 240.0), false),
            (zone(0.0, 300.0, 2560.0, 1140.0), false),
        ] {
            let b = contre_la_zone(utile, z, taille);
            assert!(utile.contains_rect(b), "{b:?}");
            let ecart = if dessous {
                b.top() - z.bottom()
            } else {
                z.top() - b.bottom()
            };
            assert_eq!(ecart, ECART_DE_LA_ZONE, "{b:?} pour {z:?}");
            let centre = z.center().x.clamp(550.0, 2560.0 - 550.0);
            assert_eq!(b.center().x, centre);
            let p = place_de_la_pastille(utile, b, z, Vec2::new(600.0, HAUTEUR_PASTILLE));
            assert!(!p.intersects(b), "{p:?} sur {b:?}");
        }
        for sans in [Rect::NOTHING, zone(0.0, 0.0, 2560.0, 1440.0)] {
            let b = contre_la_zone(utile, sans, taille);
            assert_eq!((b.top(), b.center().x), (48.0, 1280.0), "{sans:?}");
        }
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

    /// Sous chaque allure et dans chaque thème, un texte et un réglage se lisent sur leur bouton à
    /// 4,5:1 : au repos, survolé, pressé et choisi. L'outil en main se distingue de la toile par
    /// son bord, à 3:1, et de ses voisins par l'épaisseur de ce bord.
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
            for etat in etats() {
                let t = teinte(&j, etat);
                exiger(&format!("texte, {etat:?}"), t.encre, t.fond, 4.5);
            }
            let choisi = Etat {
                choisi: true,
                ..Etat::default()
            };
            let (repos, choisi) = (teinte(&j, Etat::default()), teinte(&j, choisi));
            exiger("bord du choix sur la toile", choisi.bord, j.toile, 3.0);
            assert!(choisi.epaisseur >= 2.0 * repos.epaisseur);
            exiger("pointillé sur la toile", j.accent, j.toile, 3.0);
            exiger("icône sur l'accent", j.sur_accent, j.accent, 3.0);
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// L'issue #87 : un bouton se détache de l'écran figé quoi qu'il couvre. Opaque, son fond ou
    /// son bord s'écarte d'au moins 1,5:1 de tout gris, que son ombre assombrit. À demi
    /// transparent, il suivrait ce gris.
    #[test]
    fn un_bouton_se_detache_de_tout_ecran() {
        let mut echecs = Vec::new();
        for (jeu, j) in jeux() {
            for etat in etats() {
                let t = teinte(&j, etat);
                assert_eq!(t.fond.a(), 255, "{jeu} laisse voir l'écran");
                let (gris, pire) = (0..=255u8)
                    .map(|v| {
                        // L'ombre, au bord du bouton : à peu près la moitié de son noir.
                        let ecran = Color32::from_gray(v).blend(Color32::from_black_alpha(65));
                        (v, contraste(t.fond, ecran).max(contraste(t.bord, ecran)))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                if pire < 1.5 {
                    echecs.push(format!("{jeu} {etat:?} sur {gris} : {pire:.2}:1"));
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
}
