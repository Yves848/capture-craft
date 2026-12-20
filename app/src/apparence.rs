//! L'apparence de l'application : chaque système chez lui (issue #16, ADR 0021).
//!
//! L'interface est dessinée par egui (ADR 0008), mais elle reprend les codes du système sur
//! lequel elle tourne : sous macOS ceux de macOS 26 et suivants — la barre de titre fondue
//! dans la barre d'outils, les boutons en capsules de verre, l'outil en main sur une pastille
//! grise —, sous Windows ceux de Windows 11 — Fluent, Segoe UI Variable, des coins de 4 px,
//! l'accent sur ce qui est coché —, sous Linux ceux de GNOME — libadwaita. Les mesures et les
//! couleurs de chacun ont été relevées sur le système même (ADR 0021) ; au lancement, le
//! système dit en plus sa couleur d'accentuation et, sous macOS, ses couleurs à lui
//! (`natif`).
//!
//! Deux endroits ont la même forme partout, et n'empruntent au système que sa police :
//! l'éditeur et la sélection (`flottant`, issue #83, ADR 0058). Leurs contrôles flottants sont
//! de nuit, dans les deux thèmes ([`de_nuit`], issue #87, ADR 0065).
//!
//! Le thème — clair ou sombre — suit celui du système ; `CAPTURE_CRAFT_THEME` (`clair`,
//! `sombre`) l'impose. `CAPTURE_CRAFT_SYSTEME` (`macos`, `windows`, `linux`) impose l'allure
//! d'un autre système : pour la voir sans lui, sans rien changer de ce que l'application
//! fait.
//!
//! Le reste de l'interface ne nomme aucune couleur ni aucune mesure : il les demande à
//! [`jetons`] et à [`mesures`].

use std::sync::{Arc, OnceLock};

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Rect,
    Shadow, Stroke, TextStyle, Theme, ThemePreference, Vec2, Visuals,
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

/// Les mesures d'un système, en points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesures {
    pub hauteur_outils: f32,
    pub hauteur_etat: f32,
    /// Un bouton d'icône, largeur et hauteur.
    pub bouton: Vec2,
    pub icone: f32,
    /// Entre deux boutons d'icône d'un même groupe.
    pub ecart: f32,
    /// Le rayon d'un contrôle : bouton de texte, champ.
    pub arrondi: u8,
    /// Le rayon de ce qui marque l'outil en main ; [`CAPSULE`] pour une gélule.
    pub arrondi_actif: u8,
    /// macOS 26 et suivants : les boutons de la barre d'outils groupés dans des capsules.
    pub plateaux: bool,
    pub hauteur_plateau: f32,
    /// Un bouton de texte, dans une fenêtre ou un dialogue.
    pub hauteur_bouton: f32,
    /// L'action principale posée dans la barre d'outils.
    pub hauteur_bouton_barre: f32,
    pub arrondi_bouton_barre: u8,
    pub arrondi_fenetre: u8,
    pub arrondi_menu: u8,
    pub arrondi_touche: u8,
    /// Les tailles de texte : courant, petit, barre d'état, titre d'un dialogue.
    pub texte: f32,
    pub petit: f32,
    pub etat: f32,
    pub titre: f32,
    /// Le titre d'un écran vide — l'accueil, une bibliothèque sans image.
    pub grand_titre: f32,
    /// Le retrait des barres, à gauche et à droite.
    pub marge_barre: f32,
    /// L'action principale au bout de sa rangée, à droite (macOS, GNOME) ; ou en tête, à
    /// gauche (Windows).
    pub action_principale_au_bout: bool,
    pub dialogue: Dialogue,
    /// macOS : la barre de titre est la barre d'outils, les boutons de la fenêtre y sont.
    pub barre_fondue: bool,
    /// La largeur sous laquelle la barre d'outils de l'éditeur ne tient plus.
    pub largeur_min_editeur: f32,
}

/// Un rayon plus grand que toute demi-hauteur : la forme devient une gélule.
pub const CAPSULE: u8 = u8::MAX;

impl Mesures {
    /// macOS 26 et suivants, relevé sur macOS 27 : barre unifiée de 52 pt, capsules de
    /// 36 pt, bouton de 24 pt, texte de 13 pt, alerte de 260 pt aux boutons empilés.
    pub const MACOS: Mesures = Mesures {
        hauteur_outils: 52.0,
        hauteur_etat: 26.0,
        bouton: Vec2::new(36.0, 28.0),
        icone: 18.0,
        ecart: 0.0,
        arrondi: 7,
        arrondi_actif: CAPSULE,
        plateaux: true,
        hauteur_plateau: 36.0,
        hauteur_bouton: 24.0,
        hauteur_bouton_barre: 36.0,
        arrondi_bouton_barre: CAPSULE,
        arrondi_fenetre: 22,
        arrondi_menu: 10,
        arrondi_touche: 5,
        texte: 13.0,
        petit: 11.0,
        etat: 11.0,
        titre: 13.0,
        grand_titre: 17.0,
        marge_barre: 8.0,
        action_principale_au_bout: true,
        dialogue: Dialogue::Alerte,
        barre_fondue: true,
        largeur_min_editeur: 920.0,
    };

    /// macOS 14 et 15 : la même barre, des boutons nus, des coins plus serrés.
    pub const MACOS_AVANT_26: Mesures = Mesures {
        bouton: Vec2::new(32.0, 28.0),
        ecart: 2.0,
        arrondi: 6,
        arrondi_actif: 6,
        plateaux: false,
        hauteur_bouton: 22.0,
        hauteur_bouton_barre: 28.0,
        arrondi_bouton_barre: 6,
        arrondi_fenetre: 10,
        arrondi_menu: 6,
        ..Mesures::MACOS
    };

    /// Windows 11, d'après Fluent 2 : boutons de 32 px aux coins de 4, dialogues et menus
    /// de 8, Segoe UI Variable à 14 px, titre à 20.
    pub const WINDOWS: Mesures = Mesures {
        hauteur_outils: 48.0,
        hauteur_etat: 28.0,
        bouton: Vec2::new(36.0, 32.0),
        icone: 20.0,
        ecart: 4.0,
        arrondi: 4,
        arrondi_actif: 4,
        plateaux: false,
        hauteur_plateau: 32.0,
        hauteur_bouton: 32.0,
        hauteur_bouton_barre: 32.0,
        arrondi_bouton_barre: 4,
        arrondi_fenetre: 8,
        arrondi_menu: 8,
        arrondi_touche: 4,
        texte: 14.0,
        petit: 12.0,
        etat: 12.0,
        titre: 20.0,
        grand_titre: 20.0,
        marge_barre: 10.0,
        action_principale_au_bout: false,
        dialogue: Dialogue::Contenu,
        barre_fondue: false,
        largeur_min_editeur: 860.0,
    };

    /// GNOME, d'après libadwaita : barre d'en-tête de 47 px, boutons de 34 aux coins de 6,
    /// icônes de 16, texte de 11 pt.
    pub const LINUX: Mesures = Mesures {
        hauteur_outils: 47.0,
        hauteur_etat: 30.0,
        bouton: Vec2::new(34.0, 34.0),
        icone: 16.0,
        ecart: 6.0,
        arrondi: 6,
        arrondi_actif: 6,
        plateaux: false,
        hauteur_plateau: 34.0,
        hauteur_bouton: 34.0,
        hauteur_bouton_barre: 34.0,
        arrondi_bouton_barre: 6,
        arrondi_fenetre: 12,
        arrondi_menu: 12,
        arrondi_touche: 5,
        texte: 14.67,
        petit: 12.0,
        etat: 12.0,
        titre: 20.0,
        grand_titre: 20.0,
        marge_barre: 6.0,
        action_principale_au_bout: true,
        dialogue: Dialogue::Adwaita,
        barre_fondue: false,
        largeur_min_editeur: 840.0,
    };

    pub fn de(systeme: Systeme, version: Option<u32>) -> Mesures {
        match systeme {
            Systeme::MacOs if version.is_some_and(|v| v < 26) => Mesures::MACOS_AVANT_26,
            Systeme::MacOs => Mesures::MACOS,
            Systeme::Windows => Mesures::WINDOWS,
            Systeme::Linux => Mesures::LINUX,
        }
    }
}

/// Une fenêtre à barre d'outils — l'éditeur, la bibliothèque. Sous macOS, son contenu passe
/// sous la barre de titre, que la barre d'outils remplace (`plateforme`) ; ailleurs, le
/// système garde sa barre de titre.
pub fn barre_de_titre(fenetre: egui::ViewportBuilder) -> egui::ViewportBuilder {
    // Le chrome d'AppKit (ADR 0024) a sa barre de titre, sa barre d'outils dessous : la
    // fenêtre garde celle du système.
    if crate::chrome::natif() {
        return fenetre;
    }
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

/// Les couleurs d'un thème. Chaque champ dit un rôle, pas une teinte. Toutes sont opaques
/// sauf les voiles, déjà posées sur le fond qui les porte d'ordinaire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jetons {
    pub sombre: bool,
    /// Le fond des barres et des fenêtres.
    pub chrome: Color32,
    /// Sous la capture, et sous la grille de la bibliothèque.
    pub toile: Color32,
    /// Les séparateurs.
    pub filet: Color32,
    pub texte: Color32,
    pub texte_second: Color32,
    /// Le texte et les icônes d'un contrôle désactivé, seuls dispensés de contraste.
    pub texte_eteint: Color32,
    /// Les voiles d'un bouton discret survolé, puis pressé.
    pub survol: Color32,
    pub presse: Color32,
    /// macOS 26 : la capsule qui groupe des boutons de la barre, et son liseré.
    pub plateau: Color32,
    pub bord_plateau: Color32,
    /// L'outil en main, le motif ou la taille choisis : leur fond, et leur icône.
    pub actif: Color32,
    pub sur_actif: Color32,
    /// La couleur d'accentuation : l'action principale, la sélection, le curseur.
    pub accent: Color32,
    pub accent_survol: Color32,
    pub accent_presse: Color32,
    pub sur_accent: Color32,
    /// Une case choisie dans la grille de la bibliothèque.
    pub selection: Color32,
    pub sur_selection: Color32,
    /// L'icône d'un échec. Une couleur de graphisme, pas de texte : le message d'un échec
    /// s'écrit dans l'encre ordinaire, l'icône dit l'échec.
    pub erreur: Color32,
    /// Le bandeau des messages, et ce qui s'y écrit.
    pub bandeau: Color32,
    pub sur_bandeau: Color32,
    pub erreur_sur_bandeau: Color32,
    pub ombre_capture: Color32,
    pub champ: Color32,
    pub bord_champ: Color32,
    /// Un bouton de texte ordinaire, son bord, et le bas de ce bord — plus sombre sous
    /// Windows, qui y met l'élévation du bouton.
    pub bouton: Color32,
    pub bord_bouton: Color32,
    pub bord_bouton_bas: Color32,
    /// Le creux d'une touche dessinée, et le fond d'un bouton principal désactivé.
    pub groupe: Color32,
    /// Le fond des dialogues, des menus et des infobulles.
    pub fenetre: Color32,
    /// Windows : la bande des boutons d'un dialogue.
    pub pied_dialogue: Color32,
}

const fn gris(v: u8) -> Color32 {
    Color32::from_rgb(v, v, v)
}

const fn rvb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Un voile noir ou blanc de `alpha` sur 255, prémultiplié.
const fn voile(blanc: bool, alpha: u8) -> Color32 {
    let v = if blanc { alpha } else { 0 };
    Color32::from_rgba_premultiplied(v, v, v, alpha)
}

impl Jetons {
    /// macOS 27 clair, lu sur le système : fenêtre blanche, sous la page `#f6f6f6`, texte
    /// noir à 85 %, second à 50 %, bouton à 8 %, capsules de verre presque blanches.
    pub const MACOS_CLAIR: Jetons = Jetons {
        sombre: false,
        chrome: gris(0xff),
        toile: gris(0xf6),
        filet: gris(0xe6),
        texte: gris(0x27),
        texte_second: gris(0x80),
        texte_eteint: gris(0xbd),
        survol: voile(false, 12),
        presse: voile(false, 25),
        plateau: gris(0xfb),
        bord_plateau: gris(0xd6),
        actif: gris(0xcc),
        sur_actif: gris(0x1d),
        accent: rvb(0x007aff),
        accent_survol: rvb(0x007aff),
        accent_presse: rvb(0x0068d9),
        sur_accent: Color32::WHITE,
        selection: rvb(0x0064e1),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xff383c),
        bandeau: Color32::from_rgba_premultiplied(0x26, 0x26, 0x28, 0xf2),
        sur_bandeau: gris(0xf5),
        erreur_sur_bandeau: rvb(0xff7a70),
        ombre_capture: Color32::from_black_alpha(60),
        champ: gris(0xff),
        bord_champ: gris(0xd9),
        bouton: gris(0xe8),
        bord_bouton: Color32::TRANSPARENT,
        bord_bouton_bas: Color32::TRANSPARENT,
        groupe: gris(0xf0),
        fenetre: gris(0xfb),
        pied_dialogue: gris(0xfb),
    };

    /// macOS 27 sombre : fenêtre `#1e1e1e`, sous la page `#282828`, texte blanc à 85 %.
    pub const MACOS_SOMBRE: Jetons = Jetons {
        sombre: true,
        chrome: gris(0x1e),
        toile: gris(0x28),
        filet: gris(0x34),
        texte: gris(0xdd),
        texte_second: gris(0x9a),
        texte_eteint: gris(0x56),
        survol: voile(true, 12),
        presse: voile(true, 25),
        plateau: gris(0x1c),
        bord_plateau: gris(0x33),
        actif: gris(0x46),
        sur_actif: gris(0xf2),
        accent: rvb(0x007aff),
        accent_survol: rvb(0x007aff),
        accent_presse: rvb(0x0068d9),
        sur_accent: Color32::WHITE,
        selection: rvb(0x0059d1),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xff4245),
        bandeau: Color32::from_rgba_premultiplied(0x34, 0x34, 0x36, 0xf2),
        sur_bandeau: gris(0xf5),
        erreur_sur_bandeau: rvb(0xff7a70),
        ombre_capture: Color32::from_black_alpha(140),
        champ: gris(0x1e),
        bord_champ: gris(0x3c),
        bouton: gris(0x2e),
        bord_bouton: Color32::TRANSPARENT,
        bord_bouton_bas: Color32::TRANSPARENT,
        groupe: gris(0x2e),
        fenetre: gris(0x1c),
        pied_dialogue: gris(0x1c),
    };

    /// Windows 11 clair, d'après les ressources de thème de Fluent : Mica sans
    /// transparence `#f3f3f3`, texte noir à 89 %, accent Dark1 de la palette.
    pub const WINDOWS_CLAIR: Jetons = Jetons {
        sombre: false,
        chrome: gris(0xf3),
        toile: gris(0xee),
        filet: gris(0xe5),
        texte: gris(0x1a),
        texte_second: gris(0x5c),
        texte_eteint: gris(0x9c),
        survol: voile(false, 9),
        presse: voile(false, 6),
        plateau: Color32::TRANSPARENT,
        bord_plateau: Color32::TRANSPARENT,
        actif: rvb(0x0067c0),
        sur_actif: Color32::WHITE,
        accent: rvb(0x0067c0),
        accent_survol: rvb(0x1975c5),
        accent_presse: rvb(0x3183ca),
        sur_accent: Color32::WHITE,
        selection: rvb(0x0067c0),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xc42b1c),
        bandeau: gris(0xf9),
        sur_bandeau: gris(0x1a),
        erreur_sur_bandeau: rvb(0xc42b1c),
        ombre_capture: Color32::from_black_alpha(46),
        champ: gris(0xfb),
        bord_champ: gris(0xe5),
        bouton: gris(0xfb),
        bord_bouton: gris(0xe5),
        bord_bouton_bas: gris(0xcc),
        groupe: gris(0xe9),
        fenetre: gris(0xff),
        pied_dialogue: gris(0xf3),
    };

    /// Windows 11 sombre : Mica `#202020`, texte blanc, accent Light2 sous une encre noire.
    pub const WINDOWS_SOMBRE: Jetons = Jetons {
        sombre: true,
        chrome: gris(0x20),
        toile: gris(0x1c),
        filet: gris(0x32),
        texte: gris(0xff),
        texte_second: gris(0xcc),
        texte_eteint: gris(0x71),
        survol: voile(true, 15),
        presse: voile(true, 10),
        plateau: Color32::TRANSPARENT,
        bord_plateau: Color32::TRANSPARENT,
        actif: rvb(0x4cc2ff),
        sur_actif: Color32::BLACK,
        accent: rvb(0x4cc2ff),
        accent_survol: rvb(0x48b2e9),
        accent_presse: rvb(0x43a2d2),
        sur_accent: Color32::BLACK,
        selection: rvb(0x4cc2ff),
        sur_selection: Color32::BLACK,
        erreur: rvb(0xff99a4),
        bandeau: gris(0x2c),
        sur_bandeau: gris(0xff),
        erreur_sur_bandeau: rvb(0xff99a4),
        ombre_capture: Color32::from_black_alpha(120),
        champ: gris(0x2d),
        bord_champ: gris(0x30),
        bouton: gris(0x2d),
        bord_bouton: gris(0x35),
        bord_bouton_bas: gris(0x30),
        groupe: gris(0x2d),
        fenetre: gris(0x2c),
        pied_dialogue: gris(0x20),
    };

    /// GNOME clair, d'après libadwaita : barre d'en-tête blanche sur fenêtre `#fafafb`,
    /// texte `rgba(0,0,6,0.8)`, boutons gris à 10 %, accent bleu `#3584e4`.
    pub const LINUX_CLAIR: Jetons = Jetons {
        sombre: false,
        chrome: gris(0xff),
        toile: rvb(0xfafafb),
        filet: rvb(0xe0e0e1),
        texte: rvb(0x333338),
        texte_second: rvb(0x75757a),
        texte_eteint: rvb(0xadadb0),
        survol: voile(false, 14),
        presse: voile(false, 33),
        plateau: Color32::TRANSPARENT,
        bord_plateau: Color32::TRANSPARENT,
        actif: rvb(0xdbdbdc),
        sur_actif: rvb(0x333338),
        accent: rvb(0x3584e4),
        accent_survol: rvb(0x498fe6),
        accent_presse: rvb(0x2d70c2),
        sur_accent: Color32::WHITE,
        selection: rvb(0x3584e4),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xe01b24),
        bandeau: Color32::from_rgba_premultiplied(0x30, 0x30, 0x33, 0xf2),
        sur_bandeau: gris(0xff),
        erreur_sur_bandeau: rvb(0xff7b63),
        ombre_capture: Color32::from_black_alpha(56),
        champ: rvb(0xebebec),
        bord_champ: Color32::TRANSPARENT,
        bouton: rvb(0xebebec),
        bord_bouton: Color32::TRANSPARENT,
        bord_bouton_bas: Color32::TRANSPARENT,
        groupe: rvb(0xebebec),
        fenetre: gris(0xff),
        pied_dialogue: gris(0xff),
    };

    /// GNOME sombre : barre d'en-tête `#2e2e32` sur fenêtre `#222226`.
    pub const LINUX_SOMBRE: Jetons = Jetons {
        sombre: true,
        chrome: rvb(0x2e2e32),
        toile: rvb(0x222226),
        filet: rvb(0x1d1d21),
        texte: gris(0xff),
        texte_second: rvb(0xa1a1a3),
        texte_eteint: rvb(0x6d6d71),
        survol: voile(true, 18),
        presse: voile(true, 41),
        plateau: Color32::TRANSPARENT,
        bord_plateau: Color32::TRANSPARENT,
        actif: rvb(0x4d4d51),
        sur_actif: gris(0xff),
        accent: rvb(0x3584e4),
        accent_survol: rvb(0x498fe6),
        accent_presse: rvb(0x2d70c2),
        sur_accent: Color32::WHITE,
        selection: rvb(0x3584e4),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xff7b63),
        bandeau: Color32::from_rgba_premultiplied(0x3a, 0x3a, 0x3e, 0xf2),
        sur_bandeau: gris(0xff),
        erreur_sur_bandeau: rvb(0xff7b63),
        ombre_capture: Color32::from_black_alpha(130),
        champ: rvb(0x434347),
        bord_champ: Color32::TRANSPARENT,
        bouton: rvb(0x434347),
        bord_bouton: Color32::TRANSPARENT,
        bord_bouton_bas: Color32::TRANSPARENT,
        groupe: rvb(0x434347),
        fenetre: rvb(0x36363a),
        pied_dialogue: rvb(0x36363a),
    };

    /// La nuit des contrôles flottants (issue #87, ADR 0065) : le panneau de RelyoHub, le même
    /// sous les trois systèmes et dans les deux thèmes. Il se pose sur une image quelconque : il
    /// ne s'accorde à aucune fenêtre.
    pub const NUIT: Jetons = Jetons {
        sombre: true,
        chrome: rvb(0x161a2a),
        toile: rvb(0x101422),
        filet: rvb(0x373a48),
        texte: gris(0xff),
        texte_second: rvb(0xbfc7db),
        texte_eteint: rvb(0x6b7288),
        survol: voile(true, 18),
        presse: voile(true, 36),
        plateau: Color32::TRANSPARENT,
        bord_plateau: Color32::TRANSPARENT,
        actif: rvb(0x1a437c),
        sur_actif: gris(0xff),
        accent: rvb(0x1679f6),
        accent_survol: rvb(0x2b86f8),
        accent_presse: rvb(0x0866ed),
        sur_accent: Color32::WHITE,
        selection: rvb(0x1679f6),
        sur_selection: Color32::WHITE,
        erreur: rvb(0xff8a8a),
        bandeau: Color32::from_rgba_premultiplied(0x15, 0x19, 0x28, 0xf2),
        sur_bandeau: gris(0xff),
        erreur_sur_bandeau: rvb(0xff8a8a),
        ombre_capture: Color32::from_black_alpha(130),
        champ: rvb(0x262b3c),
        bord_champ: rvb(0x3f4455),
        bouton: rvb(0x262b3c),
        bord_bouton: Color32::TRANSPARENT,
        bord_bouton_bas: Color32::TRANSPARENT,
        groupe: rvb(0x262b3c),
        fenetre: rvb(0x1b2032),
        pied_dialogue: rvb(0x1b2032),
    };

    /// Les valeurs relevées d'un système, dans un thème.
    pub fn releves(systeme: Systeme, sombre: bool) -> Jetons {
        match (systeme, sombre) {
            (Systeme::MacOs, false) => Jetons::MACOS_CLAIR,
            (Systeme::MacOs, true) => Jetons::MACOS_SOMBRE,
            (Systeme::Windows, false) => Jetons::WINDOWS_CLAIR,
            (Systeme::Windows, true) => Jetons::WINDOWS_SOMBRE,
            (Systeme::Linux, false) => Jetons::LINUX_CLAIR,
            (Systeme::Linux, true) => Jetons::LINUX_SOMBRE,
        }
    }

    /// Les valeurs relevées, puis ce que le système a dit de lui-même.
    pub fn du_systeme(systeme: Systeme, sombre: bool, lu: &natif::Couleurs) -> Jetons {
        let mut j = Jetons::releves(systeme, sombre);
        if let Some(fond) = lu.fenetre.map(opaque) {
            j.chrome = fond;
            j.fenetre = pose_sur(fond, j.fenetre);
            j.pied_dialogue = j.fenetre;
            // L'encre se pose sur le fond de la fenêtre, comme macOS la pose.
            let encre = |c: Option<Color32>, defaut| c.map_or(defaut, |c| pose_sur(fond, c));
            j.texte = encre(lu.texte, j.texte);
            j.texte_second = encre(lu.texte_second, j.texte_second);
            j.texte_eteint = encre(lu.texte_eteint, j.texte_eteint);
            j.filet = encre(lu.filet, j.filet);
        }
        if let Some(c) = lu.sous_la_page {
            j.toile = pose_sur(j.chrome, c);
        }
        if let Some(c) = lu.champ {
            j.champ = pose_sur(j.chrome, c);
        }
        if let Some(c) = lu.erreur {
            j.erreur = pose_sur(j.chrome, c);
        }
        if let Some(accent) = lu.accent.map(opaque) {
            j.accent = accent;
            match systeme {
                // macOS ne change pas un bouton survolé ; il l'assombrit sous le doigt.
                Systeme::MacOs => {
                    j.accent_survol = accent;
                    j.accent_presse = melange(accent, Color32::BLACK, 0.15);
                }
                // Fluent : l'accent à 90 % survolé, à 80 % pressé, sur le fond.
                Systeme::Windows => {
                    j.accent_survol = melange(accent, j.chrome, 0.10);
                    j.accent_presse = melange(accent, j.chrome, 0.20);
                    j.actif = accent;
                }
                Systeme::Linux => {
                    j.accent_survol = melange(accent, Color32::WHITE, 0.10);
                    j.accent_presse = melange(accent, Color32::BLACK, 0.15);
                }
            }
            j.sur_accent = encre_sur(accent, j.sur_accent);
            if systeme == Systeme::Windows {
                j.sur_actif = j.sur_accent;
            }
            j.selection = lu.selection.map_or(accent, opaque);
            j.sur_selection = encre_sur(j.selection, j.sur_selection);
        }
        j
    }
}

/// L'encre posée sur une couleur pleine : celle du système, sauf si elle ne s'y lit pas
/// même à 3:1 — un accent jaune sous un texte blanc —, auquel cas l'autre.
pub fn encre_sur(fond: Color32, voulue: Color32) -> Color32 {
    if contraste(voulue, fond) >= 3.0 {
        return voulue;
    }
    let (noire, blanche) = (gris(0x1d), Color32::WHITE);
    if contraste(noire, fond) >= contraste(blanche, fond) {
        noire
    } else {
        blanche
    }
}

fn opaque(c: Color32) -> Color32 {
    Color32::from_rgb(c.r(), c.g(), c.b())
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

pub fn contraste(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// L'apparence de l'application : un système, ses mesures, ses deux thèmes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allure {
    pub systeme: Systeme,
    pub mesures: Mesures,
    pub clair: Jetons,
    pub sombre: Jetons,
    /// Le système demande de réduire les animations : les gestes des icônes, les fondus et
    /// les glissements deviennent des changements d'un coup.
    pub mouvement_reduit: bool,
}

impl Allure {
    pub fn de(systeme: Systeme, lu: &Lecture) -> Allure {
        Allure {
            systeme,
            mesures: Mesures::de(systeme, lu.version),
            clair: Jetons::du_systeme(systeme, false, &lu.clair),
            sombre: Jetons::du_systeme(systeme, true, &lu.sombre),
            mouvement_reduit: lu.mouvement_reduit,
        }
    }

    pub fn du_theme(&self, theme: Theme) -> Jetons {
        match theme {
            Theme::Dark => self.sombre,
            Theme::Light => self.clair,
        }
    }
}

static ALLURE: OnceLock<Allure> = OnceLock::new();

/// L'allure de l'application. Avant [`installer`] — dans un test —, les valeurs relevées
/// du système, sans rien lui demander.
pub fn allure() -> &'static Allure {
    ALLURE.get_or_init(|| Allure::de(Systeme::choisi(), &Lecture::default()))
}

/// Les jetons du thème affiché, ou ceux de la nuit dans [`de_nuit`].
pub fn jetons(ctx: &egui::Context) -> Jetons {
    if ctx.data(|d| d.get_temp(marque_de_nuit())).unwrap_or(false) {
        Jetons::NUIT
    } else {
        allure().du_theme(ctx.theme())
    }
}

fn marque_de_nuit() -> egui::Id {
    egui::Id::unique("de-nuit")
}

/// Montre `contenu` de nuit ([`Jetons::NUIT`]), quel que soit le thème : lui, et les menus et
/// les infobulles qu'il ouvre. Ceux-là sont des zones à part, qui prennent le style du contexte
/// et non celui de `ui` : sans lui, un menu clair porterait des encres de nuit.
pub fn de_nuit<R>(ui: &mut egui::Ui, contenu: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let jour = ctx.global_style();
    let nuit = Arc::new(egui::Style {
        visuals: visuels(&Jetons::NUIT, mesures()),
        ..(*jour).clone()
    });
    let avant = ctx.data_mut(|d| {
        let avant: Option<bool> = d.get_temp(marque_de_nuit());
        d.insert_temp(marque_de_nuit(), true);
        avant.unwrap_or(false)
    });
    ctx.set_global_style(Arc::clone(&nuit));
    let rendu = ui
        .scope(|ui| {
            ui.set_style(nuit);
            contenu(ui)
        })
        .inner;
    ctx.set_global_style(jour);
    ctx.data_mut(|d| d.insert_temp(marque_de_nuit(), avant));
    rendu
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

/// Installe l'allure, la police et les deux thèmes. À appeler une fois, à la création de la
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
    for theme in [Theme::Dark, Theme::Light] {
        let j = allure.du_theme(theme);
        ctx.style_mut_of(theme, |style| {
            style.visuals = visuels(&j, &m);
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
            s.menu_margin = Margin::same(if m.dialogue == Dialogue::Alerte { 5 } else { 4 });
            s.scroll = egui::style::ScrollStyle::floating();
            style.interaction.tooltip_delay = 0.35;
            style.interaction.show_tooltips_only_when_still = false;
            style.animation_time = duree(0.14);
        });
    }
    match std::env::var("CAPTURE_CRAFT_THEME").as_deref() {
        Ok("clair") => ctx.set_theme(Theme::Light),
        Ok("sombre") => ctx.set_theme(Theme::Dark),
        _ => ctx.set_theme(ThemePreference::System),
    }
    // egui agrandirait toute l'interface, dans toutes les fenêtres, à `Ctrl+=`, `Ctrl+-` et
    // `Ctrl+0` : les deux premiers sont au zoom de la toile de l'éditeur (issue #56).
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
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
pub fn ombre_de_fenetre(j: &Jetons, m: &Mesures) -> Shadow {
    match m.dialogue {
        // Une alerte de macOS : large et douce.
        Dialogue::Alerte => Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 140 } else { 60 }),
        },
        // Fluent, élévation 128 : dialogue.
        Dialogue::Contenu => Shadow {
            offset: [0, 32],
            blur: 64,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 94 } else { 48 }),
        },
        Dialogue::Adwaita => Shadow {
            offset: [0, 4],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 110 } else { 50 }),
        },
    }
}

fn visuels(j: &Jetons, m: &Mesures) -> Visuals {
    let mut v = if j.sombre {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let arrondi = CornerRadius::same(m.arrondi.min(12));
    v.panel_fill = j.chrome;
    v.window_fill = j.fenetre;
    v.window_stroke = Stroke::new(1.0, j.filet);
    v.window_corner_radius = CornerRadius::same(m.arrondi_fenetre);
    v.menu_corner_radius = CornerRadius::same(m.arrondi_menu);
    v.window_shadow = ombre_de_fenetre(j, m);
    // Menus et infobulles.
    v.popup_shadow = match m.dialogue {
        Dialogue::Contenu => Shadow {
            offset: [0, 8],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 66 } else { 36 }),
        },
        _ => Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(if j.sombre { 110 } else { 40 }),
        },
    };
    v.extreme_bg_color = j.champ;
    v.text_edit_bg_color = Some(j.champ);
    v.faint_bg_color = j.groupe;
    v.override_text_color = None;
    v.hyperlink_color = j.accent;
    v.error_fg_color = j.erreur;
    v.selection.bg_fill = j.accent.gamma_multiply(if j.sombre { 0.55 } else { 0.30 });
    v.selection.stroke = Stroke::new(1.0, j.accent);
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
    // L'article survolé d'un menu : l'accent sous macOS, un voile ailleurs.
    let (survol_menu, encre_menu) = match m.dialogue {
        Dialogue::Alerte => (j.accent, j.sur_accent),
        _ => (pose_sur(j.fenetre, j.survol), j.texte),
    };
    w.hovered.weak_bg_fill = survol_menu;
    w.hovered.bg_fill = j.texte_second;
    w.hovered.bg_stroke = Stroke::NONE;
    w.hovered.fg_stroke = Stroke::new(1.0, encre_menu);
    w.hovered.corner_radius = arrondi;
    w.hovered.expansion = 0.0;
    w.active.weak_bg_fill = survol_menu;
    w.active.bg_fill = j.texte_second;
    w.active.bg_stroke = Stroke::NONE;
    w.active.fg_stroke = Stroke::new(1.0, encre_menu);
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

    /// Les paires texte/fond d'un thème, avec le plancher qu'elles doivent tenir.
    ///
    /// Le plancher est 4,5:1 (WCAG, AA), sauf là où le système lui-même descend en dessous :
    /// l'application reprend alors sa valeur, et seulement celle-là — 3:1 au moins, le seuil
    /// des grands textes et des éléments graphiques. Chaque exception est nommée ici, avec
    /// ce que le système fait.
    fn paires(s: Systeme, j: &Jetons) -> Vec<(&'static str, Color32, Color32, f32)> {
        let bandeau = pose_sur(j.toile, j.bandeau);
        // macOS : le texte second est un noir à 50 % — 3,9:1 sur une fenêtre blanche —, et
        // le bouton par défaut écrit en blanc sur le bleu système — 4,0:1. GNOME : le texte
        // atténué de libadwaita est l'encre à 55 %, et le bouton d'accent écrit en blanc
        // sur `#3584e4` — 3,9:1.
        let second = match (s, j.sombre) {
            (Systeme::MacOs, false) | (Systeme::Linux, _) => 3.0,
            _ => 4.5,
        };
        let sur_accent = match s {
            Systeme::MacOs | Systeme::Linux => 3.0,
            Systeme::Windows => 4.5,
        };
        // Windows : Fluent éclaircit l'accent pressé — l'accent à 80 % sur le fond —, sous
        // la même encre blanche : 4,0:1, le temps d'un clic.
        let presse = 3.0_f32.min(sur_accent);
        vec![
            ("texte sur le chrome", j.texte, j.chrome, 4.5),
            ("texte sur la toile", j.texte, j.toile, 4.5),
            ("texte sur un champ", j.texte, j.champ, 4.5),
            ("texte sur un bouton", j.texte, j.bouton, 4.5),
            ("texte sur un dialogue", j.texte, j.fenetre, 4.5),
            (
                "texte sur le pied d'un dialogue",
                j.texte,
                j.pied_dialogue,
                4.5,
            ),
            (
                "texte second sur le chrome",
                j.texte_second,
                j.chrome,
                second,
            ),
            ("texte second sur la toile", j.texte_second, j.toile, second),
            (
                "texte second sur un dialogue",
                j.texte_second,
                j.fenetre,
                second,
            ),
            ("touche sur son creux", j.texte_second, j.groupe, second),
            ("texte sur l'accent", j.sur_accent, j.accent, sur_accent),
            (
                "texte sur l'accent survolé",
                j.sur_accent,
                j.accent_survol,
                sur_accent,
            ),
            (
                "texte sur l'accent pressé",
                j.sur_accent,
                j.accent_presse,
                presse,
            ),
            (
                "texte sur la sélection",
                j.sur_selection,
                j.selection,
                sur_accent,
            ),
            // Le choix en vigueur d'un contrôle segmenté, dans les réglages : un texte.
            ("texte sur le choix en vigueur", j.sur_actif, j.actif, 4.5),
            ("message sur le bandeau", j.sur_bandeau, bandeau, 4.5),
            ("échec sur le bandeau", j.erreur_sur_bandeau, bandeau, 3.0),
            // Des graphismes, pas du texte : WCAG 1.4.11, 3:1.
            ("icône sur l'outil en main", j.sur_actif, j.actif, 3.0),
            ("icône d'échec sur le chrome", j.erreur, j.chrome, 3.0),
        ]
    }

    /// Tout texte de l'interface se lit sur ce qui le porte, dans chaque système et chaque
    /// thème, au plancher de [`paires`].
    #[test]
    fn chaque_texte_se_lit_sur_son_fond() {
        let mut echecs = Vec::new();
        for s in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
            for sombre in [false, true] {
                let j = Jetons::releves(s, sombre);
                assert_eq!(j.sombre, sombre, "{s:?}");
                for (nom, encre, fond, plancher) in paires(s, &j) {
                    let c = contraste(encre, fond);
                    if c < plancher {
                        echecs.push(format!(
                            "{s:?} {} — {nom} : {c:.2}:1, sous {plancher}:1",
                            if sombre { "sombre" } else { "clair" }
                        ));
                    }
                }
            }
        }
        // La nuit n'est d'aucun système : rien ne l'excuse de descendre sous le plancher.
        for (nom, encre, fond, plancher) in paires(Systeme::Windows, &Jetons::NUIT) {
            // Le bouton bleu de RelyoHub écrit en blanc, comme celui de macOS.
            let plancher = match nom {
                "texte sur l'accent" | "texte sur l'accent survolé" | "texte sur la sélection" => {
                    3.0
                }
                _ => plancher,
            };
            let c = contraste(encre, fond);
            if c < plancher {
                echecs.push(format!("nuit — {nom} : {c:.2}:1, sous {plancher}:1"));
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// La nuit vaut pour ce qu'on y montre, ses menus et ses infobulles compris, et pour rien de
    /// ce qui suit : le thème de l'application revient.
    #[test]
    fn la_nuit_ne_deborde_pas_de_ce_qu_on_y_montre() {
        let ctx = egui::Context::default();
        installer(&ctx);
        ctx.set_theme(Theme::Light);
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
            let jour = jetons(ui.ctx());
            assert!(!jour.sombre);
            let fond = ui.ctx().global_style().visuals.window_fill;
            de_nuit(ui, |ui| {
                assert_eq!(jetons(ui.ctx()), Jetons::NUIT);
                assert_eq!(ui.visuals().window_fill, Jetons::NUIT.fenetre);
                let global = ui.ctx().global_style().visuals.window_fill;
                assert_eq!(global, Jetons::NUIT.fenetre, "un menu prendrait le jour");
                de_nuit(ui, |_| ());
                assert_eq!(jetons(ui.ctx()), Jetons::NUIT, "une nuit dans la nuit");
            });
            assert_eq!(jetons(ui.ctx()), jour);
            assert_eq!(ui.visuals().window_fill, fond);
            assert_eq!(ui.ctx().global_style().visuals.window_fill, fond);
        });
        sortie.textures_delta.clear();
    }

    /// Ce que le système dit remplace ce qui a été relevé : l'accent choisi dans ses
    /// réglages, ses couleurs de fenêtre et de texte, posées sur leur fond.
    #[test]
    fn le_systeme_remplace_les_valeurs_relevees() {
        let violet = Color32::from_rgb(0x9a, 0x4f, 0xd8);
        let lu = natif::Couleurs {
            fenetre: Some(gris(0xec)),
            texte: Some(Color32::from_rgba_unmultiplied(0, 0, 0, 216)),
            accent: Some(violet),
            ..natif::Couleurs::default()
        };
        let j = Jetons::du_systeme(Systeme::MacOs, false, &lu);
        assert_eq!(j.chrome, gris(0xec));
        assert_eq!(j.accent, violet);
        assert_eq!(j.selection, violet);
        // Le noir à 85 % posé sur `#ececec`.
        assert_eq!(j.texte, gris(0x24));
        // Ce que le système n'a pas dit reste relevé.
        assert_eq!(j.toile, Jetons::MACOS_CLAIR.toile);

        let w = Jetons::du_systeme(Systeme::Windows, true, &lu);
        assert_eq!(w.accent, violet);
        assert_eq!(w.actif, violet, "Windows coche d'accent l'outil en main");
        assert_ne!(w.accent_survol, violet, "Fluent atténue l'accent survolé");
    }

    /// Un accent sur lequel l'encre du système ne se lit pas prend l'autre : un jaune garde
    /// une encre sombre plutôt qu'un blanc à 1,5:1.
    #[test]
    fn un_accent_clair_prend_une_encre_sombre() {
        let jaune = Color32::from_rgb(0xff, 0xcc, 0x00);
        let lu = natif::Couleurs {
            accent: Some(jaune),
            ..natif::Couleurs::default()
        };
        let j = Jetons::du_systeme(Systeme::MacOs, false, &lu);
        assert!(contraste(j.sur_accent, j.accent) >= 3.0);
        assert_ne!(j.sur_accent, Color32::WHITE);
        let bleu = Jetons::du_systeme(Systeme::MacOs, false, &natif::Couleurs::default());
        assert_eq!(bleu.sur_accent, Color32::WHITE);
    }

    #[test]
    fn macos_avant_26_n_a_pas_de_capsules() {
        assert!(Mesures::de(Systeme::MacOs, Some(27)).plateaux);
        assert!(Mesures::de(Systeme::MacOs, None).plateaux);
        assert!(!Mesures::de(Systeme::MacOs, Some(15)).plateaux);
        assert!(!Mesures::de(Systeme::Windows, Some(27)).plateaux);
    }

    #[test]
    fn une_capsule_est_bornee_a_la_demi_hauteur() {
        let cadre = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(80.0, 28.0));
        assert_eq!(arrondi_de(cadre, CAPSULE), CornerRadius::same(14));
        assert_eq!(arrondi_de(cadre, 4), CornerRadius::same(4));
    }
}
