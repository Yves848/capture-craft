//! L'apparence de l'application : de nuit, la même sous les trois systèmes (issue #89, ADR
//! 0066).
//!
//! L'interface est dessinée par egui (ADR 0008), sur la palette de RelyoHub ([`Jetons::NUIT`]),
//! quel que soit le thème du système. Elle lui prend ce qui se lit et ce qu'on y a réglé : sa
//! police et ses tailles de texte, la forme de ses dialogues, la réduction des animations ; et
//! sa couleur d'accentuation, qui cerne la zone à capturer ou à annoter ([`accent`]).
//!
//! `CAPTURE_CRAFT_SYSTEME` (`macos`, `windows`, `linux`) impose l'allure d'un autre système :
//! pour la voir sans lui, sans rien changer de ce que l'application fait.
//!
//! Le reste de l'interface ne nomme aucune couleur ni aucune mesure : il les demande à
//! [`jetons`] et à [`mesures`].

use std::sync::{Arc, OnceLock};

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Rect,
    Shadow, Stroke, TextStyle, Theme, Vec2, Visuals,
};

use crate::natif::{self, Lecture};

/// La famille grasse de l'interface : la police du système en semi-gras, Inter Bold à
/// défaut.
pub const GRAS: &str = "gras";

/// Le système dont l'application prend l'allure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systeme {
    MacOs,
    Windows,
    Linux,
}

impl Systeme {
    /// Celui sur lequel l'application a été construite.
    pub const fn de_la_construction() -> Systeme {
        if cfg!(target_os = "macos") {
            Systeme::MacOs
        } else if cfg!(target_os = "windows") {
            Systeme::Windows
        } else {
            Systeme::Linux
        }
    }

    /// Celui-là, sauf si `CAPTURE_CRAFT_SYSTEME` en impose un autre.
    pub fn choisi() -> Systeme {
        match std::env::var("CAPTURE_CRAFT_SYSTEME").as_deref() {
            Ok("macos") => Systeme::MacOs,
            Ok("windows") => Systeme::Windows,
            Ok("linux") => Systeme::Linux,
            _ => Systeme::de_la_construction(),
        }
    }
}

/// La forme d'une boîte de dialogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    /// macOS : l'alerte de `NSAlert` — l'icône de l'application, le titre en gras, les
    /// boutons empilés sur toute la largeur, celui par défaut en tête.
    Alerte,
    /// Windows 11 : le `ContentDialog` de Fluent — le titre, le texte, puis une bande où les
    /// boutons se partagent la largeur, le principal à gauche.
    Contenu,
    /// GNOME : l'`AdwAlertDialog` — centré, les boutons côte à côte, le principal à droite.
    Adwaita,
}

/// Les mesures d'un système, en points. Les contrôles ont les mêmes partout ; le texte, les
/// dialogues et la barre de titre sont ceux du système.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesures {
    /// Un petit bouton d'icône, hors des tuiles de [`crate::flottant`] : largeur et hauteur.
    pub bouton: Vec2,
    pub icone: f32,
    /// Un bouton de texte, un champ : sa hauteur, et son rayon.
    pub hauteur_bouton: f32,
    pub arrondi: u8,
    pub arrondi_fenetre: u8,
    pub arrondi_menu: u8,
    pub arrondi_touche: u8,
    /// Les tailles de texte : courant, petit, barre d'état, titre d'un dialogue.
    pub texte: f32,
    pub petit: f32,
    pub etat: f32,
    pub titre: f32,
    /// Le titre d'un écran vide — l'éditeur sans capture, une bibliothèque sans image.
    pub grand_titre: f32,
    pub dialogue: Dialogue,
    /// macOS : le contenu passe sous la barre de titre, dont les boutons sont dans la tête de
    /// la fenêtre.
    pub barre_fondue: bool,
    /// La largeur sous laquelle la barre d'outils de l'éditeur ne tient plus.
    pub largeur_min_editeur: f32,
}

/// Un rayon plus grand que toute demi-hauteur : la forme devient une gélule.
pub const CAPSULE: u8 = u8::MAX;

impl Mesures {
    pub const MACOS: Mesures = Mesures {
        bouton: Vec2::new(30.0, 30.0),
        icone: 20.0,
        hauteur_bouton: 30.0,
        arrondi: 8,
        arrondi_fenetre: 14,
        arrondi_menu: 10,
        arrondi_touche: 5,
        texte: 13.0,
        petit: 11.0,
        etat: 11.0,
        titre: 13.0,
        grand_titre: 17.0,
        dialogue: Dialogue::Alerte,
        barre_fondue: true,
        largeur_min_editeur: 1050.0,
    };

    /// Windows 11, d'après Fluent 2 : Segoe UI Variable à 14 px, titre à 20.
    pub const WINDOWS: Mesures = Mesures {
        texte: 14.0,
        petit: 12.0,
        etat: 12.0,
        titre: 20.0,
        grand_titre: 20.0,
        dialogue: Dialogue::Contenu,
        barre_fondue: false,
        largeur_min_editeur: 970.0,
        ..Mesures::MACOS
    };

    /// GNOME, d'après libadwaita : texte de 11 pt.
    pub const LINUX: Mesures = Mesures {
        texte: 14.67,
        dialogue: Dialogue::Adwaita,
        largeur_min_editeur: 970.0,
        ..Mesures::WINDOWS
    };

    pub const fn de(systeme: Systeme) -> Mesures {
        match systeme {
            Systeme::MacOs => Mesures::MACOS,
            Systeme::Windows => Mesures::WINDOWS,
            Systeme::Linux => Mesures::LINUX,
        }
    }
}

/// Une fenêtre de l'application : sa tête est dessinée. Sous
/// macOS, son contenu passe sous la barre de titre, dont il ne reste que les boutons
/// (`plateforme`) ; ailleurs, le système garde sa barre de titre.
pub fn barre_de_titre(fenetre: egui::ViewportBuilder) -> egui::ViewportBuilder {
    if cfg!(target_os = "macos") && mesures().barre_fondue {
        fenetre
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        fenetre
    }
}

/// La police grasse de l'interface, à cette taille.
pub fn gras(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name(GRAS.into()))
}

/// Un rayon, borné à la demi-hauteur de ce qu'il arrondit : [`CAPSULE`] y devient une
/// gélule.
pub fn arrondi_de(cadre: Rect, rayon: u8) -> CornerRadius {
    let demi = (cadre.width().min(cadre.height()) / 2.0)
        .floor()
        .clamp(0.0, 255.0) as u8;
    CornerRadius::same(rayon.min(demi))
}

/// Les couleurs de l'application. Chaque champ dit un rôle, pas une teinte. Toutes sont opaques
/// sauf les voiles et les ombres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jetons {
    /// Le fond des barres et des fenêtres.
    pub chrome: Color32,
    /// Sous la capture, et sous la grille de la bibliothèque.
    pub toile: Color32,
    /// Les séparateurs.
    pub filet: Color32,
    /// Le bord de ce qui flotte : plus clair, il se voit aussi sur un écran noir.
    pub bord: Color32,
    pub texte: Color32,
    pub texte_second: Color32,
    /// Le texte et les icônes d'un contrôle désactivé, seuls dispensés de contraste.
    pub texte_eteint: Color32,
    /// Une icône au repos : un seul gris, pour toutes.
    pub icone: Color32,
    /// Les voiles d'un bouton discret survolé, puis pressé.
    pub survol: Color32,
    pub presse: Color32,
    /// L'outil en main, le style en vigueur : ce bleu, plein. Une capture choisie, un champ qui a
    /// le clavier : un trait de celui-là.
    pub choisi: Color32,
    pub bord_du_choisi: Color32,
    /// Le bleu des contrôles : un interrupteur, un curseur, le champ qui a le clavier.
    pub accent: Color32,
    pub accent_survol: Color32,
    pub accent_presse: Color32,
    pub sur_accent: Color32,
    /// Un geste écrit, et non dessiné en bouton.
    pub lien: Color32,
    /// Ce qui va bien.
    pub reussite: Color32,
    /// Un échec, une suppression.
    pub erreur: Color32,
    pub ombre_capture: Color32,
    pub champ: Color32,
    pub bord_champ: Color32,
    /// Le creux d'une touche dessinée, un bouton ordinaire, un bouton principal désactivé.
    pub groupe: Color32,
    /// Un bloc de réglages, posé sur le fond d'une fenêtre.
    pub bloc: Color32,
    /// Le fond des dialogues, des menus et des infobulles.
    pub fenetre: Color32,
}

const fn rvb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl Jetons {
    /// La nuit de RelyoHub (issues #87 et #89, ADR 0065 et 0066) : la seule palette, sous les
    /// trois systèmes et quel que soit leur thème.
    pub const NUIT: Jetons = Jetons {
        chrome: rvb(0x161a2a),
        toile: rvb(0x0b0e17),
        filet: rvb(0x282c3c),
        bord: rvb(0x505466),
        texte: Color32::WHITE,
        texte_second: rvb(0x98a2bd),
        texte_eteint: rvb(0x59617a),
        icone: rvb(0xc3cbdf),
        survol: Color32::from_rgba_premultiplied(18, 18, 18, 18),
        presse: Color32::from_rgba_premultiplied(36, 36, 36, 36),
        choisi: rvb(0x2d74dc),
        bord_du_choisi: rvb(0x3b93ff),
        accent: rvb(0x1679f6),
        accent_survol: rvb(0x2b86f8),
        accent_presse: rvb(0x0866ed),
        sur_accent: Color32::WHITE,
        lien: rvb(0x63bdff),
        reussite: rvb(0x61e8b5),
        erreur: rvb(0xff8a8a),
        ombre_capture: Color32::from_black_alpha(130),
        champ: rvb(0x212536),
        bord_champ: rvb(0x343a4e),
        groupe: rvb(0x272c3e),
        bloc: rvb(0x141826),
        fenetre: rvb(0x1e2438),
    };

    /// Le fond d'une rangée choisie dans une liste, posé sur `dessous` : un ton plus clair, sans
    /// couleur. Son nom, gras, le dit aussi.
    pub fn fond_choisi(&self, dessous: Color32) -> Color32 {
        melange(dessous, Color32::WHITE, 0.10)
    }
}

/// Une couleur, peut-être translucide (prémultipliée), posée sur un fond opaque : ce que
/// l'œil voit.
pub fn pose_sur(fond: Color32, c: Color32) -> Color32 {
    let a = c.a() as f32 / 255.0;
    let canal = |f: u8, v: u8| (f as f32 * (1.0 - a) + v as f32).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(
        canal(fond.r(), c.r()),
        canal(fond.g(), c.g()),
        canal(fond.b(), c.b()),
    )
}

/// `a` mêlée de `b` à raison de `t`.
pub fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    let canal = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(
        canal(a.r(), b.r()),
        canal(a.g(), b.g()),
        canal(a.b(), b.b()),
    )
}

/// La luminance relative d'une couleur opaque, au sens des WCAG.
#[cfg(test)]
fn luminance(c: Color32) -> f32 {
    let lineaire = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lineaire(c.r()) + 0.7152 * lineaire(c.g()) + 0.0722 * lineaire(c.b())
}

#[cfg(test)]
pub fn contraste(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// L'apparence de l'application : ce qu'elle prend au système.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allure {
    pub systeme: Systeme,
    pub mesures: Mesures,
    /// La couleur d'accentuation du système.
    pub accent: Color32,
    /// Le système demande de réduire les animations : les survols, les fondus et
    /// les glissements deviennent des changements d'un coup.
    pub mouvement_reduit: bool,
}

impl Allure {
    pub fn de(systeme: Systeme, lu: &Lecture) -> Allure {
        // L'accent d'origine de chaque système, si celui-ci n'a rien dit.
        let d_origine = match systeme {
            Systeme::MacOs => rvb(0x007aff),
            Systeme::Windows => rvb(0x0078d4),
            Systeme::Linux => rvb(0x3584e4),
        };
        Allure {
            systeme,
            mesures: Mesures::de(systeme),
            accent: lu.accent.unwrap_or(d_origine),
            mouvement_reduit: lu.mouvement_reduit,
        }
    }
}

static ALLURE: OnceLock<Allure> = OnceLock::new();

/// L'allure de l'application. Avant [`installer`] — dans un test —, les valeurs d'origine
/// du système, sans rien lui demander.
pub fn allure() -> &'static Allure {
    ALLURE.get_or_init(|| Allure::de(Systeme::choisi(), &Lecture::default()))
}

/// Les couleurs de l'application.
pub const fn jetons() -> Jetons {
    Jetons::NUIT
}

/// La couleur d'accentuation du système. Elle cerne ce qui sera capturé, copié ou déplacé : la
/// zone, ses poignées, l'annotation choisie. Les contrôles, eux, ont [`Jetons::accent`].
pub fn accent() -> Color32 {
    allure().accent
}

pub fn mesures() -> &'static Mesures {
    &allure().mesures
}

pub fn systeme() -> Systeme {
    allure().systeme
}

/// La durée d'une animation, ou zéro si le système demande de réduire les animations.
pub fn duree(secondes: f32) -> f32 {
    if allure().mouvement_reduit {
        0.0
    } else {
        secondes
    }
}

/// Installe l'allure, la police et les couleurs. À appeler une fois, à la création de la
/// fenêtre, avant tout dessin.
pub fn installer(ctx: &egui::Context) {
    let systeme = Systeme::choisi();
    // Le système ne dit rien d'utile de lui-même quand on en imite un autre.
    let lu = if systeme == Systeme::de_la_construction() {
        natif::lire()
    } else {
        Lecture::default()
    };
    let allure = *ALLURE.get_or_init(|| Allure::de(systeme, &lu));
    ctx.set_fonts(definitions(police_du_systeme(allure.systeme)));
    let m = allure.mesures;
    // Le thème sombre d'egui, imposé : il demande aussi au système des barres de titre sombres.
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals = visuels(&jetons(), &m);
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(m.petit)),
            (TextStyle::Body, FontId::proportional(m.texte)),
            (TextStyle::Button, FontId::proportional(m.texte)),
            (TextStyle::Monospace, FontId::monospace(m.petit)),
            (
                TextStyle::Heading,
                FontId::new(m.titre, FontFamily::Name(GRAS.into())),
            ),
        ]
        .into();
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 5.0);
        s.interact_size.y = m.hauteur_bouton;
        s.window_margin = Margin::same(18);
        s.menu_margin = Margin::same(6);
        s.scroll = egui::style::ScrollStyle::floating();
        style.interaction.tooltip_delay = 0.35;
        style.interaction.show_tooltips_only_when_still = false;
        style.animation_time = duree(0.14);
    });
    // egui agrandirait toute l'interface, dans toutes les fenêtres, à `Ctrl+=`, `Ctrl+-` et
    // `Ctrl+0` : les deux premiers sont au zoom de la toile de l'éditeur (issue #56).
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.on_end_pass(
        "clavier",
        Arc::new(|ui| cerner_ce_qui_a_le_clavier(ui.ctx())),
    );
}

/// Un contour autour du contrôle qui a le clavier, dans toutes les fenêtres, dès qu'on y vient au
/// clavier et jusqu'au prochain clic : nos contrôles se dessinent eux-mêmes, et egui ne montre le
/// clavier que sur les siens. Un champ montre déjà qu'on y écrit.
fn cerner_ce_qui_a_le_clavier(ctx: &egui::Context) {
    let au_clavier = egui::Id::unique("au-clavier");
    let vu = ctx.input(|i| {
        if i.pointer.any_pressed() {
            Some(false)
        } else {
            i.key_pressed(egui::Key::Tab).then_some(true)
        }
    });
    if let Some(vu) = vu {
        ctx.data_mut(|d| d.insert_temp(au_clavier, vu));
    }
    if !ctx.data(|d| d.get_temp(au_clavier).unwrap_or(false)) || ctx.text_edit_focused() {
        return;
    }
    let Some(controle) = ctx
        .memory(|m| m.focused())
        .and_then(|id| ctx.read_response(id))
    else {
        return;
    };
    // Ce qui en est visible : une page qui défile peut en cacher une part.
    let cadre = controle.interact_rect;
    if cadre.is_positive() {
        ctx.layer_painter(controle.layer_id).rect_stroke(
            cadre.expand(2.0),
            8.0,
            egui::Stroke::new(2.0, jetons().bord_du_choisi),
            egui::StrokeKind::Inside,
        );
    }
}

/// La police de l'interface du système, régulière et semi-grasse : SF Pro sous macOS,
/// Segoe UI Variable sous Windows 11 — Segoe UI sous Windows 10. `None` sous Linux, ou si le
/// fichier ne se lit pas : Inter la remplace, et rien d'autre ne change. Inter est aussi, à
/// peu de chose près, la police de GNOME 48 : Adwaita Sans en est tirée.
///
/// Elle ne sert qu'à l'interface. Le texte d'une annotation est rendu en Inter, embarquée,
/// pour être le même sur toutes les machines (ADR 0006).
fn police_du_systeme(systeme: Systeme) -> Option<(FontData, FontData)> {
    // La police d'un autre système n'est pas sur cette machine.
    if systeme != Systeme::de_la_construction() {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        // Une police variable, dont la taille optique vaut 28 par défaut — le dessin
        // « Display », serré, des grands titres. macOS passe au dessin « Text » sous 20
        // points ; l'interface n'emploie guère plus de 17.
        let sf = FontData::from_owned(std::fs::read("/System/Library/Fonts/SFNS.ttf").ok()?);
        Some((
            sf.clone().tweak(variation(17.0, 400.0)),
            sf.tweak(variation(17.0, 590.0)),
        ))
    }
    #[cfg(target_os = "windows")]
    {
        let dossier = std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("Fonts");
        let lire = |nom: &str| {
            std::fs::read(dossier.join(nom))
                .ok()
                .map(FontData::from_owned)
        };
        // Segoe UI Variable, la police de Windows 11 : une seule police variable, en dessin
        // « Text » (taille optique 10,5), régulière et semi-grasse.
        if let Some(variable) = lire("SegUIVar.ttf") {
            return Some((
                variable.clone().tweak(variation(10.5, 400.0)),
                variable.tweak(variation(10.5, 600.0)),
            ));
        }
        Some((lire("segoeui.ttf")?, lire("seguisb.ttf")?))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    None
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn variation(taille_optique: f32, graisse: f32) -> egui::FontTweak {
    egui::FontTweak {
        coords: egui::epaint::text::VariationCoords::new([
            (b"opsz", taille_optique),
            (b"wght", graisse),
        ]),
        ..egui::FontTweak::default()
    }
}

/// Les polices de l'interface : celle du système d'abord, s'il y en a une, puis Inter, puis
/// celles d'egui, pour les signes qu'aucune n'a.
fn definitions(systeme: Option<(FontData, FontData)>) -> FontDefinitions {
    let mut polices = FontDefinitions::default();
    polices.font_data.insert(
        "inter".into(),
        Arc::new(FontData::from_static(ccraft_coeur::INTER_REGULAR)),
    );
    polices.font_data.insert(
        "inter-gras".into(),
        Arc::new(FontData::from_static(ccraft_coeur::INTER_BOLD)),
    );
    let mut regulieres = vec!["inter".to_owned()];
    let mut grasses = vec!["inter-gras".to_owned()];
    if let Some((reguliere, grasse)) = systeme {
        polices
            .font_data
            .insert("systeme".into(), Arc::new(reguliere));
        polices
            .font_data
            .insert("systeme-gras".into(), Arc::new(grasse));
        regulieres.insert(0, "systeme".to_owned());
        grasses.insert(0, "systeme-gras".to_owned());
    }
    let proportionnelle = polices
        .families
        .entry(FontFamily::Proportional)
        .or_default();
    let d_egui = std::mem::take(proportionnelle);
    regulieres.extend(d_egui.iter().cloned());
    grasses.extend(d_egui);
    *proportionnelle = regulieres;
    polices
        .families
        .insert(FontFamily::Name(GRAS.into()), grasses);
    polices
}

/// Les ombres de ce qui flotte, à la façon de chaque système.
pub fn ombre_de_fenetre(m: &Mesures) -> Shadow {
    match m.dialogue {
        // Une alerte de macOS : large et douce.
        Dialogue::Alerte => Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(140),
        },
        // Fluent, élévation 128 : dialogue.
        Dialogue::Contenu => Shadow {
            offset: [0, 32],
            blur: 64,
            spread: 0,
            color: Color32::from_black_alpha(94),
        },
        Dialogue::Adwaita => Shadow {
            offset: [0, 4],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(110),
        },
    }
}

fn visuels(j: &Jetons, m: &Mesures) -> Visuals {
    let mut v = Visuals::dark();
    // Caler les lettres sur les pixels les étire : à une fois leur taille, un corps de 14 y gagne
    // un pixel de haut et se serre. Elles gardent leur dessin, comme sous macOS.
    v.text_options.font_hinting = false;
    let arrondi = CornerRadius::same(m.arrondi);
    v.panel_fill = j.chrome;
    v.window_fill = j.fenetre;
    v.window_stroke = Stroke::new(1.0, j.filet);
    v.window_corner_radius = CornerRadius::same(m.arrondi_fenetre);
    v.menu_corner_radius = CornerRadius::same(m.arrondi_menu);
    v.window_shadow = ombre_de_fenetre(m);
    // Menus et infobulles.
    v.popup_shadow = match m.dialogue {
        Dialogue::Contenu => Shadow {
            offset: [0, 8],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(66),
        },
        _ => Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(110),
        },
    };
    v.extreme_bg_color = j.champ;
    v.text_edit_bg_color = Some(j.champ);
    v.faint_bg_color = j.groupe;
    v.override_text_color = None;
    v.hyperlink_color = j.accent;
    v.error_fg_color = j.erreur;
    v.selection.bg_fill = j.accent.gamma_multiply(0.55);
    // egui écrit le choix courant et le texte sélectionné dans la couleur de ce trait.
    v.selection.stroke = Stroke::new(1.0, j.texte);
    v.text_cursor.stroke = Stroke::new(
        if m.dialogue == Dialogue::Contenu {
            1.0
        } else {
            1.5
        },
        j.accent,
    );

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = j.chrome;
    w.noninteractive.weak_bg_fill = j.chrome;
    w.noninteractive.bg_stroke = Stroke::new(1.0, j.filet);
    w.noninteractive.fg_stroke = Stroke::new(1.0, j.texte);
    w.noninteractive.corner_radius = arrondi;
    // Les boutons d'egui ne servent qu'aux menus : nus au repos, comme un article de menu.
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_fill = j.texte_eteint;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, j.texte);
    w.inactive.corner_radius = arrondi;
    // L'article survolé d'un menu.
    let survol_menu = pose_sur(j.fenetre, j.survol);
    w.hovered.weak_bg_fill = survol_menu;
    w.hovered.bg_fill = j.texte_second;
    w.hovered.bg_stroke = Stroke::NONE;
    w.hovered.fg_stroke = Stroke::new(1.0, j.texte);
    w.hovered.corner_radius = arrondi;
    w.hovered.expansion = 0.0;
    w.active.weak_bg_fill = survol_menu;
    w.active.bg_fill = j.texte_second;
    w.active.bg_stroke = Stroke::NONE;
    w.active.fg_stroke = Stroke::new(1.0, j.texte);
    w.active.corner_radius = arrondi;
    w.active.expansion = 0.0;
    w.open = w.active;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn largeur(polices: FontDefinitions, famille: FontFamily) -> f32 {
        let ctx = egui::Context::default();
        ctx.set_fonts(polices);
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |_| {});
        sortie.textures_delta.clear();
        ctx.fonts_mut(|f| {
            f.layout_no_wrap(
                "Capture-Craft capture une zone".into(),
                FontId::new(13.0, famille),
                Color32::WHITE,
            )
            .size()
            .x
        })
    }

    /// La police du système passe devant Inter, dans les deux graisses ; sans elle, Inter
    /// reste devant, et les deux familles existent toujours.
    #[test]
    fn la_police_du_systeme_passe_devant_inter() {
        let tenant_lieu = || FontData::from_static(ccraft_coeur::INTER_BOLD);
        let avec = definitions(Some((tenant_lieu(), tenant_lieu())));
        let familles = |d: &FontDefinitions, f: FontFamily| d.families[&f][..2].to_vec();
        assert_eq!(
            familles(&avec, FontFamily::Proportional),
            ["systeme", "inter"]
        );
        assert_eq!(
            familles(&avec, FontFamily::Name(GRAS.into())),
            ["systeme-gras", "inter-gras"]
        );
        let sans = definitions(None);
        assert_eq!(sans.families[&FontFamily::Proportional][0], "inter");
        assert_eq!(
            sans.families[&FontFamily::Name(GRAS.into())][0],
            "inter-gras"
        );
        // Et c'est bien elle qui dessine : ici, Inter Bold à la place de la régulière.
        assert!(largeur(avec, FontFamily::Proportional) > largeur(sans, FontFamily::Proportional));
    }

    /// Sous macOS et Windows, la police du système se lit, et elle dessine autrement
    /// qu'Inter — sans quoi l'interface garderait Inter sans rien dire.
    #[test]
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn la_police_du_systeme_se_lit_et_remplace_inter() {
        let systeme = police_du_systeme(Systeme::de_la_construction())
            .expect("la police de l'interface du système");
        let avec = largeur(definitions(Some(systeme.clone())), FontFamily::Proportional);
        let sans = largeur(definitions(None), FontFamily::Proportional);
        assert_ne!(avec, sans);
        let gras = largeur(definitions(Some(systeme)), FontFamily::Name(GRAS.into()));
        assert!(
            gras > avec,
            "la grasse est plus large : {gras} contre {avec}"
        );
    }

    /// La police d'un autre système n'est pas cherchée : imiter Windows sur un Mac garde
    /// Inter, au lieu d'échouer à lire un fichier qui n'est pas là.
    #[test]
    fn la_police_d_un_autre_systeme_n_est_pas_cherchee() {
        for s in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
            if s != Systeme::de_la_construction() {
                assert!(police_du_systeme(s).is_none(), "{s:?}");
            }
        }
    }

    /// Tout texte de l'interface se lit sur ce qui le porte : 4,5:1 (WCAG, AA). Deux exceptions à
    /// 3:1, le seuil des grands textes et des graphismes : le blanc sur le bleu des contrôles,
    /// celui de RelyoHub ; et ce qui est une icône.
    #[test]
    fn chaque_texte_se_lit_sur_son_fond() {
        let j = jetons();
        let choisi = j.fond_choisi(j.chrome);
        let paires = [
            ("texte sur le chrome", j.texte, j.chrome, 4.5),
            ("texte sur la toile", j.texte, j.toile, 4.5),
            ("texte sur un champ", j.texte, j.champ, 4.5),
            ("texte sur un bloc", j.texte, j.bloc, 4.5),
            ("texte sur un dialogue", j.texte, j.fenetre, 4.5),
            ("texte sur ce qui est choisi", j.texte, choisi, 4.5),
            ("texte second sur le chrome", j.texte_second, j.chrome, 4.5),
            ("texte second sur la toile", j.texte_second, j.toile, 4.5),
            ("texte second sur un bloc", j.texte_second, j.bloc, 4.5),
            ("texte second sur un champ", j.texte_second, j.champ, 4.5),
            (
                "texte second sur un dialogue",
                j.texte_second,
                j.fenetre,
                4.5,
            ),
            (
                "texte second sur ce qui est choisi",
                j.texte_second,
                choisi,
                4.5,
            ),
            ("lien sur le chrome", j.lien, j.chrome, 4.5),
            ("réussite sur le chrome", j.reussite, j.chrome, 4.5),
            ("échec sur un bloc", j.erreur, j.bloc, 3.0),
            (
                "bord du choisi sur le chrome",
                j.bord_du_choisi,
                j.chrome,
                3.0,
            ),
            ("texte sur l'accent", j.sur_accent, j.accent, 3.0),
            (
                "texte sur l'accent survolé",
                j.sur_accent,
                j.accent_survol,
                3.0,
            ),
            (
                "texte sur l'accent pressé",
                j.sur_accent,
                j.accent_presse,
                3.0,
            ),
        ];
        let echecs: Vec<_> = paires
            .into_iter()
            .filter(|(_, encre, fond, plancher)| contraste(*encre, *fond) < *plancher)
            .map(|(nom, encre, fond, _)| format!("{nom} : {:.2}:1", contraste(encre, fond)))
            .collect();
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Le choix courant d'une liste et le texte sélectionné d'un champ se lisent. Un menu ouvert ne
    /// reçoit que le style de l'application, pas celui de la fenêtre qui l'ouvre.
    #[test]
    fn ce_qui_est_choisi_se_lit() {
        let ctx = egui::Context::default();
        installer(&ctx);
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            let v = &ui.visuals().selection;
            for dessous in [jetons().fenetre, jetons().chrome, jetons().champ] {
                let lu = contraste(v.stroke.color, pose_sur(dessous, v.bg_fill));
                assert!(lu >= 4.5, "choisi : {lu:.2}:1");
            }
        });
        sortie.textures_delta.clear();
    }

    /// Toute l'application est de nuit, même sous un système au thème clair (issue #89, ADR
    /// 0066) : ses couleurs, celles de ses menus, et les barres de titre que le système garde.
    #[test]
    fn tout_est_de_nuit_sous_un_systeme_clair() {
        let ctx = egui::Context::default();
        installer(&ctx);
        let entree = egui::RawInput {
            system_theme: Some(Theme::Light),
            ..egui::RawInput::default()
        };
        let mut sortie = ctx.run_ui(entree, |ui| {
            assert_eq!(jetons(), Jetons::NUIT);
            assert_eq!(ui.visuals().panel_fill, Jetons::NUIT.chrome);
            let menu = ui.ctx().global_style().visuals.window_fill;
            assert_eq!(menu, Jetons::NUIT.fenetre, "un menu prendrait le jour");
        });
        sortie.textures_delta.clear();
        let demandes = &sortie.viewport_output[&egui::ViewportId::ROOT].commands;
        let sombre = egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark);
        assert!(demandes.contains(&sombre), "{demandes:?}");
    }

    /// L'accent choisi dans le système cerne la zone ; les contrôles gardent leur bleu.
    #[test]
    fn l_accent_du_systeme_remplace_celui_d_origine() {
        let violet = Color32::from_rgb(0x9a, 0x4f, 0xd8);
        let lu = Lecture {
            accent: Some(violet),
            ..Lecture::default()
        };
        assert_eq!(Allure::de(Systeme::MacOs, &lu).accent, violet);
        let rien = Allure::de(Systeme::MacOs, &Lecture::default());
        assert_eq!(rien.accent, Color32::from_rgb(0x00, 0x7a, 0xff));
    }

    #[test]
    fn une_capsule_est_bornee_a_la_demi_hauteur() {
        let cadre = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(80.0, 28.0));
        assert_eq!(arrondi_de(cadre, CAPSULE), CornerRadius::same(14));
        assert_eq!(arrondi_de(cadre, 4), CornerRadius::same(4));
    }

    /// Tab va d'un contrôle à l'autre, et un contour montre lequel a le clavier ; la souris
    /// l'efface. Sans lui, on avancerait à l'aveugle : nos contrôles se dessinent eux-mêmes.
    #[test]
    fn le_controle_qui_a_le_clavier_se_voit() {
        let ctx = egui::Context::default();
        installer(&ctx);
        let passe = |evenements: Vec<egui::Event>| {
            let mut cadres = Vec::new();
            let entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300.0, 200.0),
                )),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                for nom in ["Une", "Deux"] {
                    let (cadre, ..) = crate::composants::rangee(ui, 40.0, 8, false, nom);
                    cadres.push(cadre);
                }
            });
            sortie.textures_delta.clear();
            let cernes: Vec<usize> = sortie
                .shapes
                .iter()
                .filter_map(|forme| match &forme.shape {
                    egui::Shape::Rect(r) if r.stroke.color == jetons().bord_du_choisi => {
                        cadres.iter().position(|c| r.rect.contains(c.center()))
                    }
                    _ => None,
                })
                .collect();
            cernes
        };
        let tab = || {
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }]
        };
        assert!(passe(vec![]).is_empty(), "rien n'a le clavier au départ");
        for attendu in [0, 1] {
            passe(tab());
            assert_eq!(passe(vec![]), [attendu]);
        }
        passe(vec![egui::Event::PointerButton {
            pos: egui::pos2(10.0, 190.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }]);
        assert!(passe(vec![]).is_empty(), "la souris efface le contour");
    }
}
