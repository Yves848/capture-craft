//! Le raccourci global : `⌘⇧4` sous macOS, `Impr. écran` sous Windows et Linux.
//!
//! Sur un clavier AZERTY de Mac, le `4` est la valeur majuscule de la touche `'` : `⌘⇧4`
//! se tape donc tel quel, `⇧` faisant déjà partie de l'accord.
//!
//! La panne silencieuse : **le raccourci déjà pris**. Sous macOS, `⌘⇧4` appartient au
//! système tant qu'on ne l'a pas désactivé, et l'enregistrement du nôtre réussit quand
//! même — c'est la capture du système qui part. Sous Windows 11, `Impr. écran` ouvre l'Outil
//! Capture par défaut. Ni l'un ni l'autre ne se voit à l'enregistrement : on lit le réglage
//! du système, et [`juger`] dit ce qu'il en est — à l'accueil, que l'utilisateur voit à
//! chaque lancement.

use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// Ce que le système fait de la touche que l'on veut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EtatSysteme {
    /// Rien n'est réglé : le comportement par défaut du système vaut — il garde la touche.
    ParDefaut,
    /// Le raccourci du système est actif sur cette touche.
    Actif,
    /// Le raccourci du système a été déplacé sur une autre touche.
    AutreTouche,
    /// Le raccourci du système est désactivé.
    Desactive,
    /// Le réglage n'a pas pu être lu.
    Illisible(String),
    /// Le système n'a pas de raccourci sur cette touche.
    #[cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]
    SansObjet,
}

/// Le système pour lequel on juge : un paramètre plutôt qu'une constante, pour que les
/// trois tables de décision se vérifient sur une seule machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systeme {
    MacOs,
    Windows,
    Linux,
}

impl Systeme {
    pub const ICI: Systeme = if cfg!(target_os = "macos") {
        Systeme::MacOs
    } else if cfg!(target_os = "windows") {
        Systeme::Windows
    } else {
        Systeme::Linux
    };
}

/// Le réglage qui rend la touche, à dire mot pour mot.
const REGLAGE_MACOS: &str = "Réglages Système › Clavier › Raccourcis clavier… › Captures d'écran : \
     décocher « Enregistrer une image de la zone sélectionnée dans un fichier »";
const REGLAGE_WINDOWS: &str = "Paramètres › Accessibilité › Clavier : désactiver « Utiliser la \
     touche Impr. écran pour ouvrir la capture d'écran », puis Réessayer";

/// Ce que l'accueil dit du raccourci.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pret,
    /// Le système garde la touche : la nôtre ne recevra rien, ou pas seule.
    PrisParLeSysteme {
        reglage: &'static str,
    },
    /// L'enregistrement a échoué.
    Refuse {
        raison: String,
        conseil: Option<&'static str>,
    },
    /// Enregistré, sans certitude que la touche nous parvienne.
    Incertain {
        raison: String,
    },
}

impl Verdict {
    pub fn est_pret(&self) -> bool {
        matches!(self, Verdict::Pret)
    }

    /// Une phrase pour l'accueil et le menu.
    pub fn phrase(&self, touche: &str) -> String {
        match self {
            Verdict::Pret => format!("{touche} capture une zone de l'écran."),
            Verdict::PrisParLeSysteme { reglage } => format!(
                "{touche} est encore pris par le système : c'est sa capture qui part, pas \
                 celle de Capture-Craft. Pour le rendre : {reglage}."
            ),
            Verdict::Refuse { raison, conseil } => match conseil {
                Some(conseil) => {
                    format!("{touche} n'a pas pu être enregistré ({raison}). {conseil}.")
                }
                None => format!("{touche} n'a pas pu être enregistré ({raison})."),
            },
            Verdict::Incertain { raison } => format!("{touche} est enregistré, mais {raison}."),
        }
    }
}

/// Juge le raccourci d'après le résultat de son enregistrement et le réglage du système.
pub fn juger(
    systeme: Systeme,
    enregistrement: Result<(), String>,
    reglage: &EtatSysteme,
) -> Verdict {
    let le_systeme_la_garde = matches!(reglage, EtatSysteme::ParDefaut | EtatSysteme::Actif);
    match (systeme, enregistrement) {
        // macOS accepte l'enregistrement d'un raccourci que le système garde : seul le
        // réglage dit qui recevra la touche.
        (Systeme::MacOs, Ok(())) if le_systeme_la_garde => Verdict::PrisParLeSysteme {
            reglage: REGLAGE_MACOS,
        },
        (Systeme::MacOs, Ok(())) => match reglage {
            EtatSysteme::Illisible(e) => Verdict::Incertain {
                raison: format!(
                    "le réglage des captures d'écran de macOS est illisible ({e}) : si la capture \
                     du système part à la place, {REGLAGE_MACOS}"
                ),
            },
            _ => Verdict::Pret,
        },
        (Systeme::MacOs, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: le_systeme_la_garde.then_some(REGLAGE_MACOS),
        },
        (Systeme::Windows, Err(raison)) if le_systeme_la_garde => Verdict::Refuse {
            raison,
            conseil: Some(REGLAGE_WINDOWS),
        },
        (Systeme::Windows, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: Some(
                "Une autre application la garde peut-être déjà — Greenshot, ShareX, OneDrive : \
                 la fermer, puis Réessayer",
            ),
        },
        (Systeme::Windows, Ok(())) if le_systeme_la_garde => Verdict::Incertain {
            raison: format!(
                "Windows peut ouvrir aussi l'Outil Capture ; si c'est le cas : {REGLAGE_WINDOWS}"
            ),
        },
        (Systeme::Windows | Systeme::Linux, Ok(())) => Verdict::Pret,
        (Systeme::Linux, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: Some("Sous Wayland, les raccourcis globaux ne passent pas par X11"),
        },
    }
}

/// La touche, pour les messages.
pub fn etiquette() -> &'static str {
    match Systeme::ICI {
        Systeme::MacOs => "⌘⇧4",
        Systeme::Windows | Systeme::Linux => "Impr. écran",
    }
}

fn touche() -> HotKey {
    match Systeme::ICI {
        Systeme::MacOs => HotKey::new(Some(Modifiers::META | Modifiers::SHIFT), Code::Digit4),
        Systeme::Windows | Systeme::Linux => HotKey::new(None, Code::PrintScreen),
    }
}

/// Le raccourci enregistré, et ce qu'on en sait.
pub struct Raccourci {
    gestionnaire: Option<GlobalHotKeyManager>,
    touche: HotKey,
    enregistre: bool,
    presses: Receiver<GlobalHotKeyEvent>,
    pub verdict: Verdict,
}

impl Raccourci {
    /// Enregistre le raccourci. Chaque pression réveille l'interface, même cachée.
    pub fn installer(ctx: &egui::Context) -> Raccourci {
        let (vers, presses) = mpsc::channel();
        let reveil = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |evenement| {
            let _ = vers.send(evenement);
            reveil.request_repaint();
        }));
        let mut raccourci = Raccourci {
            gestionnaire: None,
            touche: touche(),
            enregistre: false,
            presses,
            verdict: Verdict::Pret,
        };
        raccourci.reessayer();
        raccourci
    }

    /// Enregistre à nouveau — après qu'on a rendu la touche dans les réglages du système —,
    /// et relit le réglage.
    pub fn reessayer(&mut self) {
        if self.gestionnaire.is_none() {
            match GlobalHotKeyManager::new() {
                Ok(g) => self.gestionnaire = Some(g),
                Err(e) => {
                    self.verdict = juger(Systeme::ICI, Err(e.to_string()), &reglage_du_systeme());
                    return;
                }
            }
        }
        let gestionnaire = self.gestionnaire.as_ref().expect("créé juste avant");
        if !self.enregistre {
            match gestionnaire.register(self.touche) {
                Ok(()) => self.enregistre = true,
                Err(e) => {
                    self.verdict = juger(Systeme::ICI, Err(e.to_string()), &reglage_du_systeme());
                    return;
                }
            }
        }
        self.verdict = juger(Systeme::ICI, Ok(()), &reglage_du_systeme());
    }

    /// Vrai si le raccourci a été pressé depuis la dernière fois.
    pub fn presse(&self) -> bool {
        let mut presse = false;
        while let Ok(evenement) = self.presses.try_recv() {
            presse |= evenement.id == self.touche.id() && evenement.state == HotKeyState::Pressed;
        }
        presse
    }
}

#[cfg(target_os = "macos")]
fn reglage_du_systeme() -> EtatSysteme {
    macos::raccourci_du_systeme()
}

#[cfg(target_os = "windows")]
fn reglage_du_systeme() -> EtatSysteme {
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;

    let mut valeur = 0u32;
    let mut taille = std::mem::size_of::<u32>() as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Control Panel\\Keyboard"),
            w!("PrintScreenKeyForSnippingEnabled"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut valeur as *mut u32).cast()),
            Some(&mut taille),
        )
    };
    windows_de(
        code.is_ok().then_some(valeur),
        code == ERROR_FILE_NOT_FOUND,
        || format!("code {}", code.0),
    )
}

/// La valeur de `PrintScreenKeyForSnippingEnabled` : absente, Windows 11 garde la touche
/// pour l'Outil Capture.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
fn windows_de(valeur: Option<u32>, absente: bool, erreur: impl FnOnce() -> String) -> EtatSysteme {
    match valeur {
        Some(0) => EtatSysteme::Desactive,
        Some(_) => EtatSysteme::Actif,
        None if absente => EtatSysteme::ParDefaut,
        None => EtatSysteme::Illisible(erreur()),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn reglage_du_systeme() -> EtatSysteme {
    EtatSysteme::SansObjet
}

/// ⌘⇧4 dans les raccourcis symboliques de macOS : le code de touche 21 (le `4` du clavier
/// ANSI, à la même place sur un AZERTY), et les modificateurs ⌘ (0x100000) et ⇧ (0x20000).
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn macos_de(actif: bool, parametres: Option<(i64, i64)>) -> EtatSysteme {
    const TOUCHE_4: i64 = 21;
    const COMMANDE_MAJUSCULE: i64 = 0x100000 | 0x20000;
    match (actif, parametres) {
        (false, _) => EtatSysteme::Desactive,
        (true, None) => EtatSysteme::ParDefaut,
        (true, Some((TOUCHE_4, COMMANDE_MAJUSCULE))) => EtatSysteme::Actif,
        (true, Some(_)) => EtatSysteme::AutreTouche,
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2_core_foundation::{
        CFArray, CFBoolean, CFDictionary, CFNumber, CFPreferencesAppSynchronize,
        CFPreferencesCopyAppValue, CFRetained, CFString, CFType, Type,
    };

    use super::{EtatSysteme, macos_de};

    fn cherche(dico: &CFDictionary, cle: &str) -> Option<CFRetained<CFType>> {
        let cle = CFString::from_str(cle);
        let v = unsafe { dico.value((&*cle as *const CFString).cast()) };
        unsafe { (v as *const CFType).as_ref() }.map(|t| t.retain())
    }

    fn nombre(t: &CFType) -> Option<i64> {
        t.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64)
    }

    /// Le raccourci « Enregistrer une image de la zone sélectionnée dans un fichier » :
    /// le numéro 30 des raccourcis symboliques de macOS.
    pub fn raccourci_du_systeme() -> EtatSysteme {
        let domaine = CFString::from_static_str("com.apple.symbolichotkeys");
        // Le réglage peut avoir changé depuis le lancement : on relit le disque.
        CFPreferencesAppSynchronize(&domaine);
        let Some(tous) =
            CFPreferencesCopyAppValue(&CFString::from_static_str("AppleSymbolicHotKeys"), &domaine)
        else {
            // Jamais modifié : le système garde ses raccourcis par défaut.
            return EtatSysteme::ParDefaut;
        };
        let Some(tous) = tous.downcast_ref::<CFDictionary>() else {
            return EtatSysteme::Illisible("AppleSymbolicHotKeys n'est pas un dictionnaire".into());
        };
        let Some(entree) = cherche(tous, "30") else {
            return EtatSysteme::ParDefaut;
        };
        let Some(entree) = entree.downcast_ref::<CFDictionary>() else {
            return EtatSysteme::Illisible("l'entrée 30 n'est pas un dictionnaire".into());
        };
        let actif = match cherche(entree, "enabled") {
            Some(v) => match v.downcast_ref::<CFBoolean>() {
                Some(b) => b.as_bool(),
                None => nombre(&v).is_none_or(|n| n != 0),
            },
            None => true,
        };
        // Les paramètres : (caractère, code de touche, modificateurs).
        let parametres = cherche(entree, "value")
            .and_then(|v| {
                v.downcast_ref::<CFDictionary>()
                    .and_then(|d| cherche(d, "parameters"))
            })
            .and_then(|p| {
                let tableau = p.downcast_ref::<CFArray>()?;
                if tableau.count() < 3 {
                    return None;
                }
                let n = |i: isize| {
                    let v = unsafe { tableau.value_at_index(i) };
                    unsafe { (v as *const CFType).as_ref() }.and_then(nombre)
                };
                Some((n(1)?, n(2)?))
            });
        macos_de(actif, parametres)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La garde du raccourci déjà pris. Sous macOS, l'enregistrement réussit alors que le
    /// système garde ⌘⇧4 : un verdict tiré du seul enregistrement dirait « prêt », et la
    /// capture du système partirait à chaque pression.
    #[test]
    fn sous_macos_un_enregistrement_reussi_ne_suffit_pas() {
        for reglage in [EtatSysteme::ParDefaut, EtatSysteme::Actif] {
            assert!(
                matches!(
                    juger(Systeme::MacOs, Ok(()), &reglage),
                    Verdict::PrisParLeSysteme { .. }
                ),
                "{reglage:?}"
            );
        }
        for reglage in [EtatSysteme::Desactive, EtatSysteme::AutreTouche] {
            assert_eq!(
                juger(Systeme::MacOs, Ok(()), &reglage),
                Verdict::Pret,
                "{reglage:?}"
            );
        }
        assert!(matches!(
            juger(Systeme::MacOs, Ok(()), &EtatSysteme::Illisible("x".into())),
            Verdict::Incertain { .. }
        ));
    }

    #[test]
    fn le_reglage_de_macos_se_lit_d_apres_l_entree_30() {
        assert_eq!(macos_de(true, None), EtatSysteme::ParDefaut);
        assert_eq!(
            macos_de(false, Some((21, 0x120000))),
            EtatSysteme::Desactive
        );
        assert_eq!(macos_de(true, Some((21, 0x120000))), EtatSysteme::Actif);
        // Le même raccourci déplacé sur ⌘⌥⇧4 ne gêne plus.
        assert_eq!(
            macos_de(true, Some((21, 0x1a0000))),
            EtatSysteme::AutreTouche
        );
    }

    #[test]
    fn sous_windows_l_outil_capture_garde_la_touche_par_defaut() {
        assert_eq!(windows_de(None, true, String::new), EtatSysteme::ParDefaut);
        assert_eq!(windows_de(Some(1), false, String::new), EtatSysteme::Actif);
        assert_eq!(
            windows_de(Some(0), false, String::new),
            EtatSysteme::Desactive
        );
        assert!(matches!(
            windows_de(None, false, || "code 5".into()),
            EtatSysteme::Illisible(_)
        ));
    }

    #[test]
    fn sous_windows_un_refus_nomme_le_reglage_qui_rend_la_touche() {
        let refus = || Err("HotKey already registered".to_string());
        match juger(Systeme::Windows, refus(), &EtatSysteme::ParDefaut) {
            Verdict::Refuse {
                conseil: Some(c), ..
            } => assert!(c.contains("Impr. écran")),
            autre => panic!("{autre:?}"),
        }
        match juger(Systeme::Windows, refus(), &EtatSysteme::Desactive) {
            Verdict::Refuse {
                conseil: Some(c), ..
            } => assert!(c.contains("autre application")),
            autre => panic!("{autre:?}"),
        }
        assert!(matches!(
            juger(Systeme::Windows, Ok(()), &EtatSysteme::ParDefaut),
            Verdict::Incertain { .. }
        ));
        assert_eq!(
            juger(Systeme::Windows, Ok(()), &EtatSysteme::Desactive),
            Verdict::Pret
        );
    }

    #[test]
    fn chaque_verdict_se_dit_avec_la_touche() {
        let phrase = juger(Systeme::MacOs, Ok(()), &EtatSysteme::ParDefaut).phrase("⌘⇧4");
        assert!(
            phrase.starts_with("⌘⇧4") && phrase.contains("Réglages Système"),
            "{phrase}"
        );
        assert!(Verdict::Pret.est_pret());
    }
}
