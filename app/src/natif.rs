//! Ce que le système dit de sa propre apparence (issue #16, ADR 0021) : sa couleur
//! d'accentuation, et s'il demande de réduire les animations. L'application est de nuit quel que
//! soit son thème (ADR 0066).
//!
//! Tout est lu une fois, au lancement. Ce que le système ne dit pas, ou qu'on n'a pas pu
//! lire, reste `None` : l'apparence garde alors l'accent d'origine de ce système
//! (`apparence::Allure`), et rien d'autre ne change.

use eframe::egui::Color32;

/// Ce que le système a dit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lecture {
    /// La couleur d'accentuation choisie dans ses réglages.
    pub accent: Option<Color32>,
    /// L'utilisateur a demandé au système de réduire les animations.
    pub mouvement_reduit: bool,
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
    use objc2_app_kit::{
        NSAppearance, NSAppearanceNameDarkAqua, NSColor, NSColorSpace, NSWorkspace,
    };

    use super::{Lecture, octet};

    /// L'accent de macOS, tel qu'il vaut en sombre : ses couleurs sont « dynamiques », chacune
    /// vaut autre chose en clair et en sombre.
    fn accent() -> Option<Color32> {
        let apparence = NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })?;
        let lu = Cell::new(None);
        let bloc = StackBlock::new(|| {
            let couleur = NSColor::controlAccentColor();
            let c = couleur.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace());
            lu.set(c.map(|c| {
                Color32::from_rgb(
                    octet(c.redComponent()),
                    octet(c.greenComponent()),
                    octet(c.blueComponent()),
                )
            }));
        });
        apparence.performAsCurrentDrawingAppearance(&bloc);
        lu.get()
    }

    pub fn lire() -> Lecture {
        Lecture {
            accent: accent(),
            mouvement_reduit: NSWorkspace::sharedWorkspace()
                .accessibilityDisplayShouldReduceMotion(),
        }
    }
}

#[cfg(target_os = "windows")]
mod systeme {
    use eframe::egui::Color32;

    use super::Lecture;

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
        Lecture {
            // La couleur même, ni éclaircie ni assombrie : elle cerne aussi bien une image claire
            // que la toile de nuit.
            accent: palette().map(|p| p[3]),
            mouvement_reduit: animations() == Some(false),
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod systeme {
    use super::Lecture;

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
        Lecture {
            accent: gsettings("accent-color").and_then(|nom| super::accent_de_gnome(&nom)),
            mouvement_reduit: gsettings("enable-animations").as_deref() == Some("false"),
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

    /// La palette par défaut de Windows 11, le bleu : la couleur choisie est la quatrième.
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

    /// Sous macOS, le système donne son accent — sans quoi la zone garderait le bleu d'origine
    /// sans rien dire.
    #[test]
    #[cfg(target_os = "macos")]
    fn macos_donne_son_accent() {
        assert!(lire().accent.is_some());
    }
}
