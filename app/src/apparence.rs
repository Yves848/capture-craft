//! L'apparence de l'éditeur : les jetons de couleur des deux thèmes, la police, les tailles
//! (issue #7). Le thème suit celui du système, clair ou sombre ; la variable d'environnement
//! `CAPTURE_CRAFT_THEME` (`clair` ou `sombre`) l'impose — utile là où le système ne le dit
//! pas, sous Linux par exemple.
//!
//! Le reste de l'interface ne nomme aucune couleur : il demande ses jetons à [`jetons`].

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Theme, ThemePreference, Visuals,
};

/// La famille grasse de l'interface : la police du système en semi-gras, Inter Bold à
/// défaut.
pub const GRAS: &str = "gras";

/// Hauteur des rangées et des contrôles, en points.
pub const HAUTEUR_OUTILS: f32 = 46.0;
pub const HAUTEUR_REGLAGES: f32 = 36.0;
pub const HAUTEUR_ETAT: f32 = 26.0;
pub const BOUTON: f32 = 30.0;
pub const ARRONDI: u8 = 7;

/// Les couleurs d'un thème. Chaque champ dit un rôle, pas une teinte.
#[derive(Clone, Copy, Debug)]
pub struct Jetons {
    pub sombre: bool,
    /// Le chrome : barres d'outils, de réglages, d'état.
    pub chrome: Color32,
    /// La toile, sous la capture : en retrait du chrome.
    pub toile: Color32,
    /// Les filets d'un pixel entre les zones.
    pub filet: Color32,
    pub texte: Color32,
    pub texte_second: Color32,
    pub texte_eteint: Color32,
    /// Le fond d'un contrôle survolé, puis pressé.
    pub survol: Color32,
    pub presse: Color32,
    /// Le fond d'un groupe de boutons — les outils.
    pub groupe: Color32,
    /// L'accent : l'outil en main, la sélection, l'action principale. Un texte blanc s'y
    /// lit (4,5:1 au moins) : plus sombre que le bleu système, et plus sombre encore au
    /// survol plutôt que plus clair.
    pub accent: Color32,
    pub accent_survol: Color32,
    pub sur_accent: Color32,
    pub erreur: Color32,
    /// Le bandeau des messages, sombre dans les deux thèmes.
    pub bandeau: Color32,
    pub sur_bandeau: Color32,
    pub ombre_capture: Color32,
    pub champ: Color32,
    pub bouton: Color32,
    pub bord_bouton: Color32,
}

impl Jetons {
    pub const SOMBRE: Jetons = Jetons {
        sombre: true,
        chrome: Color32::from_rgb(0x28, 0x28, 0x2b),
        toile: Color32::from_rgb(0x19, 0x19, 0x1b),
        filet: Color32::from_rgb(0x3a, 0x3a, 0x3e),
        texte: Color32::from_rgb(0xec, 0xec, 0xee),
        texte_second: Color32::from_rgb(0x9e, 0x9e, 0xa5),
        texte_eteint: Color32::from_rgb(0x5d, 0x5d, 0x63),
        survol: Color32::from_rgba_premultiplied(0x16, 0x16, 0x16, 0x16),
        presse: Color32::from_rgba_premultiplied(0x26, 0x26, 0x26, 0x26),
        groupe: Color32::from_rgb(0x1f, 0x1f, 0x22),
        accent: Color32::from_rgb(0x0a, 0x6c, 0xff),
        accent_survol: Color32::from_rgb(0x00, 0x5f, 0xe0),
        sur_accent: Color32::WHITE,
        erreur: Color32::from_rgb(0xff, 0x6b, 0x61),
        bandeau: Color32::from_rgba_premultiplied(0x34, 0x34, 0x38, 0xf5),
        sur_bandeau: Color32::from_rgb(0xf5, 0xf5, 0xf7),
        ombre_capture: Color32::from_black_alpha(150),
        champ: Color32::from_rgb(0x1c, 0x1c, 0x1f),
        bouton: Color32::from_rgb(0x3a, 0x3a, 0x3e),
        bord_bouton: Color32::from_rgb(0x4a, 0x4a, 0x4f),
    };

    pub const CLAIR: Jetons = Jetons {
        sombre: false,
        chrome: Color32::from_rgb(0xf5, 0xf5, 0xf6),
        toile: Color32::from_rgb(0xdd, 0xdd, 0xe0),
        filet: Color32::from_rgb(0xd4, 0xd4, 0xd8),
        texte: Color32::from_rgb(0x1d, 0x1d, 0x1f),
        texte_second: Color32::from_rgb(0x5c, 0x5c, 0x62),
        texte_eteint: Color32::from_rgb(0xb2, 0xb2, 0xb8),
        survol: Color32::from_rgba_premultiplied(0, 0, 0, 0x10),
        presse: Color32::from_rgba_premultiplied(0, 0, 0, 0x1c),
        groupe: Color32::from_rgb(0xe8, 0xe8, 0xeb),
        accent: Color32::from_rgb(0x00, 0x68, 0xd6),
        accent_survol: Color32::from_rgb(0x00, 0x5b, 0xbf),
        sur_accent: Color32::WHITE,
        erreur: Color32::from_rgb(0xd7, 0x00, 0x15),
        bandeau: Color32::from_rgba_premultiplied(0x2a, 0x2a, 0x2d, 0xf5),
        sur_bandeau: Color32::from_rgb(0xf5, 0xf5, 0xf7),
        ombre_capture: Color32::from_black_alpha(70),
        champ: Color32::WHITE,
        bouton: Color32::WHITE,
        bord_bouton: Color32::from_rgb(0xc8, 0xc8, 0xcd),
    };

    pub fn du_theme(theme: Theme) -> Jetons {
        match theme {
            Theme::Dark => Jetons::SOMBRE,
            Theme::Light => Jetons::CLAIR,
        }
    }

    /// Le texte posé sur le bandeau des messages quand il signale un échec : lisible sur le
    /// bandeau sombre, quel que soit le thème.
    pub fn erreur_sur_bandeau(&self) -> Color32 {
        Color32::from_rgb(0xff, 0x7a, 0x70)
    }
}

/// Les jetons du thème affiché.
pub fn jetons(ctx: &egui::Context) -> Jetons {
    Jetons::du_theme(ctx.theme())
}

/// Installe la police et les deux thèmes. À appeler une fois, à la création de la fenêtre.
pub fn installer(ctx: &egui::Context) {
    installer_la_police(ctx);
    for theme in [Theme::Dark, Theme::Light] {
        let j = Jetons::du_theme(theme);
        ctx.style_mut_of(theme, |style| {
            style.visuals = visuels(&j);
            style.text_styles = [
                (TextStyle::Small, FontId::proportional(11.0)),
                (TextStyle::Body, FontId::proportional(13.0)),
                (TextStyle::Button, FontId::proportional(13.0)),
                (TextStyle::Monospace, FontId::monospace(12.0)),
                (
                    TextStyle::Heading,
                    FontId::new(17.0, FontFamily::Name(GRAS.into())),
                ),
            ]
            .into();
            let s = &mut style.spacing;
            s.item_spacing = egui::vec2(8.0, 6.0);
            s.button_padding = egui::vec2(12.0, 5.0);
            s.interact_size.y = 28.0;
            s.window_margin = Margin::same(18);
            s.menu_margin = Margin::same(8);
            style.interaction.tooltip_delay = 0.35;
            style.interaction.show_tooltips_only_when_still = false;
            style.animation_time = 0.14;
        });
    }
    match std::env::var("CAPTURE_CRAFT_THEME").as_deref() {
        Ok("clair") => ctx.set_theme(Theme::Light),
        Ok("sombre") => ctx.set_theme(Theme::Dark),
        _ => ctx.set_theme(ThemePreference::System),
    }
}

/// La police de l'interface du système, régulière et grasse : SF Pro sous macOS, Segoe UI
/// sous Windows (issue #9 : « l'UI me sort un peu de l'univers Apple »). `None` ailleurs, ou
/// si le fichier n'a pas pu être lu : Inter la remplace, et rien d'autre ne change.
///
/// Elle ne sert qu'à l'interface. Le texte d'une annotation est rendu en Inter, embarquée,
/// pour être le même sur toutes les machines (ADR 0006).
fn police_du_systeme() -> Option<(FontData, FontData)> {
    #[cfg(target_os = "macos")]
    {
        // Une police variable, dont la taille optique vaut 28 par défaut — le dessin
        // « Display », serré, des grands titres. macOS passe au dessin « Text » sous 20
        // points ; l'interface n'emploie guère plus de 17.
        let sf = FontData::from_owned(std::fs::read("/System/Library/Fonts/SFNS.ttf").ok()?);
        let graisse = |wght: f32| egui::FontTweak {
            coords: egui::epaint::text::VariationCoords::new([(b"opsz", 17.0), (b"wght", wght)]),
            ..egui::FontTweak::default()
        };
        Some((sf.clone().tweak(graisse(400.0)), sf.tweak(graisse(590.0))))
    }
    #[cfg(target_os = "windows")]
    {
        let dossier = std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("Fonts");
        let lire = |nom: &str| {
            std::fs::read(dossier.join(nom))
                .ok()
                .map(FontData::from_owned)
        };
        Some((lire("segoeui.ttf")?, lire("seguisb.ttf")?))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    None
}

fn installer_la_police(ctx: &egui::Context) {
    ctx.set_fonts(definitions(police_du_systeme()));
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

fn visuels(j: &Jetons) -> Visuals {
    let mut v = if j.sombre {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let arrondi = CornerRadius::same(ARRONDI);
    v.panel_fill = j.chrome;
    v.window_fill = j.chrome;
    v.window_stroke = Stroke::new(1.0, j.filet);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(9);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(if j.sombre { 120 } else { 50 }),
    };
    v.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(if j.sombre { 110 } else { 40 }),
    };
    v.extreme_bg_color = j.champ;
    v.text_edit_bg_color = Some(j.champ);
    v.faint_bg_color = j.groupe;
    v.override_text_color = None;
    v.hyperlink_color = j.accent;
    v.error_fg_color = j.erreur;
    v.selection.bg_fill = j.accent.gamma_multiply(if j.sombre { 0.55 } else { 0.30 });
    v.selection.stroke = Stroke::new(1.0, j.accent);
    v.text_cursor.stroke = Stroke::new(1.5, j.accent);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = j.chrome;
    w.noninteractive.weak_bg_fill = j.chrome;
    w.noninteractive.bg_stroke = Stroke::new(1.0, j.filet);
    w.noninteractive.fg_stroke = Stroke::new(1.0, j.texte);
    w.noninteractive.corner_radius = arrondi;
    w.inactive.weak_bg_fill = j.bouton;
    w.inactive.bg_fill = j.bouton;
    w.inactive.bg_stroke = Stroke::new(1.0, j.bord_bouton);
    w.inactive.fg_stroke = Stroke::new(1.0, j.texte);
    w.inactive.corner_radius = arrondi;
    w.hovered.weak_bg_fill = j.bouton;
    w.hovered.bg_fill = j.bouton;
    w.hovered.bg_stroke = Stroke::new(1.0, j.texte_second);
    w.hovered.fg_stroke = Stroke::new(1.0, j.texte);
    w.hovered.corner_radius = arrondi;
    w.hovered.expansion = 0.0;
    w.active.weak_bg_fill = j.groupe;
    w.active.bg_fill = j.groupe;
    w.active.bg_stroke = Stroke::new(1.0, j.accent);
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
        let largeur = ctx.fonts_mut(|f| {
            f.layout_no_wrap(
                "Capture-Craft capture une zone".into(),
                FontId::new(13.0, famille),
                Color32::WHITE,
            )
            .size()
            .x
        });
        largeur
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
        let systeme = police_du_systeme().expect("la police de l'interface du système");
        let avec = largeur(definitions(Some(systeme.clone())), FontFamily::Proportional);
        let sans = largeur(definitions(None), FontFamily::Proportional);
        assert_ne!(avec, sans);
        let gras = largeur(definitions(Some(systeme)), FontFamily::Name(GRAS.into()));
        assert!(
            gras > avec,
            "la grasse est plus large : {gras} contre {avec}"
        );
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

    fn contraste(a: Color32, b: Color32) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Une couleur translucide (prémultipliée) posée sur un fond opaque.
    fn pose_sur(voile: Color32, fond: Color32) -> Color32 {
        let a = voile.a() as f32 / 255.0;
        let canal = |v: u8, f: u8| (v as f32 + f as f32 * (1.0 - a)).round() as u8;
        Color32::from_rgb(
            canal(voile.r(), fond.r()),
            canal(voile.g(), fond.g()),
            canal(voile.b(), fond.b()),
        )
    }

    /// Tout texte de l'interface se lit à 4,5:1 au moins sur ce qui le porte (WCAG, AA) ;
    /// seul le texte des contrôles désactivés en est dispensé.
    #[test]
    fn chaque_texte_se_lit_sur_son_fond_dans_les_deux_themes() {
        for j in [Jetons::SOMBRE, Jetons::CLAIR] {
            let bandeau = pose_sur(j.bandeau, j.toile);
            let paires = [
                ("texte sur le chrome", j.texte, j.chrome),
                ("texte second sur le chrome", j.texte_second, j.chrome),
                ("texte second sur la toile", j.texte_second, j.toile),
                // La bibliothèque (issue #10) : les mois et les légendes sur la toile, le
                // champ de recherche. Pas d'« erreur sur la toile » : 3,97:1 en clair, la
                // grille signale un document illisible par une icône.
                ("texte sur la toile", j.texte, j.toile),
                ("texte sur un champ", j.texte, j.champ),
                ("texte second sur un champ", j.texte_second, j.champ),
                ("touche sur son fond", j.texte_second, j.groupe),
                ("texte sur un bouton", j.texte, j.bouton),
                ("texte sur l'accent", j.sur_accent, j.accent),
                ("texte sur l'accent survolé", j.sur_accent, j.accent_survol),
                ("erreur sur le chrome", j.erreur, j.chrome),
                ("message sur le bandeau", j.sur_bandeau, bandeau),
                ("échec sur le bandeau", j.erreur_sur_bandeau(), bandeau),
            ];
            for (nom, encre, fond) in paires {
                let c = contraste(encre, fond);
                assert!(
                    c >= 4.5,
                    "thème {} — {nom} : {c:.2}:1, sous 4,5:1",
                    if j.sombre { "sombre" } else { "clair" }
                );
            }
        }
    }
}
