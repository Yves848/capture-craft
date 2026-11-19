//! Ce que le système dit de sa propre apparence (issue #16, ADR 0021) : sa couleur
//! d'accentuation, sous macOS les couleurs mêmes de ses fenêtres et de ses textes, le
//! contraste accru et le mouvement réduit.
//!
//! Tout est lu une fois, au lancement. Ce que le système ne dit pas, ou qu'on n'a pas pu
//! lire, reste `None` : l'apparence garde alors les valeurs relevées sur ce système
//! (`apparence::Jetons`), et rien d'autre ne change.

use eframe::egui::Color32;

/// Les couleurs d'un thème, clair ou sombre, telles que le système les donne. Elles peuvent
/// être translucides — le texte de macOS est un noir ou un blanc à 85 % — : l'apparence les
/// pose sur leur fond.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Couleurs {
    /// Le fond des fenêtres : `windowBackgroundColor` sous macOS.
    pub fenetre: Option<Color32>,
    /// Ce qui est derrière un document : `underPageBackgroundColor`.
    pub sous_la_page: Option<Color32>,
    /// Le fond d'un champ de saisie : `textBackgroundColor`.
    pub champ: Option<Color32>,
    pub filet: Option<Color32>,
    pub texte: Option<Color32>,
    pub texte_second: Option<Color32>,
    pub texte_eteint: Option<Color32>,
    /// La couleur d'accentuation, telle qu'elle remplit un bouton.
    pub accent: Option<Color32>,
    /// Un élément choisi dans une liste ou une grille : `selectedContentBackgroundColor`.
    pub selection: Option<Color32>,
    /// Le rouge du système, pour l'icône d'un échec.
    pub erreur: Option<Color32>,
}

/// Ce que le système a dit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lecture {
    pub clair: Couleurs,
    pub sombre: Couleurs,
    /// L'utilisateur a demandé au système de réduire les animations.
    pub mouvement_reduit: bool,
    /// macOS : la version majeure du système. macOS 26 a mis la barre d'outils en capsules
    /// de verre ; avant, ses boutons étaient nus.
    pub version: Option<u32>,
}

/// Lit le système sur lequel l'application tourne.
pub fn lire() -> Lecture {
    systeme::lire()
}

/// Une composante entre 0 et 1, en octet.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn octet(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(target_os = "macos")]
mod systeme {
    use std::cell::Cell;

    use block2::StackBlock;
    use eframe::egui::Color32;
    use objc2::rc::Retained;
    use objc2_app_kit::{
        NSAppearance, NSAppearanceName, NSAppearanceNameAccessibilityHighContrastAqua,
        NSAppearanceNameAccessibilityHighContrastDarkAqua, NSAppearanceNameAqua,
        NSAppearanceNameDarkAqua, NSColor, NSColorSpace, NSWorkspace,
    };
    use objc2_foundation::NSProcessInfo;

    use super::{Couleurs, Lecture, octet};

    fn en_srvb(couleur: Retained<NSColor>) -> Option<Color32> {
        let c = couleur.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
        Some(Color32::from_rgba_unmultiplied(
            octet(c.redComponent()),
            octet(c.greenComponent()),
            octet(c.blueComponent()),
            octet(c.alphaComponent()),
        ))
    }

    /// Les couleurs du système résolues pour une apparence : les couleurs de macOS sont
    /// « dynamiques », chacune vaut autre chose en clair et en sombre.
    fn dans(nom: &NSAppearanceName) -> Couleurs {
        let Some(apparence) = NSAppearance::appearanceNamed(nom) else {
            return Couleurs::default();
        };
        let lues = Cell::new(Couleurs::default());
        let bloc = StackBlock::new(|| {
            lues.set(Couleurs {
                fenetre: en_srvb(NSColor::windowBackgroundColor()),
                sous_la_page: en_srvb(NSColor::underPageBackgroundColor()),
                champ: en_srvb(NSColor::textBackgroundColor()),
                filet: en_srvb(NSColor::separatorColor()),
                texte: en_srvb(NSColor::labelColor()),
                texte_second: en_srvb(NSColor::secondaryLabelColor()),
                texte_eteint: en_srvb(NSColor::tertiaryLabelColor()),
                accent: en_srvb(NSColor::controlAccentColor()),
                selection: en_srvb(NSColor::selectedContentBackgroundColor()),
                erreur: en_srvb(NSColor::systemRedColor()),
            });
        });
        apparence.performAsCurrentDrawingAppearance(&bloc);
        lues.get()
    }

    pub fn lire() -> Lecture {
        let espace = NSWorkspace::sharedWorkspace();
        // « Augmenter le contraste » : macOS a ses apparences à lui pour ce réglage, aux
        // textes plus sombres et aux filets plus nets. Les lire, c'est le respecter.
        let (clair, sombre) = unsafe {
            if espace.accessibilityDisplayShouldIncreaseContrast() {
                (
                    NSAppearanceNameAccessibilityHighContrastAqua,
                    NSAppearanceNameAccessibilityHighContrastDarkAqua,
                )
            } else {
                (NSAppearanceNameAqua, NSAppearanceNameDarkAqua)
            }
        };
        let version = NSProcessInfo::processInfo()
            .operatingSystemVersion()
            .majorVersion;
        Lecture {
            clair: dans(clair),
            sombre: dans(sombre),
            mouvement_reduit: espace.accessibilityDisplayShouldReduceMotion(),
            version: u32::try_from(version).ok(),
        }
    }
}

#[cfg(target_os = "windows")]
mod systeme {
    use eframe::egui::Color32;

    use super::{Couleurs, Lecture};

    /// La palette d'accentuation que Windows tire de la couleur choisie dans Paramètres :
    /// huit couleurs de quatre octets, de la plus claire à la plus sombre — Light3, Light2,
    /// Light1, la couleur même, Dark1, Dark2, Dark3, et une huitième inutilisée.
    fn palette() -> Option<[Color32; 8]> {
        use windows::Win32::System::Registry::{
            HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW,
        };
        use windows::core::w;

        let mut octets = [0u8; 32];
        let mut taille = octets.len() as u32;
        let code = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent"),
                w!("AccentPalette"),
                RRF_RT_REG_BINARY,
                None,
                Some(octets.as_mut_ptr().cast()),
                Some(&mut taille),
            )
        };
        if code.is_err() || taille != 32 {
            return None;
        }
        Some(super::palette_de(&octets))
    }

    /// « Effets d'animation » des Paramètres d'accessibilité.
    fn animations() -> Option<bool> {
        use windows::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        };
        use windows::core::BOOL;
        let mut actives = BOOL(1);
        unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some((&mut actives as *mut BOOL).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .ok()?;
        Some(actives.as_bool())
    }

    pub fn lire() -> Lecture {
        // Fluent remplit un bouton d'accent de Dark1 en thème clair, de Light2 en sombre.
        let (clair, sombre) = match palette() {
            Some(p) => (Some(p[4]), Some(p[1])),
            None => (None, None),
        };
        Lecture {
            clair: Couleurs {
                accent: clair,
                ..Couleurs::default()
            },
            sombre: Couleurs {
                accent: sombre,
                ..Couleurs::default()
            },
            mouvement_reduit: animations() == Some(false),
            version: None,
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod systeme {
    use super::{Couleurs, Lecture};

    /// Une clé de GNOME, par `gsettings` : absente ailleurs, ou sans GNOME, elle ne dit rien.
    fn gsettings(cle: &str) -> Option<String> {
        let sortie = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", cle])
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        sortie.status.success().then(|| {
            String::from_utf8_lossy(&sortie.stdout)
                .trim()
                .trim_matches('\'')
                .to_owned()
        })
    }

    pub fn lire() -> Lecture {
        let accent = gsettings("accent-color").and_then(|nom| super::accent_de_gnome(&nom));
        Lecture {
            clair: Couleurs {
                accent,
                ..Couleurs::default()
            },
            sombre: Couleurs {
                accent,
                ..Couleurs::default()
            },
            mouvement_reduit: gsettings("enable-animations").as_deref() == Some("false"),
            version: None,
        }
    }
}

/// La palette d'accentuation de Windows, lue dans ses 32 octets.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn palette_de(octets: &[u8; 32]) -> [Color32; 8] {
    std::array::from_fn(|i| Color32::from_rgb(octets[4 * i], octets[4 * i + 1], octets[4 * i + 2]))
}

/// Les couleurs d'accentuation de GNOME 47 et suivants, telles que libadwaita en remplit un
/// bouton.
#[cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]
fn accent_de_gnome(nom: &str) -> Option<Color32> {
    let rvb = match nom {
        "blue" => 0x3584e4,
        "teal" => 0x2190a4,
        "green" => 0x3a944a,
        "yellow" => 0xc88800,
        "orange" => 0xed5b00,
        "red" => 0xe62d42,
        "pink" => 0xd56199,
        "purple" => 0x9141ac,
        "slate" => 0x6f8396,
        _ => return None,
    };
    Some(Color32::from_rgb(
        (rvb >> 16) as u8,
        (rvb >> 8) as u8,
        rvb as u8,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La palette par défaut de Windows 11, le bleu : Dark1 remplit le bouton en clair,
    /// Light2 en sombre.
    #[test]
    fn la_palette_de_windows_se_lit_de_la_plus_claire_a_la_plus_sombre() {
        let octets: [u8; 32] = [
            0x99, 0xeb, 0xff, 0x00, 0x4c, 0xc2, 0xff, 0x00, 0x00, 0x91, 0xf8, 0x00, 0x00, 0x78,
            0xd4, 0x00, 0x00, 0x67, 0xc0, 0x00, 0x00, 0x3e, 0x92, 0x00, 0x00, 0x1a, 0x68, 0x00,
            0xf7, 0x63, 0x0c, 0x00,
        ];
        let p = palette_de(&octets);
        assert_eq!(p[3], Color32::from_rgb(0x00, 0x78, 0xd4));
        assert_eq!(p[4], Color32::from_rgb(0x00, 0x67, 0xc0));
        assert_eq!(p[1], Color32::from_rgb(0x4c, 0xc2, 0xff));
    }

    #[test]
    fn un_accent_inconnu_de_gnome_ne_dit_rien() {
        assert_eq!(
            accent_de_gnome("blue"),
            Some(Color32::from_rgb(0x35, 0x84, 0xe4))
        );
        assert_eq!(accent_de_gnome("fuchsia"), None);
    }

    /// Sous macOS, le système donne ses couleurs, différentes en clair et en sombre — sans
    /// quoi l'application garderait ses valeurs relevées sans rien dire.
    #[test]
    #[cfg(target_os = "macos")]
    fn macos_donne_ses_couleurs_dans_les_deux_apparences() {
        let lu = lire();
        for (nom, c) in [("clair", lu.clair), ("sombre", lu.sombre)] {
            assert!(c.fenetre.is_some(), "{nom} : fond des fenêtres illisible");
            assert!(c.texte.is_some(), "{nom} : texte illisible");
            assert!(c.accent.is_some(), "{nom} : accent illisible");
        }
        assert_ne!(lu.clair.fenetre, lu.sombre.fenetre);
        assert!(lu.version.is_some_and(|v| v >= 14), "{:?}", lu.version);
    }
}
